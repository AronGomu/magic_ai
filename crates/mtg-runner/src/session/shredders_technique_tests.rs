//! Frozen Shredder's Technique through ordinary Session prompts and actions.
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;

const CARD: &str = "Shredder's Technique";
const ATTACKER: &str = "Ornithopter";
const ENCHANTMENT: &str = "Dread of Night";
const TAX: &str = "Damping Sphere";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const SPELL: Id = Id(1);
const INPUT: &str = "fixtures/shredders-technique/windows.json";

#[derive(Deserialize)]
struct Window {
    name: String,
    target: String,
    #[serde(default)]
    sneak: bool,
    #[serde(default)]
    own_target: bool,
    #[serde(default)]
    rest_in_peace: bool,
    #[serde(default)]
    tax: bool,
    response: Option<String>,
    end_zone: Zone,
    life_lost: i32,
}

fn windows() -> Vec<Window> {
    serde_json::from_str(include_str!(
        "../../../../fixtures/shredders-technique/windows.json"
    ))
    .unwrap()
}

fn black(amount: u16) -> [u16; 6] {
    [0, 0, amount, 0, 0, 0]
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    a: Player,
    starting_life: i32,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    let b = a.opponent();
    objects.splice(
        0..0,
        [
            object(CARD, a, Hand),
            object(ATTACKER, a, Battlefield),
            object("Brainstorm", b, Hand),
        ],
    );
    objects.extend([
        object("Forest", a, Library),
        object("Mountain", a, Library),
        object("Plains", b, Library),
        object("Island", b, Library),
    ]);
    let mut life = [20; 2];
    life[a.index()] = starting_life;
    Fixture::with_source(
        defs,
        a,
        life,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Shredder's Technique windows v1".into(),
            file: if name.starts_with("rust-") {
                file!()
            } else {
                INPUT
            }
            .into(),
            method: format!("{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, name: &str, owner: Player, zone: Zone) -> Option<Id> {
    let view = g.view(owner);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.card == name && o.owner == owner && o.zone == zone)
        .map(|o| o.id)
}

fn battlefield(g: &Fixture<'_>, card: &str, owner: Player) -> Id {
    find(g, card, owner, Battlefield).unwrap_or_else(|| panic!("{card} missing for {owner:?}"))
}

fn swamps(g: &Fixture<'_>, a: Player) -> Vec<ManaUse> {
    g.view(a)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == a && o.card == "Swamp")
        .map(|o| use_mana(o.id.0, Mana::Black))
        .collect()
}

fn cast(paid: [u16; 6], target: Id, attacker: Option<Id>) -> Action {
    if let Some(attacker) = attacker {
        Action::CastPaid {
            spell: SPELL,
            target: Target::Object(target),
            payment: CastPayment::AlternativeAndMana {
                alternative: AlternativePayment::Sneak { attacker },
                payment: paid,
            },
        }
    } else {
        super::cast(SPELL.0, Target::Object(target), paid)
    }
}

fn cast_prompt(g: &Fixture<'_>, a: Player, staged: bool) -> Result<Prompt, String> {
    g.0.query_for_payment(g.0.revision, a, Query::TargetedCast(SPELL), staged)
}

fn begin_combat(g: &mut Fixture<'_>, attackers: Vec<Id>) {
    while !matches!(
        g.game()
            .turn_prompt(g.game().decision_actor().unwrap())
            .unwrap(),
        Some(TurnPrompt::Attackers(_))
    ) {
        g.pass();
    }
    g.act(Action::DeclareAttackers { attackers });
    g.pair();
    assert!(matches!(
        g.game()
            .turn_prompt(g.game().decision_actor().unwrap())
            .unwrap(),
        Some(TurnPrompt::Blockers(_))
    ));
}

