//! Ordinary Session decisions and replay for Steam Vents in both seats.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};
use std::path::PathBuf;

const VENTS: &str = "Steam Vents";
const MOON: &str = "Blood Moon";
const NO_PAYMENT: &str = "Angel of Jubilation";
const WINDOWS: &str = "fixtures/steam-vents/windows.json";

#[derive(Deserialize)]
struct Input {
    library: Vec<String>,
    windows: Vec<Window>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    life: i32,
    pay: Option<bool>,
    mana: Option<Mana>,
    fetch: Option<String>,
    #[serde(default)]
    blood_moon: bool,
}

fn add_blood_moon(defs: &mut Definitions) {
    defs.insert(
        MOON.into(),
        Definition::Enchantment {
            cost: ManaCost {
                generic: 2,
                required: RED,
                ..Default::default()
            },
            static_abilities: Default::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.set_continuous_effects(
        MOON,
        vec![StaticEffect {
            selection: Selection::NonbasicLands,
            changes: vec![Change::SetBasicLandTypes([BasicLandType::Mountain].into())],
        }],
    )
    .unwrap();
}

fn add_payment_prohibition(defs: &mut Definitions) {
    defs.insert(
        NO_PAYMENT.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                required: [3, 0, 0, 0, 0, 0],
                generic: 1,
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 3,
                toughness: 3,
            },
            keywords: Default::default(),
            abilities: CreatureAbilities {
                static_abilities: [StaticAbility::PlayersCantPayLife].into(),
                ..Default::default()
            },
        },
    );
}

fn make_game<'a>(
    defs: &'a Definitions,
    library: &[String],
    w: &Window,
    actor: Player,
    prohibit_payment: bool,
) -> Fixture<'a> {
    let opponent = actor.opponent();
    let mut objects = if let Some(fetch) = &w.fetch {
        let mut objects = vec![object(fetch, actor, Battlefield)];
        objects.extend(library.iter().map(|name| object(name, actor, Library)));
        objects
    } else {
        vec![object(VENTS, actor, Hand)]
    };
    objects.extend([
        object("Island", actor, Hand),
        object("Lightning Bolt", opponent, Hand),
        object(VENTS, opponent, Library),
    ]);
    if w.blood_moon {
        objects.push(object(MOON, opponent, Battlefield));
    }
    if prohibit_payment {
        objects.push(object(NO_PAYMENT, opponent, Battlefield));
    }
    let mut life = [20; 2];
    life[actor.index()] = w.life;

    let name = format!("{}-{actor:?}", w.name);
    Fixture::from_case(
        defs,
        rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: name.clone(),
            source: rules::Source {
                engine: "project-original".into(),
                revision: "C03 Steam Vents v1".into(),
                file: WINDOWS.into(),
                method: name,
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life,
                objects,
            }),
            opening: None,
            random_outcomes: if w.fetch.is_some() {
                vec![0; library.len() - 2]
            } else {
                vec![]
            },
            decisions: vec![],
            assertions: vec![],
        },
    )
}

fn life(g: &Fixture<'_>, player: Player) -> i32 {
    g.view(player).state.life[player.index()]
}

fn priority(g: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe(actor).unwrap().prompt else {
        panic!("expected priority");
    };
    prompt
}

fn search(card: Id) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::SearchLand { card: Some(card) },
    }
}

