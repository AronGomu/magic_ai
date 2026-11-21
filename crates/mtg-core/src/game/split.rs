//! Choose one half of an ordinary instant/sorcery split card (CR 709).
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitCastOption {
    pub name: String,
    pub cost: ManaCost,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitCastPrompt {
    pub actor: Player,
    pub spell: ObjectId,
    pub available: [u16; 6],
    pub halves: Vec<SplitCastOption>,
}

pub(super) fn invalid_definition(defs: &Definitions) -> Option<&str> {
    fn symbols(cost: &ManaCost) -> impl Iterator<Item = u32> + '_ {
        std::iter::once(&cost.generic)
            .chain(&cost.required)
            .chain(&cost.hybrid)
            .chain(&cost.phyrexian)
            .copied()
            .map(u32::from)
    }
    defs.iter().find_map(|(name, definition)| {
        let valid = match definition {
            Definition::SplitSpell {
                halves: [left, right],
                cost,
                types,
            } => {
                let half = |key: &str| match defs.get(key) {
                    Some(Definition::SplitSpellHalf { card, cost, timing, .. }) if card == name => {
                        Some((cost, timing.card_type()))
                    }
                    _ => None,
                };
                let (Some((left_cost, left_type)), Some((right_cost, right_type))) =
                    (half(left), half(right))
                else {
                    return Some(name.as_str());
                };
                left != right
                    && *types == [left_type, right_type].into()
                    && symbols(cost)
                        .zip(symbols(left_cost).zip(symbols(right_cost)))
                        .all(|(whole, (left, right))| whole == left + right)
            }
            Definition::SplitSpellHalf { card, .. } => {
                matches!(defs.get(card), Some(Definition::SplitSpell { halves, .. }) if halves.contains(name))
            }
            _ => true,
        };
        (!valid).then_some(name.as_str())
    })
}

impl Game<'_> {
    pub fn split_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<SplitCastPrompt, Error> {
        self.require_priority(actor)?;
        self.split_prompt_in_window(actor, spell, staged)
    }

    pub(super) fn split_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<SplitCastPrompt, Error> {
        let defs = self.definitions;
        let s = &self.snapshot;
        let available = mana_payment::Scope::NoncreatureSpell.available(s, actor);
        let mut halves = Vec::new();
        let mut failure = Error::Timing;
        for name in split_halves(defs, s, actor, spell)? {
            let Ok((printed, instructions)) = half_terms(defs, s, actor, spell, name) else {
                continue;
            };
            let total = (|| {
                let base = permissions::mana_cost(s, actor, spell, printed);
                spell_costs::for_alternate_characteristics(
                    defs,
                    s,
                    actor,
                    spell,
                    spell_costs::AlternateCharacteristics::Split(name),
                )?
                .apply(&base.mana_payment_cost([0; 5])?)
            })();
            match total {
                Ok(cost) if staged || can_pay(&cost, &available) => {
                    halves.push(SplitCastOption {
                        name: name.clone(),
                        cost,
                        instructions: instructions.to_vec(),
                    });
                }
                Ok(_) => failure = Error::Payment,
                Err(error) => failure = error,
            }
        }
        if halves.is_empty() {
            return Err(failure);
        }
        Ok(SplitCastPrompt {
            actor,
            spell,
            available,
            halves,
        })
    }
}

fn split_halves<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<&'a [String; 2], Error> {
    // Guessed opponent hand identities give the same result as absent objects.
    permissions::require_cast_origin(defs, s, actor, spell).map_err(|e| match e {
        Error::Object => Error::IllegalObject,
        other => other,
    })?;
    let Definition::SplitSpell { halves, .. } = &defs[&s.state.objects[&spell].card] else {
        return Err(Error::IllegalObject);
    };
    Ok(halves)
}

