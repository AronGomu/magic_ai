//! Real Pyrokinesis choices exercise a whole pre-event battlefield death batch.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const MONS: &str = "Pashalik Mons";
const TOKEN: &str = "Goblin Token";

fn act(game: &mut Game<'_>, case: &mut Case, actor: Player, action: Action) {
    game.act(actor, &action)
        .unwrap_or_else(|e| panic!("{} {} {action:?}: {e}", case.name, case.decisions.len()));
    case.decisions.push(Decision { actor, action });
}

pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    for (name, other, owner, replacement, active) in [
        ("deathBatchSelfToken", TOKEN, A, "", A),
        ("deathBatchLeyline", TOKEN, A, "leyline", A),
        ("deathBatchRip", TOKEN, A, "rip", A),
        ("deathBatchOverlap", TOKEN, A, "overlap", A),
        ("deathBatchOpponentToken", TOKEN, B, "", A),
        ("deathBatchBothPlayers", MONS, B, "", A),
        ("deathBatchBothPlayersActiveTwo", MONS, B, "", B),
        ("deathBatchBothPlayersLeyline", MONS, B, "leyline", A),
        ("deathBatchBothPlayersRip", MONS, B, "rip", A),
    ] {
        let mut objects = vec![
            (MONS, A, Zone::Battlefield),
            (other, owner, Zone::Battlefield),
        ];
        objects.extend((0..6).map(|_| ("Mountain", B, Zone::Battlefield)));
        objects.push(("Pyrokinesis", B, Zone::Hand));
        if matches!(replacement, "rip" | "overlap") {
            objects.push(("Rest in Peace", B, Zone::Battlefield));
        }
        if matches!(replacement, "leyline" | "overlap") {
            objects.push(("Leyline of the Void", B, Zone::Battlefield));
        }
        let setup = Setup {
            active,
            life: [20; 2],
            objects: objects
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        };
        let mut game = Game::with_turns(defs, &setup).unwrap();
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: Source {
                engine: "project".into(),
                revision: "simultaneous-deaths-v1".into(),
                file: "crates/mtg-runner/tests/common/simultaneous_deaths.rs".into(),
                method: name.into(),
                license: "project".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        if active == A {
            act(&mut game, &mut case, A, Action::Pass);
        }
        for id in 3..9 {
            act(
                &mut game,
                &mut case,
                B,
                Action::TapLand {
                    source: ObjectId(id),
                    mana: Mana::Red,
                },
            );
        }
        act(
            &mut game,
            &mut case,
            B,
            Action::CastDividedDamage {
                spell: ObjectId(9),
                payment: CastPayment::Mana([0, 0, 0, 6, 0, 0]),
                assignments: vec![
                    DamageAllocation {
                        target: ObjectId(1),
                        amount: if other == MONS { 2 } else { 3 },
                    },
                    DamageAllocation {
                        target: ObjectId(2),
                        amount: if other == MONS { 2 } else { 1 },
                    },
                ],
            },
        );
        // Resolve Pyrokinesis before processing the replacement/trigger decisions.
        for _ in 0..2 {
            let actor = game.decision_actor().unwrap();
            act(&mut game, &mut case, actor, Action::Pass);
        }
        let mut target_actors = vec![];
        let mut order_count = 0;
        loop {
            let actor = game.decision_actor().unwrap();
            let choice = if let Some(p) = game.replacement_prompt(actor).unwrap() {
                Some(Action::ChooseReplacement {
                    effect: p.effects[0].id,
                })
            } else if let Some(p) = game.trigger_prompt(actor).unwrap() {
                order_count += 1;
                assert!(p.abilities.iter().all(|a| a.controller == actor));
                Some(Action::OrderTriggers {
                    abilities: p.abilities.iter().rev().map(|a| a.object).collect(),
                })
            } else if let Some(p) = game.trigger_target_prompt(actor).unwrap() {
                assert_eq!(p.targets, vec![Target::Player(A), Target::Player(B)]);
                assert_eq!(p.minimum, 1);
                target_actors.push(actor);
                Some(Action::ChooseTriggerTarget {
                    ability: p.ability.object,
                    target: Some(Target::Player(actor.opponent())),
                })
            } else {
                None
            };
            let Some(choice) = choice else { break };
            let before = game.snapshot().clone();
            assert!(game.act(actor.opponent(), &choice).is_err());
            assert_eq!(game.snapshot(), &before);
            act(&mut game, &mut case, actor, choice);
        }
        let counts = if matches!(replacement, "rip" | "overlap") {
            [0, 0]
        } else if other == MONS {
            [usize::from(replacement != "leyline"), 1]
        } else {
            [
                usize::from(replacement != "leyline") + usize::from(owner == A),
                0,
            ]
        };
        let ordered: Vec<_> = [active, active.opponent()]
            .into_iter()
            .flat_map(|actor| std::iter::repeat_n(actor, counts[actor.index()]))
            .collect();
        assert_eq!(target_actors, ordered);
        assert_eq!(
            order_count,
            usize::from(counts[0] > 1) + usize::from(counts[1] > 1)
        );
        let view = game.observe(A);
        assert!(view.creatures.is_empty());
        assert_eq!(
            view.stack.iter().map(|a| a.controller).collect::<Vec<_>>(),
            ordered
        );
        assert!(view.stack.iter().all(|a| matches!(&a.kind, SpellKind::TargetedTrigger { source_card, .. } if source_card == MONS)));
        assert!(!view.state.public_objects.iter().any(|o| o.token));
        for actor in [A, B] {
            if actor == B && other != MONS {
                continue;
            }
            let mons = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == MONS && o.owner == actor)
                .unwrap();
            let exiled = matches!(replacement, "rip" | "overlap")
                || (replacement == "leyline" && actor == A);
            assert_eq!(
                mons.zone,
                if exiled { Zone::Exile } else { Zone::Graveyard }
            );
        }
        while !game.observe(A).stack.is_empty() {
            let actor = game.decision_actor().unwrap();
            act(&mut game, &mut case, actor, Action::Pass);
        }
        let view = game.observe(A);
        assert_eq!(
            view.state.life,
            [20 - counts[1] as i32, 20 - counts[0] as i32]
        );
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert_eq!(view.progress, Progress::Active);
        case.assertions.push(Expected {
            checkpoint: case.decisions.len(),
            life: view.state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: Some(vec![]),
            hand_sizes: Some([0, 0]),
            library_sizes: Some([0, 0]),
        });
        result.push(case);
    }
    result
}
