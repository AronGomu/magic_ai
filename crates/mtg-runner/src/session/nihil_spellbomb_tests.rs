//! Frozen Nihil Spellbomb through shared Session decisions and strict replay.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const CARD: &str = "Nihil Spellbomb";
const INPUT: &str = "fixtures/nihil-spellbomb/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const WHITE_TWO: [u16; 6] = [2, 0, 0, 0, 0, 0];

#[derive(Deserialize)]
enum Move {
    Activate,
    Destroy,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
enum Role {
    Activator,
    Opponent,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
enum Payment {
    Pay,
    Decline,
    Unavailable,
    None,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    #[serde(rename = "move")]
    movement: Move,
    target: Option<Role>,
    payment: Payment,
    #[serde(default)]
    empty_opponent: bool,
    #[serde(default)]
    leyline: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    file: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Nihil Spellbomb v1".into(),
            file: file.into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, viewer: Player, owner: Player, zone: Zone, name: &str) -> Id {
    let view = g.view(viewer);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} for {owner:?} in {zone:?}"))
        .id
}

fn activate(source: Id, target: Player) -> Action {
    Action::ActivateArtifact { source, target }
}

fn pay(payment: Option<[u16; 6]>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayMana { payment },
    }
}

fn tap(source: Id, mana: Mana) -> Action {
    Action::TapLand { source, mana }
}

fn cast_targeted(spell: Id, target: Id, payment: [u16; 6]) -> Action {
    Action::Cast {
        spell,
        target: Target::Object(target),
        payment,
    }
}

fn funding(action: Action, source: Id, mana: Mana) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: vec![ManaUse { source, mana }],
    }
}

fn stack_entry_ids(g: &Fixture<'_>, actor: Player) -> Vec<Id> {
    g.view(actor)
        .stack
        .iter()
        .map(|entry| entry.object)
        .collect()
}

fn draw_trigger(g: &Fixture<'_>, actor: Player, source: Id) -> Id {
    let view = g.view(actor);
    let top = view.stack.last().unwrap();
    assert_eq!(top.controller, actor);
    assert_eq!(
        top.kind,
        SpellKind::TriggeredAbility {
            source,
            source_card: CARD.into(),
            instructions: vec![Instruction::MayPayMana {
                cost: ManaCost {
                    required: BLACK,
                    ..Default::default()
                },
                if_paid: vec![Instruction::Draw { count: 1 }],
            }],
        }
    );
    top.object
}

fn payment_prompt(
    g: &Fixture<'_>,
    actor: Player,
    trigger: Id,
    available: [u16; 6],
) -> Vec<ManaPrompt> {
    let frame = g.0.observe(actor).unwrap();
    let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
        actor: payer,
        target,
        cost,
        available: pool,
        mana_sources,
        may_copy_spell: false,
        may_pay_for_effect: true,
    })) = frame.prompt
    else {
        panic!("expected Spellbomb's optional payment");
    };
    assert_eq!((payer, target, pool), (actor, trigger, available));
    assert_eq!(cost.required, BLACK);
    assert_eq!(cost.generic, 0);
    let other = g.0.observe(actor.opponent()).unwrap();
    assert!(other.prompt.is_none());
    for view in [frame.game.unwrap(), other.game.unwrap()] {
        let resolution = view.resolving.unwrap();
        assert_eq!((resolution.object, resolution.controller), (trigger, actor));
        assert_eq!(resolution.decision_actor, actor);
    }
    mana_sources
}

fn projection(g: &Fixture<'_>, actor: Player) -> Value {
    let view = g.view(actor);
    let other = g.view(actor.opponent());
    assert_eq!(view.stack, other.stack);
    assert_eq!(view.state.public_objects, other.state.public_objects);
    let ordered = |counts: [usize; 2]| [counts[actor.index()], counts[actor.opponent().index()]];
    let zones = |zone| {
        [actor, actor.opponent()].map(|owner| {
            let mut cards = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == zone)
                .map(|o| &o.card)
                .collect::<Vec<_>>();
            cards.sort_unstable();
            cards
        })
    };
    let stack = view
        .stack
        .iter()
        .rev()
        .map(|entry| {
            assert_eq!(entry.controller, actor);
            match &entry.kind {
                SpellKind::TriggeredAbility { source_card, .. } if source_card == CARD => "Draw",
                SpellKind::TargetedAbility {
                    source_card,
                    effect: Effect::ExileTargetGraveyard,
                    target: Target::Player(target),
                    ..
                } if source_card == CARD => {
                    if *target == actor {
                        "ExileSelf"
                    } else {
                        "ExileOpponent"
                    }
                }
                other => panic!("unexpected spellbomb comparison entry: {other:?}"),
            }
        })
        .collect::<Vec<_>>();
    json!({
        "stack_top_first": stack,
        "graveyards": zones(Graveyard),
        "exile": zones(Exile),
        "hand_sizes": ordered(view.state.hand_sizes),
        "library_sizes": ordered(view.state.library_sizes),
        "swamp_tapped": view.state.public_objects.iter()
            .any(|o| o.card == "Swamp" && o.controller == actor && o.zone == Battlefield && o.tapped),
    })
}

