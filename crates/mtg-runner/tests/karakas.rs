use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    game::*,
};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
use mtg_replay::rules::{self, Case};
fn cases() -> Vec<Case> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/karakas");
    let mut paths: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|p| serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap())
        .collect()
}
#[test]
fn all_karakas_fixtures_repeat_and_replay_bind_legends_and_activation_targets() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = cases();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let r = rules::execute(&case, &defs).unwrap();
        assert_eq!(r.schema, mtg_replay::rules::SCHEMA_VERSION);
        assert_eq!(r, rules::execute(&case, &defs).unwrap());
        rules::verify(&r, &defs).unwrap();
        if r.checkpoints.iter().any(|c| c.legend_prompt.is_some()) {
            let mut bad = r.clone();
            let c = bad
                .checkpoints
                .iter_mut()
                .find(|c| c.legend_prompt.is_some())
                .unwrap();
            assert!(c.priority_prompt.is_none());
            c.legend_prompt.as_mut().unwrap().candidates.clear();
            assert!(rules::verify(&bad, &defs).is_err());
        }
        if r.checkpoints
            .iter()
            .any(|c| !c.activation_prompts.is_empty())
        {
            let mut bad = r.clone();
            bad.checkpoints
                .iter_mut()
                .find(|c| !c.activation_prompts.is_empty())
                .unwrap()
                .activation_prompts[0]
                .targets
                .clear();
            assert!(rules::verify(&bad, &defs).is_err());
        }
    }
}
#[test]
fn policy_uses_bounce_targets_and_chooses_untapped_legend_with_bounded_work() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut policy = ControlledPolicy::new(&defs);
    let case = cases()
        .into_iter()
        .find(|c| c.name == "karakasBounceEnemy")
        .unwrap();
    let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    let p = g.priority_prompt(A).unwrap();
    assert_eq!(
        policy
            .choose(
                &g.observe(A),
                Prompt::Priority(&p),
                &mut WorkBudget { remaining: 10000 }
            )
            .unwrap(),
        Choice::AbilitySource(Id(1))
    );
    let a = g.activation_prompt(A, Id(1)).unwrap();
    assert_eq!(
        policy
            .choose(
                &g.observe(A),
                Prompt::Activation(&a),
                &mut WorkBudget { remaining: 10000 }
            )
            .unwrap(),
        Choice::Action(Action::ActivateLand {
            source: Id(1),
            target: Target::Object(Id(2))
        })
    );
    mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    assert_eq!(g.observe(A).stack.len(), 1);
    let case = cases()
        .into_iter()
        .find(|c| c.name == "karakasLegendNew")
        .unwrap();
    let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    for d in &case.decisions[..2] {
        g.act(d.actor, &d.action).unwrap();
    }
    let p = g.legend_prompt(A).unwrap().unwrap();
    let view = g.observe(A);
    assert!(
        policy
            .choose(&view, Prompt::Legend(&p), &mut WorkBudget { remaining: 0 })
            .is_err()
    );
    assert!(
        policy
            .choose(
                &g.observe(B),
                Prompt::Legend(&p),
                &mut WorkBudget { remaining: 10000 }
            )
            .is_err()
    );
    let decision =
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    assert_eq!(decision.action, Action::KeepLegend { object: Id(3) });
}
#[test]
fn printed_legendary_metadata_is_part_of_definition_fingerprint() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let case = cases().remove(0);
    let r = rules::execute(&case, &defs).unwrap();
    defs.mark_legendary("Grizzly Bears").unwrap();
    assert!(
        rules::verify(&r, &defs)
            .unwrap_err()
            .contains("incompatible")
    );
}
