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
            | Self::VariableArtifact {
                static_abilities, ..
            }
            | Self::Enchantment {
                static_abilities, ..
            }
            | Self::Planeswalker {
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

fn active_rules<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
) -> impl Iterator<Item = (ObjectId, &'a str, u16, bool)> + 'a {
    s.state
        .objects
        .values()
        .filter_map(|object| {
            let name = object.chosen_name.as_deref()?;
            (object.zone == Zone::Battlefield).then_some((object, name))
        })
        .flat_map(move |(object, name)| {
            defs[&object.card]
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
                    continuous::printed_abilities(defs, &s.state, object.id).then_some((
                        object.id,
                        name,
                        *spell_tax,
                        *disable_nonmana,
                    ))
                })
        })
}

pub(super) fn restrictions(defs: &Definitions, s: &Snapshot) -> Vec<NamedCardRestriction> {
    if !continuous::summary(defs, &s.state).any_named_card_rules {
        return Vec::new();
    }
    active_rules(defs, s)
        .map(
            |(source, name, spell_tax, disable_nonmana)| NamedCardRestriction {
                source,
                name: name.into(),
                spell_tax,
                disable_nonmana,
            },
        )
        .collect()
}

/// Apply only name-based taxes.
pub fn spell_cost_with_restrictions(
    name: &str,
    base: &ManaCost,
    restrictions: &[NamedCardRestriction],
) -> Result<ManaCost, Error> {
    SpellCostModifiers::default().spell_cost(name, base, restrictions)
}

pub fn nonmana_activation_restricted(name: &str, rules: &[NamedCardRestriction]) -> bool {
    rules.iter().any(|r| r.disable_nonmana && r.name == name)
}

pub(super) fn blocks_nonmana_activation(defs: &Definitions, s: &Snapshot, name: &str) -> bool {
    continuous::summary(defs, &s.state).any_named_card_rules
        && active_rules(defs, s)
            .any(|(_, chosen, _, disable)| disable && defs.names(name).any(|name| name == chosen))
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
                        any_color: false,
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

    #[test]
    fn activation_checks_each_zone_and_the_current_name() {
        use continuous::{Duration, Selection};
        use layers::Change;
        let defs = definitions();
        let caster = Player::One;
        let zones = [Zone::Hand, Zone::Graveyard, Zone::Exile];
        let mut objects = vec![SetupObject {
            card: "Flute".into(),
            owner: caster,
            zone: Zone::Hand,
        }];
        objects.extend(zones.map(|zone| SetupObject {
            card: "spell".into(),
            owner: caster.opponent(),
            zone,
        }));
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: caster,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        g.act(
            caster,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(caster, &Action::Pass).unwrap();
        g.act(caster.opponent(), &Action::Pass).unwrap();
        g.act(
            caster,
            &Action::Resolve {
                choice: ResolutionChoice::NameCard {
                    name: "spell".into(),
                },
            },
        )
        .unwrap();
        let flute = restrictions(&defs, &g.snapshot)[0].source;
        g.snapshot.state.objects.get_mut(&flute).unwrap().tapped = true;
        for id in [ObjectId(2), ObjectId(3), ObjectId(4)] {
            assert_eq!(
                prohibitions::check_nonmana_activation(&defs, &g.snapshot, id),
                Err(Error::IllegalObject)
            );
        }
        // A name change alters the comparison but leaves the original definition
        // and the other named objects alone.
        let renamed = ObjectId(2);
        continuous::install(
            &defs,
            &mut g.snapshot,
            flute,
            caster,
            Selection::Object(renamed),
            vec![Change::Name("different name".into())],
            Duration::Indefinite,
        )
        .unwrap();
        assert_eq!(
            prohibitions::check_nonmana_activation(&defs, &g.snapshot, renamed),
            Ok(())
        );
        assert_eq!(
            prohibitions::check_nonmana_activation(&defs, &g.snapshot, ObjectId(3)),
            Err(Error::IllegalObject)
        );
        continuous::install(
            &defs,
            &mut g.snapshot,
            flute,
            caster,
            Selection::Object(flute),
            vec![Change::RemoveAbilities],
            Duration::UntilSourceLeaves,
        )
        .unwrap();
        assert!(restrictions(&defs, &g.snapshot).is_empty());
        assert_eq!(
            prohibitions::check_nonmana_activation(&defs, &g.snapshot, ObjectId(3)),
            Ok(())
        );
        let graveyard = zones::move_object(&defs, &mut g.snapshot, flute, Zone::Graveyard).unwrap();
        assert!(g.snapshot.state.objects[&graveyard].chosen_name.is_none());
    }

    #[test]
    fn projected_loss_of_the_as_enters_ability_skips_the_name_choice() {
        use continuous::{Selection, StaticEffect};
        use layers::Change;
        let mut defs = definitions();
        defs.insert(
            "blanker".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                cast_triggers: vec![],
                enter_triggers: vec![],
                static_abilities: Default::default(),
            },
        );
        defs.set_continuous_effects(
            "blanker",
            vec![StaticEffect {
                selection: Selection::Matching {
                    zone: Zone::Battlefield,
                    card_type: Some(CardType::Artifact),
                    color: None,
                    controller: None,
                },
                changes: vec![Change::RemoveAbilities],
            }],
        )
        .unwrap();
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
                        card: "blanker".into(),
                        owner: Player::Two,
                        zone: Zone::Battlefield,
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
        assert_eq!(g.resolution_prompt(Player::One).unwrap(), None);
        let flute = g
            .snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == "Flute")
            .unwrap();
        assert_eq!(flute.zone, Zone::Battlefield);
        assert!(flute.chosen_name.is_none());
        zones::move_object(&defs, &mut g.snapshot, ObjectId(2), Zone::Graveyard).unwrap();
        assert!(restrictions(&defs, &g.snapshot).is_empty());
    }
}