fn announce(
    g: &Fixture<'_>,
    a: Player,
    action: Action,
    abilities: Vec<ManaUse>,
) -> ManaPaymentPrompt {
    let Prompt::ManaPayment(prompt) =
        g.0.query_for_payment(
            g.0.revision,
            a,
            Query::ManaPayment {
                action: Box::new(action),
                abilities,
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected ordinary staged funding");
    };
    prompt
}

fn export(variable: &str, name: &str, value: &impl Serialize) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(
            PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec(value).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(g.game(), defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    assert!(record.case.random_outcomes.is_empty());
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (viewer, other) in [(one, two), (two, one)] {
            for card in &other.state.own_hand {
                assert_no_private_id(viewer, card.id);
                assert!(!viewer.mana_values.contains_key(&card.id));
            }
        }
    }
    let decoded = serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    export("SHREDDER_RECORDINGS", &record.case.name, &record);
}

fn zones(g: &Fixture<'_>, a: Player, zone: Zone) -> [Vec<String>; 2] {
    [a, a.opponent()].map(|owner| {
        let view = g.view(owner);
        let mut names: Vec<_> = view
            .state
            .public_objects
            .into_iter()
            .chain(view.state.own_hand)
            .filter(|o| o.owner == owner && o.zone == zone)
            .map(|o| o.card)
            .collect();
        names.sort();
        names
    })
}

fn board(g: &Fixture<'_>, a: Player) -> Value {
    let view = g.view(a);
    json!({
        "life": ([a, a.opponent()].map(|owner| view.state.life[owner.index()])),
        "hands": zones(g, a, Hand),
        "graveyards": zones(g, a, Graveyard),
        "exile": zones(g, a, Exile),
        "swamps_tapped": view.state.public_objects.iter().filter(|o|
            o.controller == a && o.zone == Battlefield && o.card == "Swamp" && o.tapped).count(),
        "stack_size": view.stack.len(),
    })
}

fn run_window(defs: &Definitions, a: Player, window: &Window) {
    let b = a.opponent();
    let paid = if window.sneak {
        1 + u16::from(window.tax)
    } else {
        3
    };
    let mut objects = vec![];
    objects.extend((0..paid).map(|_| object("Swamp", a, Battlefield)));
    if !window.own_target {
        objects.push(object(&window.target, b, Battlefield));
    }
    if window.tax {
        objects.extend([object(TAX, b, Battlefield), object("Lotus Petal", a, Hand)]);
    }
    if window.rest_in_peace {
        objects.push(object("Rest in Peace", b, Battlefield));
    }
    if let Some(response) = &window.response {
        let land = if response == "Counterspell" {
            "Island"
        } else {
            "Plains"
        };
        objects.extend([
            object(response, b, Hand),
            object(land, b, Battlefield),
            object(land, b, Battlefield),
        ]);
    }
    let mut g = fixture(defs, &window.name, a, 20, objects);
    let attacker = battlefield(&g, ATTACKER, a);
    let target_owner = if window.own_target { a } else { b };
    let target = battlefield(&g, &window.target, target_owner);
    if window.tax {
        let petal = find(&g, "Lotus Petal", a, Hand).unwrap();
        g.act(Action::CastSpell {
            spell: petal,
            payment: [0; 6],
        });
        g.pair();
        assert_eq!(g.view(a).turn.unwrap().spells_cast[a.index()], 1);
    }
    if window.sneak {
        begin_combat(&mut g, vec![attacker]);
        assert!(cast_prompt(&g, a, true).is_err());
        g.act(Action::DeclareBlockers { blocks: vec![] });
    }
    let p = g.query_cast(a, SPELL);
    assert_eq!(p.cost.required, black(1));
    assert_eq!(p.cost.generic, 2 + u16::from(window.tax));
    assert!(!p.mana_payable);
    assert!(p.targets.contains(&Target::Object(target)));
    assert!(
        p.targets
            .iter()
            .all(|target| matches!(target, Target::Object(_)))
    );
    assert_eq!(
        p.alternative,
        window.sneak.then_some(AlternativePrompt::Sneak {
            candidates: vec![attacker],
            required: true
        }),
    );
    assert_eq!(p.alternative_mana.required, black(u16::from(window.sneak)));
    assert_eq!(p.alternative_mana.generic, u16::from(window.tax));
    assert!(cast_prompt(&g, a, false).is_err());

    let view = g.view(a);
    let mut targets: Vec<_> = p
        .targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                unreachable!()
            };
            &view.characteristics[id].name
        })
        .collect();
    targets.sort();
    let before = json!({"targets": targets, "sneak": window.sneak, "board": board(&g, a)});
    let action = cast(black(paid), target, window.sneak.then_some(attacker));
    let abilities = swamps(&g, a);
    let frames = SEATS.map(|p| g.0.observe(p).unwrap());
    let funding = announce(&g, a, action.clone(), abilities.clone());
    assert_eq!(funding.available, black(paid));
    assert_eq!(funding.cost.required, black(1));
    assert_eq!(funding.cost.generic, paid - 1);
    assert_eq!(SEATS.map(|p| g.0.observe(p).unwrap()), frames);

    g.reject(a, g.0.revision, action.clone()); // empty pool without staged abilities
    g.reject(b, g.0.revision, staged(action.clone(), abilities.clone()));
    g.reject(
        a,
        g.0.revision + 1,
        staged(action.clone(), abilities.clone()),
    );
    g.reject(
        a,
        g.0.revision,
        staged(
            cast(black(paid - 1), target, window.sneak.then_some(attacker)),
            abilities.clone(),
        ),
    );
    let invalid_target = abilities[0].source;
    g.reject(
        a,
        g.0.revision,
        staged(
            cast(
                black(paid),
                invalid_target,
                window.sneak.then_some(attacker),
            ),
            abilities.clone(),
        ),
    );
    g.reject(
        a,
        g.0.revision,
        staged(
            cast(
                black(paid),
                target,
                if window.sneak { None } else { Some(attacker) },
            ),
            abilities.clone(),
        ),
    );
    assert_eq!(SEATS.map(|p| g.0.observe(p).unwrap()), frames);

    g.act(staged(action, abilities));
    let view = g.view(a);
    let [spell] = view.stack.as_slice() else {
        panic!("expected one spell on the stack")
    };
    assert_ne!(spell.object, SPELL);
    assert_eq!(spell.controller, a);
    assert_eq!(view.mana_values[&spell.object], 3);
    assert_eq!(
        view.characteristics[&spell.object].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(
        view.characteristics[&spell.object].colors,
        [Color::Black].into()
    );
    assert!(
        matches!(spell.kind, SpellKind::Targeted { target: Target::Object(id), .. } if id == target)
    );
    assert_eq!(
        spell.cost_choice,
        window.sneak.then_some(CastCostChoice::Alternative {
            payment: AlternativePayment::Sneak { attacker },
            life_paid: 0,
        }),
    );
    if window.sneak {
        let fresh = find(&g, ATTACKER, a, Hand).unwrap();
        assert_ne!(fresh, attacker);
        assert!(find(&g, ATTACKER, a, Battlefield).is_none());
        assert_no_private_id(&g.view(b), fresh);
    }
    let cast = json!({
        "target": window.target,
        "mana_value": view.mana_values[&spell.object],
        "sneak": window.sneak,
        "board": board(&g, a),
    });
    if let Some(response) = &window.response {
        let counter = response == "Counterspell";
        let source = find(&g, response, b, Hand).unwrap();
        let mana = if counter { Mana::Blue } else { Mana::White };
        let land = if counter { "Island" } else { "Plains" };
        let payment = if counter {
            [0, 2, 0, 0, 0, 0]
        } else {
            [2, 0, 0, 0, 0, 0]
        };
        let sources = g
            .view(b)
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Battlefield && o.card == land)
            .map(|o| use_mana(o.id.0, mana))
            .collect();
        g.pass();
        g.act(staged(
            super::cast(
                source.0,
                Target::Object(if counter { spell.object } else { target }),
                payment,
            ),
            sources,
        ));
        g.pair();
    }
    if !g.view(a).stack.is_empty() {
        g.pair();
    }
    assert!(g.view(a).stack.is_empty());
    assert_eq!(g.view(a).state.life[a.index()], 20 - window.life_lost);
    let target_after = find(&g, &window.target, target_owner, window.end_zone).unwrap();
    assert_eq!(target_after == target, window.end_zone == Battlefield);
    let spell_after = find(
        &g,
        CARD,
        a,
        if window.rest_in_peace {
            Exile
        } else {
            Graveyard
        },
    )
    .unwrap();
    assert_ne!(spell_after, spell.object);
    assert_eq!(find(&g, ATTACKER, a, Battlefield).is_none(), window.sneak);

    replay(&g);
    export(
        "SHREDDER_PROJECTIONS",
        &format!("{}-{a:?}", window.name),
        &json!({"before": before, "cast": cast, "after": board(&g, a)}),
    );
}

