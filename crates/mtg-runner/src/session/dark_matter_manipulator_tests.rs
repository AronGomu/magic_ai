//! Ordinary play and strict paired-seat observation of mill and live power.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Dark Matter Manipulator";
const CRYPT: &str = "Tormod's Crypt";
const VOIDWALKER: &str = "Dauthi Voidwalker";
const INVOKE: &str = "Invoke the Winds";
const INPUT: &str = "fixtures/dark-matter-manipulator/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    graveyard: usize,
    opponent_graveyard: usize,
    library: Vec<String>,
    power_before_mill: i32,
    power_after_mill: i32,
    #[serde(default)]
    crypt: bool,
    #[serde(default)]
    voidwalker: bool,
    #[serde(default)]
    change_controller: bool,
}

fn windows() -> Vec<Window> {
    serde_json::from_str(include_str!(
        "../../../../fixtures/dark-matter-manipulator/windows.json"
    ))
    .unwrap()
}

fn setup(actor: Player, window: &Window) -> Vec<SetupObject> {
    let other = actor.opponent();
    let mut objects = vec![
        object(CARD, actor, Hand),
        object("Swamp", actor, Battlefield),
        object("Island", actor, Battlefield),
        object("Swamp", other, Library),
        object("Brainstorm", other, Hand),
    ];
    objects.extend(
        std::iter::repeat_with(|| object("Forest", actor, Graveyard)).take(window.graveyard),
    );
    objects.extend(
        std::iter::repeat_with(|| object("Forest", other, Graveyard))
            .take(window.opponent_graveyard),
    );
    objects.extend(
        window
            .library
            .iter()
            .map(|card| object(card, actor, Library)),
    );
    if window.crypt {
        objects.push(object(CRYPT, other, Battlefield));
    }
    if window.voidwalker {
        objects.push(object(VOIDWALKER, other, Battlefield));
    }
    if window.change_controller {
        objects.push(object(INVOKE, other, Hand));
        objects.extend(std::iter::repeat_with(|| object("Island", other, Battlefield)).take(5));
    }
    objects
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Dark Matter Manipulator v1".into(),
            file: INPUT.into(),
            method: name.into(),
            license: "project".into(),
        },
    )
}

fn find<'a>(view: &'a View, name: &str, owner: Player, zone: Zone) -> &'a PublicObject {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|card| card.card == name && card.owner == owner && card.zone == zone)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
}

fn check_printed(view: &View, id: Id) {
    let value = &view.characteristics[&id];
    assert_eq!(value.name, CARD);
    assert_eq!(value.types, [CardType::Creature].into());
    assert_eq!(value.colors, [Color::Black].into());
    assert_eq!(value.subtypes, ["Human".into(), "Warlock".into()].into());
    assert!(value.supertypes.is_empty());
    assert_eq!(value.stats, Some((1, 2)));
    assert_eq!(view.mana_values[&id], 1);
}

fn announce(g: &mut Fixture<'_>, actor: Player, bot: bool) -> Id {
    let view = g.view(actor);
    let hand = find(&view, CARD, actor, Hand).id;
    let swamp = find(&view, "Swamp", actor, Battlefield).id;
    let island = find(&view, "Island", actor, Battlefield).id;
    check_printed(&view, hand);
    assert_no_private_id(&g.view(actor.opponent()), hand);
    let revision = g.0.revision;
    let Prompt::CreatureCast(prompt) =
        g.0.query_for_payment(revision, actor, Query::CreatureCast(hand), true)
            .unwrap()
    else {
        panic!("expected the ordinary creature casting form")
    };
    assert_eq!((prompt.actor, prompt.spell), (actor, hand));
    assert_eq!(
        prompt.cost,
        ManaCost {
            required: [0, 0, 1, 0, 0, 0],
            ..Default::default()
        }
    );
    let cast = Action::CastCreature {
        spell: hand,
        payment: BLACK,
    };
    let funded = staged(cast.clone(), vec![use_mana(swamp.0, Mana::Black)]);
    g.reject(actor, revision, cast);
    g.reject(
        actor,
        revision,
        staged(
            Action::CastCreature {
                spell: hand,
                payment: BLUE,
            },
            vec![use_mana(island.0, Mana::Blue)],
        ),
    );
    g.reject(actor.opponent(), revision, funded.clone());
    g.reject(actor, revision + 1, funded.clone());
    if bot {
        g.bot(&funded);
    } else {
        g.act(funded);
    }

    let after = g.view(actor);
    let [spell] = after.stack.as_slice() else {
        panic!("expected one creature spell")
    };
    assert_ne!(spell.object, hand);
    assert_eq!(spell.controller, actor);
    assert!(matches!(spell.kind, SpellKind::Creature));
    assert_eq!(after.characteristics[&spell.object].zone, Stack);
    assert!(after.state.own_hand.iter().all(|card| card.id != hand));
    assert!(find(&after, "Swamp", actor, Battlefield).tapped);
    assert!(!find(&after, "Island", actor, Battlefield).tapped);
    assert_eq!(after.mana[actor.index()], [0; 6]);
    check_printed(&after, spell.object);
    assert!(
        g.0.query_for_payment(g.0.revision, actor, Query::CreatureCast(spell.object), true)
            .is_err()
    );
    spell.object
}

