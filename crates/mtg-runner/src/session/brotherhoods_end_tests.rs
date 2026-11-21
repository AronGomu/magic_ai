//! The frozen modes through ordinary Session decisions and paired observations.
use super::*;
use mtg_core::CounterKind;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

const END: &str = "Brotherhood's End";
const TWINCAST: &str = "Twincast";
const CHANDRA: &str = "Chandra, Torch of Defiance";
const JACE: &str = "Jace Beleren";
const MYR: &str = "Darksteel Myr";
const ZULAPORT: &str = "Zulaport Cutthroat";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const PAYMENT: [u16; 6] = [0, 1, 0, 2, 0, 0];
const BLUE_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    mode: usize,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
    #[serde(default)]
    twincast: bool,
}

fn companions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Only the printed characteristics exercised on these prepared boards.
    for (name, cost, toughness, additional_types, keywords) in [
        (
            MYR,
            ManaCost {
                generic: 3,
                ..Default::default()
            },
            1,
            [CardType::Artifact].into(),
            [Keyword::Indestructible].into(),
        ),
        (
            "Invisible Stalker",
            ManaCost {
                generic: 1,
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            1,
            Default::default(),
            Default::default(),
        ),
        (
            "Burrenton Forge-Tender",
            ManaCost {
                required: [1, 0, 0, 0, 0, 0],
                ..Default::default()
            },
            1,
            Default::default(),
            Default::default(),
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types,
                cost,
                keywords,
                stats: Stats::Fixed {
                    power: i16::from(name != MYR),
                    toughness,
                },
                abilities: Default::default(),
            },
        );
    }
    for (name, restriction) in [
        ("Invisible Stalker", TargetingRestriction::Hexproof),
        (
            "Burrenton Forge-Tender",
            TargetingRestriction::ProtectionFromColors([Color::Red].into()),
        ),
    ] {
        defs.set_targeting_restrictions(name, vec![restriction])
            .unwrap();
    }
    for (name, generic, required, loyalty) in
        [(JACE, 1, BLUE_BLUE, 3), (CHANDRA, 2, [0, 0, 0, 2, 0, 0], 4)]
    {
        defs.insert(
            name.into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost {
                    generic,
                    required,
                    ..Default::default()
                },
                loyalty,
                static_abilities: Default::default(),
            },
        );
    }
    for (name, generic) in [("Ensnaring Bridge", 3), ("Engineered Explosives", 0)] {
        defs.insert(
            name.into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                ability: None,
            },
        );
    }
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

fn core_objects(caster: Player) -> Vec<SetupObject> {
    vec![
        object(END, caster, Hand),
        object("Mountain", caster, Battlefield),
        object("Mountain", caster, Battlefield),
        object("Island", caster, Battlefield),
        object(BOLT, caster.opponent(), Hand),
        object("Swamp", caster, Library),
        object("Plains", caster.opponent(), Library),
    ]
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    active: Player,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Brotherhood's End windows v1".into(),
            file: file!().into(),
            method: format!("brotherhoods-end-{name}"),
            license: "project".into(),
        },
    )
}

fn hand(g: &Fixture<'_>, actor: Player, card: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == card)
        .unwrap()
        .id
}

fn battlefield(g: &Fixture<'_>, viewer: Player, card: &str) -> Id {
    g.view(viewer)
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Battlefield && o.card == card)
        .unwrap()
        .id
}

fn source_uses(g: &Fixture<'_>, caster: Player, card: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(caster)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == caster && o.card == card && !o.tapped)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

fn funding(g: &Fixture<'_>, caster: Player) -> Vec<ManaUse> {
    let mut uses = source_uses(g, caster, "Mountain", Mana::Red);
    uses.extend(
        source_uses(g, caster, "Island", Mana::Blue)
            .into_iter()
            .take(1),
    );
    uses
}

fn choose_mode(spell: Id, mode: usize, targets: Vec<Target>, payment: [u16; 6]) -> Action {
    Action::CastModeWithTargets {
        spell,
        mode,
        targets,
        payment,
    }
}

fn query(g: &Fixture<'_>, caster: Player, request: Query) -> Prompt {
    let revision = g.0.revision;
    let before = SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap());
    assert!(
        g.0.query_for_payment(revision, caster.opponent(), request.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision.wrapping_sub(1), caster, request.clone(), true)
            .is_err()
    );
    let prompt =
        g.0.query_for_payment(revision, caster, request, true)
            .unwrap();
    assert_eq!(
        SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap()),
        before
    );
    prompt
}

