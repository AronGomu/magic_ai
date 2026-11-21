//! Ordinary decisions against the registered CARD08/CARD18 definitions.
use mtg_core::{ObjectId as Id, Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};

const PLAYERS: [Player; 2] = [Player::One, Player::Two];
const INPUT: &str = "fixtures/card08-card18/interaction.json";
const CHANNELER: &str = "Dragon's Rage Channeler";
const BAUBLE: &str = "Mishra's Bauble";
const CONSIGN: &str = "Consign to Memory";
const BAUBLE_HAND: Id = Id(2);
const CONSIGN_HAND: Id = Id(9);

#[derive(Deserialize)]
struct Fixture {
    setup: Setup,
    copy_extra: SetupObject,
}

#[derive(Clone, Copy)]
enum Branch {
    KeepDraw,
    MillCounter,
    Copy,
}
impl Branch {
    fn name(self) -> &'static str {
        match self {
            Self::KeepDraw => "keep-draw",
            Self::MillCounter => "mill-counter",
            Self::Copy => "copy",
        }
    }

    fn native(self) -> Value {
        let projection = match self {
            Self::KeepDraw => include_str!("../../../fixtures/card08-card18/xmage/keep-draw.json"),
            Self::MillCounter => {
                include_str!("../../../fixtures/card08-card18/xmage/mill-counter.json")
            }
            Self::Copy => include_str!("../../../fixtures/card08-card18/xmage/copy.json"),
        };
        serde_json::from_str(projection).unwrap()
    }

    fn setup(self, actor: Player) -> Setup {
        let Fixture {
            mut setup,
            copy_extra,
        } = serde_json::from_str(include_str!(
            "../../../fixtures/card08-card18/interaction.json"
        ))
        .unwrap();
        if matches!(self, Self::Copy) {
            setup.objects.push(copy_extra);
        }
        if actor != setup.active {
            setup.active = actor;
            for object in &mut setup.objects {
                object.owner = object.owner.opponent();
            }
        }
        setup
    }
}

