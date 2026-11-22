//! Soul-Guide Lantern uses an independent entry trigger and two sacrifice abilities.
use mtg_core::game::*;

pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let one_mana = ManaCost {
            generic: 1,
            ..Default::default()
        };
        let name = "Soul-Guide Lantern";
        defs.insert(
            name.into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: one_mana.clone(),
                ability: None,
            },
        );
        defs.set_battlefield_watchers(
            name,
            BattlefieldWatchers {
                own_entry: vec![EntryTrigger::Targeted(Effect::ExileGraveyardCard)],
                ..Default::default()
            },
        )
        .expect("valid Lantern entry trigger");
        defs.set_sacrifice_abilities(
            name,
            [
                (ManaCost::default(), Instruction::ExileOpponentsGraveyards),
                (one_mana, Instruction::Draw { count: 1 }),
            ]
            .into_iter()
            .map(|(cost, instruction)| SacrificeAbility {
                tap: true,
                sacrifice_source: true,
                cost,
                subtype: String::new(),
                instructions: vec![instruction],
            })
            .collect(),
        )
        .expect("valid Lantern sacrifice abilities");
        crate::registration::DefinitionFamily::from_definitions("soul-guide-lantern", defs)
            .expect("complete Soul-Guide Lantern family")
    })
}
