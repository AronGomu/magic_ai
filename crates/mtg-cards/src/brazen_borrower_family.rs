//! Brazen Borrower and its printed Adventure, Petty Theft.
use crate::registration::DefinitionFamily;
use mtg_core::game::*;
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let creature = "Brazen Borrower";
        defs.insert(
            creature.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 2, 0, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 1,
                },
                keywords: [Keyword::Flash, Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::BlocksOnlyFlying].into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(creature, ["Faerie".into(), "Rogue".into()])
            .unwrap();
        let adventure = "Petty Theft";
        defs.insert(
            adventure.into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::ReturnOpponentNonlandPermanent,
            },
        );
        defs.set_adventure(creature, adventure).unwrap();
        DefinitionFamily::from_definitions("brazen-borrower", defs)
            .expect("complete Brazen Borrower family")
    })
}