fn stage_end(g: &mut Fixture<'_>, caster: Player, mode: usize) -> (Id, Value) {
    let spell = hand(g, caster, END);
    let view = g.view(caster);
    assert_eq!(
        view.characteristics[&spell].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(view.characteristics[&spell].colors, [Color::Red].into());
    assert_eq!(view.mana_values[&spell], 3);
    assert!(
        !g.game()
            .priority_prompt(caster)
            .unwrap()
            .modal_spells
            .contains(&spell)
    );
    assert!(
        g.game()
            .priority_prompt_for_payment(caster, true)
            .unwrap()
            .modal_spells
            .contains(&spell)
    );
    let Prompt::Modal(prompt) = query(g, caster, Query::Modal(spell)) else {
        panic!("modal prompt")
    };
    let [damage, artifacts] = prompt.modes.as_slice() else {
        panic!("two modes")
    };
    assert_eq!(
        damage.effect,
        Effect::DamageEachCreatureAndPlaneswalker { amount: 3 }
    );
    assert_eq!(
        artifacts.effect,
        Effect::DestroyArtifactsWithManaValueAtMost { maximum: 3 }
    );
    let cost = ManaCost {
        generic: 1,
        required: [0, 0, 0, 2, 0, 0],
        ..Default::default()
    };
    let prompts = [damage, artifacts].map(|option| {
        let Prompt::ModeCast { mode, cast } = query(
            g,
            caster,
            Query::ModeCast {
                spell,
                mode: option.index,
            },
        ) else {
            panic!("mode cast prompt")
        };
        assert_eq!(mode, option.index);
        assert_eq!(cast.cost, cost);
        assert!(!cast.mana_payable && cast.targets.is_empty());
        assert!(
            cast.mode_action(mode, &[Target::Player(caster)], PAYMENT)
                .is_none()
        );
        cast
    });
    let initial = json!({
        "mana_value": view.mana_values[&spell],
        "modes": [damage.index, artifacts.index],
        "target_counts": prompts.each_ref().map(|p| [p.target_count.minimum, p.target_count.maximum]),
    });
    let uses = funding(g, caster);
    let original = prompts[mode].mode_action(mode, &[], [0; 6]).unwrap();
    let Prompt::ManaPayment(payment) = query(
        g,
        caster,
        Query::ManaPayment {
            action: Box::new(original.clone()),
            abilities: uses.clone(),
        },
    ) else {
        panic!("staged payment prompt")
    };
    assert_eq!(payment.cost, cost);
    assert_eq!(payment.available, PAYMENT);
    let revision = g.0.revision;
    for illegal in [
        choose_mode(spell, 2, vec![], PAYMENT),
        choose_mode(
            spell,
            mode,
            vec![Target::Player(caster.opponent())],
            PAYMENT,
        ),
        choose_mode(spell, mode, vec![], RED),
        Action::CastSpell {
            spell,
            payment: PAYMENT,
        },
    ] {
        g.reject(caster, revision, staged(illegal, uses.clone()));
    }
    g.act(staged(
        original.with_mana_allocation(PAYMENT).unwrap(),
        uses.clone(),
    ));
    let after = g.view(caster);
    assert_eq!(after.mana[caster.index()], [0; 6]);
    assert_eq!(after.turn.as_ref().unwrap().spells_cast[caster.index()], 1);
    assert!(uses.iter().all(|mana| {
        after
            .state
            .public_objects
            .iter()
            .any(|o| o.id == mana.source && o.tapped)
    }));
    assert_eq!(after.stack, g.view(caster.opponent()).stack);
    let [stacked] = after.stack.as_slice() else {
        panic!("one spell")
    };
    assert_eq!(stacked.controller, caster);
    assert_ne!(stacked.object, spell);
    (stacked.object, initial)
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
    let values = |f: &dyn Fn(&mtg_core::PublicObject) -> Option<u32>| {
        roles.map(|owner| {
            view.state
                .public_objects
                .iter()
                .filter(|o| o.zone == Battlefield && o.owner == owner)
                .filter_map(|o| f(o).map(|value| (o.card.as_str(), value)))
                .collect::<BTreeMap<_, _>>()
        })
    };
    json!({
        "battlefield": names(Battlefield), "graveyard": names(Graveyard), "exile": names(Exile),
        "mana_values": values(&|o| Some(view.mana_values[&o.id])),
        "loyalty": values(&|o| o.counters.get(&CounterKind::Loyalty).copied().map(u32::from)),
        "damage": values(&|o| view.creatures.iter().find(|c| c.object == o.id && c.damage > 0).map(|c| c.damage)),
        "life": roles.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len(),
    })
}

fn spell_state(view: &View, spell: &Spell, expected_mode: usize) -> Value {
    let SpellKind::ModalInstructions { mode, instructions } = &spell.kind else {
        panic!("expected a targetless modal instruction");
    };
    assert_eq!(*mode, expected_mode);
    let instruction = match mode {
        0 => Instruction::DamageEachCreatureAndPlaneswalker { amount: 3 },
        1 => Instruction::DestroyArtifactsWithManaValueAtMost { maximum: 3 },
        _ => panic!("invalid mode {mode}"),
    };
    assert_eq!(instructions, &[instruction]);
    json!({"mode": mode, "targets": [], "mana_value": view.mana_values[&spell.object]})
}

fn export(var: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(var) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    assert!(record.case.random_outcomes.is_empty());
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    export("BROTHERHOODS_END_RECORDINGS", &record.case.name, &bytes);
    record
}

fn run_window(defs: &Definitions, window: &Window, caster: Player) {
    let opponent = caster.opponent();
    let name = format!("{}-{caster:?}", window.name);
    let mut objects = core_objects(caster);
    for (owner, cards) in [
        (caster, &window.caster_battlefield),
        (opponent, &window.opponent_battlefield),
    ] {
        objects.extend(cards.iter().map(|card| object(card, owner, Battlefield)));
    }
    if window.twincast {
        objects.extend([
            object(TWINCAST, opponent, Hand),
            object("Island", opponent, Battlefield),
            object("Island", opponent, Battlefield),
        ]);
    }
    let mut g = fixture(defs, &name, caster, objects);
    let (spell, initial) = stage_end(&mut g, caster, window.mode);
    let cast_view = g.view(caster);
    let original = &cast_view.stack[0];
    let mut announced = spell_state(&cast_view, original, window.mode);
    announced["mana_paid"] = json!(PAYMENT.iter().sum::<u16>());
    announced["public"] = public_state(&cast_view, caster);
    let mut projection = json!({"initial": initial, "cast": announced});

    if window.twincast {
        g.pass();
        g.act(staged(
            cast(
                hand(&g, opponent, TWINCAST).0,
                Target::Object(spell),
                BLUE_BLUE,
            ),
            source_uses(&g, opponent, "Island", Mana::Blue),
        ));
        g.pair();
        let view = g.view(caster);
        let [untouched, copy] = view.stack.as_slice() else {
            panic!("copy over original")
        };
        assert_eq!(untouched, original);
        assert_eq!(copy.controller, opponent);
        assert_ne!(copy.object, spell);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == copy.object && o.spell_copy)
        );
        assert_eq!(view.turn.as_ref().unwrap().spells_cast, [1, 1]);
        projection["copy"] = spell_state(&view, copy, window.mode);
        g.pair();
        let after = g.view(caster);
        assert_eq!(after.stack.as_slice(), std::slice::from_ref(original));
        assert!(!after.mana_values.contains_key(&copy.object));
        projection["after_copy"] = public_state(&after, caster);
        assert_eq!(
            projection["after_copy"]["loyalty"],
            json!([{CHANDRA: 1}, {}])
        );
        assert_eq!(
            projection["after_copy"]["damage"],
            json!([{"Craw Wurm": 3}, {MYR: 3}])
        );
    }
    g.pair();
    if window.name == "damage-simultaneous" {
        let Some(Prompt::Triggers(order)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("expected two simultaneous death triggers");
        };
        assert_eq!(order.abilities.len(), 2);
        g.act(Action::OrderTriggers {
            abilities: order.abilities.iter().map(|a| a.object).collect(),
        });
        let after = g.view(caster);
        assert_eq!(after.stack.len(), 2);
        assert!(after.stack.iter().all(|s| s.controller == opponent &&
            matches!(&s.kind, SpellKind::TriggeredAbility { source_card, .. } if source_card == ZULAPORT)));
        projection["after_damage"] = public_state(&after, caster);
        assert_eq!(projection["after_damage"]["life"], json!([20, 20]));
        g.pair();
        g.pair();
    }
    let end = g.view(caster);
    let resolved = end
        .state
        .public_objects
        .iter()
        .find(|o| o.card == END)
        .unwrap();
    assert_ne!(resolved.id, spell);
    assert_eq!(end.mana_values[&resolved.id], 3);
    assert!(end.stack.is_empty() && end.resolving.is_none());
    let state = public_state(&end, caster);
    match window.name.as_str() {
        "damage-mixed" => {
            assert_eq!(
                state["graveyard"],
                json!([[END, JACE], ["Invisible Stalker"]])
            );
            assert_eq!(state["damage"], json!([{"Craw Wurm": 3}, {MYR: 3}]));
            assert_eq!(state["loyalty"], json!([{}, {CHANDRA: 1}]));
        }
        "damage-simultaneous" => {
            assert_eq!(
                state["graveyard"],
                json!([[END, "Grizzly Bears"], ["Grizzly Bears", ZULAPORT]])
            );
            assert_eq!(state["life"], json!([18, 22]));
        }
        "damage-copy" => {
            assert_eq!(
                state["graveyard"],
                json!([[END, CHANDRA, "Craw Wurm"], ["Grizzly Bears", TWINCAST]])
            );
            assert_eq!(state["damage"], json!([{}, {MYR: 6}]));
        }
        "artifacts-mixed" => {
            assert_eq!(
                state["graveyard"],
                json!([
                    [END, "Ornithopter", "Tormod's Crypt"],
                    [
                        "Engineered Explosives",
                        "Ensnaring Bridge",
                        "Mishra's Bauble"
                    ]
                ])
            );
            assert_eq!(state["loyalty"], json!([{JACE: 3}, {}]));
            assert_eq!(state["damage"], json!([{}, {}]));
        }
        "artifacts-exile" => {
            assert_eq!(
                state["exile"],
                json!([[END, "Ornithopter"], ["Torpor Orb"]])
            );
            assert_eq!(state["graveyard"], json!([[], []]));
        }
        "damage-empty" | "artifacts-empty" => assert_eq!(state["graveyard"], json!([[END], []])),
        _ => panic!("unknown window"),
    }
    if window.name != "damage-simultaneous" {
        assert_eq!(state["life"], json!([20, 20]));
    }
    projection["final"] = state;
    let record = replay(&g);
    let mut tampered = record;
    let Action::PayWithManaAbilities { action, .. } = &mut tampered.case.decisions[0].action else {
        panic!("expected staged modal cast");
    };
    let Action::CastModeWithTargets { mode, .. } = action.as_mut() else {
        panic!("targetless mode")
    };
    *mode = 1 - *mode;
    assert!(rules::verify(&tampered, defs).is_err());
    export(
        "BROTHERHOODS_END_PROJECTIONS",
        &name,
        &serde_json::to_vec_pretty(&projection).unwrap(),
    );
}

