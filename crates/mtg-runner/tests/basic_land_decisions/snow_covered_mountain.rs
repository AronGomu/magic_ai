use super::*;
use serde_json::{Value, json};

const SNOW: &str = "Snow-Covered Mountain";

fn snow_land(view: &View, id: Id, zone: Zone) -> Value {
    let value = &view.characteristics[&id];
    assert_eq!(value.zone, zone);
    assert_eq!(value.name, SNOW);
    assert_eq!(value.types, [CardType::Land].into());
    assert_eq!(value.supertypes, ["Basic".into(), "Snow".into()].into());
    assert_eq!(value.subtypes, ["Mountain".into()].into());
    assert!(value.colors.is_empty());
    assert_eq!(view.mana_values[&id], 0);
    json!({
        "name": value.name,
        "basic": value.supertypes.contains("Basic"),
        "snow": value.supertypes.contains("Snow"),
        "mountain": value.subtypes.contains("Mountain"),
        "untapped": !object(view, id).tapped,
    })
}

#[test]
fn special_action_red_mana_and_step_expiry_in_both_seats() {
    let defs = turn_scenario_definitions();
    for actor in [A, B] {
        let opponent = actor.opponent();
        let mut input = setup(&[
            (SNOW, actor, Zone::Hand),
            ("Mountain", actor, Zone::Hand),
            (SNOW, opponent, Zone::Hand),
        ]);
        input.active = actor;
        let mut game = Game::with_turns(&defs, &input).unwrap();
        let mut decisions = Vec::new();
        let play = |land| Action::PlayLand { land };
        let tap = |source, mana| Action::TapLand { source, mana };
        let initial = game.observe(actor);
        assert_eq!(initial.characteristics[&Id(1)].zone, Zone::Hand);
        assert!(initial.characteristics[&Id(1)].supertypes.contains("Snow"));
        assert_eq!(
            initial.characteristics[&Id(2)].supertypes,
            ["Basic".into()].into()
        );
        assert!(!game.observe(opponent).characteristics.contains_key(&Id(1)));
        assert_eq!(game.priority_prompt(actor).unwrap().lands, [Id(1), Id(2)]);
        reject(&mut game, actor, play(Id(3)));

        act(&mut game, &mut decisions, actor, play(Id(1)));
        let played = game.observe(actor);
        let land = played.state.public_objects[0].id;
        assert_ne!(land, Id(1));
        assert!(!played.characteristics.contains_key(&Id(1)));
        assert!(!object(&played, land).tapped);
        assert_eq!(played.turn.as_ref().unwrap().lands_played, 1);
        assert_eq!(game.decision_actor(), Some(actor));
        assert!(played.stack.is_empty());
        let characteristics = snow_land(&played, land, Zone::Battlefield);
        assert_eq!(
            characteristics,
            snow_land(&game.observe(opponent), land, Zone::Battlefield)
        );
        reject(&mut game, actor, play(Id(2)));
        reject(&mut game, actor, tap(Id(1), Mana::Red));
        reject(&mut game, actor, tap(land, Mana::Blue));

        let mana = game.mana_prompt(actor, land).unwrap();
        assert_eq!(
            (mana.choices, mana.amount, mana.cost),
            (vec![Mana::Red], 1, ManaActivationCost::Tap)
        );
        act(&mut game, &mut decisions, actor, tap(land, Mana::Red));
        let tapped = game.observe(actor);
        assert!(object(&tapped, land).tapped);
        assert!(tapped.stack.is_empty());
        assert_eq!(game.decision_actor(), Some(actor));
        assert_eq!(tapped.mana[actor.index()], payment(Mana::Red));
        reject(&mut game, actor, tap(land, Mana::Red));
        act(&mut game, &mut decisions, actor, Action::Pass);
        assert_eq!(game.decision_actor(), Some(opponent));
        assert_eq!(game.observe(opponent).mana, tapped.mana);
        reject(&mut game, opponent, play(Id(3)));
        act(&mut game, &mut decisions, opponent, Action::Pass);
        let combat = game.observe(actor);
        assert_eq!(combat.turn.unwrap().step, Step::BeginningCombat);
        assert_eq!(combat.mana, [[0; 6]; 2]);

        let recording = verify_case(
            &format!("snow-play-{actor:?}"),
            &defs,
            input,
            decisions,
            &game,
            [20; 2],
        );
        for seat in [A, B] {
            let mut tampered = recording.clone();
            tampered.checkpoints[1].observations[seat.index()]
                .characteristics
                .get_mut(&land)
                .unwrap()
                .supertypes
                .remove("Snow");
            assert!(rules::verify(&tampered, &defs).is_err());
        }
        record(
            &format!("projection-play-{actor:?}"),
            &json!({
                "after_play": {"land": characteristics, "stack_size": played.stack.len()},
                "rejected": {"second_land": true, "opposing_turn": true},
                "after_tap": {
                    "tapped": object(&tapped, land).tapped,
                    "red": tapped.mana[actor.index()][Mana::Red.index()],
                    "pool": tapped.mana[actor.index()].iter().sum::<u16>(),
                    "stack_size": tapped.stack.len(),
                },
                "empty_at_combat": combat.mana == [[0; 6]; 2],
            }),
        );
    }
}

