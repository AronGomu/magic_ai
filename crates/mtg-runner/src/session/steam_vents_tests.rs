//! Ordinary Session decisions and replay for shock lands in both seats.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const MOON: &str = "Blood Moon";
const NO_PAYMENT: &str = "Angel of Jubilation";

struct ShockLand {
    name: &'static str,
    subtypes: [&'static str; 2],
    mana: [Mana; 2],
    fixture: &'static str,
    windows: &'static str,
    evidence_prefix: &'static str,
}

const STEAM_VENTS: ShockLand = ShockLand {
    name: "Steam Vents",
    subtypes: ["Island", "Mountain"],
    mana: [Mana::Blue, Mana::Red],
    fixture: "fixtures/steam-vents/windows.json",
    windows: include_str!("../../../../fixtures/steam-vents/windows.json"),
    evidence_prefix: "VENTS",
};

const WATERY_GRAVE: ShockLand = ShockLand {
    name: "Watery Grave",
    subtypes: ["Island", "Swamp"],
    mana: [Mana::Blue, Mana::Black],
    fixture: "fixtures/watery-grave/windows.json",
    windows: include_str!("../../../../fixtures/watery-grave/windows.json"),
    evidence_prefix: "WATERY_GRAVE",
};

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
    land: &ShockLand,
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
        vec![object(land.name, actor, Hand)]
    };
    objects.extend([
        object("Island", actor, Hand),
        object("Lightning Bolt", opponent, Hand),
        object(land.name, opponent, Library),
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
                revision: format!("C03 {} v1", land.name),
                file: land.fixture.into(),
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
    land: &ShockLand,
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
    let expected = match w.fetch.as_deref().unwrap() {
        "Flooded Strand" => vec!["Island", "Plains", land.name],
        "Bloodstained Mire" if land.subtypes.contains(&"Swamp") => {
            vec!["Mountain", "Swamp", land.name]
        }
        "Bloodstained Mire" => vec!["Mountain", land.name],
        "Scalding Tarn" => vec!["Island", "Mountain", land.name],
        "Polluted Delta" => vec!["Island", "Swamp", land.name],
        fetch => panic!("missing expected search candidates for {fetch}"),
    };
    assert_eq!(candidates, expected);
    let selected = cards.iter().find(|card| card.card == land.name).unwrap().id;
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
        search(Id(library.len() as u64 + 4)), // The other library's copy.
    );
    g.act(search(selected));
    (
        selected,
        activation,
        json!({"candidates": candidates, "selected": land.name}),
    )
}