#[test]
fn printed_modes_against_pinned_windows_in_both_seats() {
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/brotherhoods-end/windows.json"
    ))
    .unwrap();
    let stock = mtg_cards::turn_scenario_definitions();
    let companions = companions();
    for window in &windows {
        for caster in SEATS {
            let defs = match window.name.as_str() {
                "damage-mixed" | "damage-copy" | "artifacts-mixed" => &companions,
                _ => &stock,
            };
            run_window(defs, window, caster);
        }
    }
}

#[test]
fn pooled_and_bot_casts_use_the_same_modes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        for (mode, permanent) in [(0, "Grizzly Bears"), (1, "Torpor Orb")] {
            let mut objects = core_objects(caster);
            objects.push(object(permanent, caster.opponent(), Battlefield));
            for bot in [false, true] {
                let mut g = fixture(
                    &defs,
                    &format!("choice-{bot}-{mode}-{caster:?}"),
                    caster,
                    objects.clone(),
                );
                let spell = hand(&g, caster, END);
                if bot {
                    g.0.controls[caster.index()] = Control::Bot;
                    g.0.advance().unwrap();
                    g.0.controls[caster.index()] = Control::Human;
                } else {
                    for mana in funding(&g, caster) {
                        g.act(Action::TapLand {
                            source: mana.source,
                            mana: mana.mana,
                        });
                    }
                    let prompt = g.game().mode_cast_prompt(caster, spell, mode).unwrap();
                    assert!(prompt.mana_payable);
                    g.act(prompt.mode_action(mode, &[], PAYMENT).unwrap());
                }
                let view = g.view(caster);
                let [stacked] = view.stack.as_slice() else {
                    panic!("one spell")
                };
                spell_state(&view, stacked, mode);
                g.pair();
                let final_view = g.view(caster);
                assert_eq!(public(&final_view, permanent, Graveyard), 1);
                let record = replay(&g);
                if bot {
                    assert!(matches!(
                        record.case.decisions[0].action,
                        Action::PayWithManaAbilities { .. }
                    ));
                }
            }
        }
    }
}