struct Script<'a> {
    game: Game<'a>,
    decisions: Vec<Decision>,
    hashes: Vec<String>,
    trace: Value,
    caster: Player,
    reject_invalid: bool,
}
impl Script<'_> {
    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
        self.hashes
            .push(mtg_replay::hash(self.game.snapshot()).unwrap());
    }

    fn reject(&mut self, actor: Player, action: Action) {
        if self.reject_invalid {
            let before = self.game.snapshot().clone();
            let views = PLAYERS.map(|p| self.game.observe(p));
            let random = self.game.recorded_random_outcomes().to_vec();
            assert!(self.game.act(actor, &action).is_err(), "{action:?}");
            assert_eq!(self.game.snapshot(), &before);
            assert_eq!(PLAYERS.map(|p| self.game.observe(p)), views);
            assert_eq!(self.game.recorded_random_outcomes(), random);
        }
    }

    fn pair(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn resolve(&mut self, choice: ResolutionChoice) {
        self.act(Action::Resolve { choice });
    }

    fn view(&self) -> View {
        self.game.observe(self.caster)
    }

    fn last(&self) -> Id {
        self.view().stack.last().unwrap().object
    }

    // Native player One always plays Bauble. Normalize role labels for comparison.
    fn seat(&self, player: Player) -> &'static str {
        if player == self.caster { "One" } else { "Two" }
    }

    fn label(&self, object: Id) -> String {
        let view = self.view();
        let spell = view
            .stack
            .iter()
            .find(|spell| spell.object == object)
            .unwrap();
        let (name, kind) = match &spell.kind {
            SpellKind::TriggeredAbility { source_card, .. } if source_card == CHANNELER => {
                (CHANNELER, "surveil")
            }
            SpellKind::TriggeredAbility { source_card, .. } if source_card == BAUBLE => {
                (BAUBLE, "draw")
            }
            SpellKind::TriggeredAbility { source_card, .. } if source_card == CONSIGN => {
                (CONSIGN, "replicate")
            }
            SpellKind::TargetedAbility { source_card, .. } if source_card == BAUBLE => {
                (BAUBLE, "look")
            }
            _ => {
                let card = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == object)
                    .unwrap();
                (
                    card.card.as_str(),
                    if card.spell_copy { "copy" } else { "spell" },
                )
            }
        };
        format!("{name}|{}|{kind}", self.seat(spell.controller))
    }

    fn target_labels(&self, targets: &[Target]) -> Value {
        let mut names: Vec<_> = targets
            .iter()
            .map(|target| match target {
                Target::Object(id) => self.label(*id),
                Target::Player(player) => self.seat(*player).into(),
            })
            .collect();
        names.sort();
        json!(names)
    }

    fn point(&mut self, name: &str) {
        let view = self.view();
        let turn = view.turn.as_ref().unwrap();
        let stack: Vec<_> = view
            .stack
            .iter()
            .map(|spell| self.label(spell.object))
            .collect();
        let mut targets = Vec::new();
        for spell in &view.stack {
            match spell.kind {
                SpellKind::ReplicatedTargeted { target, .. }
                | SpellKind::Targeted { target, .. }
                | SpellKind::TargetedAbility { target, .. } => {
                    targets.push(json!([
                        self.label(spell.object),
                        self.target_labels(&[target])[0]
                    ]));
                }
                _ => {}
            }
        }
        let seating = [self.caster, self.caster.opponent()];
        let players = seating.map(|player| {
            let mut hand: Vec<_> = self.game.observe(player).state.own_hand.into_iter()
                .map(|o| o.card).collect();
            hand.sort();
            let mut graveyard = Vec::new();
            let mut battlefield = Vec::new();
            let mut channeler = Value::Null;
            for object in view.state.public_objects.iter().filter(|o| o.owner == player) {
                match object.zone {
                    Zone::Graveyard => graveyard.push(object.card.as_str()),
                    Zone::Battlefield => {
                        battlefield.push(format!("{}|{}", object.card, object.tapped));
                        if object.card == CHANNELER {
                            let state = view.creatures.iter().find(|c| c.object == object.id).unwrap();
                            let flying = view.characteristics[&object.id].abilities.contains("Flying");
                            channeler = json!([state.power, state.toughness, flying]);
                        }
                    }
                    _ => {}
                }
            }
            graveyard.sort();
            battlefield.sort();
            json!({"hand": hand, "graveyard": graveyard, "battlefield": battlefield, "channeler": channeler})
        });
        self.trace[name] = json!({
            "turn": turn.number, "active": self.seat(turn.active), "step": turn.step,
            "life": seating.map(|p| view.state.life[p.index()]),
            "spells_cast": seating.map(|p| turn.spells_cast[p.index()]),
            "library_sizes": seating.map(|p| view.state.library_sizes[p.index()]),
            "players": players, "stack": stack, "targets": targets
        });
    }

    fn surveil(&mut self, actor: Player, card: &str, mill: bool, point: &str) {
        let Some(ResolutionPrompt::Surveil {
            actor: viewer,
            cards,
            ..
        }) = self.game.resolution_prompt(actor).unwrap()
        else {
            panic!("surveil prompt")
        };
        assert_eq!(viewer, actor);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].card, card);
        assert!(self.game.resolution_prompt(actor.opponent()).is_err());
        let action = Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: if mill { vec![cards[0].id] } else { vec![] },
                top: if mill { vec![] } else { vec![cards[0].id] },
            },
        };
        self.reject(actor.opponent(), action.clone());
        self.reject(
            actor,
            Action::Resolve {
                choice: ResolutionChoice::Surveil {
                    graveyard: vec![BAUBLE_HAND],
                    top: vec![],
                },
            },
        );
        self.trace[point] = json!({"actor": self.seat(actor), "card": card, "mill": mill});
        self.act(action);
    }
}