fn write(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(PathBuf::from(dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, rejected: &[(usize, Decision)]) {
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
    let bytes = serde_json::to_vec(&record).unwrap();
    let mut verified = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&verified, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), verified);
    for (index, decision) in rejected {
        let mut invalid = record.clone();
        invalid.case.decisions[*index] = decision.clone();
        assert!(rules::verify(&invalid, defs).is_err());
    }
    verified.checkpoints.last_mut().unwrap().observations[1]
        .state
        .hand_sizes[0] += 1;
    assert!(rules::verify(&verified, defs).is_err());
    assert!(g.game().recorded_random_outcomes().is_empty());
    write("SPELLBOMB_RECORDINGS", &record.case.name, &bytes);
}

fn reject(g: &mut Fixture<'_>, actor: Player, action: Action) -> (usize, Decision) {
    g.reject(actor, g.0.revision, action.clone());
    (
        g.0.game.as_ref().unwrap().log.len(),
        Decision { actor, action },
    )
}

fn native_window(defs: &Definitions, window: &Window, a: Player) -> Value {
    let b = a.opponent();
    let target = window
        .target
        .map(|role| if role == Role::Activator { a } else { b });
    let mut objects = vec![
        object(CARD, a, Battlefield),
        object("Forest", a, Library),
        object("Island", b, Library),
        object("Mountain", a, Hand),
        object("Swamp", b, Hand),
        object("Brainstorm", a, Graveyard),
    ];
    if !window.empty_opponent {
        objects.extend([
            object("Ponder", b, Graveyard),
            object("Grizzly Bears", b, Graveyard),
        ]);
    }
    if matches!(window.payment, Payment::Pay | Payment::Decline) {
        objects.push(object("Swamp", a, Battlefield));
    }
    if window.leyline {
        objects.push(object("Leyline of the Void", b, Battlefield));
    }
    if matches!(window.movement, Move::Destroy) {
        objects.extend([
            object("Plains", b, Battlefield),
            object("Plains", b, Battlefield),
            object("Disenchant", b, Hand),
        ]);
    }
    let mut g = fixture(defs, a, &window.name, INPUT, objects);
    let source = find(&g, a, a, Battlefield, CARD);
    let mut trace = json!({"before": projection(&g, a)});
    let mut rejected = vec![];
    match window.movement {
        Move::Activate => {
            let query = Query::ArtifactActivation(source);
            let revision = g.0.revision;
            assert!(g.0.query(revision, b, query.clone()).is_err());
            assert!(g.0.query(revision + 1, a, query.clone()).is_err());
            let Prompt::ArtifactActivation(prompt) = g.0.query(revision, a, query).unwrap() else {
                panic!("missing artifact prompt");
            };
            assert_eq!(prompt.targets, SEATS);
            let target = target.unwrap();
            g.act(activate(source, target));
            let activation = &g.view(a).stack[0];
            assert_eq!(
                activation.kind,
                SpellKind::TargetedAbility {
                    source,
                    source_card: CARD.into(),
                    effect: Effect::ExileTargetGraveyard,
                    target: Target::Player(target),
                }
            );
            assert_eq!(g.view(a).mana[a.index()], [0; 6]);
            rejected.push(reject(&mut g, a, activate(source, target)));
        }
        Move::Destroy => {
            g.pass();
            let spell = find(&g, b, b, Hand, "Disenchant");
            for land in g
                .view(b)
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == b && o.card == "Plains")
            {
                g.act(tap(land.id, Mana::White));
            }
            g.act(cast_targeted(spell, source, WHITE_TWO));
            g.pair();
        }
    }
    let paid_zone = if window.leyline { Exile } else { Graveyard };
    let moved = find(&g, a, a, paid_zone, CARD);
    assert_ne!(moved, source);
    let has_trigger = window.payment != Payment::None;
    assert_eq!(
        g.view(a).stack.len(),
        usize::from(target.is_some()) + usize::from(has_trigger)
    );
    trace["queued"] = projection(&g, a);

    if has_trigger {
        let trigger = draw_trigger(&g, a, source);
        assert_ne!(trigger, moved);
        let before = projection(&g, a);
        g.pair();
        let sources = payment_prompt(&g, a, trigger, [0; 6]);
        assert_eq!(projection(&g, a), before);
        rejected.push(reject(&mut g, a, Action::Pass));
        rejected.push(reject(&mut g, b, pay(None)));
        rejected.push(reject(&mut g, a, pay(Some(BLACK))));
        g.reject(a, g.0.revision - 1, pay(None));
        if window.payment == Payment::Pay {
            let swamp = find(&g, a, a, Battlefield, "Swamp");
            assert_eq!(
                sources
                    .iter()
                    .map(|source| source.source)
                    .collect::<Vec<_>>(),
                [swamp]
            );
            let wrong = funding(pay(Some(BLUE)), swamp, Mana::Black);
            rejected.push(reject(&mut g, a, wrong));
            let action = funding(pay(Some(BLACK)), swamp, Mana::Black);
            let before = g.game().snapshot().clone();
            let Prompt::ManaPayment(prompt) =
                g.0.query(
                    g.0.revision,
                    a,
                    Query::ManaPayment {
                        action: Box::new(pay(Some([0; 6]))),
                        abilities: vec![ManaUse {
                            source: swamp,
                            mana: Mana::Black,
                        }],
                    },
                )
                .unwrap()
            else {
                panic!("missing staged payment preview");
            };
            assert_eq!(prompt.cost.required, BLACK);
            assert_eq!(g.game().snapshot(), &before);
            g.act(action);
            let drawn = find(&g, a, a, Hand, "Forest");
            let other = g.view(b);
            assert!(!other.characteristics.contains_key(&drawn));
            assert!(other.state.public_objects.iter().all(|o| o.id != drawn));
            assert_eq!(g.view(a).state.library_sizes[a.index()], 0);
        } else {
            assert_eq!(sources.is_empty(), window.payment == Payment::Unavailable);
            g.act(pay(None));
            assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
        }
        assert!(g.view(a).resolving.is_none());
        trace["after_payment"] = projection(&g, a);
    }

    if let Some(target) = target {
        let before = g.view(a);
        g.pair();
        let after = g.view(a);
        assert!(after.stack.is_empty());
        assert!(
            after
                .state
                .public_objects
                .iter()
                .all(|o| o.zone != Graveyard || o.owner != target)
        );
        for card in before
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Graveyard)
        {
            if card.owner == target {
                assert_ne!(find(&g, a, target, Exile, &card.card), card.id);
            } else {
                assert_eq!(find(&g, a, card.owner, Graveyard, &card.card), card.id);
            }
        }
    }
    trace["final"] = projection(&g, a);
    replay(&g, &rejected);
    write(
        "SPELLBOMB_PROJECTIONS",
        &format!("{}-{a:?}", window.name),
        &serde_json::to_vec(&trace).unwrap(),
    );
    trace
}

