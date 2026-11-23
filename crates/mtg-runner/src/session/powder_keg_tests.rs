//! Mirrored stock Session windows for both Powder Keg abilities.
use super::*;
use mtg_core::{CounterKind, PublicObject, Zone};
use serde_json::{Value, json};
use std::path::Path;

const KEG: &str = "Powder Keg";
const INPUT: &str = "fixtures/powder-keg/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Upkeep {
    Put,
    Decline,
    Counter,
    Activate,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Timing {
    #[default]
    Normal,
    Opposing,
    Countered,
    Blocked,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    #[serde(default)]
    upkeep: Vec<Upkeep>,
    #[serde(default)]
    activation: Timing,
    #[serde(default)]
    own: Vec<String>,
    opponent: Vec<String>,
    #[serde(default)]
    own_graveyard: Vec<String>,
    #[serde(default)]
    opponent_graveyard: Vec<String>,
    #[serde(default)]
    own_exile: Vec<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    extras: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let other = actor.opponent();
    let objects = [
        object(KEG, actor, Hand),
        object("Island", actor, Battlefield),
        object("Island", actor, Battlefield),
        object("Island", other, Battlefield),
        object("Stifle", other, Hand),
        object("Lightning Bolt", actor, Hand),
        object("Forest", actor, Library),
        object("Forest", other, Library),
        object("Forest", actor, Library),
        object("Forest", other, Library),
    ]
    .into_iter()
    .chain(extras)
    .collect();
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Powder Keg v1".into(),
            file: INPUT.into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn keg(view: &View) -> Option<&PublicObject> {
    view.state
        .public_objects
        .iter()
        .find(|card| card.card == KEG && card.zone == Battlefield)
}

fn fuses(card: &PublicObject) -> u16 {
    card.counters.get(&CounterKind::Fuse).copied().unwrap_or(0)
}

fn board(view: &View, actor: Player) -> Value {
    let cards = |zone| {
        [actor, actor.opponent()].map(|owner| {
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
    json!({
        "battlefield": cards(Battlefield),
        "graveyard": cards(Graveyard),
        "exile": cards(Zone::Exile),
    })
}

fn export(dir: &str, name: &str, contents: impl Serialize) {
    if let Some(out) = std::env::var_os(dir) {
        std::fs::write(
            Path::new(&out).join(format!("{name}.json")),
            serde_json::to_vec(&contents).unwrap(),
        )
        .unwrap();
    }
}

fn record(g: &Fixture<'_>, stock: bool) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    assert_eq!(record, serde_json::from_slice(&bytes).unwrap());
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    rules::verify(&record, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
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
    if stock {
        export("KEG_RECORDINGS", &record.case.name, &record);
    }
}

fn cast_keg(g: &mut Fixture<'_>, actor: Player) -> (Id, Value) {
    let prompt = g
        .game()
        .spell_cast_prompt_for_payment(actor, Id(1), true)
        .unwrap();
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 2,
            ..Default::default()
        }
    );
    g.act(staged(
        Action::CastSpell {
            spell: Id(1),
            payment: [0, 2, 0, 0, 0, 0],
        },
        vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Blue)],
    ));
    let stack_id = g.top(actor);
    let view = g.view(actor);
    assert_ne!(stack_id, Id(1));
    assert_eq!(view.stack.len(), 1);
    assert_eq!(view.stack[0].controller, actor);
    assert_eq!(
        view.characteristics[&stack_id].types,
        [CardType::Artifact].into()
    );
    assert!(view.characteristics[&stack_id].colors.is_empty());
    let mana_paid = view
        .state
        .public_objects
        .iter()
        .filter(|o| [Id(2), Id(3)].contains(&o.id) && o.tapped)
        .count();
    assert_eq!(mana_paid, 2);
    assert_eq!(view.mana[actor.index()], ZERO);
    g.pair();
    let entered = g.view(actor);
    let source = keg(&entered).unwrap();
    assert_ne!(source.id, stack_id);
    assert_eq!(source.controller, actor);
    assert!(!source.tapped && source.counters.is_empty());
    assert_eq!(entered.mana_values[&source.id], 2);
    (
        source.id,
        json!({
            "mana_value": view.mana_values[&stack_id],
            "mana_paid": mana_paid,
            "entry": { "fuse": fuses(source), "tapped": source.tapped, "mana_value": entered.mana_values[&source.id] },
        }),
    )
}

fn advance_to_upkeep(g: &mut Fixture<'_>, turn: u32, active: Player) {
    for _ in 0..60 {
        let actor = g.game().decision_actor().unwrap();
        let current = g.view(actor).turn.unwrap();
        if current.number == turn && current.step == Step::Upkeep {
            assert_eq!(actor, active);
            return;
        }
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            other => panic!("unexpected prompt advancing to upkeep {turn}: {other:?}"),
        }
    }
    panic!("did not reach upkeep {turn}");
}

