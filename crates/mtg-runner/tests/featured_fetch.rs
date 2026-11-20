use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{continuous::Selection, continuous::StaticEffect, layers::Change, *},
};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::json;

#[path = "common/library_search.rs"]
mod library_search;

#[path = "common/featured_fetch_window.rs"]
mod search_window;

#[derive(Deserialize)]
struct Input {
    library: Vec<String>,
    choose: String,
    fetches: Vec<Fetch>,
}
#[derive(Deserialize)]
struct Fetch {
    ticket: String,
    name: String,
    candidates: Vec<String>,
}

fn input() -> Input {
    serde_json::from_str(include_str!("../../../fixtures/featured-fetch/search.json")).unwrap()
}
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn case(name: String, active: Player, objects: Vec<SetupObject>, tape: Vec<u64>) -> Case {
    Case {
        schema: 5,
        flow: Flow::Turns,
        name,
        source: Source {
            engine: "project".into(),
            revision: "MagicCompRules-20261106".into(),
            file: "fixtures/featured-fetch/search.json".into(),
            method: "Featured fetch activation, search, shuffle and entry boundaries".into(),
            license: "project".into(),
        },
        setup: Some(Setup {
            active,
            life: [20; 2],
            objects,
        }),
        opening: None,
        random_outcomes: tape,
        decisions: vec![],
        assertions: vec![],
    }
}
fn start<'a>(defs: &'a Definitions, case: &Case) -> Game<'a> {
    Game::with_turns_and_random(defs, case.setup.as_ref().unwrap(), &case.random_outcomes).unwrap()
}
fn act(game: &mut Game<'_>, case: &mut Case, action: Action) {
    let actor = game.decision_actor().unwrap();
    game.act(actor, &action).unwrap();
    case.decisions.push(Decision { actor, action });
}
fn passes(game: &mut Game<'_>, case: &mut Case) {
    act(game, case, Action::Pass);
    act(game, case, Action::Pass);
}
fn resolve(card: Option<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::SearchLand { card },
    }
}
fn rejected(game: &mut Game<'_>, actor: Player, action: &Action) -> Error {
    let before = game.snapshot().clone();
    let views = [game.observe(Player::One), game.observe(Player::Two)];
    let error = game.act(actor, action).expect_err("decision must fail");
    assert_eq!(game.snapshot(), &before);
    assert_eq!(
        views,
        [game.observe(Player::One), game.observe(Player::Two)]
    );
    error
}
fn verify(game: &Game<'_>, case: &Case, defs: &Definitions) -> rules::Recording {
    let view = game.observe(Player::One);
    let mut case = case.clone();
    case.assertions.push(Expected {
        checkpoint: case.decisions.len(),
        life: view.state.life,
        stack_size: view.stack.len(),
        progress: view.progress,
        step: None,
        creatures: None,
        hand_sizes: None,
        library_sizes: Some(view.state.library_sizes),
    });
    let first = rules::execute(&case, defs).unwrap();
    assert_eq!(first, rules::execute(&case, defs).unwrap());
    rules::verify(&first, defs).unwrap();
    first
}

