//! Ordinary Session decisions for the frozen Baleful Strix identity.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const STRIX: &str = "Baleful Strix";
const GROUNDER: &str = "Grizzly Bears";
const FLIER: &str = "Gilded Drake";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const CARD: Id = Id(1);
const BLUE_BLACK: [u16; 6] = [0, 1, 1, 0, 0, 0];
const OPPONENT_LIBRARY: &str = "Mountain";
const CASTER_LIBRARY: &str = "Ponder";
const PRIVATE_HAND: &str = "Brainstorm";
const FLIGHT: &str = "Flying";
const TOUCH: &str = "Deathtouch";

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    active: Player,
    name: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Baleful Strix windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn setup(caster: Player, library: bool) -> Vec<SetupObject> {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(STRIX, caster, Hand),
        object("Island", caster, Battlefield),
        object("Swamp", caster, Battlefield),
        object(PRIVATE_HAND, opponent, Hand),
        object(OPPONENT_LIBRARY, opponent, Library),
    ];
    if library {
        objects.push(object(CASTER_LIBRARY, caster, Library));
    }
    objects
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

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    assert!(
        record
            .checkpoints
            .iter()
            .all(|c| c.resolution_prompt.is_none())
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    rules::verify(
        &serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap(),
        defs,
    )
    .unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    export("STRIX_RECORDINGS", &record.case.name, &record);
    record
}

fn public_id(view: &View, card: &str, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == card && o.zone == zone)
        .unwrap()
        .id
}

fn body(view: &View, id: Id) -> Value {
    let current = &view.characteristics[&id];
    let keywords: Vec<_> = [TOUCH, FLIGHT]
        .into_iter()
        .filter(|name| current.abilities.contains(*name))
        .collect();
    json!({
        "types": current.types,
        "subtypes": current.subtypes,
        "stats": current.stats,
        "keywords": keywords,
        "mana_value": view.mana_values[&id],
    })
}

fn assert_face(view: &View, id: Id) {
    assert_eq!(
        view.characteristics[&id].colors,
        [Color::Blue, Color::Black].into()
    );
    assert_eq!(
        body(view, id),
        json!({
            "types": ["Artifact", "Creature"],
            "subtypes": ["Bird"],
            "stats": [1, 1],
            "keywords": [TOUCH, FLIGHT],
            "mana_value": 2,
        })
    );
}

fn state(g: &Fixture<'_>, caster: Player) -> Value {
    let a = g.view(caster);
    let b = g.view(caster.opponent());
    assert_eq!(a.state.public_objects, b.state.public_objects);
    assert_eq!(a.stack, b.stack);
    let hands = [&a, &b].map(|view| {
        let mut names: Vec<_> = view
            .state
            .own_hand
            .iter()
            .map(|o| o.card.as_str())
            .collect();
        names.sort_unstable();
        for card in &view.state.own_hand {
            let other = if view.state.actor == caster { &b } else { &a };
            assert_no_private_id(other, card.id);
            assert!(!other.mana_values.contains_key(&card.id));
        }
        names
    });
    let seats = [caster, caster.opponent()];
    let graveyards = seats.map(|seat| {
        let mut names: Vec<_> = a
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Graveyard && o.owner == seat)
            .map(|o| o.card.as_str())
            .collect();
        names.sort_unstable();
        names
    });
    let zone = a
        .state
        .public_objects
        .iter()
        .find(|o| o.card == STRIX)
        .map(|o| o.zone);
    json!({
        "hands": hands,
        "graveyards": graveyards,
        "library_sizes": seats.map(|seat| a.state.library_sizes[seat.index()]),
        "life": seats.map(|seat| a.state.life[seat.index()]),
        "strix_zone": zone,
        "stack_size": a.stack.len(),
    })
}

fn announce() -> Action {
    Action::CastCreature {
        spell: CARD,
        payment: BLUE_BLACK,
    }
}

fn pay_strix() -> Action {
    staged(
        announce(),
        vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Black)],
    )
}

