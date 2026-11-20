use super::*;

const FIXTURE: &str = "fixtures/featured-fetch/search-window.json";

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

#[test]
fn featured_fetches_search_a_finite_window_and_shuffle_the_whole_library() {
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

    for fetch in input().fetches {
        for branch in &window.cases {
            for actor in [Player::One, Player::Two] {
                run_case(&defs, &fetch, &window, branch, actor);
            }
        }
    }
}

fn run_case(defs: &Definitions, fetch: &Fetch, window: &Window, branch: &Branch, actor: Player) {
    let opponent = actor.opponent();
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
    assert_eq!(activated.stack.len(), 1);
    assert_eq!(activated.state.life[actor.index()], 19);
    assert_eq!(activated.state.life[opponent.index()], 20);
    assert_eq!(
        activated.state.library_sizes[actor.index()],
        branch.library.len()
    );
    assert_eq!(game.resolution_prompt(actor).unwrap(), None);
    assert!(game.recorded_random_outcomes().is_empty());

    passes(&mut game, &mut case);
    assert_eq!(game.resolution_prompt(opponent), Err(Error::Priority));
    let Some(ResolutionPrompt::SearchLand {
        actor: chooser,
        cards,
    }) = game.resolution_prompt(actor).unwrap()
    else {
        panic!("{name} did not offer a finite search");
    };
    assert_eq!(chooser, actor);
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
        for observer in [actor, opponent] {
            assert!(!game.observe(observer).characteristics.contains_key(&id));
        }
        if card.owner != actor || !cards.iter().any(|candidate| candidate.id == id) {
            rejected(&mut game, actor, &resolve(Some(id)));
        }
    }
    let selected = branch.choose.as_ref().map(|name| {
        let choice = cards.iter().find(|card| &card.card == name).unwrap().id;
        rejected(&mut game, opponent, &resolve(Some(choice)));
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
    let battlefield: Vec<_> = end
        .state
        .public_objects
        .iter()
        .filter(|card| card.zone == Zone::Battlefield && card.owner == actor)
        .map(|card| format!("{}|{}", card.card, card.tapped))
        .collect();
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
    let serialized = serde_json::to_vec(&recording).unwrap();
    let restored = serde_json::from_slice(&serialized).unwrap();
    assert_eq!(recording, restored);
    rules::verify(&restored, defs).unwrap();
    if let Some(output) = std::env::var_os("MAGIC_AI_FETCH_WINDOW_EVIDENCE") {
        let output = std::path::Path::new(&output);
        std::fs::write(
            output.join(format!("{name}-{actor:?}.recording.json")),
            serialized,
        )
        .unwrap();
        if actor == Player::One {
            let projection = json!({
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
            std::fs::write(
                output.join(format!("{name}.json")),
                serde_json::to_vec_pretty(&projection).unwrap(),
            )
            .unwrap();
        }
    }
}
