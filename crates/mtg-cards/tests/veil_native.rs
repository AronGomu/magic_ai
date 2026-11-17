//! Executed full-card traces. Expected oracles are only compared AFTER execution;
//! they are never used to construct a snapshot, candidate list or output field.
use mtg_core::{ObjectId, Player, PublicObject, Zone, game::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Write, path::Path};
fn hash(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn player(v: &Value) -> Player {
    serde_json::from_value(v.clone()).unwrap()
}
fn object(g: &Game<'_>, id: ObjectId) -> PublicObject {
    for p in [Player::One, Player::Two] {
        let v = g.observe(p);
        if let Some(o) = v
            .state
            .public_objects
            .iter()
            .chain(v.state.own_hand.iter())
            .find(|o| o.id == id)
        {
            return o.clone();
        }
    }
    panic!("fixture identity missing {id:?}")
}
fn printed_cost(def: &Definition) -> String {
    let Some(c) = def.mana_cost() else {
        return "none".into();
    };
    assert!(c.hybrid.iter().chain(c.phyrexian.iter()).all(|n| *n == 0));
    let mut out = if c.generic == 0 {
        String::new()
    } else {
        c.generic.to_string()
    };
    for (i, ch) in "WUBRGC".chars().enumerate() {
        for _ in 0..c.required[i] {
            out.push(ch)
        }
    }
    if out.is_empty() { "0".into() } else { out }
}
fn key(ids: &BTreeMap<String, ObjectId>, id: ObjectId) -> String {
    ids.iter().find(|(_, v)| **v == id).unwrap().0.clone()
}
fn target(ids: &BTreeMap<String, ObjectId>, t: Target) -> String {
    match t {
        Target::Player(p) => format!("Player:{p:?}"),
        Target::Object(id) => key(ids, id),
    }
}
fn checkpoint(
    g: &Game<'_>,
    defs: &Definitions,
    input: &Value,
    ids: &BTreeMap<String, ObjectId>,
    initial: &BTreeMap<String, ObjectId>,
    label: String,
) -> Value {
    let v = g.observe(Player::One);
    let objects:Vec<_>=input["objects"].as_array().unwrap().iter().map(|spec|{
        let k=spec["key"].as_str().unwrap();let o=object(g,ids[k]);let def=&defs[&o.card];
        let mut row=json!({"key":k,"card":o.card,"owner":o.owner,"controller":o.controller,"zone":o.zone,"tapped":o.tapped,"cost":printed_cost(def),"colors":def.colors(),"types":def.card_types()});
        if input["contract"]==2 {row["original_battlefield_identity"]=json!(o.zone==Zone::Battlefield&&ids[k]==initial[k]);}
        row
    }).collect();
    let stack:Vec<_>=v.stack.iter().rev().map(|s|{
        let targets=match s.kind {
            SpellKind::Targeted{target:t,..}=>vec![target(ids,t)],
            SpellKind::Instructions{..}|SpellKind::Creature|SpellKind::Permanent=>vec![],
            _=>panic!("unsupported trace stack shape"),
        };
        json!({"key":key(ids,s.object),"controller":s.controller,"kind":"spell","targets":targets})
    }).collect();
    let probe = input["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == "probe")
        .unwrap();
    let mut candidates = BTreeMap::new();
    // Uses real Counter effect targeting, independently of prohibition/payment.
    let mut counters: Vec<_> = g
        .qualification_targets(
            player(&probe["owner"]),
            probe["card"].as_str().unwrap(),
            &Effect::Counter,
        )
        .into_iter()
        .map(|t| target(ids, t))
        .collect();
    counters.sort();
    candidates.insert("probe".to_owned(), counters);
    if let Some(contexts) = input["contexts"].as_array() {
        for ctx in contexts {
            let k = ctx["key"].as_str().unwrap();
            let o = object(g, ids[k]);
            let effect = match &defs[&o.card] {
                Definition::Instant { effect, .. } | Definition::TargetedSpell { effect, .. } => {
                    effect
                }
                _ => panic!("unsupported context"),
            };
            let mut targets: Vec<_> = g
                .qualification_targets(player(&ctx["actor"]), &o.card, effect)
                .into_iter()
                .map(|t| target(ids, t))
                .collect();
            targets.sort();
            candidates.insert(k.to_owned(), targets);
        }
    }
    json!({"label":label,"objects":objects,"stack":stack,"candidates":candidates,"life":v.state.life,"mana":v.mana,"library_sizes":v.state.library_sizes})
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let p = g.decision_actor().unwrap();
        g.act(p, &Action::Pass).unwrap();
    }
}
fn write(path: &Path, value: &Value) {
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .unwrap();
    f.write_all(&serde_json::to_vec_pretty(value).unwrap())
        .unwrap();
}
#[test]
fn veil_shared_native_traces() {
    let dir = std::env::var_os("MAGIC_VEIL_NATIVE_INPUTS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/veil-native/scenarios")
        });
    let output = std::env::var_os("MAGIC_VEIL_NATIVE_RUST").map(std::path::PathBuf::from);
    if let Some(out) = &output {
        std::fs::create_dir(out).unwrap();
    }
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty());
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Predicate-only companion: native Psionic Blast's any-target predicate.
    // Its self-damage instruction is NOT executed or represented as translated.
    defs.insert(
        "Psionic Blast".into(),
        Definition::Instant {
            cost: ManaCost {
                generic: 2,
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::Damage { amount: 4 },
        },
    );
    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let input: Value = serde_json::from_slice(&bytes).unwrap();
        let mut setup_objects: Vec<_> = input["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| SetupObject {
                card: o["card"].as_str().unwrap().into(),
                owner: player(&o["owner"]),
                zone: serde_json::from_value(o["zone"].clone()).unwrap(),
            })
            .collect();
        for p in [Player::One, Player::Two] {
            for _ in 0..input["initial_library_sizes"][p.index()].as_u64().unwrap() {
                setup_objects.push(SetupObject {
                    card: "Forest".into(),
                    owner: p,
                    zone: Zone::Library,
                });
            }
        }
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: player(&input["active"]),
                life: serde_json::from_value(input["life"].clone()).unwrap(),
                objects: setup_objects,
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
                    ObjectId((i + 1) as u64),
                )
            })
            .collect();
        let initial = ids.clone();
        let mut rows = vec![checkpoint(
            &g,
            &defs,
            &input,
            &ids,
            &initial,
            "initial".into(),
        )];
        let mut snapshots = vec![serde_json::to_value(g.snapshot()).unwrap()];
        let mut identities = vec![ids.clone()];
        let mut actions = vec![];
        for (i, op) in input["operations"].as_array().unwrap().iter().enumerate() {
            let kind = op["op"].as_str().unwrap();
            match kind {
                "cast" => {
                    let actor = player(&op["actor"]);
                    if g.decision_actor().unwrap() != actor {
                        let p = g.decision_actor().unwrap();
                        let a = Action::Pass;
                        g.act(p, &a).unwrap();
                        actions.push(json!({"actor":p,"action":a}));
                    }
                    for source in op["mana_sources"].as_array().unwrap() {
                        let a = Action::TapForMana {
                            source: ids[source.as_str().unwrap()],
                        };
                        g.act(actor, &a).unwrap();
                        actions.push(json!({"actor":actor,"action":a}));
                    }
                    let k = op["key"].as_str().unwrap();
                    let spell = ids[k];
                    let payment = serde_json::from_value(op["payment"].clone()).unwrap();
                    let t = op["target"].as_str().unwrap();
                    let a = if t == "none" {
                        Action::CastSpell { spell, payment }
                    } else {
                        let target = if let Some(seat) = t.strip_prefix("Player:") {
                            Target::Player(player(&json!(seat)))
                        } else {
                            Target::Object(ids[t])
                        };
                        Action::Cast {
                            spell,
                            target,
                            payment,
                        }
                    };
                    g.act(actor, &a).unwrap();
                    actions.push(json!({"actor":actor,"action":a}));
                    ids.insert(k.into(), g.observe(actor).stack.last().unwrap().object);
                }
                "resolve" => {
                    let k = op["key"].as_str().unwrap();
                    let old = ids[k];
                    let before = object(&g, old);
                    assert_eq!(g.observe(Player::One).stack.last().unwrap().object, old);
                    passes(&mut g);
                    // Track every identity that moved, including a successfully countered spell.
                    for (name, id) in ids.iter_mut() {
                        if ![Player::One, Player::Two].iter().any(|p| {
                            let v = g.observe(*p);
                            v.state
                                .public_objects
                                .iter()
                                .chain(v.state.own_hand.iter())
                                .any(|o| o.id == *id)
                        }) {
                            let spec = input["objects"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .find(|s| s["key"] == *name)
                                .unwrap();
                            let owner = player(&spec["owner"]);
                            *id = g
                                .observe(owner)
                                .state
                                .public_objects
                                .iter()
                                .chain(g.observe(owner).state.own_hand.iter())
                                .find(|o| {
                                    o.card == spec["card"].as_str().unwrap() && o.owner == owner
                                })
                                .unwrap()
                                .id;
                        }
                    }
                    assert_ne!(ids[k], old, "resolution must leave stack");
                    assert_eq!(object(&g, ids[k]).card, before.card);
                }
                "cleanup" => g.qualification_cleanup().unwrap(),
                "control" => g
                    .qualification_control(ids[op["key"].as_str().unwrap()], player(&op["actor"]))
                    .unwrap(),
                "hand" | "enter" => {
                    let k = op["key"].as_str().unwrap();
                    let id = g
                        .qualification_move(
                            ids[k],
                            if kind == "hand" {
                                Zone::Hand
                            } else {
                                Zone::Battlefield
                            },
                        )
                        .unwrap();
                    ids.insert(k.into(), id);
                }
                _ => panic!("unknown fixture operation {kind}"),
            }
            rows.push(checkpoint(
                &g,
                &defs,
                &input,
                &ids,
                &initial,
                format!("{}:{kind}", i + 1),
            ));
            snapshots.push(serde_json::to_value(g.snapshot()).unwrap());
            identities.push(ids.clone());
        }
        let projection = json!({"name":input["name"],"checkpoints":rows});
        // Persist actual results even when the independent oracle later fails.
        if let Some(out) = &output {
            write(
                &out.join(path.file_name().unwrap()),
                &json!({"projection":projection,"input_sha256":hash(&bytes),"compiled_sources":compiled_sources(),"compiled_probe_sha256":hash(include_bytes!("veil_native.rs")),"definitions_sha256":hash(serde_json::to_vec(&defs).unwrap()),"snapshots":snapshots,"identities":identities,"snapshot_hashes":snapshots.iter().map(|s|hash(serde_json::to_vec(s).unwrap())).collect::<Vec<_>>(),"cast_actions":actions,"trace_kind":"executed registered Veil with explicit non-targeted fixture transitions"}),
            );
        }
        assert_eq!(
            projection,
            input["expected"],
            "{} independent oracle",
            path.display()
        );
    }
}

