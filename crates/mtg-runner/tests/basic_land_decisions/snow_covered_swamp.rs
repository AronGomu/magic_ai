use super::*;
use serde::Deserialize;
use serde_json::{Value, json};

const SNOW: &str = "Snow-Covered Swamp";
const BEARS: &str = "Grizzly Bears";
const SNUFF: &str = "Snuff Out";
const MASSACRE: &str = "Massacre";

fn assert_snow_swamp(view: &View, id: Id, zone: Zone) {
    let card = &view.characteristics[&id];
    assert_eq!(card.name, SNOW);
    assert_eq!(card.zone, zone);
    assert_eq!(card.types, [CardType::Land].into());
    assert_eq!(card.supertypes, ["Basic".into(), "Snow".into()].into());
    assert_eq!(card.subtypes, ["Swamp".into()].into());
    assert!(card.colors.is_empty());
    assert_eq!(view.mana_values[&id], 0);
}

fn land_projection(view: &View, id: Id) -> Value {
    let card = &view.characteristics[&id];
    json!({
        "name": card.name,
        "basic": card.supertypes.contains("Basic"),
        "snow": card.supertypes.contains("Snow"),
        "swamp": card.subtypes.contains("Swamp"),
        "untapped": !object(view, id).tapped,
    })
}

#[test]
fn ordinary_play_and_black_mana_in_both_seats() {
    let defs = turn_scenario_definitions();
    for actor in [A, B] {
        let other = actor.opponent();
        let mut input = setup(&[
            (SNOW, actor, Zone::Hand),
            ("Swamp", actor, Zone::Hand),
            (SNOW, other, Zone::Hand),
        ]);
        input.active = actor;
        let mut game = Game::with_turns(&defs, &input).unwrap();
        let mut decisions = Vec::new();
        let play = |land| Action::PlayLand { land };
        let tap = |source, mana| Action::TapLand { source, mana };

        assert_snow_swamp(&game.observe(actor), Id(1), Zone::Hand);
        assert!(!game.observe(other).characteristics.contains_key(&Id(1)));
        assert_eq!(game.priority_prompt(actor).unwrap().lands, [Id(1), Id(2)]);
        reject(&mut game, actor, play(Id(3)));
        act(&mut game, &mut decisions, actor, play(Id(1)));
        let played = game.observe(actor);
        let land = played.state.public_objects[0].id;
        assert_ne!(land, Id(1));
        assert!(!played.characteristics.contains_key(&Id(1)));
        for seat in [A, B] {
            let view = game.observe(seat);
            assert_snow_swamp(&view, land, Zone::Battlefield);
            assert!(!object(&view, land).tapped);
        }
        assert!(played.stack.is_empty());
        assert_eq!(played.turn.as_ref().unwrap().lands_played, 1);
        reject(&mut game, actor, play(Id(2)));
        reject(&mut game, actor, tap(Id(1), Mana::Black));
        reject(&mut game, actor, tap(land, Mana::Colorless));

        let prompt = game.mana_prompt(actor, land).unwrap();
        assert_eq!(
            (prompt.choices, prompt.amount, prompt.cost),
            (vec![Mana::Black], 1, ManaActivationCost::Tap)
        );
        act(&mut game, &mut decisions, actor, tap(land, Mana::Black));
        let tapped = game.observe(actor);
        assert!(object(&tapped, land).tapped && tapped.stack.is_empty());
        assert_eq!(tapped.mana[actor.index()], payment(Mana::Black));
        assert_eq!(game.decision_actor(), Some(actor));
        reject(&mut game, actor, tap(land, Mana::Black));
        act(&mut game, &mut decisions, actor, Action::Pass);
        assert_eq!(tapped.mana, game.observe(other).mana);
        reject(&mut game, other, play(Id(3)));
        reject(&mut game, other, tap(land, Mana::Black));
        act(&mut game, &mut decisions, other, Action::Pass);
        let combat = game.observe(actor);
        assert_eq!(combat.turn.as_ref().unwrap().step, Step::BeginningCombat);
        assert_eq!(combat.mana, [[0; 6]; 2]);

        let mut recording = verify_case(
            &format!("snow-swamp-play-{actor:?}"),
            &defs,
            input,
            decisions,
            &game,
            [20; 2],
        );
        recording.checkpoints[1].observations[other.index()]
            .characteristics
            .get_mut(&land)
            .unwrap()
            .supertypes
            .remove("Snow");
        assert!(rules::verify(&recording, &defs).is_err());
        record(
            &format!("projection-swamp-play-{actor:?}"),
            &json!({
                "after_play": {"land": land_projection(&played, land), "stack_size": played.stack.len()},
                "rejected": {"second_land": true, "opposing_turn": true},
                "after_tap": {
                    "tapped": object(&tapped, land).tapped,
                    "black": tapped.mana[actor.index()][Mana::Black.index()],
                    "pool": tapped.mana[actor.index()].iter().sum::<u16>(),
                    "stack_size": tapped.stack.len(),
                },
                "empty_at_combat": combat.mana == [[0; 6]; 2],
            }),
        );
    }
}