fn put_fuse(put: bool) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PutCountersOnSource { put },
    }
}

fn stifle(g: &mut Fixture<'_>, actor: Player, target: Id) {
    g.pass(); // The active Keg controller gives the opponent priority.
    let opponent = actor.opponent();
    let spell = g.view(opponent).state.own_hand[0].id;
    g.act(staged(
        cast(spell.0, Target::Object(target), [0, 1, 0, 0, 0, 0]),
        vec![use_mana(4, Mana::Blue)],
    ));
    g.pair();
}

fn sacrifice(source: Id) -> Action {
    Action::ActivateSacrifice {
        source,
        sacrifice: source,
        payment: ZERO,
    }
}

fn activate(
    g: &mut Fixture<'_>,
    actor: Player,
    source: Id,
    count: u16,
    timing: Timing,
    by_bot: bool,
) -> Value {
    let revision = g.0.revision;
    let query = Query::SacrificeActivation(source);
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    let prompt = g.0.query_for_payment(revision, actor, query, true);
    if timing == Timing::Blocked {
        assert!(prompt.is_err());
        g.reject(actor, revision, sacrifice(source));
        return Value::Null;
    }
    let Prompt::SacrificeActivation(prompt) = prompt.unwrap() else {
        panic!("expected tap-and-sacrifice prompt");
    };
    assert!(prompt.tap);
    assert_eq!(prompt.candidates, [source]);
    assert!(prompt.cost.is_zero());
    g.reject(
        actor,
        revision,
        Action::ActivateSacrifice {
            source,
            sacrifice: Id(2),
            payment: ZERO,
        },
    );
    g.reject(actor.opponent(), revision, sacrifice(source));
    g.reject(actor, revision + 1, sacrifice(source));
    if by_bot {
        g.bot(&sacrifice(source));
    } else {
        g.act(sacrifice(source));
    }
    let view = g.view(actor);
    let ability = view.stack.last().unwrap();
    assert_eq!(ability.controller, actor);
    assert_eq!(
        ability.kind,
        SpellKind::Ability {
            source,
            source_card: KEG.into(),
            instructions: vec![
                Instruction::DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters {
                    counter: CounterKind::Fuse,
                    last_known: Some(count),
                },
            ],
        }
    );
    assert!(keg(&view).is_none());
    let moved = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == KEG)
        .unwrap();
    assert_ne!(source, moved.id);
    assert_eq!(fuses(moved), 0);
    assert!(matches!(moved.zone, Graveyard | Zone::Exile));
    g.reject(actor, g.0.revision, sacrifice(source));
    let projection = json!({
        "targets": 0, "stack_size": view.stack.len(), "board": board(&view, actor),
    });
    if timing == Timing::Countered {
        stifle(g, actor, ability.object);
    } else {
        g.pair();
    }
    projection
}

