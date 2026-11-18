//! Named-card restrictions use current battlefield sources. Mana abilities are
//! explicitly exempt; already-stacked abilities keep their independent lifetime.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedCardRestriction {
    pub source: ObjectId,
    pub name: String,
    pub spell_tax: u16,
    pub disable_nonmana: bool,
}

impl Definition {
    pub fn static_abilities(&self) -> Option<&BTreeSet<StaticAbility>> {
        match self {
            Self::Artifact {
                static_abilities, ..
            }
            | Self::Enchantment {
                static_abilities, ..
            } => Some(static_abilities),
            Self::Creature { abilities, .. } | Self::TokenCreature { abilities, .. } => {
                Some(&abilities.static_abilities)
            }
            _ => None,
        }
    }
    pub fn chooses_card_name(&self) -> bool {
        self.static_abilities()
            .into_iter()
            .flatten()
            .any(|a| matches!(a, StaticAbility::NamedCardRules { .. }))
    }
}

pub(super) fn restrictions(defs: &Definitions, s: &Snapshot) -> Vec<NamedCardRestriction> {
    s.state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield && continuous::printed_abilities(defs, &s.state, o.id)
        })
        .flat_map(|o| {
            defs[&o.card]
                .static_abilities()
                .into_iter()
                .flatten()
                .filter_map(move |ability| {
                    let StaticAbility::NamedCardRules {
                        spell_tax,
                        disable_nonmana,
                    } = ability
                    else {
                        return None;
                    };
                    o.chosen_name.as_ref().map(|name| NamedCardRestriction {
                        source: o.id,
                        name: name.clone(),
                        spell_tax: *spell_tax,
                        disable_nonmana: *disable_nonmana,
                    })
                })
        })
        .collect()
}

/// Shared by engine payment validation and observation-only policy funding.
pub fn spell_cost_with_restrictions(
    name: &str,
    base: &ManaCost,
    restrictions: &[NamedCardRestriction],
) -> Result<ManaCost, Error> {
    let mut cost = base.clone();
    for rule in restrictions.iter().filter(|r| r.name == name) {
        cost.generic = cost
            .generic
            .checked_add(rule.spell_tax)
            .ok_or(Error::Capacity)?;
    }
    Ok(cost)
}

pub(super) fn spell_cost(
    defs: &Definitions,
    s: &Snapshot,
    spell: ObjectId,
    base: &ManaCost,
) -> Result<ManaCost, Error> {
    let object = s.state.objects.get(&spell).ok_or(Error::Object)?;
    spell_cost_with_restrictions(
        &continuous::current(defs, &s.state, spell)
            .map(|v| v.name)
            .unwrap_or_else(|| object.card.clone()),
        base,
        &restrictions(defs, s),
    )
}

pub fn nonmana_activation_restricted(name: &str, rules: &[NamedCardRestriction]) -> bool {
    rules.iter().any(|r| r.disable_nonmana && r.name == name)
}

pub(super) fn require_nonmana_activation(
    defs: &Definitions,
    s: &Snapshot,
    source: ObjectId,
) -> Result<(), Error> {
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if !continuous::printed_abilities(defs, &s.state, source)
        || nonmana_activation_restricted(&object.card, &restrictions(defs, s))
    {
        return Err(Error::IllegalObject);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn definitions() -> Definitions {
        let mut defs = Definitions::from([
            (
                "Flute".into(),
                Definition::Artifact {
                    cost: ManaCost::default(),
                    mana_ability: None,
                    enter_triggers: vec![],
                    ability: None,
                    static_abilities: [StaticAbility::NamedCardRules {
                        spell_tax: 3,
                        disable_nonmana: true,
                    }]
                    .into(),
                },
            ),
            (
                "spell".into(),
                Definition::Instant {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        generic: u16::MAX,
                        required: [0; 6],
                    },
                    effect: Effect::Damage { amount: 1 },
                },
            ),
        ]);
        defs.set_nameable_cards(["spell".to_owned()]);
        defs
    }
    #[test]
    fn entry_choice_failure_rolls_back_identity_and_resolution() {
        let defs = definitions();
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![SetupObject {
                    card: "Flute".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                }],
            },
        )
        .unwrap();
        g.act(
            Player::One,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        g.snapshot.state.next_id = u64::MAX;
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                Player::One,
                &Action::Resolve {
                    choice: ResolutionChoice::NameCard {
                        name: "spell".into()
                    }
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(g.snapshot(), &before);
    }
    #[test]
    fn overflowing_total_cost_fails_before_any_payment_or_zone_change() {
        let defs = definitions();
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![
                    SetupObject {
                        card: "Flute".into(),
                        owner: Player::One,
                        zone: Zone::Hand,
                    },
                    SetupObject {
                        card: "spell".into(),
                        owner: Player::One,
                        zone: Zone::Hand,
                    },
                ],
            },
        )
        .unwrap();
        g.act(
            Player::One,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        g.act(
            Player::One,
            &Action::Resolve {
                choice: ResolutionChoice::NameCard {
                    name: "spell".into(),
                },
            },
        )
        .unwrap();
        g.snapshot.mana[0][5] = u16::MAX;
        let before = g.snapshot().clone();
        assert_eq!(
            g.cast_prompt(Player::One, ObjectId(2)),
            Err(Error::Capacity)
        );
        assert_eq!(
            g.act(
                Player::One,
                &Action::Cast {
                    spell: ObjectId(2),
                    target: Target::Player(Player::Two),
                    payment: [0, 0, 0, 0, 0, u16::MAX]
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(g.snapshot(), &before);
    }
}
