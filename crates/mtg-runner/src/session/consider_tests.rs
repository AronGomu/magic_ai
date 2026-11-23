//! The frozen Consider definition through staged Session, including private replay views.
use super::*;
use mtg_core::CounterKind;
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeMap, path::PathBuf};

const CARD: &str = "Consider";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];
const OTHER_LIBRARY: [&str; 2] = ["Swamp", "Plains"];
const SPELL: Id = Id(1);

#[derive(Deserialize)]
struct Window {
    name: String,
    library: Vec<String>,
    to_graveyard: Option<bool>,
    replacement: Option<String>,
    drawn: Option<String>,
}

fn windows() -> Vec<Window> {
    serde_json::from_str(include_str!("../../../../fixtures/consider/windows.json")).unwrap()
}

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    active: Player,
    name: &str,
    objects: Vec<SetupObject>,
    source_file: &str,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Consider windows v1".into(),
            file: source_file.into(),
            method: format!("{name}-{caster:?}"),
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

fn fund(payment: [u16; 6]) -> Action {
    staged(announce(payment), vec![use_mana(2, Mana::Blue)])
}

fn sort_cards(graveyard: Vec<Id>, top: Vec<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::Surveil { graveyard, top },
    }
}

fn library(g: &Fixture<'_>, player: Player) -> Vec<(Id, String)> {
    // This state is only for the test comparator. Actors use their Session frames.
    let snapshot = serde_json::to_value(g.game().snapshot()).unwrap();
    snapshot["turn"]["libraries"][player.index()]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| {
            let name = snapshot["state"]["objects"][id.to_string()]["card"]
                .as_str()
                .unwrap();
            (Id(id.as_u64().unwrap()), name.into())
        })
        .collect()
}

fn assert_hidden(view: &View, id: Id, name: &str) {
    assert_no_private_id(view, id);
    assert!(!view.mana_values.contains_key(&id));
    assert!(
        !serde_json::to_string(view).unwrap().contains(name),
        "private card {name} visible to {:?}",
        view.state.actor
    );
}

fn names(cards: &[(Id, String)]) -> Vec<&str> {
    cards.iter().map(|(_, name)| name.as_str()).collect()
}

fn export(directory: &str, name: &str, value: &impl serde::Serialize) {
    if let Some(dir) = std::env::var_os(directory) {
        std::fs::write(
            PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec(value).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>, expected_choices: usize) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let decoded = serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(decoded, record);
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    assert_eq!(
        record
            .checkpoints
            .iter()
            .filter(|c| matches!(c.resolution_prompt, Some(ResolutionPrompt::Surveil { .. })))
            .count(),
        expected_choices
    );
    assert!(record.case.random_outcomes.is_empty());
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    export("CONSIDER_RECORDINGS", &record.case.name, &record);
    record
}

fn check_cast(g: &mut Fixture<'_>, caster: Player) {
    let revision = g.0.revision;
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let Some(Prompt::Priority(priority)) = &before[caster.index()].prompt else {
        panic!("expected staged priority");
    };
    assert_eq!(priority.untargeted_spells, [SPELL]);
    assert!(priority.modal_spells.is_empty());
    let query = Query::SpellCast(SPELL);
    let Prompt::SpellCast(prompt) =
        g.0.query_for_payment(revision, caster, query.clone(), true)
            .unwrap()
    else {
        panic!("expected ordinary untargeted cast");
    };
    assert!(
        g.0.query_for_payment(revision, caster.opponent(), query, true)
            .is_err()
    );
    assert_eq!(
        prompt.cost,
        ManaCost {
            required: BLUE,
            ..Default::default()
        }
    );
    assert!(prompt.alternative.is_none());
    let funding = Query::ManaPayment {
        action: Box::new(announce(BLUE)),
        abilities: vec![use_mana(2, Mana::Blue)],
    };
    let Prompt::ManaPayment(prompt) =
        g.0.query_for_payment(revision, caster, funding, true)
            .unwrap()
    else {
        panic!("expected staged mana payment");
    };
    assert_eq!(prompt.available, BLUE);
    assert_eq!(prompt.cost.required, BLUE);
    g.reject(caster, revision, announce(BLUE));
    g.reject(caster, revision, fund(RED));
    g.reject(caster.opponent(), revision, fund(BLUE));
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        before
    );
    let hand = g.view(caster);
    assert_eq!(
        hand.characteristics[&SPELL].types,
        [CardType::Instant].into()
    );
    assert_eq!(hand.characteristics[&SPELL].colors, [Color::Blue].into());
    assert_eq!(hand.mana_values[&SPELL], 1);
}