fn run_window(defs: &Definitions, actor: Player, w: &Window) {
    let opponent = actor.opponent();
    let extras = w
        .own
        .iter()
        .map(|name| object(name, actor, Battlefield))
        .chain(
            w.opponent
                .iter()
                .map(|name| object(name, opponent, Battlefield)),
        );
    let mut g = fixture(defs, actor, &w.name, extras);
    let (source, cast) = cast_keg(&mut g, actor);
    let mut upkeep = Vec::new();
    let mut activation = Value::Null;
    let mut count = 0;
    for (index, &decision) in w.upkeep.iter().enumerate() {
        advance_to_upkeep(&mut g, 2 * index as u32 + 2, opponent);
        assert!(g.view(opponent).stack.is_empty());
        advance_to_upkeep(&mut g, 2 * index as u32 + 3, actor);
        let view = g.view(actor);
        let [trigger] = view.stack.as_slice() else {
            panic!("expected only Powder Keg's upkeep trigger");
        };
        assert_eq!(trigger.controller, actor);
        assert_eq!(
            trigger.kind,
            SpellKind::TriggeredAbility {
                source,
                source_card: KEG.into(),
                instructions: vec![Instruction::MayPutCountersOnSource {
                    kind: CounterKind::Fuse,
                    amount: 1,
                }],
            }
        );
        assert_eq!(fuses(keg(&view).unwrap()), count);
        let before = count;
        let choice = match decision {
            Upkeep::Counter => {
                stifle(&mut g, actor, trigger.object);
                None
            }
            Upkeep::Activate => {
                activation = activate(&mut g, actor, source, count, Timing::Normal, false);
                assert_eq!(g.view(actor).stack, view.stack);
                g.pair();
                None
            }
            Upkeep::Put | Upkeep::Decline => {
                g.pair();
                assert_eq!(
                    g.0.observe(actor).unwrap().prompt,
                    Some(Prompt::Resolution(
                        ResolutionPrompt::MayPutCountersOnSource {
                            actor,
                            source,
                            kind: CounterKind::Fuse,
                            amount: 1,
                        }
                    ))
                );
                assert_eq!(fuses(keg(&g.view(actor)).unwrap()), count);
                assert!(g.0.observe(opponent).unwrap().prompt.is_none());
                let put = decision == Upkeep::Put;
                let action = put_fuse(put);
                g.reject(opponent, g.0.revision, action.clone());
                g.reject(actor, g.0.revision + 1, action.clone());
                g.reject(actor, g.0.revision, Action::Pass);
                g.reject(
                    actor,
                    g.0.revision,
                    Action::Resolve {
                        choice: ResolutionChoice::MayMill { mill: true },
                    },
                );
                if w.name == "one-fuse" {
                    g.bot(&action);
                } else {
                    g.act(action);
                }
                count += u16::from(put);
                Some(put)
            }
        };
        let after = g.view(actor);
        assert!(after.stack.is_empty() && after.resolving.is_none());
        let fuse_after = keg(&after).map(fuses);
        assert_eq!(fuse_after, (decision != Upkeep::Activate).then_some(count));
        upkeep.push(json!({
            "fuse_before": before,
            "targets": 0,
            "stack_size": view.stack.len(),
            "choice": choice,
            "fuse_after": fuse_after,
        }));
    }
    if w.activation == Timing::Opposing {
        advance_to_upkeep(&mut g, 2, opponent);
        assert!(g.view(actor).stack.is_empty());
        g.pass();
    }
    if activation.is_null() {
        activation = activate(
            &mut g,
            actor,
            source,
            count,
            w.activation,
            w.name == "one-fuse",
        );
    }
    let view = g.view(actor);
    assert!(view.stack.is_empty() && view.resolving.is_none());
    let final_board = board(&view, actor);
    assert_eq!(final_board, board(&g.view(opponent), actor));
    assert_eq!(
        final_board["graveyard"],
        json!([w.own_graveyard, w.opponent_graveyard]),
        "{}",
        w.name
    );
    assert_eq!(
        final_board["exile"],
        json!([w.own_exile, vec![] as Vec<String>]),
        "{}",
        w.name
    );
    for card in view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Zone::Exile)
    {
        assert_eq!(card.counters, [(CounterKind::Void, 1)].into());
    }
    let name = format!("{}-{actor:?}", w.name);
    export(
        "KEG_PROJECTIONS",
        &name,
        json!({
            "cast": cast, "upkeep": upkeep, "activation": activation, "final": final_board,
        }),
    );
    record(&g, true);
}

#[test]
fn stock_cast_upkeep_and_sacrifice_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/powder-keg/windows.json")).unwrap();
    for window in &windows {
        for actor in SEATS {
            run_window(&defs, actor, window);
        }
    }
}

