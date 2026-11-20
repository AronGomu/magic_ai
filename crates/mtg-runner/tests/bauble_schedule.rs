//! Printed Bauble with public actions in native and authored scheduling setups.
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::PathBuf};

const BAUBLE: &str = "Mishra's Bauble";
const SOURCE: ObjectId = ObjectId(1);
const EXTRA_UPKEEP: &str = "extra-upkeep";
const SKIPPED_UPKEEP: &str = "skipped-upkeep";
const EON_HUB: &str = "eon-hub";
const EXTRA_TURN: &str = "extra-turn";
const SKIPPED_TURN: &str = "skipped-turn";
const TIME_WALK: &str = "Time Walk";
const MEDITATE: &str = "Meditate";
const BORROWED_MORNING: &str = "Borrowed Morning";
const MISSED_MORNING: &str = "Missed Morning";

#[derive(Deserialize)]
struct Fixture {
    common: Vec<SetupObject>,
    cases: BTreeMap<String, Vec<SetupObject>>,
}

fn scenario(fixture: &Fixture, branch: &str, caster: Player) -> (Definitions, Setup, Flow) {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let case = if branch == EON_HUB {
        SKIPPED_UPKEEP
    } else {
        branch
    };
    let mut extras = fixture.cases[case].clone();
    if matches!(branch, EON_HUB | EXTRA_TURN | SKIPPED_TURN) {
        return (defs, fixture.setup(extras, caster), Flow::BeginningTurns);
    }
    let other = caster.opponent();
    let (name, timing, cost, instructions, flow) = match branch {
        EXTRA_UPKEEP => {
            // Rust has the instruction, but no enchanted-player first-upkeep watcher.
            assert_eq!(extras[0].card, "Paradox Haze");
            extras[0].card = BORROWED_MORNING.into();
            extras[0].owner = Player::Two;
            (
                BORROWED_MORNING,
                SpellTiming::Instant,
                ManaCost::default(),
                vec![Instruction::ExtraUpkeep],
                Flow::BeginningTurns,
            )
        }
        SKIPPED_UPKEEP => {
            // Retain the historical one-shot Rust comparison separately from
            // the printed Eon Hub scenario.
            assert_eq!(extras[0].card, "Eon Hub");
            assert_eq!(extras.remove(1).card, "Disenchant");
            extras[0].card = MISSED_MORNING.into();
            extras[0].zone = Zone::Hand;
            (
                MISSED_MORNING,
                SpellTiming::Sorcery,
                ManaCost::default(),
                vec![Instruction::SkipNextUpkeep { player: other }],
                Flow::Turns,
            )
        }
        _ => unreachable!(),
    };
    assert!(defs.get(name).is_none(), "{name} already registered");
    defs.insert(
        name.into(),
        Definition::Spell {
            cost,
            timing,
            instructions,
        },
    );
    (defs, fixture.setup(extras, caster), flow)
}

impl Fixture {
    fn load() -> Self {
        serde_json::from_str(include_str!("../../../fixtures/card18-m08/setup.json")).unwrap()
    }

    fn setup(&self, extras: Vec<SetupObject>, caster: Player) -> Setup {
        let mut objects: Vec<_> = self.common.iter().cloned().chain(extras).collect();
        if caster == Player::Two {
            for item in &mut objects {
                item.owner = item.owner.opponent();
            }
        }
        Setup {
            active: caster,
            life: [20; 2],
            objects,
        }
    }
}

fn role(player: Player, caster: Player) -> Player {
    if player == caster {
        Player::One
    } else {
        Player::Two
    }
}

struct Script<'a> {
    caster: Player,
    game: Game<'a>,
    decisions: Vec<Decision>,
    live_views: Vec<[View; 2]>,
}

impl<'a> Script<'a> {
    fn new(caster: Player, game: Game<'a>) -> Self {
        let live_views = vec![[Player::One, Player::Two].map(|seat| game.observe(seat))];
        Self {
            caster,
            game,
            decisions: vec![],
            live_views,
        }
    }

