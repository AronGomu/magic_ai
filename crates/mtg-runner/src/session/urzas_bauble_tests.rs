//! Printed artifact through Session with private decisions and strict replay.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};

const BAUBLE: &str = "Urza's Bauble";
const WINDOWS: &str = "fixtures/urzas-bauble/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ACK: Action = Action::Resolve {
    choice: ResolutionChoice::AcknowledgeLook,
};
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum Role {
    Activator,
    Opponent,
}

impl Role {
    fn player(self, activator: Player) -> Player {
        match self {
            Self::Activator => activator,
            Self::Opponent => activator.opponent(),
        }
    }
}

#[derive(Deserialize)]
struct Window {
    name: String,
    target: Role,
    #[serde(default)]
    empty_opponent: bool,
    #[serde(default)]
    outcomes: Vec<u64>,
}

#[derive(Deserialize)]
struct Spec {
    activator_hand: Vec<String>,
    opponent_hand: Vec<String>,
    upkeep_draw: String,
    opponent_draw: String,
    windows: Vec<Window>,
}

fn case(
    name: String,
    active: Player,
    objects: Vec<SetupObject>,
    outcomes: Vec<u64>,
) -> rules::Case {
    rules::Case {
        schema: 5,
        flow: rules::Flow::Turns,
        source: rules::Source {
            engine: "project-original".into(),
            revision: "Urza's Bauble v1".into(),
            file: WINDOWS.into(),
            method: name.clone(),
            license: "project".into(),
        },
        name,
        setup: Some(Setup {
            active,
            life: [20; 2],
            objects,
        }),
        opening: None,
        random_outcomes: outcomes,
        decisions: vec![],
        assertions: vec![],
    }
}

fn public(view: &View, card: &str, owner: Player, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == card && o.owner == owner && o.zone == zone)
        .unwrap_or_else(|| panic!("missing public {card} in {zone:?}"))
        .id
}

fn save(dir: &str, name: &str, data: &[u8]) {
    if let Some(path) = std::env::var_os(dir) {
        std::fs::write(
            std::path::PathBuf::from(path).join(format!("{name}.json")),
            data,
        )
        .unwrap();
    }
}

fn verify(g: &Fixture<'_>, expected: &[u64]) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    assert_eq!(active.game.recorded_random_outcomes(), expected);
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    let round_trip = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&round_trip, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), round_trip);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    save("URZAS_BAUBLE_RECORDINGS", &record.case.name, &bytes);
    record
}

fn activate(source: Id, target: Player) -> Action {
    Action::ActivateArtifact { source, target }
}

fn look(g: &Fixture<'_>, viewer: Player, target: Player, card: Id) -> PublicObject {
    let target_hand = g.view(target).state.own_hand;
    let expected = target_hand.iter().find(|entry| entry.id == card).unwrap();
    let own_frame = g.0.observe(viewer).unwrap();
    assert_eq!(
        own_frame.prompt,
        Some(Prompt::Resolution(ResolutionPrompt::LookAtRandomHandCard {
            actor: viewer,
            player: target,
            card: expected.clone(),
        }))
    );
    assert!(g.0.observe(viewer.opponent()).unwrap().prompt.is_none());
    assert_eq!(
        g.game().resolution_prompt(viewer.opponent()),
        Err(Error::Priority)
    );
    let view = own_frame.game.unwrap();
    assert!(view.revealed_cards.is_empty());
    assert!(view.revealed_hand.is_empty());
    if target != viewer {
        for o in target_hand.iter() {
            assert!(!view.characteristics.contains_key(&o.id));
            assert!(!view.mana_values.contains_key(&o.id));
            assert!(
                !view
                    .state
                    .public_objects
                    .iter()
                    .any(|public| public.id == o.id)
            );
        }
    }
    expected.clone()
}

fn reach_upkeep(g: &mut Fixture<'_>, turn: u32) -> View {
    for _ in 0..30 {
        let [view, other] = SEATS.map(|p| g.view(p));
        let t = view.turn.as_ref().unwrap();
        assert_eq!(other.turn.as_ref(), Some(t));
        if t.number == turn && t.step == Step::Upkeep {
            return view;
        }
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            unexpected => panic!("unexpected decision before upkeep: {unexpected:?}"),
        }
    }
    panic!("upkeep {turn} did not start");
}

