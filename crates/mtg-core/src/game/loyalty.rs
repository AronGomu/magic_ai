//! Signed loyalty activation on M03's real planeswalker/counter/SBA domain.
use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoyaltyAbility {
    pub delta: i16,
    pub effect: Option<Effect>,
    pub instructions: Vec<Instruction>,
}
pub(super) fn actions(defs: &Definitions, s: &Snapshot, actor: Player) -> Vec<Action> {
    let mut result = vec![];
    for o in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == actor)
    {
        for (ability, a) in defs.loyalty_abilities(&o.card).iter().enumerate() {
            let targets = if let Some(effect) = &a.effect {
                casting::legal_targets(
                    defs,
                    s,
                    &targeting::Source::ability(defs, s, actor, o.id),
                    effect,
                )
                .into_iter()
                .map(Some)
                .collect()
            } else {
                vec![None]
            };
            for target in targets {
                if validate(defs, s, actor, o.id, ability, target).is_ok() {
                    result.push(Action::ActivateLoyalty {
                        source: o.id,
                        ability,
                        target,
                    });
                }
            }
        }
    }
    result
}
fn validate<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
    index: usize,
    target: Option<Target>,
) -> Result<&'a LoyaltyAbility, Error> {
    if !turns::sorcery_timing(s, actor) {
        return Err(Error::Timing);
    }
    let o = s.state.objects.get(&source).ok_or(Error::IllegalObject)?;
    if o.zone != Zone::Battlefield
        || o.controller != actor
        || !damageable::is_type(defs, &s.state, source, CardType::Planeswalker)
    {
        return Err(Error::IllegalObject);
    }
    if s.loyalty_used.contains(&source) {
        return Err(Error::Timing);
    }
    prohibitions::check_nonmana_activation(defs, s, source)?;
    let a = defs
        .loyalty_abilities(&o.card)
        .get(index)
        .ok_or(Error::Choice)?;
    match (&a.effect, target) {
        (Some(effect), Some(t))
            if spell_target(
                defs,
                s,
                &targeting::Source::ability(defs, s, actor, source),
                effect,
                t,
            ) => {}
        (None, None) => {}
        _ => return Err(Error::Target),
    }
    let old = i32::from(
        o.counters
            .get(&crate::CounterKind::Loyalty)
            .copied()
            .unwrap_or(0),
    );
    u16::try_from(old + i32::from(a.delta)).map_err(|_| Error::Payment)?;
    Ok(a)
}
pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    index: usize,
    target: Option<Target>,
) -> Result<(), Error> {
    let a = validate(defs, s, actor, source, index, target)?.clone();
    let source_card = s.state.objects[&source].card.clone();
    let wards = targeting::wards(defs, s, actor, target);
    pay_loyalty_cost(defs, &mut s.state, source, a.delta)?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    let kind = match a.effect {
        Some(effect) => SpellKind::TargetedAbility {
            source,
            source_card,
            target: target.ok_or(Error::Target)?,
            effect,
        },
        None => SpellKind::Ability {
            source,
            source_card,
            instructions: a.instructions,
        },
    };
    s.loyalty_used.insert(source);
    targeting::stack(
        s,
        Spell {
            cost_choice: None,
            object,
            controller: actor,
            kind,
        },
        wards,
    )?;
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn defs(loyalty: u16, delta: i16) -> Definitions {
        let mut d = Definitions::from([(
            "walker".into(),
            Definition::Planeswalker {
                cost: ManaCost::default(),
                loyalty,
                static_abilities: Default::default(),
            },
        )]);
        d.set_loyalty_abilities(
            "walker",
            vec![LoyaltyAbility {
                delta,
                effect: None,
                instructions: vec![Instruction::GainLife { amount: 3 }],
            }],
        )
        .unwrap();
        d
    }
    fn setup() -> Setup {
        Setup {
            active: A,
            life: [20, 20],
            objects: vec![SetupObject {
                card: "walker".into(),
                owner: A,
                zone: Zone::Battlefield,
            }],
        }
    }
    fn action() -> Action {
        Action::ActivateLoyalty {
            source: ObjectId(1),
            ability: 0,
            target: None,
        }
    }
    fn passes(g: &mut Game<'_>) {
        for _ in 0..2 {
            let p = g.snapshot.state.priority;
            g.act(p, &Action::Pass).unwrap()
        }
    }
    #[test]
    fn last_loyalty_source_dies_after_ability_stacks_and_ability_resolves() {
        let d = defs(2, -2);
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        g.act(A, &action()).unwrap();
        assert!(!g.snapshot.state.objects.contains_key(&ObjectId(1)));
        assert_eq!(g.snapshot.stack.len(), 1);
        passes(&mut g);
        assert_eq!(g.snapshot.state.life, [23, 20]);
    }
    #[test]
    fn zero_cost_consumes_use_and_true_turn_boundary_resets_it() {
        let d = defs(5, 0);
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        g.act(A, &action()).unwrap();
        passes(&mut g);
        let before = g.snapshot.clone();
        assert!(g.act(A, &action()).is_err());
        assert_eq!(g.snapshot, before);
        g.snapshot.turn.as_mut().unwrap().step = Step::End;
        passes(&mut g);
        assert!(g.snapshot.loyalty_used.is_empty());
        assert_eq!(g.snapshot.active, B);
    }
    #[test]
    fn insufficient_overflow_wrong_target_and_wrong_controller_are_atomic() {
        for (loyalty, delta) in [(1, -2), (u16::MAX, 1)] {
            let d = defs(loyalty, delta);
            let mut g = Game::with_turns(&d, &setup()).unwrap();
            let before = g.snapshot.clone();
            assert_eq!(g.act(A, &action()), Err(Error::Payment));
            assert_eq!(g.snapshot, before);
        }
        let d = defs(5, 1);
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        for (p, a) in [
            (B, action()),
            (
                A,
                Action::ActivateLoyalty {
                    source: ObjectId(1),
                    ability: 0,
                    target: Some(Target::Player(B)),
                },
            ),
            (
                A,
                Action::ActivateLoyalty {
                    source: ObjectId(9),
                    ability: 0,
                    target: None,
                },
            ),
        ] {
            let before = g.snapshot.clone();
            assert!(g.act(p, &a).is_err());
            assert_eq!(g.snapshot, before);
        }
    }
    #[test]
    fn metadata_orphans_collisions_removal_and_retention_preserve_contract() {
        let d = defs(5, 1);
        let mut target = Definitions::default();
        target.extend_disjoint(&d).unwrap();
        assert_eq!(target, d);
        let before = target.clone();
        assert!(target.extend_disjoint(&d).is_err());
        assert_eq!(target, before);
        target.retain(|_, _| false);
        assert!(target.loyalty_abilities("walker").is_empty());
        let mut d = d;
        d.remove("walker");
        assert!(d.loyalty_abilities("walker").is_empty());
    }
}
