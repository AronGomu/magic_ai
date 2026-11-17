//! Pinned Veil definition; registration does not imply whole-card qualification.
use mtg_core::game::*;

pub fn veil_family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        crate::registration::DefinitionFamily::new(
            "veil-of-summer",
            [(
                "Veil of Summer".into(),
                Definition::Spell {
                    cost: ManaCost {
                        required: [0, 0, 0, 0, 1, 0],
                        ..Default::default()
                    },
                    timing: SpellTiming::Instant,
                    instructions: vec![
                        Instruction::DrawIfOpponentCastColorsThisTurn {
                            colors: [Color::Blue, Color::Black].into(),
                            count: 1,
                        },
                        Instruction::SpellsCantBeCounteredUntilEndOfTurn,
                        Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                            restriction: TargetingRestriction::HexproofFromColors(
                                [Color::Blue].into(),
                            ),
                            player: true,
                            permanents: true,
                        },
                        Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                            restriction: TargetingRestriction::HexproofFromColors(
                                [Color::Black].into(),
                            ),
                            player: true,
                            permanents: true,
                        },
                    ],
                },
            )],
        )
        .expect("unique Veil family")
    })
}