fn cast_strix(g: &mut Fixture<'_>, caster: Player, bot: bool) -> (Id, Value) {
    let revision = g.0.revision;
    let frames = SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap());
    let Some(Prompt::Priority(priority)) = &frames[caster.index()].prompt else {
        panic!("expected cast priority");
    };
    assert_eq!(priority.creature_spells, [CARD]);
    assert!(priority.untargeted_spells.is_empty());
    assert!(frames[caster.opponent().index()].prompt.is_none());
    let query = Query::CreatureCast(CARD);
    let Prompt::CreatureCast(creature) =
        g.0.query_for_payment(revision, caster, query.clone(), true)
            .unwrap()
    else {
        panic!("expected ordinary creature form");
    };
    let cost = ManaCost {
        required: BLUE_BLACK,
        ..Default::default()
    };
    assert_eq!(creature.cost, cost);
    assert!(
        g.0.query_for_payment(revision, caster.opponent(), query, true)
            .is_err()
    );
    let uses = vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Black)];
    let Prompt::ManaPayment(funds) =
        g.0.query_for_payment(
            revision,
            caster,
            Query::ManaPayment {
                action: Box::new(announce()),
                abilities: uses.clone(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected staged funding form");
    };
    assert_eq!(funds.cost, cost);
    assert_eq!(funds.available, BLUE_BLACK);
    g.reject(caster, revision, announce());
    g.reject(caster, revision, staged(announce(), vec![uses[0]]));
    g.reject(caster, revision, staged(announce(), vec![uses[0], uses[0]]));
    g.reject(caster.opponent(), revision, pay_strix());
    assert_eq!(
        SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap()),
        frames
    );
    assert_face(&g.view(caster), CARD);
    assert_no_private_id(&g.view(caster.opponent()), CARD);
    if bot {
        g.bot(&pay_strix());
    } else {
        g.act(pay_strix());
    }
    let view = g.view(caster);
    let [spell] = view.stack.as_slice() else {
        panic!("expected one creature spell");
    };
    assert_eq!(spell.controller, caster);
    assert_eq!(spell.kind, SpellKind::Creature);
    assert_ne!(spell.object, CARD);
    assert_face(&view, spell.object);
    let mut funding: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == caster && o.zone == Battlefield && o.tapped)
        .map(|o| o.card.as_str())
        .collect();
    funding.sort_unstable();
    assert_eq!(funding, ["Island", "Swamp"]);
    let paid = json!({"funding": funding, "mana_value": view.mana_values[&spell.object], "state": state(g, caster)});
    (spell.object, paid)
}

fn assert_entry(g: &Fixture<'_>, caster: Player, spell: Id, triggers: bool) -> (Id, Value) {
    let view = g.view(caster);
    let id = public_id(&view, STRIX, Battlefield);
    assert_ne!(id, spell);
    assert_ne!(id, CARD);
    assert_face(&view, id);
    assert_eq!(view.stack.len(), usize::from(triggers));
    if let Some(trigger) = view.stack.first() {
        assert_ne!(trigger.object, id);
        assert_eq!(trigger.controller, caster);
        assert_eq!(
            trigger.kind,
            SpellKind::TriggeredAbility {
                source: id,
                source_card: STRIX.into(),
                instructions: vec![Instruction::Draw { count: 1 }],
            }
        );
    }
    assert!(!view.state.own_hand.iter().any(|o| o.card == CASTER_LIBRARY));
    assert!(matches!(
        g.0.observe(caster).unwrap().prompt,
        Some(Prompt::Priority(_))
    ));
    (
        id,
        json!({"body": body(&view, id), "draw_trigger": triggers, "state": state(g, caster)}),
    )
}