fn draw_trigger(view: &View, controller: Player, source: Id) -> Id {
    let [draw] = view.stack.as_slice() else {
        panic!("expected the delayed trigger alone on the stack")
    };
    assert!(view.delayed_triggers.is_empty());
    assert_eq!(draw.controller, controller);
    assert_eq!(
        draw.kind,
        SpellKind::TriggeredAbility {
            source,
            source_card: BAUBLE.into(),
            instructions: vec![Instruction::Draw { count: 1 }],
        }
    );
    draw.object
}

fn native_window(defs: &Definitions, spec: &Spec, window: &Window, a: Player) -> Value {
    let b = a.opponent();
    let target = window.target.player(a);
    let name = format!("{}-{a:?}", window.name);
    let hands = [
        spec.activator_hand.as_slice(),
        if window.empty_opponent {
            &[]
        } else {
            spec.opponent_hand.as_slice()
        },
    ];
    let mut objects = vec![
        object(BAUBLE, a, Hand),
        object(&spec.upkeep_draw, a, Library),
        object(&spec.opponent_draw, b, Library),
    ];
    for (i, p) in [a, b].into_iter().enumerate() {
        objects.extend(hands[i].iter().map(|card| object(card, p, Hand)));
    }
    let mut g = Fixture::from_case(
        defs,
        case(name.clone(), a, objects, window.outcomes.clone()),
    );
    let hand_id = Id(1);
    let initial = g.view(a);
    assert_eq!(
        initial.characteristics[&hand_id].types,
        [CardType::Artifact].into()
    );
    assert!(initial.characteristics[&hand_id].colors.is_empty());
    assert_eq!(initial.mana_values[&hand_id], 0);
    assert!(!g.view(b).characteristics.contains_key(&hand_id));
    g.reject(a, g.0.revision, activate(hand_id, b));
    let Prompt::SpellCast(cast) =
        g.0.query(g.0.revision, a, Query::SpellCast(hand_id))
            .unwrap()
    else {
        panic!("expected artifact cast prompt");
    };
    assert!(cast.cost.is_zero());
    g.act(Action::CastSpell {
        spell: hand_id,
        payment: [0; 6],
    });
    let on_stack = public(&g.view(a), BAUBLE, a, Stack);
    assert_ne!(on_stack, hand_id);
    g.pair();
    let source = public(&g.view(a), BAUBLE, a, Battlefield);
    assert_ne!(source, on_stack);
    let query = Query::ArtifactActivation(source);
    assert!(g.0.query(g.0.revision, b, query.clone()).is_err());
    assert!(g.0.query(g.0.revision - 1, a, query.clone()).is_err());
    let Prompt::ArtifactActivation(activation) = g.0.query(g.0.revision, a, query).unwrap() else {
        panic!("expected artifact activation prompt");
    };
    assert_eq!(activation.source, source);
    assert_eq!(activation.targets, SEATS);
    let hand_ids = [a, b].map(|p| g.view(p).state.own_hand);
    let sizes = |v: &View| [a, b].map(|p| v.state.hand_sizes[p.index()]);
    let before = sizes(&g.view(a));
    g.act(activate(source, target));
    let activation = g.view(a);
    assert_eq!(activation.stack, g.view(b).stack);
    let [ability] = activation.stack.as_slice() else {
        panic!("expected one activation");
    };
    assert_eq!(ability.controller, a);
    assert_eq!(
        ability.kind,
        SpellKind::TargetedAbility {
            source,
            source_card: BAUBLE.into(),
            target: Target::Player(target),
            effect: Effect::LookAtRandomHandCardAndDelayedDraw { draw: 1 },
        }
    );
    let paid = public(&activation, BAUBLE, a, Graveyard);
    assert_ne!(paid, source);
    assert_ne!(paid, ability.object);
    assert_eq!(activation.mana[a.index()], [0; 6]);
    assert!(activation.delayed_triggers.is_empty());
    assert!(g.game().recorded_random_outcomes().is_empty());
    g.reject(a, g.0.revision, activate(source, target));
    g.pair();

    let selected_index = window.outcomes.first().copied().unwrap_or(0) as usize;
    let chosen = hand_ids[usize::from(target != a)].get(selected_index);
    let look_checkpoint = g.0.game.as_ref().unwrap().log.len();
    let mut delivered = vec![];
    if let Some(expected) = chosen {
        let card = look(&g, a, target, expected.id);
        if target != a {
            let game = serde_json::to_string(&g.view(a)).unwrap();
            assert!(!game.contains(&format!("\"{}\"", card.card)));
        }
        delivered.push(card.card.clone());
        assert_eq!(g.view(a).stack, activation.stack);
        assert!(g.view(a).delayed_triggers.is_empty());
        g.reject(a, g.0.revision - 1, ACK);
        g.reject(b, g.0.revision, ACK);
        g.reject(a, g.0.revision, Action::Pass);
        g.reject(
            a,
            g.0.revision,
            Action::Resolve {
                choice: ResolutionChoice::Shuffle { shuffle: true },
            },
        );
        if target == b {
            g.bot(&ACK);
        } else {
            g.act(ACK);
        }
    }
    assert_eq!([a, b].map(|p| g.view(p).state.own_hand), hand_ids);
    let resolved = g.view(a);
    assert!(resolved.stack.is_empty() && resolved.resolving.is_none());
    let [delayed] = resolved.delayed_triggers.as_slice() else {
        panic!("expected one delayed trigger");
    };
    assert_eq!(delayed.source, source);
    assert_eq!(delayed.source_card, BAUBLE);
    assert_eq!(delayed.controller, a);
    assert_eq!(delayed.created_turn, 1);
    assert_eq!(delayed.instructions, [Instruction::Draw { count: 1 }]);
    assert_eq!(resolved.state.library_sizes, [1; 2]);
    let upkeep = reach_upkeep(&mut g, 2);
    assert_eq!(upkeep.turn.as_ref().unwrap().active, b);
    assert_ne!(draw_trigger(&upkeep, a, source), ability.object);
    assert_eq!(sizes(&upkeep), before);
    g.pair();
    let drawn = g.view(a);
    assert!(drawn.stack.is_empty() && drawn.delayed_triggers.is_empty());
    assert_eq!(drawn.turn, upkeep.turn);
    let card = drawn
        .state
        .own_hand
        .iter()
        .find(|c| c.card == spec.upkeep_draw)
        .unwrap();
    assert_ne!(card.id, Id(2));
    assert!(!g.view(b).characteristics.contains_key(&card.id));
    assert_eq!(sizes(&drawn), [before[0] + 1, before[1]]);
    assert_eq!(drawn.state.library_sizes[a.index()], 0);
    assert_eq!(drawn.state.library_sizes[b.index()], 1);
    let later = reach_upkeep(&mut g, 3);
    assert!(later.stack.is_empty() && later.delayed_triggers.is_empty());

    let mut record = verify(&g, &window.outcomes);
    assert_eq!(
        record.checkpoints[look_checkpoint]
            .resolution_prompt
            .is_some(),
        chosen.is_some()
    );
    for cp in &record.checkpoints {
        for (viewer, view) in SEATS.into_iter().zip(&cp.observations) {
            assert!(view.revealed_cards.is_empty() && view.revealed_hand.is_empty());
            for hidden in &hand_ids[usize::from(viewer == a)] {
                assert!(!view.characteristics.contains_key(&hidden.id));
                assert!(
                    !view
                        .state
                        .public_objects
                        .iter()
                        .any(|entry| entry.id == hidden.id)
                );
            }
        }
    }
    if window.name == "opponent" {
        let saved = record.case.random_outcomes[0];
        record.case.random_outcomes[0] = 0;
        assert!(rules::verify(&record, defs).is_err());
        record.case.random_outcomes[0] = saved;
        record.checkpoints[look_checkpoint].resolution_prompt = None;
        assert!(rules::verify(&record, defs).is_err());
    }

    let trace = json!({
        "legal_targets": [Role::Activator, Role::Opponent],
        "activation": {"target": window.target, "source_zone": "Graveyard", "mana_paid": 0,
            "hand_sizes": sizes(&activation)},
        "after_look": {"hand_sizes": sizes(&resolved)},
        "upkeep": {"turn": 2, "active": Role::Opponent, "controller": Role::Activator,
            "hand_sizes_before": sizes(&upkeep), "hand_sizes_after": sizes(&drawn), "drawn": card.card},
        "next_upkeep_stack": later.stack.len(),
        "delivery": {"Activator": delivered, "Opponent": []},
    });
    save(
        "URZAS_BAUBLE_PROJECTIONS",
        &name,
        &serde_json::to_vec_pretty(&trace).unwrap(),
    );
    trace
}

