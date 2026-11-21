//! Chandra and the ability of her command-zone emblem.
use crate::registration::DefinitionFamily;
use mtg_core::game::*;
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let name = "Chandra, Chill of Compliance";
        defs.insert(
            name.into(),
            Definition::Planeswalker {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 2, 0, 0, 0, 0],
                    ..Default::default()
                },
                loyalty: 3,
                static_abilities: Default::default(),
                subtype: Some("Chandra".into()),
            },
        );
        defs.mark_legendary(name).unwrap();
        defs.set_loyalty_abilities(
            name,
            vec![
                LoyaltyAbility {
                    delta: 1,
                    effect: None,
                    instructions: vec![Instruction::Look {
                        count: 1,
                        choice: LookChoice::SurveilAndRecover {
                            excluded_types: [CardType::Creature, CardType::Land].into(),
                        },
                    }],
                    variable: None,
                },
                LoyaltyAbility {
                    delta: 1,
                    effect: None,
                    instructions: vec![Instruction::AddNoncreatureSpellMana {
                        mana: Mana::Blue,
                        amount: 1,
                    }],
                    variable: None,
                },
                LoyaltyAbility {
                    delta: 0,
                    effect: None,
                    instructions: vec![],
                    variable: Some(VariableLoyaltyEffect::TapArtifactOrCreatureAndStun),
                },
                LoyaltyAbility {
                    delta: -6,
                    effect: None,
                    instructions: vec![Instruction::GetEmblem {
                        ability: EmblemAbility::DrawOnSpellCast,
                    }],
                    variable: None,
                },
            ],
        )
        .unwrap();
        DefinitionFamily::from_definitions("chandra", defs).expect("complete Chandra family")
    })
}