#[test]
fn fetches_use_the_swamp_subtype_in_both_seats() {
    let defs = turn_scenario_definitions();
    for (fetch, eligible, chosen, mana) in [
        (
            "Bloodstained Mire",
            &[Id(2), Id(3), Id(4)][..],
            Id(2),
            Mana::Black,
        ),
        (
            "Polluted Delta",
            &[Id(2), Id(3), Id(5)][..],
            Id(2),
            Mana::Black,
        ),
        (
            "Marsh Flats",
            &[Id(2), Id(3), Id(6)][..],
            Id(2),
            Mana::Black,
        ),
        (
            "Verdant Catacombs",
            &[Id(2), Id(3), Id(7)][..],
            Id(2),
            Mana::Black,
        ),
        ("Scalding Tarn", &[Id(4), Id(5)][..], Id(4), Mana::Red),
    ] {
        let window = fetch.replace(' ', "-").to_ascii_lowercase();
        for actor in [A, B] {
            let other = actor.opponent();
            let mut input = setup(&[
                (fetch, actor, Zone::Battlefield),
                (SNOW, actor, Zone::Library),
                ("Swamp", actor, Zone::Library),
                ("Mountain", actor, Zone::Library),
                ("Island", actor, Zone::Library),
                ("Plains", actor, Zone::Library),
                ("Forest", actor, Zone::Library),
                (SNOW, other, Zone::Library),
            ]);
            input.active = actor;
            let tape = [0, 1, 2, 0];
            let mut game = Game::with_turns_and_random(&defs, &input, &tape).unwrap();
            let mut decisions = Vec::new();
            act(
                &mut game,
                &mut decisions,
                actor,
                Action::ActivateFetch { source: Id(1) },
            );
            let activated = game.observe(other);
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
            assert_eq!(
                cards.iter().map(|card| card.id).collect::<Vec<_>>(),
                eligible
            );
            assert!(game.resolution_prompt(other).is_err());
            for seat in [A, B] {
                assert!(
                    (2..=8).all(|id| !game.observe(seat).characteristics.contains_key(&Id(id)))
                );
            }
            let select = |id| Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: Some(id) },
            };
            reject(&mut game, other, select(chosen));
            for id in (2..=8).map(Id).filter(|id| !eligible.contains(id)) {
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
            assert!(!land.tapped && resolved.stack.is_empty());
            assert_eq!(resolved.turn.as_ref().unwrap().lands_played, 0);
            assert_eq!(resolved.state.library_sizes[actor.index()], 5);
            assert_eq!(resolved.state.library_sizes[other.index()], 1);
            assert_eq!(game.recorded_random_outcomes(), &tape);
            assert_eq!(game.mana_prompt(actor, land.id).unwrap().choices, [mana]);
            if chosen == Id(2) {
                for seat in [A, B] {
                    assert_snow_swamp(&game.observe(seat), land.id, Zone::Battlefield);
                }
            } else {
                assert_eq!(land.card, "Mountain");
            }

            let mut candidates = cards
                .iter()
                .map(|card| card.card.as_str())
                .collect::<Vec<_>>();
            candidates.sort_unstable();
            record(
                &format!("projection-swamp-{window}-{actor:?}"),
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
                &format!("snow-swamp-{window}-{actor:?}"),
                &defs,
                input,
                decisions,
                &game,
                resolved.state.life,
            );
            recording.case.random_outcomes[0] = 1;
            assert!(rules::verify(&recording, &defs).is_err());
        }
    }
}

