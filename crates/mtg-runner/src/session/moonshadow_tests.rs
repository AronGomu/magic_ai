//! Paired ordinary Session decisions for the frozen Moonshadow definition.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};
use std::path::Path;

const MOONSHADOW: &str = "Moonshadow";
const MINUS: CounterKind = CounterKind::MinusOneMinusOne;
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/moonshadow/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
    library: Vec<String>,
    events: Vec<Probe>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    name: String,
    spell: String,
    lands: Vec<String>,
    target: Option<String>,
    #[serde(default)]
    target_opponent: bool,
    #[serde(default)]
    target_self: bool,
    discard: Option<String>,
    waves: Vec<Vec<String>>,
    remaining: u16,
}

fn fixture<'a>(
    defs: &'a Definitions,
    a: Player,
    name: &str,
    file: &str,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.extend([
        object(MOONSHADOW, a, Hand),
        object("Ponder", a.opponent(), Hand),
        object("Forest", a.opponent(), Library),
        object("Island", a, Library),
    ]);
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Moonshadow v1".into(),
            file: file.into(),
            method: format!("{name}-{a:?}"),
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
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
        .id
}

fn fund(g: &mut Fixture<'_>, actor: Player, lands: &[impl AsRef<str>]) -> [u16; 6] {
    let mut payment = [0; 6];
    for land in lands {
        let name = land.as_ref();
        let view = g.view(actor);
        let land = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == name && o.zone == Battlefield && o.controller == actor && !o.tapped)
            .unwrap_or_else(|| panic!("no untapped {name} for {actor:?}"));
        let Definition::BasicLand { mana } = g.0.definitions[name] else {
            panic!("expected a basic land");
        };
        g.act(Action::TapForMana { source: land.id });
        payment[mana.index()] += 1;
    }
    payment
}

fn assert_public(view: &View, id: Id, name: &str) -> PublicObject {
    let object = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == id)
        .unwrap();
    assert_eq!(object.card, name);
    object.clone()
}

fn cast_moonshadow(g: &mut Fixture<'_>, a: Player, bot: bool) -> Value {
    let hand = find(&g.view(a), a, Hand, MOONSHADOW);
    let action = Action::CastCreature {
        spell: hand,
        payment: BLACK,
    };
    g.reject(a, g.0.revision, action.clone());
    assert_eq!(fund(g, a, &["Swamp"]), BLACK);
    let revision = g.0.revision;
    let query = Query::CreatureCast(hand);
    assert!(g.0.query(revision, a.opponent(), query.clone()).is_err());
    let Prompt::CreatureCast(prompt) = g.0.query(revision, a, query).unwrap() else {
        panic!("expected a creature cast");
    };
    assert_eq!(
        prompt.cost,
        ManaCost {
            required: BLACK,
            ..Default::default()
        }
    );
    assert_eq!(prompt.available, BLACK);
    assert!(prompt.x.is_none() && prompt.delve.is_none() && prompt.adventure.is_none());
    g.reject(a.opponent(), revision, action.clone());
    g.reject(
        a,
        revision,
        Action::CastCreature {
            spell: hand,
            payment: BLUE,
        },
    );
    if bot {
        g.bot(&action);
    } else {
        g.act(action.clone());
    }
    g.reject(a, revision, action);
    let view = g.view(a);
    let [spell] = view.stack.as_slice() else {
        panic!("expected Moonshadow on the stack")
    };
    assert_eq!(spell.controller, a);
    assert_eq!(spell.kind, SpellKind::Creature);
    assert_ne!(hand, spell.object);
    let object = assert_public(&view, spell.object, MOONSHADOW);
    assert_eq!(object.zone, Stack);
    assert!(object.counters.is_empty());
    let c = &view.characteristics[&spell.object];
    assert_eq!(c.types, [CardType::Creature].into());
    assert_eq!(c.subtypes, ["Elemental".into()].into());
    assert!(c.supertypes.is_empty());
    assert_eq!(c.colors, [Color::Black].into());
    assert_eq!(c.stats, Some((7, 7)));
    assert_eq!(view.mana_values[&spell.object], 1);
    let result = json!({
        "types": c.types, "subtypes": c.subtypes, "colors": c.colors,
        "stats": c.stats, "mana_value": view.mana_values[&spell.object],
        "black_paid": 1 - view.mana[a.index()][Mana::Black.index()], "targets": 0,
    });
    let stack = spell.object;
    g.pair();
    let view = g.view(a);
    assert!(view.stack.is_empty());
    let battlefield = find(&view, a, Battlefield, MOONSHADOW);
    assert_ne!(battlefield, stack);
    assert_eq!(moon_stats(&view, battlefield), (6, (1, 1)));
    assert!(
        view.characteristics[&battlefield]
            .abilities
            .contains("Menace")
    );
    result
}

