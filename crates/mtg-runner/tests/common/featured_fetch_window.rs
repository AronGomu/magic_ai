use super::*;

const FIXTURE: &str = "fixtures/featured-fetch/search-window.json";
const TRANSFER_FIXTURE: &str = "fixtures/featured-fetch/search-transfer.json";

#[derive(Deserialize)]
struct Window {
    limiter: String,
    window: usize,
    opponent_library: Vec<String>,
    cases: Vec<Branch>,
}

#[derive(Deserialize)]
struct Branch {
    branch: String,
    library: Vec<String>,
    choose: Option<String>,
}

#[derive(Deserialize)]
struct Transfer {
    controller_effect: String,
}

#[test]
fn featured_fetches_search_a_finite_window_and_shuffle_the_whole_library() {
    run_window_matrix(None);
}

#[test]
fn featured_fetches_transfer_the_private_choice_but_keep_the_searchers_window_and_library() {
    let transfer = serde_json::from_str(include_str!(
        "../../../../fixtures/featured-fetch/search-transfer.json"
    ))
    .unwrap();
    run_window_matrix(Some(transfer));
}

fn run_window_matrix(transfer: Option<Transfer>) {
    let window: Window = serde_json::from_str(include_str!(
        "../../../../fixtures/featured-fetch/search-window.json"
    ))
    .unwrap();
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        window.limiter.clone(),
        Definition::Enchantment {
            cost: Default::default(),
            static_abilities: [StaticAbility::LimitLibrarySearch {
                player: SearchPlayer::Opponent,
                cards: window.window.try_into().unwrap(),
            }]
            .into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    if let Some(transfer) = &transfer {
        defs.insert(
            transfer.controller_effect.clone(),
            Definition::Enchantment {
                cost: Default::default(),
                static_abilities: [StaticAbility::ChooseOpponentLibrarySearch].into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
    }

    for fetch in input().fetches {
        for branch in &window.cases {
            for actor in [Player::One, Player::Two] {
                run_case(&defs, &fetch, &window, branch, actor, transfer.as_ref());
            }
        }
    }
}

fn run_case(
    defs: &Definitions,
    fetch: &Fetch,
    window: &Window,
    branch: &Branch,
    actor: Player,
    transfer: Option<&Transfer>,
) {
    let opponent = actor.opponent();
    let expected_chooser = if transfer.is_some() { opponent } else { actor };
    let name = format!("{}-{}", fetch.ticket, branch.branch);
    let mut objects = vec![
        object(&fetch.name, actor, Zone::Battlefield),
        object(&window.limiter, opponent, Zone::Battlefield),
    ];
    objects.extend(
        branch
            .library
            .iter()
            .map(|card| object(card, actor, Zone::Library)),
    );
    objects.extend(
        window
            .opponent_library
            .iter()
            .map(|card| object(card, opponent, Zone::Library)),
    );
    if let Some(transfer) = transfer {
        objects.push(object(
            &transfer.controller_effect,
            opponent,
            Zone::Battlefield,
        ));
    }

    let mut expected_order = branch.library.clone();
    if let Some(selection) = &branch.choose {
        expected_order.retain(|card| card != selection);
    }
    expected_order.rotate_left(1);
    let mut case = case(
        name.clone(),
        actor,
        objects,
        vec![0; expected_order.len() - 1],
    );
    case.source.file = FIXTURE.into();
    case.source.method = "Project-authored finite fetch search and whole-library shuffle".into();
    if transfer.is_some() {
        case.source.file = TRANSFER_FIXTURE.into();
        case.source.method = "Project-authored transfer within the finite search matrix".into();
    }
    let mut game = start(defs, &case);

    act(
        &mut game,
        &mut case,
        Action::ActivateFetch { source: Id(1) },
    );
    let activated = game.observe(actor);
    let source = activated
        .state
        .public_objects
        .iter()
        .find(|card| card.card == fetch.name)
        .unwrap();
    assert_eq!(source.zone, Zone::Graveyard);
    assert_eq!(source.owner, actor);
    assert_eq!(activated.stack.len(), 1);
    assert_eq!(activated.stack[0].controller, actor);
    assert_eq!(activated.state.life[actor.index()], 19);
    assert_eq!(activated.state.life[opponent.index()], 20);
    assert_eq!(
        activated.state.library_sizes[actor.index()],
        branch.library.len()
    );
    assert_eq!(game.resolution_prompt(actor).unwrap(), None);
    assert!(game.recorded_random_outcomes().is_empty());

    passes(&mut game, &mut case);
    let search_checkpoint = case.decisions.len();
    assert_eq!(game.decision_actor(), Some(expected_chooser));
    assert_eq!(
        game.resolution_prompt(expected_chooser.opponent()),
        Err(Error::Priority)
    );
    rejected(&mut game, expected_chooser.opponent(), &resolve(None));
    let Some(ResolutionPrompt::SearchLand {
        actor: chooser,
        cards,
        ..
    }) = game.resolution_prompt(expected_chooser).unwrap()
    else {
        panic!("{name} did not offer a finite search");
    };
    assert_eq!(chooser, expected_chooser);
    let mut candidates: Vec<_> = cards.iter().map(|card| &card.card).collect();
    candidates.sort();
    let mut expected: Vec<_> = branch.library[..window.window]
        .iter()
        .filter(|card| fetch.candidates.contains(card))
        .collect();
    expected.sort();
    assert_eq!(candidates, expected);

    let first_library_id = 3;
    let objects = &case.setup.as_ref().unwrap().objects;
    for (id, card) in (first_library_id..).map(Id).zip(objects.iter().skip(2)) {
        if card.zone != Zone::Library {
            continue;
        }
        for observer in [actor, opponent] {
            assert!(!game.observe(observer).characteristics.contains_key(&id));
        }
        if card.owner != actor || !cards.iter().any(|candidate| candidate.id == id) {
            rejected(&mut game, chooser, &resolve(Some(id)));
        }
    }
    let selected = branch.choose.as_ref().map(|name| {
        let choice = cards.iter().find(|card| &card.card == name).unwrap().id;
        rejected(&mut game, chooser.opponent(), &resolve(Some(choice)));
        choice
    });
    act(&mut game, &mut case, resolve(selected));

    assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
    let snapshot = serde_json::to_value(game.snapshot()).unwrap();
    let objects = &case.setup.as_ref().unwrap().objects;
    let library = |seat: Player| -> Vec<&str> {
        snapshot["turn"]["libraries"][seat.index()]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| objects[id.as_u64().unwrap() as usize - 1].card.as_str())
            .collect()
    };
    assert_eq!(library(actor), expected_order);
    assert_eq!(library(opponent), window.opponent_library);
    let end = game.observe(actor);
    assert!(end.stack.is_empty());
    assert_eq!(end.state.life, activated.state.life);
    let landed: Vec<_> = end
        .state
        .public_objects
        .iter()
        .filter(|card| {
            card.zone == Zone::Battlefield
                && card.card != window.limiter
                && transfer.is_none_or(|effect| card.card != effect.controller_effect)
        })
        .collect();
    let battlefield: Vec<_> = landed
        .iter()
        .map(|card| format!("{}|{}", card.card, card.tapped))
        .collect();
    assert!(
        landed
            .iter()
            .all(|card| card.owner == actor && card.controller == actor)
    );
    assert_eq!(
        battlefield,
        branch
            .choose
            .iter()
            .map(|card| format!("{card}|false"))
            .collect::<Vec<_>>()
    );
    let graveyard = [actor, opponent].map(|seat| -> Vec<&str> {
        end.state
            .public_objects
            .iter()
            .filter(|card| card.zone == Zone::Graveyard && card.owner == seat)
            .map(|card| card.card.as_str())
            .collect()
    });
    assert_eq!(graveyard, [vec![fetch.name.as_str()], vec![]]);

    let recording = verify(&game, &case, defs);
    assert!(matches!(
        &recording.checkpoints[search_checkpoint].resolution_prompt,
        Some(ResolutionPrompt::SearchLand { actor, .. }) if *actor == chooser
    ));
    let serialized = serde_json::to_vec(&recording).unwrap();
    let restored = serde_json::from_slice(&serialized).unwrap();
    assert_eq!(recording, restored);
    rules::verify(&restored, defs).unwrap();
    let evidence = if transfer.is_some() {
        "MAGIC_AI_FETCH_TRANSFER_EVIDENCE"
    } else {
        "MAGIC_AI_FETCH_WINDOW_EVIDENCE"
    };
    if let Some(output) = std::env::var_os(evidence) {
        let output = std::path::Path::new(&output);
        std::fs::write(
            output.join(format!("{name}-{actor:?}.recording.json")),
            serialized,
        )
        .unwrap();
        if actor == Player::One {
            let mut projection = json!({
                "activation": [activated.state.life[0], activated.state.life[1], activated.stack.len(), [source.card], activated.state.library_sizes[0]],
                "candidates": candidates,
                "selected": branch.choose,
                "shuffle_draws": game.recorded_random_outcomes().len(),
                "entry_stack": end.stack.len(),
                "battlefield": battlefield,
                "library": library(actor),
                "opponent_library": library(opponent),
                "life": end.state.life,
                "graveyard": graveyard,
            });
            if transfer.is_some() {
                let role = |seat| {
                    if seat == actor {
                        "searcher"
                    } else {
                        "opponent"
                    }
                };
                projection["chooser"] = json!(role(chooser));
                projection["ability_controller"] = json!(role(activated.stack[0].controller));
                projection["selected"] = json!(landed.first().map(|card| &card.card));
                projection["selected_owner"] = json!(landed.first().map(|card| role(card.owner)));
                projection["selected_controller"] =
                    json!(landed.first().map(|card| role(card.controller)));
            }
            std::fs::write(
                output.join(format!("{name}.json")),
                serde_json::to_vec_pretty(&projection).unwrap(),
            )
            .unwrap();
        }
    }
}