fn mill_trigger(g: &Fixture<'_>, actor: Player, source: Id) -> Id {
    let view = g.view(actor);
    let [trigger] = view.stack.as_slice() else {
        panic!("expected exactly one mill trigger")
    };
    assert_ne!(trigger.object, source);
    assert_eq!(trigger.controller, actor);
    assert_eq!(
        trigger.kind,
        SpellKind::TriggeredAbility {
            source,
            source_card: CARD.into(),
            instructions: vec![Instruction::Mill { count: 3 }],
        }
    );
    trigger.object
}

fn enter(g: &mut Fixture<'_>, actor: Player, spell: Id) -> Id {
    g.pair();
    let id = find(&g.view(actor), CARD, actor, Battlefield).id;
    assert_ne!(spell, id);
    mill_trigger(g, actor, id);
    id
}

fn stats(g: &Fixture<'_>, id: Id, controller: Player, expected: (i32, i32)) {
    for seat in SEATS {
        let view = g.view(seat);
        assert_eq!(view.characteristics[&id].controller, controller);
        assert_eq!(view.characteristics[&id].stats, Some(expected));
    }
}

fn zone_cards(view: &View, owner: Player, destination: Zone) -> Vec<&PublicObject> {
    let mut cards: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|card| card.zone == destination && card.owner == owner)
        .collect();
    cards.sort_by_key(|card| &card.card);
    cards
}

fn projection(g: &Fixture<'_>, actor: Player, id: Id) -> Value {
    let view = g.view(actor);
    let players = [actor, actor.opponent()];
    let graveyards = players.map(|owner| {
        zone_cards(&view, owner, Graveyard)
            .into_iter()
            .map(|card| &card.card)
            .collect::<Vec<_>>()
    });
    let exile = players.map(|owner| {
        zone_cards(&view, owner, Exile)
            .into_iter()
            .map(|card| {
                json!([
                    card.card,
                    card.counters.get(&CounterKind::Void).copied().unwrap_or(0)
                ])
            })
            .collect::<Vec<_>>()
    });
    json!({
        "stats": view.characteristics[&id].stats,
        "controller": if view.characteristics[&id].controller == actor { "caster" } else { "opponent" },
        "library_sizes": players.map(|player| view.state.library_sizes[player.index()]),
        "graveyards": graveyards,
        "exile": exile,
        "stack_size": view.stack.len(),
    })
}

fn save(variable: &str, name: &str, data: &[u8]) {
    if let Some(output) = std::env::var_os(variable) {
        std::fs::write(Path::new(&output).join(format!("{name}.json")), data).unwrap();
    }
}

fn replay(g: &Fixture<'_>, name: &str) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for private in &own.state.own_hand {
                assert_no_private_id(other, private.id);
                assert!(!other.mana_values.contains_key(&private.id));
            }
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    save("MANIPULATOR_RECORDINGS", name, &bytes);
}