#[derive(Deserialize)]
struct Windows {
    snuff_out: Vec<SnuffWindow>,
    massacre: Vec<MassacreWindow>,
}

#[derive(Deserialize)]
struct SnuffWindow {
    name: String,
    caster: Vec<(String, Zone)>,
    opponent: Vec<(String, Zone)>,
    alternative: bool,
    targets: Vec<String>,
    end_zone: Zone,
}

#[derive(Deserialize)]
struct MassacreWindow {
    name: String,
    caster_lands: Vec<String>,
    opponent_lands: Vec<String>,
    alternative: bool,
}

fn windows() -> Windows {
    serde_json::from_str(include_str!(
        "../../../../fixtures/snow-covered-swamp/windows.json"
    ))
    .unwrap()
}

fn public_cards(view: &View, zone: Zone, player: Player) -> Vec<&str> {
    let mut cards = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == zone && o.owner == player)
        .map(|o| o.card.as_str())
        .collect::<Vec<_>>();
    cards.sort_unstable();
    cards
}

#[test]
fn snuff_out_uses_only_the_casters_battlefield_swamp_in_both_seats() {
    let defs = turn_scenario_definitions();
    for window in windows().snuff_out {
        for actor in [A, B] {
            let other = actor.opponent();
            let mut rows = vec![(SNUFF, actor, Zone::Hand)];
            for (player, cards) in [(actor, &window.caster), (other, &window.opponent)] {
                rows.extend(
                    cards
                        .iter()
                        .map(|(name, zone)| (name.as_str(), player, *zone)),
                );
            }
            let mut input = setup(&rows);
            input.active = other;
            let mut game = Game::with_turns(&defs, &input).unwrap();
            let mut decisions = Vec::new();
            act(&mut game, &mut decisions, other, Action::Pass);
            let before = game.observe(actor);
            assert!(!game.observe(other).characteristics.contains_key(&Id(1)));
            let bear = before
                .state
                .public_objects
                .iter()
                .find(|o| o.card == BEARS)
                .unwrap();
            let staged = game.cast_prompt_for_payment(actor, Id(1), true).unwrap();
            assert_eq!(staged.targets, [Target::Object(bear.id)]);
            let target_names = vec![bear.card.as_str()];
            assert_eq!(target_names, window.targets);
            assert_eq!(
                staged.alternative,
                window
                    .alternative
                    .then_some(AlternativePrompt::PayLife { life: 4 })
            );
            let mut projection = json!({
                "targets": target_names, "ready_targets": target_names,
                "alternative": staged.alternative.is_some(),
            });
            let alternative = Action::CastAlternative {
                spell: Id(1),
                target: Target::Object(bear.id),
                alternative: AlternativePayment::PayLife,
            };
            reject(&mut game, other, alternative.clone());
            reject(
                &mut game,
                actor,
                Action::Cast {
                    spell: Id(1),
                    target: Target::Object(bear.id),
                    payment: [0; 6],
                },
            );
            let mut life = [20; 2];
            if window.alternative {
                let black = before
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == "Child of Night")
                    .unwrap();
                reject(
                    &mut game,
                    actor,
                    Action::CastAlternative {
                        spell: Id(1),
                        target: Target::Object(black.id),
                        alternative: AlternativePayment::PayLife,
                    },
                );
                act(&mut game, &mut decisions, actor, alternative.clone());
                reject(&mut game, actor, alternative);
                let announced = game.observe(actor);
                let [spell] = announced.stack.as_slice() else {
                    panic!("expected Snuff Out on stack")
                };
                assert_ne!(spell.object, Id(1));
                assert_eq!(spell.controller, actor);
                assert_eq!(
                    spell.cost_choice,
                    Some(CastCostChoice::Alternative {
                        payment: AlternativePayment::PayLife,
                        life_paid: 4,
                    })
                );
                life[actor.index()] = 16;
                assert_eq!(announced.state.life, life);
                assert_eq!(announced.mana, before.mana);
                assert_eq!(announced.mana_values[&spell.object], 4);
                projection["cast"] = json!({
                    "mana_value": announced.mana_values[&spell.object], "mana_paid": 0, "black_paid": 0,
                    "life_paid": 20 - announced.state.life[actor.index()],
                    "target_controller": if bear.controller == actor { "caster" } else { "opponent" },
                    "stack_size": announced.stack.len(),
                });
                pass_pair(&mut game, &mut decisions);
            } else {
                assert!(game.cast_prompt(actor, Id(1)).is_err());
                reject(&mut game, actor, alternative);
            }
            let after = game.observe(actor);
            let target = after
                .state
                .public_objects
                .iter()
                .find(|o| o.card == BEARS)
                .unwrap();
            assert_eq!(target.zone, window.end_zone);
            assert_eq!(target.id == bear.id, !window.alternative);
            assert_eq!(
                after.state.own_hand.iter().any(|o| o.id == Id(1)),
                !window.alternative
            );
            assert_eq!(
                public_cards(&after, Zone::Graveyard, actor).contains(&SNUFF),
                window.alternative
            );
            assert_eq!(after.state.life, life);
            assert!(after.stack.is_empty());
            let seats = [actor, other];
            projection["settled"] = json!({
                "target_present": target.zone == Zone::Battlefield,
                "target_black": after.characteristics[&target.id].colors.contains(&Color::Black),
                "target_tapped": target.tapped,
                "life": seats.map(|p| after.state.life[p.index()]),
                "graveyard": seats.map(|p| public_cards(&after, Zone::Graveyard, p)),
                "exile": seats.map(|p| public_cards(&after, Zone::Exile, p)),
                "stack_size": after.stack.len(),
            });
            record(
                &format!("projection-swamp-{}-{actor:?}", window.name),
                &projection,
            );
            verify_case(
                &format!("snow-swamp-{}-{actor:?}", window.name),
                &defs,
                input,
                decisions,
                &game,
                life,
            );
        }
    }
}