fn play_and_check(
    g: &mut Fixture<'_>,
    land: &ShockLand,
    w: &Window,
    actor: Player,
    library: &[String],
) -> Value {
    let from_fetch = w.fetch.is_some();
    let opponent = actor.opponent();
    let (source, activation, search) = if from_fetch {
        find_and_enter(g, land, w, actor, library)
    } else {
        let source = Id(1);
        let view = g.view(actor);
        assert_eq!(
            view.characteristics[&source].subtypes,
            land.subtypes.map(String::from).into()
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
            if from_fetch {
                "Entering card"
            } else {
                land.name
            }
        );
        let pending = g.view(actor);
        assert_eq!(pending.turn.unwrap().lands_played, 0);
        assert_eq!(pending.stack.len(), usize::from(from_fetch));
        assert!(
            !pending
                .state
                .public_objects
                .iter()
                .any(|o| o.card == land.name)
        );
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
        .find(|o| o.card == land.name && o.zone == Battlefield)
        .unwrap();
    assert_ne!(entered.id, source);
    assert_eq!((entered.owner, entered.controller), (actor, actor));
    let characteristics = &view.characteristics[&entered.id];
    assert_eq!(characteristics.types, [CardType::Land].into());
    assert!(characteristics.colors.is_empty() && characteristics.supertypes.is_empty());
    let subtypes: &[_] = if w.blood_moon {
        &["Mountain"]
    } else {
        &land.subtypes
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
            .filter(|card| *card != land.name)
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
            assert_eq!(
                prompt.choices,
                if w.blood_moon {
                    vec![Mana::Red]
                } else {
                    land.mana.to_vec()
                }
            );
            mana_choices = prompt
                .choices
                .iter()
                .map(|mana| format!("{mana:?}"))
                .collect();
            mana_choices.sort_unstable();
            assert_eq!(prompt.amount, 1);
            tap(g, entered.id.0, mana);
            let after = g.view(actor);
            assert!(after.stack.is_empty());
            assert!(
                after
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == entered.id && o.tapped)
            );
            assert_eq!(after.mana[actor.index()].iter().sum::<u16>(), 1);
            assert_eq!(after.mana[actor.index()][mana.index()], 1);
            assert!(g.game().mana_prompt(actor, entered.id).is_err());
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

fn record(land: &ShockLand, g: &Fixture<'_>, projection: Option<Value>) {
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
        ("RECORDINGS", Some(bytes)),
        (
            "PROJECTIONS",
            projection.map(|row| serde_json::to_vec_pretty(&row).unwrap()),
        ),
    ] {
        if let (Some(dir), Some(data)) = (
            std::env::var_os(format!("{}_{variable}", land.evidence_prefix)),
            data,
        ) {
            std::fs::write(
                PathBuf::from(dir).join(format!("{}.json", recording.case.name)),
                data,
            )
            .unwrap();
        }
    }
}

#[test]
fn printed_play_fetch_and_mana_windows_replay_in_both_seats() {
    printed_windows(&STEAM_VENTS);
}

#[test]
fn watery_grave_play_fetch_and_mana_replay_in_both_seats() {
    printed_windows(&WATERY_GRAVE);
}

fn printed_windows(land: &ShockLand) {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os(format!("{}_CATALOGUE", land.evidence_prefix)) {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let input: Input = serde_json::from_str(land.windows).unwrap();
    for w in &input.windows {
        for actor in [Player::One, Player::Two] {
            let mut g = make_game(&defs, land, &input.library, w, actor, false);
            let projection = play_and_check(&mut g, land, w, actor, &input.library);
            record(land, &g, Some(projection));
        }
    }
}

#[test]
fn exact_life_can_be_paid_on_either_route_and_a_prohibition_cannot() {
    payment_boundaries(&STEAM_VENTS);
}

#[test]
fn watery_grave_exact_life_and_payment_prohibition() {
    payment_boundaries(&WATERY_GRAVE);
}

fn payment_boundaries(land: &ShockLand) {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut restricted_defs = defs.clone();
    add_payment_prohibition(&mut restricted_defs);
    let input: Input = serde_json::from_str(land.windows).unwrap();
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
            let mut g = make_game(definitions, land, &input.library, &w, actor, prohibit);
            play_and_check(&mut g, land, &w, actor, &input.library);
            record(land, &g, None);
        }
    }
}

#[test]
fn selected_roster_shock_lands_share_payment_and_intrinsic_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, subtypes, mana) in [
        (
            "Breeding Pool",
            ["Forest", "Island"],
            [Mana::Green, Mana::Blue],
        ),
        (
            "Blood Crypt",
            ["Swamp", "Mountain"],
            [Mana::Black, Mana::Red],
        ),
        (
            "Sacred Foundry",
            ["Mountain", "Plains"],
            [Mana::Red, Mana::White],
        ),
        (
            "Godless Shrine",
            ["Plains", "Swamp"],
            [Mana::White, Mana::Black],
        ),
        (
            "Hallowed Fountain",
            ["Plains", "Island"],
            [Mana::White, Mana::Blue],
        ),
    ] {
        for actor in [Player::One, Player::Two] {
            for (accept, color) in [(false, None), (true, Some(mana[0])), (true, Some(mana[1]))] {
                let mut g = Fixture::new(
                    &defs,
                    &format!("{name}-{actor:?}-{color:?}").replace(' ', "-"),
                    actor,
                    [20; 2],
                    vec![object(name, actor, Hand)],
                );
                g.act(Action::PlayLand { land: Id(1) });
                let Some(Prompt::Replacement(prompt)) = g.0.observe(actor).unwrap().prompt else {
                    panic!("expected entry decision for {name}");
                };
                g.act(Action::ConfirmReplacement {
                    effect: prompt.effects[0].id,
                    accept,
                });
                let view = g.view(actor);
                let land = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == name)
                    .unwrap();
                assert_eq!(land.zone, Battlefield);
                assert_eq!(land.tapped, !accept);
                assert_eq!(
                    view.characteristics[&land.id].subtypes,
                    subtypes.map(String::from).into()
                );
                assert_eq!(life(&g, actor), if accept { 18 } else { 20 });
                if let Some(color) = color {
                    tap(&mut g, land.id.0, color);
                }
                g.replay_to("SELECTED_SHOCK_EVIDENCE_DIR");
            }
        }
    }
}