#[test]
fn both_seat_native_windows_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("SPELLBOMB_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/nihil-spellbomb/windows.json"
    ))
    .unwrap();
    for window in &windows {
        let [one, two] = SEATS.map(|seat| native_window(&defs, window, seat));
        assert_eq!(one, two, "{}", window.name);
    }
}

#[test]
fn cast_cost_and_off_turn_bot_activation_and_payment() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for countered in [false, true] {
            let name = if countered {
                "spell-countered"
            } else {
                "cast-and-bot-pay"
            };
            let mut objects = vec![
                object(CARD, a, Hand),
                object("Island", a, Battlefield),
                object("Swamp", a, Battlefield),
                object("Forest", a, Library),
                object("Mountain", b, Library),
                object("Ponder", b, Graveyard),
            ];
            if countered {
                objects.extend([
                    object("Counterspell", b, Hand),
                    object("Island", b, Battlefield),
                    object("Island", b, Battlefield),
                ]);
            }
            let mut g = fixture(&defs, a, name, file!(), objects);
            let hand = find(&g, a, a, Hand, CARD);
            let c = &g.view(a).characteristics[&hand];
            assert_eq!(c.types, [CardType::Artifact].into());
            assert!(c.colors.is_empty() && c.subtypes.is_empty());
            assert_eq!(g.view(a).mana_values[&hand], 1);
            assert!(!g.view(b).characteristics.contains_key(&hand));
            let Prompt::SpellCast(prompt) =
                g.0.query(g.0.revision, a, Query::SpellCast(hand)).unwrap()
            else {
                panic!("missing Spellbomb cast prompt");
            };
            assert_eq!(
                prompt.cost,
                ManaCost {
                    generic: 1,
                    ..Default::default()
                }
            );
            let cast_spell = Action::CastSpell {
                spell: hand,
                payment: BLUE,
            };
            g.reject(a, g.0.revision, cast_spell.clone());
            g.reject(a, g.0.revision, activate(hand, b));
            g.act(tap(find(&g, a, a, Battlefield, "Island"), Mana::Blue));
            g.act(cast_spell);
            let spell = g.top(a);
            assert_ne!(hand, spell);
            g.reject(a, g.0.revision, activate(spell, b));
            if countered {
                g.pass();
                let answer = find(&g, b, b, Hand, "Counterspell");
                for land in g
                    .view(b)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.owner == b && o.card == "Island")
                {
                    g.act(tap(land.id, Mana::Blue));
                }
                g.act(cast_targeted(answer, spell, [0, 2, 0, 0, 0, 0]));
                g.pair();
                assert!(g.view(a).stack.is_empty() && g.view(a).resolving.is_none());
                assert_ne!(find(&g, a, a, Graveyard, CARD), spell);
            } else {
                g.pair();
                let source = find(&g, a, a, Battlefield, CARD);
                let swamp = find(&g, a, a, Battlefield, "Swamp");
                assert_ne!(source, spell);
                // Newly entered noncreature artifacts may use a tap cost.
                assert!(
                    g.game()
                        .priority_prompt(a)
                        .unwrap()
                        .artifact_ability_sources
                        .contains(&source)
                );
                // Pass through combat and end the turn without touching the artifact.
                while g.view(a).turn.as_ref().unwrap().number == 1 {
                    let actor = g.game().decision_actor().unwrap();
                    match g.0.observe(actor).unwrap().prompt {
                        Some(Prompt::Priority(_)) => g.pass(),
                        Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                            g.act(Action::DeclareAttackers { attackers: vec![] });
                        }
                        prompt => panic!("unexpected turn prompt {prompt:?}"),
                    }
                }
                while g.game().decision_actor() != Some(a) {
                    g.pass();
                }
                assert_eq!(g.view(a).turn.unwrap().active, b);
                g.bot(&activate(source, b));
                let trigger = draw_trigger(&g, a, source);
                g.pair();
                payment_prompt(&g, a, trigger, [0; 6]);
                g.bot(&funding(pay(Some(BLACK)), swamp, Mana::Black));
                assert!(
                    g.view(b)
                        .state
                        .own_hand
                        .iter()
                        .all(|card| card.card != "Forest")
                );
                find(&g, a, a, Hand, "Forest");
                g.pair();
                find(&g, a, b, Exile, "Ponder");
            }
            replay(&g, &[]);
        }
    }
}