fn moon_stats(view: &View, moon: Id) -> (u16, (i32, i32)) {
    let object = assert_public(view, moon, MOONSHADOW);
    assert_eq!(object.zone, Battlefield);
    (
        object.counters.get(&MINUS).copied().unwrap_or(0),
        view.characteristics[&moon].stats.unwrap(),
    )
}

fn state(g: &Fixture<'_>, a: Player, moon: Id) -> Value {
    let view = g.view(a);
    assert!(view.stack.is_empty());
    let seats = [a, a.opponent()];
    let zones = |zone| {
        seats.map(|owner| {
            let mut names: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == zone)
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        })
    };
    let (counters, stats) = moon_stats(&view, moon);
    json!({
        "counters": counters, "stats": stats,
        "menace": view.characteristics[&moon].abilities.contains("Menace"),
        "graveyards": zones(Graveyard), "exile": zones(Exile),
        "life": seats.map(|p| view.state.life[p.index()]),
        "library_sizes": seats.map(|p| view.state.library_sizes[p.index()]),
    })
}

fn triggers(view: &View, actor: Player, moon: Id) -> Vec<String> {
    view.stack
        .iter()
        .map(|spell| {
            assert_eq!(spell.controller, actor);
            let SpellKind::TriggeredAbility {
                source,
                source_card,
                instructions,
            } = &spell.kind
            else {
                panic!("expected a nontargeted trigger: {:?}", spell.kind);
            };
            if source_card == MOONSHADOW {
                assert_eq!(*source, moon);
                assert_eq!(
                    instructions,
                    &[Instruction::RemoveCountersFromSource {
                        kind: MINUS,
                        count: 1
                    }]
                );
            }
            source_card.clone()
        })
        .collect()
}