fn massacre_board(view: &View, actor: Player) -> Value {
    let seats = [actor, actor.opponent()];
    let creatures = seats.map(|player| {
        let mut creatures = view
            .creatures
            .iter()
            .filter_map(|creature| {
                let card = &view.characteristics[&creature.object];
                (card.zone == Zone::Battlefield && card.controller == player).then(|| {
                    format!(
                        "{}:{}/{}/{}",
                        card.name, creature.power, creature.toughness, creature.damage
                    )
                })
            })
            .collect::<Vec<_>>();
        creatures.sort_unstable();
        creatures
    });
    json!({
        "creatures": creatures,
        "graveyards": seats.map(|p| public_cards(view, Zone::Graveyard, p)),
        "life": seats.map(|p| view.state.life[p.index()]),
        "bauble": public_cards(view, Zone::Battlefield, actor.opponent()).iter().filter(|&&c| c == "Mishra's Bauble").count(),
        "stack_size": view.stack.len(),
    })
}

#[test]
fn massacre_requires_your_swamp_and_an_opponents_plains_in_both_seats() {
    let defs = turn_scenario_definitions();
    for window in windows().massacre {
        for actor in [A, B] {
            let other = actor.opponent();
            let mut rows = vec![
                (MASSACRE, actor, Zone::Hand),
                ("Mishra's Bauble", other, Zone::Battlefield),
                ("Ponder", other, Zone::Hand),
            ];
            for (player, lands) in [
                (actor, &window.caster_lands),
                (other, &window.opponent_lands),
            ] {
                rows.extend(
                    [BEARS, "Craw Wurm"]
                        .into_iter()
                        .chain(lands.iter().map(String::as_str))
                        .map(|name| (name, player, Zone::Battlefield)),
                );
            }
            let mut input = setup(&rows);
            input.active = actor;
            let mut game = Game::with_turns(&defs, &input).unwrap();
            let mut decisions = Vec::new();
            let before = game.observe(actor);
            assert!(!game.observe(other).characteristics.contains_key(&Id(1)));
            let prompt = game
                .spell_cast_prompt_for_payment(actor, Id(1), true)
                .unwrap();
            assert_eq!(
                prompt.alternative,
                window.alternative.then_some(AlternativeCastOption {
                    choice: AlternativePrompt::WithoutManaCost,
                    cost: ManaCost::default(),
                })
            );
            let board = massacre_board(&before, actor);
            let mut projection = json!({"initial": {
                "mana_value": before.mana_values[&Id(1)],
                "sorcery": before.characteristics[&Id(1)].types.contains(&CardType::Sorcery),
                "black": before.characteristics[&Id(1)].colors.contains(&Color::Black),
                "alternative": prompt.alternative.is_some(), "state": board,
            }});
            let waiver = Action::CastSpellPaid {
                spell: Id(1),
                payment: CastPayment::Alternative(AlternativePayment::WithoutManaCost),
            };
            reject(&mut game, other, waiver.clone());
            reject(
                &mut game,
                actor,
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0; 6],
                },
            );
            if window.alternative {
                act(&mut game, &mut decisions, actor, waiver.clone());
                reject(&mut game, actor, waiver);
                let announced = game.observe(actor);
                let [spell] = announced.stack.as_slice() else {
                    panic!("expected Massacre on stack")
                };
                assert_ne!(spell.object, Id(1));
                assert_eq!(spell.controller, actor);
                assert!(matches!(spell.kind, SpellKind::Instructions { .. }));
                assert_eq!(
                    spell.cost_choice,
                    Some(CastCostChoice::Alternative {
                        payment: AlternativePayment::WithoutManaCost,
                        life_paid: 0,
                    })
                );
                assert_eq!(announced.mana, before.mana);
                assert_eq!(announced.state.life, [20; 2]);
                projection["cast"] = json!({
                    "mana_value": announced.mana_values[&spell.object], "mana_paid": 0,
                    "alternative": spell.cost_choice.is_some(), "targets": 0,
                });
                pass_pair(&mut game, &mut decisions);
            } else {
                assert!(game.spell_cast_prompt(actor, Id(1)).is_err());
                reject(&mut game, actor, waiver);
                act(&mut game, &mut decisions, actor, Action::Pass);
            }
            let after = game.observe(actor);
            projection["resolved"] = massacre_board(&after, actor);
            if window.alternative {
                assert_eq!(
                    projection["resolved"]["creatures"],
                    json!([["Craw Wurm:4/2/0"], ["Craw Wurm:4/2/0"]])
                );
                assert_eq!(
                    projection["resolved"]["graveyards"],
                    json!([[BEARS, MASSACRE], [BEARS]])
                );
            } else {
                assert_eq!(projection["resolved"], projection["initial"]["state"]);
            }
            assert!(after.stack.is_empty());
            record(
                &format!("projection-swamp-{}-{actor:?}", window.name),
                &projection,
            );
            verify_case(
                &format!("snow-swamp-{}-{actor:?}", window.name),
                &defs,
                input,
                decisions,
                &game,
                [20; 2],
            );
        }
    }
}

#[test]
fn snow_swamp_funds_development_match_and_replays_with_either_human_seat() {
    verify_match(SNOW, Mana::Black);
}