#[test]
fn sweep_uses_current_types_ignores_hexproof_and_destroys_tokens() {
    use mtg_core::game::{
        continuous::{Duration, Selection},
        layers::Change,
    };

    let mut defs = mtg_cards::turn_scenario_definitions();
    let change_types = |id, add: &[CardType], remove: &[CardType]| Instruction::ContinuousEffect {
        selection: Selection::Object(Id(id)),
        changes: vec![Change::Types {
            add: add.iter().copied().collect(),
            remove: remove.iter().copied().collect(),
        }],
        duration: Duration::UntilCleanup,
    };
    defs.insert(
        "Type change fixture".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![
                change_types(12, &[CardType::Artifact], &[]),
                change_types(
                    13,
                    &[CardType::Enchantment],
                    &[CardType::Artifact, CardType::Creature],
                ),
            ],
        },
    );
    for (name, keyword) in [
        ("Hexproof fixture", Keyword::Hexproof),
        ("Indestructible fixture", Keyword::Indestructible),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: [CardType::Artifact].into(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: [keyword].into(),
                abilities: CreatureAbilities::default(),
            },
        );
    }
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "live-type-changes",
            [
                object("Type change fixture", opponent, Hand),
                object("Forest", actor, Battlefield),
                object("Ornithopter", opponent, Battlefield),
                object("Hexproof fixture", opponent, Battlefield),
                object("Indestructible fixture", opponent, Battlefield),
                object("Fish Token", opponent, Battlefield),
                object("Clue Token", actor, Battlefield),
            ],
        );
        let (source, _) = cast_keg(&mut g, actor);
        g.act(sacrifice(source));
        g.pass();
        g.act(Action::CastSpell {
            spell: Id(11),
            payment: ZERO,
        });
        g.pair();
        let live = g.view(actor);
        assert_eq!(
            live.characteristics[&Id(12)].types,
            [CardType::Land, CardType::Artifact].into()
        );
        assert_eq!(
            live.characteristics[&Id(13)].types,
            [CardType::Enchantment].into()
        );
        assert_eq!(live.mana_values[&Id(12)], 0);
        assert_eq!(live.mana_values[&Id(13)], 0);
        g.pair();
        let state = board(&g.view(actor), actor);
        assert_eq!(
            state["graveyard"],
            json!([["Forest", KEG], ["Hexproof fixture", "Type change fixture"]])
        );
        assert_eq!(
            state["battlefield"],
            json!([
                ["Island", "Island"],
                ["Indestructible fixture", "Island", "Ornithopter"]
            ])
        );
        record(&g, false);
    }
}

#[test]
fn new_keg_identity_ignores_old_trigger_and_does_not_change_sweep_count() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Recast fixture".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::MayCastArtifactInstantOrSorceryFromGraveyard],
        },
    );
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "new-source-identity",
            [
                object("Recast fixture", actor, Hand),
                object("Soul-Guide Lantern", opponent, Battlefield),
                object("Ornithopter", opponent, Battlefield),
            ],
        );
        let (source, _) = cast_keg(&mut g, actor);
        advance_to_upkeep(&mut g, 3, actor);
        g.pair();
        g.act(put_fuse(true));
        advance_to_upkeep(&mut g, 5, actor);
        g.act(sacrifice(source));
        let grave = g
            .view(actor)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == KEG && o.zone == Graveyard)
            .unwrap();
        assert!(grave.counters.is_empty());
        g.act(Action::CastSpell {
            spell: Id(11),
            payment: ZERO,
        });
        g.pair();
        g.act(staged(
            Action::Resolve {
                choice: ResolutionChoice::CastFromGraveyard {
                    cast: Some(Box::new(Action::CastSpell {
                        spell: grave.id,
                        payment: [0, 2, 0, 0, 0, 0],
                    })),
                },
            },
            vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Blue)],
        ));
        g.pair();
        let entered = g.view(actor);
        let fresh = keg(&entered).unwrap();
        assert_ne!(source, fresh.id);
        assert_ne!(grave.id, fresh.id);
        assert!(fresh.counters.is_empty());
        assert_eq!(entered.stack.len(), 2);
        g.pair(); // The named one-mana permanent is swept using the old fuse count.
        g.pair(); // The original upkeep trigger cannot add a counter to the new object.
        let view = g.view(actor);
        assert_eq!(keg(&view), Some(fresh));
        assert!(view.stack.is_empty() && view.resolving.is_none());
        let state = board(&view, actor);
        assert_eq!(state["graveyard"][1], json!(["Soul-Guide Lantern"]));
        assert_eq!(state["battlefield"][1], json!(["Island", "Ornithopter"]));
        record(&g, false);
    }
}

