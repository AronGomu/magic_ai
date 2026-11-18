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

fn funding_session<'a>(defs: &'a Definitions, case: &rules::Case) -> Session<'a> {
    let mut session = Session::development(
        serde_json::from_str(include_str!(
            "../../../../fixtures/matches/forest-creatures.json"
        ))
        .unwrap(),
        defs,
        [Control::Human; 2],
    )
    .unwrap();
    let game = Game::with_turns(defs, case.setup.as_ref().unwrap()).unwrap();
    session.game = Some(ActiveGame {
        log: GameLog::new(case.clone(), &game).unwrap(),
        game,
        policy: GeneralistPolicy::new(defs),
    });
    session
}

#[test]
fn staged_funding_replacement_through_actions_session_and_replay() {
    let (defs, case) = fixture();
    let setup = case.setup.as_ref().unwrap();
    for (index, payment) in [WHITE_RED, BLUE_RED].into_iter().enumerate() {
        let mut direct = Game::with_turns(&defs, setup).unwrap();
        let initial = direct.snapshot().clone();
        let mut session = funding_session(&defs, &case);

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
        let mut multiple = Game::with_turns(&defs, setup).unwrap();
        let projected = multiple
            .mana_payment_prompt(A, &cast(Id(6), payment), &twice)
            .unwrap();
        assert_eq!(projected.available, [2, 1, 0, 2, 0, 0]);
        let mut multi_session = funding_session(&defs, &case);
        let announcement = staged(cast(Id(6), payment), &twice);
        multiple.act(A, &announcement).unwrap();
        multi_session
            .submit(0, A, Response::Game(announcement))
            .unwrap();
        for (revision, source, selection) in [(1, Id(2), index), (2, Id(7), 1 - index)] {
            let prompt = multiple.replacement_prompt(A).unwrap().unwrap();
            assert!(
                matches!(prompt.event, ReplacementEvent::Zone { object, .. } if object == source)
            );
            assert_eq!(multiple.replacement_prompt(B), Err(Error::Priority));
            let before_choice = multi_session.inspect().unwrap();
            assert_eq!(
                before_choice[0].prompt,
                Some(Prompt::Replacement(prompt.clone()))
            );
            assert!(before_choice[1].prompt.is_none());
            for actor in [A, B] {
                assert_eq!(multiple.observe(actor), direct.observe(actor));
                assert_eq!(
                    multi_session.observe(actor).unwrap().game.unwrap(),
                    direct.observe(actor)
                );
            }
            let waiting = multiple.snapshot().clone();
            let malformed = Action::ChooseReplacement {
                effect: ReplacementId {
                    source: Id(999),
                    ..prompt.effects[selection].id
                },
            };
            let answer = Action::ChooseReplacement {
                effect: prompt.effects[selection].id,
            };
            assert_eq!(multiple.act(A, &malformed), Err(Error::Choice));
            assert_eq!(multiple.snapshot(), &waiting);
            assert!(
                multi_session
                    .submit(revision, A, Response::Game(malformed))
                    .is_err()
            );
            assert!(
                multi_session
                    .submit(revision - 1, A, Response::Game(answer.clone()))
                    .is_err()
            );
            assert!(
                multi_session
                    .submit(revision, B, Response::Game(answer.clone()))
                    .is_err()
            );
            assert_eq!(multi_session.inspect().unwrap(), before_choice);
            multiple.act(A, &answer).unwrap();
            multi_session
                .submit(revision, A, Response::Game(answer))
                .unwrap();
        }
        assert!(multiple.replacement_prompt(A).unwrap().is_none());
        assert_eq!(multiple.observe(A).stack.len(), 1);
        multi_session
            .submit(3, A, Response::Game(Action::Pass))
            .unwrap();
        multi_session
            .submit(4, B, Response::Game(Action::Pass))
            .unwrap();
        let effect = multi_session
            .game
            .as_ref()
            .unwrap()
            .game
            .replacement_prompt(A)
            .unwrap()
            .unwrap();
        assert_eq!(effect.cost, None);
        multi_session
            .submit(
                5,
                A,
                Response::Game(Action::ChooseReplacement {
                    effect: effect.effects[0].id,
                }),
            )
            .unwrap();
        let active = multi_session.game.as_ref().unwrap();
        assert_eq!(active.game.observe(A).state.life, [19, 0]);
        let recording = active.log.finish(&active.game, &defs, false, true).unwrap();
        assert!(matches!(
            recording.checkpoints[2]
                .replacement_prompt
                .as_ref()
                .unwrap()
                .event,
            ReplacementEvent::Zone { object: Id(7), .. }
        ));
        assert_eq!(
            recording.checkpoints[0].observations,
            recording.checkpoints[2].observations
        );
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
        let other_effect = recording.checkpoints[2]
            .replacement_prompt
            .as_ref()
            .unwrap()
            .effects[index]
            .id;
        let mut tampered = recording;
        tampered.case.decisions[2].action = Action::ChooseReplacement {
            effect: other_effect,
        };
        assert!(rules::verify(&tampered, &defs).is_err());
        if let Some(root) = std::env::var_os("M07_FUNDING_EVIDENCE_DIR") {
            let root = std::path::PathBuf::from(root);
            std::fs::write(
                root.join(format!("multiple-funding-choices-{index}.json")),
                bytes,
            )
            .unwrap();
        }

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

fn pay_during_resolution(payment: [u16; 6]) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayMana {
            payment: Some(payment),
        },
    }
}