#[test]
fn dark_matter_manipulator_paired_mill_and_thresholds() {
    let defs = mtg_cards::turn_scenario_definitions();
    for window in windows() {
        for actor in SEATS {
            let other = actor.opponent();
            let name = format!("{}-{actor:?}", window.name);
            let mut g = fixture(&defs, actor, &name, setup(actor, &window));
            let spell = announce(&mut g, actor, false);
            let paid = projection(&g, actor, spell);
            let id = enter(&mut g, actor, spell);
            stats(&g, id, actor, (window.power_before_mill, 2));
            let entry = projection(&g, actor, id);
            assert_eq!(entry["library_sizes"], json!([window.library.len(), 1]));
            g.pair();
            stats(&g, id, actor, (window.power_after_mill, 2));
            let after = projection(&g, actor, id);
            let count = window.library.len().min(3);
            assert_eq!(
                after["library_sizes"],
                json!([window.library.len() - count, 1])
            );
            assert_eq!(after["stack_size"], 0);
            assert_eq!(g.view(actor).state.life, [20; 2]);
            let mut milled = window.library[..count].to_vec();
            milled.sort();
            let mut expected = vec!["Forest".to_string(); window.graveyard];
            if window.voidwalker {
                assert_eq!(
                    after["exile"][0],
                    json!(milled.iter().map(|name| (name, 1)).collect::<Vec<_>>())
                );
            } else {
                expected.extend(milled);
                expected.sort();
                assert_eq!(after["exile"][0], json!([]));
            }
            assert_eq!(
                after["graveyards"],
                json!([expected, vec!["Forest"; window.opponent_graveyard]])
            );
            let mut record = json!({"cast": paid, "entry": entry, "mill": after});
            if window.crypt {
                let crypt = find(&g.view(other), CRYPT, other, Battlefield).id;
                g.pass();
                g.act(Action::ActivateArtifact {
                    source: crypt,
                    target: actor,
                });
                stats(&g, id, actor, (3, 2));
                record["crypt_pending"] = projection(&g, actor, id);
                g.pair();
                stats(&g, id, actor, (1, 2));
                record["crypt_resolved"] = projection(&g, actor, id);
                assert_eq!(record["crypt_resolved"]["graveyards"][0], json!([]));
            }
            if window.change_controller {
                change_control(&mut g, other, id);
                assert_eq!(find(&g.view(other), CARD, actor, Battlefield).id, id);
                stats(&g, id, other, (5, 2));
                record["control_resolved"] = projection(&g, actor, id);
            }
            replay(&g, &name);
            save(
                "MANIPULATOR_PROJECTIONS",
                &name,
                &serde_json::to_vec_pretty(&record).unwrap(),
            );
        }
    }
}

#[test]
fn dark_matter_manipulator_ordinary_bot_funds_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let window = &windows()[1];
    for actor in SEATS {
        let name = format!("bot-{actor:?}");
        let mut g = fixture(&defs, actor, &name, setup(actor, window));
        let spell = announce(&mut g, actor, true);
        let id = enter(&mut g, actor, spell);
        g.pair();
        stats(&g, id, actor, (3, 2));
        replay(&g, &name);
    }
}

fn targeted(
    g: &Fixture<'_>,
    actor: Player,
    name: &str,
    target: Id,
    payment: [u16; 6],
    lands: &[(&str, Mana)],
) -> Action {
    let view = g.view(actor);
    let mut selected = std::collections::BTreeSet::new();
    let funding = lands
        .iter()
        .map(|(name, mana)| {
            let land = view
                .state
                .public_objects
                .iter()
                .find(|o| {
                    o.card == *name
                        && o.controller == actor
                        && o.zone == Battlefield
                        && !o.tapped
                        && selected.insert(o.id)
                })
                .unwrap();
            use_mana(land.id.0, *mana)
        })
        .collect();
    staged(
        cast(
            find(&view, name, actor, Hand).id.0,
            Target::Object(target),
            payment,
        ),
        funding,
    )
}

#[test]
fn dark_matter_manipulator_handles_spell_and_trigger_responses() {
    let defs = mtg_cards::turn_scenario_definitions();
    let window = &windows()[0];
    for actor in SEATS {
        let other = actor.opponent();
        for (response, lands, payment) in [
            (
                "Counterspell",
                vec![("Island", Mana::Blue); 2],
                [0, 2, 0, 0, 0, 0],
            ),
            ("Stifle", vec![("Island", Mana::Blue)], BLUE),
            (BOLT, vec![("Mountain", Mana::Red)], RED),
        ] {
            let name = format!("{response}-{actor:?}");
            let mut objects = setup(actor, window);
            objects.push(object(response, other, Hand));
            objects.extend(
                lands
                    .iter()
                    .map(|(name, _)| object(name, other, Battlefield)),
            );
            let mut g = fixture(&defs, actor, &name, objects);
            let spell = announce(&mut g, actor, false);
            let permanent = (response != "Counterspell").then(|| enter(&mut g, actor, spell));
            let target = match response {
                "Stifle" => mill_trigger(&g, actor, permanent.unwrap()),
                BOLT => permanent.unwrap(),
                _ => spell,
            };
            g.pass();
            g.act(targeted(&g, other, response, target, payment, &lands));
            g.pair();
            if response == BOLT {
                let departed = find(&g.view(actor), CARD, actor, Graveyard).id;
                assert_ne!(departed, target);
                assert_eq!(g.view(other).stack[0].controller, actor);
                g.pair();
                check_printed(&g.view(other), departed);
            } else if response == "Stifle" {
                stats(&g, permanent.unwrap(), actor, (1, 2));
            } else {
                let departed = find(&g.view(actor), CARD, actor, Graveyard).id;
                assert_ne!(departed, spell);
            }
            let view = g.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(
                view.state.library_sizes[actor.index()],
                if response == BOLT { 1 } else { 4 }
            );
            replay(&g, &name);
        }
    }
}

