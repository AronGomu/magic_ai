//! Paired Session combat, private decisions and replay for Barrowgoyf.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const BARROW: &str = "Barrowgoyf";
const WINDOWS: &str = "fixtures/barrowgoyf/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 3, 0, 0, 0];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    opponent_graveyard: Vec<String>,
    opponent_permanent: Option<String>,
    #[serde(default)]
    block: bool,
    library: Vec<String>,
    mill: bool,
    recovery: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    a: Player,
    name: &str,
    file: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Barrowgoyf v1".into(),
            file: file.into(),
            method: format!("barrowgoyf-{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, owner: Player, zone: Zone, name: &str) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {zone:?} for {owner:?}"))
        .id
}

fn stats(view: &View, card: Id) -> Option<[i32; 2]> {
    view.characteristics[&card].stats.map(|(p, t)| [p, t])
}

fn attackers(g: &mut Fixture<'_>, turn_number: u32) -> AttackPrompt {
    for _ in 0..80 {
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(prompt)) => {
                if g.view(actor).turn.unwrap().number == turn_number {
                    return prompt;
                }
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            other => panic!("unexpected decision before declare attackers: {other:?}"),
        }
    }
    panic!("did not reach combat on turn {turn_number}")
}

fn strike(g: &mut Fixture<'_>, a: Player, sources: Vec<Id>, blocks: Vec<Block>) {
    g.act(Action::DeclareAttackers { attackers: sources });
    g.pair();
    g.act(Action::DeclareBlockers { blocks });
    g.pair();
    for seat in [a, a.opponent()] {
        let Some(Prompt::Turn(TurnPrompt::CombatDamage(prompt))) =
            g.0.observe(seat).unwrap().prompt
        else {
            panic!("expected {seat:?}'s damage assignment");
        };
        g.act(Action::AssignCombatDamage {
            assignments: prompt
                .sources
                .iter()
                .map(|source| {
                    let &[recipient] = source.recipients.as_slice() else {
                        panic!("expected one damage recipient");
                    };
                    DamageAssignment {
                        source: source.source,
                        damage: vec![DamagePortion {
                            recipient,
                            amount: source.power,
                        }],
                    }
                })
                .collect(),
        });
    }
}

fn state(g: &Fixture<'_>, a: Player, barrow: Id) -> Value {
    let b = a.opponent();
    let view = g.view(a);
    let zones = |zone| {
        [a, b].map(|seat| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|card| card.owner == seat && card.zone == zone)
                .map(|card| card.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    let mut own_hand: Vec<_> = view.state.own_hand.iter().map(|card| &card.card).collect();
    own_hand.sort_unstable();
    let seats = [a, b];
    json!({
        "stats": view.creatures.iter().find(|c| c.object == barrow).map(|c| [c.power, c.toughness]),
        "life": seats.map(|seat| view.state.life[seat.index()]),
        "library_sizes": seats.map(|seat| view.state.library_sizes[seat.index()]),
        "graveyards": zones(Graveyard),
        "exile": zones(Exile),
        "own_hand": own_hand,
        "stack": view.stack.len(),
    })
}

fn mill(mill: bool) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::MayMill { mill },
    }
}

fn recover(card: Option<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PutMilledCardInHand { card },
    }
}

fn assert_trigger(g: &Fixture<'_>, a: Player, source: Id, count: usize) {
    let view = g.view(a);
    let [spell] = view.stack.as_slice() else {
        panic!("expected one Barrowgoyf trigger");
    };
    assert_eq!(spell.controller, a);
    assert_eq!(
        spell.kind,
        SpellKind::TriggeredAbility {
            source,
            source_card: BARROW.into(),
            instructions: vec![Instruction::MayMillThenPutCardInHand {
                count,
                card_type: CardType::Creature,
            }],
        }
    );
}