fn half_terms<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    half: &str,
) -> Result<(&'a ManaCost, &'a [Instruction]), Error> {
    let Definition::SplitSpellHalf {
        cost,
        timing,
        instructions,
        ..
    } = &defs[half]
    else {
        unreachable!("validated split spell definition");
    };
    if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
        return Err(Error::Timing);
    }
    Ok((cost, instructions))
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    half: &str,
    payment: &[u16; 6],
) -> Result<(), Error> {
    if !split_halves(defs, s, actor, spell)?
        .iter()
        .any(|name| name == half)
    {
        return Err(Error::Mode);
    }
    let (printed, instructions) = half_terms(defs, s, actor, spell, half)?;
    let free = permissions::free(s, actor, spell);
    let base = permissions::mana_cost(s, actor, spell, printed);
    let origin = s.state.objects[&spell].zone;
    let object = casting::move_to_stack(defs, s, actor, spell)?;
    s.state.set_split_half(object, half);
    casting::pay_cost_from(
        defs,
        s,
        actor,
        (object, origin),
        &base,
        None,
        &CastPayment::Mana(*payment),
    )?;
    targeting::stack(
        s,
        Spell {
            object,
            controller: actor,
            kind: SpellKind::Instructions {
                instructions: instructions.to_vec(),
                x: None,
            },
            cost_choice: free.then_some(CastCostChoice::WithoutManaCost),
        },
        vec![],
    )?;
    triggers::spell_cast(defs, s, actor, object)?;
    casting::finish_cast(defs, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};

    #[test]
    fn only_the_selected_half_supplies_timing_type_and_color_on_the_stack() {
        let card = "Instant half // Sorcery half";
        let blue = ManaCost {
            required: [0, 1, 0, 0, 0, 0],
            ..Default::default()
        };
        let red = ManaCost {
            generic: 2,
            required: [0, 0, 0, 1, 0, 0],
            ..Default::default()
        };
        let combined = ManaCost {
            generic: 2,
            required: [0, 1, 0, 1, 0, 0],
            ..Default::default()
        };
        let defs = Definitions::from([
            (
                card.into(),
                Definition::SplitSpell {
                    halves: ["Instant half".into(), "Sorcery half".into()],
                    cost: combined.clone(),
                    types: [CardType::Instant, CardType::Sorcery].into(),
                },
            ),
            (
                "Instant half".into(),
                Definition::SplitSpellHalf {
                    card: card.into(),
                    cost: blue.clone(),
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            ),
            (
                "Sorcery half".into(),
                Definition::SplitSpellHalf {
                    card: card.into(),
                    cost: red,
                    timing: SpellTiming::Sorcery,
                    instructions: vec![],
                },
            ),
            ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        ]);
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects: [(card, Zone::Hand), ("Island", Zone::Battlefield)]
                .map(|(card, zone)| SetupObject {
                    card: card.into(),
                    owner: B,
                    zone,
                })
                .into(),
        };
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        let hand = ObjectId(1);
        let view = g.observe(B);
        assert_eq!(
            view.characteristics[&hand].colors,
            [Color::Blue, Color::Red].into()
        );
        assert_eq!(
            view.characteristics[&hand].types,
            [CardType::Instant, CardType::Sorcery].into()
        );
        assert_eq!(
            g.object_faces(hand).unwrap().mana_cost(&defs),
            Some(&combined)
        );
        assert_eq!(view.mana_values[&hand], 4);
        g.act(A, &Action::Pass).unwrap();
        let p = g.split_prompt_for_payment(B, hand, true).unwrap();
        assert_eq!(p.halves.len(), 1);
        assert_eq!(p.halves[0].name, "Instant half");
        let cast = |half: &str| Action::PayWithManaAbilities {
            action: Box::new(Action::CastSplit {
                spell: hand,
                half: half.into(),
                payment: blue.required,
            }),
            abilities: vec![ManaUse {
                source: ObjectId(2),
                mana: Mana::Blue,
            }],
        };
        let before = g.snapshot().clone();
        assert_eq!(g.act(B, &cast("Sorcery half")), Err(Error::Timing));
        assert_eq!(g.snapshot(), &before);
        g.act(B, &cast("Instant half")).unwrap();
        let view = g.observe(A);
        let stack = view.stack[0].object;
        assert_eq!(view.characteristics[&stack].name, "Instant half");
        assert_eq!(view.characteristics[&stack].colors, [Color::Blue].into());
        assert_eq!(
            view.characteristics[&stack].types,
            [CardType::Instant].into()
        );
        assert_eq!(g.object_faces(stack).unwrap().mana_cost(&defs), Some(&blue));
        assert_eq!(view.mana_values[&stack], 1);
        g.act(B, &Action::Pass).unwrap();
        g.act(A, &Action::Pass).unwrap();
        let view = g.observe(A);
        let grave = view
            .state
            .public_objects
            .iter()
            .find(|o| o.zone == Zone::Graveyard)
            .unwrap();
        assert_eq!(grave.card, card);
        assert_eq!(
            view.characteristics[&grave.id].colors,
            [Color::Blue, Color::Red].into()
        );
        assert_eq!(
            view.characteristics[&grave.id].types,
            [CardType::Instant, CardType::Sorcery].into()
        );
        assert_eq!(view.mana_values[&grave.id], 4);

        let mut invalid = defs;
        invalid.remove("Instant half");
        assert_eq!(invalid_definition(&invalid), Some(card));
        assert!(Game::with_turns(&invalid, &setup).is_err());
    }
}