#[test]
fn shredders_technique_native_windows_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        for window in windows() {
            run_window(&defs, a, &window);
        }
    }
}

#[test]
fn shredders_technique_requires_the_active_postdeclaration_window_and_a_live_unblocked_attacker() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "rust-sneak-window",
            a,
            20,
            vec![
                object("Swamp", a, Battlefield),
                object("Stitcher's Supplier", a, Battlefield),
                object("Grizzly Bears", b, Battlefield),
                object(CARD, b, Hand),
                object(ENCHANTMENT, b, Battlefield),
            ],
        );
        let attacker = battlefield(&g, ATTACKER, a);
        let blocked = battlefield(&g, "Stitcher's Supplier", a);
        let blocker = battlefield(&g, "Grizzly Bears", b);
        let target = battlefield(&g, ENCHANTMENT, b);
        let abilities = swamps(&g, a);
        let funded = |returned| staged(cast(black(1), target, Some(returned)), abilities.clone());
        g.reject(a, g.0.revision, funded(attacker));
        begin_combat(&mut g, vec![attacker, blocked]);
        assert!(cast_prompt(&g, a, true).is_err());
        g.reject(a, g.0.revision, funded(attacker));
        g.act(Action::DeclareBlockers {
            blocks: vec![Block {
                blocker,
                attacker: blocked,
            }],
        });
        assert_eq!(
            g.query_cast(a, SPELL).alternative,
            Some(AlternativePrompt::Sneak {
                candidates: vec![attacker],
                required: true
            })
        );
        g.reject(a, g.0.revision, funded(blocked));
        g.reject(a, g.0.revision, funded(blocker));
        g.reject(a, g.0.revision - 1, funded(attacker));

        let other_spell = find(&g, CARD, b, Hand).unwrap();
        g.pass();
        assert!(
            g.0.query_for_payment(g.0.revision, b, Query::TargetedCast(other_spell), true)
                .is_err()
        );
        g.pass();
        // Advance through damage with stock choices. An unblocked attacker
        // remains in combat, but no longer satisfies the Sneak timing rule.
        while g.view(a).turn.unwrap().step != Step::EndCombat {
            let mut policy = GeneralistPolicy::new(&defs);
            let actor = g.game().decision_actor().unwrap();
            let action = match g.0.observe(actor).unwrap().prompt.unwrap() {
                Prompt::Priority(_) => Action::Pass,
                _ => {
                    crate::choose_decision(
                        g.game(),
                        &mut policy,
                        &mut WorkBudget { remaining: 10000 },
                    )
                    .unwrap()
                    .action
                }
            };
            g.act(action);
        }
        assert!(
            g.view(a)
                .turn
                .unwrap()
                .combat
                .attackers
                .contains_key(&attacker)
        );
        assert!(cast_prompt(&g, a, true).is_err());
        g.reject(a, g.0.revision, funded(attacker));
        replay(&g);
    }
}