fn probe(g: &mut Fixture<'_>, a: Player, moon: Id, event: &Probe) -> Value {
    let view = g.view(a);
    let spell = find(&view, a, Hand, &event.spell);
    let payment = fund(g, a, &event.lands);
    let target = event
        .target
        .as_ref()
        .map(|name| {
            let owner = if event.target_opponent {
                a.opponent()
            } else {
                a
            };
            Target::Object(find(&view, owner, Battlefield, name))
        })
        .or_else(|| event.target_self.then_some(Target::Player(a)));
    let action = if let Some(target) = target {
        let prompt = g.query_cast(a, spell);
        assert!(prompt.targets.contains(&target));
        Action::Cast {
            spell,
            payment,
            target,
        }
    } else if g.0.definitions[&event.spell]
        .card_types()
        .contains(&CardType::Creature)
    {
        Action::CastCreature { spell, payment }
    } else {
        Action::CastSpell { spell, payment }
    };
    g.act(action);
    g.pair();
    if let Some(discard) = &event.discard {
        let Some(Prompt::Resolution(ResolutionPrompt::RevealHandDiscardNonland {
            candidates, ..
        })) = g.0.observe(a).unwrap().prompt
        else {
            panic!("expected self-discard choice")
        };
        let selected = find(&g.view(a), a, Hand, discard);
        assert_eq!(candidates, [selected]);
        let choose = |card| Action::Resolve {
            choice: ResolutionChoice::Discard { card },
        };
        g.reject(a, g.0.revision, choose(None));
        g.reject(a, g.0.revision, choose(Some(moon)));
        g.reject(a.opponent(), g.0.revision, choose(Some(selected)));
        g.act(choose(Some(selected)));
        assert!(!g.view(a).characteristics.contains_key(&selected));
    }
    let mut waves = vec![];
    for wave in &event.waves {
        let view = g.view(a);
        let stack = triggers(&view, a, moon);
        assert_eq!(&stack, wave, "{}", event.name);
        waves.push(json!({"sources": stack, "counters": moon_stats(&view, moon).0}));
        for _ in wave {
            g.pair();
        }
    }
    let after = state(g, a, moon);
    assert_eq!(after["counters"], event.remaining);
    let stats = [7 - event.remaining; 2];
    assert_eq!(after["stats"], json!(stats));
    json!({"waves": waves, "settled": after})
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os(variable) {
        std::fs::write(Path::new(&directory).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, actor: Player, illegal: Vec<(usize, Decision)>) {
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
    let libraries: Vec<_> = record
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
            for id in libraries
                .iter()
                .copied()
                .chain(other.state.own_hand.iter().map(|o| o.id))
            {
                // The self-Thoughtseize reveal is public in both allowed views.
                if own.revealed_hand.iter().any(|card| card.id == id) {
                    continue;
                }
                assert!(!own.characteristics.contains_key(&id));
                assert!(!own.state.own_hand.iter().any(|o| o.id == id));
            }
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    for (index, decision) in illegal {
        let mut altered = record.clone();
        altered.case.decisions[index] = decision;
        assert!(rules::execute(&altered.case, defs).is_err());
        assert!(rules::verify(&altered, defs).is_err());
    }
    for seat in SEATS {
        let mut altered = record.clone();
        let final_obs = &mut altered.checkpoints.last_mut().unwrap().observations[seat.index()];
        let moon = final_obs
            .state
            .public_objects
            .iter_mut()
            .find(|object| {
                object.owner == actor && object.zone == Battlefield && object.card == MOONSHADOW
            })
            .unwrap();
        *moon.counters.entry(MINUS).or_default() += 1;
        assert!(rules::verify(&altered, defs).is_err());
    }
    write("MOONSHADOW_RECORDINGS", &record.case.name, &bytes);
}

#[test]
fn paired_native_windows() {
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/moonshadow/windows.json")).unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for window in windows {
        for a in SEATS {
            let mut objects: Vec<_> = window
                .library
                .iter()
                .map(|name| object(name, a, Library))
                .collect();
            objects.extend(
                window
                    .caster_battlefield
                    .iter()
                    .map(|name| object(name, a, Battlefield)),
            );
            objects.extend(
                window
                    .opponent_battlefield
                    .iter()
                    .map(|name| object(name, a.opponent(), Battlefield)),
            );
            for event in &window.events {
                objects.push(object(&event.spell, a, Hand));
                if let Some(discard) = &event.discard {
                    objects.push(object(discard, a, Hand));
                }
            }
            let mut g = fixture(&defs, a, &window.name, WINDOWS, objects);
            let hand = find(&g.view(a), a, Hand, MOONSHADOW);
            let cast = cast_moonshadow(
                &mut g,
                a,
                a == Player::Two && window.name == "simultaneous-under-orb",
            );
            let moon = find(&g.view(a), a, Battlefield, MOONSHADOW);
            let mut result = json!({"cast": cast, "entered": state(&g, a, moon), "events": {}});
            for event in &window.events {
                result["events"][&event.name] = probe(&mut g, a, moon, event);
            }
            replay(
                &g,
                a,
                vec![(
                    1,
                    Decision {
                        actor: a,
                        action: Action::CastCreature {
                            spell: hand,
                            payment: BLUE,
                        },
                    },
                )],
            );
            write(
                "MOONSHADOW_PROJECTIONS",
                &format!("{}-{a:?}", window.name),
                &serde_json::to_vec(&result).unwrap(),
            );
        }
    }
}

fn attackers_on_turn(g: &mut Fixture<'_>, wanted: u32) -> AttackPrompt {
    for _ in 0..60 {
        let actor = g.game().decision_actor().unwrap();
        let view = g.view(actor);
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(prompt)) => {
                if view.turn.unwrap().number == wanted {
                    return prompt;
                }
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected prompt before combat: {prompt:?}"),
        }
    }
    panic!("never reached turn {wanted} combat")
}

