//! Authored real-action lifecycle recordings, shared by runner and desktop replay.
#[allow(dead_code)]
#[path = "m03b.rs"]
mod fixture;
use fixture::{A, B};
use mtg_core::{Zone, game::*};

fn lifecycle_definitions() -> Definitions {
    let mut defs = fixture::definitions();
    defs.insert(
        "bounce".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
        },
    );
    defs
}
fn pass_pair(game: &mut Game<'_>, case: &mut mtg_replay::rules::Case) {
    fixture::apply(game, case, Action::Pass);
    fixture::apply(game, case, Action::Pass);
}
fn bounce(game: &mut Game<'_>, case: &mut mtg_replay::rules::Case, target: mtg_core::ObjectId) {
    if game.decision_actor() == Some(A) {
        fixture::apply(game, case, Action::Pass);
    }
    assert_eq!(game.decision_actor(), Some(B));
    let source = game
        .observe(B)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == "bounce")
        .unwrap()
        .id;
    let prompt = game.cast_prompt(B, source).unwrap();
    assert!(prompt.targets.contains(&Target::Object(target)));
    fixture::apply(
        game,
        case,
        Action::Cast {
            spell: source,
            target: Target::Object(target),
            payment: [0; 6],
        },
    );
    pass_pair(game, case);
}
pub fn reentry_record(transformed: bool) -> mtg_replay::rules::Recording {
    let defs = lifecycle_definitions();
    let mut case = fixture::case(false);
    case.setup.as_mut().unwrap().objects.push(SetupObject {
        card: "bounce".into(),
        owner: B,
        zone: Zone::Hand,
    });
    let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    let original = mtg_core::ObjectId(2);
    assert_eq!(game.observe(A).battles[0].protector, B);
    fixture::apply(
        &mut game,
        &mut case,
        Action::Cast {
            spell: mtg_core::ObjectId(1),
            target: Target::Object(original),
            payment: [0; 6],
        },
    );
    pass_pair(&mut game, &mut case);
    assert_eq!(game.observe(A).battles[0].defense, 0);
    assert!(game.observe(A).stack[0].kind.is_triggered_ability());
    let target = if transformed {
        pass_pair(&mut game, &mut case);
        let selected = mtg_runner::choose_decision(
            &game,
            &mut mtg_policy::controlled::ControlledPolicy::new(&defs),
            &mut mtg_policy::WorkBudget { remaining: 100000 },
        )
        .unwrap();
        assert!(matches!(
            selected.action,
            Action::ResolveSiege { cast: true, .. }
        ));
        fixture::apply(&mut game, &mut case, selected.action);
        let stacked_back = game.observe(A).stack[0].object;
        pass_pair(&mut game, &mut case);
        let back = game
            .observe(A)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == "back" && o.zone == Zone::Battlefield)
            .unwrap()
            .id;
        assert_ne!(
            back, stacked_back,
            "stack-to-battlefield creates a fresh identity"
        );
        back
    } else {
        original
    };
    bounce(&mut game, &mut case, target);
    if !transformed {
        // The real defeat trigger remains, but must not exile/recast the
        // fresh hand identity after the original source has disappeared.
        assert!(
            game.observe(A)
                .stack
                .iter()
                .any(|s| s.kind.is_triggered_ability())
        );
        pass_pair(&mut game, &mut case);
    }
    assert!(game.siege_cast_prompt(A).unwrap().is_none());
    assert!(game.observe(A).stack.is_empty());
    let returned = game
        .observe(A)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == "siege")
        .unwrap()
        .id;
    assert_ne!(returned, original);
    assert_ne!(returned, target);
    if game.decision_actor() != Some(A) {
        fixture::apply(&mut game, &mut case, Action::Pass);
    }
    let prompt = game.spell_cast_prompt(A, returned).unwrap();
    assert!(prompt.cost.is_zero());
    fixture::apply(
        &mut game,
        &mut case,
        Action::CastSpell {
            spell: returned,
            payment: [0; 6],
        },
    );
    pass_pair(&mut game, &mut case);
    let views = [game.observe(A), game.observe(B)];
    for view in &views {
        assert_eq!(view.battles.len(), 1);
        assert_eq!(view.battles[0].defense, 3);
        assert_eq!(view.battles[0].protector, B);
        assert_ne!(view.battles[0].object, original);
        assert_ne!(view.battles[0].object, returned);
    }
    let record = mtg_replay::rules::execute(&case, &defs).unwrap();
    mtg_replay::rules::verify(&record, &defs).unwrap();
    assert_eq!(record.checkpoints.last().unwrap().observations, views);
    let encoded = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&encoded).unwrap();
    mtg_replay::rules::verify(&decoded, &defs).unwrap();
    assert_eq!(record, decoded);
    record
}

pub fn destroyed_record() -> mtg_replay::rules::Recording {
    let mut defs = lifecycle_definitions();
    let Definition::Siege { cost, .. } = defs.get_mut("siege").unwrap() else {
        unreachable!()
    };
    // Honest authored red front, so the existing color-specific destruction
    // effect can kill the real battle; no battlefield mutation/test-only action.
    cost.required[3] = 1;
    defs.insert(
        "destroy-red".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::DestroyIfColor { color: Color::Red },
        },
    );
    let mut case = fixture::case(false);
    case.setup.as_mut().unwrap().objects.push(SetupObject {
        card: "destroy-red".into(),
        owner: B,
        zone: Zone::Hand,
    });
    let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    let original = mtg_core::ObjectId(2);
    fixture::apply(
        &mut game,
        &mut case,
        Action::Cast {
            spell: mtg_core::ObjectId(1),
            target: Target::Object(original),
            payment: [0; 6],
        },
    );
    pass_pair(&mut game, &mut case);
    fixture::apply(&mut game, &mut case, Action::Pass);
    assert_eq!(game.decision_actor(), Some(B));
    let source = game
        .observe(B)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == "destroy-red")
        .unwrap()
        .id;
    assert!(
        game.cast_prompt(B, source)
            .unwrap()
            .targets
            .contains(&Target::Object(original))
    );
    fixture::apply(
        &mut game,
        &mut case,
        Action::Cast {
            spell: source,
            target: Target::Object(original),
            payment: [0; 6],
        },
    );
    pass_pair(&mut game, &mut case);
    for actor in [A, B] {
        let view = game.observe(actor);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == "siege" && o.owner == A && o.zone == Zone::Graveyard)
        );
        assert!(view.stack.iter().any(|s| s.kind.is_triggered_ability()));
    }
    pass_pair(&mut game, &mut case);
    assert!(game.siege_cast_prompt(A).unwrap().is_none());
    assert!(game.observe(A).stack.is_empty());
    let record = mtg_replay::rules::execute(&case, &defs).unwrap();
    mtg_replay::rules::verify(&record, &defs).unwrap();
    assert!(
        record
            .checkpoints
            .iter()
            .all(|c| c.siege_cast_prompt.is_none())
    );
    for view in &record.checkpoints.last().unwrap().observations {
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == "siege" && o.owner == A && o.zone == Zone::Graveyard)
        );
        assert!(!view.state.public_objects.iter().any(|o| o.card == "back"));
    }
    record
}
