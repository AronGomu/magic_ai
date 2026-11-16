//! Fracturing Gust and the complete printed abilities of its reference consumers.
use mtg_core::game::*;

pub(super) fn add(defs: &mut Definitions) {
    let mut cost = ManaCost {
        generic: 2,
        ..Default::default()
    };
    cost.hybrid[3] = 3; // W/G.
    defs.insert(
        "Fracturing Gust".into(),
        Definition::Spell {
            cost,
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::DestroyArtifactsAndEnchantments {
                life_per_destroyed: 2,
            }],
        },
    );
    for (name, generic, power, toughness, subtype, keywords) in [
        ("Guardian Automaton", 4, 3, 3, "Construct", vec![]),
        (
            "Darksteel Gargoyle",
            7,
            3,
            3,
            "Gargoyle",
            vec![Keyword::Flying, Keyword::Indestructible],
        ),
        ("Ornithopter", 0, 0, 2, "Thopter", vec![Keyword::Flying]),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: [CardType::Artifact].into(),
                cost: ManaCost {
                    generic,
                    ..Default::default()
                },
                stats: Stats::Fixed { power, toughness },
                keywords: keywords.into_iter().collect(),
                abilities: Default::default(),
            },
        );
        defs.set_creature_subtypes(name, [subtype.into()]).unwrap();
    }
    defs.set_death_watchers(
        "Guardian Automaton",
        vec![DeathWatcher {
            subject: DeathSubject::This,
            controller: EntryController::Any,
            nontoken: false,
            subtypes: Default::default(),
            ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 3 }]),
        }],
    )
    .unwrap();
    defs.insert(
        "Witch Hunt".into(),
        Definition::Enchantment {
            static_abilities: [StaticAbility::PlayersCantGainLife].into(),
            cost: ManaCost {
                generic: 4,
                required: [0, 0, 0, 1, 0, 0],
                ..Default::default()
            },
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.set_phase_watchers(
        "Witch Hunt",
        vec![
            PhaseWatcher {
                event: PhaseEvent::Upkeep,
                ability: PhaseAbility::DamageController { amount: 4 },
            },
            PhaseWatcher {
                event: PhaseEvent::EndStep,
                ability: PhaseAbility::RandomOpponentGainsControl,
            },
        ],
    )
    .unwrap();
}
