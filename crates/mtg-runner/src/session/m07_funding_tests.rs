use super::*;
use mtg_core::{
    CounterKind, ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
};

const WHITE_RED: [u16; 6] = [1, 0, 0, 1, 0, 0];
const BLUE_RED: [u16; 6] = [0, 1, 0, 1, 0, 0];
const PROJECTED: [u16; 6] = [1, 1, 0, 2, 0, 0];
const ABILITIES: [ManaUse; 3] = [
    ManaUse {
        source: Id(1),
        mana: Mana::Red,
    },
    ManaUse {
        source: Id(2),
        mana: Mana::White,
    },
    ManaUse {
        source: Id(3),
        mana: Mana::Blue,
    },
];

fn fixture() -> (Definitions, rules::Case) {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.extend_disjoint(&Definitions::from([
        (
            "Scorch Gauge".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Red],
                    amount: 2,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 1,
                },
            },
        ),
        (
            "Porcelain Fuse".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::White],
                    amount: 1,
                    cost: ManaActivationCost::TapSacrifice,
                    damage_controller: 0,
                },
            },
        ),
        (
            "Blue Reservoir".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        (
            "Kiln Discharge".into(),
            Definition::Instant {
                cost: ManaCost {
                    generic: 1,
                    hybrid: [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                    ..ManaCost::default()
                },
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "Vacuum Trap".into(),
            Definition::BasicLand { mana: Mana::Black },
        ),
        (
            "Sealed Trap".into(),
            Definition::BasicLand { mana: Mana::Black },
        ),
    ]))
    .unwrap();
    for (card, counter) in [
        ("Vacuum Trap", Some(CounterKind::Void)),
        ("Sealed Trap", None),
    ] {
        defs.set_graveyard_replacements(
            card,
            vec![GraveyardReplacement {
                counter,
                player: ReplacementPlayer::Any,
                include_tokens: false,
            }],
        )
        .unwrap();
    }
    let case = rules::Case {
        schema: 5,
        flow: rules::Flow::Turns,
        name: "m07-funding-replacement".into(),
        source: rules::Source {
            engine: "project-original".into(),
            revision: "M07 staged funding choices v1".into(),
            file: file!().into(),
            method: "staged_funding_replacement_through_actions_session_and_replay".into(),
            license: "project".into(),
        },
        setup: Some(Setup {
            active: A,
            life: [20, 3],
            objects: [
                ("Scorch Gauge", A, Zone::Battlefield),
                ("Porcelain Fuse", A, Zone::Battlefield),
                ("Blue Reservoir", A, Zone::Battlefield),
                ("Vacuum Trap", B, Zone::Battlefield),
                ("Sealed Trap", B, Zone::Battlefield),
                ("Kiln Discharge", A, Zone::Hand),
                ("Porcelain Fuse", A, Zone::Battlefield),
                ("Kiln Discharge", B, Zone::Hand),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        }),
        opening: None,
        random_outcomes: vec![],
        decisions: vec![],
        assertions: vec![],
    };
    (defs, case)
}

fn cast(spell: Id, payment: [u16; 6]) -> Action {
    Action::Cast {
        spell,
        target: Target::Player(B),
        payment,
    }
}

fn staged(action: Action, abilities: &[ManaUse]) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: abilities.to_vec(),
    }
}

