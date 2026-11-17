use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    game::*,
};
use mtg_policy::{
    WorkBudget,
    controlled::{ControlledPolicy, Prompt},
};
use mtg_replay::rules::{self, Case};

const CASES: [&str; 8] = [
    include_str!("../../../fixtures/replicate/consignZero.json"),
    include_str!("../../../fixtures/replicate/consignTrigger.json"),
    include_str!("../../../fixtures/replicate/consignCopyKeep.json"),
    include_str!("../../../fixtures/replicate/consignRetarget.json"),
    include_str!("../../../fixtures/replicate/consignTwoCopies.json"),
    include_str!("../../../fixtures/replicate/consignOriginalGone.json"),
    include_str!("../../../fixtures/replicate/consignCopyCountered.json"),
    include_str!("../../../fixtures/replicate/consignResolvingTrigger.json"),
];

#[test]
fn replicate_fixtures_replay_identically_and_verify_pending_choices_and_copy_identity() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(
            serde_json::to_vec(&record).unwrap(),
            serde_json::to_vec(&rules::execute(&case, &defs).unwrap()).unwrap()
        );
        let mut changed = record.clone();
        changed.schema = 20;
        assert!(rules::verify(&changed, &defs).is_err());
        let mut changed = record.clone();
        let prompt = changed
            .checkpoints
            .iter_mut()
            .flat_map(|c| &mut c.cast_prompts)
            .find(|p| p.replicate.is_some())
            .unwrap();
        prompt.targets.push(Target::Object(Id(999)));
        assert!(rules::verify(&changed, &defs).is_err());
        if let Some(index) = record.checkpoints.iter().position(|c| {
            matches!(
                c.resolution_prompt,
                Some(ResolutionPrompt::CopyTarget { .. })
            )
        }) {
            let mut changed = record.clone();
            let Some(ResolutionPrompt::CopyTarget { targets, .. }) =
                &mut changed.checkpoints[index].resolution_prompt
            else {
                panic!()
            };
            targets.push(Target::Object(Id(999)));
            assert!(rules::verify(&changed, &defs).is_err());
            let mut changed = record.clone();
            let Some(ResolutionPrompt::CopyTarget { original, .. }) =
                &mut changed.checkpoints[index].resolution_prompt
            else {
                panic!()
            };
            original.controller = B;
            assert!(rules::verify(&changed, &defs).is_err());
            let mut changed = record;
            let copy = changed
                .checkpoints
                .iter_mut()
                .flat_map(|c| &mut c.observations[0].state.public_objects)
                .find(|o| o.spell_copy)
                .unwrap();
            copy.spell_copy = false;
            assert!(rules::verify(&changed, &defs).is_err());
        }
    }
}

#[test]
fn policy_pays_for_a_useful_copy_and_retargets_it_without_hidden_information() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(CASES[3]).unwrap();
    let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    for d in &case.decisions[..5] {
        g.act(d.actor, &d.action).unwrap();
    }
    let mut policy = ControlledPolicy::new(&defs);
    let before = g.snapshot().clone();
    assert!(
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 0 }).is_err()
    );
    assert_eq!(g.snapshot(), &before);
    let mut budget = WorkBudget { remaining: 10000 };
    let decision = mtg_runner::policy_step(&mut g, &mut policy, &mut budget).unwrap();
    assert!(matches!(
        decision.action,
        Action::CastReplicate {
            times: 1,
            target: Target::Object(Id(7)),
            payment: [0, 1, 0, 1, 0, 0],
            ..
        }
    ));
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
    let p = g.resolution_prompt(A).unwrap().unwrap();
    assert!(
        policy
            .choose(&g.observe(B), Prompt::Resolution(&p), &mut budget)
            .is_err()
    );
    let before = g.snapshot().clone();
    assert!(
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 0 }).is_err()
    );
    assert_eq!(g.snapshot(), &before);
    let copy = mtg_runner::policy_step(&mut g, &mut policy, &mut budget).unwrap();
    assert_eq!(
        copy.action,
        Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(Id(8)))
            }
        }
    );
    for _ in 0..4 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
    assert!(g.observe(A).stack.is_empty());
}

#[test]
fn policy_does_not_fund_consign_against_only_an_activated_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(CASES[0]).unwrap();
    let mut input = case.setup.unwrap();
    input.objects[0].zone = mtg_core::Zone::Battlefield;
    input.objects[1].zone = mtg_core::Zone::Graveyard;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(
        B,
        &Action::ActivateArtifact {
            source: Id(1),
            target: A,
        },
    )
    .unwrap();
    g.act(B, &Action::Pass).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let decision =
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    assert_eq!(decision.action, Action::Pass);
    assert_eq!(g.observe(A).mana[0], [0; 6]);
}