#[test]
fn printed_native_windows_and_strict_replay_for_both_seats() {
    let spec: Spec = serde_json::from_str(include_str!(
        "../../../../fixtures/urzas-bauble/windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for window in &spec.windows {
        let [one, two] = SEATS.map(|a| native_window(&defs, &spec, window, a));
        assert_eq!(one, two, "{}", window.name);
    }
}

#[test]
fn exhausted_and_out_of_range_random_tapes_leave_resolution_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for tape in [vec![], vec![2]] {
            let name = format!("invalid-tape-{a:?}-{}", tape.len());
            let mut g = Fixture::from_case(
                &defs,
                case(
                    name,
                    a,
                    vec![
                        object(BAUBLE, a, Battlefield),
                        object("Ponder", b, Hand),
                        object("Forest", b, Hand),
                    ],
                    tape,
                ),
            );
            g.act(activate(Id(1), b));
            g.pass();
            let before = g.game().snapshot().clone();
            let revision = g.0.revision;
            let err =
                g.0.submit(revision, b, Response::Game(Action::Pass))
                    .unwrap_err();
            assert!(err.contains("random-outcome tape"), "{err}");
            assert_eq!(g.0.revision, revision);
            assert_eq!(g.game().snapshot(), &before);
            assert!(g.game().recorded_random_outcomes().is_empty());
            assert!(g.view(a).delayed_triggers.is_empty());
        }
    }
}