#[test]
fn stifle_counters_either_ability_independently() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for counter_draw in [true, false] {
            let name = if counter_draw {
                "stifle-draw"
            } else {
                "stifle-exile"
            };
            let mut g = fixture(
                &defs,
                a,
                name,
                file!(),
                vec![
                    object(CARD, a, Battlefield),
                    object("Swamp", a, Battlefield),
                    object("Forest", a, Library),
                    object("Island", b, Battlefield),
                    object("Stifle", b, Hand),
                    object("Ponder", b, Graveyard),
                ],
            );
            let source = find(&g, a, a, Battlefield, CARD);
            g.act(activate(source, b));
            let [exile, trigger] = stack_entry_ids(&g, a).try_into().unwrap();
            assert_eq!(draw_trigger(&g, a, source), trigger);
            g.pass();
            let answer = find(&g, b, b, Hand, "Stifle");
            let island = find(&g, b, b, Battlefield, "Island");
            g.act(tap(island, Mana::Blue));
            g.act(cast_targeted(
                answer,
                if counter_draw { trigger } else { exile },
                BLUE,
            ));
            g.pair();
            assert_eq!(
                stack_entry_ids(&g, a),
                [if counter_draw { exile } else { trigger }]
            );
            g.pair();
            if counter_draw {
                assert!(g.view(a).resolving.is_none());
                // The activated ability reads the live graveyard after the response.
                find(&g, a, b, Exile, "Stifle");
                find(&g, a, b, Exile, "Ponder");
                assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
            } else {
                let swamp = find(&g, a, a, Battlefield, "Swamp");
                payment_prompt(&g, a, trigger, [0; 6]);
                g.act(Action::Resolve {
                    choice: ResolutionChoice::TapMana {
                        source: swamp,
                        mana: Mana::Black,
                    },
                });
                payment_prompt(&g, a, trigger, BLACK);
                g.act(pay(Some(BLACK)));
                find(&g, a, a, Hand, "Forest");
                find(&g, a, b, Graveyard, "Stifle");
                find(&g, a, b, Graveyard, "Ponder");
            }
            assert!(g.view(a).stack.is_empty());
            find(&g, a, a, Graveyard, CARD);
            replay(&g, &[]);
        }
    }
}

