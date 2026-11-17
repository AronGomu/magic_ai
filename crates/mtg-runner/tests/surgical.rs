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

fn case(name: &str) -> Case {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    serde_json::from_slice(
        &std::fs::read(root.join(format!("fixtures/surgical/{name}.json"))).unwrap(),
    )
    .unwrap()
}

#[test]
fn surgical_shared_cases_reexecute_and_reject_private_search_and_payment_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    for name in [
        "surgicalZero",
        "surgicalPartial",
        "surgicalAllBlack",
        "surgicalSelf",
        "surgicalNonbasic",
        "surgicalSingleZero",
        "surgicalLastLife",
        "surgicalTargetGone",
        "surgicalTax",
    ] {
        let case = case(name);
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        let mut old = record.clone();
        old.schema = 29;
        assert!(rules::verify(&old, &defs).is_err());
        if let Some(index) = record.checkpoints.iter().position(|c| {
            matches!(
                c.resolution_prompt,
                Some(ResolutionPrompt::SearchNameAndExile { .. })
            )
        }) {
            let mut changed = record.clone();
            if let Some(ResolutionPrompt::SearchNameAndExile { cards, .. }) =
                &mut changed.checkpoints[index].resolution_prompt
            {
                cards[0].card = "Wrong private card".into();
            }
            assert!(rules::verify(&changed, &defs).is_err());
            let mut changed = record.clone();
            if let Some(ResolutionPrompt::SearchNameAndExile { candidates, .. }) =
                &mut changed.checkpoints[index].resolution_prompt
            {
                candidates.clear();
            }
            assert!(rules::verify(&changed, &defs).is_err());
        }
        if name == "surgicalPartial" {
            let mut changed = record.clone();
            if let Action::CastPaid {
                payment: CastPayment::Phyrexian { life_symbols, .. },
                ..
            } = &mut changed.case.decisions[0].action
            {
                *life_symbols = [0; 5];
            }
            assert!(rules::verify(&changed, &defs).is_err());
        }
    }
}

#[test]
fn policy_targets_opposing_graveyards_from_public_information_then_uses_private_search_prompt() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut actions = vec![];
    let mut views = vec![];
    for hidden in ["Forest", "Island"] {
        let mut initial = case("surgicalPartial").setup.unwrap();
        initial.objects[5].card = hidden.into();
        let mut g = Game::with_turns_and_random(&defs, &initial, &[0]).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 10000 };
        views.push(g.observe(A));
        assert_eq!(
            policy
                .choose(
                    &g.observe(A),
                    Prompt::Priority(&g.priority_prompt(A).unwrap()),
                    &mut budget
                )
                .unwrap(),
            Choice::TargetedCast(Id(1))
        );
        let Choice::Action(action) = policy
            .choose(
                &g.observe(A),
                Prompt::TargetedCast(&g.cast_prompt(A, Id(1)).unwrap()),
                &mut budget,
            )
            .unwrap()
        else {
            panic!()
        };
        assert!(matches!(
            &action,
            Action::CastPaid {
                target: Target::Object(Id(2)),
                payment: CastPayment::Phyrexian { .. },
                ..
            }
        ));
        actions.push(action.clone());
        g.act(A, &action).unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::Pass).unwrap();
        let prompt = g.resolution_prompt(A).unwrap().unwrap();
        let Choice::Action(action) = policy
            .choose(&g.observe(A), Prompt::Resolution(&prompt), &mut budget)
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(
            action,
            Action::Resolve {
                choice: ResolutionChoice::ExileNamed {
                    cards: vec![Id(2), Id(3), Id(4), Id(5)]
                }
            }
        );
        g.act(A, &action).unwrap();
        assert_eq!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == B && o.zone == Zone::Exile)
                .count(),
            4
        );
    }
    assert_eq!(views[0], views[1]);
    assert_eq!(actions[0], actions[1]);
    let mut initial = case("surgicalPartial").setup.unwrap();
    initial.objects[1].owner = A;
    initial.objects[2].owner = A;
    initial.objects.push(SetupObject {
        card: "Swamp".into(),
        owner: A,
        zone: Zone::Battlefield,
    });
    let g = Game::with_turns_and_random(&defs, &initial, &[0]).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    assert_eq!(
        policy
            .choose(
                &g.observe(A),
                Prompt::Priority(&g.priority_prompt(A).unwrap()),
                &mut WorkBudget { remaining: 10000 }
            )
            .unwrap(),
        Choice::Action(Action::Pass)
    );
}
