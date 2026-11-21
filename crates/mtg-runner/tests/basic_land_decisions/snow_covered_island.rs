use super::*;
use serde_json::{Value, json};

const SNOW: &str = "Snow-Covered Island";
const BOLT: &str = "Lightning Bolt";
const DAZE: &str = "Daze";

fn assert_snow_island(view: &View, id: Id, zone: Zone) {
    let card = &view.characteristics[&id];
    assert_eq!(card.name, SNOW);
    assert_eq!(card.zone, zone);
    assert_eq!(card.types, [CardType::Land].into());
    assert_eq!(card.supertypes, ["Basic".into(), "Snow".into()].into());
    assert_eq!(card.subtypes, ["Island".into()].into());
    assert!(card.colors.is_empty());
    assert_eq!(view.mana_values[&id], 0);
}

fn land_projection(view: &View, id: Id) -> Value {
    let card = &view.characteristics[&id];
    json!({
        "name": card.name,
        "basic": card.supertypes.contains("Basic"),
        "snow": card.supertypes.contains("Snow"),
        "island": card.subtypes.contains("Island"),
        "untapped": !object(view, id).tapped,
    })
}

#[test]
fn ordinary_land_play_and_intrinsic_blue_mana_replay_in_both_seats() {
    let defs = turn_scenario_definitions();
    for actor in [A, B] {
        let opponent = actor.opponent();
        let mut input = setup(&[
            (SNOW, actor, Zone::Hand),
            ("Island", actor, Zone::Hand),
            (SNOW, opponent, Zone::Hand),
        ]);
        input.active = actor;
        let mut game = Game::with_turns(&defs, &input).unwrap();
        let mut decisions = Vec::new();
        let play = |land| Action::PlayLand { land };
        let tap = |source, mana| Action::TapLand { source, mana };

        assert_snow_island(&game.observe(actor), Id(1), Zone::Hand);
        assert!(!game.observe(opponent).characteristics.contains_key(&Id(1)));
        assert_eq!(game.priority_prompt(actor).unwrap().lands, [Id(1), Id(2)]);
        reject(&mut game, actor, play(Id(3)));

        act(&mut game, &mut decisions, actor, play(Id(1)));
        let played = game.observe(actor);
        let land = played.state.public_objects[0].id;
        assert_ne!(land, Id(1));
        assert!(!played.characteristics.contains_key(&Id(1)));
        for seat in [A, B] {
            let view = game.observe(seat);
            assert_snow_island(&view, land, Zone::Battlefield);
            assert!(!object(&view, land).tapped);
        }
        assert_eq!(played.turn.as_ref().unwrap().lands_played, 1);
        assert_eq!(game.decision_actor(), Some(actor));
        assert!(played.stack.is_empty());
        reject(&mut game, actor, play(Id(2)));
        reject(&mut game, actor, tap(Id(1), Mana::Blue));
        reject(&mut game, actor, tap(land, Mana::Red));

        let prompt = game.mana_prompt(actor, land).unwrap();
        assert_eq!(
            (prompt.choices, prompt.amount, prompt.cost),
            (vec![Mana::Blue], 1, ManaActivationCost::Tap)
        );
        act(&mut game, &mut decisions, actor, tap(land, Mana::Blue));
        let tapped = game.observe(actor);
        assert_eq!(tapped.mana[actor.index()], payment(Mana::Blue));
        assert!(tapped.stack.is_empty());
        assert!(object(&tapped, land).tapped);
        assert_eq!(game.decision_actor(), Some(actor));
        reject(&mut game, actor, tap(land, Mana::Blue));
        act(&mut game, &mut decisions, actor, Action::Pass);
        assert_eq!(game.observe(opponent).mana, tapped.mana);
        reject(&mut game, opponent, play(Id(3)));
        reject(&mut game, opponent, tap(land, Mana::Blue));
        act(&mut game, &mut decisions, opponent, Action::Pass);
        let combat = game.observe(actor);
        assert_eq!(combat.turn.as_ref().unwrap().step, Step::BeginningCombat);
        assert_eq!(combat.mana, [[0; 6]; 2]);

        let recording = verify_case(
            &format!("snow-island-play-{actor:?}"),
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
            &format!("projection-play-{actor:?}-snow-island"),
            &json!({
                "after_play": {"land": land_projection(&played, land), "stack_size": played.stack.len()},
                "rejected": {"second_land": true, "opposing_turn": true},
                "after_tap": {
                    "tapped": object(&tapped, land).tapped,
                    "blue": tapped.mana[actor.index()][Mana::Blue.index()],
                    "pool": tapped.mana[actor.index()].iter().sum::<u16>(),
                    "stack_size": tapped.stack.len(),
                },
                "empty_at_combat": combat.mana == [[0; 6]; 2],
            }),
        );
    }
}

