//! Graveyard, legendary and land controlled definitions.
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
            "Pashalik Mons".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    generic: 2,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        defs.mark_legendary("Pashalik Mons").unwrap();
        defs.set_creature_subtypes("Pashalik Mons", ["Goblin".into(), "Warrior".into()])
            .unwrap();
        defs.set_death_watchers(
            "Pashalik Mons",
            vec![
                mtg_core::game::DeathWatcher {
                    subject: mtg_core::game::DeathSubject::This,
                    controller: mtg_core::game::EntryController::Any,
                    nontoken: false,
                    subtypes: Default::default(),
                    ability: mtg_core::game::EntryTrigger::Targeted(
                        mtg_core::game::Effect::Damage { amount: 1 },
                    ),
                },
                mtg_core::game::DeathWatcher {
                    subject: mtg_core::game::DeathSubject::Another,
                    controller: mtg_core::game::EntryController::You,
                    nontoken: false,
                    subtypes: ["Goblin".into()].into(),
                    ability: mtg_core::game::EntryTrigger::Targeted(
                        mtg_core::game::Effect::Damage { amount: 1 },
                    ),
                },
            ],
        )
        .unwrap();
        defs.insert(
            "Goblin Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: [mtg_core::game::Color::Red].into(),
                subtypes: ["Goblin".into()].into(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        defs.set_sacrifice_ability(
            "Pashalik Mons",
            mtg_core::game::SacrificeAbility {
                tap: false,
                sacrifice_source: false,
                cost: ManaCost {
                    hybrid: [0; 10],
                    generic: 3,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                subtype: "Goblin".into(),
                instructions: vec![Instruction::CreateTokens {
                    token: "Goblin Token".into(),
                    count: 2,
                }],
            },
        )
        .unwrap();
        defs.insert(
            "Stitcher's Supplier".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: mtg_core::game::CreatureAbilities {
                    enter_triggers: vec![mtg_core::game::EntryTrigger::Instructions(vec![
                        Instruction::Mill { count: 3 },
                    ])],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Stitcher's Supplier", ["Zombie".into()])
            .unwrap();
        defs.set_death_watchers(
            "Stitcher's Supplier",
            vec![mtg_core::game::DeathWatcher {
                subject: mtg_core::game::DeathSubject::This,
                controller: mtg_core::game::EntryController::Any,
                nontoken: false,
                subtypes: Default::default(),
                ability: mtg_core::game::EntryTrigger::Instructions(vec![Instruction::Mill {
                    count: 3,
                }]),
            }],
        )
        .unwrap();
        let manipulator = "Dark Matter Manipulator";
        defs.insert(
            manipulator.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::Mill {
                        count: 3,
                    }])],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(manipulator, ["Human".into(), "Warlock".into()])
            .unwrap();
        defs.set_continuous_effects(
            manipulator,
            vec![StaticEffect {
                selection: Selection::Source,
                changes: vec![Change::ModifyStatsPerControllerGraveyard {
                    cards: std::num::NonZeroU16::new(7).unwrap(),
                    power: 2,
                    toughness: 0,
                }],
            }],
        )
        .unwrap();
        defs.insert(
            "Karakas".into(),
            Definition::ActivatedLand {
                mana: Mana::White,
                cost: mtg_core::game::LandActivationCost::Tap,
                effect: mtg_core::game::Effect::ReturnLegendaryCreature,
            },
        );
        defs.mark_legendary("Karakas")
            .expect("Karakas is a permanent");
        for (name, mana) in [
            ("Vault of Whispers", Mana::Black),
            ("Seat of the Synod", Mana::Blue),
            ("Great Furnace", Mana::Red),
        ] {
            defs.insert(
                name.into(),
                Definition::ArtifactLand {
                    ability: ManaAbility {
                        choices: vec![mana],
                        amount: 1,
                        cost: ManaActivationCost::Tap,
                        damage_controller: 0,
                    },
                },
            );
        }
        defs.insert(
            "Mistrise Village".into(),
            Definition::UtilityLand {
                mana: Mana::Blue,
                untapped_with: Some([BasicLandType::Mountain, BasicLandType::Forest].into()),
                tap_ability: TapAbility {
                    cost: ManaCost {
                        required: [0, 1, 0, 0, 0, 0],
                        ..Default::default()
                    },
                    instructions: vec![Instruction::NextSpellCantBeCounteredThisTurn],
                },
            },
        );
        let bog = "Bojuka Bog";
        defs.insert(
            bog.into(),
            Definition::TappedManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Black],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
        defs.set_battlefield_watchers(
            bog,
            BattlefieldWatchers {
                own_entry: vec![EntryTrigger::Targeted(Effect::ExileTargetGraveyard)],
                ..Default::default()
            },
        )
        .expect("valid graveyard exile entry trigger");
        let otawara = "Otawara, Soaring City";
        defs.insert(
            otawara.into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Blue],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
        defs.mark_legendary(otawara)
            .expect("Otawara is a permanent");
        defs.set_channel_ability(
            otawara,
            ChannelAbility {
                cost: ManaCost {
                    generic: 3,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                legendary_creature_discount: true,
                effect: ChannelEffect::Targeted(Effect::ReturnPermanentWithTypes {
                    types: [
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                    ]
                    .into(),
                }),
            },
        )
        .expect("valid Channel ability");
        let boseiju = "Boseiju, Who Endures";
        defs.insert(
            boseiju.into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Green],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
        defs.mark_legendary(boseiju)
            .expect("Boseiju is a permanent");
        defs.set_channel_ability(
            boseiju,
            ChannelAbility {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                legendary_creature_discount: true,
                effect: ChannelEffect::Targeted(Effect::DestroyOpponentPermanentThenMaySearchLand),
            },
        )
        .expect("valid Channel ability");
        defs.insert(
            "Tormod's Crypt".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost::default(),
                ability: Some(ArtifactAbility::ExileTargetGraveyard),
            },
        );
        let spellbomb = "Nihil Spellbomb";
        defs.insert(
            spellbomb.into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
                ability: Some(ArtifactAbility::ExileTargetGraveyard),
            },
        );
        defs.set_death_watchers(
            spellbomb,
            vec![DeathWatcher {
                subject: DeathSubject::ThisPermanent,
                controller: EntryController::Any,
                nontoken: false,
                subtypes: Default::default(),
                ability: EntryTrigger::Instructions(vec![Instruction::MayPayMana {
                    cost: ManaCost {
                        required: [0, 0, 1, 0, 0, 0],
                        ..Default::default()
                    },
                    if_paid: vec![Instruction::Draw { count: 1 }],
                }]),
            }],
        )
        .expect("valid Spellbomb graveyard trigger");
        defs.insert(
            "Ghost Vacuum".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
                ability: Some(ArtifactAbility::LinkedExile {
                    return_cost: ManaCost {
                        generic: 6,
                        ..Default::default()
                    },
                    add_subtype: "Spirit".into(),
                    base_stats: [1, 1],
                    counter: mtg_core::CounterKind::Flying,
                }),
            },
        );
        defs.insert(
            "Unlicensed Hearse".into(),
            Definition::Vehicle {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                stats: Stats::ExiledWithSource,
                crew: 2,
                ability: Some(ArtifactAbility::ExileLinkedGraveyardCards { maximum: 2 }),
            },
        );
        defs.insert(
            "Silent Gravestone".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::CardsInGraveyardsCantBeTargeted].into(),
                ability: Some(ArtifactAbility::Tap(TapAbility {
                    cost: ManaCost {
                        generic: 4,
                        ..Default::default()
                    },
                    instructions: vec![
                        Instruction::ExileSourceAndAllGraveyards,
                        Instruction::Draw { count: 1 },
                    ],
                })),
            },
        );
        // Graveyard replacement sources; complete card qualification remains separate.
        for (name, cost, player, include_tokens, enter_triggers) in [
            (
                "Rest in Peace",
                ManaCost {
                    hybrid: [0; 10],
                    required: [1, 0, 0, 0, 0, 0],
                    generic: 1,
                    phyrexian: [0; 5],
                    any_color: false,
                },
                mtg_core::game::ReplacementPlayer::Any,
                true,
                vec![mtg_core::game::TriggeredAbility {
                    instructions: vec![Instruction::ExileAllGraveyards],
                }],
            ),
            (
                "Leyline of the Void",
                ManaCost {
                    hybrid: [0; 10],
                    required: [0, 0, 2, 0, 0, 0],
                    generic: 2,
                    phyrexian: [0; 5],
                    any_color: false,
                },
                mtg_core::game::ReplacementPlayer::Opponent,
                false,
                vec![],
            ),
        ] {
            defs.insert(
                name.into(),
                Definition::Enchantment {
                    static_abilities: Default::default(),
                    cost,
                    enter_triggers,
                    cast_triggers: vec![],
                },
            );
            defs.set_graveyard_replacements(
                name,
                vec![mtg_core::game::GraveyardReplacement {
                    counter: None,
                    player,
                    include_tokens,
                }],
            )
            .unwrap();
        }

        defs.mark_opening_battlefield("Leyline of the Void")
            .unwrap();

        // Vanilla legendary creature from the original XMage LegendRuleTest.
        // Included as a reference fixture, not as an addition to the selected corpus.
        defs.insert(
            "Isamaru, Hound of Konda".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [1, 0, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        defs.mark_legendary("Isamaru, Hound of Konda")
            .expect("Isamaru is a permanent");

        defs.insert(
            "Wastes".into(),
            Definition::BasicLand {
                mana: Mana::Colorless,
            },
        );
        for (name, mana) in [
            ("Snow-Covered Island", Mana::Blue),
            ("Snow-Covered Mountain", Mana::Red),
            ("Snow-Covered Swamp", Mana::Black),
            ("Snow-Covered Plains", Mana::White),
            ("Snow-Covered Forest", Mana::Green),
            ("Snow-Covered Wastes", Mana::Colorless),
        ] {
            defs.insert(name.into(), Definition::BasicLand { mana });
            defs.mark_snow(name).expect("registered Snow basic");
        }

        use mtg_core::game::BasicLandType::*;
        let arbor = "Dryad Arbor";
        defs.insert(
            arbor.into(),
            Definition::CreatureLand {
                types: [Forest].into(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
            },
        );
        defs.set_creature_subtypes(arbor, ["Dryad".into()])
            .expect("Dryad Arbor is a creature land");
        defs.set_color_indicator(arbor, [Color::Green].into())
            .expect("Dryad Arbor has a green color indicator");

        for (name, types) in [
            ("Tundra", [Plains, Island]),
            ("Underground Sea", [Island, Swamp]),
            ("Badlands", [Swamp, Mountain]),
            ("Taiga", [Mountain, Forest]),
            ("Savannah", [Forest, Plains]),
            ("Scrubland", [Plains, Swamp]),
            ("Volcanic Island", [Island, Mountain]),
            ("Bayou", [Swamp, Forest]),
            ("Plateau", [Mountain, Plains]),
            ("Tropical Island", [Forest, Island]),
        ] {
            defs.insert(
                name.into(),
                Definition::TypedLand {
                    types: types.into(),
                    life_for_untapped: None,
                },
            );
        }
        for (name, types) in [
            ("Steam Vents", [Island, Mountain]),
            ("Watery Grave", [Island, Swamp]),
            ("Breeding Pool", [Forest, Island]),
            ("Blood Crypt", [Swamp, Mountain]),
            ("Sacred Foundry", [Mountain, Plains]),
            ("Godless Shrine", [Plains, Swamp]),
            ("Hallowed Fountain", [Plains, Island]),
        ] {
            defs.insert(
                name.into(),
                Definition::TypedLand {
                    types: types.into(),
                    life_for_untapped: Some(2),
                },
            );
        }

        for (name, types) in [
            ("Meticulous Archive", [Plains, Island]),
            ("Undercity Sewers", [Island, Swamp]),
            ("Raucous Theater", [Swamp, Mountain]),
            ("Commercial District", [Mountain, Forest]),
            ("Lush Portico", [Forest, Plains]),
            ("Shadowy Backstreet", [Plains, Swamp]),
            ("Thundering Falls", [Island, Mountain]),
            ("Underground Mortuary", [Swamp, Forest]),
            ("Elegant Parlor", [Mountain, Plains]),
            ("Hedge Maze", [Forest, Island]),
        ] {
            defs.insert(
                name.into(),
                Definition::TriggeredLand {
                    types: types.into(),
                    enters_tapped: true,
                    enter_triggers: vec![mtg_core::game::TriggeredAbility {
                        instructions: vec![Instruction::Look {
                            count: 1,
                            choice: LookChoice::Surveil,
                        }],
                    }],
                    enters_tapped_unless: None,
                    untapped_triggers: vec![],
                },
            );
        }
        let thicket = "Tranquil Thicket";
        defs.insert(
            thicket.into(),
            Definition::TappedManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Green],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
        for (name, types) in [
            ("Xander's Lounge", [Island, Swamp, Mountain].into()),
            ("Zagoth Triome", [Swamp, Forest, Island].into()),
            ("Sheltered Thicket", [Mountain, Forest].into()),
        ] {
            defs.insert(
                name.into(),
                Definition::TriggeredLand {
                    types,
                    enters_tapped: true,
                    enter_triggers: vec![],
                    enters_tapped_unless: None,
                    untapped_triggers: vec![],
                },
            );
        }
        for (name, cost) in [
            (
                thicket,
                ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
            ),
            (
                "Sheltered Thicket",
                ManaCost {
                    generic: 2,
                    ..Default::default()
                },
            ),
            (
                "Xander's Lounge",
                ManaCost {
                    generic: 3,
                    ..Default::default()
                },
            ),
            (
                "Zagoth Triome",
                ManaCost {
                    generic: 3,
                    ..Default::default()
                },
            ),
        ] {
            defs.set_channel_ability(
                name,
                ChannelAbility {
                    cost,
                    legendary_creature_discount: false,
                    effect: ChannelEffect::Untargeted(vec![Instruction::Draw { count: 1 }]),
                },
            )
            .expect("registered cycling land");
        }
        defs.insert(
            "Mystic Sanctuary".into(),
            Definition::TriggeredLand {
                types: [Island].into(),
                enters_tapped: false,
                enter_triggers: vec![],
                enters_tapped_unless: Some(LandTypeCount {
                    types: [Island].into(),
                    minimum: 3,
                }),
                untapped_triggers: vec![EntryTrigger::Targeted(
                    Effect::MayPutOwnGraveyardSpellOnLibraryTop,
                )],
            },
        );

        defs.insert("Prismatic Vista".into(), Definition::BasicFetchLand);
        for (name, types) in [
            ("Flooded Strand", [Plains, Island]),
            ("Polluted Delta", [Island, Swamp]),
            ("Bloodstained Mire", [Swamp, Mountain]),
            ("Wooded Foothills", [Mountain, Forest]),
            ("Windswept Heath", [Forest, Plains]),
            ("Marsh Flats", [Plains, Swamp]),
            ("Scalding Tarn", [Island, Mountain]),
            ("Verdant Catacombs", [Swamp, Forest]),
            ("Arid Mesa", [Mountain, Plains]),
            ("Misty Rainforest", [Forest, Island]),
        ] {
            defs.insert(
                name.into(),
                Definition::FetchLand {
                    types: types.into(),
                },
            );
        }
        crate::registration::DefinitionFamily::from_definitions("graveyard-lands", defs)
            .expect("valid family")
    })
}
