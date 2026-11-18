use mtg_core::{ObjectId as Id, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn definitions() -> Definitions {
    let mut defs = Definitions::from([
        (
            "Hollow Quay".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        (
            "Echo Dial".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: Some(ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 }),
                static_abilities: Default::default(),
            },
        ),
        (
            "Morning Bell".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
    ]);
    defs.set_phase_watchers(
        "Morning Bell",
        vec![PhaseWatcher {
            event: PhaseEvent::Upkeep,
            ability: PhaseAbility::DamageController { amount: 2 },
        }],
    )
    .unwrap();
    defs
}

fn instant(defs: &mut Definitions, card: &str, instructions: Vec<Instruction>) {
    defs.insert(
        card.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions,
        },
    );
}

struct Script<'a> {
    game: Game<'a>,
    decisions: Vec<Decision>,
}

impl Script<'_> {
    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
    }

    fn pair(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn cast(&mut self, spell: u64) {
        self.act(Action::CastSpell {
            spell: Id(spell),
            payment: [0; 6],
        });
        self.pair();
    }

    fn dial(&mut self, source: u64, target: Player) {
        self.act(Action::ActivateArtifact {
            source: Id(source),
            target,
        });
        self.pair();
        self.act(Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook,
        });
    }

    fn boundary(&mut self) {
        let current = self.game.observe(Player::One).turn.unwrap().number;
        for _ in 0..40 {
            if self.game.observe(Player::One).turn.unwrap().number != current {
                return;
            }
            let actor = self.game.decision_actor().unwrap();
            self.act(match self.game.turn_prompt(actor).unwrap() {
                None => Action::Pass,
                Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
                Some(TurnPrompt::Discard(prompt)) => Action::Discard {
                    cards: prompt.candidates[..prompt.count].to_vec(),
                },
                prompt => panic!("unexpected turn prompt: {prompt:?}"),
            });
        }
        panic!("turn did not advance");
    }

    fn at(&self, number: u32, active: Player, step: Step) -> View {
        let [a, b] = [Player::One, Player::Two].map(|seat| self.game.observe(seat));
        assert_eq!(a.turn, b.turn);
        assert_eq!(a.delayed_triggers, b.delayed_triggers);
        assert_eq!(a.stack, b.stack);
        let turn = a.turn.as_ref().unwrap();
        assert_eq!(
            (turn.number, turn.active, turn.step),
            (number, active, step)
        );
        a
    }

    fn verify(self, defs: &Definitions, setup: Setup, flow: Flow, name: &str) {
        let name = format!("{name}-seat-{}", setup.active.index() + 1);
        let final_views = [Player::One, Player::Two].map(|p| self.game.observe(p));
        let view = &final_views[0];
        let case = Case {
            schema: 5,
            flow,
            name: name.clone(),
            source: Source {
                engine: "project".into(),
                revision: "m08-turn-schedule-v1".into(),
                file: "crates/mtg-runner/tests/m08_turn_schedule.rs".into(),
                method: "scripted public engine actions".into(),
                license: "project-original".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: self.decisions.len(),
                life: view.state.life,
                stack_size: view.stack.len(),
                progress: Progress::Active,
                step: Some(view.turn.as_ref().unwrap().step),
                creatures: None,
                hand_sizes: Some(view.state.hand_sizes),
                library_sizes: Some(view.state.library_sizes),
            }],
            decisions: self.decisions,
        };
        let recording = rules::execute(&case, defs).unwrap();
        assert_eq!(
            recording.checkpoints.last().unwrap().observations,
            final_views
        );
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        let decoded: rules::Recording = serde_json::from_slice(&bytes).unwrap();
        rules::verify(&decoded, defs).unwrap();
        let mut tampered = decoded.clone();
        let scheduled = tampered
            .checkpoints
            .iter_mut()
            .find_map(|checkpoint| {
                let turn = checkpoint.observations[1].turn.as_mut()?;
                (turn.schedule != TurnSchedule::default()).then_some(&mut turn.schedule)
            })
            .unwrap();
        scheduled.extra_upkeeps += 1;
        assert_eq!(
            rules::verify(&tampered, defs).unwrap_err(),
            "rules recording mismatch"
        );
        let mut stale = decoded;
        stale.schema -= 1;
        assert!(rules::verify(&stale, defs).unwrap_err().contains("schema"));
        if let Some(dir) = std::env::var_os("MTG_M08_TURN_EVIDENCE") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join(format!("{name}.json")), bytes).unwrap();
            std::fs::write(
                dir.join(format!("{name}-definitions.json")),
                serde_json::to_vec_pretty(defs).unwrap(),
            )
            .unwrap();
        }
    }
}

fn trigger_source(spell: &Spell) -> Id {
    let SpellKind::TriggeredAbility { source, .. } = spell.kind else {
        panic!("expected upkeep trigger: {spell:?}");
    };
    source
}