#[test]
fn sorcery_timing_mana_colors_and_hidden_ids_reject_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = core_objects(caster);
        objects.extend([
            object(END, caster, Hand),
            object(END, opponent, Hand),
            object("Island", caster, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            &format!("timing-{caster:?}"),
            caster,
            objects.clone(),
        );
        let spell = hand(&g, caster, END);
        let request = |spell, mode| choose_mode(spell, mode, vec![], PAYMENT);
        let rev = g.0.revision;
        let private = hand(&g, opponent, END);
        for unknown in [private, Id(u64::MAX)] {
            assert_eq!(
                g.0.query_for_payment(rev, caster, Query::Modal(unknown), true),
                Err(Error::IllegalObject.to_string())
            );
            g.reject(caster, rev, request(unknown, 0));
        }
        let mut sources = source_uses(&g, caster, "Island", Mana::Blue);
        sources.push(funding(&g, caster)[0]);
        g.reject(
            caster,
            rev,
            staged(choose_mode(spell, 1, vec![], [0, 2, 0, 1, 0, 0]), sources),
        );
        stage_end(&mut g, caster, 0);
        let second = hand(&g, caster, END);
        assert_eq!(
            g.game().modal_prompt_for_payment(caster, second, true),
            Err(Error::Timing)
        );
        g.reject(caster, g.0.revision, request(second, 1));
        g.pair();
        g.pair();
        assert_eq!(
            g.game().modal_prompt_for_payment(caster, second, true),
            Err(Error::Timing)
        );
        g.reject(caster, g.0.revision, request(second, 1));
        replay(&g);

        let mut g = fixture(&defs, &format!("off-turn-{caster:?}"), opponent, objects);
        g.pass();
        assert_eq!(
            g.game().modal_prompt_for_payment(caster, spell, true),
            Err(Error::Timing)
        );
        g.reject(
            caster,
            g.0.revision,
            staged(request(spell, 0), funding(&g, caster)),
        );
        replay(&g);
    }
}