fn consign(target: Id, times: u16) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(Action::CastReplicate {
            spell: CONSIGN_HAND,
            target: Target::Object(target),
            times,
            payment: [0, 1, 0, times, 0, 0],
        }),
        abilities: [
            ManaUse {
                source: Id(10),
                mana: Mana::Blue,
            },
            ManaUse {
                source: Id(11),
                mana: Mana::Red,
            },
        ][..usize::from(times + 1)]
            .to_vec(),
    }
}

fn copy_branch(script: &mut Script<'_>, artifact: Id, trigger: Id) {
    let caster = script.caster;
    let other = caster.opponent();
    script.act(Action::Pass);
    let cast = script
        .game
        .cast_prompt_for_payment(other, CONSIGN_HAND, true)
        .unwrap();
    assert_eq!(
        cast.replicate
            .as_ref()
            .unwrap()
            .total_cost(&cast.cost, 1)
            .unwrap()
            .generic,
        1
    );
    assert_eq!(cast.targets, [artifact, trigger].map(Target::Object));
    script.trace["cast_targets"] = script.target_labels(&cast.targets);
    script.act(consign(trigger, 1));
    let prompt = script.game.trigger_prompt(other).unwrap().unwrap();
    assert!(script.game.trigger_prompt(caster).is_err());
    assert_eq!(prompt.abilities.len(), 2);
    let [surveil, replicate] = ["surveil", "replicate"].map(|marker| {
        prompt
            .abilities
            .iter()
            .find(|ability| {
                matches!(&ability.kind, SpellKind::TriggeredAbility { source_card, .. }
                if source_card == if marker == "surveil" { CHANNELER } else { CONSIGN })
            })
            .unwrap()
            .object
    });
    script.reject(
        other,
        Action::OrderTriggers {
            abilities: vec![replicate, replicate],
        },
    );
    script.act(Action::OrderTriggers {
        abilities: vec![surveil, replicate],
    });
    script.point("ordered_cast");
    assert_eq!(script.view().turn.unwrap().spells_cast, [1, 1]);
    script.pair();
    let Some(ResolutionPrompt::CopyTarget {
        remaining, targets, ..
    }) = script.game.resolution_prompt(other).unwrap()
    else {
        panic!("replicate prompt")
    };
    assert_eq!(remaining, 1);
    assert!(targets.contains(&Target::Object(artifact)));
    assert!(targets.contains(&Target::Object(trigger)));
    assert!(targets.contains(&Target::Object(surveil)));
    assert!(script.game.resolution_prompt(caster).is_err());
    // The resolving replicate ability remains on the stack during this choice.
    assert!(targets.contains(&Target::Object(replicate)));
    script.trace["copy_targets"] = script.target_labels(&targets);
    script.reject(
        other,
        Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(BAUBLE_HAND)),
            },
        },
    );
    script.resolve(ResolutionChoice::CopyTarget {
        target: Some(Target::Object(artifact)),
    });
    script.point("copy_created");
    assert_eq!(script.view().turn.unwrap().spells_cast, [1, 1]);
    assert!(script.game.trigger_prompt(other).unwrap().is_none());
    script.pair();
    assert!(
        script
            .view()
            .stack
            .iter()
            .any(|spell| spell.object == trigger)
    );
    script.point("artifact_countered");
    script.pair();
    script.surveil(other, "Brainstorm", false, "surveil");
    script.pair();
    script.point("finished");
    assert!(script.view().stack.is_empty());
    assert!(script.view().delayed_triggers.is_empty());
    assert!(
        !script
            .view()
            .state
            .public_objects
            .iter()
            .any(|o| o.spell_copy)
    );
    assert_eq!(script.view().state.library_sizes, [2; 2]);
}

