//! Controlled Zulaport/devour definitions; complete card/deck qualification is open.
use mtg_core::game::*;

fn definitions() -> Definitions {
    let mut defs = Definitions::default();
    for (name, generic, color, power, toughness, subtypes, keywords, static_abilities) in [
        (
            "Zulaport Cutthroat",
            1,
            [0, 0, 1, 0, 0, 0],
            1,
            1,
            vec!["Human", "Rogue", "Ally"],
            vec![],
            vec![],
        ),
        (
            "Gluttonous Slime",
            2,
            [0, 0, 0, 0, 1, 0],
            2,
            2,
            vec!["Ooze"],
            vec![Keyword::Flash],
            vec![StaticAbility::Devour { multiplier: 1 }],
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic,
                    required: color,
                    ..Default::default()
                },
                stats: Stats::Fixed { power, toughness },
                keywords: keywords.into_iter().collect(),
                abilities: CreatureAbilities {
                    static_abilities: static_abilities.into_iter().collect(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(name, subtypes.into_iter().map(str::to_string))
            .unwrap();
    }
    defs.set_death_watchers(
        "Zulaport Cutthroat",
        vec![DeathWatcher {
            subject: DeathSubject::Any,
            controller: EntryController::You,
            nontoken: false,
            subtypes: Default::default(),
            ability: EntryTrigger::Instructions(vec![
                Instruction::EachOpponentLosesLife { amount: 1 },
                Instruction::GainLife { amount: 1 },
            ]),
        }],
    )
    .unwrap();
    defs
}

/// Immutable family; construction retains the entire auxiliary metadata catalogue.
pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        crate::registration::DefinitionFamily::from_definitions("devour", definitions())
            .expect("valid family metadata")
    })
}

// Compatibility entry point retained until P02C.
pub(super) fn add(defs: &mut Definitions) {
    crate::registration::register_families(defs, &[family()]).expect("disjoint family");
}
