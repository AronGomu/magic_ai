//! Ordinary Session scry and draw decisions, with paired native comparison inputs.
use super::*;
use mtg_core::PublicObject;
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

const CARD: &str = "Preordain";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const SPELL: Id = Id(1);
const FIRST_LIBRARY: u64 = 4;
const OTHER_LIBRARY: [&str; 2] = ["Swamp", "Plains"];

#[derive(Deserialize)]
struct Window {
    name: String,
    library: Vec<String>,
    top: Vec<usize>,
    bottom: Vec<usize>,
    draw: Option<String>,
    remaining: Vec<String>,
}

fn fixture<'a>(defs: &'a Definitions, seat: Player, name: &str, library: &[&str]) -> Fixture<'a> {
    let other = seat.opponent();
    let mut objects = vec![
        object(CARD, seat, Hand),
        object("Island", seat, Battlefield),
        object("Lightning Bolt", other, Hand),
    ];
    objects.extend(library.iter().map(|card| object(card, seat, Library)));
    objects.extend(OTHER_LIBRARY.map(|card| object(card, other, Library)));
    prepared(defs, seat, name, objects, "fixtures/preordain/windows.json")
}

fn prepared<'a>(
    defs: &'a Definitions,
    seat: Player,
    name: &str,
    objects: Vec<SetupObject>,
    file: &str,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        seat,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Preordain windows v1".into(),
            file: file.into(),
            method: format!("{name}-{seat:?}"),
            license: "project".into(),
        },
    )
}

fn announce(payment: [u16; 6]) -> Action {
    Action::CastSpell {
        spell: SPELL,
        payment,
    }
}

fn funded_cast() -> Action {
    staged(announce(BLUE), vec![use_mana(2, Mana::Blue)])
}

fn scry(top: Vec<Id>, bottom: Vec<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::Scry { top, bottom },
    }
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(PathBuf::from(dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for obj in &other.state.own_hand {
                assert_no_private_id(own, obj.id);
                assert!(!own.mana_values.contains_key(&obj.id));
            }
        }
    }
    assert!(g.game().recorded_random_outcomes().is_empty());
    export("PREORDAIN_RECORDINGS", &record.case.name, &bytes);
    record
}

fn library(g: &Fixture<'_>, seat: Player) -> Vec<(Id, String)> {
    // Privileged test data for the native comparison. The policy and form only see Frames.
    let state = serde_json::to_value(g.game().snapshot()).unwrap();
    state["turn"]["libraries"][seat.index()]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| {
            let card = state["state"]["objects"][id.to_string()]["card"]
                .as_str()
                .unwrap();
            (Id(id.as_u64().unwrap()), card.into())
        })
        .collect()
}

fn private_prompt(g: &Fixture<'_>, seat: Player) -> Vec<PublicObject> {
    let Some(Prompt::Resolution(ResolutionPrompt::Scry { actor, cards })) =
        g.0.observe_for_payment(seat, true).unwrap().prompt
    else {
        panic!("expected private scry prompt");
    };
    assert_eq!(actor, seat);
    assert_eq!(
        g.game().resolution_prompt(seat.opponent()),
        Err(Error::Priority)
    );
    assert!(
        g.0.observe_for_payment(seat.opponent(), true)
            .unwrap()
            .prompt
            .is_none()
    );
    cards
}

fn hand(g: &Fixture<'_>, seat: Player) -> Vec<String> {
    g.view(seat)
        .state
        .own_hand
        .into_iter()
        .map(|o| o.card)
        .collect()
}

fn graveyard(g: &Fixture<'_>, seat: Player) -> Vec<String> {
    g.view(seat)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.owner == seat && o.zone == Graveyard)
        .map(|o| o.card)
        .collect()
}