fn delay_branch(script: &mut Script<'_>, counter: bool) {
    let caster = script.caster;
    let other = caster.opponent();
    script.pair();
    script.surveil(caster, "Gilded Drake", counter, "surveil");
    script.point("surveil_resolved");
    assert_eq!(
        script.view().creatures[0].power,
        if counter { 3 } else { 1 }
    );
    script.pair();
    let source = script
        .view()
        .state
        .public_objects
        .iter()
        .find(|o| o.card == BAUBLE && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    assert_ne!(source, BAUBLE_HAND);
    let activation = script
        .game
        .artifact_activation_prompt(caster, source)
        .unwrap();
    assert_eq!(activation.targets, PLAYERS);
    script.reject(
        caster,
        Action::ActivateArtifact {
            source: BAUBLE_HAND,
            target: other,
        },
    );
    script.act(Action::ActivateArtifact {
        source,
        target: other,
    });
    let activated = script.last();
    let view = script.view();
    let grave = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == BAUBLE && o.zone == Zone::Graveyard)
        .unwrap();
    assert_ne!(grave.id, source);
    assert_eq!(view.creatures[0].power, 3);
    assert!(view.characteristics[&Id(1)].abilities.contains("Flying"));
    assert!(view.delayed_triggers.is_empty());
    script.point("activated");
    script.act(Action::Pass);
    let targets = script
        .game
        .cast_prompt_for_payment(other, CONSIGN_HAND, true)
        .unwrap()
        .targets;
    assert!(targets.is_empty());
    script.trace["activation_counter_targets"] = script.target_labels(&targets);
    script.reject(other, consign(activated, 0));
    script.act(Action::Pass);
    let Some(ResolutionPrompt::LookAtLibrary {
        actor,
        player,
        cards,
    }) = script.game.resolution_prompt(caster).unwrap()
    else {
        panic!("look prompt")
    };
    assert_eq!((actor, player), (caster, other));
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].card, "Brainstorm");
    assert!(script.game.resolution_prompt(other).is_err());
    assert!(script.view().delayed_triggers.is_empty());
    script.trace["look"] =
        json!({"actor": script.seat(actor), "player": script.seat(player), "card": cards[0].card});
    script.reject(
        other,
        Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook,
        },
    );
    script.reject(
        caster,
        Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![cards[0].id],
                top: vec![],
            },
        },
    );
    script.resolve(ResolutionChoice::AcknowledgeLook);
    let view = script.view();
    let [delayed] = view.delayed_triggers.as_slice() else {
        panic!("one scheduled draw")
    };
    assert_eq!(
        (delayed.controller, delayed.source, delayed.created_turn),
        (caster, source, 1)
    );
    assert_eq!(view.turn.unwrap().spells_cast[caster.index()], 1);
    script.point("look_resolved");
    for _ in 0..30 {
        if script.view().turn.unwrap().step == Step::Upkeep {
            break;
        }
        let actor = script.game.decision_actor().unwrap();
        match script.game.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(prompt)) => {
                assert_eq!(prompt.required, [Id(1)]);
                script.reject(actor, Action::DeclareAttackers { attackers: vec![] });
                script.act(Action::DeclareAttackers {
                    attackers: prompt.required,
                });
            }
            Some(TurnPrompt::Blockers(prompt)) => {
                assert!(prompt.legal_pairs.is_empty());
                script.act(Action::DeclareBlockers { blocks: vec![] });
            }
            Some(TurnPrompt::CombatDamage(prompt)) => {
                let assignments = if actor == caster {
                    let [source] = prompt.sources.as_slice() else {
                        panic!("one unblocked source")
                    };
                    assert_eq!(source.source, Id(1));
                    assert_eq!(source.recipients, [Target::Player(other)]);
                    vec![DamageAssignment {
                        source: source.source,
                        damage: vec![DamagePortion {
                            recipient: Target::Player(other),
                            amount: source.power,
                        }],
                    }]
                } else {
                    assert!(prompt.sources.is_empty());
                    vec![]
                };
                script.act(Action::AssignCombatDamage { assignments });
            }
            None => script.act(Action::Pass),
            prompt => panic!("unexpected turn prompt {prompt:?}"),
        }
    }
    let view = script.view();
    let turn = view.turn.as_ref().unwrap();
    assert_eq!(
        (turn.number, turn.active, turn.step),
        (2, other, Step::Upkeep)
    );
    assert!(view.delayed_triggers.is_empty());
    assert_eq!(view.state.life[other.index()], 17);
    let [draw] = view.stack.as_slice() else {
        panic!("one upkeep trigger")
    };
    assert_eq!(draw.controller, caster);
    assert!(matches!(draw.kind, SpellKind::TriggeredAbility { source: id, .. } if id == source));
    script.point("upkeep_pending");
    if counter {
        let prompt = script
            .game
            .cast_prompt_for_payment(other, CONSIGN_HAND, true)
            .unwrap();
        assert_eq!(prompt.targets, [Target::Object(draw.object)]);
        script.trace["cast_targets"] = script.target_labels(&prompt.targets);
        script.act(consign(draw.object, 0));
        script.point("upkeep_response");
    }
    script.pair();
    script.point("finished");
    let expected = if counter {
        vec![]
    } else {
        vec!["Gilded Drake"]
    };
    let view = script.view();
    assert_eq!(
        view.state
            .own_hand
            .iter()
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    assert!(view.stack.is_empty());
    assert!(view.delayed_triggers.is_empty());
}