#[test]
fn dark_matter_manipulator_tracks_copies_and_ability_loss() {
    let defs = mtg_cards::turn_scenario_definitions();
    let window = &windows()[1];
    for actor in SEATS {
        let name = format!("copy-and-ability-loss-{actor:?}");
        let mut objects = setup(actor, window);
        objects.extend([
            object("Mockingbird", actor, Hand),
            object("Unable to Scream", actor, Hand),
            object("Disenchant", actor, Hand),
            object("Island", actor, Battlefield),
            object("Plains", actor, Battlefield),
            object("Forest", actor, Battlefield),
            object("Island", actor, Library),
            object("Mountain", actor, Library),
        ]);
        objects.extend(std::iter::repeat_with(|| object("Forest", actor, Graveyard)).take(4));
        let mut g = fixture(&defs, actor, &name, objects);
        let spell = announce(&mut g, actor, false);
        let id = enter(&mut g, actor, spell);
        g.pair();
        stats(&g, id, actor, (3, 2));

        let view = g.view(actor);
        let bird = find(&view, "Mockingbird", actor, Hand).id;
        let island = find(&view, "Island", actor, Battlefield).id;
        g.act(staged(
            Action::CastSpellWithX {
                spell: bird,
                x: 0,
                payment: BLUE,
            },
            vec![use_mana(island.0, Mana::Blue)],
        ));
        g.pair();
        g.act(Action::ChooseEntryCopy { template: Some(id) });
        let copy = g
            .view(actor)
            .state
            .public_objects
            .iter()
            .find(|o| o.uncopied_face.as_deref() == Some("Mockingbird"))
            .unwrap()
            .id;
        mill_trigger(&g, actor, copy);
        stats(&g, copy, actor, (3, 2));
        assert!(
            g.view(actor).characteristics[&copy]
                .abilities
                .contains("Flying")
        );
        g.pair();
        assert_eq!(g.view(actor).state.library_sizes[actor.index()], 0);
        stats(&g, id, actor, (5, 2));
        stats(&g, copy, actor, (5, 2));

        g.act(targeted(
            &g,
            actor,
            "Unable to Scream",
            id,
            BLUE,
            &[("Island", Mana::Blue)],
        ));
        g.pair();
        stats(&g, id, actor, (0, 2));
        stats(&g, copy, actor, (5, 2));
        let aura = find(&g.view(actor), "Unable to Scream", actor, Battlefield).id;
        g.act(targeted(
            &g,
            actor,
            "Disenchant",
            aura,
            [1, 0, 0, 0, 1, 0],
            &[("Plains", Mana::White), ("Forest", Mana::Green)],
        ));
        g.pair();
        stats(&g, id, actor, (5, 2));
        assert!(g.view(actor).stack.is_empty());

        stats(&g, copy, actor, (5, 2));
        replay(&g, &name);
    }
}

fn change_control(g: &mut Fixture<'_>, controller: Player, id: Id) {
    for _ in 0..40 {
        let player = g.game().decision_actor().unwrap();
        let turn = g.view(player).turn.unwrap();
        if (turn.number, turn.step) == (2, Step::PrecombatMain) {
            assert_eq!(player, controller);
            g.act(targeted(
                g,
                controller,
                INVOKE,
                id,
                [0, 5, 0, 0, 0, 0],
                &[("Island", Mana::Blue); 5],
            ));
            g.pair();
            assert!(g.view(controller).stack.is_empty());
            return;
        }
        match g.0.observe(player).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            prompt => panic!("unexpected turn decision: {prompt:?}"),
        }
    }
    panic!("second turn's main phase not reached");
}