fn find_and_enter(
    g: &mut Fixture<'_>,
    w: &Window,
    actor: Player,
    library: &[String],
) -> (Id, Value, Value) {
    let action = Action::ActivateFetch { source: Id(1) };
    assert_eq!(priority(g, actor).fetch_sources, [Id(1)]);
    g.reject(actor.opponent(), g.0.revision, action.clone());
    g.act(action);
    let view = g.view(actor);
    let fetch = view
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Graveyard)
        .unwrap();
    assert_eq!(Some(&fetch.card), w.fetch.as_ref());
    assert_ne!(fetch.id, Id(1));
    assert_eq!(fetch.owner, actor);
    assert_eq!(view.stack.len(), 1);
    assert_ne!(view.stack[0].object, fetch.id);
    assert_eq!(life(g, actor), w.life - 1);
    assert_eq!(view.state.library_sizes[actor.index()], library.len());
    let activation = json!({
        "life": life(g, actor),
        "graveyard": [fetch.card],
        "library_size": view.state.library_sizes[actor.index()],
        "stack_size": view.stack.len(),
    });

    g.pair();
    let Some(Prompt::Resolution(ResolutionPrompt::SearchLand {
        cards,
        actor: chooser,
        ..
    })) = g.0.observe(actor).unwrap().prompt
    else {
        panic!("expected the fetch search");
    };
    assert_eq!(chooser, actor);
    let mut candidates: Vec<_> = cards.iter().map(|card| card.card.as_str()).collect();
    candidates.sort_unstable();
    let expected: &[_] = match w.fetch.as_deref().unwrap() {
        "Flooded Strand" => &["Island", "Plains", VENTS],
        "Bloodstained Mire" => &["Mountain", VENTS],
        "Scalding Tarn" => &["Island", "Mountain", VENTS],
        name => panic!("missing expected search candidates for {name}"),
    };
    assert_eq!(candidates, expected);
    let selected = cards.iter().find(|card| card.card == VENTS).unwrap().id;
    let opponent = g.0.observe(actor.opponent()).unwrap();
    assert!(opponent.prompt.is_none());
    assert!(cards.iter().all(|card| {
        !opponent
            .game
            .as_ref()
            .unwrap()
            .characteristics
            .contains_key(&card.id)
    }));
    g.reject(actor.opponent(), g.0.revision, search(selected));
    g.reject(actor, g.0.revision, search(Id(3))); // Ponder.
    g.reject(
        actor,
        g.0.revision,
        search(Id(library.len() as u64 + 4)), // The other library's Steam Vents.
    );
    g.act(search(selected));
    (
        selected,
        activation,
        json!({"candidates": candidates, "selected": VENTS}),
    )
}

