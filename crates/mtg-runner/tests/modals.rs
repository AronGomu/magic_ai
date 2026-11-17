use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{
    WorkBudget,
    controlled::{ControlledPolicy, Prompt},
};
use mtg_replay::rules::{self, Case};

const CASES: [&str; 11] = [
    include_str!("../../../fixtures/modals/abradeCreature.json"),
    include_str!("../../../fixtures/modals/abradeArtifact.json"),
    include_str!("../../../fixtures/modals/abradeLostTarget.json"),
    include_str!("../../../fixtures/modals/pyroCounterBlue.json"),
    include_str!("../../../fixtures/modals/pyroCounterWrongColor.json"),
    include_str!("../../../fixtures/modals/pyroDestroyBlue.json"),
    include_str!("../../../fixtures/modals/pyroDestroyWrongColorLand.json"),
    include_str!("../../../fixtures/modals/hydroCounterRed.json"),
    include_str!("../../../fixtures/modals/hydroCounterWrongColorCreature.json"),
    include_str!("../../../fixtures/modals/hydroDestroyRed.json"),
    include_str!("../../../fixtures/modals/hydroDestroyWrongColorArtifact.json"),
];
fn modal_index(case: &Case) -> usize {
    case.decisions
        .iter()
        .position(|d| matches!(d.action, Action::CastMode { .. }))
        .unwrap()
}
fn before_cast<'a>(defs: &'a Definitions, case: &Case) -> Game<'a> {
    let mut g = Game::with_turns(defs, case.setup.as_ref().unwrap()).unwrap();
    for d in case.decisions.iter().take(modal_index(case)) {
        g.act(d.actor, &d.action).unwrap();
    }
    g
}
#[test]
fn modal_reference_cases_replay_with_committed_modes_and_expected_outcomes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        let mut g = before_cast(&defs, &case);
        let i = modal_index(&case);
        let action = &case.decisions[i];
        let Action::CastMode { mode, target, .. } = action.action else {
            panic!()
        };
        g.act(action.actor, &action.action).unwrap();
        assert!(
            matches!(g.observe(A).stack.last().unwrap().kind,SpellKind::Modal{mode:m,target:t,..} if m==mode&&t==target)
        );
        for d in &case.decisions[i + 1..] {
            g.act(d.actor, &d.action).unwrap();
        }
        let (card, zone) = match case.name.as_str() {
            "abradeCreature" => ("Grizzly Bears", Zone::Graveyard),
            "abradeArtifact" => ("Mishra's Bauble", Zone::Graveyard),
            "abradeLostTarget" => ("Grizzly Bears", Zone::Exile),
            "pyroCounterBlue" => ("Ponder", Zone::Graveyard),
            "pyroCounterWrongColor" | "hydroCounterRed" => ("Lightning Bolt", Zone::Graveyard),
            "pyroDestroyBlue" => ("Stormchaser's Talent", Zone::Graveyard),
            "pyroDestroyWrongColorLand" => ("Island", Zone::Battlefield),
            "hydroCounterWrongColorCreature" => ("Grizzly Bears", Zone::Battlefield),
            "hydroDestroyRed" => ("Dragon's Rage Channeler", Zone::Graveyard),
            "hydroDestroyWrongColorArtifact" => ("Mishra's Bauble", Zone::Battlefield),
            _ => panic!(),
        };
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == card && o.zone == zone),
            "{}",
            case.name
        );
        let mut corrupted = record.clone();
        let Action::CastMode { mode, .. } = &mut corrupted.case.decisions[i].action else {
            panic!()
        };
        *mode = 1 - *mode;
        assert!(
            rules::verify(&corrupted, &defs).is_err(),
            "unrecorded mode switch accepted: {}",
            case.name
        );
    }
}
#[test]
fn policy_selects_useful_modes_and_passes_instead_of_no_effect_casts() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let mut g = before_cast(&defs, &case);
        let mut policy = ControlledPolicy::new(&defs);
        let d = mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 })
            .unwrap();
        if case.name.contains("WrongColor") {
            assert_eq!(d.action, Action::Pass, "{}", case.name);
        } else {
            assert_eq!(d, case.decisions[modal_index(&case)], "{}", case.name);
        }
    }
}
#[test]
fn policy_does_not_fund_useless_blasts_or_consult_opponents_hand() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut observed = None;
    for secret in ["Lightning Bolt", "Hydroblast", "Force of Will"] {
        let setup = Setup {
            active: A,
            life: [20, 20],
            objects: [
                ("Mountain", A, Zone::Battlefield),
                ("Pyroblast", A, Zone::Hand),
                ("Island", B, Zone::Battlefield),
                (secret, B, Zone::Hand),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        let view = g.observe(A);
        if let Some(before) = &observed {
            assert_eq!(&view, before);
        } else {
            observed = Some(view);
        }
        let mut policy = ControlledPolicy::new(&defs);
        assert_eq!(
            mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 })
                .unwrap()
                .action,
            Action::Pass
        );
        assert_eq!(g.observe(A).mana[0], [0; 6]);
        assert!(
            !g.observe(A)
                .state
                .public_objects
                .iter()
                .find(|o| o.id == Id(1))
                .unwrap()
                .tapped
        );
    }
}
#[test]
fn modal_policy_budget_exhaustion_and_wrong_actor_prompts_do_not_mutate_game() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(CASES[1]).unwrap();
    let mut g = before_cast(&defs, &case);
    let mut budget = WorkBudget { remaining: 10000 };
    mtg_runner::policy_step(&mut g, &mut ControlledPolicy::new(&defs), &mut budget).unwrap();
    let required = 10000 - budget.remaining;
    for remaining in 0..required {
        let mut g = before_cast(&defs, &case);
        let before = g.snapshot().clone();
        assert!(
            mtg_runner::policy_step(
                &mut g,
                &mut ControlledPolicy::new(&defs),
                &mut WorkBudget { remaining }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
    }
    let g = before_cast(&defs, &case);
    let mut p = g.mode_cast_prompt(A, Id(1), 1).unwrap();
    p.actor = B;
    assert!(
        ControlledPolicy::new(&defs)
            .choose(
                &g.observe(A),
                Prompt::ModeCast { mode: 1, cast: &p },
                &mut WorkBudget { remaining: 10000 }
            )
            .is_err()
    );
}