#[test]
fn featured_search_compares_private_choice_and_shuffle_for_every_name_and_seat() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = input();
    for fetch in &input.fetches {
        for actor in [Player::One, Player::Two] {
            for decline in [false, true] {
                let branch = if decline { "decline" } else { "falls" };
                let scenario = format!("{}-{branch}", fetch.ticket);
                let mut objects = vec![object(&fetch.name, actor, Zone::Battlefield)];
                objects.extend(
                    input
                        .library
                        .iter()
                        .map(|n| object(n, actor, Zone::Library)),
                );
                // An otherwise legal land from the other seat must never appear.
                objects.push(object("Volcanic Island", actor.opponent(), Zone::Library));
                let foreign_land = Id(objects.len() as u64);
                let tape_len = input.library.len() - if decline { 1 } else { 2 };
                let mut case = case(scenario.clone(), actor, objects, vec![0; tape_len]);
                let mut game = start(&defs, &case);
                assert_eq!(game.priority_prompt(actor).unwrap().fetch_sources, [Id(1)]);
                act(
                    &mut game,
                    &mut case,
                    Action::ActivateFetch { source: Id(1) },
                );
                let activated = game.observe(actor);
                let source = &activated.state.public_objects[0];
                assert_eq!(source.card, fetch.name);
                assert_eq!(source.zone, Zone::Graveyard);
                assert_ne!(source.id, Id(1));
                assert!(!source.tapped);
                assert_ne!(source.id, activated.stack[0].object);
                assert_eq!(activated.stack.len(), 1);
                assert_eq!(activated.state.life[actor.index()], 19);
                assert_eq!(activated.state.life[actor.opponent().index()], 20);
                assert_eq!(
                    activated.state.library_sizes[actor.index()],
                    input.library.len()
                );
                assert!(game.resolution_prompt(actor).unwrap().is_none());

                passes(&mut game, &mut case);
                let search_checkpoint = case.decisions.len();
                assert!(game.resolution_prompt(actor.opponent()).is_err());
                let ResolutionPrompt::SearchLand {
                    cards,
                    actor: chooser,
                    ..
                } = game.resolution_prompt(actor).unwrap().unwrap()
                else {
                    panic!("missing search for {scenario}");
                };
                assert_eq!(chooser, actor);
                assert_eq!(
                    cards.iter().map(|o| &o.card).collect::<Vec<_>>(),
                    fetch.candidates.iter().collect::<Vec<_>>()
                );
                let public = std::slice::from_ref(source);
                for observer in [actor, actor.opponent()] {
                    let view = game.observe(observer);
                    for id in (2..=foreign_land.0).map(Id) {
                        assert!(!view.characteristics.contains_key(&id));
                    }
                    assert!(view.state.own_hand.is_empty());
                    assert_eq!(view.state.public_objects, public);
                }
                let selected = cards.iter().find(|c| c.card == input.choose).unwrap().id;
                rejected(&mut game, actor, &resolve(Some(Id(3)))); // Lightning Bolt
                rejected(&mut game, actor, &resolve(Some(foreign_land)));
                rejected(&mut game, actor.opponent(), &resolve(Some(selected)));
                rejected(&mut game, actor, &Action::Pass);

                let mut bot = start(&defs, &case);
                for d in &case.decisions {
                    bot.act(d.actor, &d.action).unwrap();
                }
                let bot_decision = mtg_runner::policy_step(
                    &mut bot,
                    &mut GeneralistPolicy::new(&defs),
                    &mut WorkBudget { remaining: 1000 },
                )
                .unwrap();
                assert_eq!(bot_decision.actor, actor);
                assert_eq!(bot_decision.action, resolve(Some(Id(2)))); // Volcanic Island
                let dual = bot
                    .observe(actor)
                    .state
                    .public_objects
                    .into_iter()
                    .find(|o| o.zone == Zone::Battlefield)
                    .unwrap();
                assert_eq!(dual.card, "Volcanic Island");
                assert!(!dual.tapped);

                act(
                    &mut game,
                    &mut case,
                    resolve((!decline).then_some(selected)),
                );
                assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
                let entry = game.observe(actor);
                let battlefield: Vec<_> = entry
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == Zone::Battlefield)
                    .collect();
                let mut surveil = None;
                let mut expected_order: Vec<_> = input
                    .library
                    .iter()
                    .filter(|name| decline || **name != input.choose)
                    .cloned()
                    .collect();
                expected_order.rotate_left(1);
                assert_eq!(entry.turn.unwrap().lands_played, 0);
                if decline {
                    assert!(battlefield.is_empty());
                    assert!(entry.stack.is_empty());
                } else {
                    assert_eq!(battlefield.len(), 1);
                    assert_eq!(battlefield[0].card, input.choose);
                    assert!(battlefield[0].tapped);
                    assert_ne!(battlefield[0].id, selected);
                    assert_eq!(entry.stack.len(), 1);
                    assert!(matches!(
                        &entry.stack[0].kind,
                        SpellKind::TriggeredAbility { source, source_card, .. }
                            if *source == battlefield[0].id && source_card == &input.choose
                    ));
                    passes(&mut game, &mut case);
                    assert!(game.resolution_prompt(actor.opponent()).is_err());
                    let ResolutionPrompt::Surveil { cards, .. } =
                        game.resolution_prompt(actor).unwrap().unwrap()
                    else {
                        panic!("Falls trigger did not request surveil");
                    };
                    assert_eq!(cards.len(), 1);
                    assert_eq!(cards[0].card, expected_order[0]);
                    surveil = Some(vec![cards[0].card.clone()]);
                    let choice = Action::Resolve {
                        choice: ResolutionChoice::Surveil {
                            graveyard: vec![],
                            top: vec![cards[0].id],
                        },
                    };
                    rejected(&mut game, actor.opponent(), &choice);
                    act(&mut game, &mut case, choice);
                }
                assert!(game.observe(actor).stack.is_empty());
                let snapshot = serde_json::to_value(game.snapshot()).unwrap();
                let queue = snapshot["turn"]["libraries"][actor.index()]
                    .as_array()
                    .unwrap();
                let library: Vec<_> = queue
                    .iter()
                    .map(|id| input.library[id.as_u64().unwrap() as usize - 2].clone())
                    .collect();
                assert_eq!(library, expected_order);

                let recording = verify(&game, &case, &defs);
                let checkpoint = &recording.checkpoints[search_checkpoint];
                assert!(
                    matches!(checkpoint.resolution_prompt, Some(ResolutionPrompt::SearchLand { actor: a, .. }) if a == actor)
                );
                for observation in &checkpoint.observations {
                    assert_eq!(observation.state.public_objects, public);
                }
                if let Some(dir) = std::env::var_os("MAGIC_AI_FEATURED_FETCH_RECORDINGS") {
                    std::fs::write(
                        std::path::Path::new(&dir).join(format!("{scenario}-{actor:?}.json")),
                        serde_json::to_vec_pretty(&recording).unwrap(),
                    )
                    .unwrap();
                }
                if let Some(dir) = std::env::var_os("MAGIC_AI_FEATURED_FETCH_PROJECTIONS")
                    && actor == Player::One
                {
                    let mut sorted: Vec<_> = cards.iter().map(|c| &c.card).collect();
                    sorted.sort();
                    let mut projection = json!({
                        "activation": [19, 20, activated.stack.len(), [source.card], activated.state.library_sizes[0]],
                        "candidates": sorted,
                        "selected": (!decline).then_some(&input.choose),
                        "shuffle_calls": 1,
                        "entry_stack": entry.stack.len(),
                        "battlefield": battlefield.iter().map(|o| format!("{}|{}", o.card, o.tapped)).collect::<Vec<_>>(),
                        "library": library
                    });
                    if let Some(cards) = surveil {
                        projection["surveil"] = json!(cards);
                    }
                    std::fs::write(
                        std::path::Path::new(&dir).join(format!("{scenario}.json")),
                        serde_json::to_vec_pretty(&projection).unwrap(),
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn every_fetch_can_respond_to_wasteland_and_invalidates_the_old_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    let a = Player::One;
    let b = Player::Two;
    for fetch in input().fetches {
        let mut case = case(
            fetch.ticket,
            a,
            vec![
                object("Wasteland", a, Zone::Battlefield),
                object(&fetch.name, b, Zone::Battlefield),
                object("Volcanic Island", b, Zone::Library),
            ],
            vec![],
        );
        let mut game = start(&defs, &case);
        act(
            &mut game,
            &mut case,
            Action::ActivateLand {
                source: Id(1),
                target: Target::Object(Id(2)),
            },
        );
        act(&mut game, &mut case, Action::Pass);
        act(
            &mut game,
            &mut case,
            Action::ActivateFetch { source: Id(2) },
        );
        assert_eq!(game.observe(a).state.life, [20, 19]);
        assert_eq!(game.observe(a).stack.len(), 2);
        assert!(
            game.observe(a)
                .state
                .public_objects
                .iter()
                .all(|o| o.id != Id(2))
        );
        passes(&mut game, &mut case);
        act(&mut game, &mut case, resolve(Some(Id(3))));
        assert_eq!(game.observe(a).stack.len(), 1);
        passes(&mut game, &mut case);
        let view = game.observe(a);
        assert!(view.stack.is_empty());
        let land = view
            .state
            .public_objects
            .iter()
            .find(|o| o.zone == Zone::Battlefield)
            .unwrap();
        assert_eq!(land.card, "Volcanic Island");
        assert_ne!(land.id, Id(3));
        verify(&game, &case, &defs);
    }
}

#[test]
fn paying_the_last_life_loses_before_search_for_every_fetch() {
    let defs = mtg_cards::turn_scenario_definitions();
    let a = Player::One;
    for fetch in input().fetches {
        let mut case = case(
            fetch.ticket,
            a,
            vec![
                object(&fetch.name, a, Zone::Battlefield),
                object("Volcanic Island", a, Zone::Library),
            ],
            vec![],
        );
        case.setup.as_mut().unwrap().life[0] = 1;
        let mut game = start(&defs, &case);
        act(
            &mut game,
            &mut case,
            Action::ActivateFetch { source: Id(1) },
        );
        assert_eq!(game.observe(a).progress, Progress::Winner(a.opponent()));
        assert_eq!(game.observe(a).state.library_sizes, [1, 0]);
        assert!(game.resolution_prompt(a).is_err());
        verify(&game, &case, &defs);
    }
}

#[test]
fn priority_omits_fetch_when_the_printed_ability_is_absent_or_tap_is_illegal() {
    let a = Player::One;
    for changes in [
        vec![Change::RemoveAbilities],
        vec![
            Change::Types {
                add: [CardType::Creature].into(),
                remove: Default::default(),
            },
            Change::BaseStats(2, 2),
        ],
    ] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        defs.insert(
            "Silt Loom".into(),
            Definition::Enchantment {
                cost: Default::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_continuous_effects(
            "Silt Loom",
            vec![StaticEffect {
                selection: Selection::Matching {
                    zone: Zone::Battlefield,
                    card_type: Some(CardType::Land),
                    color: None,
                    controller: None,
                },
                changes,
            }],
        )
        .unwrap();
        let mut case = case(
            "fetch with Silt Loom".into(),
            a,
            vec![
                object("Flooded Strand", a, Zone::Hand),
                object("Silt Loom", a, Zone::Battlefield),
            ],
            vec![],
        );
        let mut game = start(&defs, &case);
        act(&mut game, &mut case, Action::PlayLand { land: Id(1) });
        let source = game
            .observe(a)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == "Flooded Strand")
            .unwrap()
            .id;
        assert!(game.priority_prompt(a).unwrap().fetch_sources.is_empty());
        rejected(&mut game, a, &Action::ActivateFetch { source });
        verify(&game, &case, &defs);
    }
}

#[test]
fn sacrifice_replacement_preserves_the_fetch_ability_and_paid_costs() {
    let a = Player::One;
    let b = Player::Two;
    let mut defs = mtg_cards::turn_scenario_definitions();
    for name in ["Silt Vault", "Clay Vault"] {
        defs.insert(
            name.into(),
            Definition::Enchantment {
                cost: Default::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_graveyard_replacements(
            name,
            vec![GraveyardReplacement {
                player: ReplacementPlayer::Opponent,
                include_tokens: false,
                counter: None,
            }],
        )
        .unwrap();
    }

    for fetch in input().fetches {
        let mut case = case(
            fetch.ticket,
            a,
            vec![
                object(&fetch.name, a, Zone::Battlefield),
                object("Silt Vault", b, Zone::Battlefield),
                object("Clay Vault", b, Zone::Battlefield),
                object("Volcanic Island", a, Zone::Library),
            ],
            vec![],
        );
        let mut game = start(&defs, &case);
        act(
            &mut game,
            &mut case,
            Action::ActivateFetch { source: Id(1) },
        );
        let prompt = game.replacement_prompt(a).unwrap().unwrap();
        assert!(game.replacement_prompt(b).is_err());
        assert_eq!(prompt.cost, Some(ZoneCost::Sacrifice));
        assert_eq!(prompt.effects.len(), 2);
        for observer in [a, b] {
            let view = game.observe(observer);
            assert_eq!(view.state.life, [19, 20]);
            assert!(view.stack.is_empty());
            let land = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == Id(1))
                .unwrap();
            assert_eq!(land.zone, Zone::Battlefield);
            assert!(land.tapped);
            assert!(game.priority_prompt(observer).is_err());
        }
        let choice = Action::ChooseReplacement {
            effect: prompt.effects[1].id,
        };
        rejected(&mut game, a, &Action::Pass);
        rejected(&mut game, b, &choice);
        act(&mut game, &mut case, choice);
        let view = game.observe(a);
        assert_eq!(view.state.life, [19, 20]);
        assert_eq!(view.stack.len(), 1);
        let exiled = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == fetch.name)
            .unwrap();
        assert_eq!(exiled.zone, Zone::Exile);
        assert_ne!(exiled.id, Id(1));
        passes(&mut game, &mut case);
        act(&mut game, &mut case, resolve(Some(Id(4))));
        assert!(game.observe(a).stack.is_empty());
        verify(&game, &case, &defs);
    }
}