#[test]
fn animated_keg_requires_an_untapped_creature_ready_to_pay_the_tap_cost() {
    use mtg_core::game::{
        continuous::{Selection, StaticEffect},
        layers::Change,
    };

    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.set_continuous_effects(
        KEG,
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![
                Change::Types {
                    add: [CardType::Creature].into(),
                    remove: Default::default(),
                },
                Change::BaseStats(2, 2),
            ],
        }],
    )
    .unwrap();
    defs.insert(
        "Tap creature fixture".into(),
        Definition::TargetedSpell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            effect: Effect::TapCreatureAndStun { counters: 1 },
        },
    );
    for actor in SEATS {
        let mut g = fixture(
            &defs,
            actor,
            "animated-tap-cost",
            [object("Tap creature fixture", actor.opponent(), Hand)],
        );
        let (source, _) = cast_keg(&mut g, actor);
        assert!(
            g.view(actor).characteristics[&source]
                .types
                .contains(&CardType::Creature)
        );
        g.reject(actor, g.0.revision, sacrifice(source));
        g.pass();
        g.act(cast(11, Target::Object(source), ZERO));
        g.pair();
        let view = g.view(actor);
        assert!(keg(&view).unwrap().tapped);
        assert_eq!(keg(&view).unwrap().counters[&CounterKind::Stun], 1);
        advance_to_upkeep(&mut g, 3, actor);
        let view = g.view(actor);
        assert!(keg(&view).unwrap().tapped);
        assert!(keg(&view).unwrap().counters.is_empty());
        g.reject(actor, g.0.revision, sacrifice(source));
        g.pair();
        g.act(put_fuse(false));
        advance_to_upkeep(&mut g, 5, actor);
        assert!(!keg(&g.view(actor)).unwrap().tapped);
        activate(&mut g, actor, source, 0, Timing::Normal, false);
        g.pair();
        assert!(keg(&g.view(actor)).is_none());
        record(&g, false);
    }
}

#[test]
fn ratchet_bomb_uses_charge_counters_and_destroys_all_matching_nonlands() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        for charge in [0, 1] {
            let mut game = Fixture::new(
                &defs,
                &format!("ratchet-bomb-{charge}-{actor:?}"),
                actor,
                [20; 2],
                vec![
                    object("Ratchet Bomb", actor, Zone::Battlefield),
                    object("Mishra's Bauble", actor, Zone::Battlefield),
                    object("Silent Gravestone", other, Zone::Battlefield),
                    object("Dragon's Rage Channeler", actor, Zone::Battlefield),
                    object("Dryad Arbor", other, Zone::Battlefield),
                    object("Forest", actor, Zone::Library),
                    object("Forest", other, Zone::Library),
                ],
            );
            let source = Id(1);
            if charge == 1 {
                game.act(Action::ActivateTapAbility {
                    source,
                    payment: ZERO,
                });
                assert_eq!(game.view(actor).stack.len(), 1);
                game.reject(actor, game.0.revision, sacrifice(source));
                game.pair();
                assert_eq!(
                    game.view(actor)
                        .state
                        .public_objects
                        .into_iter()
                        .find(|object| object.id == source)
                        .unwrap()
                        .counters[&CounterKind::Charge],
                    1
                );
                game.reject(actor, game.0.revision, sacrifice(source));
                advance_to_upkeep(&mut game, 3, actor);
            }
            game.act(sacrifice(source));
            let view = game.view(actor);
            assert!(!view.characteristics.contains_key(&source));
            assert_eq!(view.stack.len(), 1);
            game.pair();
            let view = game.view(actor);
            assert_eq!(view.characteristics.contains_key(&Id(2)), charge != 0);
            assert_eq!(view.characteristics.contains_key(&Id(3)), charge != 1);
            assert_eq!(view.characteristics.contains_key(&Id(4)), charge != 1);
            assert!(view.characteristics.contains_key(&Id(5)));
            game.replay_to("RATCHET_BOMB_EVIDENCE_DIR");
        }
    }
}
