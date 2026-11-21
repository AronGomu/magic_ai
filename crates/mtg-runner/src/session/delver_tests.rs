//! Delver's normal cast and upkeep through paired Session seats.
use super::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

const FRONT: &str = "Delver of Secrets";
const BACK: &str = "Insectile Aberration";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];
const CARD_IN_HAND: Id = Id(1);
const ISLAND: Id = Id(2);
const OPPONENT_MOUNTAIN: Id = Id(3);
const RESPONSE: Id = Id(4);

#[derive(Deserialize)]
struct Window {
    name: String,
    library: Vec<String>,
    reveal: Option<bool>,
    response: Option<String>,
}

fn windows() -> Vec<Window> {
    serde_json::from_str(include_str!("../../../../fixtures/delver/windows.json")).unwrap()
}

fn fixture<'a>(
    defs: &'a Definitions,
    seat: Player,
    w: &Window,
    extras: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let other = seat.opponent();
    let mut objects = vec![
        object(FRONT, seat, Hand),
        object("Island", seat, Battlefield),
        object("Mountain", other, Battlefield),
        object(w.response.as_deref().unwrap_or("Stifle"), other, Hand),
        object("Plains", other, Library),
    ];
    objects.extend(w.library.iter().map(|name| object(name, seat, Library)));
    objects.extend(extras);
    Fixture::with_source(
        defs,
        seat,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Delver windows v1".into(),
            file: "fixtures/delver/windows.json".into(),
            method: format!("{}-{seat:?}", w.name),
            license: "project".into(),
        },
    )
}

fn reveal(reveal: bool) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::RevealTop { reveal },
    }
}

fn cast_delver(game: &mut Fixture<'_>, seat: Player) -> Id {
    let action = Action::CastCreature {
        spell: CARD_IN_HAND,
        payment: BLUE,
    };
    let Prompt::CreatureCast(prompt) = game
        .0
        .query_for_payment(
            game.0.revision,
            seat,
            Query::CreatureCast(CARD_IN_HAND),
            true,
        )
        .unwrap()
    else {
        panic!("expected creature cast");
    };
    assert_eq!(prompt.cost.required, BLUE);
    assert_eq!(prompt.cost.generic, 0);
    game.reject(seat, game.0.revision, action.clone());
    game.act(staged(action, vec![use_mana(ISLAND.0, Mana::Blue)]));
    let view = game.view(seat);
    let stack_id = game.top(seat);
    assert_eq!(view.mana_values[&stack_id], 1);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == ISLAND && o.tapped)
    );
    assert_eq!(game.game().object_faces(stack_id).unwrap().effective, FRONT);
    game.pair();
    let entered = game.view(seat);
    let source = entered
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Battlefield && o.card == FRONT)
        .unwrap()
        .id;
    assert_ne!(source, stack_id);
    assert_eq!(face(&entered, source, source), expected_face(false));
    source
}

fn advance_to(game: &mut Fixture<'_>, number: u32, step: Step) {
    for _ in 0..60 {
        let actor = game.game().decision_actor().unwrap();
        let turn = game.view(actor).turn.unwrap();
        if (turn.number, turn.step) == (number, step) {
            return;
        }
        assert!(turn.number <= number);
        match game.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => game.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                game.act(Action::DeclareAttackers { attackers: vec![] })
            }
            other => panic!("unexpected prompt advancing to {number} {step:?}: {other:?}"),
        }
    }
    panic!("did not reach {number} {step:?}");
}

fn assert_trigger(game: &Fixture<'_>, seat: Player, source: Id) {
    let view = game.view(seat);
    let [ability] = view.stack.as_slice() else {
        panic!("expected a single upkeep trigger");
    };
    assert_eq!(view.turn.unwrap().step, Step::Upkeep);
    assert_eq!(ability.controller, seat);
    assert!(matches!(
        &ability.kind,
        SpellKind::TriggeredAbility { source: id, source_card, instructions }
        if *id == source && source_card == FRONT
            && instructions == &[Instruction::LookAtTopMayRevealAndTransformSource]
    ));
}

