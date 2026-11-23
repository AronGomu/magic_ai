//! Blue selection family shared by production and opt-in registration.
use crate::registration::DefinitionFamily;
use mtg_core::game::{Definition, Instruction, LookChoice, ManaCost, SpellTiming};

/// Immutable definitions for blue selection spells.
/// Does not grant admission.
pub fn cantrip_family() -> &'static DefinitionFamily {
    static FAMILY: std::sync::OnceLock<DefinitionFamily> = std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        DefinitionFamily::new(
            "blue-selection",
            [
                (
                    "Brainstorm",
                    0,
                    SpellTiming::Instant,
                    vec![
                        Instruction::Draw { count: 3 },
                        Instruction::HandToTop { count: 2 },
                    ],
                ),
                (
                    "Chart a Course",
                    1,
                    SpellTiming::Sorcery,
                    vec![
                        Instruction::Draw { count: 2 },
                        Instruction::DiscardUnlessAttacked,
                    ],
                ),
                (
                    "Consider",
                    0,
                    SpellTiming::Instant,
                    vec![
                        Instruction::Look {
                            count: 1,
                            choice: LookChoice::Surveil,
                        },
                        Instruction::Draw { count: 1 },
                    ],
                ),
                (
                    "Ponder",
                    0,
                    SpellTiming::Sorcery,
                    vec![
                        Instruction::Look {
                            count: 3,
                            choice: LookChoice::OrderTop,
                        },
                        Instruction::MayShuffle,
                        Instruction::Draw { count: 1 },
                    ],
                ),
                (
                    "Preordain",
                    0,
                    SpellTiming::Sorcery,
                    vec![
                        Instruction::Look {
                            count: 2,
                            choice: LookChoice::Scry,
                        },
                        Instruction::Draw { count: 1 },
                    ],
                ),
                (
                    "Tune the Narrative",
                    0,
                    SpellTiming::Instant,
                    vec![
                        Instruction::Draw { count: 1 },
                        Instruction::AddControllerCounters {
                            kind: mtg_core::PlayerCounterKind::Energy,
                            amount: 2,
                        },
                    ],
                ),
                (
                    "Stock Up",
                    2,
                    SpellTiming::Sorcery,
                    vec![Instruction::Look {
                        count: 5,
                        choice: LookChoice::Keep { count: 2 },
                    }],
                ),
            ]
            .into_iter()
            .map(|(name, generic, timing, instructions)| {
                (
                    name.into(),
                    Definition::Spell {
                        cost: ManaCost {
                            generic,
                            required: [0, 1, 0, 0, 0, 0],
                            ..Default::default()
                        },
                        timing,
                        instructions,
                    },
                )
            }),
        )
        .expect("unique representative family names")
    })
}