    fn views(&self) -> [View; 2] {
        [Player::One, Player::Two].map(|seat| self.game.observe(seat))
    }

    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
        self.live_views.push(self.views());
    }

    fn pair(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn give_priority_to(&mut self, actor: Player) {
        if self.game.decision_actor() != Some(actor) {
            self.act(Action::Pass);
        }
        assert_eq!(self.game.decision_actor(), Some(actor));
    }

    fn hand_card(&self, actor: Player, name: &str) -> ObjectId {
        self.game
            .observe(actor)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == name)
            .unwrap()
            .id
    }

    fn announce(&mut self, actor: Player, name: &str, blue: u16) {
        self.give_priority_to(actor);
        let spell = self.hand_card(actor, name);
        let view = self.game.observe(actor);
        let lands = view.state.public_objects.iter().filter(|o| {
            o.zone == Zone::Battlefield && o.controller == actor && o.card == "Island" && !o.tapped
        });
        for land in lands.take(usize::from(blue)) {
            self.act(Action::TapLand {
                source: land.id,
                mana: Mana::Blue,
            });
        }
        let mut payment = [0; 6];
        payment[Mana::Blue.index()] = blue;
        self.act(Action::CastSpell { spell, payment });
    }

    fn cast(&mut self, actor: Player, name: &str, blue: u16) {
        self.announce(actor, name, blue);
        self.pair();
    }

    fn disenchant_eon_hub(&mut self) {
        let actor = self.caster.opponent();
        assert_eq!(self.game.decision_actor(), Some(actor));
        let view = self.game.observe(actor);
        let spell = view
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Disenchant")
            .unwrap()
            .id;
        let hub = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Eon Hub" && o.zone == Zone::Battlefield)
            .unwrap()
            .id;
        let target = Target::Object(hub);
        let prompt = self
            .game
            .cast_prompt_for_payment(actor, spell, true)
            .unwrap();
        assert_eq!(prompt.targets, [target]);
        let white = Mana::White.index();
        assert_eq!((prompt.cost.generic, prompt.cost.required[white]), (1, 1));
        let mut payment = [0; 6];
        for (card, mana) in [("Island", Mana::Blue), ("Plains", Mana::White)] {
            let source = view
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Zone::Battlefield && o.controller == actor && o.card == card)
                .unwrap()
                .id;
            self.act(Action::TapLand { source, mana });
            payment[mana.index()] = 1;
        }
        self.act(Action::Cast {
            spell,
            target,
            payment,
        });
        let stacked = self.game.observe(actor);
        assert!(matches!(stacked.stack.as_slice(), [Spell {
            controller,
            kind: SpellKind::Targeted { target: chosen, effect: Effect::DestroyArtifactOrEnchantment },
            ..
        }] if *controller == actor && *chosen == target));
        assert!(
            stacked
                .state
                .public_objects
                .iter()
                .any(|o| o.id == hub && o.zone == Zone::Battlefield)
        );
        self.pair();
        let resolved = self.game.observe(actor);
        assert!(resolved.stack.is_empty());
        assert!(resolved.state.public_objects.iter().any(|o| {
            o.card == "Eon Hub"
                && o.owner == self.caster
                && o.zone == Zone::Graveyard
                && o.id != hub
        }));
        assert!(
            resolved.state.public_objects.iter().any(|o| {
                o.card == "Disenchant" && o.owner == actor && o.zone == Zone::Graveyard
            })
        );
    }

    fn bauble(&mut self, turn: u32, upkeep: u32, trace: &mut Value) {
        self.give_priority_to(self.caster);
        self.act(Action::ActivateArtifact {
            source: SOURCE,
            target: self.caster,
        });
        let activation = self.point(upkeep);
        assert_eq!(activation["players"][0]["graveyard"], json!([BAUBLE]));
        assert_eq!(activation["pending_bauble"], false);
        trace["points"]["activation"] = activation;
        self.pair();
        let Some(ResolutionPrompt::LookAtLibrary {
            actor,
            player,
            cards,
        }) = self.game.resolution_prompt(self.caster).unwrap()
        else {
            panic!("missing Bauble look");
        };
        assert_eq!((actor, player), (self.caster, self.caster));
        assert_eq!(cards.len(), 1);
        assert_eq!(
            self.game.resolution_prompt(self.caster.opponent()),
            Err(Error::Priority)
        );
        assert_eq!(
            cards[0].card,
            trace["points"]["activation"]["players"][0]["library"][0]
        );
        trace["look"] = json!({"actor": "One", "card": cards[0].card});
        self.act(Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook,
        });
        let view = self.game.observe(self.caster);
        let [draw] = view.delayed_triggers.as_slice() else {
            panic!("Bauble must schedule one draw");
        };
        assert_eq!(draw.created_turn, turn);
        assert_eq!(
            (draw.source, draw.source_card.as_str(), draw.controller),
            (SOURCE, BAUBLE, self.caster)
        );
        assert_eq!(draw.instructions, [Instruction::Draw { count: 1 }]);
        let post_look = self.point(upkeep);
        assert_eq!(
            post_look["players"],
            trace["points"]["activation"]["players"]
        );
        trace["points"]["look_resolved"] = post_look;
    }

    fn point(&self, upkeep: u32) -> Value {
        let [one, two] = self.views();
        assert_eq!(one.turn, two.turn);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.delayed_triggers, two.delayed_triggers);
        let turn = one.turn.as_ref().unwrap();
        // Inspector projection of ordered libraries. Replays also bind each
        // separate permitted view, which hides these orders from both seats.
        let snapshot = serde_json::to_value(self.game.snapshot()).unwrap();
        let players = [self.caster, self.caster.opponent()].map(|p| {
            let view = if p == Player::One { &one } else { &two };
            let library: Vec<_> = snapshot["turn"]["libraries"][p.index()]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| &snapshot["state"]["objects"][id.to_string()]["card"])
                .collect();
            let mut hand: Vec<_> = view.state.own_hand.iter().map(|o| &o.card).collect();
            let mut graveyard: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard && o.owner == p)
                .map(|o| &o.card)
                .collect();
            let mut battlefield: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield && o.controller == p)
                .map(|o| format!("{}|{}", o.card, o.tapped))
                .collect();
            hand.sort();
            graveyard.sort();
            battlefield.sort();
            json!({"hand": hand, "library": library, "graveyard": graveyard,
                "battlefield": battlefield, "life": view.state.life[p.index()]})
        });
        let stack: Vec<_> = one.stack.iter().map(|spell| {
            assert_eq!(spell.controller, self.caster);
            match &spell.kind {
                SpellKind::TargetedAbility {
                    source, source_card, target, effect: Effect::LookAndDelayedDraw { look: 1, draw: 1 },
                } => {
                    assert_eq!((*source, source_card.as_str(), *target), (SOURCE, BAUBLE, Target::Player(self.caster)));
                    json!({"source": BAUBLE, "controller": "One", "kind": "look", "target": "One"})
                }
                SpellKind::TriggeredAbility { source, source_card, instructions } => {
                    assert_eq!((*source, source_card.as_str()), (SOURCE, BAUBLE));
                    assert_eq!(instructions, &[Instruction::Draw { count: 1 }]);
                    json!({"source": BAUBLE, "controller": "One", "kind": "draw"})
                }
                other => panic!("unexpected stack entry {other:?}"),
            }
        }).collect();
        json!({
            "turn": turn.number, "active": role(turn.active, self.caster), "step": turn.step,
            "upkeeps": upkeep, "extra_turn": turn.schedule.next_regular_turn.is_some(),
            "players": players, "stack": stack, "pending_bauble": !one.delayed_triggers.is_empty(),
        })
    }

    fn turn(&self) -> TurnView {
        self.game.observe(self.caster).turn.unwrap()
    }

    fn finish_main_to_end(&mut self) {
        for _ in 0..24 {
            if self.turn().step == Step::End {
                return;
            }
            let actor = self.game.decision_actor().unwrap();
            self.act(match self.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
                None => Action::Pass,
                other => panic!("unexpected turn prompt: {other:?}"),
            });
        }
        panic!("end step not reached");
    }

    fn verify(self, defs: &Definitions, setup: Setup, flow: Flow, branch: &str, trace: &Value) {
        let name = format!("{branch}-{:?}", self.caster);
        let final_view = &self.live_views.last().unwrap()[0];
        let (revision, method) = match branch {
            EON_HUB => (
                "card18-m08-eon-hub-v1",
                "authored public actions using the registered Eon Hub, Disenchant and Bauble definitions",
            ),
            EXTRA_TURN | SKIPPED_TURN => (
                "card18-m08-printed-turn-spells-v1",
                "authored public actions using the registered Time Walk, Meditate and Bauble definitions",
            ),
            _ => (
                "card18-m08-bauble-schedule-v1",
                "authored public actions using the registered Bauble definition",
            ),
        };
        let case = Case {
            schema: 5,
            flow,
            name: name.clone(),
            source: Source {
                engine: "project".into(),
                revision: revision.into(),
                file: "crates/mtg-runner/tests/bauble_schedule.rs".into(),
                method: method.into(),
                license: "project-original".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: self.decisions.len(),
                life: final_view.state.life,
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: Some(final_view.state.hand_sizes),
                library_sizes: Some(final_view.state.library_sizes),
            }],
            decisions: self.decisions,
        };
        let recording = rules::execute(&case, defs).unwrap();
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        let definitions = serde_json::to_vec_pretty(defs).unwrap();
        let decoded: rules::Recording = serde_json::from_slice(&bytes).unwrap();
        let decoded_defs: Definitions = serde_json::from_slice(&definitions).unwrap();
        rules::verify(&decoded, &decoded_defs).unwrap();
        assert_eq!(decoded.checkpoints.len(), self.live_views.len());
        for (checkpoint, expected) in decoded.checkpoints.iter().zip(self.live_views) {
            assert_eq!(checkpoint.observations, expected);
        }
        let mut altered = decoded;
        let pending = altered
            .checkpoints
            .iter_mut()
            .find(|p| !p.observations[1].delayed_triggers.is_empty())
            .unwrap();
        pending.observations[1].delayed_triggers[0].created_turn += 1;
        assert_eq!(
            rules::verify(&altered, &decoded_defs).unwrap_err(),
            "rules recording mismatch"
        );

        if let Some(dir) = std::env::var_os("MTG_BAUBLE_SCHEDULE_EVIDENCE") {
            let dir = PathBuf::from(dir);
            fs::write(dir.join(format!("{name}.replay.json")), bytes).unwrap();
            fs::write(dir.join(format!("{name}.definitions.json")), definitions).unwrap();
            fs::write(
                dir.join(format!("{name}.json")),
                serde_json::to_vec_pretty(trace).unwrap(),
            )
            .unwrap();
        }
        println!(
            "{name}: {} decisions, verified both views",
            recording.case.decisions.len()
        );
    }
}