#[test]
fn source_can_leave_graveyard_before_payment_and_target_can_gain_hexproof() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "source-exiled-target-hexproof",
            file!(),
            vec![
                object(CARD, a, Battlefield),
                object("Tormod's Crypt", a, Battlefield),
                object("Lotus Petal", a, Battlefield),
                object("Forest", a, Library),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object("Lazotep Plating", b, Hand),
                object("Ponder", b, Graveyard),
            ],
        );
        let source = find(&g, a, a, Battlefield, CARD);
        let crypt = find(&g, a, a, Battlefield, "Tormod's Crypt");
        let petal = find(&g, a, a, Battlefield, "Lotus Petal");
        let ponder = find(&g, a, b, Graveyard, "Ponder");
        g.act(activate(source, b));
        let trigger = draw_trigger(&g, a, source);
        let grave = find(&g, a, a, Graveyard, CARD);
        g.act(activate(crypt, a));
        g.pair();
        assert_ne!(find(&g, a, a, Exile, CARD), grave);
        assert_eq!(draw_trigger(&g, a, source), trigger);
        g.pass();
        for island in g
            .view(b)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == b && o.card == "Island" && o.zone == Battlefield)
        {
            g.act(tap(island.id, Mana::Blue));
        }
        let plating = find(&g, b, b, Hand, "Lazotep Plating");
        g.act(Action::CastSpell {
            spell: plating,
            payment: [0, 2, 0, 0, 0, 0],
        });
        g.pair();
        assert!(g.view(a).targeting_restrictions.contains(&TargetingGrant {
            target: Target::Player(b),
            restriction: TargetingRestriction::Hexproof,
        }));
        g.pair();
        payment_prompt(&g, a, trigger, [0; 6]);
        g.act(funding(pay(Some(BLACK)), petal, Mana::Black));
        find(&g, a, a, Hand, "Forest");
        find(&g, a, a, Graveyard, "Lotus Petal");
        g.pair();
        assert!(g.view(a).stack.is_empty());
        assert_eq!(find(&g, a, b, Graveyard, "Ponder"), ponder);
        replay(&g, &[]);
    }
}

#[test]
fn last_controller_pays_when_the_owned_card_is_destroyed_under_null_rod() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = vec![
            object(CARD, b, Battlefield),
            object("Null Rod", b, Battlefield),
            object("Invoke the Winds", a, Hand),
            object("Swamp", a, Battlefield),
            object("Forest", a, Library),
            object("Mountain", b, Library),
            object("Disenchant", b, Hand),
            object("Plains", b, Battlefield),
            object("Plains", b, Battlefield),
        ];
        objects.extend((0..5).map(|_| object("Island", a, Battlefield)));
        let mut g = fixture(&defs, a, "last-controller-under-null-rod", file!(), objects);
        let source = find(&g, a, b, Battlefield, CARD);
        for island in g
            .view(a)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == a && o.card == "Island")
        {
            g.act(tap(island.id, Mana::Blue));
        }
        let invoke = find(&g, a, a, Hand, "Invoke the Winds");
        g.act(cast_targeted(invoke, source, [0, 5, 0, 0, 0, 0]));
        g.pair();
        let view = g.view(a);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == source && o.controller == a && o.owner == b)
        );
        assert!(
            g.game()
                .priority_prompt(a)
                .unwrap()
                .artifact_ability_sources
                .is_empty()
        );
        let blocked = reject(&mut g, a, activate(source, b));
        g.pass();
        for land in g
            .view(b)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == b && o.card == "Plains")
        {
            g.act(tap(land.id, Mana::White));
        }
        let spell = find(&g, b, b, Hand, "Disenchant");
        g.act(cast_targeted(spell, source, WHITE_TWO));
        g.pair();
        assert_ne!(find(&g, a, b, Graveyard, CARD), source);
        let trigger = draw_trigger(&g, a, source);
        g.pair();
        payment_prompt(&g, a, trigger, [0; 6]);
        let swamp = find(&g, a, a, Battlefield, "Swamp");
        g.act(funding(pay(Some(BLACK)), swamp, Mana::Black));
        find(&g, a, a, Hand, "Forest");
        assert_eq!(g.view(b).state.library_sizes[b.index()], 1);
        replay(&g, &[blocked]);
    }
}