fn run_window(defs: &Definitions, window: &Window, seat: Player) {
    let other = seat.opponent();
    let library_names: Vec<_> = window.library.iter().map(String::as_str).collect();
    let mut g = fixture(defs, seat, &window.name, &library_names);
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let Some(Prompt::Priority(priority)) = &before[seat.index()].prompt else {
        panic!("expected priority");
    };
    assert_eq!(priority.untargeted_spells, [SPELL]);
    let revision = g.0.revision;
    let query = Query::SpellCast(SPELL);
    let Prompt::SpellCast(cast) =
        g.0.query_for_payment(revision, seat, query.clone(), true)
            .unwrap()
    else {
        panic!("expected ordinary untargeted cast");
    };
    assert_eq!(
        cast.cost,
        ManaCost {
            required: BLUE,
            ..Default::default()
        }
    );
    assert!(g.0.query_for_payment(revision, other, query, true).is_err());
    g.reject(
        seat,
        revision,
        staged(announce(RED), vec![use_mana(2, Mana::Blue)]),
    );
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        before
    );
    assert_eq!(
        g.view(seat).characteristics[&SPELL].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(
        g.view(seat).characteristics[&SPELL].colors,
        [Color::Blue].into()
    );
    assert_eq!(g.view(seat).mana_values[&SPELL], 1);

    let initial_caster = library(&g, seat);
    let initial_other = library(&g, other);
    g.act(funded_cast());
    let stack = g.view(seat);
    let [spell] = stack.stack.as_slice() else {
        panic!("expected one spell");
    };
    assert_eq!(spell.controller, seat);
    assert_eq!(stack.mana_values[&spell.object], 1);
    assert_eq!(
        spell.kind,
        SpellKind::Instructions {
            instructions: vec![
                Instruction::Look {
                    count: 2,
                    choice: LookChoice::Scry
                },
                Instruction::Draw { count: 1 },
            ],
            x: None,
        }
    );
    assert!(
        stack
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2) && o.tapped)
    );
    assert_eq!(g.view(other).stack, stack.stack);
    assert_eq!(library(&g, seat), initial_caster);
    assert!(hand(&g, seat).is_empty());
    g.pair();

    let mut projection = json!({
        "cast": {"mana_value": 1, "targets": 0, "mana_paid": 1},
        "scry": null,
    });
    if !window.library.is_empty() {
        let cards = private_prompt(&g, seat);
        let looked = &initial_caster[..window.library.len().min(2)];
        assert_eq!(
            cards
                .iter()
                .map(|o| (o.id, o.card.clone()))
                .collect::<Vec<_>>(),
            looked
        );
        assert!(hand(&g, seat).is_empty());
        assert_eq!(library(&g, seat), initial_caster);
        let hidden = g.view(other);
        let json = serde_json::to_string(&hidden).unwrap();
        for (id, name) in &initial_caster {
            assert_no_private_id(&hidden, *id);
            assert!(!json.contains(name), "opponent game view disclosed {name}");
        }
        let revision = g.0.revision;
        let id = cards[0].id;
        let legal = scry(
            window.top.iter().map(|&i| cards[i].id).collect(),
            window.bottom.iter().map(|&i| cards[i].id).collect(),
        );
        g.reject(other, revision, legal.clone());
        g.reject(seat, revision - 1, legal.clone());
        g.reject(seat, revision, Action::Pass);
        g.reject(seat, revision, scry(vec![], vec![]));
        g.reject(seat, revision, scry(vec![id], vec![id]));
        g.reject(seat, revision, scry(vec![initial_other[0].0], vec![]));
        if initial_caster.len() > 2 {
            g.reject(seat, revision, scry(vec![id], vec![initial_caster[2].0]));
        }
        let names = |ids: &[usize]| {
            ids.iter()
                .map(|&i| cards[i].card.clone())
                .collect::<Vec<_>>()
        };
        projection["scry"] = json!({
            "looked": cards.iter().map(|c| &c.card).collect::<Vec<_>>(),
            "top": names(&window.top),
            "bottom": names(&window.bottom),
        });
        g.act(legal);
    }

    let after = g.view(seat);
    let won = window.draw.is_none();
    assert_eq!(
        after.progress,
        if won {
            Progress::Winner(other)
        } else {
            Progress::Active
        }
    );
    assert_eq!(
        hand(&g, seat),
        window.draw.iter().cloned().collect::<Vec<_>>()
    );
    assert_eq!(hand(&g, other), ["Lightning Bolt"]);
    assert_eq!(graveyard(&g, seat), [CARD]);
    assert!(after.resolving.is_none() && after.stack.is_empty());
    assert_eq!(library(&g, other), initial_other);
    let final_library = library(&g, seat);
    let final_names: Vec<_> = final_library.iter().map(|(_, name)| name.clone()).collect();
    assert_eq!(final_names, window.remaining);
    for (id, name) in &final_library {
        assert!(initial_caster.contains(&(*id, name.clone())));
    }
    for drawn in &after.state.own_hand {
        assert!(!initial_caster.iter().any(|(id, _)| *id == drawn.id));
        assert_no_private_id(&g.view(other), drawn.id);
        assert!(
            !serde_json::to_string(&g.view(other))
                .unwrap()
                .contains(&drawn.card)
        );
    }
    let opponent_library: Vec<_> = initial_other.into_iter().map(|(_, name)| name).collect();
    projection["final"] = json!({
        "hands": [hand(&g, seat), hand(&g, other)],
        "libraries": [final_names, opponent_library],
        "graveyards": [graveyard(&g, seat), graveyard(&g, other)],
        "stack_size": after.stack.len(),
        "opponent_won": won,
    });
    let record = replay(&g);
    assert_eq!(
        record
            .checkpoints
            .iter()
            .filter(|c| matches!(c.resolution_prompt, Some(ResolutionPrompt::Scry { .. })))
            .count(),
        usize::from(!window.library.is_empty())
    );
    export(
        "PREORDAIN_PROJECTIONS",
        &record.case.name,
        &serde_json::to_vec(&projection).unwrap(),
    );
}