fn play_and_check(g: &mut Fixture<'_>, w: &Window, actor: Player, library: &[String]) -> Value {
    let from_fetch = w.fetch.is_some();
    let opponent = actor.opponent();
    let (source, activation, search) = if from_fetch {
        find_and_enter(g, w, actor, library)
    } else {
        let source = Id(1);
        let view = g.view(actor);
        assert_eq!(
            view.characteristics[&source].subtypes,
            ["Island".into(), "Mountain".into()].into()
        );
        assert_eq!(view.mana_values[&source], 0);
        assert!(!g.view(opponent).characteristics.contains_key(&source));
        let menu = priority(g, actor);
        assert_eq!(menu.lands, [source, Id(2)]);
        assert!(menu.land_faces.is_empty());
        let action = Action::PlayLand { land: source };
        g.reject(opponent, g.0.revision, action.clone());
        g.act(action);
        (source, Value::Null, Value::Null)
    };
    let life_before = w.life - i32::from(from_fetch);
    let choice = if let Some(pay) = w.pay {
        let Some(Prompt::Replacement(prompt)) = g.0.observe(actor).unwrap().prompt else {
            panic!("expected a life decision for {}", w.name);
        };
        assert_eq!(prompt.actor, actor);
        assert!(prompt.confirm);
        let ReplacementEvent::EntryLife { entry_life, .. } = prompt.event else {
            panic!("expected the entry life replacement");
        };
        assert_eq!(entry_life, 2);
        assert_eq!(life(g, actor), life_before);
        let [option] = prompt.effects.as_slice() else {
            panic!("expected one life payment option");
        };
        assert_eq!(option.id.source, source);
        assert_eq!(
            option.source_card,
            if from_fetch { "Entering card" } else { VENTS }
        );
        let pending = g.view(actor);
        assert_eq!(pending.turn.unwrap().lands_played, 0);
        assert_eq!(pending.stack.len(), usize::from(from_fetch));
        assert!(!pending.state.public_objects.iter().any(|o| o.card == VENTS));
        assert!(!g.view(opponent).characteristics.contains_key(&source));
        assert!(g.game().recorded_random_outcomes().is_empty());
        let confirm = Action::ConfirmReplacement {
            effect: option.id,
            accept: pay,
        };
        g.reject(opponent, g.0.revision, confirm.clone());
        g.reject(actor, g.0.revision - 1, confirm.clone());
        g.reject(actor, g.0.revision, Action::Pass);
        let mut invalid = option.id;
        invalid.source = Id(0);
        g.reject(
            actor,
            g.0.revision,
            Action::ConfirmReplacement {
                effect: invalid,
                accept: true,
            },
        );
        if pay {
            g.act(confirm);
        } else {
            g.bot(&confirm);
        }
        json!({"amount": entry_life, "life_before": life_before})
    } else {
        assert!(!matches!(
            g.0.observe(actor).unwrap().prompt,
            Some(Prompt::Replacement(_))
        ));
        Value::Null
    };

    let view = g.view(actor);
    let entered = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == VENTS && o.zone == Battlefield)
        .unwrap();
    assert_ne!(entered.id, source);
    assert_eq!((entered.owner, entered.controller), (actor, actor));
    let characteristics = &view.characteristics[&entered.id];
    assert_eq!(characteristics.types, [CardType::Land].into());
    assert!(characteristics.colors.is_empty() && characteristics.supertypes.is_empty());
    let subtypes: &[_] = if w.blood_moon {
        &["Mountain"]
    } else {
        &["Island", "Mountain"]
    };
    assert_eq!(
        characteristics
            .subtypes
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        subtypes,
    );
    assert_eq!(view.mana_values[&entered.id], 0);
    assert!(view.stack.is_empty());
    let land_plays = view.turn.unwrap().lands_played;
    assert_eq!(land_plays, u16::from(!from_fetch));
    let expected_life = life_before - if w.pay == Some(true) { 2 } else { 0 };
    assert_eq!(life(g, actor), expected_life);
    assert_eq!(life(g, opponent), 20);
    assert_eq!(entered.tapped, !w.blood_moon && w.pay != Some(true));

    let mut remaining_library = Value::Null;
    if from_fetch {
        assert_eq!(
            g.game().recorded_random_outcomes(),
            vec![0; library.len() - 2]
        );
        let snapshot = serde_json::to_value(g.game().snapshot()).unwrap();
        let queue = snapshot["turn"]["libraries"][actor.index()]
            .as_array()
            .unwrap();
        let actual: Vec<_> = queue
            .iter()
            .map(|id| library[id.as_u64().unwrap() as usize - 2].as_str())
            .collect();
        let mut expected: Vec<_> = library
            .iter()
            .map(String::as_str)
            .filter(|card| *card != VENTS)
            .collect();
        expected.rotate_left(1);
        assert_eq!(actual, expected);
        remaining_library = json!(actual);
    }
    let mut mana_choices = vec![];
    if expected_life == 0 {
        assert_eq!(view.progress, Progress::Winner(opponent));
    } else {
        let second_land = view
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Island")
            .unwrap()
            .id;
        let menu = priority(g, actor);
        assert_eq!(menu.lands.contains(&second_land), from_fetch);
        if !from_fetch {
            g.reject(actor, g.0.revision, Action::PlayLand { land: second_land });
        }
        assert_eq!(menu.mana_sources.contains(&entered.id), !entered.tapped);
        let invalid_mana = if w.blood_moon {
            Mana::Blue
        } else {
            Mana::Colorless
        };
        g.reject(
            actor,
            g.0.revision,
            Action::TapLand {
                source: entered.id,
                mana: invalid_mana,
            },
        );
        if let Some(mana) = w.mana {
            let prompt = g.game().mana_prompt(actor, entered.id).unwrap();
            mana_choices = prompt.choices;
            assert_eq!(
                mana_choices,
                if w.blood_moon {
                    vec![Mana::Red]
                } else {
                    vec![Mana::Blue, Mana::Red]
                }
            );
            assert_eq!(prompt.amount, 1);
            tap(g, entered.id.0, mana);
            let after = g.view(actor);
            assert!(after.stack.is_empty());
            assert_eq!(after.mana[actor.index()].iter().sum::<u16>(), 1);
            assert_eq!(after.mana[actor.index()][mana.index()], 1);
        } else {
            g.reject(
                actor,
                g.0.revision,
                Action::TapLand {
                    source: entered.id,
                    mana: Mana::Blue,
                },
            );
        }
    }

    json!({
        "activation": activation,
        "search": search,
        "choice": choice,
        "entered": {
            "life": expected_life,
            "opponent_life": view.state.life[opponent.index()],
            "name": entered.card,
            "tapped": entered.tapped,
            "mana_value": view.mana_values[&entered.id],
            "subtypes": subtypes,
            "mana_choices": mana_choices,
            "land_plays": land_plays,
            "stack_size": view.stack.len(),
            "library_size": view.state.library_sizes[actor.index()],
        },
        "library": remaining_library,
        "mana_made": w.mana,
    })
}