#[test]
fn paired_mana_cost_event_bounce_reentry_and_menace() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "identity-and-menace",
            file!(),
            vec![
                object("Swamp", a, Battlefield),
                object("Lotus Petal", a, Battlefield),
                object("Grizzly Bears", b, Battlefield),
                object("Grizzly Bears", b, Battlefield),
                object("Island", b, Battlefield),
                object("Into the Flood Maw", b, Hand),
            ],
        );
        cast_moonshadow(&mut g, a, false);
        let old = find(&g.view(a), a, Battlefield, MOONSHADOW);
        let petal = find(&g.view(a), a, Battlefield, "Lotus Petal");
        g.act(Action::TapLand {
            source: petal,
            mana: Mana::Black,
        });
        let view = g.view(a);
        assert_ne!(find(&view, a, Graveyard, "Lotus Petal"), petal);
        assert_eq!(triggers(&view, a, old), [MOONSHADOW]);
        assert_eq!(view.mana[a.index()], BLACK);
        g.pass();
        let spell = find(&g.view(b), b, Hand, "Into the Flood Maw");
        assert_eq!(fund(&mut g, b, &["Island"]), BLUE);
        let cast = |id| Action::Cast {
            spell,
            target: Target::Object(id),
            payment: BLUE,
        };
        let bears = find(&g.view(b), b, Battlefield, "Grizzly Bears");
        let illegal_target = cast(bears);
        let bad_bounce = (
            g.0.game.as_ref().unwrap().log.len(),
            Decision {
                actor: b,
                action: illegal_target.clone(),
            },
        );
        g.reject(b, g.0.revision, illegal_target);
        g.act(cast(old));
        g.pair();
        let view = g.view(a);
        assert_eq!(triggers(&view, a, old), [MOONSHADOW]);
        assert!(!view.characteristics.contains_key(&old));
        let returned = find(&view, a, Hand, MOONSHADOW);
        assert_ne!(old, returned);
        assert!(!g.view(b).characteristics.contains_key(&returned));
        g.pair();
        assert!(g.view(a).stack.is_empty());
        g.act(Action::CastCreature {
            spell: returned,
            payment: BLACK,
        });
        g.pair();
        let moon = find(&g.view(a), a, Battlefield, MOONSHADOW);
        assert_ne!(moon, old);
        assert_eq!(moon_stats(&g.view(a), moon), (6, (1, 1)));

        let attack = Action::DeclareAttackers {
            attackers: vec![moon],
        };
        assert!(!attackers_on_turn(&mut g, 1).candidates.contains(&moon));
        g.reject(a, g.0.revision, attack.clone());
        assert!(attackers_on_turn(&mut g, 3).candidates.contains(&moon));
        g.act(attack);
        g.pair();
        let Some(Prompt::Turn(TurnPrompt::Blockers(block))) = g.0.observe(b).unwrap().prompt else {
            panic!("expected defender's block declaration");
        };
        assert_eq!(block.menace_attackers, [moon]);
        assert_eq!(block.legal_pairs.len(), 2);
        assert!(block.legal_pairs.iter().all(|pair| pair.attacker == moon));
        let single = Action::DeclareBlockers {
            blocks: vec![block.legal_pairs[0].clone()],
        };
        let bad_block = (
            g.0.game.as_ref().unwrap().log.len(),
            Decision {
                actor: b,
                action: single.clone(),
            },
        );
        g.reject(b, g.0.revision, single);
        g.act(Action::DeclareBlockers {
            blocks: block.legal_pairs,
        });
        replay(&g, a, vec![bad_bounce, bad_block]);
    }
}

