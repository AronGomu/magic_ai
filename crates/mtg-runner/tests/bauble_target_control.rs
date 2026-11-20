//! CARD18 targeting and controller changes through ordinary priority and resolution decisions.
use mtg_core::{CounterKind, ObjectId as Id, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::PathBuf};

const SEATS: [Player; 2] = [Player::One, Player::Two];
const BAUBLE: &str = "Mishra's Bauble";
const INVOKE: &str = "Invoke the Winds";
const PLATING: &str = "Lazotep Plating";
const VEIL: &str = "Veil of Summer";
const STOLEN: Id = Id(1);
const SPARE: Id = Id(2);
const CONTROL: Id = Id(3);

#[derive(Deserialize)]
struct Fixture {
    setup: Setup,
    responses: BTreeMap<String, Vec<SetupObject>>,
}

#[derive(Clone, Copy)]
enum Response {
    Unprotected,
    Hexproof,
    Veil,
}

impl Response {
    fn name(self) -> &'static str {
        match self {
            Self::Unprotected => "unprotected",
            Self::Hexproof => "hexproof",
            Self::Veil => "veil",
        }
    }

    fn card(self) -> Option<(&'static str, [u16; 6], Mana)> {
        match self {
            Self::Unprotected => None,
            Self::Hexproof => Some((PLATING, [0, 2, 0, 0, 0, 0], Mana::Blue)),
            Self::Veil => Some((VEIL, [0, 0, 0, 0, 1, 0], Mana::Green)),
        }
    }

    fn marker(self) -> Option<&'static str> {
        match self {
            Self::Unprotected => Some("Lightning Bolt"),
            Self::Hexproof => None,
            Self::Veil => Some("Mountain"),
        }
    }
}

struct Script<'a> {
    game: Game<'a>,
    caster: Player,
    decisions: Vec<Decision>,
    observations: Vec<[View; 2]>,
    hashes: Vec<String>,
    points: BTreeMap<&'static str, Value>,
    checkpoints: BTreeMap<&'static str, usize>,
}