fn record(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.state.life, two.state.life);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            assert!(own.state.own_hand.iter().all(|card| {
                !other.characteristics.contains_key(&card.id)
                    && !other.mana_values.contains_key(&card.id)
            }));
        }
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), decoded);
    for (variable, data) in [
        ("VENTS_RECORDINGS", Some(bytes)),
        (
            "VENTS_PROJECTIONS",
            projection.map(|row| serde_json::to_vec_pretty(&row).unwrap()),
        ),
    ] {
        if let (Some(dir), Some(data)) = (std::env::var_os(variable), data) {
            std::fs::write(
                PathBuf::from(dir).join(format!("{}.json", recording.case.name)),
                data,
            )
            .unwrap();
        }
    }
}

fn input() -> Input {
    serde_json::from_str(include_str!(
        "../../../../fixtures/steam-vents/windows.json"
    ))
    .unwrap()
}

#[test]
fn printed_play_fetch_and_mana_windows_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut moon_defs = defs.clone();
    add_blood_moon(&mut moon_defs);
    let input = input();
    for w in &input.windows {
        let definitions = if w.blood_moon { &moon_defs } else { &defs };
        for actor in [Player::One, Player::Two] {
            let mut g = make_game(definitions, &input.library, w, actor, false);
            let projection = play_and_check(&mut g, w, actor, &input.library);
            record(&g, Some(projection));
        }
    }
}

#[test]
fn exact_life_can_be_paid_on_either_route_and_a_prohibition_cannot() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut restricted_defs = defs.clone();
    add_payment_prohibition(&mut restricted_defs);
    let input = input();
    let windows = [
        (
            Window {
                name: "play-exact-life".into(),
                life: 2,
                pay: Some(true),
                mana: None,
                fetch: None,
                blood_moon: false,
            },
            false,
        ),
        (
            Window {
                name: "fetch-exact-life".into(),
                life: 3,
                pay: Some(true),
                mana: None,
                fetch: Some("Scalding Tarn".into()),
                blood_moon: false,
            },
            false,
        ),
        (
            Window {
                name: "play-payment-prohibited".into(),
                life: 20,
                pay: None,
                mana: None,
                fetch: None,
                blood_moon: false,
            },
            true,
        ),
    ];
    for (w, prohibit) in windows {
        let definitions = if prohibit { &restricted_defs } else { &defs };
        for actor in [Player::One, Player::Two] {
            let mut g = make_game(definitions, &input.library, &w, actor, prohibit);
            play_and_check(&mut g, &w, actor, &input.library);
            record(&g, None);
        }
    }
}
