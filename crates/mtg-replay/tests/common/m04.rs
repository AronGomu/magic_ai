//! Project-authored definitions shared by the M04 replay and Session tests.
use mtg_core::game::*;

pub const LAND: &str = "M04 glass shore";
pub const FORK: &str = "M04 glass fork";
pub const SPELL: &str = "M04 prism spark";
pub const WARD: &str = "M04 toll sentinel";
pub const PROTECTED: &str = "M04 prism sentinel";

pub const COLORLESS: [u16; 6] = [0, 0, 0, 0, 0, 1];
pub const LIFE: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toll {
    Generic,
    Colorless,
    Life,
}

pub fn definitions(toll: Toll) -> Definitions {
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
    if toll == Toll::Colorless {
        defs.insert(
            FORK.into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Blue, Mana::Colorless],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
    }
    let ward = match toll {
        Toll::Generic => TargetingRestriction::Ward { amount: 1 },
        Toll::Colorless => TargetingRestriction::WardWithCost(WardCost::Mana {
            required: COLORLESS,
            generic: 0,
        }),
        Toll::Life => TargetingRestriction::WardWithCost(WardCost::Life(LIFE)),
    };
    let protection = if toll == Toll::Generic {
        TargetingRestriction::ProtectionFromColors([Color::Blue].into())
    } else {
        TargetingRestriction::ProtectionFromCardTypes([CardType::Instant].into())
    };
    defs.set_targeting_restrictions(WARD, vec![ward]).unwrap();
    defs.set_targeting_restrictions(PROTECTED, vec![protection])
        .unwrap();
    defs
}
