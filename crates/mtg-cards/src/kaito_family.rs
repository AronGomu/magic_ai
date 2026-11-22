//! Kaito's printed planeswalker and hand abilities.
use crate::registration::DefinitionFamily;
use mtg_core::{
    CounterKind,
    game::{
        continuous::{Selection, StaticEffect},
        layers::Change,
        *,
    },
};
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let name = "Kaito, Bane of Nightmares";
        defs.insert(
            name.into(),
            Definition::Planeswalker {
                cost: ManaCost {
                    generic: 2,
                    required: [0, 1, 1, 0, 0, 0],
                    ..Default::default()
                },
                loyalty: 4,
                static_abilities: Default::default(),
                subtype: Some("Kaito".into()),
            },
        );
        defs.mark_legendary(name).unwrap();
        defs.set_ninjutsu_cost(
            name,
            ManaCost {
                generic: 1,
                required: [0, 1, 1, 0, 0, 0],
                ..Default::default()
            },
        )
        .unwrap();
        defs.set_continuous_effects(
            name,
            vec![StaticEffect {
                selection: Selection::SourceDuringControllersTurnWithCounter(CounterKind::Loyalty),
                changes: vec![
                    Change::SetCreatureType("Ninja".into()),
                    Change::Ability("Hexproof".into()),
                    Change::BaseStats(3, 4),
                ],
            }],
        )
        .unwrap();
        defs.set_loyalty_abilities(
            name,
            vec![
                LoyaltyAbility {
                    delta: 1,
                    effect: None,
                    instructions: vec![Instruction::GetEmblem {
                        ability: EmblemAbility::NinjaAnthem,
                    }],
                    variable: None,
                },
                LoyaltyAbility {
                    delta: 0,
                    effect: None,
                    instructions: vec![
                        Instruction::Look {
                            count: 2,
                            choice: LookChoice::Surveil,
                        },
                        Instruction::DrawForOpponentsWhoLostLifeThisTurn,
                    ],
                    variable: None,
                },
                LoyaltyAbility {
                    delta: -2,
                    effect: Some(Effect::TapCreatureAndStun { counters: 2 }),
                    instructions: vec![],
                    variable: None,
                },
            ],
        )
        .unwrap();
        DefinitionFamily::from_definitions("kaito", defs).expect("complete Kaito family")
    })
}