#[test]
fn fetches_use_the_island_subtype_in_each_seat() {
    let defs = turn_scenario_definitions();
    for (fetch, eligible, chosen) in [
        ("Flooded Strand", &[Id(2), Id(3)][..], Id(2)),
        ("Polluted Delta", &[Id(2), Id(3)][..], Id(2)),
        ("Scalding Tarn", &[Id(2), Id(3), Id(4)][..], Id(2)),
        ("Misty Rainforest", &[Id(2), Id(3), Id(5)][..], Id(2)),
        ("Bloodstained Mire", &[Id(4)][..], Id(4)),
    ] {
        let fetch_name = fetch.replace(' ', "-").to_ascii_lowercase();
        for actor in [A, B] {
            let opponent = actor.opponent();
            let mut input = setup(&[
                (fetch, actor, Zone::Battlefield),
                (SNOW, actor, Zone::Library),
                ("Island", actor, Zone::Library),
                ("Snow-Covered Mountain", actor, Zone::Library),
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
            let sacrificed = &activated.state.public_objects[0];
            assert_eq!(
                (sacrificed.card.as_str(), sacrificed.zone),
                (fetch, Zone::Graveyard)
            );
            assert_ne!(sacrificed.id, Id(1));
            assert_eq!(activated.state.life[actor.index()], 19);
            assert_eq!(activated.stack.len(), 1);
            pass_pair(&mut game, &mut decisions);

            let Some(ResolutionPrompt::SearchLand { cards, .. }) =
                game.resolution_prompt(actor).unwrap()
            else {
                panic!("missing private {fetch} search");
            };
            assert_eq!(cards.iter().map(|c| c.id).collect::<Vec<_>>(), eligible);
            assert!(game.resolution_prompt(opponent).is_err());
            for seat in [A, B] {
                assert!(
                    (2..=6).all(|id| !game.observe(seat).characteristics.contains_key(&Id(id)))
                );
            }
            let select = |id| Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: Some(id) },
            };
            reject(&mut game, opponent, select(chosen));
            for id in (2..=6).map(Id).filter(|id| !eligible.contains(id)) {
                reject(&mut game, actor, select(id));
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
                for seat in [A, B] {
                    assert_snow_island(&game.observe(seat), land.id, Zone::Battlefield);
                }
                assert_eq!(
                    game.mana_prompt(actor, land.id).unwrap().choices,
                    [Mana::Blue]
                );
            } else {
                assert_eq!(land.card, "Snow-Covered Mountain");
            }

            let mut candidates: Vec<_> = cards.iter().map(|card| card.card.as_str()).collect();
            candidates.sort_unstable();
            record(
                &format!("projection-{fetch_name}-{actor:?}-snow-island"),
                &json!({
                    "activation": {
                        "life": activated.state.life[actor.index()],
                        "source_in_graveyard": sacrificed.zone == Zone::Graveyard,
                        "stack_size": activated.stack.len(),
                        "library_size": activated.state.library_sizes[actor.index()],
                    },
                    "candidates": candidates,
                    "resolution": {
                        "land": land_projection(&resolved, land.id),
                        "stack_size": resolved.stack.len(),
                        "library_size": resolved.state.library_sizes[actor.index()],
                    },
                }),
            );
            let mut recording = verify_case(
                &format!("snow-island-{fetch_name}-{actor:?}"),
                &defs,
                input,
                decisions,
                &game,
                resolved.state.life,
            );
            recording.case.random_outcomes[0] = 0;
            assert!(rules::verify(&recording, &defs).is_err());
        }
    }
}

