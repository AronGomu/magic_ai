//! Opt-in printed companions for the Force of Negation cost and exile cases.
use mtg_core::{CounterKind, game::*};

pub fn negation_companion_definitions() -> Definitions {
    let mut defs = crate::turn_scenario_definitions();
    let thalia = "Thalia, Guardian of Thraben";
    defs.insert(
        thalia.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: white_cost(1),
            stats: Stats::Fixed {
                power: 2,
                toughness: 1,
            },
            keywords: [Keyword::FirstStrike].into(),
            abilities: CreatureAbilities {
                static_abilities: [StaticAbility::IncreaseNoncreatureSpellCost(1)].into(),
                ..Default::default()
            },
        },
    );
    defs.set_creature_subtypes(thalia, ["Human".into(), "Soldier".into()])
        .unwrap();
    defs.mark_legendary(thalia).unwrap();

    let familiar = "Stonebinder's Familiar";
    defs.insert(
        familiar.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: white_cost(0),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: CreatureAbilities {
                your_turn_exile_trigger: Some(TriggeredAbility {
                    instructions: vec![Instruction::PutCountersOnSource {
                        kind: CounterKind::PlusOnePlusOne,
                        amount: 1,
                    }],
                }),
                ..Default::default()
            },
        },
    );
    defs.set_creature_subtypes(familiar, ["Spirit".into(), "Dog".into()])
        .unwrap();
    defs
}

fn white_cost(generic: u16) -> ManaCost {
    ManaCost {
        generic,
        required: [1, 0, 0, 0, 0, 0],
        ..Default::default()
    }
}