#[test]
fn extra_turns_and_skips_preserve_cleanup_and_apnap() {
    for active in [Player::One, Player::Two] {
        let other = active.opponent();
        let mut defs = definitions();
        instant(
            &mut defs,
            "Fold the Calendar",
            vec![
                Instruction::ExtraTurn { player: other },
                Instruction::ExtraTurn { player: active },
                Instruction::ExtraTurn { player: other },
                Instruction::SkipNextTurn { player: other },
                Instruction::SkipNextUpkeep { player: active },
            ],
        );
        let mut objects = vec![
            object("Echo Dial", active, Zone::Battlefield),
            object("Echo Dial", other, Zone::Battlefield),
            object("Morning Bell", active, Zone::Battlefield),
            object("Morning Bell", other, Zone::Battlefield),
            object("Fold the Calendar", active, Zone::Hand),
            object("Hollow Quay", active, Zone::Hand),
        ];
        objects.extend((0..8).map(|_| object("Hollow Quay", active, Zone::Hand)));
        for owner in [active, other] {
            objects.extend((0..4).map(|_| object("Hollow Quay", owner, Zone::Library)));
        }
        let setup = Setup {
            active,
            life: [20; 2],
            objects,
        };
        let mut script = Script {
            game: Game::with_turns_and_random(&defs, &setup, &[]).unwrap(),
            decisions: vec![],
        };
        script.act(Action::PlayLand { land: Id(6) });
        let quay = script
            .game
            .observe(active)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == "Hollow Quay" && o.zone == Zone::Battlefield)
            .unwrap()
            .id;
        script.dial(1, other);
        script.act(Action::Pass);
        script.dial(2, active);
        script.cast(5);
        let view = script.at(1, active, Step::PrecombatMain);
        let turn = view.turn.unwrap();
        assert_eq!(turn.lands_played, 1);
        assert_eq!(turn.spells_cast[active.index()], 1);
        assert_eq!(turn.schedule.extra_turns, [other, active, other]);
        assert_eq!(
            view.delayed_triggers
                .iter()
                .map(|t| (t.source, t.controller, t.created_turn))
                .collect::<Vec<_>>(),
            [(Id(1), active, 1), (Id(2), other, 1)]
        );
        script.act(Action::TapLand {
            source: quay,
            mana: Mana::Blue,
        });
        assert!(
            script
                .game
                .observe(active)
                .state
                .public_objects
                .iter()
                .find(|o| o.id == quay)
                .unwrap()
                .tapped
        );

        script.boundary();
        let view = script.at(2, active, Step::Draw);
        let turn = view.turn.unwrap();
        assert_eq!(turn.schedule.extra_turns, [other]);
        assert_eq!(turn.schedule.next_regular_turn, Some(other));
        assert_eq!(turn.schedule.skip_turns, [0; 2]);
        assert_eq!(turn.schedule.skip_upkeeps, [0; 2]);
        assert_eq!(turn.lands_played, 0);
        assert_eq!(turn.spells_cast, [0; 2]);
        assert_eq!(turn.draws_this_draw_step[active.index()], 1);
        assert_eq!(view.state.hand_sizes[active.index()], 8);
        assert_eq!(view.delayed_triggers.len(), 2);
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert!(view.stack.is_empty());
        assert!(
            !view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == quay)
                .unwrap()
                .tapped
        );
        assert!(
            script
                .decisions
                .iter()
                .any(|d| matches!(d.action, Action::Discard { .. }))
        );

        script.boundary();
        let view = script.at(3, other, Step::Upkeep);
        assert!(view.delayed_triggers.is_empty());
        assert_eq!(view.turn.unwrap().schedule.next_regular_turn, Some(other));
        let prompt = script.game.trigger_prompt(other).unwrap().unwrap();
        let mut choices = prompt.abilities;
        choices.sort_by_key(trigger_source);
        assert_eq!(
            choices.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(2), Id(4)]
        );
        let order = Action::OrderTriggers {
            abilities: choices.iter().map(|t| t.object).collect(),
        };
        let before = script.game.snapshot().clone();
        assert_eq!(script.game.act(active, &order), Err(Error::Priority));
        assert_eq!(script.game.snapshot(), &before);
        script.act(order);
        let view = script.at(3, other, Step::Upkeep);
        assert_eq!(
            view.stack.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(2), Id(4), Id(1)]
        );
        assert_eq!(
            view.stack.iter().map(|t| t.controller).collect::<Vec<_>>(),
            [other, other, active]
        );
        script.pair(); // nonactive player's delayed draw resolves first
        assert_eq!(
            script.game.observe(active).state.library_sizes[active.index()],
            2
        );
        assert_eq!(
            script.game.observe(other).state.library_sizes[other.index()],
            4
        );
        script.pair(); // active player's upkeep damage
        assert_eq!(script.game.observe(other).state.life[other.index()], 18);
        script.pair(); // active player's delayed draw
        assert_eq!(
            script.game.observe(other).state.library_sizes[other.index()],
            3
        );
        script.pair(); // ordinary turn draw, exactly once
        let view = script.at(3, other, Step::Draw);
        assert_eq!(view.state.library_sizes[other.index()], 2);

        script.boundary();
        let view = script.at(4, other, Step::Upkeep);
        assert_eq!(view.turn.unwrap().schedule, TurnSchedule::default());
        assert_eq!(
            view.stack.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(4)]
        );
        script.pair();
        script.boundary();
        let view = script.at(5, active, Step::Upkeep);
        assert_eq!(
            view.stack.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(3)]
        );
        script.verify(&defs, setup, Flow::Turns, "extra-turns-and-skips");
    }
}

