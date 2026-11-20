use super::*;
use Player::{One as A, Two as B};

fn definitions() -> Definitions {
    let mut defs = Definitions::from([
        (
            "stopper".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::SkipUpkeeps, StaticAbility::Flash].into(),
                ability: None,
            },
        ),
        (
            "watcher".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
                static_abilities: BTreeSet::new(),
            },
        ),
        ("land".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "schedule".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::ExtraUpkeep,
                    Instruction::ExtraUpkeep,
                    Instruction::SkipNextUpkeep { player: A },
                ],
            },
        ),
        (
            "blank".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::ChangeCharacteristics {
                    target_type: None,
                    changes: vec![layers::Change::RemoveAbilities],
                    duration: continuous::Duration::Indefinite,
                },
            },
        ),
    ]);
    defs.set_phase_watchers(
        "watcher",
        vec![PhaseWatcher {
            event: PhaseEvent::Upkeep,
            ability: PhaseAbility::DamageController { amount: 1 },
        }],
    )
    .unwrap();
    defs
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn turn(game: &Game<'_>) -> TurnView {
    game.observe(A).turn.unwrap()
}

fn act(game: &mut Game<'_>, action: Action) {
    game.act(game.decision_actor().unwrap(), &action).unwrap();
}

fn pass_pair(game: &mut Game<'_>) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_turn(game: &mut Game<'_>) {
    let number = turn(game).number;
    for _ in 0..30 {
        if turn(game).number != number {
            return;
        }
        let actor = game.decision_actor().unwrap();
        act(
            game,
            match game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
                None => Action::Pass,
                other => panic!("unexpected turn prompt: {other:?}"),
            },
        );
    }
    panic!("next turn not reached");
}

#[test]
fn starting_turn_skips_only_with_a_live_battlefield_ability() {
    let defs = definitions();
    for zone in [Zone::Battlefield, Zone::Hand, Zone::Graveyard, Zone::Exile] {
        let game = Game::with_beginning_turns(
            &defs,
            &Setup {
                active: A,
                life: [20; 2],
                objects: vec![
                    object("stopper", B, zone),
                    object("watcher", A, Zone::Battlefield),
                    object("land", A, Zone::Library),
                ],
            },
            &[],
        )
        .unwrap();
        let view = game.observe(A);
        assert_eq!(view.state.library_sizes[A.index()], 1);
        assert_eq!(view.state.hand_sizes[A.index()], 0);
        assert_eq!(view.state.priority, A);
        if zone == Zone::Battlefield {
            assert_eq!(turn(&game).step, Step::PrecombatMain);
            assert!(view.stack.is_empty());
            assert!(game.trigger_prompt(A).unwrap().is_none());
        } else {
            assert_eq!(turn(&game).step, Step::Upkeep);
            let prompt = game.trigger_prompt(A).unwrap().unwrap();
            assert!(matches!(
                &prompt.abilities[..],
                [Spell {
                    kind: SpellKind::TriggeredAbility {
                        source: ObjectId(2),
                        ..
                    },
                    ..
                }]
            ));
        }
    }
}

#[test]
fn skipping_additional_upkeeps_only_spends_a_one_shot_skip_if_chosen() {
    let defs = definitions();
    for spend in [false, true] {
        let mut game = Game::with_beginning_turns(
            &defs,
            &Setup {
                active: A,
                life: [20; 2],
                objects: vec![
                    object("schedule", A, Zone::Hand),
                    object("stopper", A, Zone::Hand),
                    object("blank", A, Zone::Hand),
                    object("land", A, Zone::Library),
                    object("land", B, Zone::Library),
                ],
            },
            &[],
        )
        .unwrap();
        for spell in [ObjectId(1), ObjectId(2)] {
            act(
                &mut game,
                Action::CastSpell {
                    spell,
                    payment: [0; 6],
                },
            );
            pass_pair(&mut game);
        }
        // The continuous effect entered during an upkeep already in progress.
        let hub = game
            .observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "stopper")
            .unwrap()
            .id;
        assert_eq!(turn(&game).step, Step::Upkeep);
        assert_eq!(turn(&game).schedule.extra_upkeeps, 2);
        pass_pair(&mut game);
        for _ in 0..if spend { 1 } else { 2 } {
            let prompt = game.replacement_prompt(A).unwrap().unwrap();
            assert_eq!(prompt.event, ReplacementEvent::Upkeep { upkeep: A });
            assert_eq!(game.priority_prompt(A), Err(Error::PendingDecision));
            assert_eq!(prompt.effects[0].id.source, hub);
            act(
                &mut game,
                Action::ChooseReplacement {
                    effect: prompt.effects[usize::from(spend)].id,
                },
            );
        }
        assert_eq!(turn(&game).step, Step::PrecombatMain);
        assert_eq!(turn(&game).schedule.extra_upkeeps, 0);
        assert_eq!(turn(&game).schedule.skip_upkeeps, [u16::from(!spend), 0]);
        // Removing its abilities leaves the permanent in place and restores
        // subsequent upkeep steps, subject to the pending one-shot effect.
        act(
            &mut game,
            Action::Cast {
                spell: ObjectId(3),
                target: Target::Object(hub),
                payment: [0; 6],
            },
        );
        pass_pair(&mut game);
        finish_turn(&mut game);
        assert_eq!(turn(&game).step, Step::Upkeep);
        finish_turn(&mut game);
        assert_eq!(
            turn(&game).step,
            if spend { Step::Upkeep } else { Step::Draw }
        );
        assert_eq!(turn(&game).schedule.skip_upkeeps, [0; 2]);
    }
}

#[test]
fn pregame_battlefield_placement_can_skip_the_opening_upkeep() {
    let mut defs = definitions();
    defs.mark_opening_battlefield("stopper").unwrap();
    let setup = OpeningSetup {
        starting_player: A,
        decks: [vec!["land".into(); 7], vec!["stopper".into(); 7]],
        random_outcomes: (1..7).rev().cycle().take(12).collect(),
    };
    let mut game = Game::start(&defs, &setup).unwrap();
    act(&mut game, Action::Mulligan { take: false });
    act(&mut game, Action::Mulligan { take: false });
    let Some(OpeningPrompt::BeginOnBattlefield { actor, candidates }) =
        game.opening_prompt(B).unwrap()
    else {
        panic!("missing pregame placement");
    };
    assert_eq!(actor, B);
    act(
        &mut game,
        Action::BeginOnBattlefield {
            card: Some(candidates[0]),
        },
    );
    act(&mut game, Action::BeginOnBattlefield { card: None });
    assert_eq!(turn(&game).step, Step::PrecombatMain);
    assert_eq!(game.observe(A).state.hand_sizes, [7, 6]);
    assert_eq!(game.decision_actor(), Some(A));
}