fn respond(g: &mut Fixture<'_>, opponent: Player, card: &str, target: Id) {
    g.pass();
    assert_eq!(g.game().decision_actor(), Some(opponent));
    let view = g.view(opponent);
    let answer = view
        .state
        .own_hand
        .iter()
        .find(|o| o.card == card)
        .unwrap()
        .id;
    let lands: &[(&str, Mana)] = match card {
        "Counterspell" => &[("Island", Mana::Blue), ("Island", Mana::Blue)],
        "Stifle" => &[("Island", Mana::Blue)],
        "Disenchant" => &[("Plains", Mana::White), ("Forest", Mana::Green)],
        _ => unreachable!("{card}"),
    };
    let mut uses = Vec::new();
    let mut payment = [0; 6];
    for &(name, mana) in lands {
        let land = view
            .state
            .public_objects
            .iter()
            .find(|o| {
                o.owner == opponent
                    && o.zone == Battlefield
                    && o.card == name
                    && !uses.iter().any(|u: &ManaUse| u.source == o.id)
            })
            .unwrap();
        uses.push(use_mana(land.id.0, mana));
        payment[mana.index()] += 1;
    }
    assert!(
        g.query_cast(opponent, answer)
            .targets
            .contains(&Target::Object(target))
    );
    g.act(staged(
        cast(answer.0, Target::Object(target), payment),
        uses,
    ));
    g.pair();
}

fn casting_window(defs: &Definitions, caster: Player, name: &str) {
    let opponent = caster.opponent();
    let mut objects = setup(caster, name != "empty-library");
    let (support, answer, lands): (_, Option<&str>, &[_]) = match name {
        "countered" => (None, Some("Counterspell"), &["Island", "Island"]),
        "stifled" => (None, Some("Stifle"), &["Island"]),
        "source-removed" => (None, Some("Disenchant"), &["Plains", "Forest"]),
        "torpor-orb" => (Some("Torpor Orb"), None, &[]),
        "notion-thief" => (Some("Notion Thief"), None, &[]),
        _ => (None, None, &[]),
    };
    objects.extend(support.map(|name| object(name, opponent, Battlefield)));
    objects.extend(answer.map(|name| object(name, opponent, Hand)));
    objects.extend(lands.iter().map(|land| object(land, opponent, Battlefield)));
    let library_ids: Vec<_> = objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Library)
        .map(|(i, _)| Id(i as u64 + 1))
        .collect();
    let mut g = fixture(defs, caster, caster, name, objects);
    let (spell, paid) = cast_strix(&mut g, caster, name == "bot-draw");
    assert!(g.view(caster).state.own_hand.is_empty());
    let (mut entry, mut response) = (Value::Null, Value::Null);
    if name == "countered" {
        respond(&mut g, opponent, answer.unwrap(), spell);
        let grave = public_id(&g.view(caster), STRIX, Graveyard);
        assert_ne!(grave, spell);
        assert_ne!(grave, CARD);
    } else {
        g.pair();
        let (id, entered) = assert_entry(&g, caster, spell, name != "torpor-orb");
        entry = entered;
        if let Some(card) = answer {
            let trigger = g.top(caster);
            let target = if name == "source-removed" {
                id
            } else {
                trigger
            };
            respond(&mut g, opponent, card, target);
            if name == "source-removed" {
                assert_ne!(public_id(&g.view(caster), STRIX, Graveyard), id);
                assert_eq!(g.top(caster), trigger);
                assert_eq!(g.view(caster).stack[0].controller, caster);
            }
            response = state(&g, caster);
        }
        if !g.view(caster).stack.is_empty() {
            g.pair();
        }
    }

    let a = g.view(caster);
    let b = g.view(opponent);
    for view in [&a, &b] {
        assert!(
            view.stack.is_empty() && view.resolving.is_none() && view.revealed_cards.is_empty()
        );
        for id in &library_ids {
            assert_no_private_id(view, *id);
        }
    }
    assert_eq!(
        a.progress,
        if name == "empty-library" {
            Progress::Winner(opponent)
        } else {
            Progress::Active
        }
    );
    let draws = match name {
        "draw" | "source-removed" | "bot-draw" => [Some(CASTER_LIBRARY), None],
        "notion-thief" => [None, Some(OPPONENT_LIBRARY)],
        _ => [None, None],
    };
    for (view, drawn) in [a, b].iter().zip(draws) {
        assert_eq!(
            view.state
                .own_hand
                .iter()
                .filter(|o| o.card != PRIVATE_HAND)
                .map(|o| o.card.as_str())
                .collect::<Vec<_>>(),
            drawn.into_iter().collect::<Vec<_>>(),
        );
    }
    let record = replay(&g);
    if !["bot-draw", "empty-library"].contains(&name) {
        export(
            "STRIX_PROJECTIONS",
            &record.case.name,
            &json!({
                "paid_stack": paid,
                "entry": entry,
                "after_response": response,
                "combat": null,
                "final": state(&g, caster),
            }),
        );
    }
}