#[test]
fn resolution_funding_replacement_through_session_and_replay() {
    let (mut defs, mut case) = fixture();
    case.name = "m07-resolution-funding-replacement".into();
    defs.extend_disjoint(&Definitions::from([
        (
            "Held Ember".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "Closing Meter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CounterUnlessPay { amount: 2 },
            },
        ),
    ]))
    .unwrap();
    let setup = case.setup.as_mut().unwrap();
    setup.life[0] = 3;
    for object in &mut setup.objects[..3] {
        object.owner = B;
    }
    for (card, owner) in [("Held Ember", B), ("Closing Meter", A)] {
        setup.objects.push(SetupObject {
            card: card.into(),
            owner,
            zone: Zone::Hand,
        });
    }
    let setup = case.setup.as_ref().unwrap();
    let mut baseline = Game::with_turns(&defs, setup).unwrap();
    let prefix = [
        (A, Action::Pass),
        (
            B,
            Action::Cast {
                spell: Id(9),
                target: Target::Player(A),
                payment: [0; 6],
            },
        ),
        (B, Action::Pass),
        (
            A,
            Action::Cast {
                spell: Id(10),
                target: Target::Object(Id(11)),
                payment: [0; 6],
            },
        ),
        (A, Action::Pass),
        (B, Action::Pass),
    ];
    for (actor, action) in &prefix {
        baseline.act(*actor, action).unwrap();
    }
    assert_eq!(baseline.observe(A).resolving.unwrap().controller, A);
    let original_stack = baseline.observe(A).stack;
    let before = baseline.snapshot().clone();
    let revision = prefix.len() as u64;

    for (index, payment) in [WHITE_RED, BLUE_RED].into_iter().enumerate() {
        let mut session = funding_session(&defs, &case);
        for (revision, (actor, action)) in prefix.iter().enumerate() {
            session
                .submit(revision as u64, *actor, Response::Game(action.clone()))
                .unwrap();
        }
        let initial = session.inspect().unwrap();
        assert!(initial[0].prompt.is_none());
        assert!(matches!(
            initial[1].prompt,
            Some(Prompt::Resolution(ResolutionPrompt::PayMana {
                actor: B,
                ..
            }))
        ));
        let query = Query::ManaPayment {
            action: Box::new(pay_during_resolution([u16::MAX; 6])),
            abilities: ABILITIES.to_vec(),
        };
        let projection = baseline
            .mana_payment_prompt(B, &pay_during_resolution(payment), &ABILITIES)
            .unwrap();
        assert_eq!(projection.cost.generic, 2);
        assert_eq!(projection.available, PROJECTED);
        assert_eq!(
            projection
                .mana_sources
                .iter()
                .map(|source| source.source)
                .collect::<Vec<_>>(),
            [Id(4), Id(5)]
        );
        assert_eq!(
            session.query(revision, B, query.clone()).unwrap(),
            Prompt::ManaPayment(projection)
        );
        assert!(session.query(revision, A, query.clone()).is_err());

        for (allocation, abilities, expected) in [
            ([0; 6], ABILITIES.to_vec(), Error::Payment),
            (PROJECTED, ABILITIES.to_vec(), Error::Payment),
            (
                payment,
                [ABILITIES.as_slice(), &[ABILITIES[1]]].concat(),
                Error::IllegalObject,
            ),
            (
                payment,
                vec![
                    ABILITIES[0],
                    ABILITIES[1],
                    ManaUse {
                        source: Id(3),
                        mana: Mana::Black,
                    },
                ],
                Error::Choice,
            ),
        ] {
            let action = staged(pay_during_resolution(allocation), &abilities);
            assert_eq!(baseline.act(B, &action), Err(expected));
            assert!(session.submit(revision, B, Response::Game(action)).is_err());
            assert_eq!(baseline.snapshot(), &before);
            assert_eq!(session.inspect().unwrap(), initial);
        }

        session
            .submit(
                revision,
                B,
                Response::Game(staged(pay_during_resolution(payment), &ABILITIES)),
            )
            .unwrap();
        let waiting = session.inspect().unwrap();
        let Some(Prompt::Replacement(sacrifice)) = &waiting[1].prompt else {
            panic!("payer should choose the sacrifice replacement");
        };
        assert!(waiting[0].prompt.is_none());
        assert_eq!(sacrifice.actor, B);
        assert_eq!(sacrifice.cost, Some(ZoneCost::Sacrifice));
        assert_eq!(
            sacrifice.event,
            ReplacementEvent::Zone {
                object: Id(2),
                from: Zone::Battlefield,
                destination: Zone::Graveyard,
            }
        );
        assert_eq!(sacrifice.effects.len(), 2);
        for (frame, baseline) in waiting.iter().zip(&initial) {
            assert_eq!(frame.game, baseline.game);
        }
        let game = &session.game.as_ref().unwrap().game;
        assert_eq!(game.replacement_prompt(A), Err(Error::Priority));
        assert_eq!(game.resolution_prompt(B), Ok(None));
        let pending = game.snapshot().clone();

        let choice = Action::ChooseReplacement {
            effect: sacrifice.effects[index].id,
        };
        assert!(
            session
                .submit(revision, B, Response::Game(choice.clone()))
                .unwrap_err()
                .contains("stale")
        );
        assert!(
            session
                .submit(revision + 1, A, Response::Game(choice.clone()))
                .is_err()
        );
        assert!(
            session
                .submit(
                    revision + 1,
                    B,
                    Response::Game(Action::ChooseReplacement {
                        effect: ReplacementId {
                            source: Id(999),
                            ..sacrifice.effects[index].id
                        },
                    }),
                )
                .is_err()
        );
        assert!(
            session
                .submit(revision + 1, B, Response::Game(Action::Pass))
                .is_err()
        );
        assert!(session.query(revision + 1, B, query).is_err());
        assert_eq!(session.game.as_ref().unwrap().game.snapshot(), &pending);
        assert_eq!(session.inspect().unwrap(), waiting);

        // The ordinary resolution activations and payment give the same state
        // at the spell's independent replacement choice.
        let mut ordinary = Game::with_turns(&defs, setup).unwrap();
        for (actor, action) in &prefix {
            ordinary.act(*actor, action).unwrap();
        }
        for ability in ABILITIES {
            ordinary
                .act(
                    B,
                    &Action::Resolve {
                        choice: ResolutionChoice::TapMana {
                            source: ability.source,
                            mana: ability.mana,
                        },
                    },
                )
                .unwrap();
            if ability.source == Id(2) {
                assert_eq!(
                    ordinary.replacement_prompt(B).unwrap().as_ref(),
                    Some(sacrifice)
                );
                ordinary.act(B, &choice).unwrap();
            }
        }
        ordinary.act(B, &pay_during_resolution(payment)).unwrap();
        session
            .submit(revision + 1, B, Response::Game(choice.clone()))
            .unwrap();
        let followup = session.inspect().unwrap();
        let Some(Prompt::Replacement(effect)) = &followup[0].prompt else {
            panic!("resolving spell controller should choose the effect replacement");
        };
        assert!(followup[1].prompt.is_none());
        assert_eq!(effect.cost, None);
        assert_eq!(effect.actor, A);
        assert_eq!(
            effect.event,
            ReplacementEvent::Zone {
                object: original_stack[1].object,
                from: Zone::Stack,
                destination: Zone::Graveyard,
            }
        );
        assert_eq!(
            ordinary.replacement_prompt(A).unwrap().as_ref(),
            Some(effect)
        );
        let view = followup[0].game.as_ref().unwrap();
        assert_eq!(view.stack, original_stack[..1]);
        assert_eq!(view.state.life, [3, 2]);
        assert_eq!(
            view.mana,
            [[0; 6], if index == 0 { BLUE_RED } else { WHITE_RED }]
        );
        assert_eq!(view, &ordinary.observe(A));
        assert!(
            session
                .submit(revision + 1, B, Response::Game(choice))
                .unwrap_err()
                .contains("stale")
        );
        assert!(
            session
                .submit(revision + 2, A, Response::Game(Action::Pass))
                .is_err()
        );
        assert_eq!(session.inspect().unwrap(), followup);

        for (offset, actor, action) in [
            (
                2,
                A,
                Action::ChooseReplacement {
                    effect: effect.effects[0].id,
                },
            ),
            (3, A, Action::Pass),
            (4, B, Action::Pass),
        ] {
            ordinary.act(actor, &action).unwrap();
            session
                .submit(revision + offset, actor, Response::Game(action))
                .unwrap();
        }
        let finish = Action::ChooseReplacement {
            effect: ordinary.replacement_prompt(B).unwrap().unwrap().effects[1].id,
        };
        ordinary.act(B, &finish).unwrap();
        session
            .submit(revision + 5, B, Response::Game(finish))
            .unwrap();
        for actor in [A, B] {
            assert_eq!(
                session.observe(actor).unwrap().game.unwrap(),
                ordinary.observe(actor)
            );
        }
        let view = ordinary.observe(A);
        assert_eq!(view.progress, Progress::Winner(B));
        assert_eq!(view.state.life, [0, 2]);
        let fuse = view
            .state
            .public_objects
            .iter()
            .find(|object| object.card == "Porcelain Fuse" && object.zone == Zone::Exile)
            .unwrap();
        assert_eq!(
            fuse.counters.get(&CounterKind::Void),
            (index == 0).then_some(&1)
        );

        let active = session.game.as_ref().unwrap();
        let recording = active.log.finish(&active.game, &defs, false, true).unwrap();
        let checkpoints = &recording.checkpoints[prefix.len()..];
        assert_eq!(checkpoints[0].observations, checkpoints[1].observations);
        assert_eq!(checkpoints[1].replacement_prompt.as_ref(), Some(sacrifice));
        assert!(checkpoints[1].resolution_prompt.is_none());
        assert_eq!(checkpoints[2].replacement_prompt.as_ref(), Some(effect));
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
        let mut changed = recording;
        changed.case.decisions[prefix.len() + 1].action = Action::ChooseReplacement {
            effect: sacrifice.effects[1 - index].id,
        };
        assert!(rules::verify(&changed, &defs).is_err());
        if let Some(root) = std::env::var_os("M07_FUNDING_EVIDENCE_DIR") {
            let root = std::path::PathBuf::from(root);
            std::fs::write(
                root.join(format!("resolution-funding-choice-{index}.json")),
                bytes,
            )
            .unwrap();
            std::fs::write(
                root.join("resolution-definitions.json"),
                serde_json::to_vec_pretty(&defs).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn staged_mana_damage_replacement_through_session_and_replay() {
    for payer in [A, B] {
        let opponent = payer.opponent();
        let target = Target::Player(payer);
        let (mut defs, mut case) = fixture();
        defs.extend_disjoint(&Definitions::from([
            (
                "Ember Safeguard".into(),
                Definition::Spell {
                    timing: SpellTiming::Instant,
                    cost: ManaCost::default(),
                    instructions: vec![
                        Instruction::ReplaceDamageUntilEndOfTurn {
                            target,
                            kind: DamageReplacementKind::Shield {
                                remaining: 1,
                                from_colors: None,
                            },
                        },
                        Instruction::ReplaceDamageUntilEndOfTurn {
                            target,
                            kind: DamageReplacementKind::Redirect {
                                to: Target::Player(opponent),
                            },
                        },
                    ],
                },
            ),
            (
                "Ember Strike".into(),
                Definition::Instant {
                    cost: ManaCost {
                        required: [0, 0, 0, 2, 0, 0],
                        ..ManaCost::default()
                    },
                    effect: Effect::Damage { amount: 20 },
                },
            ),
        ]))
        .unwrap();
        case.name = format!("m07-funding-damage-{payer:?}");
        case.source.revision = "M07 mandatory mana damage replacement v1".into();
        case.source.method = "staged_mana_damage_replacement_through_session_and_replay".into();
        let setup = case.setup.as_mut().unwrap();
        setup.active = payer;
        setup.life = [20; 2];
        setup.objects = [
            ("Scorch Gauge", Zone::Battlefield),
            ("Ember Safeguard", Zone::Hand),
            ("Ember Strike", Zone::Hand),
        ]
        .into_iter()
        .map(|(name, zone)| SetupObject {
            card: name.into(),
            owner: payer,
            zone,
        })
        .collect();

        for choice in 0..2 {
            let mut session = funding_session(&defs, &case);
            for (revision, actor, action) in [
                (
                    0,
                    payer,
                    Action::CastSpell {
                        spell: Id(2),
                        payment: [0; 6],
                    },
                ),
                (1, payer, Action::Pass),
                (2, opponent, Action::Pass),
            ] {
                session
                    .submit(revision, actor, Response::Game(action))
                    .unwrap();
            }
            let payment = [0, 0, 0, 2, 0, 0];
            let cast = Action::Cast {
                spell: Id(3),
                target: Target::Player(opponent),
                payment,
            };
            let funding = &ABILITIES[..1];
            let before = session.inspect().unwrap();
            let Prompt::ManaPayment(preview) = session
                .query(
                    3,
                    payer,
                    Query::ManaPayment {
                        action: Box::new(cast.clone()),
                        abilities: funding.to_vec(),
                    },
                )
                .unwrap()
            else {
                panic!("expected staged payment projection");
            };
            assert_eq!(preview.available, payment);
            assert_eq!(session.inspect().unwrap(), before);
            session
                .submit(3, payer, Response::Game(staged(cast, funding)))
                .unwrap();
            let waiting = session.inspect().unwrap();
            let Some(Prompt::Replacement(prompt)) = &waiting[payer.index()].prompt else {
                panic!("expected a mana damage prompt");
            };
            assert!(matches!(prompt.event, ReplacementEvent::Damage { damage }
                if damage.source == Id(1) && damage.target == target));
            assert_eq!(prompt.cost, None);
            assert!(waiting[opponent.index()].prompt.is_none());
            for actor in [A, B] {
                assert_eq!(before[actor.index()].game, waiting[actor.index()].game);
            }
            let answer = Action::ChooseReplacement {
                effect: prompt.effects[choice].id,
            };
            assert!(
                session
                    .submit(3, payer, Response::Game(answer.clone()))
                    .is_err()
            );
            assert!(
                session
                    .submit(4, opponent, Response::Game(answer.clone()))
                    .is_err()
            );
            assert_eq!(session.inspect().unwrap(), waiting);
            session.submit(4, payer, Response::Game(answer)).unwrap();
            let view = session.observe(payer).unwrap().game.unwrap();
            assert_eq!(view.state.life[payer.index()], 20);
            assert_eq!(view.state.life[opponent.index()], 20 - choice as i32);
            assert_eq!(view.mana[payer.index()], [0; 6]);
            assert_eq!(view.stack.len(), 1);
            session
                .submit(5, payer, Response::Game(Action::Pass))
                .unwrap();
            session
                .submit(6, opponent, Response::Game(Action::Pass))
                .unwrap();

            let active = session.game.as_ref().unwrap();
            assert_eq!(active.game.observe(payer).progress, Progress::Winner(payer));
            let recording = active.log.finish(&active.game, &defs, false, true).unwrap();
            assert_eq!(
                recording.checkpoints[4].replacement_prompt.as_ref(),
                Some(prompt)
            );
            assert_eq!(
                recording.checkpoints[3].observations,
                recording.checkpoints[4].observations
            );
            let bytes = serde_json::to_vec_pretty(&recording).unwrap();
            rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
            let mut tampered = recording;
            tampered.case.decisions[4].action = Action::ChooseReplacement {
                effect: prompt.effects[1 - choice].id,
            };
            assert!(rules::verify(&tampered, &defs).is_err());
            if let Some(root) = std::env::var_os("M07_FUNDING_EVIDENCE_DIR") {
                let root = std::path::PathBuf::from(root);
                std::fs::write(
                    root.join(format!("damage-funding-{payer:?}-{choice}.json")),
                    bytes,
                )
                .unwrap();
            }
        }
    }
}
