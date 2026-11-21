use mtg_core::{ObjectId as Id, Player, Zone, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};

const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];

fn definitions() -> Definitions {
    let walker = Definition::Planeswalker {
        subtype: None,
        cost: ManaCost::default(),
        loyalty: 3,
        static_abilities: Default::default(),
    };
    Definitions::from([
        (
            "removal".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: RED,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::DamageToCreatureOrPlaneswalker {
                    amount: DamageAmount::Fixed(2),
                },
            },
        ),
        (
            "dual".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Blue, Mana::Red],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        ),
        ("walker".into(), walker.clone()),
        ("other walker".into(), walker),
    ])
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

#[test]
fn removal_funds_and_casts_against_a_walker_using_its_current_controller() {
    for actor in [Player::One, Player::Two] {
        let mut defs = definitions();
        defs.set_continuous_effects(
            "walker",
            vec![continuous::StaticEffect {
                selection: continuous::Selection::Source,
                changes: vec![layers::Change::Control(actor.opponent())],
            }],
        )
        .unwrap();
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20; 2],
                objects: vec![
                    object("removal", actor, Zone::Hand),
                    object("dual", actor, Zone::Battlefield),
                    object("walker", actor, Zone::Battlefield),
                ],
            },
        )
        .unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 1000 };
        let view = game.observe(actor);
        assert!(view.creatures.is_empty());
        assert_eq!(view.characteristics[&Id(3)].controller, actor.opponent());
        let priority = game.priority_prompt(actor).unwrap();
        assert!(priority.spells.is_empty());
        let mana = game.mana_prompt(actor, Id(2)).unwrap();
        for prompt in [Prompt::Priority(&priority), Prompt::Mana(&mana)] {
            assert_eq!(
                policy.choose(&view, prompt, &mut WorkBudget { remaining: 2 }),
                Err(WorkBudget::EXHAUSTED.into())
            );
        }
        assert_eq!(
            policy
                .choose(&view, Prompt::Priority(&priority), &mut budget)
                .unwrap(),
            Choice::ManaSource(Id(2))
        );
        let tap = Action::TapLand {
            source: Id(2),
            mana: Mana::Red,
        };
        assert_eq!(
            policy
                .choose(&view, Prompt::Mana(&mana), &mut budget)
                .unwrap(),
            Choice::Action(tap.clone())
        );
        game.act(actor, &tap).unwrap();
        let view = game.observe(actor);
        assert_eq!(
            policy
                .choose(
                    &view,
                    Prompt::Priority(&game.priority_prompt(actor).unwrap()),
                    &mut budget
                )
                .unwrap(),
            Choice::TargetedCast(Id(1))
        );
        let cast = game.cast_prompt(actor, Id(1)).unwrap();
        let target = Target::Object(Id(3));
        assert_eq!(cast.targets, [target]);
        let action = Action::Cast {
            spell: Id(1),
            target,
            payment: RED,
        };
        assert_eq!(
            policy
                .choose(&view, Prompt::TargetedCast(&cast), &mut budget)
                .unwrap(),
            Choice::Action(action.clone())
        );
        game.act(actor, &action).unwrap();
    }
}

#[test]
fn removal_declines_when_only_the_friendly_walker_is_a_legal_target() {
    for actor in [Player::One, Player::Two] {
        let mut defs = definitions();
        defs.set_targeting_restrictions("other walker", vec![TargetingRestriction::Hexproof])
            .unwrap();
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20; 2],
                objects: vec![
                    object("removal", actor, Zone::Hand),
                    object("dual", actor, Zone::Battlefield),
                    object("walker", actor, Zone::Battlefield),
                    object("other walker", actor.opponent(), Zone::Battlefield),
                ],
            },
        )
        .unwrap();
        game.act(
            actor,
            &Action::TapLand {
                source: Id(2),
                mana: Mana::Red,
            },
        )
        .unwrap();
        let cast = game.cast_prompt(actor, Id(1)).unwrap();
        assert_eq!(cast.targets, [Target::Object(Id(3))]);
        assert_eq!(
            ControlledPolicy::new(&defs)
                .choose(
                    &game.observe(actor),
                    Prompt::TargetedCast(&cast),
                    &mut WorkBudget { remaining: 1000 },
                )
                .unwrap(),
            Choice::Action(Action::Pass)
        );
    }
}