fn library(game: &Fixture<'_>, seat: Player) -> Vec<(Id, String)> {
    let snapshot = serde_json::to_value(game.game().snapshot()).unwrap();
    snapshot["turn"]["libraries"][seat.index()]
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

fn face(view: &View, id: Id, source: Id) -> Value {
    let c = &view.characteristics[&id];
    let stats = view.creatures.iter().find(|c| c.object == id).unwrap();
    assert_eq!(c.types, [CardType::Creature].into());
    json!({
        "name": c.name,
        "power": stats.power,
        "toughness": stats.toughness,
        "blue": c.colors == [Color::Blue].into(),
        "human": c.subtypes.contains("Human"),
        "wizard": c.subtypes.contains("Wizard"),
        "insect": c.subtypes.contains("Insect"),
        "flying": c.abilities.contains("Flying"),
        "mana_value": view.mana_values[&id],
        "same_object": id == source,
    })
}

fn expected_face(transformed: bool) -> Value {
    json!({
        "name": if transformed { BACK } else { FRONT },
        "power": if transformed { 3 } else { 1 },
        "toughness": if transformed { 2 } else { 1 },
        "blue": true, "human": true,
        "wizard": !transformed, "insect": transformed, "flying": transformed,
        "mana_value": 1, "same_object": true,
    })
}

fn private_prompt(game: &Fixture<'_>, seat: Player, top: &(Id, String), would_transform: bool) {
    let Some(Prompt::Resolution(ResolutionPrompt::RevealTop {
        actor,
        card,
        would_transform: offered,
    })) = game.0.observe_for_payment(seat, true).unwrap().prompt
    else {
        panic!("expected private look during resolution");
    };
    assert_eq!(seat, actor);
    assert_eq!(offered, would_transform);
    assert_eq!((card.id, card.card), *top);
    assert_eq!(card.zone, Library);
    let opponent_frame = game.0.observe_for_payment(seat.opponent(), true).unwrap();
    assert!(opponent_frame.prompt.is_none());
    assert!(
        !serde_json::to_string(&opponent_frame.game)
            .unwrap()
            .contains(&top.1)
    );
    assert_eq!(
        game.game().resolution_prompt(seat.opponent()),
        Err(Error::Priority)
    );
    for viewer in SEATS {
        let view = game.view(viewer);
        assert_no_private_id(&view, top.0);
        assert!(!view.mana_values.contains_key(&top.0));
        assert!(view.revealed_cards.is_empty());
        assert!(view.resolving.is_some() && view.stack.len() == 1);
    }
}

fn export(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(path) = std::env::var_os(dir) {
        std::fs::write(Path::new(&path).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(game: &Fixture<'_>, projection: Option<Value>) -> rules::Recording {
    let active = game.0.game.as_ref().unwrap();
    let defs = game.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|actor| game.view(actor))
    );
    for (index, decision) in &game.1 {
        assert_eq!(record.case.decisions[*index], *decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.revealed_cards, two.revealed_cards);
    }
    assert!(game.game().recorded_random_outcomes().is_empty());
    export("DELVER_RECORDINGS", &record.case.name, &bytes);
    if let Some(projection) = projection {
        export(
            "DELVER_PROJECTIONS",
            &record.case.name,
            &serde_json::to_vec_pretty(&projection).unwrap(),
        );
    }
    record
}

#[test]
fn delver_paired_cast_upkeep_private_look_optional_reveal_and_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    for w in windows() {
        for seat in SEATS {
            let other = seat.opponent();
            let mut game = fixture(&defs, seat, &w, []);
            let initial = library(&game, seat);
            let source = cast_delver(&mut game, seat);
            let cast_face = face(&game.view(seat), source, source);
            advance_to(&mut game, 2, Step::Upkeep);
            assert!(game.view(other).stack.is_empty());
            advance_to(&mut game, 3, Step::Upkeep);
            assert_trigger(&game, seat, source);
            if w.response.is_some() {
                game.pass();
                game.act(staged(
                    cast(RESPONSE.0, Target::Object(source), RED),
                    vec![use_mana(OPPONENT_MOUNTAIN.0, Mana::Red)],
                ));
                game.pair();
                assert_trigger(&game, seat, source);
                assert!(game.game().object_faces(source).is_none());
            }
            game.pair();
            let mut look = Value::Null;
            let mut transformed = false;
            let mut revealed = vec![];
            if let (Some(top), Some(accept)) = (initial.first(), w.reveal) {
                let can_transform = w.response.is_none()
                    && matches!(top.1.as_str(), "Lightning Bolt" | "Preordain");
                private_prompt(&game, seat, top, can_transform);
                let revision = game.0.revision;
                game.reject(seat.opponent(), revision, reveal(accept));
                game.reject(seat, revision - 1, reveal(accept));
                game.reject(seat, revision, Action::Pass);
                game.reject(
                    seat,
                    revision,
                    Action::Resolve {
                        choice: ResolutionChoice::AcknowledgeLook,
                    },
                );
                game.act(reveal(accept));
                look = json!({"card": top.1, "reveal": accept});
                transformed = can_transform && accept;
                if accept {
                    revealed.push(top.1.clone());
                }
            } else {
                assert!(initial.is_empty());
                assert_eq!(game.game().resolution_prompt(seat).unwrap(), None);
            }
            let view = game.view(seat);
            assert_eq!(view.turn.as_ref().unwrap().step, Step::Upkeep);
            assert_eq!(view.revealed_cards, revealed);
            assert_eq!(game.view(other).revealed_cards, revealed);
            assert!(view.stack.is_empty() && view.resolving.is_none());
            assert_eq!(library(&game, seat), initial, "library IDs and order");
            assert!(view.state.own_hand.is_empty(), "look did not draw the card");
            let permanent = if w.response.is_none() {
                let faces = game.game().object_faces(source).unwrap();
                assert_eq!(faces.original, FRONT);
                assert_eq!(faces.underlying, if transformed { BACK } else { FRONT });
                assert_eq!(faces.mana_cost(&defs).is_none(), transformed);
                assert_eq!(view.transformed_fronts.contains_key(&source), transformed);
                assert_eq!(face(&view, source, source), expected_face(transformed));
                face(&view, source, source)
            } else {
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|o| o.zone == Graveyard && o.card == FRONT)
                );
                Value::Null
            };
            let record = replay(
                &game,
                Some(json!({
                    "cast": cast_face,
                    "upkeep": {"trigger_controller": "owner", "stack_count": 1},
                    "look": look,
                    "resolution": {
                        "permanent": permanent,
                        "revealed": revealed,
                        "library": w.library,
                        "stack_count": view.stack.len(),
                    },
                })),
            );
            assert_eq!(
                record
                    .checkpoints
                    .iter()
                    .filter(|c| matches!(
                        c.resolution_prompt,
                        Some(ResolutionPrompt::RevealTop { .. })
                    ))
                    .count(),
                usize::from(w.reveal.is_some())
            );
            game.pair();
            let draw = game.view(seat);
            if let Some((id, card)) = initial.first() {
                assert_eq!(draw.turn.unwrap().step, Step::Draw);
                assert_eq!(draw.state.own_hand[0].card, *card);
                assert_ne!(draw.state.own_hand[0].id, *id);
                assert!(draw.revealed_cards.is_empty());
                assert_eq!(library(&game, seat), initial[1..]);
            } else {
                assert_eq!(draw.progress, Progress::Winner(other));
            }
        }
    }
}