impl Script<'_> {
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
        let views = SEATS.map(|p| self.game.observe(p));
        let tape = self.game.recorded_random_outcomes().to_vec();
        assert_eq!(self.game.act(actor, &action), Err(error));
        assert_eq!(self.game.snapshot(), &before);
        assert_eq!(SEATS.map(|p| self.game.observe(p)), views);
        assert_eq!(self.game.recorded_random_outcomes(), tape);
    }

    fn pass_pair(&mut self, first: Player) {
        self.act(first, Action::Pass);
        self.act(first.opponent(), Action::Pass);
    }

    fn tap_mana(&mut self, actor: Player, mana: Mana) {
        let sources = self.game.priority_prompt(actor).unwrap().mana_sources;
        assert!(!sources.is_empty());
        for source in sources {
            self.act(actor, Action::TapLand { source, mana });
        }
    }

    fn view(&self) -> &View {
        &self.observations.last().unwrap()[self.caster.index()]
    }

    fn targets(&self, source: Id) -> Vec<Player> {
        self.game
            .artifact_activation_prompt(self.caster, source)
            .unwrap()
            .targets
    }

    fn advance_to_upkeep(&mut self) {
        for _ in 0..60 {
            let turn = self.view().turn.as_ref().unwrap();
            if (turn.number, turn.active, turn.step) == (2, self.caster.opponent(), Step::Upkeep) {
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
        panic!("never reached the next upkeep");
    }

    // Inspector data from authoritative state, separate from replay observations.
    fn capture(&mut self, key: &'static str) {
        let view = self.view();
        let turn = view.turn.as_ref().unwrap();
        let snapshot = serde_json::to_value(self.game.snapshot()).unwrap();
        let observations = self.observations.last().unwrap();
        let players = SEATS.map(|p| {
            let state = &observations[p.index()].state;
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
            let mut graveyard: Vec<_> = state
                .public_objects
                .iter()
                .filter(|o| o.owner == p && o.zone == Zone::Graveyard)
                .map(|o| &o.card)
                .collect();
            graveyard.sort();
            json!({"life": state.life[p.index()], "hand": hand, "library": library,
                "battlefield": battlefield, "graveyard": graveyard})
        });
        let baubles = [self.caster.opponent(), self.caster].map(|owner| {
            let card = view
                .state
                .public_objects
                .iter()
                .find(|o| o.owner == owner && o.card == BAUBLE)
                .unwrap();
            if card.zone == Zone::Battlefield {
                json!({"owner": owner, "controller": card.controller, "zone": card.zone,
                    "tapped": card.tapped})
            } else {
                json!({"owner": owner, "zone": card.zone})
            }
        });
        let stack: Vec<_> = view
            .stack
            .iter()
            .map(|spell| {
                let mut entry = match &spell.kind {
                    SpellKind::Targeted {
                        target: Target::Object(STOLEN),
                        effect: Effect::GainControlOfPermanent { .. },
                    } => json!({"kind": "control", "target": "stolen"}),
                    SpellKind::TargetedAbility {
                        source: STOLEN,
                        source_card,
                        target: Target::Player(target),
                        effect: Effect::LookAndDelayedDraw { look: 1, draw: 1 },
                    } => {
                        assert_eq!(source_card, BAUBLE);
                        json!({"kind": "look", "source": "stolen", "target": target})
                    }
                    SpellKind::TriggeredAbility {
                        source: STOLEN,
                        source_card,
                        instructions,
                    } => {
                        assert_eq!(source_card, BAUBLE);
                        assert_eq!(instructions, &[Instruction::Draw { count: 1 }]);
                        json!({"kind": "draw", "source": "stolen"})
                    }
                    SpellKind::Instructions { .. } => {
                        let card = view
                            .state
                            .public_objects
                            .iter()
                            .find(|o| o.id == spell.object)
                            .unwrap();
                        assert!(matches!(card.card.as_str(), PLATING | VEIL));
                        json!({"kind": "response", "card": card.card})
                    }
                    other => panic!("unexpected stack item {other:?}"),
                };
                entry["controller"] = json!(spell.controller);
                entry
            })
            .collect();
        let point = json!({
            "turn": turn.number, "active": turn.active, "step": turn.step,
            "baubles": {"stolen": baubles[0], "spare": baubles[1]},
            "players": {"One": players[0], "Two": players[1]}, "stack": stack,
        });
        assert!(self.points.insert(key, point).is_none());
        assert!(self.checkpoints.insert(key, self.decisions.len()).is_none());
    }
}

fn run(defs: &Definitions, caster: Player, response: Response) {
    let former_owner = caster.opponent();
    let Fixture {
        mut setup,
        mut responses,
    } = serde_json::from_str(include_str!(
        "../../../fixtures/card18-m08/target-protection-control.json"
    ))
    .unwrap();
    setup
        .objects
        .extend(responses.remove(response.name()).unwrap());
    if caster != setup.active {
        setup.active = caster;
        setup.life.swap(0, 1);
        for object in &mut setup.objects {
            object.owner = object.owner.opponent();
        }
    }
    let game = Game::with_turns_and_random(defs, &setup, &[]).unwrap();
    let mut s = Script {
        observations: vec![SEATS.map(|p| game.observe(p))],
        hashes: vec![mtg_replay::hash(game.snapshot()).unwrap()],
        game,
        caster,
        decisions: vec![],
        points: BTreeMap::new(),
        checkpoints: BTreeMap::new(),
    };
    let activation = Action::ActivateArtifact {
        source: STOLEN,
        target: former_owner,
    };
    s.capture("initial");
    assert!(
        s.view()
            .state
            .own_hand
            .iter()
            .any(|o| o.id == CONTROL && o.card == INVOKE)
    );
    assert_eq!(
        s.game
            .priority_prompt(caster)
            .unwrap()
            .artifact_ability_sources,
        [SPARE]
    );
    s.reject(caster, activation.clone(), Error::IllegalObject);
    s.tap_mana(caster, Mana::Blue);
    assert_eq!(
        s.game.cast_prompt(caster, CONTROL).unwrap().targets,
        [Target::Object(STOLEN), Target::Object(SPARE)]
    );
    s.act(
        caster,
        Action::Cast {
            spell: CONTROL,
            target: Target::Object(STOLEN),
            payment: [0, 5, 0, 0, 0, 0],
        },
    );
    s.capture("control_cast");
    s.act(caster, Action::Pass);
    assert_eq!(
        s.game
            .priority_prompt(former_owner)
            .unwrap()
            .artifact_ability_sources,
        [STOLEN]
    );
    s.act(former_owner, Action::Pass);
    s.capture("control_resolved");
    assert_eq!(
        s.game
            .priority_prompt(caster)
            .unwrap()
            .artifact_ability_sources,
        [STOLEN, SPARE]
    );
    let before_targets = s.targets(STOLEN);
    assert_eq!(before_targets, SEATS);
    let stolen = s
        .view()
        .state
        .public_objects
        .iter()
        .find(|o| o.id == STOLEN)
        .unwrap();
    assert_eq!(
        (stolen.owner, stolen.controller, stolen.zone, stolen.tapped),
        (former_owner, caster, Zone::Battlefield, false)
    );

    s.act(caster, activation.clone());
    s.capture("activated");
    let ability = s.view().stack[0].clone();
    assert_eq!(ability.controller, caster);
    assert!(!s.view().state.public_objects.iter().any(|o| o.id == STOLEN));
    let sacrificed = s
        .view()
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Zone::Graveyard && o.card == BAUBLE)
        .unwrap();
    assert_eq!(
        (sacrificed.owner, sacrificed.controller),
        (former_owner, former_owner)
    );
    assert_ne!(sacrificed.id, STOLEN);
    assert!(s.view().delayed_triggers.is_empty());
    s.reject(caster, activation, Error::Object);

    let mut after_targets = None;
    if let Some((name, payment, color)) = response.card() {
        s.act(caster, Action::Pass);
        let card = s
            .game
            .observe(former_owner)
            .state
            .own_hand
            .into_iter()
            .find(|o| o.card == name)
            .unwrap();
        s.tap_mana(former_owner, color);
        s.act(
            former_owner,
            Action::CastSpell {
                spell: card.id,
                payment,
            },
        );
        s.capture("response_cast");
        s.pass_pair(former_owner);
        assert_eq!(s.view().stack, [ability]);
        assert!(s.view().delayed_triggers.is_empty());
        s.capture("response_resolved");
        let targets = s.targets(SPARE);
        if matches!(response, Response::Hexproof) {
            assert_eq!(targets, [caster]);
            s.reject(
                caster,
                Action::ActivateArtifact {
                    source: SPARE,
                    target: former_owner,
                },
                Error::Target,
            );
            let army = s
                .view()
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Zombie Army Token")
                .unwrap();
            assert_eq!(army.counters[&CounterKind::PlusOnePlusOne], 1);
            assert!(s.view().targeting_restrictions.contains(&TargetingGrant {
                target: Target::Object(army.id),
                restriction: TargetingRestriction::Hexproof,
            }));
        } else {
            assert_eq!(targets, SEATS);
            assert_eq!(
                s.game.observe(former_owner).state.own_hand[0].card,
                "Lightning Bolt"
            );
        }
        after_targets = Some(targets);
    }
    s.pass_pair(caster);

    let looks = if let Some(marker) = response.marker() {
        let Some(ResolutionPrompt::LookAtLibrary {
            actor,
            player,
            cards,
        }) = s.game.resolution_prompt(caster).unwrap()
        else {
            panic!("expected a private look");
        };
        assert_eq!((actor, player), (caster, former_owner));
        assert_eq!(cards.len(), 1);
        assert_eq!(
            (cards[0].card.as_str(), cards[0].owner, cards[0].zone),
            (marker, former_owner, Zone::Library)
        );
        assert_eq!(s.game.resolution_prompt(former_owner), Err(Error::Priority));
        for observer in SEATS {
            assert!(
                !serde_json::to_string(&s.game.observe(observer))
                    .unwrap()
                    .contains(marker)
            );
        }
        s.checkpoints.insert("private_look", s.decisions.len());
        let acknowledge = Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook,
        };
        s.reject(former_owner, acknowledge.clone(), Error::Priority);
        let sizes = s.view().state.library_sizes;
        s.act(caster, acknowledge);
        assert_eq!(s.view().state.library_sizes, sizes);
        let delayed = &s.view().delayed_triggers;
        assert_eq!(delayed.len(), 1);
        assert_eq!(
            (
                delayed[0].source,
                delayed[0].controller,
                delayed[0].created_turn
            ),
            (STOLEN, caster, 1)
        );
        assert_eq!(delayed[0].instructions, [Instruction::Draw { count: 1 }]);
        json!([{"actor": caster, "player": former_owner, "cards": [marker]}])
    } else {
        for observer in SEATS {
            assert_eq!(s.game.resolution_prompt(observer), Ok(None));
        }
        assert!(s.view().delayed_triggers.is_empty());
        json!([])
    };
    assert!(s.view().stack.is_empty());
    s.capture("look_finished");
    s.advance_to_upkeep();
    assert!(s.view().targeting_restrictions.is_empty());
    assert!(s.view().delayed_triggers.is_empty());
    s.capture("upkeep");
    let draws = usize::from(response.marker().is_some());
    assert_eq!(s.view().stack.len(), draws);
    if draws == 1 {
        assert_eq!(s.view().stack[0].controller, caster);
        s.pass_pair(former_owner);
        assert_eq!(s.view().state.own_hand[0].card, "Ponder");
        let opponent_view = s.game.observe(former_owner);
        assert!(
            !serde_json::to_string(&opponent_view)
                .unwrap()
                .contains("Ponder")
        );
    }
    assert_eq!(s.view().state.hand_sizes[caster.index()], draws);
    assert_eq!(s.view().state.library_sizes[caster.index()], 2 - draws);
    assert_eq!(s.view().turn.as_ref().unwrap().draws_this_draw_step, [0, 0]);
    assert!(s.view().stack.is_empty());
    s.capture("upkeep_finished");

    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("card18-target-control-{}-{caster:?}", response.name()),
        source: Source {
            engine: "project".into(),
            revision: "card18-target-control-v1".into(),
            file: "fixtures/card18-m08/target-protection-control.json".into(),
            method: "registered Invoke the Winds, Mishra's Bauble, and response contrast".into(),
            license: "project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        decisions: s.decisions,
        random_outcomes: vec![],
        assertions: ["activated", "look_finished", "upkeep", "upkeep_finished"]
            .into_iter()
            .map(|key| {
                let index = s.checkpoints[key];
                let view = &s.observations[index][caster.index()];
                Expected {
                    checkpoint: index,
                    life: [20, 20],
                    stack_size: s.points[key]["stack"].as_array().unwrap().len(),
                    progress: Progress::Active,
                    step: Some(if key.starts_with("upkeep") {
                        Step::Upkeep
                    } else {
                        Step::PrecombatMain
                    }),
                    creatures: None,
                    hand_sizes: Some(view.state.hand_sizes),
                    library_sizes: Some(view.state.library_sizes),
                }
            })
            .collect(),
    };
    let recording = rules::execute(&case, defs).unwrap();
    let bytes = serde_json::to_vec_pretty(&recording).unwrap();
    let decoded: rules::Recording = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(decoded.checkpoints.len(), s.observations.len());
    for ((point, observation), hash) in decoded
        .checkpoints
        .iter()
        .zip(&s.observations)
        .zip(&s.hashes)
    {
        assert_eq!(&point.observations, observation);
        assert_eq!(&point.state_hash, hash);
    }
    if let Some(&checkpoint) = s.checkpoints.get("private_look") {
        assert!(matches!(&decoded.checkpoints[checkpoint].resolution_prompt,
            Some(ResolutionPrompt::LookAtLibrary { actor, player, cards }) if
                *actor == caster && *player == former_owner && cards[0].card == response.marker().unwrap()));
    }
    let mut changed = decoded;
    changed.checkpoints[s.checkpoints["activated"]].observations[former_owner.index()].stack[0]
        .controller = former_owner;
    assert_eq!(
        rules::verify(&changed, defs),
        Err("rules recording mismatch".into())
    );

    if let Some(dir) = std::env::var_os("MTG_BAUBLE_TARGET_CONTROL_EVIDENCE") {
        let dir = PathBuf::from(dir);
        let file = format!("{}-{caster:?}", response.name());
        let pending: BTreeMap<_, Vec<_>> = s
            .points
            .keys()
            .map(|&key| {
                let view = &s.observations[s.checkpoints[key]][caster.index()];
                (
                    key,
                    view.delayed_triggers
                        .iter()
                        .map(|trigger| trigger.controller)
                        .collect(),
                )
            })
            .collect();
        let mut trace = json!({
            "caster": caster, "scenario": response.name(), "points": s.points,
            "activation_targets": before_targets, "private_looks": looks,
            "pending": pending, "checkpoint_indices": s.checkpoints,
        });
        if let Some(targets) = after_targets {
            trace["response_targets"] = json!(targets);
        }
        fs::write(dir.join(format!("{file}.replay.json")), bytes).unwrap();
        fs::write(
            dir.join(format!("{file}.json")),
            serde_json::to_vec_pretty(&trace).unwrap(),
        )
        .unwrap();
    }
    println!(
        "{}-{caster:?}: {} decisions, both views verified",
        response.name(),
        case.decisions.len()
    );
}

#[test]
fn bauble_uses_activators_control_and_rechecks_player_hexproof() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        for response in [Response::Unprotected, Response::Hexproof, Response::Veil] {
            run(&defs, caster, response);
        }
    }
}