fn change_types(defs: &mut Definitions, name: &str, changes: Vec<layers::Change>) {
    defs.insert(
        name.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: None,
                changes,
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
}

fn type_change(add: &[CardType], remove: &[CardType]) -> layers::Change {
    layers::Change::Types {
        add: add.iter().copied().collect(),
        remove: remove.iter().copied().collect(),
    }
}

fn respond(g: &mut Fixture<'_>, actor: Player, card: &str, target: Id) {
    g.pass();
    g.act(cast(hand(g, actor, card).0, Target::Object(target), [0; 6]));
    g.pair();
}

#[test]
fn damage_uses_current_types_and_hits_a_creature_planeswalker_once() {
    const ANIMATE: &str = "Animate planeswalker fixture";
    const BATTLE: &str = "Battle fixture";
    let mut defs = companions();
    defs.insert(
        BATTLE.into(),
        Definition::NonSiegeBattle {
            cost: ManaCost::default(),
            defense: 5,
        },
    );
    change_types(
        &mut defs,
        ANIMATE,
        vec![
            type_change(&[CardType::Creature], &[]),
            layers::Change::BaseStats(4, 5),
        ],
    );
    for caster in SEATS {
        let other = caster.opponent();
        let mut objects = core_objects(caster);
        objects.extend([
            object(CHANDRA, other, Battlefield),
            object(ANIMATE, other, Hand),
            object(BATTLE, other, Battlefield),
        ]);
        let mut g = fixture(&defs, &format!("live-damage-{caster:?}"), caster, objects);
        let walker = battlefield(&g, caster, CHANDRA);
        let battle = battlefield(&g, caster, BATTLE);
        stage_end(&mut g, caster, 0);
        respond(&mut g, other, ANIMATE, walker);
        assert_eq!(
            g.view(caster).characteristics[&walker].types,
            [CardType::Creature, CardType::Planeswalker].into()
        );
        g.pair();
        for seat in SEATS {
            let view = g.view(seat);
            let counters = |id, kind| {
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == id)
                    .unwrap()
                    .counters[&kind]
            };
            assert_eq!(counters(walker, CounterKind::Loyalty), 1);
            assert_eq!(counters(battle, CounterKind::Defense), 5);
            assert_eq!(
                view.creatures
                    .iter()
                    .find(|c| c.object == walker)
                    .unwrap()
                    .damage,
                3
            );
            assert_eq!(view.state.life, [20; 2]);
        }
        replay(&g);
    }
}