#[test]
fn printed_bauble_through_turn_schedule_in_both_seats() {
    run_schedule(&[EXTRA_UPKEEP, SKIPPED_UPKEEP]);
}

#[test]
fn registered_turn_spells_through_bauble_in_both_seats() {
    run_schedule(&[EXTRA_TURN, SKIPPED_TURN]);
}

#[test]
fn meditate_processes_each_draw_before_scheduling_the_skip() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let archive = "Blind Archive";
    let watcher = "Orcish Bowmasters";
    assert!(
        defs.insert(
            archive.into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::MayReplaceDraw {
                    player: DrawPlayer::You,
                    replacement: DrawReplacement::ExileTop,
                }]
                .into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        )
        .is_none()
    );
    let fixture = Fixture::load();
    let mut extras = fixture.cases[SKIPPED_TURN].clone();
    extras.extend([
        SetupObject {
            card: archive.into(),
            owner: Player::Two,
            zone: Zone::Battlefield,
        },
        SetupObject {
            card: watcher.into(),
            owner: Player::One,
            zone: Zone::Battlefield,
        },
    ]);
    for active in [Player::One, Player::Two] {
        let caster = active.opponent();
        let setup = fixture.setup(extras.clone(), active);
        for replacements in [[false; 4], [true, false, true, false], [true; 4]] {
            let game = Game::with_turns_and_random(&defs, &setup, &[]).unwrap();
            let mut script = Script::new(active, game);
            script.finish_main_to_end();
            script.announce(caster, MEDITATE, 3);
            script.pair();

            let mut drawn = vec![];
            let mut exiled = vec![];
            for (index, (card, replace)) in ["Forest", "Mountain", "Plains", "Swamp"]
                .into_iter()
                .zip(replacements)
                .enumerate()
            {
                let prompt = script.game.replacement_prompt(caster).unwrap().unwrap();
                assert_eq!(prompt.actor, caster);
                assert_eq!(prompt.event, ReplacementEvent::Draw { draw: caster });
                let [effect] = prompt.effects.as_slice() else {
                    panic!("expected one optional replacement");
                };
                assert_eq!(effect.source_card, archive);
                assert!(prompt.confirm);
                assert_eq!(script.game.replacement_prompt(active), Err(Error::Priority));
                assert_eq!(
                    script.game.priority_prompt(caster),
                    Err(Error::PendingDecision)
                );
                assert_eq!(script.game.trigger_prompt(active).unwrap(), None);

                let view = script.game.observe(caster);
                assert_eq!(view.turn.unwrap().schedule, TurnSchedule::default());
                assert_eq!(view.state.library_sizes[caster.index()], 8 - index);
                assert_eq!(view.state.own_hand.len(), drawn.len());
                assert!(matches!(view.stack.as_slice(), [spell] if spell.controller == caster));
                script.act(Action::ConfirmReplacement {
                    effect: effect.id,
                    accept: replace,
                });
                if replace {
                    exiled.push(card);
                } else {
                    drawn.push(card);
                }
            }

            let mut skip_turns = [0; 2];
            skip_turns[caster.index()] = 1;
            let turn = script.turn();
            assert_eq!(
                (turn.number, turn.active, turn.step),
                (1, active, Step::End)
            );
            assert_eq!(turn.schedule.skip_turns, skip_turns);
            let point = script.point(0);
            assert_eq!(point["players"][1]["hand"], json!(drawn));
            assert_eq!(point["players"][1]["graveyard"], json!([MEDITATE]));
            assert_eq!(
                point["players"][1]["library"],
                json!(["Forest", "Island", "Plains", "Swamp"])
            );
            let view = script.game.observe(caster);
            let actual_exiled: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Exile && o.owner == caster)
                .map(|o| o.card.as_str())
                .collect();
            assert_eq!(actual_exiled, exiled);

            let triggers = script.game.trigger_prompt(active).unwrap();
            if drawn.is_empty() {
                assert!(triggers.is_none());
            } else {
                let triggers = triggers.unwrap();
                assert_eq!(triggers.abilities.len(), drawn.len());
                assert!(triggers.abilities.iter().all(|ability| {
                    ability.controller == active
                        && matches!(&ability.kind, SpellKind::PendingTargetedTrigger {
                            source_card, ..
                        } if source_card == watcher)
                }));
            }
        }
    }
}