fn combat(defs: &Definitions, attacker: Player) {
    let defender = attacker.opponent();
    let mut g = fixture(
        defs,
        attacker,
        attacker,
        "combat",
        vec![
            object(STRIX, attacker, Battlefield),
            object(GROUNDER, defender, Battlefield),
            object(FLIER, defender, Battlefield),
            object(OPPONENT_LIBRARY, defender, Library),
            object(CASTER_LIBRARY, attacker, Library),
        ],
    );
    assert_face(&g.view(attacker), CARD);
    let initial = body(&g.view(attacker), CARD);
    assert!(g.view(attacker).stack.is_empty());
    g.pair(); // First main to beginning of combat.
    g.pair(); // Attacker declaration.
    g.act(Action::DeclareAttackers {
        attackers: vec![CARD],
    });
    g.pair();
    let Some(Prompt::Turn(TurnPrompt::Blockers(blocks))) = g.0.observe(defender).unwrap().prompt
    else {
        panic!("expected blocker declaration");
    };
    let view = g.view(defender);
    let ground = public_id(&view, GROUNDER, Battlefield);
    let flier = public_id(&view, FLIER, Battlefield);
    let block = Block {
        blocker: flier,
        attacker: CARD,
    };
    assert_eq!(blocks.legal_pairs, std::slice::from_ref(&block));
    g.reject(
        defender,
        g.0.revision,
        Action::DeclareBlockers {
            blocks: vec![Block {
                blocker: ground,
                attacker: CARD,
            }],
        },
    );
    g.act(Action::DeclareBlockers {
        blocks: vec![block],
    });
    g.pair();
    for (seat, source, target, power) in [(attacker, CARD, flier, 1), (defender, flier, CARD, 3)] {
        let Some(Prompt::Turn(TurnPrompt::CombatDamage(prompt))) =
            g.0.observe(seat).unwrap().prompt
        else {
            panic!("expected {seat:?}'s combat damage assignment");
        };
        let [choice] = prompt.sources.as_slice() else {
            panic!("one combat damage source");
        };
        let recipient = Target::Object(target);
        assert_eq!(choice.source, source);
        assert_eq!(choice.power, power);
        assert_eq!(choice.recipients, [recipient]);
        g.act(Action::AssignCombatDamage {
            assignments: vec![DamageAssignment {
                source,
                damage: vec![DamagePortion {
                    recipient,
                    amount: power,
                }],
            }],
        });
    }
    assert_ne!(public_id(&g.view(attacker), STRIX, Graveyard), CARD);
    assert_ne!(public_id(&g.view(defender), FLIER, Graveyard), flier);
    assert_eq!(public_id(&g.view(defender), GROUNDER, Battlefield), ground);
    assert_eq!(g.view(attacker).state.life, [20; 2]);
    let record = replay(&g);
    export(
        "STRIX_PROJECTIONS",
        &record.case.name,
        &json!({
            "paid_stack": null,
            "entry": null,
            "after_response": null,
            "combat": {
                "body": initial,
                "legal_blockers": blocks.legal_pairs.iter().map(|pair| {
                    &view.state.public_objects.iter().find(|o| o.id == pair.blocker).unwrap().card
                }).collect::<Vec<_>>(),
            },
            "final": state(&g, attacker),
        }),
    );
}

