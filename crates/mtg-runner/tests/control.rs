use mtg_core::{
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
use mtg_replay::rules::{self, Case};
const CASES: [&str; 11] = [
    include_str!("../../../fixtures/control/drakeExchange.json"),
    include_str!("../../../fixtures/control/drakeNoTarget.json"),
    include_str!("../../../fixtures/control/drakeNoCandidates.json"),
    include_str!("../../../fixtures/control/drakeTargetDies.json"),
    include_str!("../../../fixtures/control/drakeSourceDies.json"),
    include_str!("../../../fixtures/control/drakeStifled.json"),
    include_str!("../../../fixtures/control/orbSuppressesOwn.json"),
    include_str!("../../../fixtures/control/orbSuppressesOpponent.json"),
    include_str!("../../../fixtures/control/orbRemovedBeforeEntry.json"),
    include_str!("../../../fixtures/control/orbRemovedAfterEntry.json"),
    include_str!("../../../fixtures/control/orbDoesNotStopTalent.json"),
];
#[test]
fn control_fixtures_replay_and_preserve_exchange_failure_and_suppression_results() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
        for d in &case.decisions {
            g.act(d.actor, &d.action).unwrap();
        }
        let v = g.observe(A);
        if case.name == "orbDoesNotStopTalent" {
            assert!(
                v.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Otter Token")
            );
            continue;
        }
        let drake = v
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Gilded Drake")
            .unwrap();
        let exchange = matches!(
            case.name.as_str(),
            "drakeExchange" | "orbRemovedBeforeEntry"
        );
        let dies = matches!(
            case.name.as_str(),
            "drakeNoTarget" | "drakeNoCandidates" | "drakeTargetDies" | "drakeSourceDies"
        );
        assert_eq!(
            drake.zone,
            if dies {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            },
            "{}",
            case.name
        );
        assert_eq!(drake.owner, A);
        assert_eq!(drake.controller, if exchange { B } else { A });
        if exchange {
            assert!(
                v.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Grizzly Bears" && o.owner == B && o.controller == A)
            );
        }
    }
}
#[test]
fn policy_selects_an_opponents_creature_or_declines_an_empty_optional_request() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in [CASES[0], CASES[2]] {
        let case: Case = serde_json::from_str(source).unwrap();
        let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
        let index = case
            .decisions
            .iter()
            .position(|d| matches!(d.action, Action::ChooseTriggerTarget { .. }))
            .unwrap();
        for d in case.decisions.iter().take(index) {
            g.act(d.actor, &d.action).unwrap();
        }
        let before = g.snapshot().clone();
        assert!(
            mtg_runner::policy_step(
                &mut g,
                &mut ControlledPolicy::new(&defs),
                &mut WorkBudget { remaining: 0 }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
        let decision = mtg_runner::policy_step(
            &mut g,
            &mut ControlledPolicy::new(&defs),
            &mut WorkBudget { remaining: 10000 },
        )
        .unwrap();
        assert_eq!(decision, case.decisions[index]);
    }
}
#[test]
fn replay_rejects_optional_target_and_controller_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(CASES[0]).unwrap();
    let record = rules::execute(&case, &defs).unwrap();
    let mut changed = record.clone();
    let Action::ChooseTriggerTarget { target, .. } = &mut changed.case.decisions[5].action else {
        panic!()
    };
    *target = None;
    assert!(rules::verify(&changed, &defs).is_err());
    let mut changed = record.clone();
    changed.checkpoints.last_mut().unwrap().observations[0]
        .state
        .public_objects
        .iter_mut()
        .find(|o| o.card == "Grizzly Bears")
        .unwrap()
        .controller = B;
    assert!(rules::verify(&changed, &defs).is_err());
    let mut changed = record;
    changed.checkpoints[5]
        .trigger_target_prompt
        .as_mut()
        .unwrap()
        .minimum = 1;
    assert!(rules::verify(&changed, &defs).is_err());
}