fn run(
    defs: &Definitions,
    branch: Branch,
    caster: Player,
    reject_invalid: bool,
) -> (rules::Recording, Value) {
    let setup = branch.setup(caster);
    let game = Game::with_turns_and_random(defs, &setup, &[]).unwrap();
    let mut script = Script {
        hashes: vec![mtg_replay::hash(game.snapshot()).unwrap()],
        game,
        decisions: vec![],
        trace: json!({}),
        caster,
        reject_invalid,
    };
    script.act(Action::CastSpell {
        spell: BAUBLE_HAND,
        payment: [0; 6],
    });
    let view = script.view();
    let [spell, trigger] = view.stack.as_slice() else {
        panic!("cast then trigger")
    };
    assert!(matches!(
        trigger.kind,
        SpellKind::TriggeredAbility { source: Id(1), .. }
    ));
    script.point("cast");
    match branch {
        Branch::Copy => copy_branch(&mut script, spell.object, trigger.object),
        Branch::KeepDraw => delay_branch(&mut script, false),
        Branch::MillCounter => delay_branch(&mut script, true),
    }
    let mut life = [20; 2];
    let mut libraries = [2; 2];
    let mut hand_sizes = [0; 2];
    let step = if matches!(branch, Branch::Copy) {
        Step::PrecombatMain
    } else {
        life[caster.opponent().index()] = 17;
        libraries[caster.index()] = 1;
        if matches!(branch, Branch::KeepDraw) {
            hand_sizes = [1; 2];
        }
        Step::Upkeep
    };
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("{}-{caster:?}", branch.name()),
        source: Source {
            engine: "project".into(),
            revision: "card08-card18-v1".into(),
            file: INPUT.into(),
            method: branch.name().into(),
            license: "project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: script.hashes.len() - 1,
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(step),
            creatures: None,
            hand_sizes: Some(hand_sizes),
            library_sizes: Some(libraries),
        }],
        decisions: script.decisions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    assert_eq!(recording.checkpoints.len(), script.hashes.len());
    for (index, (point, hash)) in recording.checkpoints.iter().zip(&script.hashes).enumerate() {
        assert_eq!(
            &point.state_hash, hash,
            "{} at checkpoint {index}",
            case.name
        );
    }
    rules::verify(&recording, defs).unwrap();
    (recording, script.trace)
}

