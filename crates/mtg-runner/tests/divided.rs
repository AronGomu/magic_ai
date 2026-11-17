use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
use mtg_replay::rules::{self, Case};
const CASES: [&str; 11] = [
    include_str!("../../../fixtures/divided/pyroOneTarget.json"),
    include_str!("../../../fixtures/divided/pyroSplit.json"),
    include_str!("../../../fixtures/divided/pyroFour.json"),
    include_str!("../../../fixtures/divided/pyroZeroTargets.json"),
    include_str!("../../../fixtures/divided/pyroNoCandidates.json"),
    include_str!("../../../fixtures/divided/pyroMana.json"),
    include_str!("../../../fixtures/divided/pyroPartialGone.json"),
    include_str!("../../../fixtures/divided/pyroAllGone.json"),
    include_str!("../../../fixtures/divided/pyroCountered.json"),
    include_str!("../../../fixtures/divided/pyroFriendly.json"),
    include_str!("../../../fixtures/divided/pyroOpponentTurn.json"),
];
#[test]
fn divided_cases_preserve_committed_allocations_and_replay_byte_for_byte() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(
            serde_json::to_vec(&record).unwrap(),
            serde_json::to_vec(&rules::execute(&case, &defs).unwrap()).unwrap()
        );
        let index = case
            .decisions
            .iter()
            .position(|d| matches!(d.action, Action::CastDividedDamage { .. }))
            .unwrap();
        let Action::CastDividedDamage { assignments, .. } = &case.decisions[index].action else {
            panic!()
        };
        assert_eq!(
            record.checkpoints[index + 1].observations[0].stack[0].kind,
            SpellKind::DividedCreatureDamage {
                assignments: assignments.clone()
            }
        );
        let mut changed = record.clone();
        changed.checkpoints[index]
            .priority_prompt
            .as_mut()
            .unwrap()
            .divided_damage_spells
            .clear();
        assert!(rules::verify(&changed, &defs).is_err());
        let mut changed = record;
        changed.checkpoints[index + 1].observations[0].stack[0].kind =
            SpellKind::DividedCreatureDamage {
                assignments: vec![DamageAllocation {
                    target: Id(999),
                    amount: 4,
                }],
            };
        assert!(rules::verify(&changed, &defs).is_err());
    }
}
fn setup(owner: mtg_core::Player) -> Setup {
    Setup {
        active: A,
        life: [1, 20],
        objects: [
            ("Pyrokinesis", A, Zone::Hand),
            ("Lightning Bolt", A, Zone::Hand),
            ("Grizzly Bears", owner, Zone::Battlefield),
            ("Grizzly Bears", owner, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}
#[test]
fn policy_uses_the_division_prompt_and_cheap_lethal_allocations() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(B)).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let p = g.divided_damage_prompt(A, Id(1)).unwrap();
    let before = g.snapshot().clone();
    assert!(
        policy
            .choose(
                &g.observe(A),
                Prompt::DividedDamage(&p),
                &mut WorkBudget { remaining: 0 }
            )
            .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    assert!(
        policy
            .choose(
                &g.observe(B),
                Prompt::DividedDamage(&p),
                &mut WorkBudget { remaining: 10000 }
            )
            .is_err()
    );
    let decision =
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    assert_eq!(
        decision.action,
        Action::CastDividedDamage {
            spell: Id(1),
            assignments: vec![
                DamageAllocation {
                    target: Id(3),
                    amount: 2
                },
                DamageAllocation {
                    target: Id(4),
                    amount: 2
                }
            ],
            payment: CastPayment::Alternative(AlternativePayment::ExileCard { card: Id(2) })
        }
    );
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
    assert!(g.observe(A).creatures.is_empty());
    assert_eq!(g.observe(A).state.life, [1, 20]);
}
#[test]
fn policy_does_not_choose_friendly_or_zero_target_divided_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    for empty in [false, true] {
        let mut input = setup(A);
        if empty {
            input.objects.truncate(2);
        }
        let g = Game::with_turns(&defs, &input).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let p = g.priority_prompt(A).unwrap();
        assert_eq!(
            policy
                .choose(
                    &g.observe(A),
                    Prompt::Priority(&p),
                    &mut WorkBudget { remaining: 10000 }
                )
                .unwrap(),
            Choice::Action(Action::Pass)
        );
        let p = g.divided_damage_prompt(A, Id(1)).unwrap();
        assert_eq!(
            policy
                .choose(
                    &g.observe(A),
                    Prompt::DividedDamage(&p),
                    &mut WorkBudget { remaining: 10000 }
                )
                .unwrap(),
            Choice::Action(Action::Pass)
        );
    }
}