#[test]
fn delver_bot_reveals_a_hit_and_flying_uses_ordinary_combat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        let other = seat.opponent();
        for transformed in [true, false] {
            let mut window = windows()
                .into_iter()
                .find(|w| {
                    w.name
                        == if transformed {
                            "instant-reveal"
                        } else {
                            "land-decline"
                        }
                })
                .unwrap();
            window.name = format!("bot-and-combat-{}", window.name);
            let mut game = fixture(
                &defs,
                seat,
                &window,
                [
                    object("Grizzly Bears", other, Battlefield),
                    object("Tamiyo, Inquisitive Student", other, Battlefield),
                    object("Boomerang Basics", seat, Hand),
                    object("Swamp", other, Library),
                ],
            );
            let bears = Id(8);
            let flyer = Id(9);
            let bounce = Id(10);
            let source = cast_delver(&mut game, seat);
            advance_to(&mut game, 3, Step::Upkeep);
            game.pair();
            game.bot(&reveal(transformed));
            assert_eq!(
                face(&game.view(seat), source, source),
                expected_face(transformed)
            );
            advance_to(&mut game, 3, Step::DeclareAttackers);
            let Some(TurnPrompt::Attackers(prompt)) = game.game().turn_prompt(seat).unwrap() else {
                panic!("expected attacker choice");
            };
            assert!(
                prompt.candidates.contains(&source),
                "the upkeep did not reset readiness"
            );
            game.act(Action::DeclareAttackers {
                attackers: vec![source],
            });
            game.pair();
            let Some(TurnPrompt::Blockers(prompt)) = game.game().turn_prompt(other).unwrap() else {
                panic!("expected blocker choice");
            };
            let ground = Block {
                blocker: bears,
                attacker: source,
            };
            let flying = Block {
                blocker: flyer,
                attacker: source,
            };
            assert!(prompt.legal_pairs.contains(&flying));
            assert_eq!(prompt.legal_pairs.contains(&ground), !transformed);
            if transformed {
                game.reject(
                    other,
                    game.0.revision,
                    Action::DeclareBlockers {
                        blocks: vec![ground],
                    },
                );
            }
            game.act(Action::DeclareBlockers { blocks: vec![] });
            advance_to(&mut game, 3, Step::CombatDamage);
            let power = if transformed { 3 } else { 1 };
            game.act(Action::AssignCombatDamage {
                assignments: vec![DamageAssignment {
                    source,
                    damage: vec![DamagePortion {
                        recipient: Target::Player(other),
                        amount: power,
                    }],
                }],
            });
            game.act(Action::AssignCombatDamage {
                assignments: vec![],
            });
            advance_to(&mut game, 3, Step::PostcombatMain);
            assert_eq!(
                game.view(seat).state.life[other.index()],
                20 - i32::try_from(power).unwrap()
            );
            if transformed {
                advance_to(&mut game, 5, Step::Upkeep);
                assert!(
                    game.view(seat).stack.is_empty(),
                    "back face has no upkeep ability"
                );
                advance_to(&mut game, 5, Step::PrecombatMain);
                game.act(staged(
                    cast(bounce.0, Target::Object(source), BLUE),
                    vec![use_mana(ISLAND.0, Mana::Blue)],
                ));
                game.pair();
                assert!(game.game().object_faces(source).is_none());
                let view = game.view(seat);
                let front = view
                    .state
                    .own_hand
                    .iter()
                    .find(|card| card.card == FRONT)
                    .unwrap();
                assert_ne!(front.id, source);
                assert_eq!(view.mana_values[&front.id], 1);
                assert!(!view.transformed_fronts.contains_key(&front.id));
            } else {
                advance_to(&mut game, 5, Step::Upkeep);
                assert_trigger(&game, seat, source);
            }
            replay(&game, None);
        }
    }
}

