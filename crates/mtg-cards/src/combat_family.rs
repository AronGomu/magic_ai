//! Controlled combat family definitions; qualification remains separate.
use mtg_core::game::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        defs.insert(
            "Mishra's Bauble".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost::default(),
                ability: Some(mtg_core::game::ArtifactAbility::LookAndDelayedDraw {
                    look: 1,
                    draw: 1,
                }),
            },
        );
        defs.insert(
            "Urza's Bauble".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost::default(),
                ability: Some(ArtifactAbility::LookAtRandomHandCardAndDelayedDraw { draw: 1 }),
            },
        );
        defs.insert(
            "Unholy Heat".into(),
            Definition::Instant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::DamageToCreatureOrPlaneswalker {
                    amount: mtg_core::game::DamageAmount::Conditional {
                        condition: mtg_core::game::Condition::ControllerGraveyardCardTypes {
                            minimum: 4,
                        },
                        satisfied: 6,
                        otherwise: 2,
                    },
                },
            },
        );
        defs.insert(
            "Swords to Plowshares".into(),
            Definition::Instant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [1, 0, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::ExileCreatureAndGainLife,
            },
        );
        defs.insert(
            "Wasteland".into(),
            Definition::ActivatedLand {
                cost: mtg_core::game::LandActivationCost::TapSacrifice,
                mana: Mana::Colorless,
                effect: mtg_core::game::Effect::DestroyNonbasicLand,
            },
        );
        defs.insert(
            "Stifle".into(),
            Definition::Instant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::CounterAbility,
            },
        );
        defs.insert(
            "Counterspell".into(),
            Definition::Instant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 2, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::Counter,
            },
        );
        defs.insert("Island".into(), Definition::BasicLand { mana: Mana::Blue });
        defs.insert(
            "Elvish Visionary".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    generic: 1,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::Draw {
                        count: 1,
                    }])],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Elvish Visionary", ["Elf".into(), "Shaman".into()])
            .expect("registered creature");
        let strix = "Baleful Strix";
        defs.insert(
            strix.into(),
            Definition::Creature {
                additional_types: [CardType::Artifact].into(),
                cost: ManaCost {
                    required: [0, 1, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: [Keyword::Flying, Keyword::Deathtouch].into(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::Draw {
                        count: 1,
                    }])],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(strix, ["Bird".into()]).unwrap();
        defs.insert(
            "Consign to Memory".into(),
            Definition::ReplicateSpell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                timing: SpellTiming::Instant,
                effect: mtg_core::game::Effect::CounterTriggeredOrColorless,
                replicate: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic: 1,
                    any_color: false,
                },
            },
        );
        defs.insert(
            "Pyrokinesis".into(),
            Definition::DividedCreatureDamage {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 2, 0, 0],
                    generic: 4,
                    any_color: false,
                },
                timing: SpellTiming::Instant,
                amount: 4,
                minimum_targets: 0,
                alternative: Some(mtg_core::game::AlternativeCost::PayLifeAndExile {
                    life: 0,
                    color: mtg_core::game::Color::Red,
                }),
            },
        );
        defs.insert(
            "Price of Progress".into(),
            Definition::Spell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::DamageEachPlayerForNonbasicLands {
                    amount_per_land: 2,
                }],
            },
        );
        defs.insert(
            "Dragon's Rage Channeler".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: mtg_core::game::CreatureAbilities {
                    attack_triggers: vec![],
                    draw_watchers: vec![],
                    your_turn_exile_trigger: None,
                    entry_watchers: vec![],
                    static_abilities: Default::default(),
                    enter_triggers: vec![],
                    cast_triggers: vec![mtg_core::game::CastTrigger {
                        filter: mtg_core::game::CastFilter::NoncreatureSpell,
                        ability: mtg_core::game::CastAbility::Instructions {
                            instructions: vec![Instruction::Look {
                                count: 1,
                                choice: LookChoice::Surveil,
                            }],
                        },
                    }],
                    conditional: Some(mtg_core::game::ConditionalCreatureEffect {
                        condition: mtg_core::game::Condition::ControllerGraveyardCardTypes {
                            minimum: 4,
                        },
                        power: 2,
                        toughness: 2,
                        keywords: [Keyword::Flying].into(),
                        attacks_if_able: true,
                    }),
                    ..Default::default()
                },
            },
        );
        defs.insert("Plains".into(), Definition::BasicLand { mana: Mana::White });
        defs.insert("Swamp".into(), Definition::BasicLand { mana: Mana::Black });
        let minus_counter = mtg_core::CounterKind::MinusOneMinusOne;
        defs.insert(
            "Moonshadow".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::EnterWithCounters {
                        kind: minus_counter,
                        count: 6,
                    }]
                    .into(),
                    your_graveyard_permanent_batch: Some(PermanentGraveyardTrigger {
                        while_has_counter: minus_counter,
                        instructions: vec![Instruction::RemoveCountersFromSource {
                            kind: minus_counter,
                            count: 1,
                        }],
                    }),
                    ..Default::default()
                },
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 7,
                    toughness: 7,
                },
                keywords: [Keyword::Menace].into(),
            },
        );
        defs.set_creature_subtypes("Moonshadow", ["Elemental".into()])
            .unwrap();
        defs.insert(
            "Barrowgoyf".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: Default::default(),
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 2,
                    ..Default::default()
                },
                stats: Stats::GraveyardCardTypes {
                    power_offset: 0,
                    toughness_offset: 1,
                    controller_only: false,
                },
                keywords: [Keyword::Deathtouch, Keyword::Lifelink].into(),
            },
        );
        defs.set_creature_subtypes("Barrowgoyf", ["Lhurgoyf".into()])
            .unwrap();
        defs.set_combat_damage_player_abilities(
            "Barrowgoyf",
            vec![CombatDamagePlayerAbility::MayMillThenPutCardInHand {
                card_type: CardType::Creature,
            }],
        )
        .unwrap();
        let engineer = "Plague Engineer";
        defs.insert(
            engineer.into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::ChooseCreatureTypeOnEntry].into(),
                    ..Default::default()
                },
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 2,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: [Keyword::Deathtouch].into(),
            },
        );
        defs.set_creature_subtypes(engineer, ["Phyrexian".into(), "Carrier".into()])
            .unwrap();
        defs.set_continuous_effects(
            engineer,
            vec![StaticEffect {
                selection: Selection::OpposingCreaturesOfChosenType,
                changes: vec![Change::ModifyStats(-1, -1)],
            }],
        )
        .unwrap();
        defs.insert(
            "Nethergoyf".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::Escape {
                        cost: ManaCost {
                            generic: 2,
                            required: [0, 0, 1, 0, 0, 0],
                            ..Default::default()
                        },
                        minimum_card_types: 4,
                    }]
                    .into(),
                    ..Default::default()
                },
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::GraveyardCardTypes {
                    power_offset: 0,
                    toughness_offset: 1,
                    controller_only: true,
                },
                keywords: Default::default(),
            },
        );
        defs.set_creature_subtypes("Nethergoyf", ["Lhurgoyf".into()])
            .unwrap();
        defs.insert(
            "Mockingbird".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: CreatureAbilities {
                    variable_mana_cost: true,
                    static_abilities: [StaticAbility::MayEnterAsCopyWithinManaSpent {
                        template_type: CardType::Creature,
                        additions: PermanentCopyAdditions {
                            creature_subtypes: ["Bird".into()].into(),
                            keywords: [Keyword::Flying].into(),
                        },
                    }]
                    .into(),
                    ..Default::default()
                },
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: [Keyword::Flying].into(),
            },
        );
        defs.set_creature_subtypes("Mockingbird", ["Bird".into(), "Bard".into()])
            .unwrap();
        for (name, generic, required, power, toughness, keywords) in [
            ("Grizzly Bears", 1, [0, 0, 0, 0, 1, 0], 2, 2, vec![]),
            ("Craw Wurm", 4, [0, 0, 0, 0, 2, 0], 6, 4, vec![]),
            (
                "Anaba Bodyguard",
                3,
                [0, 0, 0, 1, 0, 0],
                2,
                3,
                vec![Keyword::FirstStrike],
            ),
            (
                "Dragon's Eye Sentry",
                0,
                [1, 0, 0, 0, 0, 0],
                1,
                3,
                vec![Keyword::Defender, Keyword::FirstStrike],
            ),
            (
                "Child of Night",
                1,
                [0, 0, 1, 0, 0, 0],
                2,
                1,
                vec![Keyword::Lifelink],
            ),
        ] {
            defs.insert(
                name.into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    abilities: Default::default(),
                    cost: ManaCost {
                        any_color: false,
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        generic,
                        required,
                    },
                    stats: Stats::Fixed { power, toughness },
                    keywords: keywords.into_iter().collect(),
                },
            );
        }
        crate::registration::DefinitionFamily::from_definitions("combat-family", defs)
            .expect("valid family")
    })
}