fn expect_mill(g: &Fixture<'_>, a: Player, count: usize) {
    assert_eq!(
        g.0.observe(a).unwrap().prompt,
        Some(Prompt::Resolution(ResolutionPrompt::MayMill {
            actor: a,
            count
        }))
    );
    assert!(g.0.observe(a.opponent()).unwrap().prompt.is_none());
    assert_eq!(
        g.game().resolution_prompt(a.opponent()),
        Err(Error::Priority)
    );
}

fn reject(g: &mut Fixture<'_>, actor: Player, action: Action) -> (usize, Decision) {
    g.reject(actor, g.0.revision, action.clone());
    (
        g.0.game.as_ref().unwrap().log.len(),
        Decision { actor, action },
    )
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os(variable) {
        std::fs::write(Path::new(&directory).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, illegal: &[(usize, Decision)]) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    let hidden_library_ids: Vec<_> = record
        .case
        .setup
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Library)
        .map(|(index, _)| Id(index as u64 + 1))
        .collect();
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (own, other) in [(one, two), (two, one)] {
            for id in hidden_library_ids
                .iter()
                .copied()
                .chain(other.state.own_hand.iter().map(|card| card.id))
            {
                assert!(!own.characteristics.contains_key(&id));
                assert!(!own.state.own_hand.iter().any(|card| card.id == id));
            }
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    for (index, decision) in illegal {
        let mut altered = record.clone();
        altered.case.decisions[*index] = decision.clone();
        assert!(rules::execute(&altered.case, defs).is_err());
        assert!(rules::verify(&altered, defs).is_err());
    }
    for seat in SEATS {
        let mut altered = record.clone();
        altered.checkpoints.last_mut().unwrap().observations[seat.index()]
            .state
            .life[seat.index()] += 1;
        assert!(rules::verify(&altered, defs).is_err());
    }
    write("BARROWGOYF_RECORDINGS", &record.case.name, &bytes);
}

#[test]
fn paired_native_combat_and_resolution_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("BARROWGOYF_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/barrowgoyf/windows.json")).unwrap();
    for window in windows {
        for a in SEATS {
            let b = a.opponent();
            let mut objects = vec![
                object(BARROW, a, Battlefield),
                object("Lotus Petal", a, Graveyard),
                object("Delver of Secrets", a, Exile),
                object("Lightning Bolt", b, Hand),
                object("Island", b, Library),
            ];
            objects.extend(
                window
                    .opponent_graveyard
                    .iter()
                    .map(|name| object(name, b, Graveyard)),
            );
            objects.extend(
                window
                    .opponent_permanent
                    .iter()
                    .map(|name| object(name, b, Battlefield)),
            );
            objects.extend(window.library.iter().map(|name| object(name, a, Library)));
            let mut g = fixture(&defs, a, &window.name, WINDOWS, objects);
            let barrow = find(&g.view(a), a, Battlefield, BARROW);
            let card = &g.view(a).characteristics[&barrow];
            assert!(card.abilities.contains("Deathtouch") && card.abilities.contains("Lifelink"));
            assert_eq!(card.subtypes, ["Lhurgoyf".into()].into());
            let power = match window.name.as_str() {
                "blocked" => 1,
                "decline-recovery" => 3,
                _ => 2,
            };
            assert_eq!(card.stats, Some((power, power + 1)));
            let before = state(&g, a, barrow);
            assert!(attackers(&mut g, 1).candidates.contains(&barrow));
            let blocks = if window.block {
                vec![Block {
                    attacker: barrow,
                    blocker: find(&g.view(a), b, Battlefield, "Grizzly Bears"),
                }]
            } else {
                vec![]
            };
            strike(&mut g, a, vec![barrow], blocks);
            let dealt = state(&g, a, barrow);
            assert_eq!(
                dealt["life"],
                json!([20 + power, if window.block { 20 } else { 20 - power }])
            );
            let mut illegal = vec![];
            if window.block {
                // One deathtouch damage kills the 2/2, which deals lethal damage back.
                assert_eq!(dealt["stack"], 0);
                assert_eq!(dealt["stats"], Value::Null);
                assert_eq!(
                    dealt["graveyards"],
                    json!([[BARROW, "Lotus Petal"], ["Grizzly Bears"]])
                );
            } else {
                let count = usize::try_from(power).unwrap();
                assert_trigger(&g, a, barrow, count);
                g.pair();
                if window.library.len() < count {
                    assert!(matches!(
                        g.0.observe(a).unwrap().prompt,
                        Some(Prompt::Priority(_))
                    ));
                    assert_eq!(
                        g.view(a).state.library_sizes[a.index()],
                        window.library.len()
                    );
                    g.reject(a, g.0.revision, mill(true));
                } else {
                    expect_mill(&g, a, count);
                    g.reject(b, g.0.revision, mill(window.mill));
                    g.reject(a, g.0.revision - 1, mill(window.mill));
                    illegal.push(reject(&mut g, a, recover(None)));
                    let bot = window.name == "take-creature" && a == Player::Two;
                    if bot {
                        g.bot(&mill(true));
                    } else {
                        g.act(mill(window.mill));
                    }
                    if let Some(Prompt::Resolution(ResolutionPrompt::PutMilledCardInHand {
                        actor,
                        cards,
                    })) = g.0.observe(a).unwrap().prompt
                    {
                        assert_eq!(actor, a);
                        assert!(window.mill);
                        assert!(g.0.observe(b).unwrap().prompt.is_none());
                        let expected = if window.name == "decline-recovery" {
                            vec!["Delver of Secrets", "Grizzly Bears"]
                        } else {
                            vec!["Delver of Secrets"]
                        };
                        assert_eq!(
                            cards.iter().map(|c| c.card.as_str()).collect::<Vec<_>>(),
                            expected
                        );
                        let old_exile = find(&g.view(a), a, Exile, "Delver of Secrets");
                        let destination = if window.name == "replacement" {
                            Exile
                        } else {
                            Graveyard
                        };
                        for card in &cards {
                            assert_eq!(card.zone, destination);
                            assert_ne!(card.id, old_exile);
                            assert!(g.view(b).state.public_objects.contains(card));
                            if destination == Exile {
                                assert_eq!(card.counters[&mtg_core::CounterKind::Void], 1);
                            }
                        }
                        let noncreature = find(&g.view(a), a, destination, "Swamp");
                        illegal.push(reject(&mut g, a, recover(Some(old_exile))));
                        g.reject(a, g.0.revision, recover(Some(noncreature)));
                        g.reject(b, g.0.revision, recover(Some(cards[0].id)));
                        let selected = window
                            .recovery
                            .as_ref()
                            .map(|name| cards.iter().find(|card| &card.card == name).unwrap().id);
                        let after_mill_power = match window.name.as_str() {
                            "replacement" => 2,
                            "decline-recovery" => 5,
                            _ => 4,
                        };
                        assert_eq!(
                            stats(&g.view(a), barrow),
                            Some([after_mill_power, after_mill_power + 1])
                        );
                        if bot {
                            g.bot(&recover(selected));
                        } else {
                            g.act(recover(selected));
                        }
                        if let Some(selected) = selected {
                            let name = window.recovery.as_deref().unwrap();
                            let hand_id = find(&g.view(a), a, Hand, name);
                            assert_ne!(selected, hand_id);
                            assert!(!g.view(a).characteristics.contains_key(&selected));
                            assert!(!g.view(b).characteristics.contains_key(&hand_id));
                            assert_eq!(g.view(b).revealed_cards, [name]);
                        }
                    } else {
                        assert!(!window.mill || window.name == "no-creature");
                        assert!(window.recovery.is_none());
                    }
                }
            }
            let after = state(&g, a, barrow);
            assert_eq!(after["stack"], 0);
            let after_power = match window.name.as_str() {
                "blocked" => None,
                "take-creature" => Some(3),
                "decline-recovery" => Some(5),
                "no-creature" => Some(4),
                _ => Some(2),
            };
            assert_eq!(after["stats"], json!(after_power.map(|p| [p, p + 1])));
            let milled = if window.mill && !window.block && window.library.len() >= power as usize {
                power as usize
            } else {
                0
            };
            assert_eq!(
                after["library_sizes"],
                json!([window.library.len() - milled, 1])
            );
            assert_eq!(
                after["own_hand"],
                json!(window.recovery.iter().collect::<Vec<_>>())
            );
            replay(&g, &illegal);
            write(
                "BARROWGOYF_PROJECTIONS",
                &format!("{}-{a:?}", window.name),
                &serde_json::to_vec(&json!({"before": before, "dealt": dealt, "after": after}))
                    .unwrap(),
            );
        }
    }
}

