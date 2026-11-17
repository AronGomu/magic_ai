//! JSON-driven paid native-mechanic counterparts. Authored, not original translations.
use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Write;
fn player(v: &Value) -> Player {
    serde_json::from_value(v.clone()).unwrap()
}
fn cost(v: &Value) -> ManaCost {
    let mut c = ManaCost::default();
    let mut digits = String::new();
    for ch in v.as_str().unwrap().chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            c.required["WUBRGC".find(ch).unwrap()] += 1;
        }
    }
    c.generic = digits.parse().unwrap_or(0);
    c
}
fn definitions(input: &Value) -> Definitions {
    let mut defs = Definitions::default();
    for o in input["objects"].as_array().unwrap() {
        let name = o["card"].as_str().unwrap();
        let def = match name {
            "Island" => Definition::BasicLand { mana: Mana::Blue },
            "Mountain" => Definition::BasicLand { mana: Mana::Red },
            "Ancient Tomb" => Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Colorless],
                    amount: 2,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 2,
                },
            },
            "Wasteland" => Definition::ActivatedLand {
                cost: LandActivationCost::TapSacrifice,
                mana: Mana::Colorless,
                effect: Effect::DestroyNonbasicLand,
            },
            "Giant Growth" => Definition::Spell {
                cost: cost(&o["cost"]),
                timing: SpellTiming::Instant,
                instructions: vec![],
            },
            _ => Definition::Instant {
                cost: cost(&o["cost"]),
                effect: match name {
                    "Lightning Bolt" => Effect::Damage { amount: 3 },
                    "Mana Leak" => Effect::CounterUnlessPay { amount: 3 },
                    "Force of Negation" => Effect::CounterNoncreatureAndExile,
                    "Stifle" | "Trickbind" => Effect::CounterAbility,
                    "Counterspell" | "Cancel" => Effect::Counter,
                    _ => panic!("unknown fixture card {name}"),
                },
            },
        };
        defs.insert(name.into(), def);
    }
    defs.insert("Forest".into(), Definition::BasicLand { mana: Mana::Green });
    defs
}
fn key_for_id(g: &Game<'_>, input: &Value, id: ObjectId) -> String {
    if g.snapshot
        .stack
        .iter()
        .any(|s| s.object == id && s.kind.is_ability())
    {
        return "ability".into();
    }
    let card = &g.snapshot.state.objects[&id].card;
    input["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["card"] == *card)
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .into()
}
fn printed_cost(def: &Definition) -> String {
    let Some(cost) = def.mana_cost() else {
        return "none".into();
    };
    let mut result = if cost.generic > 0 {
        cost.generic.to_string()
    } else {
        String::new()
    };
    for (i, ch) in "WUBRGC".chars().enumerate() {
        for _ in 0..cost.required[i] {
            result.push(ch);
        }
    }
    if result.is_empty() {
        "0".into()
    } else {
        result
    }
}
fn checkpoint(g: &Game<'_>, input: &Value, label: String) -> Value {
    let objects: Vec<_> = input["objects"].as_array().unwrap().iter().map(|spec| {
        let specs=input["objects"].as_array().unwrap();let index=specs.iter().position(|o|o["key"]==spec["key"]).unwrap();let rank=specs[..index].iter().filter(|o|o["card"]==spec["card"]).count();let o = g.snapshot.state.objects.values().filter(|o| o.card == spec["card"].as_str().unwrap()).nth(rank).unwrap();
        let def = &g.definitions[&o.card];
        json!({"key":spec["key"],"card":o.card,"owner":o.owner,"controller":o.controller,"zone":o.zone,"tapped":o.tapped,"cost":printed_cost(def),"colors":def.colors(),"types":def.card_types()})
    }).collect();
    let mut stack = vec![];
    for spell in g.snapshot.stack.iter().rev() {
        let target = match spell.kind {
            SpellKind::Targeted { target, .. } | SpellKind::TargetedAbility { target, .. } => {
                target
            }
            _ => panic!("unexpected trace stack shape"),
        };
        let target = match target {
            Target::Player(p) => format!("Player:{p:?}"),
            Target::Object(id) => key_for_id(g, input, id),
        };
        stack.push(json!({"key":key_for_id(g,input,spell.object),"controller":spell.controller,"kind":if spell.kind.is_ability(){"ability"}else{"spell"},"targets":[target]}));
    }
    let effect = if input["contexts"][0]["shape"] == "ability" {
        Effect::CounterAbility
    } else {
        Effect::Counter
    };
    let mut candidates: Vec<_> = g
        .snapshot
        .stack
        .iter()
        .filter(|s| {
            effect_target(
                g.definitions,
                &g.snapshot,
                &effect,
                Target::Object(s.object),
            )
        })
        .map(|s| key_for_id(g, input, s.object))
        .collect();
    candidates.sort();
    json!({"label":label,"objects":objects,"stack":stack,"candidates":{"probe":candidates},"life":g.snapshot.state.life,"mana":g.snapshot.mana,"library_sizes":[g.snapshot.turn.as_ref().unwrap().libraries[0].len(),g.snapshot.turn.as_ref().unwrap().libraries[1].len()]})
}
fn priority(g: &mut Game<'_>, actor: Player) {
    if g.snapshot.state.priority != actor {
        let other = g.snapshot.state.priority;
        g.act(other, &Action::Pass).unwrap();
    }
}
fn passes(g: &mut Game<'_>) {
    let actor = g.snapshot.state.priority;
    g.act(actor, &Action::Pass).unwrap();
    g.act(actor.opponent(), &Action::Pass).unwrap();
}
#[test]
fn m02_shared_native_mechanic_traces() {
    let dir = std::env::var_os("MAGIC_M02_NATIVE_INPUTS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/m02-native/scenarios")
        });
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .collect();
    paths.sort();
    let output = std::env::var_os("MAGIC_M02_NATIVE_RUST").map(std::path::PathBuf::from);
    if let Some(out) = &output {
        std::fs::create_dir(out).unwrap();
    }
    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let input: Value = serde_json::from_slice(&bytes).unwrap();
        let defs = definitions(&input);
        let mut objects: Vec<_> = input["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| SetupObject {
                card: o["card"].as_str().unwrap().into(),
                owner: player(&o["owner"]),
                zone: serde_json::from_value(o["zone"].clone()).unwrap(),
            })
            .collect();
        for owner in [Player::One, Player::Two] {
            for _ in 0..2 {
                objects.push(SetupObject {
                    card: "Forest".into(),
                    owner,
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
        let id = |g: &Game<'_>, key: &str| {
            let specs = input["objects"].as_array().unwrap();
            let index = specs.iter().position(|o| o["key"] == key).unwrap();
            let card = specs[index]["card"].as_str().unwrap();
            let rank = specs[..index].iter().filter(|o| o["card"] == card).count();
            g.snapshot
                .state
                .objects
                .values()
                .filter(|o| o.card == card)
                .nth(rank)
                .unwrap()
                .id
        };
        let mut rows = vec![checkpoint(&g, &input, "initial".into())];
        let mut hashes = vec![format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(g.snapshot()).unwrap())
        )];
        for (i, op) in input["operations"].as_array().unwrap().iter().enumerate() {
            match op["op"].as_str().unwrap() {
                "grant" => grant_until_cleanup(&mut g.snapshot, player(&op["actor"])),
                "cleanup" => {
                    assert!(g.snapshot.stack.is_empty());
                    g.snapshot.turn.as_mut().unwrap().step = Step::End;
                    passes(&mut g);
                }
                "cast" => {
                    let actor = player(&op["actor"]);
                    priority(&mut g, actor);
                    for source in op["mana_sources"].as_array().unwrap() {
                        let source = id(&g, source.as_str().unwrap());
                        g.act(actor, &Action::TapForMana { source }).unwrap();
                    }
                    let target = op["target"].as_str().unwrap();
                    let target = if target == "Player:Two" {
                        Target::Player(Player::Two)
                    } else {
                        Target::Object(if target == "ability" {
                            g.snapshot
                                .stack
                                .iter()
                                .find(|s| s.kind.is_ability())
                                .unwrap()
                                .object
                        } else {
                            id(&g, target)
                        })
                    };
                    let spell = id(&g, op["key"].as_str().unwrap());
                    let payment = serde_json::from_value(op["payment"].clone()).unwrap();
                    let prompt = g.cast_prompt(actor, spell).unwrap();
                    assert!(prompt.targets.contains(&target));
                    g.act(
                        actor,
                        &Action::Cast {
                            spell,
                            target,
                            payment,
                        },
                    )
                    .unwrap();
                }
                "activate" => {
                    let actor = player(&op["actor"]);
                    priority(&mut g, actor);
                    let source = id(&g, op["key"].as_str().unwrap());
                    let target = Target::Object(id(&g, op["target"].as_str().unwrap()));
                    g.act(actor, &Action::ActivateLand { source, target })
                        .unwrap();
                }
                "resolve" => {
                    passes(&mut g);
                    if op.get("pay").is_some() {
                        let actor = g.decision_actor().unwrap();
                        assert!(matches!(
                            g.resolution_prompt(actor).unwrap(),
                            Some(ResolutionPrompt::PayMana { .. })
                        ));
                        g.act(
                            actor,
                            &Action::Resolve {
                                choice: ResolutionChoice::PayMana { payment: None },
                            },
                        )
                        .unwrap();
                    }
                }
                _ => panic!("unknown operation"),
            }
            rows.push(checkpoint(
                &g,
                &input,
                format!("{}:{}", i + 1, op["op"].as_str().unwrap()),
            ));
            hashes.push(format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec(g.snapshot()).unwrap())
            ));
        }
        let projection = json!({"name":input["name"],"checkpoints":rows});
        for (i, row) in projection["checkpoints"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            assert_eq!(
                *row, input["expected"]["checkpoints"][i],
                "case {} checkpoint {i}",
                input["name"]
            );
        }
        let trace = json!({"projection":projection,"input_sha256":format!("{:x}",Sha256::digest(&bytes)),"snapshot_hashes":hashes,"definitions_sha256":format!("{:x}",Sha256::digest(serde_json::to_vec(&defs).unwrap())),"compiled_probe_sha256":format!("{:x}",Sha256::digest(include_str!("countering_shared_native_tests.rs"))),"compiled_core_sources":compiled_sources()});
        if let Some(out) = &output {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(out.join(path.file_name().unwrap()))
                .unwrap()
                .write_all(&serde_json::to_vec_pretty(&trace).unwrap())
                .unwrap();
        }
    }
}