#[test]
fn staged_funding_replacement_through_actions_session_and_replay() {
    let (defs, case) = fixture();
    let setup = case.setup.as_ref().unwrap();
    for (index, payment) in [WHITE_RED, BLUE_RED].into_iter().enumerate() {
        let mut direct = Game::with_turns(&defs, setup).unwrap();
        let initial = direct.snapshot().clone();
        let mut session = Session::development(
            serde_json::from_str(include_str!(
                "../../../../fixtures/matches/forest-creatures.json"
            ))
            .unwrap(),
            &defs,
            [Control::Human; 2],
        )
        .unwrap();
        let game = Game::with_turns(&defs, setup).unwrap();
        session.game = Some(ActiveGame {
            log: GameLog::new(case.clone(), &game).unwrap(),
            game,
            policy: GeneralistPolicy::new(&defs),
        });

        let before = session.inspect().unwrap();
        let query = Query::ManaPayment {
            action: Box::new(cast(Id(6), [u16::MAX; 6])),
            abilities: ABILITIES.to_vec(),
        };
        let projection = direct
            .mana_payment_prompt(A, &cast(Id(6), [0; 6]), &ABILITIES)
            .unwrap();
        assert_eq!(projection.cost.generic, 1);
        assert_eq!(projection.cost.hybrid[0], 1);
        assert_eq!(projection.available, PROJECTED);
        assert_eq!(
            session.query(0, A, query.clone()).unwrap(),
            Prompt::ManaPayment(projection)
        );
        assert!(session.query(0, B, query.clone()).is_err());
        assert_eq!(session.inspect().unwrap(), before);
        assert_eq!(direct.snapshot(), &initial);

        let mut twice = ABILITIES.to_vec();
        twice.push(ManaUse {
            source: Id(7),
            mana: Mana::White,
        });
        assert!(matches!(
            direct.mana_payment_prompt(A, &cast(Id(6), payment), &twice),
            Err(Error::Unsupported(_))
        ));
        let mut wrong_later = ABILITIES;
        wrong_later[2].mana = Mana::Black;
        for (attempt, expected) in [
            (
                staged(cast(Id(6), [0, 0, 0, 2, 0, 0]), &ABILITIES),
                Error::Payment,
            ),
            (staged(cast(Id(6), PROJECTED), &ABILITIES), Error::Payment),
            (staged(cast(Id(6), payment), &wrong_later), Error::Choice),
            (
                staged(cast(Id(6), payment), &twice),
                Error::Unsupported("interactive replacement during staged mana activation".into()),
            ),
            (
                staged(cast(Id(8), payment), &ABILITIES),
                Error::IllegalObject,
            ),
            (
                staged(cast(Id(999), payment), &ABILITIES),
                Error::IllegalObject,
            ),
        ] {
            assert_eq!(direct.act(A, &attempt), Err(expected));
            assert!(session.submit(0, A, Response::Game(attempt)).is_err());
            assert_eq!(direct.snapshot(), &initial);
            assert_eq!(session.inspect().unwrap(), before);
        }

        let announcement = staged(cast(Id(6), payment), &ABILITIES);
        direct.act(A, &announcement).unwrap();
        session.submit(0, A, Response::Game(announcement)).unwrap();
        let waiting = session.inspect().unwrap();
        let Some(Prompt::Replacement(prompt)) = &waiting[0].prompt else {
            panic!("funding replacement prompt required");
        };
        assert_eq!(direct.replacement_prompt(A).unwrap().as_ref(), Some(prompt));
        assert_eq!(direct.replacement_prompt(B), Err(Error::Priority));
        assert_eq!(prompt.cost, Some(ZoneCost::Sacrifice));
        assert_eq!(
            prompt.event,
            ReplacementEvent::Zone {
                object: Id(2),
                from: Zone::Battlefield,
                destination: Zone::Graveyard
            }
        );
        assert_eq!(prompt.effects.len(), 2);
        assert!(waiting[1].prompt.is_none());
        for (frame, baseline) in waiting.iter().zip(&before) {
            assert_eq!(frame.game, baseline.game);
        }
        let waiting_snapshot = direct.snapshot().clone();
        assert!(
            session
                .query(0, A, query.clone())
                .unwrap_err()
                .contains("stale")
        );
        assert!(session.query(1, A, query).is_err());

        let effect = prompt.effects[index].id;
        let answer = Action::ChooseReplacement { effect };
        let invalid = Action::ChooseReplacement {
            effect: ReplacementId {
                source: Id(999),
                ..effect
            },
        };
        assert_eq!(direct.act(A, &invalid), Err(Error::Choice));
        assert_eq!(direct.act(A, &Action::Pass), Err(Error::PendingDecision));
        assert_eq!(direct.act(B, &answer), Err(Error::Priority));
        assert_eq!(direct.snapshot(), &waiting_snapshot);
        assert!(
            session
                .submit(0, A, Response::Game(answer.clone()))
                .unwrap_err()
                .contains("stale")
        );
        assert!(
            session
                .submit(1, B, Response::Game(answer.clone()))
                .is_err()
        );
        assert!(session.submit(1, A, Response::Game(invalid)).is_err());
        assert_eq!(session.inspect().unwrap(), waiting);

        for (revision, actor, action) in
            [(1, A, answer), (2, A, Action::Pass), (3, B, Action::Pass)]
        {
            direct.act(actor, &action).unwrap();
            session
                .submit(revision, actor, Response::Game(action))
                .unwrap();
            for actor in [A, B] {
                assert_eq!(
                    session.observe(actor).unwrap().game.unwrap(),
                    direct.observe(actor)
                );
            }
        }
        // The resolved spell encounters a separate ordinary replacement on its
        // way to the graveyard. Its event is independent of the funding cost.
        let spell_move = direct.replacement_prompt(A).unwrap().unwrap();
        assert_eq!(spell_move.cost, None);
        let finish = Action::ChooseReplacement {
            effect: spell_move.effects[0].id,
        };
        direct.act(A, &finish).unwrap();
        session.submit(4, A, Response::Game(finish)).unwrap();
        let view = direct.observe(B);
        assert_eq!(view.progress, Progress::Winner(A));
        assert_eq!(view.state.life, [19, 0]);
        assert_eq!(view.mana[0], if index == 0 { BLUE_RED } else { WHITE_RED });
        let fuse = view
            .state
            .public_objects
            .iter()
            .find(|object| object.zone == Zone::Exile && object.card == "Porcelain Fuse")
            .unwrap();
        assert_eq!(
            fuse.counters.get(&CounterKind::Void),
            (index == 0).then_some(&1)
        );

        // The regular, unfunded activation still pauses at the same zone event,
        // and the chosen replacement changes the exiled permanent in the same way.
        let mut standalone = Game::with_turns(&defs, setup).unwrap();
        standalone
            .act(
                A,
                &Action::TapLand {
                    source: Id(2),
                    mana: Mana::White,
                },
            )
            .unwrap();
        assert_eq!(
            standalone.replacement_prompt(A).unwrap().as_ref(),
            Some(prompt)
        );
        standalone
            .act(A, &Action::ChooseReplacement { effect })
            .unwrap();
        let standalone_view = standalone.observe(A);
        assert_eq!(standalone_view.mana[0], [1, 0, 0, 0, 0, 0]);
        assert!(
            standalone_view
                .state
                .public_objects
                .iter()
                .any(|object| object.zone == Zone::Exile && object.counters == fuse.counters)
        );

        let active = session.game.as_ref().unwrap();
        let recording = active.log.finish(&active.game, &defs, false, true).unwrap();
        assert_eq!(
            recording.checkpoints[1].replacement_prompt.as_ref(),
            Some(prompt)
        );
        assert_eq!(
            recording.checkpoints[0].observations,
            recording.checkpoints[1].observations
        );
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
        let mut tampered = recording;
        tampered.case.decisions[1].action = Action::ChooseReplacement {
            effect: prompt.effects[1 - index].id,
        };
        assert!(rules::verify(&tampered, &defs).is_err());
        if let Some(root) = std::env::var_os("M07_FUNDING_EVIDENCE_DIR") {
            let root = std::path::PathBuf::from(root);
            std::fs::write(root.join(format!("funding-choice-{index}.json")), bytes).unwrap();
            std::fs::write(
                root.join("definitions.json"),
                serde_json::to_vec_pretty(&defs).unwrap(),
            )
            .unwrap();
        }
    }
}
