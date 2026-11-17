//! Authored Siege stack/identity regression, not card qualification.
#[path = "common/m03b.rs"]
mod fixture;
use fixture::{A, B};
use mtg_core::{Zone, game::*};

#[test]
fn host_selected_siege_back_is_counterable_and_replays_to_front_owner_graveyard() {
    let defs = fixture::definitions();
    let (mut game, mut case) = fixture::pending(&defs, false);
    let exiled = game.siege_cast_prompt(A).unwrap().unwrap().card;
    let decision = mtg_runner::choose_decision(
        &game,
        &mut mtg_policy::controlled::ControlledPolicy::new(&defs),
        &mut mtg_policy::WorkBudget { remaining: 10000 },
    )
    .unwrap();
    assert!(matches!(
        decision.action,
        Action::ResolveSiege { cast: true, .. }
    ));
    fixture::apply(&mut game, &mut case, decision.action);
    let spell = game.observe(A).stack[0].object;
    assert_ne!(spell, exiled);
    let back = game
        .observe(A)
        .state
        .public_objects
        .into_iter()
        .find(|o| o.id == spell)
        .unwrap();
    assert_eq!(back.card, "back");
    fixture::apply(&mut game, &mut case, Action::Pass);
    assert_eq!(game.decision_actor(), Some(B));
    let counter = game
        .observe(B)
        .state
        .own_hand
        .into_iter()
        .find(|o| o.card == "counter")
        .unwrap()
        .id;
    fixture::apply(
        &mut game,
        &mut case,
        Action::Cast {
            spell: counter,
            target: Target::Object(spell),
            payment: [0; 6],
        },
    );
    fixture::apply(&mut game, &mut case, Action::Pass);
    fixture::apply(&mut game, &mut case, Action::Pass);
    let record = mtg_replay::rules::execute(&case, &defs).unwrap();
    mtg_replay::rules::verify(&record, &defs).unwrap();
    for view in &record.checkpoints.last().unwrap().observations {
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == "siege" && o.zone == Zone::Graveyard && o.owner == A)
        );
        assert!(!view.state.public_objects.iter().any(|o| o.card == "back"));
    }
}

#[path = "common/m03b_lifecycle.rs"]
mod lifecycle;
#[test]
fn source_leave_reentry_and_destroyed_source_are_replayed_through_host() {
    for transformed in [false, true] {
        lifecycle::reentry_record(transformed);
    }
    lifecycle::destroyed_record();
}