#[test]
fn off_turn_activation_reads_the_hand_after_the_response() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for remain in [false, true] {
            let name = format!("hand-changes-{remain}-{a:?}");
            let mut objects = vec![
                object(BAUBLE, a, Battlefield),
                object("Lightning Bolt", b, Hand),
                object("Mountain", b, Battlefield),
                object("Island", a, Library),
            ];
            if remain {
                objects.push(object("Forest", b, Hand));
            }
            let mut g = Fixture::from_case(&defs, case(name, b, objects, vec![]));
            g.pass();
            g.bot(&activate(Id(1), b));
            g.pass();
            g.act(Action::TapLand {
                source: Id(3),
                mana: Mana::Red,
            });
            g.act(cast(2, Target::Player(a), RED));
            g.pair();
            assert_eq!(g.view(a).state.life[a.index()], 17);
            g.pair();
            if remain {
                assert_eq!(look(&g, a, b, Id(5)).card, "Forest");
                g.bot(&ACK);
            }
            let upkeep = reach_upkeep(&mut g, 2);
            assert_eq!(upkeep.turn.as_ref().unwrap().active, a);
            draw_trigger(&upkeep, a, Id(1));
            g.pair();
            assert_eq!(g.view(a).state.own_hand[0].card, "Island");
            verify(&g, &[]);
        }
    }
}

