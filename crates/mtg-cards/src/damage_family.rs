//! Bounded damage fixtures, including deliberately uncastable creatures.
pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        use mtg_core::game::{CardType, Definition, Effect, Mana, ManaCost, Stats};
        let defs = mtg_core::game::Definitions::from([
            ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
            ("Forest".into(), Definition::BasicLand { mana: Mana::Green }),
            (
                "Craw Wurm".into(),
                Definition::CreatureFixture {
                    stats: Stats::Fixed {
                        power: 6,
                        toughness: 4,
                    },
                },
            ),
            // Sejiri Merfolk's Plains-dependent abilities do not apply in these fixtures:
            // the setup validator below rejects Plains/other unsupported definitions.
            (
                "Sejiri Merfolk".into(),
                Definition::CreatureFixture {
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 1,
                    },
                },
            ),
            (
                "Tarmogoyf".into(),
                Definition::CreatureFixture {
                    stats: Stats::GraveyardCardTypes {
                        power_offset: 0,
                        toughness_offset: 1,
                        controller_only: false,
                    },
                },
            ),
            (
                "Clear a Path".into(),
                Definition::GraveyardFixture {
                    types: vec![CardType::Sorcery],
                },
            ),
            (
                "Lightning Bolt".into(),
                Definition::Instant {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                        any_color: false,
                    },
                    effect: Effect::Damage { amount: 3 },
                },
            ),
        ]);
        crate::registration::DefinitionFamily::from_definitions("damage", defs)
            .expect("valid damage family")
    })
}