#[test]
fn preordain_windows_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/preordain/windows.json")).unwrap();
    for seat in SEATS {
        for window in &windows {
            run_window(&defs, window, seat);
        }
    }
}

#[test]
fn preordain_bot_funds_and_scries_through_session() {
    let defs = mtg_cards::turn_scenario_definitions();
    let first = Id(FIRST_LIBRARY);
    let second = Id(FIRST_LIBRARY + 1);
    for seat in SEATS {
        for (name, library, choice, draw) in [
            (
                "split",
                &["Ponder", "Mountain", "Forest"][..],
                scry(vec![second], vec![first]),
                "Mountain",
            ),
            (
                "all-bottom",
                &["Ponder", "Brainstorm", "Forest"],
                scry(vec![], vec![first, second]),
                "Forest",
            ),
            (
                "short-library",
                &["Ponder", "Mountain"],
                scry(vec![second, first], vec![]),
                "Mountain",
            ),
        ] {
            let mut g = fixture(&defs, seat, &format!("bot-{name}"), library);
            g.bot(&funded_cast());
            g.pair();
            assert_eq!(private_prompt(&g, seat).len(), 2);
            g.bot(&choice);
            assert_eq!(hand(&g, seat), [draw]);
            replay(&g);
        }
    }
}

#[test]
fn preordain_obeys_sorcery_timing_and_a_counter_prevents_scry_and_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        let other = seat.opponent();
        let mut g = prepared(
            &defs,
            seat,
            "counter-preordain",
            vec![
                object(CARD, seat, Hand),
                object("Island", seat, Battlefield),
                object(CARD, seat, Hand),
                object(CARD, other, Hand),
                object("Counterspell", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Mountain", seat, Library),
                object("Forest", seat, Library),
            ],
            file!(),
        );
        let initial_library = library(&g, seat);
        g.act(funded_cast());
        let counter_target = g.top(seat);
        for (actor, card) in [(seat, Id(3)), (other, Id(4))] {
            let revision = g.0.revision;
            assert_eq!(g.game().decision_actor(), Some(actor));
            assert_eq!(
                g.0.query_for_payment(revision, actor, Query::SpellCast(card), true),
                Err(Error::Timing.to_string())
            );
            g.reject(
                actor,
                revision,
                Action::CastSpell {
                    spell: card,
                    payment: BLUE,
                },
            );
            if actor == seat {
                g.pass();
            }
        }
        g.act(staged(
            cast(5, Target::Object(counter_target), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(6, Mana::Blue), use_mana(7, Mana::Blue)],
        ));
        g.pair();
        assert!(g.view(seat).stack.is_empty());
        assert_eq!(hand(&g, seat), [CARD]);
        assert_eq!(graveyard(&g, seat), [CARD]);
        assert_eq!(library(&g, seat), initial_library);
        g.pair();
        assert_eq!(g.view(seat).turn.unwrap().step, Step::BeginningCombat);
        assert_eq!(
            g.0.query_for_payment(g.0.revision, seat, Query::SpellCast(Id(3)), true),
            Err(Error::Timing.to_string())
        );
        assert!(
            replay(&g)
                .checkpoints
                .iter()
                .all(|c| c.resolution_prompt.is_none())
        );
    }
}

#[test]
fn preordain_scries_the_casters_library_before_a_redirected_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        let other = seat.opponent();
        let mut g = prepared(
            &defs,
            seat,
            "redirected-draw",
            vec![
                object(CARD, seat, Hand),
                object("Island", seat, Battlefield),
                object("Notion Thief", other, Battlefield),
                object("Ponder", seat, Library),
                object("Ponder", seat, Library),
                object("Mountain", seat, Library),
                object("Swamp", other, Library),
            ],
            file!(),
        );
        g.act(funded_cast());
        g.pair();
        assert_eq!(
            private_prompt(&g, seat)
                .iter()
                .map(|c| c.id)
                .collect::<Vec<_>>(),
            [Id(4), Id(5)]
        );
        g.act(scry(vec![Id(5)], vec![Id(4)]));
        assert_eq!(
            library(&g, seat),
            [
                (Id(5), "Ponder".into()),
                (Id(6), "Mountain".into()),
                (Id(4), "Ponder".into())
            ]
        );
        assert!(hand(&g, seat).is_empty());
        assert_eq!(hand(&g, other), ["Swamp"]);
        assert!(library(&g, other).is_empty());
        let stolen = g.view(other).state.own_hand[0].id;
        assert_no_private_id(&g.view(seat), stolen);
        replay(&g);
    }
}
