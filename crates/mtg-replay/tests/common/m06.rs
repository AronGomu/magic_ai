use mtg_core::{
    ObjectId, Player, Zone,
    game::{continuous::Duration, layers::Change, *},
};
use mtg_replay::rules::{Case, Decision, Flow, Source};

pub fn definitions() -> Definitions {
    let blue = ManaCost {
        required: [0, 1, 0, 0, 0, 0],
        ..Default::default()
    };
    let effect = |changes| Effect::ChangeCharacteristics {
        target_type: Some(CardType::Creature),
        changes,
        duration: Duration::UntilCleanup,
    };
    Definitions::from([
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        ("Forest".into(), Definition::BasicLand { mana: Mana::Green }),
        (
            "Runeclaw Bear".into(),
            Definition::Creature {
                cost: ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    generic: 1,
                    ..Default::default()
                },
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
        (
            "Jump".into(),
            Definition::TargetedSpell {
                cost: blue.clone(),
                timing: SpellTiming::Instant,
                effect: effect(vec![Change::Ability("Flying".into())]),
            },
        ),
        (
            "Turn to Frog".into(),
            Definition::TargetedSpell {
                cost: ManaCost { generic: 1, ..blue },
                timing: SpellTiming::Instant,
                effect: effect(vec![
                    Change::RemoveAbilities,
                    Change::BaseStats(1, 1),
                    Change::Colors([Color::Blue].into()),
                    Change::Subtypes {
                        add: ["Frog".into()].into(),
                        remove: ["Bear".into()].into(),
                    },
                ]),
            },
        ),
    ])
}
pub fn scenario(caster: Player) -> (Definitions, Case, Vec<usize>, Vec<[View; 2]>) {
    let mut defs = definitions();
    defs.set_creature_subtypes("Runeclaw Bear", ["Bear".into()])
        .unwrap();
    let objects = std::iter::once(SetupObject {
        card: "Runeclaw Bear".into(),
        owner: caster,
        zone: Zone::Battlefield,
    })
    .chain((0..4).map(|_| SetupObject {
        card: "Island".into(),
        owner: caster,
        zone: Zone::Battlefield,
    }))
    .chain(["Jump", "Turn to Frog", "Jump"].map(|card| SetupObject {
        card: card.into(),
        owner: caster,
        zone: Zone::Hand,
    }))
    .chain([Player::One, Player::Two].into_iter().flat_map(|owner| {
        (0..2).map(move |_| SetupObject {
            card: "Forest".into(),
            owner,
            zone: Zone::Library,
        })
    }))
    .collect();
    let setup = Setup {
        active: Player::One,
        life: [20; 2],
        objects,
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    let mut decisions = vec![];
    let mut checkpoints = vec![0];
    let mut views = vec![[game.observe(Player::One), game.observe(Player::Two)]];
    fn act(game: &mut Game<'_>, decisions: &mut Vec<Decision>, actor: Player, action: Action) {
        game.act(actor, &action).unwrap();
        decisions.push(Decision { actor, action });
    }
    for (spell, lands, payment) in [
        (6, vec![2], [0, 1, 0, 0, 0, 0]),
        (7, vec![3, 4], [0, 2, 0, 0, 0, 0]),
        (8, vec![5], [0, 1, 0, 0, 0, 0]),
    ] {
        if game.decision_actor() != Some(caster) {
            let actor = game.decision_actor().unwrap();
            act(&mut game, &mut decisions, actor, Action::Pass);
        }
        for id in lands {
            act(
                &mut game,
                &mut decisions,
                caster,
                Action::TapForMana {
                    source: ObjectId(id),
                },
            );
        }
        // The authoritative prompt must contain the actual chosen target.
        assert!(
            game.cast_prompt(caster, ObjectId(spell))
                .unwrap()
                .targets
                .contains(&Target::Object(ObjectId(1)))
        );
        act(
            &mut game,
            &mut decisions,
            caster,
            Action::Cast {
                spell: ObjectId(spell),
                target: Target::Object(ObjectId(1)),
                payment,
            },
        );
        for _ in 0..2 {
            let actor = game.decision_actor().unwrap();
            act(&mut game, &mut decisions, actor, Action::Pass);
        }
        checkpoints.push(decisions.len());
        views.push([game.observe(Player::One), game.observe(Player::Two)]);
    }
    for _ in 0..80 {
        let v = game.observe(Player::One);
        if v.turn
            .as_ref()
            .is_some_and(|t| t.number == 2 && t.step == Step::PrecombatMain)
        {
            break;
        }
        let decision_actor = game.decision_actor().unwrap();
        let action = match game.turn_prompt(decision_actor).unwrap() {
            Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
            Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
            Some(other) => panic!("unexpected boundary {other:?}"),
            None => Action::Pass,
        };
        let actor = game.decision_actor().unwrap();
        act(&mut game, &mut decisions, actor, action);
    }
    assert_eq!(game.observe(Player::One).turn.as_ref().unwrap().number, 2);
    checkpoints.push(decisions.len());
    views.push([game.observe(Player::One), game.observe(Player::Two)]);
    let expected = mtg_replay::rules::Expected {
        checkpoint: decisions.len(),
        life: [20; 2],
        stack_size: 0,
        progress: Progress::Active,
        step: Some(Step::PrecombatMain),
        creatures: None,
        hand_sizes: None,
        library_sizes: None,
    };
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("m06-runtime-{caster:?}"),
        source: Source {
            engine: "authored".into(),
            revision: "m06-runtime-v1".into(),
            file: "tests/common/m06.rs".into(),
            method: "scenario".into(),
            license: "project".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        decisions,
        assertions: vec![expected],
    };
    (defs, case, checkpoints, views)
}
