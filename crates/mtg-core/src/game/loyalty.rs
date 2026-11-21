//! Signed loyalty activation on M03's real planeswalker/counter/SBA domain.
use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoyaltyAbility {
    pub delta: i16,
    pub effect: Option<Effect>,
    pub instructions: Vec<Instruction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable: Option<VariableLoyaltyEffect>,
}

/// An effect whose parameter is the announced number of loyalty counters paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VariableLoyaltyEffect {
    TapArtifactOrCreatureAndStun,
}

impl VariableLoyaltyEffect {
    fn effect(self, x: u16) -> Effect {
        match self {
            Self::TapArtifactOrCreatureAndStun => {
                Effect::TapArtifactOrCreatureAndStun { counters: x }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariableLoyaltyAction {
    pub source: ObjectId,
    pub ability: usize,
    pub maximum_x: u16,
    pub targets: Vec<Target>,
}

pub(super) fn actions(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
) -> (Vec<Action>, Vec<VariableLoyaltyAction>) {
    let mut fixed = vec![];
    let mut variable_actions = vec![];
    if !turns::sorcery_timing(s, actor) {
        return (fixed, variable_actions);
    }
    for o in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == actor)
    {
        let abilities = defs.loyalty_abilities(&o.card);
        if abilities.is_empty() || check_source(defs, s, actor, o.id).is_err() {
            continue;
        }
        let source = targeting::Source::ability(defs, s, actor, o.id);
        let counters = counters(o);
        for (ability, a) in abilities.iter().enumerate() {
            if let Some(variable) = a.variable {
                let targets = casting::legal_targets(defs, s, &source, &variable.effect(0));
                if !targets.is_empty() {
                    variable_actions.push(VariableLoyaltyAction {
                        source: o.id,
                        ability,
                        maximum_x: counters,
                        targets,
                    });
                }
            } else if can_pay(counters, i32::from(a.delta)) {
                let targets = a.effect.as_ref().map_or_else(
                    || vec![None],
                    |effect| {
                        casting::legal_targets(defs, s, &source, effect)
                            .into_iter()
                            .map(Some)
                            .collect()
                    },
                );
                fixed.extend(targets.into_iter().map(|target| Action::ActivateLoyalty {
                    source: o.id,
                    ability,
                    target,
                }));
            }
        }
    }
    (fixed, variable_actions)
}

fn check_source(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<(), Error> {
    let o = s.state.objects.get(&source).ok_or(Error::IllegalObject)?;
    if o.zone != Zone::Battlefield
        || o.controller != actor
        || !damageable::is_type(defs, &s.state, source, CardType::Planeswalker)
        || !continuous::printed_abilities(defs, &s.state, source)
    {
        return Err(Error::IllegalObject);
    }
    if s.loyalty_used.contains(&source) {
        return Err(Error::Timing);
    }
    prohibitions::check_nonmana_activation(defs, s, source)
}

fn counters(source: &crate::Object) -> u16 {
    source
        .counters
        .get(&crate::CounterKind::Loyalty)
        .copied()
        .unwrap_or(0)
}

fn can_pay(counters: u16, delta: i32) -> bool {
    u16::try_from(i32::from(counters) + delta).is_ok()
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    index: usize,
    target: Option<Target>,
    x: Option<u16>,
) -> Result<(), Error> {
    if !turns::sorcery_timing(s, actor) {
        return Err(Error::Timing);
    }
    check_source(defs, s, actor, source)?;
    let o = &s.state.objects[&source];
    let a = defs
        .loyalty_abilities(&o.card)
        .get(index)
        .ok_or(Error::Choice)?;
    let (delta, effect) = match (a.variable, x) {
        (Some(variable), Some(x)) => (-i32::from(x), Some(variable.effect(x))),
        (None, None) => (i32::from(a.delta), a.effect.clone()),
        _ => return Err(Error::Choice),
    };
    match (&effect, target) {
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
    let source_card = o.card.clone();
    let wards = targeting::wards(defs, s, actor, target);
    pay_loyalty_cost(defs, &mut s.state, source, delta)?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    let kind = match effect {
        Some(effect) => SpellKind::TargetedAbility {
            source,
            source_card,
            target: target.ok_or(Error::Target)?,
            effect,
        },
        None => SpellKind::Ability {
            source,
            source_card,
            instructions: a.instructions.clone(),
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
                subtype: None,
                cost: ManaCost::default(),
                loyalty,
                static_abilities: Default::default(),
            },
        )]);
        d.set_loyalty_abilities(
            "walker",
            vec![LoyaltyAbility {
                variable: None,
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