#[test]
fn shredders_technique_bot_takes_the_staged_sneak_path() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "rust-bot-sneak",
            a,
            20,
            vec![
                object("Swamp", a, Battlefield),
                object(ENCHANTMENT, b, Battlefield),
            ],
        );
        let attacker = battlefield(&g, ATTACKER, a);
        let target = battlefield(&g, ENCHANTMENT, b);
        begin_combat(&mut g, vec![attacker]);
        g.act(Action::DeclareBlockers { blocks: vec![] });
        let funded = staged(cast(black(1), target, Some(attacker)), swamps(&g, a));
        g.bot(&funded);
        assert!(find(&g, ATTACKER, a, Hand).is_some());
        assert_eq!(g.view(a).stack.len(), 1);
        g.pair();
        assert_eq!(g.view(a).state.life[a.index()], 18);
        replay(&g);
    }
}

#[test]
fn shredders_technique_can_sneak_in_response_after_the_last_blocker_leaves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "rust-sneak-with-stack",
            a,
            20,
            vec![
                object("Swamp", a, Battlefield),
                object("Island", a, Battlefield),
                object("Into the Flood Maw", a, Hand),
                object("Stitcher's Supplier", a, Battlefield),
                object("Grizzly Bears", b, Battlefield),
                object(ENCHANTMENT, b, Battlefield),
                object("Lightning Bolt", b, Hand),
                object("Mountain", b, Battlefield),
            ],
        );
        let attacker = battlefield(&g, ATTACKER, a);
        let blocked = battlefield(&g, "Stitcher's Supplier", a);
        let blocker = battlefield(&g, "Grizzly Bears", b);
        let target = battlefield(&g, ENCHANTMENT, b);
        begin_combat(&mut g, vec![attacker, blocked]);
        g.act(Action::DeclareBlockers {
            blocks: vec![Block {
                blocker,
                attacker: blocked,
            }],
        });
        let difference = find(&g, "Into the Flood Maw", a, Hand).unwrap();
        let island = battlefield(&g, "Island", a);
        g.act(staged(
            super::cast(difference.0, Target::Object(blocker), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(island.0, Mana::Blue)],
        ));
        g.pair();
        let attack = &g.view(a).turn.unwrap().combat.attackers[&blocked];
        assert!(attack.blocked && attack.blockers.is_empty());
        assert_eq!(
            g.query_cast(a, SPELL).alternative,
            Some(AlternativePrompt::Sneak {
                candidates: vec![attacker],
                required: true
            })
        );

        g.pass();
        let bolt = find(&g, "Lightning Bolt", b, Hand).unwrap();
        let mountain = battlefield(&g, "Mountain", b);
        g.act(staged(
            super::cast(bolt.0, Target::Player(a), [0, 0, 0, 1, 0, 0]),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        g.pass();
        assert_eq!(g.view(a).stack.len(), 1);
        let funded = |attacker| staged(cast(black(1), target, Some(attacker)), swamps(&g, a));
        let never_unblocked = funded(blocked);
        let legal = funded(attacker);
        g.reject(a, g.0.revision, never_unblocked);
        g.act(legal);
        assert_eq!(g.view(a).stack.len(), 2);
        g.pair();
        assert_eq!(g.view(a).state.life[a.index()], 18);
        assert_eq!(g.view(a).stack.len(), 1);
        g.pair();
        assert_eq!(g.view(a).state.life[a.index()], 15);
        replay(&g);
    }
}

