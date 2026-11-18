//! Authored native-kernel counterparts. No registration/card/original translation.
use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
fn player(v: &Value) -> Player {
    if v.as_str().unwrap() == "One" {
        Player::One
    } else {
        assert_eq!(v, "Two");
        Player::Two
    }
}
fn zone(v: &Value) -> Zone {
    serde_json::from_value(v.clone()).unwrap()
}
fn cost(text: &str) -> ManaCost {
    let mut c = ManaCost::default();
    let mut digits = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            let i = "WUBRGC".find(ch).unwrap();
            c.required[i] += 1;
        }
    }
    c.generic = digits.parse().unwrap_or(0);
    c
}
fn definitions(input: &Value) -> Definitions {
    let mut d = Definitions::default();
    for raw in input["objects"].as_array().unwrap() {
        let name = raw["card"].as_str().unwrap();
        let c = &raw["characteristics"];
        let mana = cost(if c["cost"] == "none" {
            "0"
        } else {
            c["cost"].as_str().unwrap()
        });
        let definition = if c["types"] == json!(["Creature"]) {
            Definition::Creature {
                cost: mana,
                stats: Stats::Fixed {
                    power: c["power"].as_i64().unwrap() as i16,
                    toughness: c["toughness"].as_i64().unwrap() as i16,
                },
                abilities: CreatureAbilities::default(),
                additional_types: BTreeSet::new(),
                keywords: BTreeSet::new(),
            }
        } else if c["types"] == json!(["Artifact"]) {
            Definition::Artifact {
                cost: mana,
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: BTreeSet::new(),
                ability: Some(ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 }),
            }
        } else if c["types"] == json!(["Land"]) {
            Definition::BasicLand { mana: Mana::Red }
        } else if name == "Pyrokinesis" {
            Definition::DividedCreatureDamage {
                cost: mana,
                timing: SpellTiming::Instant,
                amount: 4,
                minimum_targets: 0,
                alternative: Some(AlternativeCost::PayLifeAndExile {
                    life: 0,
                    color: Color::Red,
                }),
            }
        } else if name == "Veil of Summer" {
            Definition::Spell {
                cost: mana,
                timing: SpellTiming::Instant,
                instructions: vec![],
            }
        } else {
            Definition::Instant {
                cost: mana,
                effect: if name == "Disfigure" {
                    Effect::DamageCreature { amount: 2 }
                } else {
                    Effect::Damage {
                        amount: if name == "Psionic Blast" {
                            4
                        } else if name == "Lightning Bolt" {
                            3
                        } else {
                            2
                        },
                    }
                },
            }
        };
        d.insert(name.into(), definition);
        if c["types"] == json!(["Creature"]) {
            d.set_creature_subtypes(
                name,
                c["subtypes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned()),
            )
            .unwrap();
        }
    }
    d.insert("Forest".into(), Definition::BasicLand { mana: Mana::Green });
    d
}
fn checkpoint(
    g: &Game<'_>,
    input: &Value,
    ids: &BTreeMap<String, ObjectId>,
    initial: &BTreeMap<String, ObjectId>,
    label: String,
    allocations: &Value,
) -> Value {
    let objects:Vec<_>=input["objects"].as_array().unwrap().iter().map(|spec|{
  let key=spec["key"].as_str().unwrap();let id=ids[key];let o=&g.snapshot.state.objects[&id];let d=&g.definitions[&o.card];
  let (power,toughness)=match d {Definition::Creature {stats:Stats::Fixed{power,toughness},..}=>(Some(i32::from(*power)),Some(i32::from(*toughness))),_=>(None,None)};
  let mana=d.mana_cost();let text=if let Some(c)=mana {let mut s=if c.generic>0 {c.generic.to_string()}else{String::new()};for (i,ch) in "WUBRGC".chars().enumerate(){for _ in 0..c.required[i]{s.push(ch);}}if s.is_empty(){"0".into()}else{s}}else{"none".into()};
  let subtypes:Vec<String>=if let Definition::BasicLand{mana:Mana::Red}=d {vec!["Mountain".into()]}else{g.definitions.creature_subtypes(&o.card).into_iter().collect()};
  json!({"key":key,"card":o.card,"owner":o.owner,"controller":o.controller,"zone":o.zone,"tapped":o.tapped,"original_battlefield_identity":o.zone==Zone::Battlefield&&initial[key]==id,"colors":d.colors(),"types":d.card_types(),"cost":text,"subtypes":subtypes,"power":power,"toughness":toughness,"damage":g.snapshot.damage.get(&id).copied().unwrap_or(0)})
 }).collect();
    let mut candidates = BTreeMap::<String, Vec<String>>::new();
    for context in input["contexts"].as_array().unwrap() {
        let key = context["key"].as_str().unwrap();
        let spec = input["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["key"] == key)
            .unwrap();
        let actor = player(&context["actor"]);
        let source = if context["kind"] == "ability" {
            Source::stack(
                g.definitions,
                &g.snapshot,
                &Spell {
                    cost_choice: None,
                    object: ObjectId(10000),
                    controller: actor,
                    kind: SpellKind::TargetedAbility {
                        source: initial[key],
                        source_card: spec["card"].as_str().unwrap().to_owned(),
                        target: Target::Player(actor),
                        effect: Effect::Damage { amount: 1 },
                    },
                },
            )
        } else {
            Source::object(g.definitions, &g.snapshot, actor, ids[key])
        };
        let effect = match context["shape"].as_str().unwrap() {
            "any" => Effect::Damage { amount: 1 },
            "creature" => Effect::DamageCreature { amount: 1 },
            "player" => Effect::LookAndDelayedDraw { look: 1, draw: 1 },
            "permanent" => Effect::DestroyIfColor { color: Color::Red },
            _ => panic!(),
        };
        let mut valid = vec![];
        for p in [Player::One, Player::Two] {
            if spell_target(
                g.definitions,
                &g.snapshot,
                &source,
                &effect,
                Target::Player(p),
            ) {
                valid.push(format!("Player:{p:?}"));
            }
        }
        for (k, id) in ids {
            if g.snapshot.state.objects[id].zone == Zone::Battlefield
                && spell_target(
                    g.definitions,
                    &g.snapshot,
                    &source,
                    &effect,
                    Target::Object(*id),
                )
            {
                valid.push(k.clone());
            }
        }
        valid.sort();
        candidates.insert(key.to_owned(), valid);
    }
    json!({"label":label,"objects":objects,"candidates":candidates,"life":g.snapshot.state.life,"mana":g.snapshot.mana,"library_sizes":[g.snapshot.turn.as_ref().unwrap().libraries[0].len(),g.snapshot.turn.as_ref().unwrap().libraries[1].len()],"stack_size":g.snapshot.stack.len(),"allocations":allocations})
}
#[test]
fn m01_shared_native_mechanic_traces() {
    let output = std::env::var_os("MAGIC_M01_NATIVE_RUST").map(std::path::PathBuf::from);
    if let Some(output) = &output {
        std::fs::create_dir(output).unwrap();
    }
    let inputs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m01-native");
    for name in ["blueBlackFixedObjects", "partialMultiTarget"] {
        let bytes = std::fs::read(inputs.join(format!("{name}.json"))).unwrap();
        let input: Value = serde_json::from_slice(&bytes).unwrap();
        let defs = definitions(&input);
        let mut objects: Vec<_> = input["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| SetupObject {
                card: o["card"].as_str().unwrap().into(),
                owner: player(&o["owner"]),
                zone: zone(&o["zone"]),
            })
            .collect();
        for p in [Player::One, Player::Two] {
            for _ in 0..2 {
                objects.push(SetupObject {
                    card: "Forest".into(),
                    owner: p,
                    zone: Zone::Library,
                });
            }
        }
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        let mut ids: BTreeMap<_, _> = input["objects"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, o)| {
                (
                    o["key"].as_str().unwrap().to_owned(),
                    ObjectId(i as u64 + 1),
                )
            })
            .collect();
        let initial: BTreeMap<_, _> = ids
            .iter()
            .map(|(key, id)| {
                (
                    key.clone(),
                    if g.snapshot.state.objects[id].zone == Zone::Battlefield {
                        *id
                    } else {
                        ObjectId(0)
                    },
                )
            })
            .collect();
        let mut allocations = json!([]);
        let mut rows = vec![checkpoint(
            &g,
            &input,
            &ids,
            &initial,
            "initial".into(),
            &allocations,
        )];
        let mut hashes = vec![format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(g.snapshot()).unwrap())
        )];
        for (i, op) in input["operations"].as_array().unwrap().iter().enumerate() {
            let kind = op["op"].as_str().unwrap();
            match kind {
                "grant" => {
                    let colors: BTreeSet<Color> =
                        serde_json::from_value(op["colors"].clone()).unwrap();
                    grant(
                        &mut g.snapshot,
                        player(&op["actor"]),
                        TargetingRestriction::HexproofFromColors(colors),
                        true,
                        true,
                    );
                }
                "control" => {
                    assert!(control::gain(
                        &mut g.snapshot,
                        ids[op["key"].as_str().unwrap()],
                        player(&op["actor"])
                    ));
                }
                "hand" | "enter" => {
                    let key = op["key"].as_str().unwrap();
                    let new = zones::move_object(
                        &defs,
                        &mut g.snapshot,
                        ids[key],
                        if kind == "hand" {
                            Zone::Hand
                        } else {
                            Zone::Battlefield
                        },
                    )
                    .unwrap();
                    ids.insert(key.into(), new);
                }
                "cleanup" => {
                    g.snapshot.turn.as_mut().unwrap().step = Step::End;
                    passes(&mut g);
                }
                "cast_divided" => {
                    for m in 0..6 {
                        g.act(
                            Player::One,
                            &Action::TapForMana {
                                source: ids[&format!("mountain{m}")],
                            },
                        )
                        .unwrap();
                    }
                    let assignments: Vec<_> = op["assignments"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|a| DamageAllocation {
                            target: ids[a["key"].as_str().unwrap()],
                            amount: a["amount"].as_u64().unwrap() as u16,
                        })
                        .collect();
                    g.act(
                        Player::One,
                        &Action::CastDividedDamage {
                            spell: ids["pyro"],
                            assignments,
                            payment: CastPayment::Mana([0, 0, 0, 6, 0, 0]),
                        },
                    )
                    .unwrap();
                    ids.insert("pyro".into(), g.snapshot.stack.last().unwrap().object);
                    let SpellKind::DividedCreatureDamage { assignments } =
                        &g.snapshot.stack.last().unwrap().kind
                    else {
                        panic!("missing committed assignments")
                    };
                    let mut committed: Vec<_> = assignments
                        .iter()
                        .map(|a| {
                            let key = ids.iter().find(|(_, id)| **id == a.target).unwrap().0;
                            json!({"key":key,"amount":a.amount})
                        })
                        .collect();
                    committed.sort_by_key(|v| v["key"].as_str().unwrap().to_owned());
                    allocations = Value::Array(committed);
                    assert_eq!(allocations, op["assignments"]);
                }
                "resolve" => {
                    passes(&mut g);
                    let object = g
                        .snapshot
                        .state
                        .objects
                        .values()
                        .find(|o| o.card == "Pyrokinesis" && o.zone == Zone::Graveyard)
                        .unwrap();
                    ids.insert("pyro".into(), object.id);
                }
                _ => panic!("unknown op"),
            }
            rows.push(checkpoint(
                &g,
                &input,
                &ids,
                &initial,
                format!("{}:{kind}", i + 1),
                &allocations,
            ));
            hashes.push(format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec(g.snapshot()).unwrap())
            ));
        }
        if name == "blueBlackFixedObjects" {
            let has = |i: usize, source: &str, target: &str| {
                rows[i]["candidates"][source]
                    .as_array()
                    .unwrap()
                    .contains(&json!(target))
            };
            assert!(has(0, "black_b", "Player:One"));
            assert!(!has(1, "blue_b", "Player:One") && !has(1, "black_b", "Player:One"));
            assert!(has(1, "blue_a", "bear") && has(1, "black_a", "Player:One"));
            assert!(has(1, "red_b", "bear") && has(1, "bauble_b", "Player:One"));
            assert!(!has(1, "bounce_b", "bauble_a") && has(1, "bounce_a", "bauble_a"));
            assert!(has(2, "blue_b", "future"));
            assert!(!has(3, "blue_a", "bear") && has(3, "blue_b", "bear"));
            assert!(has(4, "tim_a", "Player:One") && !has(4, "blue_b", "Player:One"));
            assert!(has(5, "tim_a", "Player:One"));
            assert!(has(7, "blue_b", "bear"));
            assert!(has(8, "black_b", "Player:One"));
        } else {
            let damage = |i: usize, key: &str| {
                rows[i]["objects"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|o| o["key"] == key)
                    .unwrap()["damage"]
                    .as_u64()
                    .unwrap()
            };
            assert_eq!(damage(3, "bear"), 0);
            assert_eq!(damage(3, "other"), 2);
            assert_eq!(damage(4, "other"), 0);
        }
        let compiled_core_sources = BTreeMap::from([
            (
                "crates/mtg-core/src/game/amass.rs",
                format!("{:x}", Sha256::digest(include_bytes!("amass.rs"))),
            ),
            (
                "crates/mtg-core/src/game/artifacts.rs",
                format!("{:x}", Sha256::digest(include_bytes!("artifacts.rs"))),
            ),
            (
                "crates/mtg-core/src/game/casting.rs",
                format!("{:x}", Sha256::digest(include_bytes!("casting.rs"))),
            ),
            (
                "crates/mtg-core/src/game/characteristics.rs",
                format!("{:x}", Sha256::digest(include_bytes!("characteristics.rs"))),
            ),
            (
                "crates/mtg-core/src/game/classes.rs",
                format!("{:x}", Sha256::digest(include_bytes!("classes.rs"))),
            ),
            (
                "crates/mtg-core/src/game/combat.rs",
                format!("{:x}", Sha256::digest(include_bytes!("combat.rs"))),
            ),
            (
                "crates/mtg-core/src/game/combat_triggers.rs",
                format!("{:x}", Sha256::digest(include_bytes!("combat_triggers.rs"))),
            ),
            (
                "crates/mtg-core/src/game/control.rs",
                format!("{:x}", Sha256::digest(include_bytes!("control.rs"))),
            ),
            (
                "crates/mtg-core/src/game/countering.rs",
                format!("{:x}", Sha256::digest(include_bytes!("countering.rs"))),
            ),
            (
                "crates/mtg-core/src/game/damageable.rs",
                format!("{:x}", Sha256::digest(include_bytes!("damageable.rs"))),
            ),
            (
                "crates/mtg-core/src/game/deaths.rs",
                format!("{:x}", Sha256::digest(include_bytes!("deaths.rs"))),
            ),
            (
                "crates/mtg-core/src/game/definitions.rs",
                format!("{:x}", Sha256::digest(include_bytes!("definitions.rs"))),
            ),
            (
                "crates/mtg-core/src/game/destruction.rs",
                format!("{:x}", Sha256::digest(include_bytes!("destruction.rs"))),
            ),
            (
                "crates/mtg-core/src/game/devour.rs",
                format!("{:x}", Sha256::digest(include_bytes!("devour.rs"))),
            ),
            (
                "crates/mtg-core/src/game/divided.rs",
                format!("{:x}", Sha256::digest(include_bytes!("divided.rs"))),
            ),
            (
                "crates/mtg-core/src/game/draws.rs",
                format!("{:x}", Sha256::digest(include_bytes!("draws.rs"))),
            ),
            (
                "crates/mtg-core/src/game/entries.rs",
                format!("{:x}", Sha256::digest(include_bytes!("entries.rs"))),
            ),
            (
                "crates/mtg-core/src/game/equipment.rs",
                format!("{:x}", Sha256::digest(include_bytes!("equipment.rs"))),
            ),
            (
                "crates/mtg-core/src/game/lands.rs",
                format!("{:x}", Sha256::digest(include_bytes!("lands.rs"))),
            ),
            (
                "crates/mtg-core/src/game/legends.rs",
                format!("{:x}", Sha256::digest(include_bytes!("legends.rs"))),
            ),
            (
                "crates/mtg-core/src/game/life.rs",
                format!("{:x}", Sha256::digest(include_bytes!("life.rs"))),
            ),
            (
                "crates/mtg-core/src/game/loyalty.rs",
                format!("{:x}", Sha256::digest(include_bytes!("loyalty.rs"))),
            ),
            (
                "crates/mtg-core/src/game/mana.rs",
                format!("{:x}", Sha256::digest(include_bytes!("mana.rs"))),
            ),
            (
                "crates/mtg-core/src/game/mills.rs",
                format!("{:x}", Sha256::digest(include_bytes!("mills.rs"))),
            ),
            (
                "crates/mtg-core/src/game/named.rs",
                format!("{:x}", Sha256::digest(include_bytes!("named.rs"))),
            ),
            (
                "crates/mtg-core/src/game/named_search.rs",
                format!("{:x}", Sha256::digest(include_bytes!("named_search.rs"))),
            ),
            (
                "crates/mtg-core/src/game/opening.rs",
                format!("{:x}", Sha256::digest(include_bytes!("opening.rs"))),
            ),
            (
                "crates/mtg-core/src/game/payments.rs",
                format!("{:x}", Sha256::digest(include_bytes!("payments.rs"))),
            ),
            (
                "crates/mtg-core/src/game/permissions.rs",
                format!("{:x}", Sha256::digest(include_bytes!("permissions.rs"))),
            ),
            (
                "crates/mtg-core/src/game/phase_triggers.rs",
                format!("{:x}", Sha256::digest(include_bytes!("phase_triggers.rs"))),
            ),
            (
                "crates/mtg-core/src/game/phyrexian.rs",
                format!("{:x}", Sha256::digest(include_bytes!("phyrexian.rs"))),
            ),
            (
                "crates/mtg-core/src/game/qualification.rs",
                format!("{:x}", Sha256::digest(include_bytes!("qualification.rs"))),
            ),
            (
                "crates/mtg-core/src/game/radiation.rs",
                format!("{:x}", Sha256::digest(include_bytes!("radiation.rs"))),
            ),
            (
                "crates/mtg-core/src/game/replicate.rs",
                format!("{:x}", Sha256::digest(include_bytes!("replicate.rs"))),
            ),
            (
                "crates/mtg-core/src/game/resolution.rs",
                format!("{:x}", Sha256::digest(include_bytes!("resolution.rs"))),
            ),
            (
                "crates/mtg-core/src/game/sacrifice.rs",
                format!("{:x}", Sha256::digest(include_bytes!("sacrifice.rs"))),
            ),
            (
                "crates/mtg-core/src/game/siege.rs",
                format!("{:x}", Sha256::digest(include_bytes!("siege.rs"))),
            ),
            (
                "crates/mtg-core/src/game/targeting.rs",
                format!("{:x}", Sha256::digest(include_bytes!("targeting.rs"))),
            ),
            (
                "crates/mtg-core/src/game/triggers.rs",
                format!("{:x}", Sha256::digest(include_bytes!("triggers.rs"))),
            ),
            (
                "crates/mtg-core/src/game/turns.rs",
                format!("{:x}", Sha256::digest(include_bytes!("turns.rs"))),
            ),
            (
                "crates/mtg-core/src/game/zones.rs",
                format!("{:x}", Sha256::digest(include_bytes!("zones.rs"))),
            ),
            (
                "crates/mtg-core/src/game.rs",
                format!("{:x}", Sha256::digest(include_bytes!("../game.rs"))),
            ),
            (
                "crates/mtg-core/src/lib.rs",
                format!("{:x}", Sha256::digest(include_bytes!("../lib.rs"))),
            ),
        ]);
        let result = json!({"compiled_core_sources":compiled_core_sources,"compiled_probe_sha256":format!("{:x}",Sha256::digest(include_str!("targeting_shared_native_tests.rs").as_bytes())),"projection":{"name":name,"checkpoints":rows},"input_sha256":format!("{:x}",Sha256::digest(&bytes)),"snapshot_hashes":hashes,"definitions_sha256":format!("{:x}",Sha256::digest(serde_json::to_vec(&defs).unwrap())),"trace_kind":"test-only mechanic trace; not a production rules recording"});
        use std::io::Write;
        if let Some(output) = &output {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output.join(format!("{name}.json")))
                .unwrap()
                .write_all(&serde_json::to_vec_pretty(&result).unwrap())
                .unwrap();
        }
    }
}
