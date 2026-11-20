//! Opt-in companions for Force of Negation rules cases.
use mtg_core::game::continuous::{Selection, StaticEffect};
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

/// Prepared pitch-color cases. Vision supplies its printed characteristics,
/// Mist Intruder supplies devoid and flying, and Painter has blue chosen.
/// Suspend, ingest and Painter's as-enters decision are outside this registry.
pub fn negation_pitch_color_definitions() -> Definitions {
    let mut defs = crate::turn_scenario_definitions();
    let vision = "Ancestral Vision";
    defs.insert(
        vision.into(),
        Definition::CardFixture {
            types: vec![CardType::Sorcery],
        },
    );
    defs.set_color_indicator(vision, [Color::Blue].into())
        .unwrap();

    let intruder = "Mist Intruder";
    defs.insert(
        intruder.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                generic: 1,
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 1,
                toughness: 2,
            },
            keywords: [Keyword::Flying].into(),
            abilities: Default::default(),
        },
    );
    defs.set_creature_subtypes(intruder, ["Eldrazi".into(), "Drone".into()])
        .unwrap();
    defs.mark_devoid(intruder).unwrap();

    let painter = "Painter's Servant";
    defs.insert(
        painter.into(),
        Definition::Creature {
            additional_types: [CardType::Artifact].into(),
            cost: ManaCost {
                generic: 2,
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 1,
                toughness: 3,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    defs.set_creature_subtypes(painter, ["Scarecrow".into()])
        .unwrap();
    defs.set_continuous_effects(
        painter,
        vec![StaticEffect {
            selection: Selection::AllObjects,
            changes: vec![layers::Change::AddColors([Color::Blue].into())],
        }],
    )
    .unwrap();
    defs
}

/// Printed Foulmire Knight and Profane Insight for Adventure comparisons.
pub fn negation_adventure_definitions() -> Definitions {
    let mut defs = crate::turn_scenario_definitions();
    let knight = "Foulmire Knight";
    let insight = "Profane Insight";
    let black = ManaCost {
        required: [0, 0, 1, 0, 0, 0],
        ..Default::default()
    };
    defs.insert(
        knight.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: black.clone(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: [Keyword::Deathtouch].into(),
            abilities: Default::default(),
        },
    );
    defs.set_creature_subtypes(knight, ["Zombie".into(), "Knight".into()])
        .unwrap();
    defs.insert(
        insight.into(),
        Definition::Spell {
            cost: ManaCost {
                generic: 2,
                ..black
            },
            timing: SpellTiming::Instant,
            instructions: vec![
                Instruction::Draw { count: 1 },
                Instruction::LoseLife { amount: 1 },
            ],
        },
    );
    defs.set_adventure(knight, insight).unwrap();
    defs
}

fn white_cost(generic: u16) -> ManaCost {
    ManaCost {
        generic,
        required: [1, 0, 0, 0, 0, 0],
        ..Default::default()
    }
}
