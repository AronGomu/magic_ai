//! Exact original native-choice replay. No illegal-choice bypass is provided.
//! The pinned opponent helper's illegal announcement remains a discrepancy.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
fn hash(b: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn seat(v: &Value) -> Player {
    serde_json::from_value(v.clone()).unwrap()
}
fn record(
    g: &mut Game<'_>,
    decisions: &mut Vec<Decision>,
    rows: &mut Vec<Value>,
    defs: &Definitions,
    actor: Player,
    action: Action,
) {
    g.act(actor, &action).unwrap();
    decisions.push(Decision { actor, action });
    if !matches!(decisions.last().unwrap().action, Action::TapForMana { .. }) {
        capture(g, defs, rows);
    }
}
fn capture(g: &Game<'_>, defs: &Definitions, rows: &mut Vec<Value>) {
    let v = g.observe(A);
    let turn = v.turn.as_ref().unwrap();
    let mut battle:Vec<_>=v.state.public_objects.iter().filter(|o|o.zone==Zone::Battlefield).map(|o|json!({"card":o.card,"owner":o.owner,"controller":o.controller,"loyalty":o.counters.get(&mtg_core::CounterKind::Loyalty).copied().unwrap_or(0),"tapped":o.tapped})).collect();
    battle.sort_by_key(|o| {
        (
            o["owner"].to_string(),
            o["card"].to_string(),
            o["controller"].to_string(),
        )
    });
    let hands: Vec<_> = [A, B]
        .into_iter()
        .map(|p| {
            let mut names: Vec<_> = g
                .observe(p)
                .state
                .own_hand
                .iter()
                .map(|o| o.card.clone())
                .collect();
            names.sort();
            names
        })
        .collect();
    let graves: Vec<_> = [A, B]
        .into_iter()
        .map(|p| {
            let mut names: Vec<_> = v
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard && o.owner == p)
                .map(|o| o.card.clone())
                .collect();
            names.sort();
            names
        })
        .collect();
    let raw = serde_json::to_value(g.snapshot()).unwrap();
    let libs: Vec<Vec<String>> = (0..2)
        .map(|p| {
            raw["turn"]["libraries"][p]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| {
                    raw["state"]["objects"][id.as_u64().unwrap().to_string()]["card"]
                        .as_str()
                        .unwrap()
                        .into()
                })
                .collect()
        })
        .collect();
    let stack:Vec<_>=v.stack.iter().rev().map(|s|match &s.kind{
  SpellKind::TargetedAbility{source_card,target,..}=>json!({"card":source_card,"controller":s.controller,"kind":"loyalty","mode":"+1","targets":[if let Target::Player(p)=target {format!("{p:?}")}else{panic!()}]}),
  SpellKind::Ability{source_card,..}=>json!({"card":source_card,"controller":s.controller,"kind":"loyalty","mode":"-2","targets":[]}),
  SpellKind::Instructions{..}=>json!({"card":"Veil of Summer","controller":s.controller,"kind":"spell","mode":"spell","targets":[]}),_=>panic!("unexpected original stack")}).collect();
    let source = v
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Liliana Vess" && o.zone == Zone::Battlefield)
        .unwrap();
    let targets: Vec<_> = g
        .qualification_targets(
            source.controller,
            &source.card,
            &Effect::TargetPlayerDiscard { count: 1 },
        )
        .iter()
        .map(|t| {
            if let Target::Player(p) = t {
                format!("{p:?}")
            } else {
                panic!()
            }
        })
        .collect();
    let row = json!({"turn":turn.number,"phase":turn.step,"battlefield":battle,"hands":hands,"graveyards":graves,"libraries":libs,"stack":stack,"discard_targets":targets});
    if rows.last() != Some(&row) {
        rows.push(row)
    }
    let _ = defs;
}
fn id(g: &Game<'_>, card: &str, owner: Player, zone: Zone) -> ObjectId {
    let v = g.observe(owner);
    v.state
        .own_hand
        .iter()
        .chain(v.state.public_objects.iter())
        .find(|o| o.card == card && o.owner == owner && o.zone == zone)
        .unwrap()
        .id
}
fn save(path: &Path, v: &Value) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    f.write_all(&serde_json::to_vec_pretty(v).unwrap()).unwrap();
}
#[test]
fn veil_exact_original_native_choice_replays_and_retains_illegal_helper_disagreement() {
    let output = std::env::var_os("MAGIC_VEIL_ORIGINAL_RUST").map(std::path::PathBuf::from);
    if let Some(out) = &output {
        std::fs::create_dir(out).unwrap();
    }
    for text in [
        include_str!(
            "../../../fixtures/veil-exact-observed/veilOfSummerControllerCanTargetThemselfTest.json"
        ),
        include_str!(
            "../../../fixtures/veil-exact-observed/veilOfSummerOpponentCantTargetTest.json"
        ),
        include_str!("../../../fixtures/veil-exact-observed/test_AI_MustTargetOnlyValid_2.json"),
    ] {
        let input: Value = serde_json::from_str(text).unwrap();
        let name = input["original_method"].as_str().unwrap();
        let ai = name == "test_AI_MustTargetOnlyValid_2";
        let opponent = name == "veilOfSummerOpponentCantTargetTest";
        let defs = mtg_cards::veil_original_definitions();
        let initial = &input["initial"];
        let mut objects = vec![];
        for o in initial["battlefield"].as_array().unwrap() {
            objects.push(SetupObject {
                card: o["card"].as_str().unwrap().into(),
                owner: seat(&o["owner"]),
                zone: Zone::Battlefield,
            });
        }
        for (i, p) in [A, B].into_iter().enumerate() {
            for card in initial["hands_test_inspector_only"][i].as_array().unwrap() {
                objects.push(SetupObject {
                    card: card.as_str().unwrap().into(),
                    owner: p,
                    zone: Zone::Hand,
                });
            }
            for card in initial["libraries_test_inspector_only"][i]
                .as_array()
                .unwrap()
            {
                objects.push(SetupObject {
                    card: card.as_str().unwrap().into(),
                    owner: p,
                    zone: Zone::Library,
                });
            }
        }
        let setup = Setup {
            active: A,
            life: [20, 20],
            objects,
        };
        let random = if ai { vec![0; 69] } else { vec![] };
        let mut g = Game::with_beginning_turns(&defs, &setup, &random).unwrap();
        let mut rows = vec![];
        capture(&g, &defs, &mut rows);
        let mut decisions = vec![];
        let mut cast = false;
        let mut activated = false;
        let mut ai_index = 0;
        let mut rejected = None;
        for _ in 0..500 {
            let view = g.observe(A);
            let t = view.turn.as_ref().unwrap();
            if t.number == (if opponent { 2 } else { 1 })
                && t.step == Step::End
                && view.stack.is_empty()
                && view.resolving.is_none()
            {
                break;
            }
            let actor = g.decision_actor().unwrap();
            let action = if let Some(prompt) = g.resolution_prompt(actor).unwrap() {
                match prompt {
                    ResolutionPrompt::DiscardHand { cards, .. } => Action::Resolve {
                        choice: ResolutionChoice::DiscardCards {
                            cards: vec![cards.iter().find(|o| o.card == "Memnite").unwrap().id],
                        },
                    },
                    ResolutionPrompt::SearchLibrary { cards, .. } => Action::Resolve {
                        choice: ResolutionChoice::SearchLibrary {
                            card: Some(cards[0].id),
                        },
                    },
                    _ => panic!("unexpected original choice"),
                }
            } else if let Some(prompt) = g.turn_prompt(actor).unwrap() {
                match prompt {
                    TurnPrompt::Attackers(_) => Action::DeclareAttackers { attackers: vec![] },
                    _ => panic!("unexpected turn choice"),
                }
            } else if !cast
                && t.number == (if opponent { 2 } else { 1 })
                && t.step
                    == if ai {
                        Step::Upkeep
                    } else {
                        Step::PrecombatMain
                    }
            {
                let caster = if ai { B } else { A };
                if actor != caster {
                    Action::Pass
                } else {
                    let land = id(&g, "Forest", caster, Zone::Battlefield);
                    record(
                        &mut g,
                        &mut decisions,
                        &mut rows,
                        &defs,
                        caster,
                        Action::TapForMana { source: land },
                    );
                    cast = true;
                    Action::CastSpell {
                        spell: id(&g, "Veil of Summer", caster, Zone::Hand),
                        payment: [0, 0, 0, 0, 1, 0],
                    }
                }
            } else if ai
                && ai_index < input["observed_ai_decisions"].as_array().unwrap().len()
                && view.stack.is_empty()
                && t.number == 1
                && t.step == Step::PrecombatMain
            {
                if actor != A {
                    Action::Pass
                } else {
                    let observed = &input["observed_ai_decisions"][ai_index];
                    assert_eq!(observed["actor"], "One");
                    ai_index += 1;
                    match observed["action"].as_str().unwrap() {
                        "PlayLand" => Action::PlayLand {
                            land: id(&g, observed["card"].as_str().unwrap(), A, Zone::Hand),
                        },
                        "ActivateLoyalty" => {
                            activated = true;
                            Action::ActivateLoyalty {
                                source: id(&g, "Liliana Vess", A, Zone::Battlefield),
                                ability: observed["ability"].as_u64().unwrap() as usize,
                                target: None,
                            }
                        }
                        _ => panic!("unexpected observed native AI action"),
                    }
                }
            } else if !ai
                && !activated
                && view.stack.is_empty()
                && t.number == (if opponent { 2 } else { 1 })
                && t.step
                    == if ai {
                        Step::PrecombatMain
                    } else {
                        Step::PostcombatMain
                    }
            {
                let p = if opponent { B } else { A };
                if actor != p {
                    Action::Pass
                } else {
                    let a = Action::ActivateLoyalty {
                        source: id(&g, "Liliana Vess", p, Zone::Battlefield),
                        ability: if ai { 1 } else { 0 },
                        target: if ai { None } else { Some(Target::Player(A)) },
                    };
                    activated = true;
                    if opponent {
                        let before = g.snapshot().clone();
                        let e = g.act(p, &a).unwrap_err();
                        assert_eq!(e, Error::Target);
                        assert_eq!(g.snapshot(), &before);
                        rejected = Some(
                            json!({"actor":p,"action":a,"error":format!("{e:?}"),"before_sha256":hash(serde_json::to_vec(&before).unwrap()),"after_sha256":hash(serde_json::to_vec(g.snapshot()).unwrap())}),
                        );
                        Action::Pass
                    } else {
                        a
                    }
                }
            } else {
                Action::Pass
            };
            record(&mut g, &mut decisions, &mut rows, &defs, actor, action);
        }
        assert!(cast && activated);
        let case:Case=serde_json::from_value(json!({"schema":5,"flow":"BeginningTurns","name":name,"source":{"engine":"xmage","revision":"688ee53a9a2dc4646bf0588cd900f2ab91ca45e8","file":if ai{"Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/HexproofTest.java"}else{"Mage.Tests/src/test/java/org/mage/test/cards/targets/HexproofPlayerTest.java"},"method":name,"license":"Original source GPL-3.0; translation project-owned"},"setup":setup,"random_outcomes":random,"decisions":decisions,"assertions":[{"checkpoint":decisions.len(),"life":[20,20],"stack_size":0,"progress":"Active","step":"End"}]})).unwrap();
        let r = rules::execute(&case, &defs).unwrap();
        rules::verify(&r, &defs).unwrap();
        assert_eq!(rules::execute(&case, &defs).unwrap(), r);
        let exact = json!(rows) == input["expected"];
        if let Some(out) = &output {
            save(
                &out.join(format!("{name}.json")),
                &json!({"original_method":name,"projection":rows,"exact":exact,"retained_disagreement":rejected,"native_trace_sha256":input["native_trace_sha256"],"native_receipt_sha256":input["native_receipt_sha256"],"input_sha256":hash(text),"probe_sha256":hash(include_bytes!("veil_originals.rs")),"recording":r,"attribution":if ai{"observed native AI Swamp/-2 choice replay; not local-policy equivalence; identical Mountain library identities normalized"}else{"actual original source timeline; no script-only illegal target injection"}}),
            );
        }
        if opponent {
            assert!(!exact);
            assert!(rejected.is_some());
        } else {
            assert_eq!(json!(rows), input["expected"], "exact original {name}");
        }
    }
}
