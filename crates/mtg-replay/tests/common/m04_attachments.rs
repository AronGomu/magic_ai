use mtg_core::game::*;

pub const AURA: &str = "Glass Orchard Thread";
pub const FORT: &str = "Hollow Bank Brace";
pub const LAND: &str = "Lumen Basin";
pub const BODY: &str = "Lantern Hatchling";
pub const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

pub fn definitions() -> Definitions {
    Definitions::from([
        (
            AURA.into(),
            Definition::Aura {
                cost: ManaCost {
                    required: BLUE,
                    ..Default::default()
                },
                enchant: Enchant::PermanentYouControl(CardType::Creature),
            },
        ),
        (
            FORT.into(),
            Definition::Fortification {
                cost: ManaCost::default(),
                fortify_cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
            },
        ),
        (LAND.into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            BODY.into(),
            Definition::Creature {
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 4,
                },
                keywords: Default::default(),
                additional_types: Default::default(),
                abilities: Default::default(),
            },
        ),
    ])
}