#[test]
fn time_walk_copy_schedules_for_its_controller_and_meditate_skips_the_newest_turn() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let copier = "Copy the Spell";
    assert!(
        defs.insert(
            copier.into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CopyInstantOrSorcery {
                    count: 1,
                    may_choose_new_targets: false,
                },
            },
        )
        .is_none()
    );
    let fixture = Fixture::load();
    let mut extras = fixture.cases[EXTRA_TURN].clone();
    extras.extend([
        SetupObject {
            card: copier.into(),
            owner: Player::Two,
            zone: Zone::Hand,
        },
        SetupObject {
            card: MEDITATE.into(),
            owner: Player::One,
            zone: Zone::Hand,
        },
    ]);
    extras.extend((0..3).map(|_| SetupObject {
        card: "Island".into(),
        owner: Player::One,
        zone: Zone::Battlefield,
    }));
    for active in [Player::One, Player::Two] {
        let other = active.opponent();
        let setup = fixture.setup(extras.clone(), active);
        let game = Game::with_beginning_turns(&defs, &setup, &[]).unwrap();
        let mut script = Script::new(active, game);
        script.pair();
        script.announce(active, TIME_WALK, 2);
        let walk = script.game.observe(active).stack[0].object;
        script.give_priority_to(other);
        script.act(Action::Cast {
            spell: script.hand_card(other, copier),
            target: Target::Object(walk),
            payment: [0; 6],
        });
        script.pair();
        script.pair();
        assert_eq!(script.turn().schedule.extra_turns, [other]);
        script.pair();
        assert_eq!(script.turn().schedule.extra_turns, [other, active]);
        script.cast(active, MEDITATE, 3);
        assert_eq!(script.turn().schedule.skip_turns[active.index()], 1);
        script.finish_main_to_end();
        script.pair();

        let turn = script.turn();
        assert_eq!(
            (turn.number, turn.active, turn.step),
            (2, other, Step::Upkeep)
        );
        assert_eq!(turn.schedule.next_regular_turn, Some(other));
        assert!(turn.schedule.extra_turns.is_empty());
        assert_eq!(turn.schedule.skip_turns, [0; 2]);
        script.pair();
        script.pair();
        script.finish_main_to_end();
        script.pair();
        let turn = script.turn();
        assert_eq!(
            (turn.number, turn.active, turn.step),
            (3, other, Step::Upkeep)
        );
        assert_eq!(turn.schedule, TurnSchedule::default());
    }
}

