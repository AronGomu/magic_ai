use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];

#[test]
fn resolution_records_funding_order_even_when_both_perspectives_match() {
    let defs = Definitions::from([
        (
            "Stillwater Cell".into(),
            Definition::TypedLand {
                types: [BasicLandType::Island, BasicLandType::Forest].into(),
                life_for_untapped: None,
            },
        ),
        (
            "Delay Meter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CounterUnlessPay { amount: 2 },
            },
        ),
        (
            "Pulse Burden".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
    ]);
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: [
            ("Pulse Burden", A, Zone::Hand),
            ("Delay Meter", B, Zone::Hand),
            ("Stillwater Cell", A, Zone::Battlefield),
            ("Stillwater Cell", A, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    };
    let decisions = vec![
        Decision {
            actor: A,
            action: Action::Cast {
                spell: Id(1),
                target: Target::Player(B),
                payment: [0; 6],
            },
        },
        Decision {
            actor: A,
            action: Action::Pass,
        },
        Decision {
            actor: B,
            action: Action::Cast {
                spell: Id(2),
                target: Target::Object(Id(5)),
                payment: [0; 6],
            },
        },
        Decision {
            actor: B,
            action: Action::Pass,
        },
        Decision {
            actor: A,
            action: Action::Pass,
        },
    ];
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    for decision in &decisions {
        game.act(decision.actor, &decision.action).unwrap();
    }
    let before = game.snapshot().clone();
    let pay = Action::Resolve {
        choice: ResolutionChoice::PayMana {
            payment: Some(TWO_BLUE),
        },
    };
    let decline = Action::Resolve {
        choice: ResolutionChoice::PayMana { payment: None },
    };
    let first = ManaUse {
        source: Id(3),
        mana: Mana::Blue,
    };
    let second = ManaUse {
        source: Id(4),
        mana: Mana::Blue,
    };
    assert_eq!(game.mana_payment_prompt(B, &pay, &[]), Err(Error::Priority));
    assert_eq!(
        game.mana_payment_prompt(A, &decline, &[first]),
        Err(Error::Choice)
    );
    assert_eq!(
        game.act(
            A,
            &Action::TapLand {
                source: Id(3),
                mana: Mana::Blue
            }
        ),
        Err(Error::PendingDecision)
    );
    let remaining = game.mana_payment_prompt(A, &pay, &[first]).unwrap();
    assert_eq!(remaining.available, [0, 1, 0, 0, 0, 0]);
    assert_eq!(remaining.mana_sources[0].source, Id(4));
    let stage = |action, abilities| Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities,
    };
    assert_eq!(
        game.act(A, &stage(pay.clone(), vec![first])),
        Err(Error::Payment)
    );
    assert_eq!(
        game.act(A, &stage(pay.clone(), vec![first, first])),
        Err(Error::IllegalObject)
    );
    assert_eq!(
        game.act(A, &stage(decline.clone(), vec![first])),
        Err(Error::Choice)
    );
    assert_eq!(game.snapshot(), &before);
    game.act(A, &decline).unwrap();
    assert!(game.observe(A).stack.is_empty());
    assert!(
        game.observe(A)
            .state
            .public_objects
            .iter()
            .all(|o| !o.tapped)
    );

    let record = |name: &str, abilities| {
        let mut decisions = decisions.clone();
        decisions.extend([
            Decision {
                actor: A,
                action: stage(pay.clone(), abilities),
            },
            Decision {
                actor: A,
                action: Action::Pass,
            },
            Decision {
                actor: B,
                action: Action::Pass,
            },
        ]);
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: Source {
                engine: "project-original".into(),
                revision: "M07 staged payment v1".into(),
                file: "crates/mtg-replay/tests/m07_payment.rs".into(),
                method: "resolution_records_funding_order_even_when_both_perspectives_match".into(),
                license: "project".into(),
            },
            setup: Some(setup.clone()),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: decisions.len(),
                life: [20, 17],
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions,
        };
        let mut data = serde_json::to_vec_pretty(&rules::execute(&case, &defs).unwrap()).unwrap();
        rules::verify(&serde_json::from_slice(&data).unwrap(), &defs).unwrap();
        data.push(b'\n');
        if let Some(root) = std::env::var_os("M07_EVIDENCE_DIR") {
            let root = std::path::PathBuf::from(root);
            std::fs::write(root.join(format!("{name}.json")), &data).unwrap();
            std::fs::write(
                root.join("replay-definitions.json"),
                serde_json::to_vec_pretty(&defs).unwrap(),
            )
            .unwrap();
        }
        serde_json::from_slice::<rules::Recording>(&data).unwrap()
    };
    let left = record("resolution-first-then-second", vec![first, second]);
    let right = record("resolution-second-then-first", vec![second, first]);
    assert_ne!(left.case.decisions[5], right.case.decisions[5]);
    assert_eq!(left.checkpoints, right.checkpoints);
    assert!(matches!(
        left.checkpoints[5].resolution_prompt,
        Some(ResolutionPrompt::PayMana { actor: A, .. })
    ));

    let mut with_replacements = defs.clone();
    with_replacements.insert(
        "Delay Meter".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![
                Instruction::CounterUnlessPay {
                    target: Id(6),
                    amount: 2,
                },
                Instruction::Draw { count: 1 },
            ],
        },
    );
    with_replacements.insert(
        "Stillwater Cell".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Blue],
                amount: 2,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 0,
            },
        },
    );
    with_replacements
        .set_graveyard_replacements(
            "Stillwater Cell",
            vec![GraveyardReplacement {
                counter: None,
                player: ReplacementPlayer::Any,
                include_tokens: false,
            }],
        )
        .unwrap();
    let mut hidden_setup = setup.clone();
    hidden_setup.objects.push(SetupObject {
        card: "Pulse Burden".into(),
        owner: B,
        zone: Zone::Library,
    });
    let mut resolving = Game::with_turns(&with_replacements, &hidden_setup).unwrap();
    let mut with_draw = decisions.clone();
    with_draw[2].action = Action::CastSpell {
        spell: Id(2),
        payment: [0; 6],
    };
    for decision in &with_draw {
        resolving.act(decision.actor, &decision.action).unwrap();
    }
    let before = resolving.snapshot().clone();
    let views = [resolving.observe(A), resolving.observe(B)];
    assert_eq!(
        resolving
            .mana_payment_prompt(A, &pay, &[first])
            .unwrap()
            .available,
        TWO_BLUE
    );
    assert_eq!(resolving.snapshot(), &before);
    let action = stage(pay, vec![first]);
    resolving.act(A, &action).unwrap();
    assert_eq!([resolving.observe(A), resolving.observe(B)], views);
    let prompt = resolving.replacement_prompt(A).unwrap().unwrap();
    for effect in &prompt.effects {
        let mut branch = Game::with_turns(&with_replacements, &hidden_setup).unwrap();
        for decision in &with_draw {
            branch.act(decision.actor, &decision.action).unwrap();
        }
        branch.act(A, &action).unwrap();
        let answer = Action::ChooseReplacement { effect: effect.id };
        branch.act(A, &answer).unwrap();
        assert_eq!(branch.observe(B).state.own_hand[0].card, "Pulse Burden");
        assert!(branch.observe(A).state.own_hand.is_empty());
        assert_eq!(branch.observe(A).mana[A.index()], [0; 6]);

        let mut trace = with_draw.clone();
        trace.extend([
            Decision {
                actor: A,
                action: action.clone(),
            },
            Decision {
                actor: A,
                action: answer,
            },
        ]);
        let view = branch.observe(A);
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "staged-resolution-payment-before-draw".into(),
            source: left.case.source.clone(),
            setup: Some(hidden_setup.clone()),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: trace.len(),
                life: view.state.life,
                stack_size: view.stack.len(),
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: Some([0, 1]),
                library_sizes: Some([0, 0]),
            }],
            decisions: trace,
        };
        let recording = rules::execute(&case, &with_replacements).unwrap();
        assert_eq!(
            recording.checkpoints[5].observations,
            recording.checkpoints[6].observations
        );
        assert_eq!(
            recording.checkpoints[6].replacement_prompt.as_ref(),
            Some(&prompt)
        );
        rules::verify(&recording, &with_replacements).unwrap();
    }
}
