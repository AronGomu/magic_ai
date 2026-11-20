//! Test-only characteristics for the recheck fixture and its offline verifier.
use mtg_core::{Zone, game::*};

pub fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let lens = "Stack Lens";
    defs.insert(
        lens.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    defs.set_continuous_effects(
        lens,
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Stack,
                card_type: Some(CardType::Creature),
                color: None,
                controller: None,
            },
            changes: vec![layers::Change::Types {
                add: [CardType::Artifact].into(),
                remove: [CardType::Creature].into(),
            }],
        }],
    )
    .unwrap();
    defs
}