#[test]
fn delver_countered_trigger_and_skipped_upkeep_give_no_look() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        for skipped in [false, true] {
            let mut window = windows().remove(0);
            let (extra, owner) = if skipped {
                window.name = "skipped-upkeep".into();
                ("Eon Hub", seat)
            } else {
                window.name = "countered-trigger".into();
                ("Island", seat.opponent())
            };
            let mut game = fixture(&defs, seat, &window, [object(extra, owner, Battlefield)]);
            let source = cast_delver(&mut game, seat);
            if skipped {
                advance_to(&mut game, 3, Step::Draw);
            } else {
                advance_to(&mut game, 3, Step::Upkeep);
                assert_trigger(&game, seat, source);
                let trigger = game.top(seat);
                game.pass();
                game.act(staged(
                    cast(RESPONSE.0, Target::Object(trigger), BLUE),
                    vec![use_mana(8, Mana::Blue)],
                ));
                game.pair();
            }
            let view = game.view(seat);
            assert!(view.stack.is_empty() && view.revealed_cards.is_empty());
            assert_eq!(face(&view, source, source), expected_face(false));
            let record = replay(&game, None);
            assert!(record.checkpoints.iter().all(|c| !matches!(
                c.resolution_prompt,
                Some(ResolutionPrompt::RevealTop { .. })
            )));
        }
    }
}
