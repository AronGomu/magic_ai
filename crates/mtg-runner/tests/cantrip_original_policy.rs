//! Behavioral ports of two Forge next-play assertions. The local Generalist
//! makes its own decision through the ordinary runner and rules engine.
use mtg_core::{
    Player,
    Player::{One as Opponent, Two as Ai},
    Zone,
    game::{
        Action, Definition, Definitions, Game, Keyword, Mana, ManaCost, ManaUse, Progress, Setup,
        SetupObject, Stats, Step, TurnPrompt,
    },
};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Recording, Source};
use mtg_runner::policy_step;

fn add(setup: &mut Setup, owner: Player, zone: Zone, card: &str, count: usize) {
    setup.objects.extend((0..count).map(|_| SetupObject {
        card: card.into(),
        owner,
        zone,
    }));
}

fn next_play_case(response: bool) -> (Setup, Definitions) {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Printed statistics from the pinned Oracle and Forge scripts. Test-local
    // definitions leave registration and catalog admission unchanged.
    let (creature, subtype, required, keywords) = if response {
        (
            "Serra Angel",
            "Angel",
            [2, 0, 0, 0, 0, 0],
            [Keyword::Flying, Keyword::Vigilance].into(),
        )
    } else {
        (
            "Air Elemental",
            "Elemental",
            [0, 2, 0, 0, 0, 0],
            [Keyword::Flying].into(),
        )
    };
    assert!(
        defs.insert(
            creature.into(),
            Definition::Creature {
                cost: ManaCost {
                    generic: 3,
                    required,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 4,
                    toughness: 4,
                },
                keywords,
                additional_types: Default::default(),
                abilities: Default::default(),
            },
        )
        .is_none()
    );
    defs.set_creature_subtypes(creature, [subtype.into()])
        .unwrap();
    let mut setup = Setup {
        active: Opponent,
        life: [20; 2],
        objects: vec![],
    };
    add(&mut setup, Ai, Zone::Hand, "Brainstorm", 1);
    if response {
        add(&mut setup, Ai, Zone::Battlefield, "Island", 5);
        for _ in 0..10 {
            add(&mut setup, Ai, Zone::Library, "Counterspell", 2);
            add(&mut setup, Ai, Zone::Library, "Island", 1);
        }
        add(&mut setup, Opponent, Zone::Battlefield, "Plains", 5);
        add(&mut setup, Opponent, Zone::Hand, creature, 1);
        add(&mut setup, Opponent, Zone::Library, "Plains", 10);
    } else {
        add(&mut setup, Ai, Zone::Battlefield, "Island", 4);
        for _ in 0..10 {
            add(&mut setup, Ai, Zone::Library, "Island", 1);
            add(&mut setup, Ai, Zone::Library, creature, 1);
        }
        add(&mut setup, Opponent, Zone::Library, "Mountain", 10);
    }
    (setup, defs)
}

fn apply(game: &mut Game<'_>, decisions: &mut Vec<Decision>, action: Action) {
    let actor = game.decision_actor().unwrap();
    game.act(actor, &action).unwrap();
    decisions.push(Decision { actor, action });
}

