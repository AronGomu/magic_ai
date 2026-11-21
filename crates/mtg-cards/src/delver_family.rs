//! Delver of Secrets and its printed back face, Insectile Aberration.
use crate::registration::DefinitionFamily;
use mtg_core::game::*;
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let front = "Delver of Secrets";
        defs.insert(
            front.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities::default(),
            },
        );
        defs.set_creature_subtypes(front, ["Human".into(), "Wizard".into()])
            .unwrap();
        defs.set_phase_watchers(
            front,
            vec![PhaseWatcher {
                event: PhaseEvent::Upkeep,
                ability: PhaseAbility::Instructions(vec![
                    Instruction::LookAtTopMayRevealAndTransformSource,
                ]),
            }],
        )
        .unwrap();

        let back = "Insectile Aberration";
        defs.insert(
            back.into(),
            Definition::CreatureBackFace {
                front_face: front.into(),
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 2,
                },
                keywords: [Keyword::Flying].into(),
            },
        );
        defs.set_creature_subtypes(back, ["Human".into(), "Insect".into()])
            .unwrap();
        defs.set_color_indicator(back, [Color::Blue].into())
            .unwrap();

        DefinitionFamily::from_definitions("delver", defs).expect("complete Delver family")
    })
}
