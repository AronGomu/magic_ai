//! Project-authored definitions shared by the M04 replay and Session tests.
use mtg_core::game::*;

pub const LAND: &str = "M04 glass shore";
pub const SPELL: &str = "M04 prism spark";
pub const WARD: &str = "M04 toll sentinel";
pub const PROTECTED: &str = "M04 prism sentinel";

pub fn definitions() -> Definitions {
    let sentinel = Definition::Creature {
        cost: ManaCost::default(),
        additional_types: Default::default(),
        abilities: Default::default(),
        keywords: Default::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 8,
        },
    };
    let mut defs = Definitions::from([
        (LAND.into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            SPELL.into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (WARD.into(), sentinel.clone()),
        (PROTECTED.into(), sentinel),
    ]);
    defs.set_targeting_restrictions(WARD, vec![TargetingRestriction::Ward { amount: 1 }])
        .unwrap();
    defs.set_targeting_restrictions(
        PROTECTED,
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Blue].into(),
        )],
    )
    .unwrap();
    defs
}
