//! Engineered Explosives uses the shared variable-cost and sacrifice paths.
use mtg_core::{CounterKind, game::*};

pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let name = "Engineered Explosives";
        defs.insert(
            name.into(),
            Definition::VariableArtifact {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::Sunburst].into(),
            },
        );
        defs.set_sacrifice_ability(
            name,
            SacrificeAbility {
                tap: false,
                sacrifice_source: true,
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                subtype: String::new(),
                instructions: vec![
                    Instruction::DestroyNonlandsWithManaValueEqualToSourceCounters {
                        counter: CounterKind::Charge,
                        last_known: None,
                    },
                ],
            },
        )
        .expect("valid self-sacrifice ability");
        crate::registration::DefinitionFamily::from_definitions("engineered-explosives", defs)
            .expect("complete Engineered Explosives family")
    })
}