#[test]
fn same_turn_extra_upkeep_does_not_satisfy_next_turn_upkeep() {
    for active in [Player::One, Player::Two] {
        let other = active.opponent();
        let mut defs = definitions();
        instant(
            &mut defs,
            "Borrowed Morning",
            vec![Instruction::ExtraUpkeep],
        );
        instant(
            &mut defs,
            "Long Dawn",
            vec![
                Instruction::ExtraUpkeep,
                Instruction::ExtraUpkeep,
                Instruction::SkipNextUpkeep { player: active },
                Instruction::SkipNextUpkeep { player: other },
                Instruction::SkipNextUpkeep { player: other },
                Instruction::SkipNextTurn { player: other },
                Instruction::SkipNextTurn { player: active },
            ],
        );
        let mut objects = vec![
            object("Echo Dial", active, Zone::Battlefield),
            object("Morning Bell", active, Zone::Battlefield),
            object("Morning Bell", other, Zone::Battlefield),
            object("Borrowed Morning", other, Zone::Hand),
            object("Long Dawn", active, Zone::Hand),
        ];
        for owner in [active, other] {
            objects.extend((0..4).map(|_| object("Hollow Quay", owner, Zone::Library)));
        }
        let setup = Setup {
            active,
            life: [20; 2],
            objects,
        };
        let mut script = Script {
            game: Game::with_beginning_turns(&defs, &setup, &[]).unwrap(),
            decisions: vec![],
        };
        let first = script.game.trigger_prompt(active).unwrap().unwrap();
        script.act(Action::OrderTriggers {
            abilities: vec![first.abilities[0].object],
        });
        script.act(Action::Pass);
        script.cast(4);
        let view = script.at(1, active, Step::Upkeep);
        assert_eq!(view.turn.unwrap().schedule, TurnSchedule::default());
        assert_eq!(
            view.stack.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(2)]
        );
        script.pair();
        script.dial(1, other);
        script.cast(5);
        script.pair(); // one added upkeep is skipped, the other begins
        let view = script.at(1, active, Step::Upkeep);
        let schedule = view.turn.unwrap().schedule;
        assert_eq!(schedule.extra_upkeeps, 0);
        assert_eq!(schedule.skip_upkeeps[active.index()], 0);
        assert_eq!(schedule.skip_upkeeps[other.index()], 2);
        assert_eq!(
            view.stack.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(2)]
        );
        assert_eq!(view.delayed_triggers.len(), 1);
        script.pair();
        script.pair(); // still the first turn, so no turn-based draw
        let view = script.at(1, active, Step::PrecombatMain);
        assert_eq!(view.state.library_sizes, [4; 2]);
        assert_eq!(view.state.life[active.index()], 16);
        script.boundary();
        // Both regular turns were skipped before the other seat got a real turn.
        let view = script.at(2, other, Step::Draw);
        assert_eq!(view.turn.unwrap().schedule.skip_upkeeps[other.index()], 1);
        assert_eq!(view.delayed_triggers.len(), 1);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.life[other.index()], 20);
        script.boundary();
        let view = script.at(3, active, Step::Upkeep);
        assert!(view.delayed_triggers.is_empty());
        let prompt = script.game.trigger_prompt(active).unwrap().unwrap();
        let mut choices = prompt.abilities;
        choices.sort_by_key(trigger_source);
        assert_eq!(
            choices.iter().map(trigger_source).collect::<Vec<_>>(),
            [Id(1), Id(2)]
        );
        script.act(Action::OrderTriggers {
            abilities: choices.iter().rev().map(|t| t.object).collect(),
        });
        script.pair(); // delayed draw on top
        assert_eq!(
            script.at(3, active, Step::Upkeep).state.library_sizes[active.index()],
            3
        );
        script.pair();
        script.boundary();
        let view = script.at(4, other, Step::Draw);
        assert_eq!(view.turn.unwrap().schedule, TurnSchedule::default());
        assert_eq!(view.state.life[other.index()], 20);
        assert_eq!(view.state.library_sizes[other.index()], 2);
        assert!(view.stack.is_empty());
        script.verify(
            &defs,
            setup,
            Flow::BeginningTurns,
            "extra-and-skipped-upkeeps",
        );
    }
}