#[test]
fn targeting_recheck_and_stifle_are_atomic_at_their_respective_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for branch in [
            "protected-before",
            "protected-on-stack",
            "stifle-activation",
            "stifle-upkeep",
        ] {
            let plating = branch.starts_with("protected");
            let response = if plating { "Lazotep Plating" } else { "Stifle" };
            let mut g = Fixture::from_case(
                &defs,
                case(
                    format!("{branch}-{a:?}"),
                    a,
                    vec![
                        object(BAUBLE, a, Battlefield),
                        object(response, b, Hand),
                        object("Island", b, Battlefield),
                        object("Island", b, Battlefield),
                        object("Forest", b, Hand),
                        object("Swamp", b, Hand),
                        object("Mountain", a, Library),
                    ],
                    if branch == "stifle-upkeep" {
                        vec![0]
                    } else {
                        vec![]
                    },
                ),
            );
            let pay_response = |g: &mut Fixture<'_>| {
                g.act(Action::TapLand {
                    source: Id(3),
                    mana: Mana::Blue,
                });
                if plating {
                    g.act(Action::TapLand {
                        source: Id(4),
                        mana: Mana::Blue,
                    });
                    g.act(Action::CastSpell {
                        spell: Id(2),
                        payment: [0, 2, 0, 0, 0, 0],
                    });
                } else {
                    g.act(cast(2, Target::Object(g.top(b)), BLUE));
                }
                g.pair();
            };
            if branch == "protected-before" {
                g.pass();
                pay_response(&mut g);
                assert_eq!(
                    g.game()
                        .artifact_activation_prompt(a, Id(1))
                        .unwrap()
                        .targets,
                    [a]
                );
                g.reject(a, g.0.revision, activate(Id(1), b));
                assert_eq!(public(&g.view(a), BAUBLE, a, Battlefield), Id(1));
                verify(&g, &[]);
                continue;
            }

            g.act(activate(Id(1), b));
            let paid = public(&g.view(a), BAUBLE, a, Graveyard);
            if branch == "stifle-upkeep" {
                g.pair();
                look(&g, a, b, Id(2));
                g.act(ACK);
                let upkeep = reach_upkeep(&mut g, 2);
                draw_trigger(&upkeep, a, Id(1));
                assert_eq!(g.game().decision_actor(), Some(b));
            } else {
                g.pass();
            }
            pay_response(&mut g);
            if branch == "protected-on-stack" {
                g.pair();
            }
            assert!(g.view(a).resolving.is_none());
            assert!(g.view(a).stack.is_empty() && g.view(a).delayed_triggers.is_empty());
            assert_eq!(public(&g.view(a), BAUBLE, a, Graveyard), paid);
            assert!(g.view(a).state.own_hand.is_empty());
            assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
            verify(&g, if branch == "stifle-upkeep" { &[0] } else { &[] });
        }
    }
}

#[test]
fn sacrifice_and_delayed_draw_each_use_their_own_replacement_route() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = Fixture::from_case(
            &defs,
            case(
                format!("replacement-{a:?}"),
                a,
                vec![
                    object(BAUBLE, a, Battlefield),
                    object("Leyline of the Void", b, Battlefield),
                    object("Notion Thief", b, Battlefield),
                    object("Forest", a, Library),
                    object("Swamp", b, Library),
                ],
                vec![],
            ),
        );
        g.act(activate(Id(1), b));
        let sacrificed = public(&g.view(a), BAUBLE, a, Exile);
        assert_ne!(sacrificed, Id(1));
        g.pair();
        draw_trigger(&reach_upkeep(&mut g, 2), a, Id(1));
        g.pair();
        assert_eq!(g.view(b).state.own_hand[0].card, "Swamp");
        assert!(g.view(a).state.own_hand.is_empty());
        assert_eq!(g.view(a).state.library_sizes[a.index()], 1);
        assert_eq!(public(&g.view(a), BAUBLE, a, Exile), sacrificed);
        verify(&g, &[]);
    }
}

