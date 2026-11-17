use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
#[test]
fn m01_bot_uses_filtered_target_prompt_and_passes_when_only_self_is_legal() {
    let defs = Definitions::from([
        (
            "damage".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "grant".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                    restriction: TargetingRestriction::Hexproof,
                    player: true,
                    permanents: true,
                }],
            },
        ),
    ]);
    let a = Player::One;
    let b = Player::Two;
    let setup = Setup {
        active: a,
        life: [20; 2],
        objects: vec![
            SetupObject {
                card: "damage".into(),
                owner: a,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "grant".into(),
                owner: b,
                zone: Zone::Hand,
            },
        ],
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.act(a, &Action::Pass).unwrap();
    game.act(
        b,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    game.act(b, &Action::Pass).unwrap();
    game.act(a, &Action::Pass).unwrap();
    let prompt = game.cast_prompt(a, ObjectId(1)).unwrap();
    assert_eq!(prompt.targets, vec![Target::Player(a)]);
    let mut policy = ControlledPolicy::new(&defs);
    let before = game.snapshot().clone();
    let Choice::Action(action) = policy
        .choose(
            &game.observe(a),
            Prompt::TargetedCast(&prompt),
            &mut WorkBudget { remaining: 100_000 },
        )
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(game.snapshot(), &before);
    assert_eq!(action, Action::Pass);
    game.act(a, &action).unwrap();
    assert!(game.observe(a).stack.is_empty());
}