#[test]
fn printed_eon_hub_and_disenchant_through_bauble_in_both_seats() {
    run_schedule(&[EON_HUB]);
}

#[test]
fn registered_eon_hub_casts_for_five_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    let caster = Player::One;
    let mut objects = vec![SetupObject {
        card: "Eon Hub".into(),
        owner: caster,
        zone: Zone::Hand,
    }];
    objects.extend((0..5).map(|_| SetupObject {
        card: "Island".into(),
        owner: caster,
        zone: Zone::Battlefield,
    }));
    objects.push(SetupObject {
        card: "Forest".into(),
        owner: caster.opponent(),
        zone: Zone::Library,
    });
    let game = Game::with_beginning_turns(
        &defs,
        &Setup {
            active: caster,
            life: [20; 2],
            objects,
        },
        &[],
    )
    .unwrap();
    let mut script = Script::new(caster, game);
    assert_eq!(script.turn().step, Step::Upkeep);
    script.pair();
    assert_eq!(script.turn().step, Step::PrecombatMain);
    script.cast(caster, "Eon Hub", 5);
    assert_eq!(
        script.point(1)["players"][0]["battlefield"],
        json!([
            "Eon Hub|false",
            "Island|true",
            "Island|true",
            "Island|true",
            "Island|true",
            "Island|true"
        ])
    );
    script.finish_main_to_end();
    script.pair();
    assert_eq!(script.turn().step, Step::Draw);
    assert_eq!(script.point(0)["players"][1]["hand"], json!(["Forest"]));
}

