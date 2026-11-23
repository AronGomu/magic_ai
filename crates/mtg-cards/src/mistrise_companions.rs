//! Opt-in definitions for the pinned Mistrise Village originals.
use mtg_core::game::*;

pub fn mistrise_original_definitions() -> Definitions {
    let mut defs = crate::turn_scenario_definitions();
    defs.insert(
        "Mistrise Village".into(),
        Definition::UtilityLand {
            mana: Mana::Blue,
            untapped_with: Some([BasicLandType::Mountain, BasicLandType::Forest].into()),
            tap_ability: TapAbility {
                cost: blue_cost(0, 1),
                instructions: vec![Instruction::NextSpellCantBeCounteredThisTurn],
            },
        },
    );
    let narset = "Narset, Parter of Veils";
    defs.insert(
        narset.into(),
        Definition::Planeswalker {
            subtype: None,
            cost: blue_cost(1, 2),
            loyalty: 5,
            static_abilities: [StaticAbility::LimitDrawsPerTurn {
                player: DrawPlayer::Opponent,
                max: 1,
            }]
            .into(),
        },
    );
    defs.mark_legendary(narset).unwrap();
    defs.set_loyalty_abilities(
        narset,
        vec![LoyaltyAbility {
            variable: None,
            delta: -2,
            effect: None,
            instructions: vec![Instruction::Look {
                count: 4,
                choice: LookChoice::RevealAndKeepOne {
                    required_any_type: Default::default(),
                    excluded_types: [CardType::Land, CardType::Creature].into(),
                },
            }],
        }],
    )
    .unwrap();
    defs.insert(
        "Bear Cub".into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                generic: 1,
                required: [0, 0, 0, 0, 1, 0],
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    defs.set_creature_subtypes("Bear Cub", ["Bear".into()])
        .unwrap();

    // The originals cast these cards. They never activate Spellbomb or cycle Illumination.
    defs.insert(
        "Aether Spellbomb".into(),
        Definition::Artifact {
            cost: ManaCost {
                generic: 1,
                ..Default::default()
            },
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    defs.insert(
        "Hieroglyphic Illumination".into(),
        Definition::Spell {
            cost: blue_cost(3, 1),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::Draw { count: 2 }],
        },
    );
    defs
}

fn blue_cost(generic: u16, blue: u16) -> ManaCost {
    ManaCost {
        generic,
        required: [0, blue, 0, 0, 0, 0],
        ..Default::default()
    }
}