#[test]
fn daze_returns_the_tapped_snow_island_in_each_seat() {
    let defs = turn_scenario_definitions();
    for caster in [A, B] {
        let payer = caster.opponent();
        let mut input = setup(&[
            (BOLT, payer, Zone::Hand),
            ("Mountain", payer, Zone::Battlefield),
            ("Island", payer, Zone::Battlefield),
            (DAZE, caster, Zone::Hand),
            (SNOW, caster, Zone::Battlefield),
            ("Snow-Covered Mountain", caster, Zone::Battlefield),
        ]);
        input.active = payer;
        let mut game = Game::with_turns(&defs, &input).unwrap();
        let mut decisions = Vec::new();
        act(
            &mut game,
            &mut decisions,
            payer,
            Action::PayWithManaAbilities {
                action: Box::new(Action::Cast {
                    spell: Id(1),
                    target: Target::Player(caster),
                    payment: payment(Mana::Red),
                }),
                abilities: vec![ManaUse {
                    source: Id(2),
                    mana: Mana::Red,
                }],
            },
        );
        let bolt = game.observe(payer).stack[0].object;
        act(&mut game, &mut decisions, payer, Action::Pass);
        let snow_land = Id(5);
        act(
            &mut game,
            &mut decisions,
            caster,
            Action::TapLand {
                source: snow_land,
                mana: Mana::Blue,
            },
        );
        let before = game.observe(caster);
        assert!(object(&before, snow_land).tapped);
        assert_eq!(
            game.cast_prompt(caster, Id(4)).unwrap().alternative,
            Some(AlternativePrompt::ReturnLand {
                candidates: vec![snow_land],
            })
        );
        let cast_daze = |land| Action::CastAlternative {
            spell: Id(4),
            target: Target::Object(bolt),
            alternative: AlternativePayment::ReturnLand { land },
        };
        reject(&mut game, caster, cast_daze(Id(6)));
        reject(&mut game, caster, cast_daze(Id(3)));
        act(&mut game, &mut decisions, caster, cast_daze(snow_land));
        let cast = game.observe(caster);
        let returned = &cast.state.own_hand[0];
        assert_eq!(cast.state.own_hand.len(), 1);
        assert_eq!(returned.owner, caster);
        assert_ne!(returned.id, snow_land);
        assert!(!cast.characteristics.contains_key(&snow_land));
        assert_snow_island(&cast, returned.id, Zone::Hand);
        let other_view = game.observe(payer);
        assert!(!other_view.characteristics.contains_key(&returned.id));
        assert!(!other_view.characteristics.contains_key(&snow_land));
        assert_eq!(cast.mana[caster.index()], payment(Mana::Blue));
        assert_eq!(cast.stack.len(), 2);
        assert_eq!(cast.stack[0].object, bolt);
        assert_eq!(cast.characteristics[&cast.stack[1].object].name, DAZE);

        pass_pair(&mut game, &mut decisions);
        let Some(ResolutionPrompt::PayMana {
            actor,
            target,
            cost,
            mana_sources,
            ..
        }) = game.resolution_prompt(payer).unwrap()
        else {
            panic!("Daze should offer its tax to Lightning Bolt's controller");
        };
        assert_eq!((actor, target), (payer, bolt));
        assert_eq!(
            cost,
            ManaCost {
                generic: 1,
                ..Default::default()
            }
        );
        assert_eq!(
            mana_sources
                .iter()
                .map(|prompt| prompt.source)
                .collect::<Vec<_>>(),
            [Id(3)]
        );
        let decline = Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        };
        reject(&mut game, caster, decline.clone());
        act(&mut game, &mut decisions, payer, decline);
        let resolved = game.observe(payer);
        assert!(resolved.stack.is_empty());
        assert_eq!(resolved.state.life, [20; 2]);
        let in_graveyard = |name, owner| {
            resolved
                .state
                .public_objects
                .iter()
                .any(|o| o.card == name && o.owner == owner && o.zone == Zone::Graveyard)
        };
        assert!(in_graveyard(BOLT, payer));
        assert!(in_graveyard(DAZE, caster));

        record(
            &format!("projection-daze-{caster:?}-snow-island"),
            &json!({
                "eligible_return": [object(&before, snow_land).card],
                "after_cast": {
                    "returned": returned.card, "new_identity": returned.id != snow_land,
                    "blue_in_pool": cast.mana[caster.index()][Mana::Blue.index()],
                    "stack_size": cast.stack.len(),
                },
                "tax": {"target": cast.characteristics[&target].name, "generic": cost.generic, "paid": false},
                "resolution": {
                    "bolt_in_graveyard": in_graveyard(BOLT, payer),
                    "daze_in_graveyard": in_graveyard(DAZE, caster),
                    "caster_life": resolved.state.life[caster.index()],
                    "stack_size": resolved.stack.len(),
                },
            }),
        );
        verify_case(
            &format!("snow-island-daze-{caster:?}"),
            &defs,
            input,
            decisions,
            &game,
            [20; 2],
        );
    }
}

#[test]
fn registered_snow_island_funds_and_replays_bot_and_either_human_seat() {
    verify_match(SNOW, Mana::Blue);
}