#[test]
fn fetch_uses_mountain_subtype_preserves_privacy_and_replays_shuffle() {
    let defs = turn_scenario_definitions();
    for (fetch, eligible, chosen) in [
        ("Bloodstained Mire", &[Id(2), Id(3)][..], Id(2)),
        ("Flooded Strand", &[Id(4)][..], Id(4)),
    ] {
        for actor in [A, B] {
            let opponent = actor.opponent();
            let mut input = setup(&[
                (fetch, actor, Zone::Battlefield),
                (SNOW, actor, Zone::Library),
                ("Mountain", actor, Zone::Library),
                ("Island", actor, Zone::Library),
                ("Forest", actor, Zone::Library),
                (SNOW, opponent, Zone::Library),
            ]);
            input.active = actor;
            let mut game = Game::with_turns_and_random(&defs, &input, &[1, 0]).unwrap();
            let mut decisions = Vec::new();
            act(
                &mut game,
                &mut decisions,
                actor,
                Action::ActivateFetch { source: Id(1) },
            );
            let activated = game.observe(opponent);
            let graveyard = &activated.state.public_objects[0];
            assert_eq!(
                (graveyard.card.as_str(), graveyard.zone),
                (fetch, Zone::Graveyard)
            );
            assert_ne!(graveyard.id, Id(1));
            assert_eq!(activated.stack.len(), 1);
            assert_eq!(activated.state.life[actor.index()], 19);
            pass_pair(&mut game, &mut decisions);

            let Some(ResolutionPrompt::SearchLand { cards, .. }) =
                game.resolution_prompt(actor).unwrap()
            else {
                panic!("missing private {fetch} search");
            };
            assert_eq!(cards.iter().map(|c| c.id).collect::<Vec<_>>(), eligible);
            assert!(game.resolution_prompt(opponent).is_err());
            for seat in [A, B] {
                let view = game.observe(seat);
                assert!((2..=6).all(|id| !view.characteristics.contains_key(&Id(id))));
            }
            let select = |id| Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: Some(id) },
            };
            reject(&mut game, opponent, select(chosen));
            reject(&mut game, actor, select(Id(5)));
            reject(&mut game, actor, select(Id(6)));
            if chosen != Id(2) {
                reject(&mut game, actor, select(Id(2)));
            }
            assert!(game.recorded_random_outcomes().is_empty());

            act(&mut game, &mut decisions, actor, select(chosen));
            let resolved = game.observe(actor);
            let land = resolved
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Zone::Battlefield)
                .unwrap();
            assert_eq!(land.owner, actor);
            assert_ne!(land.id, chosen);
            assert!(!land.tapped);
            assert_eq!(resolved.turn.as_ref().unwrap().lands_played, 0);
            assert_eq!(resolved.state.library_sizes[actor.index()], 3);
            assert_eq!(resolved.state.library_sizes[opponent.index()], 1);
            assert!(resolved.stack.is_empty());
            assert_eq!(game.recorded_random_outcomes(), &[1, 0]);
            if chosen == Id(2) {
                let characteristics = snow_land(&resolved, land.id, Zone::Battlefield);
                assert_eq!(
                    characteristics,
                    snow_land(&game.observe(opponent), land.id, Zone::Battlefield)
                );
                assert_eq!(
                    game.mana_prompt(actor, land.id).unwrap().choices,
                    [Mana::Red]
                );
                let mut candidates: Vec<_> = cards.iter().map(|c| c.card.as_str()).collect();
                candidates.sort_unstable();
                record(
                    &format!("projection-fetch-{actor:?}"),
                    &json!({
                        "activation": {
                            "life": activated.state.life[actor.index()],
                            "source_in_graveyard": graveyard.zone == Zone::Graveyard,
                            "stack_size": activated.stack.len(),
                            "library_size": activated.state.library_sizes[actor.index()],
                        },
                        "candidates": candidates,
                        "resolution": {
                            "land": characteristics,
                            "stack_size": resolved.stack.len(),
                            "library_size": resolved.state.library_sizes[actor.index()],
                        },
                    }),
                );
            } else {
                assert_eq!(land.card, "Island");
                assert!(
                    !resolved.characteristics[&land.id]
                        .supertypes
                        .contains("Snow")
                );
            }

            let recording = verify_case(
                &format!("snow-{fetch}-{actor:?}"),
                &defs,
                input,
                decisions,
                &game,
                resolved.state.life,
            );
            let mut tampered = recording;
            tampered.case.random_outcomes[0] = 0;
            assert!(rules::verify(&tampered, &defs).is_err());
        }
    }
}

#[test]
fn subtype_setting_preserves_both_supertypes_and_basic_target_exclusion() {
    use mtg_core::game::{
        continuous::{Selection, StaticEffect},
        layers::Change,
    };

    let mut defs = turn_scenario_definitions();
    defs.set_continuous_effects(
        "Island",
        vec![StaticEffect {
            selection: Selection::Object(Id(1)),
            changes: vec![Change::SetBasicLandTypes([BasicLandType::Island].into())],
        }],
    )
    .unwrap();
    let input = setup(&[
        (SNOW, A, Zone::Battlefield),
        ("Island", A, Zone::Battlefield),
        ("Wasteland", A, Zone::Battlefield),
        ("Volcanic Island", B, Zone::Battlefield),
    ]);
    let mut game = Game::with_turns(&defs, &input).unwrap();
    let view = game.observe(A);
    assert_eq!(
        view.characteristics[&Id(1)].supertypes,
        ["Basic".into(), "Snow".into()].into()
    );
    assert_eq!(
        view.characteristics[&Id(1)].subtypes,
        ["Island".into()].into()
    );
    assert_eq!(game.mana_prompt(A, Id(1)).unwrap().choices, [Mana::Blue]);
    assert_eq!(
        game.activation_prompt(A, Id(3)).unwrap().targets,
        [Target::Object(Id(3)), Target::Object(Id(4))]
    );
    reject(
        &mut game,
        A,
        Action::ActivateLand {
            source: Id(3),
            target: Target::Object(Id(1)),
        },
    );
}

#[test]
fn bot_and_either_human_seat_play_and_fund_from_the_registered_snow_basic() {
    verify_match(SNOW, Mana::Red);
}