fn compiled_sources() -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        (
            "crates/mtg-core/src/game/damageable.rs",
            format!("{:x}", Sha256::digest(include_bytes!("damageable.rs"))),
        ),
        (
            "crates/mtg-core/src/game/loyalty.rs",
            format!("{:x}", Sha256::digest(include_bytes!("loyalty.rs"))),
        ),
        (
            "crates/mtg-core/src/game/qualification.rs",
            format!("{:x}", Sha256::digest(include_bytes!("qualification.rs"))),
        ),
        (
            "crates/mtg-core/src/game/siege.rs",
            format!("{:x}", Sha256::digest(include_bytes!("siege.rs"))),
        ),
        (
            "crates/mtg-core/src/game/amass.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/amass.rs"))),
        ),
        (
            "crates/mtg-core/src/game/artifacts.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/artifacts.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/casting.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/casting.rs"))),
        ),
        (
            "crates/mtg-core/src/game/characteristics.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/characteristics.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/classes.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/classes.rs"))),
        ),
        (
            "crates/mtg-core/src/game/combat.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/combat.rs"))),
        ),
        (
            "crates/mtg-core/src/game/combat_triggers.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/combat_triggers.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/control.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/control.rs"))),
        ),
        (
            "crates/mtg-core/src/game/countering.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/countering.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/deaths.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/deaths.rs"))),
        ),
        (
            "crates/mtg-core/src/game/definitions.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/definitions.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/destruction.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/destruction.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/devour.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/devour.rs"))),
        ),
        (
            "crates/mtg-core/src/game/divided.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/divided.rs"))),
        ),
        (
            "crates/mtg-core/src/game/draws.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/draws.rs"))),
        ),
        (
            "crates/mtg-core/src/game/entries.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/entries.rs"))),
        ),
        (
            "crates/mtg-core/src/game/equipment.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/equipment.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/lands.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/lands.rs"))),
        ),
        (
            "crates/mtg-core/src/game/legends.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/legends.rs"))),
        ),
        (
            "crates/mtg-core/src/game/life.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/life.rs"))),
        ),
        (
            "crates/mtg-core/src/game/mana.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/mana.rs"))),
        ),
        (
            "crates/mtg-core/src/game/mills.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/mills.rs"))),
        ),
        (
            "crates/mtg-core/src/game/named.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/named.rs"))),
        ),
        (
            "crates/mtg-core/src/game/named_search.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/named_search.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/opening.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/opening.rs"))),
        ),
        (
            "crates/mtg-core/src/game/payments.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/payments.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/permissions.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/permissions.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/phase_triggers.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/phase_triggers.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/phyrexian.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/phyrexian.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/radiation.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/radiation.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/replicate.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/replicate.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/resolution.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/resolution.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/sacrifice.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/sacrifice.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/targeting.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/targeting.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/triggers.rs",
            format!(
                "{:x}",
                Sha256::digest(include_bytes!("../game/triggers.rs"))
            ),
        ),
        (
            "crates/mtg-core/src/game/turns.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/turns.rs"))),
        ),
        (
            "crates/mtg-core/src/game/zones.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game/zones.rs"))),
        ),
        (
            "crates/mtg-core/src/game.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../game.rs"))),
        ),
        (
            "crates/mtg-core/src/lib.rs",
            format!("{:x}", Sha256::digest(include_bytes!("../lib.rs"))),
        ),
    ])
}
