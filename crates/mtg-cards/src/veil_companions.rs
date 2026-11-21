//! Bounded original companions; not release/whole-card registration.
use mtg_core::game::*;
pub fn veil_original_definitions() -> Definitions {
    let mut d = crate::turn_scenario_definitions();
    d.insert(
        "Liliana Vess".into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost {
                generic: 3,
                required: [0, 0, 2, 0, 0, 0],
                ..Default::default()
            },
            loyalty: 5,
            static_abilities: Default::default(),
        },
    );
    d.mark_legendary("Liliana Vess").unwrap();
    d.set_loyalty_abilities(
        "Liliana Vess",
        vec![
            LoyaltyAbility {
                variable: None,
                delta: 1,
                effect: Some(Effect::TargetPlayerDiscard { count: 1 }),
                instructions: vec![],
            },
            LoyaltyAbility {
                variable: None,
                delta: -2,
                effect: None,
                instructions: vec![Instruction::SearchLibraryShuffleTop],
            },
        ],
    )
    .unwrap();
    d.insert(
        "Memnite".into(),
        Definition::Creature {
            additional_types: [CardType::Artifact].into(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    // Original keeps Matter Reshaper in hand. Its death trigger is not exercised
    // or translated here. No ordinary play/release admission is supplied.
    d.insert(
        "Matter Reshaper".into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                generic: 2,
                required: [0, 0, 0, 0, 0, 1],
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 3,
                toughness: 2,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    d.set_creature_subtypes("Memnite", ["Construct".into()])
        .unwrap();
    d.set_creature_subtypes("Matter Reshaper", ["Eldrazi".into()])
        .unwrap();
    d
}