fn run_window(defs: &Definitions, caster: Player, window: &Window, bot: bool) {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(CARD, caster, Hand),
        object("Island", caster, Battlefield),
        object("Lightning Bolt", opponent, Hand),
    ];
    if let Some(replacement) = &window.replacement {
        objects.push(object(replacement, opponent, Battlefield));
    }
    objects.extend(
        window
            .library
            .iter()
            .map(|name| object(name, caster, Library)),
    );
    objects.extend(OTHER_LIBRARY.map(|name| object(name, opponent, Library)));
    let name = if bot {
        format!("bot-{}", window.name)
    } else {
        window.name.clone()
    };
    let mut g = fixture(
        defs,
        caster,
        caster,
        &name,
        objects,
        "fixtures/consider/windows.json",
    );
    let libraries = [library(&g, caster), library(&g, opponent)];
    check_cast(&mut g, caster);
    if bot {
        g.bot(&fund(BLUE));
    } else {
        g.act(fund(BLUE));
    }
    let stack = g.view(caster);
    let [spell] = stack.stack.as_slice() else {
        panic!("expected Consider on stack")
    };
    assert_ne!(spell.object, SPELL);
    assert_eq!(spell.controller, caster);
    assert_eq!(stack.mana_values[&spell.object], 1);
    assert_eq!(
        spell.kind,
        SpellKind::Instructions {
            instructions: vec![
                Instruction::Look {
                    count: 1,
                    choice: LookChoice::Surveil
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
    assert_eq!(g.view(opponent).stack, stack.stack);
    assert_eq!(library(&g, caster), libraries[0]);
    g.pair();

    assert_eq!(window.to_graveyard.is_none(), window.library.is_empty());
    let mut surveil = serde_json::Value::Null;
    if let Some(to_graveyard) = window.to_graveyard {
        let frames = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil {
            actor,
            cards,
            recoverable,
        })) = &frames[caster.index()].prompt
        else {
            panic!("expected a private surveil choice")
        };
        assert_eq!(*actor, caster);
        assert!(recoverable.is_empty());
        let [looked] = cards.as_slice() else {
            panic!("surveil one")
        };
        let (top, top_name) = &libraries[0][0];
        assert_eq!((looked.id, &looked.card), (*top, top_name));
        assert_eq!(library(&g, caster), libraries[0]);
        assert!(g.view(caster).state.own_hand.is_empty());
        assert!(g.view(caster).revealed_cards.is_empty());
        assert!(frames[opponent.index()].prompt.is_none());
        assert_eq!(g.game().resolution_prompt(opponent), Err(Error::Priority));
        for (id, name) in &libraries[0] {
            assert_hidden(&g.view(opponent), *id, name);
        }
        for (id, name) in &libraries[1] {
            assert_hidden(&g.view(caster), *id, name);
        }
        let legal = if to_graveyard {
            sort_cards(vec![*top], vec![])
        } else {
            sort_cards(vec![], vec![*top])
        };
        let revision = g.0.revision;
        g.reject(opponent, revision, legal.clone());
        g.reject(caster, revision - 1, legal.clone());
        g.reject(caster, revision, Action::Pass);
        g.reject(caster, revision, sort_cards(vec![], vec![]));
        g.reject(caster, revision, sort_cards(vec![*top], vec![*top]));
        g.reject(
            caster,
            revision,
            sort_cards(vec![], vec![libraries[1][0].0]),
        );
        if let Some((unseen, _)) = libraries[0].get(1) {
            g.reject(caster, revision, sort_cards(vec![], vec![*unseen]));
        }
        assert_eq!(
            SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
            frames
        );
        surveil = json!({
            "looked": [top_name],
            "graveyard": to_graveyard.then_some(top_name).into_iter().collect::<Vec<_>>(),
            "top": (!to_graveyard).then_some(top_name).into_iter().collect::<Vec<_>>(),
        });
        if bot {
            g.bot(&legal);
        } else {
            g.act(legal);
        }
    }

    let views = [g.view(caster), g.view(opponent)];
    let redirected = window.replacement.as_deref() == Some("Notion Thief");
    let exiled = window.replacement.as_deref() == Some("Dauthi Voidwalker");
    let buried = usize::from(window.to_graveyard == Some(true));
    let winner = if window.drawn.is_some() {
        Progress::Active
    } else {
        Progress::Winner(opponent)
    };
    assert_eq!(views[0].progress, winner);
    assert!(
        views
            .iter()
            .all(|v| v.resolving.is_none() && v.stack.is_empty() && v.revealed_cards.is_empty())
    );
    assert_eq!(views[0].state.public_objects, views[1].state.public_objects);
    let hands = views.each_ref().map(|v| {
        v.state
            .own_hand
            .iter()
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>()
    });
    let drawn: Vec<_> = window.drawn.as_deref().into_iter().collect();
    if redirected {
        assert_eq!(hands, [vec![], vec!["Lightning Bolt", drawn[0]]]);
    } else {
        assert_eq!(hands, [drawn, vec!["Lightning Bolt"]]);
    }
    let remaining = [library(&g, caster), library(&g, opponent)];
    let drawn_by_caster = usize::from(window.drawn.is_some() && !redirected);
    assert_eq!(remaining[0], libraries[0][buried + drawn_by_caster..]);
    assert_eq!(remaining[1], libraries[1][usize::from(redirected)..]);
    let drawers = usize::from(redirected);
    if let Some(drawn) = views[drawers]
        .state
        .own_hand
        .last()
        .filter(|_| window.drawn.is_some())
    {
        let old_id = libraries[drawers][if redirected { 0 } else { buried }].0;
        assert_ne!(drawn.id, old_id);
        assert_hidden(&views[1 - drawers], drawn.id, &drawn.card);
    }
    let mut graveyard = vec![CARD];
    let public_cards = &views[0].state.public_objects;
    let caster_graveyard: Vec<_> = public_cards
        .iter()
        .filter(|o| o.owner == caster && o.zone == Graveyard)
        .map(|o| o.card.as_str())
        .collect();
    let caster_exile: Vec<_> = public_cards
        .iter()
        .filter(|o| o.owner == caster && o.zone == Exile)
        .map(|o| {
            assert_ne!(o.id, libraries[0][0].0);
            (o.card.as_str(), o.counters[&CounterKind::Void])
        })
        .collect();
    if exiled {
        graveyard.clear();
        assert_eq!(caster_exile, [("Ponder", 1), (CARD, 1)]);
    } else {
        assert!(caster_exile.is_empty());
        if buried != 0 {
            graveyard.insert(0, &window.library[0]);
            let entered = public_cards
                .iter()
                .find(|o| o.card == window.library[0])
                .unwrap();
            assert_ne!(entered.id, libraries[0][0].0);
        }
    }
    assert_eq!(caster_graveyard, graveyard);
    let record = replay(&g, usize::from(window.to_graveyard.is_some()));
    if !bot {
        export(
            "CONSIDER_PROJECTIONS",
            &record.case.name,
            &json!({
                "cast": {"mana_value": stack.mana_values[&spell.object], "targets": 0, "mana_paid": 1},
                "surveil": surveil,
                "final": {
                    "hands": hands,
                    "libraries": remaining.each_ref().map(|cards| names(cards)),
                    "graveyards": [caster_graveyard, Vec::<&str>::new()],
                    "caster_exile": caster_exile.into_iter().collect::<BTreeMap<_, _>>(),
                    "stack_size": views[0].stack.len(),
                    "opponent_won": winner == Progress::Winner(opponent),
                },
            }),
        );
    }
}

#[test]
fn consider_routes_surveil_then_draw_through_session_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for window in windows() {
        for caster in SEATS {
            run_window(&defs, caster, &window, false);
        }
    }
}

