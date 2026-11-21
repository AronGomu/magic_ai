use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};

#[test]
fn draw_damage_triggers_replay_and_policy_targets_the_opponent_in_both_seats() {
    let defs = Definitions::from([
        (
            "watcher".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    draw_watchers: vec![DrawWatcher {
                        player: DrawPlayer::Opponent,
                        except_first_in_own_draw_step: true,
                        draw_number: None,
                        ability: EntryTrigger::Targeted(Effect::Damage { amount: 1 }),
                    }],
                    ..Default::default()
                },
            },
        ),
        (
            "draw".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Draw { count: 2 }],
            },
        ),
        ("card".into(), Definition::BasicLand { mana: Mana::Blue }),
    ]);
    for watcher in [Player::One, Player::Two] {
        let drawing = watcher.opponent();
        let setup = Setup {
            active: drawing,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "watcher".into(),
                    owner: watcher,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "draw".into(),
                    owner: drawing,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "card".into(),
                    owner: drawing,
                    zone: Zone::Library,
                },
                SetupObject {
                    card: "card".into(),
                    owner: drawing,
                    zone: Zone::Library,
                },
            ],
        };
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "draw watcher fixture".into(),
            source: Source {
                engine: "project".into(),
                revision: "draw-v1".into(),
                file: "crates/mtg-runner/tests/draws.rs".into(),
                method: "draw damage triggers".into(),
                license: "project".into(),
            },
            setup: Some(setup.clone()),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut act = |game: &mut Game<'_>, actor, action: Action| {
            game.act(actor, &action).unwrap();
            case.decisions.push(Decision { actor, action });
        };
        act(
            &mut game,
            drawing,
            Action::CastSpell {
                spell: ObjectId(2),
                payment: [0; 6],
            },
        );
        act(&mut game, drawing, Action::Pass);
        act(&mut game, watcher, Action::Pass);
        let mut policy = mtg_policy::controlled::ControlledPolicy::new(&defs);
        let mut budget = mtg_policy::WorkBudget { remaining: 1000 };
        for i in 0..3 {
            let decision = mtg_runner::policy_step(&mut game, &mut policy, &mut budget).unwrap();
            if i > 0 {
                assert!(
                    matches!(decision.action, Action::ChooseTriggerTarget { target: Some(Target::Player(p)), .. } if p == drawing)
                );
            }
            case.decisions.push(decision);
        }
        for _ in 0..4 {
            let actor = game.decision_actor().unwrap();
            game.act(actor, &Action::Pass).unwrap();
            case.decisions.push(Decision {
                actor,
                action: Action::Pass,
            });
        }
        assert_eq!(game.observe(watcher).state.life[drawing.index()], 18);
        assert_eq!(game.observe(watcher).state.life[watcher.index()], 20);
        case.assertions.push(rules::Expected {
            checkpoint: case.decisions.len(),
            life: game.observe(watcher).state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: Some(game.observe(watcher).state.hand_sizes),
            library_sizes: Some([0; 2]),
        });
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        let mut altered = record;
        let prompt = altered
            .checkpoints
            .iter_mut()
            .find_map(|c| c.trigger_target_prompt.as_mut())
            .unwrap();
        prompt.targets.retain(|t| *t != Target::Player(drawing));
        assert!(rules::verify(&altered, &defs).is_err());
    }
}