#[test]
fn forge_next_play_assertions_via_generalist() {
    for (response, method, step, stack_before, library_sizes) in [
        (
            false,
            "drawSpellIsPreferredOverPassingWithManaToSpare",
            Step::End,
            0,
            [10, 20],
        ),
        (
            true,
            "drawsIntoTheCounterspellInResponseToAThreat",
            Step::PrecombatMain,
            1,
            [10, 30],
        ),
    ] {
        let (setup, defs) = next_play_case(response);
        let mut game = Game::with_turns_and_random(&defs, &setup, &[]).unwrap();
        let mut decisions = vec![];
        if response {
            let opponent = game.observe(Opponent);
            let spell = opponent.state.own_hand[0].id;
            let abilities = opponent
                .state
                .public_objects
                .iter()
                .filter(|object| object.controller == Opponent && object.card == "Plains")
                .map(|object| ManaUse {
                    source: object.id,
                    mana: Mana::White,
                })
                .collect();
            apply(
                &mut game,
                &mut decisions,
                Action::PayWithManaAbilities {
                    action: Box::new(Action::CastCreature {
                        spell,
                        payment: [5, 0, 0, 0, 0, 0],
                    }),
                    abilities,
                },
            );
        } else {
            for _ in 0..20 {
                if game.observe(Opponent).turn.unwrap().step == Step::End {
                    break;
                }
                let actor = game.decision_actor().unwrap();
                let action = match game.turn_prompt(actor).unwrap() {
                    None => Action::Pass,
                    Some(TurnPrompt::Attackers(_)) => {
                        Action::DeclareAttackers { attackers: vec![] }
                    }
                    other => panic!("unexpected opening step prompt: {other:?}"),
                };
                apply(&mut game, &mut decisions, action);
            }
        }
        assert_eq!(game.decision_actor(), Some(Opponent));
        apply(&mut game, &mut decisions, Action::Pass);

        let before = game.observe(Ai);
        let turn = before.turn.as_ref().unwrap();
        assert_eq!((turn.number, turn.active, turn.step), (1, Opponent, step));
        assert_eq!(before.stack.len(), stack_before);
        if response {
            assert_eq!(before.stack[0].controller, Opponent);
            assert!(before.state.public_objects.iter().any(|object| {
                object.id == before.stack[0].object && object.card == "Serra Angel"
            }));
        }
        let start = decisions.len();
        let mut budget = WorkBudget { remaining: 10000 };
        let decision = policy_step(&mut game, &mut GeneralistPolicy::new(&defs), &mut budget)
            .unwrap_or_else(|error| panic!("{method}: {error}"));
        let after = game.observe(Ai);
        let output = std::env::var_os("MAGIC_CANTRIP_POLICY_OUTPUT");
        if let Some(dir) = &output {
            let raw = serde_json::json!({
                "reference_method": method,
                "before": before,
                "decision": decision,
                "after": after,
                "remaining_work": budget.remaining,
            });
            std::fs::write(
                std::path::Path::new(dir).join(format!("{method}.json")),
                serde_json::to_vec_pretty(&raw).unwrap(),
            )
            .unwrap();
        }
        assert_eq!(decision.actor, Ai, "{method}");
        decisions.push(decision);
        assert_eq!(after.stack.len(), stack_before + 1, "{method}");
        let top = after.stack.last().unwrap();
        assert_eq!(top.controller, Ai, "{method}");
        assert_eq!(
            after
                .state
                .public_objects
                .iter()
                .find(|object| object.id == top.object)
                .map(|object| object.card.as_str()),
            Some("Brainstorm"),
            "{method}"
        );
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: method.into(),
            source: Source {
                engine: "magic-ai".into(),
                revision: "local".into(),
                file: "crates/mtg-runner/tests/cantrip_original_policy.rs".into(),
                method: "forge_next_play_assertions_via_generalist".into(),
                license: "project-authored".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: [
                (start, stack_before, [0, 1]),
                (start + 1, stack_before + 1, [0, 0]),
            ]
            .into_iter()
            .map(|(checkpoint, stack_size, hand_sizes)| Expected {
                checkpoint,
                life: [20; 2],
                stack_size,
                progress: Progress::Active,
                step: Some(step),
                creatures: Some(vec![]),
                hand_sizes: Some(hand_sizes),
                library_sizes: Some(library_sizes),
            })
            .collect(),
        };
        let recording = rules::execute(&case, &defs).unwrap();
        let bytes = serde_json::to_vec(&recording).unwrap();
        let decoded: Recording = serde_json::from_slice(&bytes).unwrap();
        rules::verify(&decoded, &defs).unwrap();
        assert_eq!(decoded.checkpoints.last().unwrap().observations[1], after);
        if let Some(dir) = &output {
            std::fs::write(
                std::path::Path::new(dir).join(format!("{method}.replay.json")),
                bytes,
            )
            .unwrap();
        }
    }
}