#[test]
fn paired_copy_hits_simultaneously_and_second_trigger_rechecks_library_size() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "copy-and-order",
            file!(),
            vec![
                object(BARROW, a, Battlefield),
                object("Mockingbird", a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Lotus Petal", a, Graveyard),
                object("Ponder", b, Graveyard),
                object("Brainstorm", a, Library),
                object("Swamp", a, Library),
                object("Grizzly Bears", a, Library),
                object("Island", a, Library),
                object("Swamp", b, Library),
            ],
        );
        let view = g.view(a);
        let barrow = find(&view, a, Battlefield, BARROW);
        let bird = find(&view, a, Hand, "Mockingbird");
        for land in view
            .state
            .public_objects
            .iter()
            .filter(|card| card.zone == Battlefield && card.owner == a && card.card == "Island")
        {
            g.act(Action::TapForMana { source: land.id });
        }
        g.act(Action::CastSpellWithX {
            spell: bird,
            x: 2,
            payment: [0, 3, 0, 0, 0, 0],
        });
        g.pair();
        g.act(Action::ChooseEntryCopy {
            template: Some(barrow),
        });
        let view = g.view(a);
        let copy = view
            .state
            .public_objects
            .iter()
            .find(|card| {
                card.zone == Battlefield && card.uncopied_face.as_deref() == Some("Mockingbird")
            })
            .unwrap()
            .id;
        assert_eq!(stats(&view, copy), Some([2, 3]));
        assert_eq!(
            view.characteristics[&copy].subtypes,
            ["Lhurgoyf".into(), "Bird".into()].into()
        );
        assert!(!attackers(&mut g, 1).candidates.contains(&copy));
        g.act(Action::DeclareAttackers { attackers: vec![] });
        assert!(attackers(&mut g, 3).candidates.contains(&copy));
        strike(&mut g, a, vec![barrow, copy], vec![]);

        let view = g.view(a);
        assert_eq!([a, b].map(|seat| view.state.life[seat.index()]), [24, 16]);
        let Some(Prompt::Triggers(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected both triggers from the simultaneous damage");
        };
        let [first, second] = prompt.abilities.as_slice() else {
            panic!("expected two abilities");
        };
        let invalid_order = reject(
            &mut g,
            a,
            Action::OrderTriggers {
                abilities: vec![first.object, first.object],
            },
        );
        g.act(Action::OrderTriggers {
            abilities: vec![second.object, first.object],
        });
        assert_eq!(g.top(a), first.object);
        g.pair();
        expect_mill(&g, a, 2);
        g.act(mill(true));
        let Some(Prompt::Resolution(ResolutionPrompt::PutMilledCardInHand { cards, .. })) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected the creature in the first batch");
        };
        assert_eq!(cards[0].card, "Grizzly Bears");
        g.act(recover(None));
        assert_eq!(g.top(a), second.object);
        assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
        assert_eq!(stats(&g.view(a), barrow), Some([4, 5]));
        g.pair();
        assert!(g.view(a).stack.is_empty());
        assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
        replay(&g, &[invalid_order]);
    }
}

