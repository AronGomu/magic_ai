//! Staged casts and paired observations for the printed Pyroclasm.
use super::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

const PYROCLASM: &str = "Pyroclasm";
const TWINCAST: &str = "Twincast";
const ZULAPORT: &str = "Zulaport Cutthroat";
const WINDOWS: &str = "fixtures/pyroclasm/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE_RED: [u16; 6] = [0, 1, 0, 1, 0, 0];
const BLUE_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    #[serde(default)]
    twincast: bool,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Only the printed characteristics used by these prepared boards are needed.
    for (name, cost, power, toughness) in [
        (
            "Centaur Courser",
            ManaCost {
                generic: 2,
                required: [0, 0, 0, 0, 1, 0],
                ..Default::default()
            },
            3,
            3,
        ),
        (
            "Invisible Stalker",
            ManaCost {
                generic: 1,
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            1,
            1,
        ),
        (
            "Darksteel Myr",
            ManaCost {
                generic: 3,
                ..Default::default()
            },
            0,
            1,
        ),
        (
            "Burrenton Forge-Tender",
            ManaCost {
                required: [1, 0, 0, 0, 0, 0],
                ..Default::default()
            },
            1,
            1,
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: if name == "Darksteel Myr" {
                    [CardType::Artifact].into()
                } else {
                    Default::default()
                },
                cost,
                stats: Stats::Fixed { power, toughness },
                keywords: if name == "Darksteel Myr" {
                    [Keyword::Indestructible].into()
                } else {
                    Default::default()
                },
                abilities: Default::default(),
            },
        );
    }
    defs.set_targeting_restrictions("Invisible Stalker", vec![TargetingRestriction::Hexproof])
        .unwrap();
    defs.set_targeting_restrictions(
        "Burrenton Forge-Tender",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Red].into(),
        )],
    )
    .unwrap();
    defs.insert(
        TWINCAST.into(),
        Definition::Instant {
            cost: ManaCost {
                required: BLUE_BLUE,
                ..Default::default()
            },
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    defs
}

fn hand(g: &Fixture<'_>, actor: Player, name: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == name)
        .unwrap()
        .id
}

fn sources(g: &Fixture<'_>, actor: Player, land: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == land && o.controller == actor && o.zone == Battlefield && !o.tapped)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

fn announce(spell: Id, payment: [u16; 6]) -> Action {
    Action::CastSpell { spell, payment }
}

fn funding(g: &Fixture<'_>, actor: Player) -> Vec<ManaUse> {
    let mut uses = sources(g, actor, "Island", Mana::Blue);
    uses.truncate(1);
    uses.extend(sources(g, actor, "Mountain", Mana::Red));
    assert_eq!(uses.len(), 2);
    uses
}

fn staged_frame(g: &Fixture<'_>, actor: Player) -> Frame {
    g.0.observe_for_payment(actor, true).unwrap()
}

fn priority(g: &Fixture<'_>, actor: Player, staged: bool) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(actor, staged).unwrap().prompt
    else {
        panic!("expected priority for {actor:?}");
    };
    prompt
}

fn stage_pyroclasm(g: &mut Fixture<'_>, actor: Player) -> Id {
    let spell = hand(g, actor, PYROCLASM);
    let actions = priority(g, actor, true);
    assert!(actions.untargeted_spells.contains(&spell));
    assert!(!actions.spells.contains(&spell) && !actions.tiered_spells.contains(&spell));
    assert!(!priority(g, actor, false).untargeted_spells.contains(&spell));
    let view = g.view(actor);
    assert_eq!(view.mana_values[&spell], 2);
    assert_eq!(
        view.characteristics[&spell].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(view.characteristics[&spell].colors, [Color::Red].into());

    let revision = g.0.revision;
    let before = SEATS.map(|p| staged_frame(g, p));
    let query = Query::SpellCast(spell);
    assert!(
        g.0.query_for_payment(revision.wrapping_sub(1), actor, query.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    let Prompt::SpellCast(cast_prompt) =
        g.0.query_for_payment(revision, actor, query, true).unwrap()
    else {
        panic!("expected a fixed spell cost");
    };
    assert_eq!(
        cast_prompt.cost,
        ManaCost {
            generic: 1,
            required: RED,
            ..Default::default()
        }
    );
    assert_eq!(cast_prompt.available, [0; 6]);
    assert_eq!(cast_prompt.x, None);
    let uses = funding(g, actor);
    let Prompt::ManaPayment(payment) =
        g.0.query_for_payment(
            revision,
            actor,
            Query::ManaPayment {
                action: Box::new(announce(spell, [0; 6])),
                abilities: uses.clone(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected staged funding");
    };
    assert_eq!(payment.cost, cast_prompt.cost);
    assert_eq!(payment.available, BLUE_RED);
    g.reject(actor, revision, staged(announce(spell, RED), uses.clone()));
    g.reject(
        actor,
        revision,
        staged(
            cast(spell.0, Target::Player(actor.opponent()), BLUE_RED),
            uses.clone(),
        ),
    );
    assert_eq!(SEATS.map(|p| staged_frame(g, p)), before);
    g.act(staged(announce(spell, BLUE_RED), uses.clone()));
    let after = g.view(actor);
    assert_eq!(after.mana[actor.index()], [0; 6]);
    assert_eq!(
        after.turn.as_ref().unwrap().spells_cast[actor.index()],
        view.turn.as_ref().unwrap().spells_cast[actor.index()] + 1
    );
    assert!(uses.iter().all(|m| {
        after
            .state
            .public_objects
            .iter()
            .any(|o| o.id == m.source && o.tapped)
    }));
    let [stacked] = after.stack.as_slice() else {
        panic!("expected one spell");
    };
    assert_ne!(stacked.object, spell);
    assert_eq!(stacked.controller, actor);
    assert_eq!(after.stack, g.view(actor.opponent()).stack);
    stacked.object
}

fn public_state(view: &View, caster: Player) -> Value {
    let roles = [caster, caster.opponent()];
    let names = |zone| {
        roles.map(|owner| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    let marked = roles.map(|owner| {
        view.state
            .public_objects
            .iter()
            .filter(|o| o.owner == owner && o.zone == Battlefield)
            .filter_map(|o| {
                let creature = view
                    .creatures
                    .iter()
                    .find(|c| c.object == o.id && c.damage > 0)?;
                Some((o.card.as_str(), creature.damage))
            })
            .collect::<BTreeMap<_, _>>()
    });
    json!({
        "battlefield": names(Battlefield), "graveyard": names(Graveyard), "exile": names(Exile),
        "marked": marked, "life": roles.map(|p| view.state.life[p.index()])
    })
}

fn spell_state(view: &View, spell: &Spell) -> Value {
    assert_eq!(
        spell.kind,
        SpellKind::Instructions {
            instructions: vec![Instruction::DamageEachCreature { amount: 2 }],
            x: None,
        }
    );
    json!({"mana_value": view.mana_values[&spell.object], "targets": 0})
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        for role in SEATS {
            let visible = &checkpoint.observations[role.index()];
            let other = &checkpoint.observations[role.opponent().index()];
            assert_eq!(visible.state.public_objects, other.state.public_objects);
            assert!(
                visible
                    .state
                    .public_objects
                    .iter()
                    .all(|o| !matches!(o.zone, Hand | Library))
            );
            for hidden in &other.state.own_hand {
                assert!(!visible.characteristics.contains_key(&hidden.id));
                assert!(!visible.mana_values.contains_key(&hidden.id));
            }
        }
    }
    if let Some(dir) = std::env::var_os("PYROCLASM_RECORDINGS") {
        std::fs::write(
            Path::new(&dir).join(format!("{}.json", record.case.name)),
            bytes,
        )
        .unwrap();
    }
    record
}

#[test]
fn ordinary_cast_and_copy_replay_in_both_seats() {
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/pyroclasm/windows.json")).unwrap();
    let registered = mtg_cards::turn_scenario_definitions();
    let companions = definitions();
    for window in windows {
        let defs = match window.name.as_str() {
            "mixed" | "twincast" => &companions,
            _ => &registered,
        };
        for actor in SEATS {
            native_window(defs, &window, actor);
        }
    }
}

fn native_window(defs: &Definitions, window: &Window, actor: Player) {
    let opponent = actor.opponent();
    let name = format!("{}-{actor:?}", window.name);
    let mut objects = vec![
        object(PYROCLASM, actor, Hand),
        object("Lightning Bolt", opponent, Hand),
        object("Swamp", actor, Library),
        object("Plains", opponent, Library),
        object("Island", actor, Battlefield),
        object("Mountain", actor, Battlefield),
    ];
    for (seat, cards) in [
        (actor, &window.caster_battlefield),
        (opponent, &window.opponent_battlefield),
    ] {
        objects.extend(cards.iter().map(|card| object(card, seat, Battlefield)));
    }
    if window.twincast {
        objects.extend([
            object(TWINCAST, opponent, Hand),
            object("Island", opponent, Battlefield),
            object("Island", opponent, Battlefield),
        ]);
    }
    let mut g = Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "Pyroclasm windows v1".into(),
            file: WINDOWS.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let original_hand = hand(&g, actor, PYROCLASM);
    let spell = stage_pyroclasm(&mut g, actor);
    let cast_view = g.view(actor);
    let original = &cast_view.stack[0];
    let mut cast_checkpoint = spell_state(&cast_view, original);
    cast_checkpoint["mana_paid"] = json!(2);
    cast_checkpoint["public"] = public_state(&cast_view, actor);
    let mut projection = json!({ "cast": cast_checkpoint });
    if window.twincast {
        g.pass();
        let twincast = hand(&g, opponent, TWINCAST);
        g.act(staged(
            cast(twincast.0, Target::Object(spell), BLUE_BLUE),
            sources(&g, opponent, "Island", Mana::Blue),
        ));
        g.pair();
        let view = g.view(actor);
        let [untouched, copy] = view.stack.as_slice() else {
            panic!("expected the copy above the original");
        };
        assert_eq!(untouched, original);
        assert_eq!(copy.controller, opponent);
        assert_eq!(copy.cost_choice, original.cost_choice);
        assert_ne!(copy.object, original.object);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == copy.object && o.spell_copy)
        );
        assert_eq!(view.turn.as_ref().unwrap().spells_cast, [1; 2]);
        let mut copied = spell_state(&view, copy);
        copied["controller"] = json!("Opponent");
        projection["copy"] = copied;
        g.pair();
        let after = g.view(actor);
        assert_eq!(after.stack.as_slice(), std::slice::from_ref(original));
        assert!(!after.mana_values.contains_key(&copy.object));
        projection["after_copy"] = public_state(&after, actor);
        assert_eq!(
            projection["after_copy"]["marked"],
            json!([{"Craw Wurm": 2}, {"Darksteel Myr": 2}])
        );
        assert_eq!(
            projection["after_copy"]["graveyard"],
            json!([[], ["Grizzly Bears", TWINCAST]])
        );
    }
    g.pair();
    if window.name == "simultaneous" {
        let Some(Prompt::Triggers(order)) = staged_frame(&g, opponent).prompt else {
            panic!("expected the two death triggers to be ordered");
        };
        assert!(staged_frame(&g, actor).prompt.is_none());
        assert_eq!(order.abilities.len(), 2);
        g.act(Action::OrderTriggers {
            abilities: order
                .abilities
                .iter()
                .map(|ability| ability.object)
                .collect(),
        });
        let after = g.view(actor);
        assert_eq!(after.stack.len(), 2);
        assert!(after.stack.iter().all(|s| s.controller == opponent
            && matches!(
                &s.kind, SpellKind::TriggeredAbility { source_card, .. } if source_card == ZULAPORT
            )));
        projection["after_damage"] = json!({
            "death_triggers": after.stack.len(), "public": public_state(&after, actor)
        });
        assert_eq!(
            projection["after_damage"]["public"]["life"],
            json!([20, 20])
        );
        g.pair();
        g.pair();
    }
    let final_view = g.view(actor);
    assert!(final_view.stack.is_empty() && final_view.resolving.is_none());
    let resolved = final_view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == PYROCLASM)
        .unwrap();
    assert_ne!(resolved.id, spell);
    assert_eq!(
        resolved.zone,
        if window.name == "exile" {
            Exile
        } else {
            Graveyard
        }
    );
    assert_eq!(final_view.mana_values[&resolved.id], 2);
    projection["final"] = public_state(&final_view, actor);
    let final_state = &projection["final"];
    match window.name.as_str() {
        "mixed" => {
            assert_eq!(
                final_state["graveyard"],
                json!([["Grizzly Bears", PYROCLASM], ["Invisible Stalker"]])
            );
            assert_eq!(
                final_state["marked"],
                json!([{"Centaur Courser": 2}, {"Darksteel Myr": 2}])
            );
        }
        "simultaneous" => {
            assert_eq!(
                final_state["graveyard"],
                json!([["Grizzly Bears", PYROCLASM], ["Grizzly Bears", ZULAPORT]])
            );
            assert_eq!(final_state["life"], json!([18, 22]));
        }
        "twincast" => {
            assert_eq!(
                final_state["graveyard"],
                json!([["Craw Wurm", PYROCLASM], ["Grizzly Bears", TWINCAST]])
            );
            assert_eq!(final_state["marked"], json!([{}, {"Darksteel Myr": 4}]));
        }
        "empty" => assert_eq!(final_state["graveyard"], json!([[PYROCLASM], []])),
        "exile" => {
            assert_eq!(
                final_state["exile"],
                json!([["Grizzly Bears", PYROCLASM], ["Grizzly Bears"]])
            );
            assert_eq!(final_state["marked"], json!([{}, {"Craw Wurm": 2}]));
        }
        _ => panic!("missing expected outcome"),
    }
    let record = replay(&g);
    let mut tampered = record.clone();
    tampered.case.decisions[0].action = announce(original_hand, BLUE_RED);
    assert!(rules::verify(&tampered, defs).is_err());
    if let Some(dir) = std::env::var_os("PYROCLASM_PROJECTIONS") {
        std::fs::write(
            Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&projection).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn timing_wrong_color_and_bot_funding_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("timing-and-bot-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(PYROCLASM, actor, Hand),
                object(PYROCLASM, opponent, Hand),
                object("Grafdigger's Cage", actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", opponent, Battlefield),
                object("Island", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        let spell = hand(&g, actor, PYROCLASM);
        let other = hand(&g, opponent, PYROCLASM);
        let revision = g.0.revision;
        let before = SEATS.map(|p| staged_frame(&g, p));
        let error = Error::IllegalObject.to_string();
        for hidden in [other, Id(u64::MAX)] {
            assert_eq!(
                g.0.query_for_payment(revision, actor, Query::SpellCast(hidden), true),
                Err(error.clone())
            );
            assert_eq!(
                g.0.submit(revision, actor, Response::Game(announce(hidden, BLUE_RED))),
                Err(error.clone())
            );
        }
        let mut blue_only = sources(&g, actor, "Island", Mana::Blue);
        blue_only.truncate(2);
        g.reject(
            actor,
            revision,
            staged(announce(spell, BLUE_BLUE), blue_only),
        );
        assert_eq!(SEATS.map(|p| staged_frame(&g, p)), before);
        g.act(staged(
            announce(hand(&g, actor, "Grafdigger's Cage"), [0, 1, 0, 0, 0, 0]),
            vec![sources(&g, actor, "Island", Mana::Blue)[0]],
        ));
        reject_timing(&mut g, actor, spell);
        g.pass();
        reject_timing(&mut g, opponent, other);
        g.pass();
        g.pass();
        reject_timing(&mut g, opponent, other);
        g.pass();
        assert_eq!(g.view(actor).turn.unwrap().step, Step::BeginningCombat);
        reject_timing(&mut g, actor, spell);
        for _ in 0..16 {
            if g.view(actor).turn.unwrap().step == Step::PostcombatMain {
                break;
            }
            let next = g.game().decision_actor().unwrap();
            let action = match staged_frame(&g, next).prompt {
                Some(Prompt::Priority(_)) => Action::Pass,
                _ => {
                    crate::choose_decision(
                        g.game(),
                        &mut GeneralistPolicy::new(&defs),
                        &mut WorkBudget { remaining: 10000 },
                    )
                    .unwrap()
                    .action
                }
            };
            g.act(action);
        }
        assert_eq!(g.view(actor).turn.unwrap().step, Step::PostcombatMain);
        assert!(priority(&g, actor, true).untargeted_spells.contains(&spell));
        let expected = staged(announce(spell, BLUE_RED), funding(&g, actor));
        g.bot(&expected);
        assert_eq!(g.view(actor).stack.len(), 1);
        g.pair();
        assert_eq!(
            public_state(&g.view(actor), actor)["graveyard"],
            json!([[PYROCLASM], ["Grizzly Bears"]])
        );
        replay(&g);
    }
}

fn reject_timing(g: &mut Fixture<'_>, actor: Player, spell: Id) {
    assert!(!priority(g, actor, true).untargeted_spells.contains(&spell));
    assert_eq!(
        g.0.query_for_payment(g.0.revision, actor, Query::SpellCast(spell), true),
        Err(Error::Timing.to_string())
    );
    g.reject(
        actor,
        g.0.revision,
        staged(announce(spell, BLUE_RED), funding(g, actor)),
    );
}

#[test]
fn replacement_sees_the_whole_damage_batch_before_damage_is_marked() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let setup_card = "Damage shield fixture";
    let from = Target::Object(Id(5));
    let to = Target::Object(Id(6));
    defs.insert(
        setup_card.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![
                Instruction::ReplaceDamageUntilEndOfTurn {
                    target: from,
                    kind: DamageReplacementKind::Redirect { to },
                },
                Instruction::ReplaceDamageUntilEndOfTurn {
                    target: to,
                    kind: DamageReplacementKind::Shield {
                        remaining: 1,
                        from_colors: None,
                    },
                },
            ],
        },
    );
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("damage-batch-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(PYROCLASM, actor, Hand),
                object(setup_card, actor, Hand),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
                object("Craw Wurm", opponent, Battlefield),
                object("Craw Wurm", actor, Battlefield),
            ],
        );
        g.act(announce(hand(&g, actor, setup_card), [0; 6]));
        g.pair();
        let spell = stage_pyroclasm(&mut g, actor);
        g.pair();
        let Some(Prompt::Replacement(order)) = staged_frame(&g, opponent).prompt else {
            panic!("expected the damage replacement prompt");
        };
        assert_eq!(
            order.event,
            ReplacementEvent::DamageBatch {
                damage_batch: [from, to]
                    .map(|target| DamageEvent {
                        source: spell,
                        target,
                        amount: 2
                    })
                    .to_vec()
            }
        );
        assert!(staged_frame(&g, actor).prompt.is_none());
        let redirect = order
            .effects
            .iter()
            .find(|e| e.damage.is_some_and(|d| d.target == from))
            .unwrap();
        g.act(Action::ChooseReplacement {
            effect: redirect.id,
        });
        let Some(Prompt::Replacement(shield)) = staged_frame(&g, opponent).prompt else {
            panic!("expected allocation across the redirected and original damage");
        };
        let ReplacementEvent::DamageShield { damage_shield } = shield.event else {
            panic!("expected a shared shield");
        };
        assert_eq!(
            damage_shield.packets,
            [DamageEvent {
                source: spell,
                target: to,
                amount: 2
            }; 2]
        );
        g.reject(
            opponent,
            g.0.revision,
            Action::AllocateDamageShield {
                amounts: vec![1, 1],
            },
        );
        for viewer in SEATS {
            let view = g.view(viewer);
            assert_eq!(view.creatures.len(), 3);
            assert!(view.creatures.iter().all(|creature| creature.damage == 0));
        }
        g.act(Action::AllocateDamageShield {
            amounts: vec![1, 0],
        });
        let after = public_state(&g.view(actor), actor);
        assert_eq!(after["marked"], json!([{"Craw Wurm": 2}, {"Craw Wurm": 3}]));
        assert_eq!(after["graveyard"], json!([[setup_card, PYROCLASM], []]));
        replay(&g);
    }
}
