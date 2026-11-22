use crate::registration::DefinitionFamily;
use mtg_core::game::*;
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let name = "Ethereal Forager";
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 4,
                    required: [0, 2, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                keywords: [Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::Delve].into(),
                    attack_triggers: vec![TriggeredAbility {
                        instructions: vec![Instruction::MayReturnLinkedInstantOrSorcery {
                            link: None,
                        }],
                    }],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(name, ["Elemental".into(), "Whale".into()])
            .unwrap();
        DefinitionFamily::from_definitions("ethereal-forager", defs)
            .expect("complete Ethereal Forager family")
    })
}
