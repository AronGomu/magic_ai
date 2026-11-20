//! Replay the two-Bauble draw-loss regression with the losing controller in either seat.
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::PathBuf};

const BAUBLE: &str = "Mishra's Bauble";
const SEATS: [Player; 2] = [Player::One, Player::Two];

struct Script<'a> {
    game: Game<'a>,
    decisions: Vec<Decision>,
    observations: Vec<[View; 2]>,
    points: BTreeMap<&'static str, Value>,
    checkpoints: BTreeMap<&'static str, usize>,
}

impl Script<'_> {
    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
        self.observations.push(SEATS.map(|p| self.game.observe(p)));
    }

    fn point(&mut self, key: &'static str) {
        let views = self.observations.last().unwrap();
        let view = &views[0];
        assert_eq!(view.turn, views[1].turn);
        assert_eq!(view.stack, views[1].stack);
        assert_eq!(view.progress, views[1].progress);
        assert_eq!(view.delayed_triggers, views[1].delayed_triggers);
        let turn = view.turn.as_ref().unwrap();
        let progress = match view.progress {
            Progress::Active => "Active".to_owned(),
            Progress::Winner(player) => format!("Winner:{player:?}"),
            _ => panic!("unexpected progress: {:?}", view.progress),
        };
        // Inspector projection, separate from the two masked replay views.
        let snapshot = serde_json::to_value(self.game.snapshot()).unwrap();
        let players = SEATS.map(|p| {
            let state = &views[p.index()].state;
            let library: Vec<_> = snapshot["turn"]["libraries"][p.index()]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| &snapshot["state"]["objects"][id.to_string()]["card"])
                .collect();
            let names = |zone| {
                let mut cards: Vec<_> = state
                    .public_objects
                    .iter()
                    .filter(|o| o.owner == p && o.zone == zone)
                    .map(|o| &o.card)
                    .collect();
                cards.sort();
                cards
            };
            let mut hand: Vec<_> = state.own_hand.iter().map(|o| &o.card).collect();
            hand.sort();
            let mut battlefield: Vec<_> = state
                .public_objects
                .iter()
                .filter(|o| o.controller == p && o.zone == Zone::Battlefield)
                .map(|o| format!("{}|{}", o.card, o.tapped))
                .collect();
            battlefield.sort();
            json!({
                "life": state.life[p.index()], "hand": hand, "library": library,
                "battlefield": battlefield, "graveyard": names(Zone::Graveyard), "exile": names(Zone::Exile),
            })
        });
        let stack: Vec<_> = view
            .stack
            .iter()
            .map(|spell| match &spell.kind {
                SpellKind::TargetedAbility {
                    source,
                    source_card,
                    target: Target::Player(target),
                    effect: Effect::LookAndDelayedDraw { look: 1, draw: 1 },
                } => {
                    assert_eq!(source_card, BAUBLE);
                    json!({"source": source, "kind": "look", "controller": spell.controller, "target": target})
                }
                SpellKind::TriggeredAbility {
                    source,
                    source_card,
                    instructions,
                } => {
                    assert_eq!(source_card, BAUBLE);
                    assert_eq!(instructions, &[Instruction::Draw { count: 1 }]);
                    json!({"source": source, "kind": "draw", "controller": spell.controller})
                }
                other => panic!("unexpected stack entry: {other:?}"),
            })
            .collect();
        let mut point = json!({
            "turn": turn.number, "active": turn.active, "step": turn.step, "progress": progress,
            "players": {"One": players[0], "Two": players[1]}, "stack": stack,
        });
        if turn.step == Step::Upkeep {
            // These checkpoints are in the first upkeep reached after entering turn two.
            assert_eq!(turn.number, 2);
            assert_eq!(turn.schedule, TurnSchedule::default());
            assert_eq!(turn.draws_this_draw_step, [0, 0]);
            point["upkeep"] = json!(1);
        }
        assert!(self.points.insert(key, point).is_none());
        self.checkpoints.insert(key, self.decisions.len());
    }
}