#[test]
fn paired_copy_and_two_watchers_share_one_cost_event() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let mut g = fixture(
            &defs,
            a,
            "copy-and-cost",
            file!(),
            vec![
                object("Swamp", a, Battlefield),
                object("Lotus Petal", a, Battlefield),
                object("Lotus Petal", a, Battlefield),
                object("Mockingbird", a, Hand),
                object("Torpor Orb", a.opponent(), Battlefield),
            ],
        );
        cast_moonshadow(&mut g, a, false);
        let moon = find(&g.view(a), a, Battlefield, MOONSHADOW);
        let petal = |g: &Fixture<'_>| find(&g.view(a), a, Battlefield, "Lotus Petal");
        g.act(Action::TapLand {
            source: petal(&g),
            mana: Mana::Blue,
        });
        assert_eq!(triggers(&g.view(a), a, moon), [MOONSHADOW]);
        g.pair();
        assert_eq!(moon_stats(&g.view(a), moon), (5, (2, 2)));

        let hand = find(&g.view(a), a, Hand, "Mockingbird");
        g.act(Action::CastSpellWithX {
            spell: hand,
            x: 0,
            payment: BLUE,
        });
        let stack = g.top(a);
        g.pair();
        let Some(Prompt::Replacement(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected Mockingbird's as-enters copy choice");
        };
        let ReplacementEvent::EntryCopy {
            entry_copy,
            maximum_mana_value,
            ..
        } = prompt.event
        else {
            panic!("expected copy candidates")
        };
        assert_eq!(entry_copy, [moon]);
        assert_eq!(maximum_mana_value, Some(1));
        let bad_copy = Action::ChooseEntryCopy {
            template: Some(stack),
        };
        let invalid_copy = (
            g.0.game.as_ref().unwrap().log.len(),
            Decision {
                actor: a,
                action: bad_copy.clone(),
            },
        );
        g.reject(a, g.0.revision, bad_copy);
        g.act(Action::ChooseEntryCopy {
            template: Some(moon),
        });
        let view = g.view(a);
        assert!(view.stack.is_empty());
        let copy = view
            .state
            .public_objects
            .iter()
            .find(|o| o.zone == Battlefield && o.id != moon && o.card == MOONSHADOW)
            .unwrap();
        assert_eq!(copy.uncopied_face.as_deref(), Some("Mockingbird"));
        let copy = copy.id;
        let c = &view.characteristics[&copy];
        assert_eq!(c.subtypes, ["Bird".into(), "Elemental".into()].into());
        assert!(c.abilities.contains("Menace") && c.abilities.contains("Flying"));
        assert_eq!(moon_stats(&view, copy), (6, (1, 1)));

        g.act(Action::TapLand {
            source: petal(&g),
            mana: Mana::Blue,
        });
        let Some(Prompt::Triggers(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected two nontargeted Moonshadow triggers");
        };
        let [first, second] = prompt.abilities.as_slice() else {
            panic!("expected two triggers")
        };
        let choice = Action::OrderTriggers {
            abilities: vec![first.object, second.object],
        };
        let invalid_order = Action::OrderTriggers {
            abilities: vec![first.object, first.object],
        };
        let bad_order = (
            g.0.game.as_ref().unwrap().log.len(),
            Decision {
                actor: a,
                action: invalid_order.clone(),
            },
        );
        g.reject(a, g.0.revision, invalid_order);
        g.act(choice);
        let view = g.view(a);
        for (spell, source) in view.stack.iter().zip([moon, copy]) {
            assert_eq!(spell.controller, a);
            assert!(
                matches!(spell.kind, SpellKind::TriggeredAbility { source: id, .. } if source == id)
            );
        }
        g.pair();
        assert_eq!(moon_stats(&g.view(a), moon), (5, (2, 2)));
        assert_eq!(moon_stats(&g.view(a), copy), (5, (2, 2)));
        g.pair();
        assert_eq!(moon_stats(&g.view(a), moon), (4, (3, 3)));
        replay(&g, a, vec![invalid_copy, bad_order]);
    }
}
