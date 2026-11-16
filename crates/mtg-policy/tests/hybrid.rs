use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};

#[test]
fn policy_funds_hybrid_with_useful_colors_and_submits_legal_cast() {
    let a = Player::One;
    let mut cost = ManaCost {
        generic: 2,
        ..Default::default()
    };
    cost.hybrid[3] = 3;
    let defs = Definitions::from([
        (
            "spell".into(),
            Definition::Instant {
                cost,
                effect: Effect::Damage { amount: 1 },
            },
        ),
        (
            "land".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Blue, Mana::Green],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        ),
    ]);
    let setup = Setup {
        active: a,
        life: [20; 2],
        objects: std::iter::once(SetupObject {
            card: "spell".into(),
            owner: a,
            zone: Zone::Hand,
        })
        .chain((0..5).map(|_| SetupObject {
            card: "land".into(),
            owner: a,
            zone: Zone::Battlefield,
        }))
        .collect(),
    };
    let mut game = Game::new(&defs, &setup).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    for id in 2..=6 {
        let prompt = game.mana_prompt(a, ObjectId(id)).unwrap();
        let before = game.observe(a);
        assert!(
            policy
                .choose(
                    &before,
                    Prompt::Mana(&prompt),
                    &mut WorkBudget { remaining: 1 }
                )
                .is_err()
        );
        assert_eq!(game.observe(a), before);
        let choice = policy
            .choose(
                &before,
                Prompt::Mana(&prompt),
                &mut WorkBudget { remaining: 100_000 },
            )
            .unwrap();
        let expected = if id < 5 { Mana::Green } else { Mana::Blue };
        assert_eq!(
            choice,
            Choice::Action(Action::TapLand {
                source: ObjectId(id),
                mana: expected
            })
        );
        let Choice::Action(action) = choice else {
            panic!()
        };
        game.act(a, &action).unwrap();
    }
    let prompt = game.cast_prompt(a, ObjectId(1)).unwrap();
    let before = game.observe(a);
    assert!(
        policy
            .choose(
                &before,
                Prompt::TargetedCast(&prompt),
                &mut WorkBudget { remaining: 20 }
            )
            .is_err()
    );
    let choice = policy
        .choose(
            &before,
            Prompt::TargetedCast(&prompt),
            &mut WorkBudget { remaining: 100_000 },
        )
        .unwrap();
    let Choice::Action(action) = choice else {
        panic!()
    };
    game.act(a, &action).unwrap();
    assert_eq!(game.observe(a).mana[0], [0; 6]);
    assert_eq!(game.observe(a).stack.len(), 1);
}