#[test]
fn terminal_bauble_draw_loss_replays_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut setup: Setup = serde_json::from_str(include_str!(
            "../../../fixtures/card18-m08/terminal-draw-loss.json"
        ))
        .unwrap();
        if caster != setup.active {
            setup.active = caster;
            setup.life.swap(0, 1);
            for object in &mut setup.objects {
                object.owner = object.owner.opponent();
            }
        }
        let game = Game::with_turns(&defs, &setup).unwrap();
        let mut script = Script {
            observations: vec![SEATS.map(|p| game.observe(p))],
            game,
            decisions: vec![],
            points: BTreeMap::new(),
            checkpoints: BTreeMap::new(),
        };
        script.point("initial");

        for (source, activation, resolved) in [
            (1, "activation_1", "look_resolved_1"),
            (2, "activation_2", "look_resolved_2"),
        ] {
            assert_eq!(script.game.decision_actor(), Some(caster));
            script.act(Action::ActivateArtifact {
                source: ObjectId(source),
                target: opponent,
            });
            script.point(activation);
            script.act(Action::Pass);
            script.act(Action::Pass);
            assert_eq!(script.game.resolution_prompt(caster), Ok(None));
            let view = script.game.observe(caster);
            assert_eq!(view.delayed_triggers.len() as u64, source);
            for (i, trigger) in view.delayed_triggers.iter().enumerate() {
                assert_eq!(trigger.source.0 as usize, i + 1);
                assert_eq!(trigger.controller, caster);
                assert_eq!(trigger.source_card, BAUBLE);
                assert_eq!(trigger.created_turn, 1);
                assert_eq!(trigger.instructions, [Instruction::Draw { count: 1 }]);
            }
            script.point(resolved);
        }

        for _ in 0..60 {
            let turn = script.game.observe(caster).turn.unwrap();
            if turn.number == 2 && turn.step == Step::Upkeep {
                break;
            }
            let actor = script.game.decision_actor().unwrap();
            let action = match script.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(prompt)) => {
                    assert!(prompt.required.is_empty());
                    Action::DeclareAttackers { attackers: vec![] }
                }
                None => Action::Pass,
                other => panic!("unexpected turn prompt: {other:?}"),
            };
            script.act(action);
        }
        let view = script.game.observe(caster);
        let turn = view.turn.unwrap();
        assert_eq!(
            (turn.number, turn.active, turn.step),
            (2, opponent, Step::Upkeep)
        );
        assert!(view.delayed_triggers.is_empty());
        assert!(view.stack.is_empty());
        assert_eq!(script.game.trigger_prompt(opponent), Err(Error::Priority));
        let prompt = script.game.trigger_prompt(caster).unwrap().unwrap();
        let offered: Vec<_> = prompt
            .abilities
            .iter()
            .map(|ability| {
                assert_eq!(ability.controller, caster);
                let SpellKind::TriggeredAbility { source, .. } = ability.kind else {
                    panic!("expected a Bauble draw trigger");
                };
                source.0
            })
            .collect();
        assert_eq!(offered, [1, 2]);
        script.act(Action::OrderTriggers {
            abilities: prompt
                .abilities
                .iter()
                .map(|ability| ability.object)
                .collect(),
        });
        script.point("upkeep_ordered");

        let mut upkeep_passes = vec![];
        for (source, checkpoint) in [(2, "after_first_draw"), (1, "terminal")] {
            for expected_actor in [opponent, caster] {
                let actor = script.game.decision_actor().unwrap();
                assert_eq!(actor, expected_actor);
                let view = script.game.observe(actor);
                assert_eq!(view.progress, Progress::Active);
                assert_eq!(view.stack.len() as u64, source);
                assert!(matches!(&view.stack.last().unwrap().kind,
                    SpellKind::TriggeredAbility { source: id, .. } if *id == ObjectId(source)));
                upkeep_passes.push(json!({"actor": actor, "top": source}));
                script.act(Action::Pass);
            }
            script.point(checkpoint);
        }
        assert_eq!(script.game.decision_actor(), None);
        let mut hand = [0, 0];
        hand[caster.index()] = 1;
        let mut library = [0, 0];
        library[caster.index()] = 1;
        let assertions = [
            ("upkeep_ordered", 2, Progress::Active, [0, 0], library),
            ("after_first_draw", 1, Progress::Active, hand, [0, 0]),
            ("terminal", 0, Progress::Winner(opponent), hand, [0, 0]),
        ]
        .into_iter()
        .map(
            |(key, stack_size, progress, hand_sizes, library_sizes)| Expected {
                checkpoint: script.checkpoints[key],
                life: [20, 20],
                stack_size,
                progress,
                step: Some(Step::Upkeep),
                creatures: None,
                hand_sizes: Some(hand_sizes),
                library_sizes: Some(library_sizes),
            },
        )
        .collect();
        assert_eq!(script.game.observe(caster).state.own_hand[0].card, "Island");
        assert!(script.game.observe(opponent).state.own_hand.is_empty());
        let snapshot = script.game.snapshot().clone();
        assert_eq!(
            script.game.act(opponent, &Action::Pass),
            Err(Error::Finished)
        );
        assert_eq!(script.game.snapshot(), &snapshot);

        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("card18-terminal-draw-loss-{caster:?}"),
            source: Source {
                engine: "project".into(),
                revision: "card18-terminal-draw-loss-v1".into(),
                file: "crates/mtg-runner/tests/bauble_draw_loss.rs".into(),
                method: "both-seat replay of the existing two Bauble activation regression".into(),
                license: "project-original".into(),
            },
            setup: Some(setup),
            opening: None,
            decisions: script.decisions,
            random_outcomes: vec![],
            assertions,
        };
        let recording = rules::execute(&case, &defs).unwrap();
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        let decoded: rules::Recording = serde_json::from_slice(&bytes).unwrap();
        rules::verify(&decoded, &defs).unwrap();
        for (point, observed) in decoded.checkpoints.iter().zip(&script.observations) {
            assert_eq!(&point.observations, observed);
        }
        assert_eq!(decoded.checkpoints.len(), script.observations.len());
        assert!(
            decoded
                .checkpoints
                .last()
                .unwrap()
                .priority_prompt
                .is_none()
        );

        if let Some(dir) = std::env::var_os("MTG_BAUBLE_DRAW_LOSS_EVIDENCE") {
            let dir = PathBuf::from(dir);
            let pending: BTreeMap<_, Vec<_>> = script
                .checkpoints
                .iter()
                .map(|(&key, &index)| {
                    let triggers = &decoded.checkpoints[index].observations[0].delayed_triggers;
                    (key, triggers.iter().map(|t| t.source).collect())
                })
                .collect();
            let at_loss = serde_json::to_value(&snapshot).unwrap();
            let trace = json!({
                "caster": caster, "points": script.points, "upkeep_passes": upkeep_passes,
                "ordering": {"actor": prompt.actor, "offered": offered},
                "diagnostics": {
                    "pending": pending, "checkpoint_indices": script.checkpoints,
                    "loss_draw_flags": at_loss["failed_draw"],
                },
            });
            fs::write(dir.join(format!("{caster:?}.replay.json")), bytes).unwrap();
            fs::write(
                dir.join(format!("{caster:?}.json")),
                serde_json::to_vec_pretty(&trace).unwrap(),
            )
            .unwrap();
        }
        println!(
            "{caster:?}: {} decisions, both views verified",
            case.decisions.len()
        );
    }
}