#[test]
fn consider_bot_funds_and_surveils_without_binning_its_last_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for window in windows()
        .into_iter()
        .filter(|w| matches!(w.name.as_str(), "keep" | "graveyard" | "singleton-keep"))
    {
        for caster in SEATS {
            run_window(&defs, caster, &window, true);
        }
    }
}

#[test]
fn consider_can_respond_off_turn_and_can_be_countered_before_surveil() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        for (name, countered) in [("rust-response", false), ("rust-countered", true)] {
            let mut g = fixture(
                &defs,
                caster,
                opponent,
                name,
                vec![
                    object(CARD, caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Tormod's Crypt", opponent, Hand),
                    object("Counterspell", opponent, Hand),
                    object("Island", opponent, Battlefield),
                    object("Island", opponent, Battlefield),
                    object("Ponder", caster, Library),
                    object("Forest", caster, Library),
                ],
                file!(),
            );
            let initial = library(&g, caster);
            g.act(Action::CastSpell {
                spell: Id(3),
                payment: [0; 6],
            });
            let crypt = g.top(opponent);
            g.pass();
            check_cast(&mut g, caster);
            g.act(fund(BLUE));
            let consider = g.top(caster);
            assert_ne!(consider, crypt);
            if countered {
                g.pass();
                g.act(staged(
                    cast(4, Target::Object(consider), [0, 2, 0, 0, 0, 0]),
                    vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
                ));
                g.pair();
                assert_eq!(library(&g, caster), initial);
                assert!(g.view(caster).state.own_hand.is_empty());
            } else {
                g.pair();
                let Some(Prompt::Resolution(ResolutionPrompt::Surveil { actor, cards, .. })) =
                    g.0.observe(caster).unwrap().prompt
                else {
                    panic!("the off-turn caster should surveil")
                };
                assert_eq!(actor, caster);
                assert_eq!(cards[0].id, initial[0].0);
                g.act(sort_cards(vec![cards[0].id], vec![]));
                assert_eq!(g.view(caster).state.own_hand[0].card, "Forest");
            }
            assert_eq!(g.top(opponent), crypt);
            assert_eq!(g.view(caster).stack.len(), 1);
            assert_eq!(public(&g.view(caster), CARD, Graveyard), 1);
            replay(&g, usize::from(!countered));
        }
    }
}
