//! CARD18 delayed-draw replacements, draw prohibitions, and printed observers.
use mtg_core::{CounterKind, ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::PathBuf};

const SEATS: [Player; 2] = [Player::One, Player::Two];
const BAUBLE: &str = "Mishra's Bauble";
const BOWMASTERS: &str = "Orcish Bowmasters";
const FAMILIAR: &str = "Obstinate Familiar";

#[derive(Deserialize)]
struct Fixture {
    setup: Setup,
    cases: BTreeMap<String, Branch>,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Branch {
    objects: Vec<SetupObject>,
    empty_activator: bool,
    first_replacement: Option<String>,
    accept_skip_in_upkeep: bool,
    through_turn_three: bool,
    expect_upkeep_draw_loss: bool,
}

struct Script<'a> {
    game: Game<'a>,
    sources: Vec<ObjectId>,
    decisions: Vec<Decision>,
    observations: Vec<[View; 2]>,
    hashes: Vec<String>,
    points: BTreeMap<String, Value>,
    indices: BTreeMap<String, usize>,
    assertions: Vec<Expected>,
    replacements: Vec<Value>,
    order: Option<Value>,
    looks: Vec<Value>,
    targets: Vec<Value>,
}

impl Script<'_> {
    fn view(&self, player: Player) -> &View {
        &self.observations.last().unwrap()[player.index()]
    }

    fn turn(&self) -> &TurnView {
        self.view(Player::One).turn.as_ref().unwrap()
    }

    fn act(&mut self, actor: Player, action: Action) {
        assert_eq!(self.game.decision_actor(), Some(actor), "{action:?}");
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
        self.observations.push(SEATS.map(|p| self.game.observe(p)));
        self.hashes
            .push(mtg_replay::hash(self.game.snapshot()).unwrap());
    }

    fn reject(&mut self, actor: Player, action: Action, error: Error) {
        let before = self.game.snapshot().clone();
        let observations = SEATS.map(|p| self.game.observe(p));
        let random = self.game.recorded_random_outcomes().to_vec();
        assert_eq!(self.game.act(actor, &action), Err(error));
        assert_eq!(self.game.snapshot(), &before);
        assert_eq!(SEATS.map(|p| self.game.observe(p)), observations);
        assert_eq!(self.game.recorded_random_outcomes(), random);
    }

    fn pass_pair(&mut self, first: Player) {
        self.act(first, Action::Pass);
        self.act(first.opponent(), Action::Pass);
    }

    fn advance_to_upkeep(&mut self, number: u32) {
        for _ in 0..60 {
            let turn = self.turn();
            if (turn.number, turn.step) == (number, Step::Upkeep) {
                return;
            }
            let actor = self.game.decision_actor().unwrap();
            let action = match self.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(prompt)) => {
                    assert!(prompt.required.is_empty());
                    Action::DeclareAttackers { attackers: vec![] }
                }
                None => Action::Pass,
                other => panic!("unexpected turn prompt: {other:?}"),
            };
            self.act(actor, action);
        }
        panic!("did not reach upkeep {number}");
    }

    fn source(&self, id: ObjectId) -> usize {
        self.sources
            .iter()
            .position(|&source| source == id)
            .unwrap()
            + 1
    }

    fn capture(&mut self, key: impl Into<String>) {
        let key = key.into();
        let view = self.view(Player::One);
        let turn = self.turn();
        let snapshot = serde_json::to_value(self.game.snapshot()).unwrap();
        let winner = match (&view.progress, key.as_str()) {
            (Progress::Winner(winner), "terminal") => Some(*winner),
            (Progress::Active, name) if name != "terminal" => {
                assert_eq!(snapshot["failed_draw"], json!([false, false]));
                None
            }
            _ => panic!("unexpected progress at {key}: {:?}", view.progress),
        };
        let players = SEATS.map(|p| {
            let state = &self.view(p).state;
            let library: Vec<_> = snapshot["turn"]["libraries"][p.index()]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| &snapshot["state"]["objects"][id.to_string()]["card"])
                .collect();
            let mut hand: Vec<_> = state.own_hand.iter().map(|o| &o.card).collect();
            hand.sort();
            let mut battlefield: Vec<_> = state
                .public_objects
                .iter()
                .filter(|o| o.controller == p && o.zone == Zone::Battlefield)
                .map(|o| format!("{}|{}", o.card, o.tapped))
                .collect();
            battlefield.sort();
            let mut armies: Vec<_> = state
                .public_objects
                .iter()
                .filter(|o| {
                    o.controller == p && o.zone == Zone::Battlefield && o.card == "Orc Army Token"
                })
                .map(|o| o.counters[&CounterKind::PlusOnePlusOne])
                .collect();
            armies.sort();
            let zone = |zone| {
                let mut names: Vec<_> = state
                    .public_objects
                    .iter()
                    .filter(|o| o.owner == p && o.zone == zone)
                    .map(|o| &o.card)
                    .collect();
                names.sort();
                names
            };
            json!({"life": state.life[p.index()], "hand": hand, "library": library,
                "battlefield": battlefield, "graveyard": zone(Zone::Graveyard),
                "exile": zone(Zone::Exile), "armies": armies})
        });
        let stack: Vec<_> = view
            .stack
            .iter()
            .map(|ability| match &ability.kind {
                SpellKind::TargetedAbility {
                    source,
                    source_card,
                    target: Target::Player(target),
                    effect: Effect::LookAndDelayedDraw { look: 1, draw: 1 },
                } => {
                    assert_eq!(source_card, BAUBLE);
                    json!({"kind": "look", "source": self.source(*source), "target": target,
                    "controller": ability.controller})
                }
                SpellKind::TriggeredAbility {
                    source,
                    source_card,
                    instructions,
                } => {
                    assert_eq!(source_card, BAUBLE);
                    assert_eq!(instructions, &[Instruction::Draw { count: 1 }]);
                    json!({"kind": "draw", "source": self.source(*source),
                    "controller": ability.controller})
                }
                SpellKind::TargetedTrigger {
                    source_card,
                    target: Some(Target::Player(target)),
                    effect:
                        Effect::DamageThen {
                            amount: 1,
                            instructions,
                        },
                    ..
                } => {
                    assert_eq!(source_card, BOWMASTERS);
                    assert!(matches!(instructions.as_slice(),
                    [Instruction::Amass { subtype, amount: 1, token }]
                    if subtype == "Orc" && token == "Orc Army Token"));
                    json!({"kind": "observer", "source": source_card, "target": target,
                    "controller": ability.controller})
                }
                other => panic!("unexpected stack ability at {key}: {other:?}"),
            })
            .collect();
        let mut point = json!({"turn": turn.number, "active": turn.active, "step": turn.step,
            "players": {"One": players[0], "Two": players[1]}, "stack": stack});
        if let Some(winner) = winner {
            point["winner"] = json!(winner);
        }
        self.assertions.push(Expected {
            checkpoint: self.decisions.len(),
            life: view.state.life,
            stack_size: view.stack.len(),
            progress: view.progress.clone(),
            step: Some(turn.step),
            creatures: None,
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
        assert!(self.points.insert(key.clone(), point).is_none());
        self.mark(key);
    }

    fn mark(&mut self, key: impl Into<String>) {
        assert!(
            self.indices
                .insert(key.into(), self.decisions.len())
                .is_none()
        );
    }

    fn replacements(&mut self, branch: &Branch, turn: u32, step: Step) {
        for _ in 0..3 {
            let Some(actor) = self.game.decision_actor() else {
                return;
            };
            let Some(prompt) = self.game.replacement_prompt(actor).unwrap() else {
                return;
            };
            assert_eq!(prompt.event, ReplacementEvent::Draw { draw: actor });
            assert_eq!(prompt.actor, actor);
            assert!(prompt.cost.is_none());
            assert_eq!(
                self.game.replacement_prompt(actor.opponent()),
                Err(Error::Priority)
            );
            assert!(self.game.priority_prompt(actor).is_err());
            let mut offered: Vec<_> = prompt
                .effects
                .iter()
                .map(|effect| effect.source_card.as_str())
                .collect();
            offered.sort();
            let (action, invalid) = if prompt.confirm {
                assert_eq!(offered, [FAMILIAR]);
                let accept = step == Step::Upkeep && branch.accept_skip_in_upkeep;
                let effect = prompt.effects[0].id;
                self.replacements
                    .push(json!({"kind": "confirm", "turn": turn,
                    "step": step, "actor": actor, "source": FAMILIAR, "accept": accept}));
                (
                    Action::ConfirmReplacement { effect, accept },
                    Action::ChooseReplacement { effect },
                )
            } else {
                assert_eq!(offered, ["Notion Thief", FAMILIAR]);
                let selected = branch.first_replacement.as_deref().unwrap();
                let effect = prompt
                    .effects
                    .iter()
                    .find(|effect| effect.source_card == selected)
                    .unwrap()
                    .id;
                self.replacements.push(json!({"kind": "order", "turn": turn,
                    "step": step, "actor": actor, "offered": offered, "selected": selected}));
                (
                    Action::ChooseReplacement { effect },
                    Action::ChooseReplacement {
                        effect: ReplacementId {
                            source: ObjectId(0),
                            ..effect
                        },
                    },
                )
            };
            self.mark(format!("replacement_{}", self.replacements.len()));
            self.reject(actor, invalid, Error::Choice);
            self.reject(actor.opponent(), action.clone(), Error::Priority);
            self.act(actor, action);
        }
        panic!("replacement chain did not terminate");
    }

    fn hand(&self, player: Player) -> Vec<String> {
        self.view(player)
            .state
            .own_hand
            .iter()
            .map(|o| o.card.clone())
            .collect()
    }

    fn assert_draw(&self, mut before: [Vec<String>; 2], drawn: Option<(Player, &str)>) {
        if let Some((drawer, marker)) = drawn {
            before[drawer.index()].push(marker.into());
            assert!(
                !serde_json::to_string(self.view(drawer.opponent()))
                    .unwrap()
                    .contains(marker)
            );
        }
        for player in SEATS {
            before[player.index()].sort();
            let mut hand = self.hand(player);
            hand.sort();
            assert_eq!(hand, before[player.index()]);
        }
    }

    fn order_draws(&mut self, caster: Player) {
        assert_eq!(
            self.game.trigger_prompt(caster.opponent()),
            Err(Error::Priority)
        );
        let prompt = self.game.trigger_prompt(caster).unwrap().unwrap();
        assert_eq!(prompt.abilities.len(), 2);
        let offered: Vec<_> = prompt
            .abilities
            .iter()
            .map(|ability| {
                let SpellKind::TriggeredAbility { source, .. } = ability.kind else {
                    panic!("expected delayed draw");
                };
                self.source(source)
            })
            .collect();
        assert_eq!(offered, [1, 2]);
        self.order = Some(json!({"actor": caster, "offered": offered, "bottom_to_top": [1, 2]}));
        let abilities: Vec<_> = prompt
            .abilities
            .iter()
            .map(|ability| ability.object)
            .collect();
        self.reject(
            caster,
            Action::OrderTriggers {
                abilities: vec![abilities[0]; 2],
            },
            Error::Choice,
        );
        self.act(caster, Action::OrderTriggers { abilities });
    }

    fn select_observer_target(&mut self, drawer: Player) {
        let actor = drawer.opponent();
        assert_eq!(self.game.decision_actor(), Some(actor));
        assert_eq!(
            self.game.trigger_target_prompt(drawer),
            Err(Error::Priority)
        );
        let prompt = self.game.trigger_target_prompt(actor).unwrap().unwrap();
        let SpellKind::PendingTargetedTrigger {
            source,
            source_card,
            ..
        } = &prompt.ability.kind
        else {
            panic!("expected Bowmasters");
        };
        assert_eq!(source_card, BOWMASTERS);
        assert_eq!((prompt.ability.controller, prompt.minimum), (actor, 1));
        assert!(
            self.view(actor)
                .state
                .public_objects
                .iter()
                .any(|object| object.id == *source
                    && object.card == BOWMASTERS
                    && object.controller == actor
                    && object.zone == Zone::Battlefield)
        );
        let players: Vec<_> = SEATS
            .into_iter()
            .filter(|&p| prompt.targets.contains(&Target::Player(p)))
            .collect();
        assert_eq!(players, SEATS);
        let action = Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Player(drawer)),
        };
        self.reject(drawer, action.clone(), Error::Priority);
        self.reject(
            actor,
            Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Object(ObjectId(0))),
            },
            Error::Target,
        );
        self.targets
            .push(json!({"actor": actor, "source": BOWMASTERS,
            "offered_players": players, "target": drawer}));
        self.act(actor, action);
    }
}