fn run_schedule(branches: &[&str]) {
    let fixture = Fixture::load();
    for &branch in branches {
        for caster in [Player::One, Player::Two] {
            let other = caster.opponent();
            let (defs, setup, flow) = scenario(&fixture, branch, caster);
            let game = match flow {
                Flow::BeginningTurns => Game::with_beginning_turns(&defs, &setup, &[]),
                Flow::Turns => Game::with_turns_and_random(&defs, &setup, &[]),
                _ => unreachable!(),
            }
            .unwrap();
            let mut script = Script::new(caster, game);
            let mut trace = json!({"points": {}});
            if branch == EXTRA_TURN {
                let walk = script.hand_card(caster, TIME_WALK);
                assert_eq!(script.turn().step, Step::Upkeep);
                assert_eq!(
                    script
                        .game
                        .spell_cast_prompt_for_payment(caster, walk, true),
                    Err(Error::Timing)
                );
            }
            let fire_turn = if matches!(branch, EXTRA_UPKEEP | SKIPPED_UPKEEP | EON_HUB) {
                3
            } else {
                2
            };
            for number in 1..=4 {
                let prefix = format!("turn_{number}_");
                let mut upkeep = 0;
                assert_eq!(script.turn().number, number);
                if branch == EON_HUB {
                    assert_eq!(script.turn().schedule, TurnSchedule::default());
                    assert_eq!(
                        script.turn().step,
                        match number {
                            1 => Step::PrecombatMain,
                            2 => Step::Draw,
                            _ => Step::Upkeep,
                        }
                    );
                }
                while script.turn().step == Step::Upkeep {
                    upkeep += 1;
                    assert!(upkeep <= 2);
                    let begin = script.point(upkeep);
                    trace["points"][format!("{prefix}upkeep_{upkeep}_begin")] = begin.clone();
                    let fires = number == fire_turn && upkeep == 1;
                    assert_eq!(begin["stack"].as_array().unwrap().len(), usize::from(fires));
                    if fires {
                        assert_eq!(begin["pending_bauble"], false);
                        script.pair();
                        let end = script.point(upkeep);
                        assert_eq!(end["players"][1], begin["players"][1]);
                        assert_eq!(
                            end["players"][0]["library"],
                            json!(&begin["players"][0]["library"].as_array().unwrap()[1..])
                        );
                        assert_eq!(
                            end["players"][0]["hand"],
                            json!([begin["players"][0]["library"][0]])
                        );
                    }
                    if branch == EXTRA_UPKEEP && number == 2 {
                        if upkeep == 1 {
                            script.cast(other, BORROWED_MORNING, 0);
                            assert_eq!(script.turn().schedule.extra_upkeeps, 1);
                            script.bauble(number, upkeep, &mut trace);
                        } else {
                            assert_eq!(begin["pending_bauble"], true);
                        }
                    }
                    trace["points"][format!("{prefix}upkeep_{upkeep}_end")] = script.point(upkeep);
                    script.pair();
                }
                if script.turn().step == Step::Draw {
                    assert!(number > 1);
                    let draw = script.point(upkeep);
                    if matches!(branch, SKIPPED_UPKEEP | EON_HUB) && number == 2 {
                        assert_eq!(upkeep, 0);
                        assert_eq!(draw["pending_bauble"], true);
                    }
                    trace["points"][format!("{prefix}draw")] = draw;
                    script.pair();
                }
                assert_eq!(script.turn().step, Step::PrecombatMain);
                if number == 1 {
                    if branch != EXTRA_UPKEEP {
                        script.bauble(number, upkeep, &mut trace);
                    }
                    match branch {
                        EXTRA_TURN => {
                            script.announce(caster, TIME_WALK, 2);
                            assert_eq!(script.turn().schedule, TurnSchedule::default());
                            script.pair();
                            assert_eq!(script.turn().schedule.extra_turns, [caster]);
                        }
                        SKIPPED_UPKEEP => {
                            script.cast(caster, MISSED_MORNING, 0);
                            assert_eq!(script.turn().schedule.skip_upkeeps[other.index()], 1);
                        }
                        _ => {}
                    }
                }
                if branch == EON_HUB && number == 2 {
                    script.disenchant_eon_hub();
                    assert_eq!(script.point(upkeep)["pending_bauble"], true);
                }
                trace["points"][format!("{prefix}main")] = script.point(upkeep);
                if number == 4 {
                    break;
                }
                script.finish_main_to_end();
                if branch == SKIPPED_TURN && number == 1 {
                    script.announce(other, MEDITATE, 3);
                    assert_eq!(script.turn().schedule, TurnSchedule::default());
                    script.pair();
                    let mut skip_turns = [0; 2];
                    skip_turns[other.index()] = 1;
                    assert_eq!(script.turn().schedule.skip_turns, skip_turns);
                }
                trace["points"][format!("{prefix}end")] = script.point(upkeep);
                script.pair();
            }
            script.verify(&defs, setup, flow, branch, &trace);
        }
    }
}