#[test]
fn stolen_source_draws_for_its_activator_in_the_extra_turn() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = vec![
            object(BAUBLE, b, Battlefield),
            object("Invoke the Winds", a, Hand),
            object("Time Walk", a, Hand),
            object("Forest", a, Library),
        ];
        objects.extend((0..7).map(|_| object("Island", a, Battlefield)));
        let mut g = Fixture::from_case(
            &defs,
            case(format!("stolen-extra-turn-{a:?}"), a, objects, vec![]),
        );
        g.reject(a, g.0.revision, activate(Id(1), b));
        for source in (5..10).map(Id) {
            g.act(Action::TapLand {
                source,
                mana: Mana::Blue,
            });
        }
        g.act(cast(2, Target::Object(Id(1)), [0, 5, 0, 0, 0, 0]));
        g.pair();
        let view = g.view(a);
        let source = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == Id(1))
            .unwrap();
        assert_eq!(
            (source.zone, source.owner, source.controller),
            (Battlefield, b, a)
        );
        g.act(activate(Id(1), b));
        assert_ne!(public(&g.view(a), BAUBLE, b, Graveyard), Id(1));
        g.pair();
        for source in [Id(10), Id(11)] {
            g.act(Action::TapLand {
                source,
                mana: Mana::Blue,
            });
        }
        g.act(Action::CastSpell {
            spell: Id(3),
            payment: [0, 2, 0, 0, 0, 0],
        });
        g.pair();
        let upkeep = reach_upkeep(&mut g, 2);
        assert_eq!(upkeep.turn.as_ref().unwrap().active, a);
        draw_trigger(&upkeep, a, Id(1));
        g.pair();
        assert_eq!(g.view(a).state.own_hand[0].card, "Forest");
        assert!(g.view(b).state.own_hand.is_empty());
        verify(&g, &[]);
    }
}

fn seeded_record(defs: &Definitions, a: Player) -> rules::Recording {
    let b = a.opponent();
    let mut replay_case = case(format!("seeded-{a:?}"), a, vec![], vec![]);
    let mut decks = [vec![], vec![]];
    decks[a.index()] = [
        BAUBLE, "Island", "Forest", "Forest", "Island", "Mountain", "Plains",
    ]
    .map(str::to_owned)
    .to_vec();
    decks[b.index()] = [
        "Island",
        "Forest",
        "Mountain",
        "Plains",
        "Swamp",
        "Ponder",
        "Brainstorm",
    ]
    .map(str::to_owned)
    .to_vec();
    replay_case.flow = rules::Flow::Opening;
    replay_case.setup = None;
    replay_case.opening = Some(OpeningSetup {
        starting_player: a,
        decks,
        random_outcomes: vec![],
    });
    let game = Game::start_seeded(defs, replay_case.opening.as_ref().unwrap(), 17).unwrap();
    let config = serde_json::from_str(include_str!(
        "../../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let mut session = Session::development(config, defs, [Control::Human; 2]).unwrap();
    session.game = Some(ActiveGame {
        log: GameLog::new(replay_case, &game).unwrap(),
        game,
        policy: GeneralistPolicy::new(defs),
    });
    let mut g = Fixture(session, vec![]);
    g.act(Action::Mulligan { take: false });
    g.act(Action::Mulligan { take: false });
    g.pair();
    let hand = g
        .view(a)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == BAUBLE)
        .unwrap()
        .id;
    g.act(Action::CastSpell {
        spell: hand,
        payment: [0; 6],
    });
    g.pair();
    let source = public(&g.view(a), BAUBLE, a, Battlefield);
    let opening_outcomes = g.game().recorded_random_outcomes().len();
    assert_eq!(opening_outcomes, 12);
    g.act(activate(source, b));
    g.pair();
    let outcomes = g.game().recorded_random_outcomes();
    assert_eq!(outcomes.len(), opening_outcomes + 1);
    let selected = g.view(b).state.own_hand[outcomes[opening_outcomes] as usize].id;
    look(&g, a, b, selected);
    g.bot(&ACK);
    draw_trigger(&reach_upkeep(&mut g, 2), a, source);
    g.pair();
    assert_eq!(g.view(a).progress, Progress::Winner(b));
    let active = g.0.game.as_ref().unwrap();
    let record = active.log.finish(&active.game, defs, true, true).unwrap();
    assert_eq!(
        record.case.opening.as_ref().unwrap().random_outcomes,
        active.game.recorded_random_outcomes()
    );
    rules::verify(&record, defs).unwrap();
    record
}

#[test]
fn seeded_opening_and_hand_look_export_a_replayable_tape_for_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let first = seeded_record(&defs, a);
        let second = seeded_record(&defs, a);
        assert_eq!(first, second);
        save(
            "URZAS_BAUBLE_RECORDINGS",
            &first.case.name,
            &serde_json::to_vec(&first).unwrap(),
        );
    }
}