fn compiled_sources() -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("Cargo.lock", hash(include_bytes!("../../../Cargo.lock"))),
        ("Cargo.toml", hash(include_bytes!("../../../Cargo.toml"))),
        (
            "crates/mtg-cards/Cargo.toml",
            hash(include_bytes!("../Cargo.toml")),
        ),
        (
            "crates/mtg-cards/src/cantrip_family.rs",
            hash(include_bytes!("../src/cantrip_family.rs")),
        ),
        (
            "crates/mtg-cards/src/combat_family.rs",
            hash(include_bytes!("../src/combat_family.rs")),
        ),
        (
            "crates/mtg-cards/src/damage_family.rs",
            hash(include_bytes!("../src/damage_family.rs")),
        ),
        (
            "crates/mtg-cards/src/dauthi.rs",
            hash(include_bytes!("../src/dauthi.rs")),
        ),
        (
            "crates/mtg-cards/src/devour.rs",
            hash(include_bytes!("../src/devour.rs")),
        ),
        (
            "crates/mtg-cards/src/graveyard_lands_family.rs",
            hash(include_bytes!("../src/graveyard_lands_family.rs")),
        ),
        (
            "crates/mtg-cards/src/gust.rs",
            hash(include_bytes!("../src/gust.rs")),
        ),
        (
            "crates/mtg-cards/src/interaction_family.rs",
            hash(include_bytes!("../src/interaction_family.rs")),
        ),
        (
            "crates/mtg-cards/src/lib.rs",
            hash(include_bytes!("../src/lib.rs")),
        ),
        (
            "crates/mtg-cards/src/mill_watchers.rs",
            hash(include_bytes!("../src/mill_watchers.rs")),
        ),
        (
            "crates/mtg-cards/src/registration.rs",
            hash(include_bytes!("../src/registration.rs")),
        ),
        (
            "crates/mtg-cards/src/spells_tokens_family.rs",
            hash(include_bytes!("../src/spells_tokens_family.rs")),
        ),
        (
            "crates/mtg-cards/src/veil_companions.rs",
            hash(include_bytes!("../src/veil_companions.rs")),
        ),
        (
            "crates/mtg-cards/src/veil_family.rs",
            hash(include_bytes!("../src/veil_family.rs")),
        ),
        (
            "crates/mtg-core/Cargo.toml",
            hash(include_bytes!("../../mtg-core/Cargo.toml")),
        ),
        (
            "crates/mtg-core/src/game/amass.rs",
            hash(include_bytes!("../../mtg-core/src/game/amass.rs")),
        ),
        (
            "crates/mtg-core/src/game/artifacts.rs",
            hash(include_bytes!("../../mtg-core/src/game/artifacts.rs")),
        ),
        (
            "crates/mtg-core/src/game/casting.rs",
            hash(include_bytes!("../../mtg-core/src/game/casting.rs")),
        ),
        (
            "crates/mtg-core/src/game/characteristics.rs",
            hash(include_bytes!("../../mtg-core/src/game/characteristics.rs")),
        ),
        (
            "crates/mtg-core/src/game/classes.rs",
            hash(include_bytes!("../../mtg-core/src/game/classes.rs")),
        ),
        (
            "crates/mtg-core/src/game/combat.rs",
            hash(include_bytes!("../../mtg-core/src/game/combat.rs")),
        ),
        (
            "crates/mtg-core/src/game/combat_triggers.rs",
            hash(include_bytes!("../../mtg-core/src/game/combat_triggers.rs")),
        ),
        (
            "crates/mtg-core/src/game/control.rs",
            hash(include_bytes!("../../mtg-core/src/game/control.rs")),
        ),
        (
            "crates/mtg-core/src/game/countering.rs",
            hash(include_bytes!("../../mtg-core/src/game/countering.rs")),
        ),
        (
            "crates/mtg-core/src/game/damageable.rs",
            hash(include_bytes!("../../mtg-core/src/game/damageable.rs")),
        ),
        (
            "crates/mtg-core/src/game/deaths.rs",
            hash(include_bytes!("../../mtg-core/src/game/deaths.rs")),
        ),
        (
            "crates/mtg-core/src/game/definitions.rs",
            hash(include_bytes!("../../mtg-core/src/game/definitions.rs")),
        ),
        (
            "crates/mtg-core/src/game/destruction.rs",
            hash(include_bytes!("../../mtg-core/src/game/destruction.rs")),
        ),
        (
            "crates/mtg-core/src/game/devour.rs",
            hash(include_bytes!("../../mtg-core/src/game/devour.rs")),
        ),
        (
            "crates/mtg-core/src/game/divided.rs",
            hash(include_bytes!("../../mtg-core/src/game/divided.rs")),
        ),
        (
            "crates/mtg-core/src/game/draws.rs",
            hash(include_bytes!("../../mtg-core/src/game/draws.rs")),
        ),
        (
            "crates/mtg-core/src/game/entries.rs",
            hash(include_bytes!("../../mtg-core/src/game/entries.rs")),
        ),
        (
            "crates/mtg-core/src/game/equipment.rs",
            hash(include_bytes!("../../mtg-core/src/game/equipment.rs")),
        ),
        (
            "crates/mtg-core/src/game/lands.rs",
            hash(include_bytes!("../../mtg-core/src/game/lands.rs")),
        ),
        (
            "crates/mtg-core/src/game/legends.rs",
            hash(include_bytes!("../../mtg-core/src/game/legends.rs")),
        ),
        (
            "crates/mtg-core/src/game/life.rs",
            hash(include_bytes!("../../mtg-core/src/game/life.rs")),
        ),
        (
            "crates/mtg-core/src/game/loyalty.rs",
            hash(include_bytes!("../../mtg-core/src/game/loyalty.rs")),
        ),
        (
            "crates/mtg-core/src/game/mana.rs",
            hash(include_bytes!("../../mtg-core/src/game/mana.rs")),
        ),
        (
            "crates/mtg-core/src/game/mills.rs",
            hash(include_bytes!("../../mtg-core/src/game/mills.rs")),
        ),
        (
            "crates/mtg-core/src/game/named.rs",
            hash(include_bytes!("../../mtg-core/src/game/named.rs")),
        ),
        (
            "crates/mtg-core/src/game/named_search.rs",
            hash(include_bytes!("../../mtg-core/src/game/named_search.rs")),
        ),
        (
            "crates/mtg-core/src/game/opening.rs",
            hash(include_bytes!("../../mtg-core/src/game/opening.rs")),
        ),
        (
            "crates/mtg-core/src/game/payments.rs",
            hash(include_bytes!("../../mtg-core/src/game/payments.rs")),
        ),
        (
            "crates/mtg-core/src/game/permissions.rs",
            hash(include_bytes!("../../mtg-core/src/game/permissions.rs")),
        ),
        (
            "crates/mtg-core/src/game/phase_triggers.rs",
            hash(include_bytes!("../../mtg-core/src/game/phase_triggers.rs")),
        ),
        (
            "crates/mtg-core/src/game/phyrexian.rs",
            hash(include_bytes!("../../mtg-core/src/game/phyrexian.rs")),
        ),
        (
            "crates/mtg-core/src/game/qualification.rs",
            hash(include_bytes!("../../mtg-core/src/game/qualification.rs")),
        ),
        (
            "crates/mtg-core/src/game/radiation.rs",
            hash(include_bytes!("../../mtg-core/src/game/radiation.rs")),
        ),
        (
            "crates/mtg-core/src/game/replicate.rs",
            hash(include_bytes!("../../mtg-core/src/game/replicate.rs")),
        ),
        (
            "crates/mtg-core/src/game/resolution.rs",
            hash(include_bytes!("../../mtg-core/src/game/resolution.rs")),
        ),
        (
            "crates/mtg-core/src/game/sacrifice.rs",
            hash(include_bytes!("../../mtg-core/src/game/sacrifice.rs")),
        ),
        (
            "crates/mtg-core/src/game/siege.rs",
            hash(include_bytes!("../../mtg-core/src/game/siege.rs")),
        ),
        (
            "crates/mtg-core/src/game/targeting.rs",
            hash(include_bytes!("../../mtg-core/src/game/targeting.rs")),
        ),
        (
            "crates/mtg-core/src/game/triggers.rs",
            hash(include_bytes!("../../mtg-core/src/game/triggers.rs")),
        ),
        (
            "crates/mtg-core/src/game/turns.rs",
            hash(include_bytes!("../../mtg-core/src/game/turns.rs")),
        ),
        (
            "crates/mtg-core/src/game/zones.rs",
            hash(include_bytes!("../../mtg-core/src/game/zones.rs")),
        ),
        (
            "crates/mtg-core/src/game.rs",
            hash(include_bytes!("../../mtg-core/src/game.rs")),
        ),
        (
            "crates/mtg-core/src/lib.rs",
            hash(include_bytes!("../../mtg-core/src/lib.rs")),
        ),
        (
            "data/oracle/nameable-card-names.json",
            hash(include_bytes!(
                "../../../data/oracle/nameable-card-names.json"
            )),
        ),
    ])
}