#[test]
fn frozen_windows_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<&str> = serde_json::from_str(include_str!(
        "../../../../fixtures/baleful-strix/windows.json"
    ))
    .unwrap();
    for seat in SEATS {
        for window in &windows {
            if *window == "combat" {
                combat(&defs, seat);
            } else {
                casting_window(&defs, seat, window);
            }
        }
    }
}

#[test]
fn bot_and_empty_library_follow_the_shared_draw_path_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        casting_window(&defs, seat, "bot-draw");
        casting_window(&defs, seat, "empty-library");
    }
}

#[test]
fn ordinary_cast_rejects_wrong_timing_and_colors_or_uses_pooled_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        let mut g = fixture(&defs, seat, seat.opponent(), "off-turn", setup(seat, true));
        g.pass(); // The Strix owner now has priority on the other turn.
        assert!(
            g.game()
                .creature_cast_prompt_for_payment(seat, CARD, true)
                .is_err()
        );
        g.reject(seat, g.0.revision, pay_strix());
        replay(&g);

        let mut objects = setup(seat, true);
        objects.push(object("Island", seat, Battlefield));
        let second_island = Id(objects.len() as u64);
        objects.push(object(STRIX, seat, Hand));
        let second_strix = Id(objects.len() as u64);
        let mut g = fixture(&defs, seat, seat, "pooled-mana", objects);
        let cast = announce();
        g.reject(
            seat,
            g.0.revision,
            staged(
                cast.clone(),
                vec![
                    use_mana(2, Mana::Blue),
                    use_mana(second_island.0, Mana::Blue),
                ],
            ),
        );
        tap(&mut g, 2, Mana::Blue);
        tap(&mut g, 3, Mana::Black);
        g.reject(seat, g.0.revision - 1, cast.clone());
        g.act(cast);
        let spell = g.top(seat);
        assert_eq!(g.view(seat).mana[seat.index()], [0; 6]);
        assert!(
            g.game()
                .creature_cast_prompt_for_payment(seat, second_strix, true)
                .is_err()
        );
        let cast_second = Action::CastCreature {
            spell: second_strix,
            payment: BLUE_BLACK,
        };
        g.reject(seat, g.0.revision, cast_second.clone());
        g.pair();
        assert_entry(&g, seat, spell, true);
        g.pair();
        assert!(
            g.game()
                .creature_cast_prompt_for_payment(seat, second_strix, true)
                .is_ok()
        );
        g.pair(); // Beginning of combat with the stack empty.
        assert!(
            g.game()
                .creature_cast_prompt_for_payment(seat, second_strix, true)
                .is_err()
        );
        g.reject(seat, g.0.revision, cast_second);
        replay(&g);
    }
}

#[test]
fn current_types_and_keywords_follow_the_shared_layers() {
    let defs = mtg_cards::turn_scenario_definitions();
    for seat in SEATS {
        let mut objects = setup(seat, true);
        objects.push(object("Unable to Scream", seat, Hand));
        let aura = Id(objects.len() as u64);
        objects.push(object("Island", seat, Battlefield));
        let spare = objects.len() as u64;
        let mut g = fixture(&defs, seat, seat, "layers", objects);
        let (spell, _) = cast_strix(&mut g, seat, false);
        g.pair();
        let (strix, _) = assert_entry(&g, seat, spell, true);
        g.pair();
        assert!(
            g.query_cast(seat, aura)
                .targets
                .contains(&Target::Object(strix))
        );
        g.act(staged(
            cast(aura.0, Target::Object(strix), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(spare, Mana::Blue)],
        ));
        g.pair();
        let view = g.view(seat);
        let changed = &view.characteristics[&strix];
        assert_eq!(
            changed.types,
            [CardType::Artifact, CardType::Creature].into()
        );
        assert_eq!(changed.subtypes, ["Bird".into(), "Toy".into()].into());
        assert_eq!(changed.stats, Some((0, 2)));
        assert!(changed.abilities.is_empty());
        assert_eq!(view.mana_values[&strix], 2);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.own_hand[0].card, CASTER_LIBRARY);
        replay(&g);
    }
}