#[test]
fn paired_cast_and_damage_count_survives_graveyard_change_and_source_bounce() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "cast-and-respond",
            file!(),
            vec![
                object(BARROW, a, Hand),
                object("Swamp", a, Battlefield),
                object("Swamp", a, Battlefield),
                object("Swamp", a, Battlefield),
                object("Tormod's Crypt", a, Battlefield),
                object("Lotus Petal", a, Graveyard),
                object("Ponder", b, Graveyard),
                object("Island", b, Battlefield),
                object("Into the Flood Maw", b, Hand),
                object("Island", a, Library),
                object("Swamp", a, Library),
                object("Grizzly Bears", a, Library),
                object("Brainstorm", a, Library),
                object("Island", b, Library),
            ],
        );
        let view = g.view(a);
        let hand = find(&view, a, Hand, BARROW);
        assert_eq!(stats(&view, hand), Some([2, 3]));
        let Prompt::CreatureCast(prompt) =
            g.0.query_for_payment(g.0.revision, a, Query::CreatureCast(hand), true)
                .unwrap()
        else {
            panic!("expected the ordinary creature cast");
        };
        assert_eq!(prompt.cost.generic, 2);
        assert_eq!(prompt.cost.required, [0, 0, 1, 0, 0, 0]);
        let swamps: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|card| card.zone == Battlefield && card.card == "Swamp")
            .map(|card| card.id)
            .collect();
        let cast = Action::CastCreature {
            spell: hand,
            payment: BLACK,
        };
        let bad_cast = reject(&mut g, a, cast.clone());
        for source in swamps {
            g.act(Action::TapForMana { source });
        }
        g.act(cast);
        let stacked = g.top(a);
        assert_ne!(stacked, hand);
        assert_eq!(g.view(b).mana_values[&stacked], 3);
        assert_eq!(stats(&g.view(b), stacked), Some([2, 3]));
        g.pair();
        let barrow = find(&g.view(a), a, Battlefield, BARROW);
        assert_ne!(barrow, stacked);
        assert!(!attackers(&mut g, 1).candidates.contains(&barrow));
        g.reject(
            a,
            g.0.revision,
            Action::DeclareAttackers {
                attackers: vec![barrow],
            },
        );
        g.act(Action::DeclareAttackers { attackers: vec![] });
        assert!(attackers(&mut g, 3).candidates.contains(&barrow));
        strike(&mut g, a, vec![barrow], vec![]);
        assert_trigger(&g, a, barrow, 2);

        let crypt = find(&g.view(a), a, Battlefield, "Tormod's Crypt");
        g.act(Action::ActivateArtifact {
            source: crypt,
            target: b,
        });
        g.pair();
        assert_trigger(&g, a, barrow, 2);
        assert_eq!(stats(&g.view(a), barrow), Some([1, 2]));
        g.pass();
        let island = find(&g.view(b), b, Battlefield, "Island");
        let bounce = find(&g.view(b), b, Hand, "Into the Flood Maw");
        g.act(Action::TapForMana { source: island });
        g.act(Action::Cast {
            spell: bounce,
            target: Target::Object(barrow),
            payment: BLUE,
        });
        g.pair();
        assert_trigger(&g, a, barrow, 2);
        assert!(!g.view(b).characteristics.contains_key(&barrow));
        g.pair();
        expect_mill(&g, a, 2);
        g.act(mill(true));
        let Some(Prompt::Resolution(ResolutionPrompt::PutMilledCardInHand { cards, .. })) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected the milled creature");
        };
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].card, "Grizzly Bears");
        let invalid_source = reject(&mut g, a, recover(Some(barrow)));
        g.act(recover(Some(cards[0].id)));
        assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
        assert!(g.view(a).stack.is_empty());
        replay(&g, &[bad_cast, invalid_source]);
    }
}
