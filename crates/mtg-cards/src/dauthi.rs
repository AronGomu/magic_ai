//! Dauthi Voidwalker and the two ordinary dependencies of its upstream tests.
use mtg_core::{CounterKind, game::*};

fn definitions() -> Definitions {
    let mut defs = Definitions::default();
    for (name, cost, power, toughness, types, keywords) in [
        (
            "Dauthi Voidwalker",
            ManaCost {
                required: [0, 0, 2, 0, 0, 0],
                ..Default::default()
            },
            3,
            2,
            vec!["Dauthi", "Rogue"],
            vec![Keyword::Shadow],
        ),
        (
            "Balduvian Bears",
            ManaCost {
                generic: 1,
                required: [0, 0, 0, 0, 1, 0],
                ..Default::default()
            },
            2,
            2,
            vec!["Bear"],
            vec![],
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost,
                stats: Stats::Fixed { power, toughness },
                keywords: keywords.into_iter().collect(),
                abilities: Default::default(),
            },
        );
        defs.set_creature_subtypes(name, types.into_iter().map(String::from))
            .unwrap();
    }
    defs.set_graveyard_replacements(
        "Dauthi Voidwalker",
        vec![GraveyardReplacement {
            player: ReplacementPlayer::Opponent,
            include_tokens: false,
            counter: Some(CounterKind::Void),
        }],
    )
    .unwrap();
    defs.set_sacrifice_ability(
        "Dauthi Voidwalker",
        SacrificeAbility {
            tap: true,
            sacrifice_source: true,
            cost: ManaCost::default(),
            subtype: String::new(),
            instructions: vec![Instruction::ChooseExiledForFreePlay {
                counter: CounterKind::Void,
            }],
        },
    )
    .unwrap();
    defs.insert(
        "Cancel".into(),
        Definition::Instant {
            cost: ManaCost {
                generic: 1,
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::Counter,
        },
    );
    defs
}

/// Immutable family; construction retains the entire auxiliary metadata catalogue.
pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        crate::registration::DefinitionFamily::from_definitions("dauthi", definitions())
            .expect("valid family metadata")
    })
}

// Compatibility entry point retained until P02C.
pub(super) fn add(defs: &mut Definitions) {
    crate::registration::register_families(defs, &[family()]).expect("disjoint family");
}