fn private_look(recording: &rules::Recording, defs: &Definitions) {
    let setup = recording.case.setup.as_ref().unwrap();
    let viewer = setup.active;
    let other = viewer.opponent();
    let mut changed = setup.clone();
    changed.objects[11].card = "Unholy Heat".into();
    let mut original = Game::with_turns(defs, setup).unwrap();
    let mut changed = Game::with_turns(defs, &changed).unwrap();
    for decision in &recording.case.decisions {
        let resolution = original.resolution_prompt(viewer).ok().flatten();
        if matches!(resolution, Some(ResolutionPrompt::LookAtLibrary { .. })) {
            for actor in PLAYERS {
                assert_eq!(original.observe(actor), changed.observe(actor));
            }
            let Some(ResolutionPrompt::LookAtLibrary { cards, .. }) =
                changed.resolution_prompt(viewer).unwrap()
            else {
                panic!("changed look prompt")
            };
            assert_eq!(cards[0].card, "Unholy Heat");
            for game in [&original, &changed] {
                assert!(game.resolution_prompt(other).is_err());
            }
            let choose = |game: &Game<'_>| {
                let mut budget = WorkBudget { remaining: 10_000 };
                let choice = mtg_runner::choose_decision(
                    game,
                    &mut GeneralistPolicy::new(defs),
                    &mut budget,
                )
                .unwrap();
                (choice, budget.remaining)
            };
            assert_eq!(choose(&original), choose(&changed));
            assert_eq!(choose(&original).0, *decision);
            return;
        }
        original.act(decision.actor, &decision.action).unwrap();
        changed.act(decision.actor, &decision.action).unwrap();
    }
    panic!("look choice missing");
}

#[test]
fn registered_channeler_and_bauble_interactions_replay_for_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for branch in [Branch::KeepDraw, Branch::MillCounter, Branch::Copy] {
        for caster in PLAYERS {
            let (recording, trace) = run(&defs, branch, caster, true);
            let (clean, clean_trace) = run(&defs, branch, caster, false);
            let bytes = serde_json::to_vec(&recording).unwrap();
            assert_eq!(bytes, serde_json::to_vec(&clean).unwrap());
            let mut decoded: rules::Recording = serde_json::from_slice(&bytes).unwrap();
            rules::verify(&decoded, &defs).unwrap();
            let private_prompt = decoded
                .checkpoints
                .iter_mut()
                .find_map(|checkpoint| match &mut checkpoint.resolution_prompt {
                    Some(ResolutionPrompt::LookAtLibrary { cards, .. })
                    | Some(ResolutionPrompt::Surveil { cards, .. }) => Some(cards),
                    _ => None,
                })
                .unwrap();
            private_prompt[0].card = "Unholy Heat".into();
            assert_eq!(
                rules::verify(&decoded, &defs).unwrap_err(),
                "rules recording mismatch"
            );
            assert_eq!(trace, clean_trace);
            if !matches!(branch, Branch::Copy) {
                private_look(&recording, &defs);
            }
            if let Some(out) = std::env::var_os("MTG_CHANNELER_BAUBLE_OUTPUT") {
                let out = std::path::Path::new(&out);
                std::fs::write(
                    out.join(format!("{}.rules.json", recording.case.name)),
                    bytes,
                )
                .unwrap();
                std::fs::write(
                    out.join(format!("{}.trace.json", recording.case.name)),
                    serde_json::to_vec_pretty(&trace).unwrap(),
                )
                .unwrap();
            }
            let native = branch.native();
            let actual = trace.as_object().unwrap();
            let expected = native.as_object().unwrap();
            assert_eq!(
                actual.keys().collect::<Vec<_>>(),
                expected.keys().collect::<Vec<_>>()
            );
            for (point, state) in expected {
                assert_eq!(&actual[point], state, "{} at {point}", recording.case.name);
            }
        }
    }
}
