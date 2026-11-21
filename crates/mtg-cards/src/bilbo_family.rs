use crate::registration::DefinitionFamily;
use mtg_core::game::*;
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let name = "Bilbo, Thief in the Night";
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::ModifySpellCost {
                        player: SpellCostPlayer::Controller,
                        change: GenericCostChange::ReduceOutsideHand(1),
                    }]
                    .into(),
                    attack_triggers: vec![TriggeredAbility {
                        instructions: vec![
                            Instruction::MayCastArtifactInstantOrSorceryFromGraveyard,
                        ],
                    }],
                    ..Default::default()
                },
            },
        );
        defs.mark_legendary(name).unwrap();
        defs.set_creature_subtypes(name, ["Halfling".into(), "Rogue".into()])
            .unwrap();
        DefinitionFamily::from_definitions("bilbo", defs).expect("complete Bilbo family")
    })
}