#[test]
fn shredders_technique_applies_life_loss_after_destruction_and_checks_hexproof_again() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for protected in [false, true] {
            let name = if protected {
                "rust-gained-hexproof"
            } else {
                "rust-lethal-life-loss"
            };
            let mut objects = vec![object(ENCHANTMENT, b, Battlefield)];
            objects.extend((0..3).map(|_| object("Swamp", a, Battlefield)));
            if protected {
                objects.extend([
                    object("Veil of Summer", b, Hand),
                    object("Forest", b, Battlefield),
                ]);
            }
            let mut g = fixture(&defs, name, a, 2, objects);
            let target = battlefield(&g, ENCHANTMENT, b);
            g.act(staged(cast(black(3), target, None), swamps(&g, a)));
            if protected {
                g.pass();
                let veil = find(&g, "Veil of Summer", b, Hand).unwrap();
                let forest = battlefield(&g, "Forest", b);
                g.act(staged(
                    Action::CastSpell {
                        spell: veil,
                        payment: [0, 0, 0, 0, 1, 0],
                    },
                    vec![use_mana(forest.0, Mana::Green)],
                ));
                g.pair();
            }
            g.pair();
            assert!(g.view(a).stack.is_empty());
            assert!(find(&g, CARD, a, Graveyard).is_some());
            if protected {
                assert_eq!(find(&g, ENCHANTMENT, b, Battlefield), Some(target));
                assert_eq!(g.view(a).state.life[a.index()], 2);
            } else {
                assert!(find(&g, ENCHANTMENT, b, Graveyard).is_some());
                assert_eq!(g.view(a).progress, Progress::Winner(b));
            }
            replay(&g);
        }
    }
}
