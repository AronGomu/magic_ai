//! Controlled mill/radiation definitions. Whole-card and deck qualification
//! still require the full acceptance contract and unsupported interactions.
use mtg_core::game::*;

fn definitions() -> Definitions {
    let mut defs = Definitions::default();
    for (name, generic, required, power, toughness, subtypes, keywords, static_abilities) in [
        (
            "Glowing One",
            2,
            [0, 0, 0, 0, 1, 0],
            2,
            2,
            vec!["Zombie", "Mutant"],
            vec![Keyword::Deathtouch],
            vec![],
        ),
        (
            "Infesting Radroach",
            2,
            [0, 0, 1, 0, 0, 0],
            2,
            2,
            vec!["Insect", "Mutant"],
            vec![Keyword::Flying],
            vec![StaticAbility::CantBlock],
        ),
        (
            "Goblin Piker",
            1,
            [0, 0, 0, 1, 0, 0],
            2,
            1,
            vec!["Goblin", "Warrior"],
            vec![],
            vec![],
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic,
                    required,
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
        defs.set_creature_subtypes(name, subtypes.into_iter().map(String::from))
            .unwrap();
    }
    for (name, amount) in [
        ("Glowing One", CombatDamageAmount::Fixed(4)),
        ("Infesting Radroach", CombatDamageAmount::Dealt),
    ] {
        defs.set_combat_damage_player_abilities(
            name,
            vec![CombatDamagePlayerAbility::AddCounters {
                kind: mtg_core::PlayerCounterKind::Rad,
                amount,
            }],
        )
        .unwrap();
    }
    defs.set_mill_watchers(
        "Glowing One",
        vec![MillWatcher {
            player: MillPlayer::Any,
            source_zone: MillSourceZone::Battlefield,
            nonland: true,
            ability: MillAbility::Instructions(vec![Instruction::GainLife { amount: 1 }]),
        }],
    )
    .unwrap();
    defs.set_mill_watchers(
        "Infesting Radroach",
        vec![MillWatcher {
            player: MillPlayer::Opponent,
            source_zone: MillSourceZone::Graveyard,
            nonland: true,
            ability: MillAbility::MayReturnSourceToHand,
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
        crate::registration::DefinitionFamily::from_definitions("mill_watchers", definitions())
            .expect("valid family metadata")
    })
}

// Compatibility entry point retained until P02C.
pub(super) fn add(defs: &mut Definitions) {
    crate::registration::register_families(defs, &[family()]).expect("disjoint family");
}