fn run(defs: &Definitions, mut setup: Setup, case_name: &str, branch: &Branch, caster: Player) {
    let opponent = caster.opponent();
    if branch.empty_activator {
        setup
            .objects
            .retain(|o| o.owner != setup.active || o.zone != Zone::Library);
    }
    setup.objects.extend(branch.objects.iter().cloned());
    if setup.active != caster {
        setup.active = caster;
        setup.life.swap(0, 1);
        for o in &mut setup.objects {
            o.owner = o.owner.opponent();
        }
    }
    let sources: Vec<_> = setup
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.card == BAUBLE)
        .map(|(i, _)| ObjectId(i as u64 + 1))
        .collect();
    let game = Game::with_turns_and_random(defs, &setup, &[]).unwrap();
    let mut script = Script {
        observations: vec![SEATS.map(|p| game.observe(p))],
        hashes: vec![mtg_replay::hash(game.snapshot()).unwrap()],
        game,
        sources: sources.clone(),
        decisions: vec![],
        points: BTreeMap::new(),
        indices: BTreeMap::new(),
        assertions: vec![],
        replacements: vec![],
        order: None,
        looks: vec![],
        targets: vec![],
    };
    script.capture("initial");
    for (i, source) in sources.into_iter().enumerate() {
        let ordinal = i + 1;
        script.act(
            caster,
            Action::ActivateArtifact {
                source,
                target: opponent,
            },
        );
        script.capture(format!("activation_{ordinal}"));
        assert!(
            script
                .view(caster)
                .state
                .public_objects
                .iter()
                .all(|o| o.id != source)
        );
        script.pass_pair(caster);
        let Some(ResolutionPrompt::LookAtLibrary {
            actor,
            player,
            cards,
        }) = script.game.resolution_prompt(caster).unwrap()
        else {
            panic!("expected private Bauble look");
        };
        assert_eq!((actor, player, cards.len()), (caster, opponent, 1));
        assert_eq!(
            (cards[0].card.as_str(), cards[0].zone),
            ("Mountain", Zone::Library)
        );
        assert_eq!(
            script.game.resolution_prompt(opponent),
            Err(Error::Priority)
        );
        assert!(SEATS.into_iter().all(|p| {
            !serde_json::to_string(script.view(p))
                .unwrap()
                .contains("Mountain")
        }));
        script.looks.push(
            json!({"actor": caster, "owner": opponent, "source": ordinal, "card": cards[0].card}),
        );
        script.mark(format!("private_look_{ordinal}"));
        let acknowledge = Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook,
        };
        script.reject(opponent, acknowledge.clone(), Error::Priority);
        script.act(caster, acknowledge);
        let triggers = &script.view(caster).delayed_triggers;
        assert_eq!(triggers.len(), ordinal);
        assert_eq!(
            (
                triggers[i].source,
                triggers[i].controller,
                triggers[i].created_turn
            ),
            (source, caster, 1)
        );
        script.capture(format!("look_finished_{ordinal}"));
    }
    script.advance_to_upkeep(2);
    let drawers: &[Option<Player>] = match case_name {
        "draw" | "decline" | "reciprocal" => &[Some(caster)],
        "redirect-empty" | "familiar-first-decline" => &[Some(opponent)],
        "skip-empty" | "familiar-first-skip" | "thief-first" => &[None],
        "limit" => &[Some(caster), None],
        "limit-redirect" | "redirect-empty-destination" => &[Some(opponent), None],
        other => panic!("missing expectation for {other}"),
    };
    assert_eq!(script.turn().active, opponent);
    assert!(script.view(caster).delayed_triggers.is_empty());
    assert_eq!(script.sources.len(), drawers.len());
    if drawers.len() == 2 {
        script.order_draws(caster);
    }
    script.capture("upkeep_start");
    let mut diagnostics = json!({});
    for (i, &drawer) in drawers.iter().enumerate() {
        let ordinal = i + 1;
        let pending = drawers.len() - ordinal;
        let hands = SEATS.map(|p| script.hand(p));
        let life = script.view(caster).state.life;
        script.pass_pair(opponent);
        script.replacements(branch, 2, Step::Upkeep);
        let drawn = drawer.map(|p| (p, if p == caster { "Island" } else { "Mountain" }));
        script.assert_draw(hands, drawn);
        if branch.expect_upkeep_draw_loss && ordinal == drawers.len() {
            assert_eq!(script.view(caster).progress, Progress::Winner(caster));
            assert_eq!(
                (
                    script.turn().number,
                    script.turn().active,
                    script.turn().step
                ),
                (2, opponent, Step::Upkeep)
            );
            assert!(script.view(caster).stack.is_empty());
            assert!(script.view(caster).delayed_triggers.is_empty());
            assert_eq!(script.game.decision_actor(), None);
            assert_eq!(script.view(caster).state.life, life);
            let snapshot = serde_json::to_value(script.game.snapshot()).unwrap();
            assert_eq!(snapshot["failed_draw"], json!(SEATS.map(|p| p == opponent)));
            diagnostics["loss_draw_flags"] = snapshot["failed_draw"].clone();
            diagnostics["decision_actor"] = json!(script.game.decision_actor());
            for seat in SEATS {
                script.reject(seat, Action::Pass, Error::Finished);
            }
            script.capture("terminal");
            break;
        }
        if let Some(drawer) = drawer {
            script.select_observer_target(drawer);
            assert_eq!(script.view(caster).stack.len(), pending + 1);
            assert_eq!(script.view(caster).state.life, life);
            script.capture(format!("after_draw_{ordinal}"));
            script.pass_pair(opponent);
            let mut after = life;
            after[drawer.index()] -= 1;
            assert_eq!(script.view(caster).state.life, after);
            let army = script
                .view(caster)
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Zone::Battlefield && o.card == "Orc Army Token")
                .unwrap();
            assert_eq!(army.controller, drawer.opponent());
            assert_eq!(army.counters[&CounterKind::PlusOnePlusOne], 1);
            script.capture(format!("after_observer_{ordinal}"));
        } else {
            assert_eq!(script.game.decision_actor(), Some(opponent));
            assert_eq!(script.game.trigger_target_prompt(opponent), Ok(None));
            assert_eq!(script.view(caster).stack.len(), pending);
            script.capture(format!("after_draw_{ordinal}"));
        }
    }
    if !branch.expect_upkeep_draw_loss {
        let hands = SEATS.map(|p| script.hand(p));
        script.pass_pair(opponent);
        script.replacements(branch, 2, Step::Draw);
        let natural = match case_name {
            "limit-redirect" => None,
            "redirect-empty" | "familiar-first-decline" => Some((opponent, "Brainstorm")),
            _ => Some((opponent, "Mountain")),
        };
        script.assert_draw(hands, natural);
        assert_eq!(script.game.trigger_target_prompt(opponent), Ok(None));
        assert!(script.view(caster).stack.is_empty());
        script.capture("draw_step");
        if branch.through_turn_three {
            script.advance_to_upkeep(3);
            let hands = SEATS.map(|p| script.hand(p));
            script.pass_pair(caster);
            script.replacements(branch, 3, Step::Draw);
            script.assert_draw(hands, Some((caster, "Ponder")));
            assert!(script.view(caster).stack.is_empty());
            script.capture("next_turn_draw");
        }
    }

    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("card18-draw-routing-{case_name}-{caster:?}"),
        source: Source {
            engine: "project".into(),
            revision: "card18-draw-routing-v1".into(),
            file: "crates/mtg-runner/tests/bauble_draw_routing.rs".into(),
            method: "printed Bauble, draw replacements and observers through public game decisions"
                .into(),
            license: "project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        decisions: script.decisions,
        assertions: script.assertions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    let bytes = serde_json::to_vec_pretty(&recording).unwrap();
    let decoded: rules::Recording = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(decoded.checkpoints.len(), script.observations.len());
    for ((checkpoint, views), hash) in decoded
        .checkpoints
        .iter()
        .zip(&script.observations)
        .zip(&script.hashes)
    {
        assert_eq!(&checkpoint.observations, views);
        assert_eq!(&checkpoint.state_hash, hash);
    }
    if case_name == "thief-first" {
        let mut tampered = decoded;
        let prompt = tampered.checkpoints[script.indices["replacement_2"]]
            .replacement_prompt
            .as_mut()
            .unwrap();
        assert_eq!(prompt.actor, opponent);
        prompt.actor = caster;
        assert_eq!(
            rules::verify(&tampered, defs),
            Err("rules recording mismatch".into())
        );
    }
    if let Some(dir) = std::env::var_os("MTG_BAUBLE_DRAW_ROUTING_EVIDENCE") {
        let dir = PathBuf::from(dir);
        diagnostics["checkpoint_indices"] = json!(script.indices);
        let trace = json!({"caster": caster, "points": script.points,
            "looks": script.looks, "replacements": script.replacements, "targets": script.targets,
            "ordering": script.order, "diagnostics": diagnostics});
        fs::write(
            dir.join(format!("{case_name}-{caster:?}.replay.json")),
            bytes,
        )
        .unwrap();
        fs::write(
            dir.join(format!("{case_name}-{caster:?}.json")),
            serde_json::to_vec_pretty(&trace).unwrap(),
        )
        .unwrap();
    }
    println!(
        "{case_name}-{caster:?}: {} decisions, both views verified",
        case.decisions.len()
    );
}

#[test]
fn printed_draw_routing_and_observers_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../fixtures/card18-m08/draw-routing.json"
    ))
    .unwrap();
    for (case_name, branch) in fixture.cases {
        for caster in SEATS {
            run(&defs, fixture.setup.clone(), &case_name, &branch, caster);
        }
    }
}

#[test]
fn bauble_redirect_to_empty_library_loses_for_the_recipient() {
    let defs = mtg_cards::turn_scenario_definitions();
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../fixtures/card18-m08/redirect-empty-destination.json"
    ))
    .unwrap();
    let name = "redirect-empty-destination";
    let branch = &fixture.cases[name];
    assert!(branch.expect_upkeep_draw_loss);
    for caster in SEATS {
        run(&defs, fixture.setup.clone(), name, branch, caster);
    }
}