#[test]
fn simultaneous_destruction_stacks_each_trigger_in_apnap_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "simultaneous-meltdown",
            file!(),
            vec![
                object(CARD, a, Battlefield),
                object(CARD, b, Battlefield),
                object("Meltdown", a, Hand),
                object("Mountain", a, Battlefield),
                object("Island", a, Battlefield),
                object("Swamp", a, Battlefield),
                object("Forest", a, Library),
                object("Mountain", b, Library),
            ],
        );
        let first = find(&g, a, a, Battlefield, CARD);
        let second = find(&g, a, b, Battlefield, CARD);
        g.act(tap(find(&g, a, a, Battlefield, "Mountain"), Mana::Red));
        g.act(tap(find(&g, a, a, Battlefield, "Island"), Mana::Blue));
        g.act(Action::CastSpellWithX {
            spell: find(&g, a, a, Hand, "Meltdown"),
            x: 1,
            payment: [0, 1, 0, 1, 0, 0],
        });
        g.pair();
        assert_ne!(find(&g, a, a, Graveyard, CARD), first);
        assert_ne!(find(&g, a, b, Graveyard, CARD), second);
        assert_eq!(g.view(a).stack.len(), 2);
        let nonactive = draw_trigger(&g, b, second);
        g.pair();
        payment_prompt(&g, b, nonactive, [0; 6]);
        g.bot(&pay(None));
        let active = draw_trigger(&g, a, first);
        g.pair();
        payment_prompt(&g, a, active, [0; 6]);
        g.act(funding(
            pay(Some(BLACK)),
            find(&g, a, a, Battlefield, "Swamp"),
            Mana::Black,
        ));
        assert!(g.view(a).stack.is_empty());
        find(&g, a, a, Hand, "Forest");
        assert!(g.view(b).state.own_hand.is_empty());
        replay(&g, &[]);
    }
}

#[test]
fn paid_draw_uses_shared_replacement_and_empty_library_rules() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for replaced in [false, true] {
            let name = if replaced {
                "draw-replaced"
            } else {
                "paid-empty-library"
            };
            let mut objects = vec![
                object(CARD, a, Battlefield),
                object("Swamp", a, Battlefield),
                object("Mountain", b, Library),
                object("Ponder", b, Graveyard),
            ];
            if replaced {
                objects.extend([
                    object("Forest", a, Library),
                    object("Notion Thief", b, Battlefield),
                ]);
            }
            let mut g = fixture(&defs, a, name, file!(), objects);
            let source = find(&g, a, a, Battlefield, CARD);
            g.act(activate(source, b));
            let trigger = draw_trigger(&g, a, source);
            g.pair();
            payment_prompt(&g, a, trigger, [0; 6]);
            let swamp = find(&g, a, a, Battlefield, "Swamp");
            g.act(funding(pay(Some(BLACK)), swamp, Mana::Black));
            if replaced {
                assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
                assert_eq!(g.view(b).state.library_sizes[b.index()], 0);
                find(&g, b, b, Hand, "Mountain");
                assert!(g.view(a).state.own_hand.is_empty());
                g.pair();
                find(&g, a, b, Exile, "Ponder");
            } else {
                assert_eq!(g.view(a).progress, Progress::Winner(b));
                find(&g, a, b, Graveyard, "Ponder");
            }
            replay(&g, &[]);
        }
    }
}