#[test]
fn artifact_mode_uses_live_artifact_type_and_copied_mana_value() {
    const ADD: &str = "Add artifact type fixture";
    const REMOVE: &str = "Remove artifact type fixture";
    const COPY: &str = "Flash copy fixture";
    const TEMPLATE: &str = "Guardian Automaton";
    const TOKEN: &str = "Clue Token";
    let mut defs = mtg_cards::turn_scenario_definitions();
    change_types(
        &mut defs,
        ADD,
        vec![type_change(&[CardType::Artifact], &[])],
    );
    change_types(
        &mut defs,
        REMOVE,
        vec![type_change(&[], &[CardType::Artifact])],
    );
    defs.insert(
        COPY.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: [Keyword::Flash].into(),
            abilities: CreatureAbilities {
                enter_triggers: vec![EntryTrigger::Targeted(Effect::CopyPermanentToSource {
                    template_type: Some(CardType::Artifact),
                })],
                ..Default::default()
            },
        },
    );
    for caster in SEATS {
        let other = caster.opponent();
        let mut objects = core_objects(caster);
        objects.extend([
            object("Forest", other, Battlefield),
            object("Tormod's Crypt", other, Battlefield),
            object(TEMPLATE, other, Battlefield),
            object(TOKEN, caster, Battlefield),
            object(ADD, other, Hand),
            object(REMOVE, other, Hand),
            object(COPY, other, Hand),
        ]);
        let mut g = fixture(
            &defs,
            &format!("live-artifacts-{caster:?}"),
            caster,
            objects,
        );
        let forest = battlefield(&g, caster, "Forest");
        let crypt = battlefield(&g, caster, "Tormod's Crypt");
        let automaton = battlefield(&g, caster, TEMPLATE);
        let token = battlefield(&g, caster, TOKEN);
        stage_end(&mut g, caster, 1);
        respond(&mut g, other, ADD, forest);
        respond(&mut g, other, REMOVE, crypt);
        g.pass();
        g.act(Action::CastCreature {
            spell: hand(&g, other, COPY),
            payment: [0; 6],
        });
        g.pair();
        let clone = battlefield(&g, caster, COPY);
        assert_eq!(g.view(caster).mana_values[&clone], 0);
        let trigger = g.game().trigger_target_prompt(other).unwrap().unwrap();
        g.act(Action::ChooseTriggerTarget {
            ability: trigger.ability.object,
            target: Some(Target::Object(automaton)),
        });
        g.pair();
        let live = g.view(caster);
        assert_eq!(live.mana_values[&clone], 4);
        assert!(
            live.characteristics[&clone]
                .types
                .contains(&CardType::Artifact)
        );
        assert!(
            live.characteristics[&forest]
                .types
                .contains(&CardType::Artifact)
        );
        assert!(
            !live.characteristics[&crypt]
                .types
                .contains(&CardType::Artifact)
        );
        g.pair();
        let end = g.view(caster);
        for id in [crypt, automaton, clone] {
            assert!(
                end.state
                    .public_objects
                    .iter()
                    .any(|o| o.id == id && o.zone == Battlefield)
            );
        }
        for old in [forest, token] {
            assert!(!end.state.public_objects.iter().any(|o| o.id == old));
        }
        assert_eq!(public(&end, "Forest", Graveyard), 1);
        assert_eq!(public(&end, TOKEN, Graveyard), 0);
        replay(&g);
    }
}
