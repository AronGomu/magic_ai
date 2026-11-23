//! Controlled interaction family definitions; qualification remains separate.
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
        let snapcaster = "Snapcaster Mage";
        defs.insert(
            snapcaster.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 1,
                },
                keywords: [Keyword::Flash].into(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Targeted(Effect::GrantManaFlashback)],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(snapcaster, ["Human".into(), "Wizard".into()])
            .expect("Snapcaster Mage is a creature");
        defs.insert(
            "Fury".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 3,
                    required: [0, 0, 0, 2, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                keywords: [Keyword::DoubleStrike].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::EvokeExileColor(Color::Red)].into(),
                    enter_triggers: vec![EntryTrigger::Targeted(
                        Effect::DivideDamageAmongCreaturesAndPlaneswalkers { amount: 4 },
                    )],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Fury", ["Elemental".into(), "Incarnation".into()])
            .unwrap();
        defs.insert(
            "Fireblast".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    generic: 4,
                    required: [0, 0, 0, 2, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 4 },
                alternative: AlternativeCost::SacrificeLands {
                    land_type: BasicLandType::Mountain,
                    count: 2,
                },
            },
        );
        defs.insert(
            "Lava Dart".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 1 },
                alternative: AlternativeCost::FlashbackSacrificeLand {
                    land_type: BasicLandType::Mountain,
                },
            },
        );
        defs.insert(
            "Cabal Therapy".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::NameNonlandAndDiscard,
            },
        );
        defs.set_flashback_sacrifice("Cabal Therapy")
            .expect("targeted sorcery supports flashback");
        defs.insert(
            "Duress".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::RevealOpponentHandDiscardNoncreatureNonland,
            },
        );
        let fish = "Fish Token";
        defs.insert(
            fish.into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: [Color::Blue].into(),
                subtypes: ["Fish".into()].into(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        defs.insert(
            "Into the Flood Maw".into(),
            Definition::GiftBounceSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                tapped_token: fish.into(),
            },
        );
        defs.insert(
            "Spell Pierce".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::CounterNoncreatureUnlessPay { amount: 2 },
            },
        );
        defs.insert(
            "Flusterstorm".into(),
            Definition::TargetedStormSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::CounterInstantOrSorceryUnlessPay { amount: 1 },
            },
        );
        defs.insert(
            "Damping Sphere".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [
                    StaticAbility::ReplaceMultipleLandManaWithColorless,
                    StaticAbility::ModifySpellCost {
                        player: SpellCostPlayer::Any,
                        change: GenericCostChange::IncreasePerPriorSpell(1),
                    },
                ]
                .into(),
                ability: None,
            },
        );
        let narset = "Narset, Parter of Veils";
        defs.insert(
            narset.into(),
            Definition::Planeswalker {
                subtype: Some("Narset".into()),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 2, 0, 0, 0, 0],
                    ..Default::default()
                },
                loyalty: 5,
                static_abilities: [StaticAbility::LimitDrawsPerTurn {
                    player: DrawPlayer::Opponent,
                    max: 1,
                }]
                .into(),
            },
        );
        defs.mark_legendary(narset).unwrap();
        defs.set_loyalty_abilities(
            narset,
            vec![LoyaltyAbility {
                variable: None,
                delta: -2,
                effect: None,
                instructions: vec![Instruction::Look {
                    count: 4,
                    choice: LookChoice::RevealAndKeepOne {
                        required_any_type: Default::default(),
                        excluded_types: [CardType::Land, CardType::Creature].into(),
                    },
                }],
            }],
        )
        .unwrap();
        defs.insert(
            "Counterbalance".into(),
            Definition::Enchantment {
                cost: ManaCost {
                    required: [0, 2, 0, 0, 0, 0],
                    ..Default::default()
                },
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![CastTrigger {
                    filter: CastFilter::OpponentSpell,
                    ability: CastAbility::MayRevealTopToCounterSpell,
                }],
            },
        );
        defs.insert(
            "Blood Moon".into(),
            Definition::Enchantment {
                cost: ManaCost {
                    generic: 2,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_continuous_effects(
            "Blood Moon",
            vec![StaticEffect {
                selection: Selection::NonbasicLands,
                changes: vec![Change::SetBasicLandTypes([BasicLandType::Mountain].into())],
            }],
        )
        .expect("valid nonbasic land subtype effect");
        let agent = "Opposition Agent";
        defs.insert(
            agent.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 2,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [
                        StaticAbility::Flash,
                        StaticAbility::ExileCardsFoundInOpponentsLibrarySearches,
                    ]
                    .into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(agent, ["Human".into(), "Rogue".into()])
            .unwrap();
        let dress_down = "Dress Down";
        defs.insert(
            dress_down.into(),
            Definition::Enchantment {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                static_abilities: [StaticAbility::Flash].into(),
                enter_triggers: vec![TriggeredAbility {
                    instructions: vec![Instruction::Draw { count: 1 }],
                }],
                cast_triggers: vec![],
            },
        );
        defs.set_continuous_effects(
            dress_down,
            vec![StaticEffect {
                selection: Selection::Matching {
                    zone: mtg_core::Zone::Battlefield,
                    card_type: Some(CardType::Creature),
                    color: None,
                    controller: None,
                },
                changes: vec![Change::RemoveAbilities],
            }],
        )
        .expect("valid creature ability-removal effect");
        defs.set_phase_watchers(
            dress_down,
            vec![PhaseWatcher {
                event: PhaseEvent::EachEndStep,
                ability: PhaseAbility::Instructions(vec![Instruction::SacrificeSource]),
            }],
        )
        .expect("valid end-step trigger");
        let dread = "Dread of Night";
        defs.insert(
            dread.into(),
            Definition::Enchantment {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_continuous_effects(
            dread,
            vec![StaticEffect {
                selection: Selection::CreaturesOfAnyColor([Color::White].into()),
                changes: vec![Change::ModifyStats(-1, -1)],
            }],
        )
        .expect("valid white creature stat modifier");
        let harbinger = "Harbinger of the Seas";
        defs.insert(
            harbinger.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 2, 0, 0, 0, 0],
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
        defs.set_creature_subtypes(harbinger, ["Merfolk".into(), "Wizard".into()])
            .expect("valid creature subtypes");
        defs.set_continuous_effects(
            harbinger,
            vec![StaticEffect {
                selection: Selection::NonbasicLands,
                changes: vec![Change::SetBasicLandTypes([BasicLandType::Island].into())],
            }],
        )
        .expect("valid nonbasic land subtype effect");
        let ward = WardCost::Life(2);
        let squelcher = "Hexing Squelcher";
        defs.insert(
            squelcher.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [
                        StaticAbility::ThisSpellCantBeCountered,
                        StaticAbility::SpellsYouControlCantBeCountered,
                    ]
                    .into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(squelcher, ["Goblin".into(), "Sorcerer".into()])
            .expect("valid creature subtypes");
        defs.set_targeting_restrictions(squelcher, vec![TargetingRestriction::WardWithCost(ward)])
            .expect("valid creature ward");
        defs.set_continuous_effects(
            squelcher,
            vec![StaticEffect {
                selection: Selection::OtherCreaturesYouControl,
                changes: vec![Change::GrantWard(ward)],
            }],
        )
        .expect("valid ward grant");
        let trawler = "Boggart Trawler";
        defs.insert(
            trawler.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 2,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Targeted(Effect::ExileTargetGraveyard)],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(trawler, ["Goblin".into()])
            .expect("registered creature");
        defs.insert(
            "Boggart Bog".into(),
            Definition::ModalLandFace {
                front_face: trawler.into(),
                mana: Mana::Black,
                life_for_untapped: 3,
            },
        );
        let witch = "Witch Enchanter";
        defs.insert(
            witch.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 3,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Targeted(
                        Effect::DestroyOpponentArtifactOrEnchantment,
                    )],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(witch, ["Human".into(), "Warlock".into()])
            .expect("registered creature");
        defs.insert(
            "Witch-Blessed Meadow".into(),
            Definition::ModalLandFace {
                front_face: witch.into(),
                mana: Mana::White,
                life_for_untapped: 3,
            },
        );
        defs.insert(
            "Sink into Stupor".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 2, 0, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::ReturnOpponentSpellOrNonlandPermanent,
            },
        );
        defs.insert(
            "Soporific Springs".into(),
            Definition::ModalLandFace {
                front_face: "Sink into Stupor".into(),
                mana: Mana::Blue,
                life_for_untapped: 3,
            },
        );
        defs.insert(
            "Chain Lightning".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::DamageThen {
                    amount: 3,
                    instructions: vec![Instruction::TargetMayPayToCopySpell {
                        cost: ManaCost {
                            required: [0, 0, 0, 2, 0, 0],
                            ..Default::default()
                        },
                    }],
                },
            },
        );
        defs.insert(
            "Unable to Scream".into(),
            Definition::Aura {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                enchant: Enchant::Permanent(CardType::Creature),
            },
        );
        // The face-up prohibition needs CR 708 state and a turn-face-up event.
        defs.set_continuous_effects(
            "Unable to Scream",
            vec![StaticEffect {
                selection: Selection::AttachedPermanent,
                changes: vec![
                    Change::AddTypesAndSubtypes {
                        types: [CardType::Artifact, CardType::Creature].into(),
                        subtypes: ["Toy".into()].into(),
                    },
                    Change::RemoveAbilities,
                    Change::BaseStats(0, 2),
                ],
            }],
        )
        .expect("valid Aura layer effect");
        defs.insert(
            "Grafdigger's Cage".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [
                    StaticAbility::CreatureCardsCantEnterFromGraveyardsOrLibraries,
                    StaticAbility::CantCastFromGraveyardsOrLibraries,
                ]
                .into(),
                ability: None,
            },
        );
        let thalia = "Thalia, Guardian of Thraben";
        defs.insert(
            thalia.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 1,
                },
                keywords: [Keyword::FirstStrike].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::IncreaseNoncreatureSpellCost(1)].into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes(thalia, ["Human".into(), "Soldier".into()])
            .unwrap();
        defs.mark_legendary(thalia).unwrap();

        for (name, ability) in [
            (
                "Defense Grid",
                StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Nonactive,
                    change: GenericCostChange::Increase(3),
                },
            ),
            (
                "Sphere of Resistance",
                StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Any,
                    change: GenericCostChange::Increase(1),
                },
            ),
            (
                "Thorn of Amethyst",
                StaticAbility::IncreaseNoncreatureSpellCost(1),
            ),
        ] {
            defs.insert(
                name.into(),
                Definition::Artifact {
                    cost: ManaCost {
                        generic: 2,
                        ..Default::default()
                    },
                    mana_ability: None,
                    enter_triggers: vec![],
                    static_abilities: [ability].into(),
                    ability: None,
                },
            );
        }
        for (name, required, ability) in [
            (
                "Choke",
                [0, 0, 0, 0, 1, 0],
                StaticAbility::SkipUntapForLandSubtype(BasicLandType::Island),
            ),
            (
                "Back to Basics",
                [0, 1, 0, 0, 0, 0],
                StaticAbility::SkipUntapForNonbasicLands,
            ),
        ] {
            defs.insert(
                name.into(),
                Definition::Enchantment {
                    cost: ManaCost {
                        generic: 2,
                        required,
                        ..Default::default()
                    },
                    static_abilities: [ability].into(),
                    enter_triggers: vec![],
                    cast_triggers: vec![],
                },
            );
        }
        defs.insert(
            "Stony Silence".into(),
            Definition::Enchantment {
                cost: ManaCost {
                    generic: 1,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                static_abilities: [StaticAbility::CantActivateArtifactAbilities].into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.insert(
            "Collector Ouphe".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::CantActivateArtifactAbilities].into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Collector Ouphe", ["Ouphe".into()])
            .expect("registered creature");
        for (name, cast, untap) in [("Basalt Monolith", 3, 3), ("Grim Monolith", 2, 4)] {
            defs.insert(
                name.into(),
                Definition::Artifact {
                    cost: ManaCost {
                        generic: cast,
                        ..Default::default()
                    },
                    mana_ability: Some(ManaAbility {
                        choices: vec![Mana::Colorless],
                        amount: 3,
                        cost: ManaActivationCost::Tap,
                        damage_controller: 0,
                    }),
                    enter_triggers: vec![],
                    static_abilities: [StaticAbility::SkipOwnUntap].into(),
                    ability: Some(ArtifactAbility::Pay(TapAbility {
                        cost: ManaCost {
                            generic: untap,
                            ..Default::default()
                        },
                        instructions: vec![Instruction::UntapSource],
                    })),
                },
            );
        }
        defs.insert(
            "Null Rod".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::CantActivateArtifactAbilities].into(),
                ability: None,
            },
        );
        defs.insert(
            "Cursed Totem".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::CantActivateCreatureAbilities].into(),
                ability: None,
            },
        );
        defs.insert(
            "Pithing Needle".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::NamedCardRules {
                    spell_tax: 0,
                    disable_nonmana: true,
                }]
                .into(),
                ability: None,
            },
        );
        defs.insert(
            "Brotherhood's End".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [0, 0, 0, 2, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                modes: vec![
                    Effect::DamageEachCreatureAndPlaneswalker { amount: 3 },
                    Effect::DestroyArtifactsWithManaValueAtMost { maximum: 3 },
                ],
            },
        );
        defs.insert(
            "Meltdown".into(),
            Definition::VariableSpell {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::DestroyArtifactsWithManaValueAtMostX],
            },
        );
        defs.insert(
            "Fire Magic".into(),
            Definition::TieredSpell {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                modes: [("Fire", 0, 1), ("Fira", 2, 2), ("Firaga", 5, 3)]
                    .into_iter()
                    .map(|(name, additional_generic, amount)| TieredMode {
                        name: name.into(),
                        additional_generic,
                        instructions: vec![Instruction::DamageEachCreature { amount }],
                    })
                    .collect(),
            },
        );
        defs.insert(
            "Pyroclasm".into(),
            Definition::Spell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::DamageEachCreature { amount: 2 }],
            },
        );
        defs.insert(
            "Time Walk".into(),
            Definition::Spell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::ScheduleControllerTurn {
                    effect: TurnEffect::Extra,
                }],
            },
        );
        defs.insert(
            "Meditate".into(),
            Definition::Spell {
                cost: ManaCost {
                    generic: 2,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::Draw { count: 4 },
                    Instruction::ScheduleControllerTurn {
                        effect: TurnEffect::SkipNext,
                    },
                ],
            },
        );
        defs.insert(
            "Notion Thief".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 2,
                    required: [0, 1, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 1,
                },
                keywords: [Keyword::Flash].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::ReplaceDraw {
                        player: DrawPlayer::Opponent,
                        replacement: DrawReplacement::DrawForController {
                            except_first_in_own_draw_step: true,
                        },
                    }]
                    .into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Notion Thief", ["Human".into(), "Rogue".into()])
            .expect("Notion Thief is a creature");
        defs.insert(
            "Obstinate Familiar".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::MayReplaceDraw {
                        player: DrawPlayer::You,
                        replacement: DrawReplacement::Skip,
                    }]
                    .into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Obstinate Familiar", ["Lizard".into()])
            .expect("Obstinate Familiar is a creature");
        defs.insert(
            "Spirit of the Labyrinth".into(),
            Definition::Creature {
                additional_types: [CardType::Enchantment].into(),
                cost: ManaCost {
                    generic: 1,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::LimitDrawsPerTurn {
                        player: DrawPlayer::Any,
                        max: 1,
                    }]
                    .into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Spirit of the Labyrinth", ["Spirit".into()])
            .expect("Spirit of the Labyrinth is a creature");
        defs.insert(
            "Eon Hub".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 5,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::SkipUpkeeps].into(),
                ability: None,
            },
        );
        let sphere = "Sphere of Annihilation";
        defs.insert(
            sphere.into(),
            Definition::VariableArtifact {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                static_abilities: [StaticAbility::EnterWithCountersEqualToX(
                    mtg_core::CounterKind::Void,
                )]
                .into(),
            },
        );
        defs.set_phase_watchers(
            sphere,
            vec![PhaseWatcher {
                event: PhaseEvent::Upkeep,
                ability: PhaseAbility::Instructions(vec![
                    Instruction::ExileSourceAndCreatureOrPlaneswalkerObjectsUpToCounters(
                        mtg_core::CounterKind::Void,
                    ),
                ]),
            }],
        )
        .expect("valid upkeep trigger");
        let ratchet_bomb = "Ratchet Bomb";
        defs.insert(
            ratchet_bomb.into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                ability: Some(ArtifactAbility::Tap(TapAbility {
                    cost: ManaCost::default(),
                    instructions: vec![Instruction::PutCountersOnSource {
                        kind: mtg_core::CounterKind::Charge,
                        amount: 1,
                    }],
                })),
            },
        );
        defs.set_sacrifice_ability(
            ratchet_bomb,
            SacrificeAbility {
                tap: true,
                sacrifice_source: true,
                cost: ManaCost::default(),
                subtype: String::new(),
                instructions: vec![
                    Instruction::DestroyNonlandsWithManaValueEqualToSourceCounters {
                        counter: mtg_core::CounterKind::Charge,
                        last_known: None,
                    },
                ],
            },
        )
        .expect("valid tap and self-sacrifice ability");
        defs.insert(
            "Powder Keg".into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                ability: None,
            },
        );
        defs.set_phase_watchers(
            "Powder Keg",
            vec![PhaseWatcher {
                event: PhaseEvent::Upkeep,
                ability: PhaseAbility::Instructions(vec![Instruction::MayPutCountersOnSource {
                    kind: mtg_core::CounterKind::Fuse,
                    amount: 1,
                }]),
            }],
        )
        .expect("valid upkeep trigger");
        defs.set_sacrifice_ability(
            "Powder Keg",
            SacrificeAbility {
                tap: true,
                sacrifice_source: true,
                cost: ManaCost::default(),
                subtype: String::new(),
                instructions: vec![
                    Instruction::DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters {
                        counter: mtg_core::CounterKind::Fuse,
                        last_known: None,
                    },
                ],
            },
        )
        .expect("valid tap and self-sacrifice ability");
        defs.insert(
            "Invoke the Winds".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 4, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::GainControlOfPermanent {
                    types: [CardType::Artifact, CardType::Creature].into(),
                    untap: true,
                },
            },
        );
        defs.insert(
            "Reanimate".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::ReanimateCreatureAndLoseLife,
            },
        );
        defs.insert(
            "Unearth".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::ReturnOwnGraveyardCreatureToBattlefield {
                    maximum_mana_value: 3,
                },
            },
        );
        defs.set_channel_ability(
            "Unearth",
            ChannelAbility {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                legendary_creature_discount: false,
                effect: ChannelEffect::Untargeted(vec![Instruction::Draw { count: 1 }]),
            },
        )
        .expect("registered cycling sorcery");
        defs.insert(
            "Price of Freedom".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                modes: vec![
                    Effect::DestroyOpponentArtifactOrLandThenMaySearchBasicLandTappedAndDraw,
                ],
            },
        );
        defs.insert(
            "Abrupt Decay".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 1, 0],
                    ..Default::default()
                },
                effect: Effect::DestroyNonlandPermanentWithManaValueAtMost { maximum: 3 },
            },
        );
        defs.mark_spell_uncounterable("Abrupt Decay")
            .expect("registered instant");
        for (name, required, effect) in [
            (
                "Erode",
                [1, 0, 0, 0, 0, 0],
                Effect::DestroyCreatureOrPlaneswalkerThenMaySearchBasicLandTapped,
            ),
            (
                "Assassin's Trophy",
                [0, 0, 1, 0, 1, 0],
                Effect::DestroyOpponentPermanentThenMaySearchBasicLand,
            ),
        ] {
            defs.insert(
                name.into(),
                Definition::Instant {
                    cost: ManaCost {
                        required,
                        ..Default::default()
                    },
                    effect,
                },
            );
        }
        defs.insert(
            "Path to Exile".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::ExileCreatureThenMaySearchBasicLand,
            },
        );
        defs.insert(
            "Celestial Purge".into(),
            Definition::Instant {
                cost: ManaCost {
                    generic: 1,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::ExilePermanentOfAnyColor {
                    colors: [Color::Black, Color::Red].into(),
                },
            },
        );
        defs.insert(
            "Exorcise".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::ExileArtifactEnchantmentOrLargeCreature { minimum_power: 4 },
            },
        );
        defs.insert(
            "Nature's Claim".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                effect: Effect::DestroyArtifactOrEnchantmentAndGrantLife { amount: 4 },
            },
        );
        defs.insert(
            "Disenchant".into(),
            Definition::Instant {
                cost: ManaCost {
                    generic: 1,
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::DestroyArtifactOrEnchantment,
            },
        );
        defs.insert(
            "Torpor Orb".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic: 2,
                    any_color: false,
                },
                static_abilities: [mtg_core::game::StaticAbility::SuppressCreatureEntryTriggers]
                    .into(),
                ability: None,
            },
        );
        defs.insert(
            "Gilded Drake".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                keywords: [Keyword::Flying].into(),
                abilities: mtg_core::game::CreatureAbilities {
                    enter_triggers: vec![mtg_core::game::EntryTrigger::Targeted(
                        mtg_core::game::Effect::ExchangeControlOrSacrificeSource,
                    )],
                    ..Default::default()
                },
            },
        );
        defs.insert(
            "Hooting Mandrills".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 5,
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 4,
                    toughness: 4,
                },
                keywords: [Keyword::Trample].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::Delve].into(),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Hooting Mandrills", ["Ape".into()])
            .expect("Hooting Mandrills is a creature");
        defs.insert(
            "Murktide Regent".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 5,
                    required: [0, 2, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                keywords: [Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    static_abilities: [
                        StaticAbility::Delve,
                        StaticAbility::EnterWithCountersForDelvedSpells,
                    ]
                    .into(),
                    your_graveyard_spell_departure: Some(TriggeredAbility {
                        instructions: vec![Instruction::PutCountersOnSource {
                            kind: mtg_core::CounterKind::PlusOnePlusOne,
                            amount: 1,
                        }],
                    }),
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Murktide Regent", ["Dragon".into()])
            .unwrap();
        let hogaak = "Hogaak, Arisen Necropolis";
        let mut cost = ManaCost {
            generic: 5,
            ..Default::default()
        };
        cost.hybrid[8] = 2; // B/G
        defs.insert(
            "Hogaak, Arisen Necropolis".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost,
                stats: Stats::Fixed {
                    power: 8,
                    toughness: 8,
                },
                keywords: [Keyword::Trample].into(),
                abilities: CreatureAbilities {
                    static_abilities: [
                        StaticAbility::CantSpendManaToCast,
                        StaticAbility::Convoke,
                        StaticAbility::Delve,
                        StaticAbility::CastFromOwnGraveyard,
                    ]
                    .into(),
                    ..Default::default()
                },
            },
        );
        defs.mark_legendary(hogaak).unwrap();
        defs.set_creature_subtypes(hogaak, ["Avatar".into()])
            .unwrap();
        defs.insert(
            "Volatile Stormdrake".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 2,
                },
                keywords: [Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Targeted(
                        Effect::ExchangeControlForEnergy { amount: 4 },
                    )],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Volatile Stormdrake", ["Drake".into()])
            .unwrap();
        defs.set_targeting_restrictions(
            "Volatile Stormdrake",
            vec![TargetingRestriction::HexproofFromAbilities],
        )
        .unwrap();
        defs.insert(
            "Doorkeeper Thrull".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [1, 0, 0, 0, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: [Keyword::Flash, Keyword::Flying].into(),
                abilities: mtg_core::game::CreatureAbilities {
                    static_abilities: [
                        mtg_core::game::StaticAbility::SuppressArtifactAndCreatureEntryTriggers,
                    ]
                    .into(),
                    ..Default::default()
                },
            },
        );
        let karn = "Karn, Argent Defender";
        defs.insert(
            karn.into(),
            Definition::Creature {
                additional_types: [CardType::Artifact].into(),
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 3,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::SuppressArtifactAndCreatureEntryTriggers]
                        .into(),
                    ..Default::default()
                },
            },
        );
        defs.mark_legendary(karn).unwrap();
        defs.set_creature_subtypes(karn, ["Golem".into()]).unwrap();
        defs.insert(
            "Disruptor Flute".into(),
            Definition::Artifact {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic: 2,
                    any_color: false,
                },
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: [
                    mtg_core::game::StaticAbility::Flash,
                    mtg_core::game::StaticAbility::NamedCardRules {
                        spell_tax: 3,
                        disable_nonmana: true,
                    },
                ]
                .into(),
            },
        );
        defs.insert(
            "Surgical Extraction".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: mtg_core::game::Effect::SearchGraveyardCardName,
            },
        );
        let bowmasters_trigger =
            mtg_core::game::EntryTrigger::Targeted(mtg_core::game::Effect::DamageThen {
                amount: 1,
                instructions: vec![Instruction::Amass {
                    subtype: "Orc".into(),
                    amount: 1,
                    token: "Orc Army Token".into(),
                }],
            });
        defs.insert(
            "Orcish Bowmasters".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: [Keyword::Flash].into(),
                abilities: mtg_core::game::CreatureAbilities {
                    enter_triggers: vec![bowmasters_trigger.clone()],
                    draw_watchers: vec![mtg_core::game::DrawWatcher {
                        player: mtg_core::game::DrawPlayer::Opponent,
                        except_first_in_own_draw_step: true,
                        draw_number: None,
                        ability: bowmasters_trigger,
                    }],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Orcish Bowmasters", ["Orc".into(), "Archer".into()])
            .expect("Bowmasters is a creature");
        defs.insert(
            "Orc Army Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 0,
                    toughness: 0,
                },
                colors: [mtg_core::game::Color::Black].into(),
                subtypes: ["Orc".into(), "Army".into()].into(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        // Reference fixture: create a Zombie Army through legal play before amassing
        // Orcs. Pinned Oracle metadata and rationale are in bowmasters-boundary-fixture-cards.json.
        defs.insert(
            "Lazotep Reaver".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: mtg_core::game::CreatureAbilities {
                    enter_triggers: vec![mtg_core::game::EntryTrigger::Instructions(vec![
                        Instruction::Amass {
                            subtype: "Zombie".into(),
                            amount: 1,
                            token: "Zombie Army Token".into(),
                        },
                    ])],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Lazotep Reaver", ["Zombie".into(), "Beast".into()])
            .expect("Reaver is a creature");
        defs.insert(
            "Lazotep Plating".into(),
            Definition::Spell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::Amass {
                        subtype: "Zombie".into(),
                        amount: 1,
                        token: "Zombie Army Token".into(),
                    },
                    Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                        restriction: TargetingRestriction::Hexproof,
                        player: true,
                        permanents: true,
                    },
                ],
            },
        );
        defs.insert(
            "Zombie Army Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 0,
                    toughness: 0,
                },
                colors: [mtg_core::game::Color::Black].into(),
                subtypes: ["Zombie".into(), "Army".into()].into(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        defs.insert(
            "Shoot the Sheriff".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::DestroyNonOutlawCreature,
            },
        );
        let sneak_mana = ManaCost {
            required: [0, 0, 1, 0, 0, 0],
            ..Default::default()
        };
        defs.insert(
            "Shredder's Technique".into(),
            Definition::TargetedSpellWithAlternative {
                cost: ManaCost {
                    generic: 2,
                    ..sneak_mana.clone()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::DestroyCreatureOrEnchantment {
                    life_if_enchantment: 2,
                },
                alternative: AlternativeCost::Sneak { mana: sneak_mana },
            },
        );
        defs.insert(
            "Fatal Push".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                timing: SpellTiming::Instant,
                effect: mtg_core::game::Effect::DestroyCreatureByManaValue {
                    maximum: 2,
                    revolt_maximum: 4,
                },
            },
        );
        defs.insert(
            "Thoughtseize".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                timing: SpellTiming::Sorcery,
                effect: mtg_core::game::Effect::RevealHandDiscardNonland { life_loss: 2 },
            },
        );
        defs.insert(
            "Mox Opal".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: Some(ManaAbility {
                    choices: vec![Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                }),
                enter_triggers: vec![],
                static_abilities: [StaticAbility::ManaAbilityRequiresArtifacts(3)].into(),
                ability: None,
            },
        );
        defs.mark_legendary("Mox Opal")
            .expect("registered artifact");
        defs.insert(
            "Lotus Petal".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                enter_triggers: vec![],
                static_abilities: Default::default(),
                ability: None,
                mana_ability: Some(mtg_core::game::ManaAbility {
                    choices: vec![Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green],
                    amount: 1,
                    cost: mtg_core::game::ManaActivationCost::TapSacrifice,
                    damage_controller: 0,
                }),
            },
        );
        defs.insert(
            "City of Traitors".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Colorless],
                    amount: 2,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
        defs.set_battlefield_watchers(
            "City of Traitors",
            BattlefieldWatchers {
                other_land_played: vec![TriggeredAbility {
                    instructions: vec![Instruction::SacrificeSource],
                }],
                ..Default::default()
            },
        )
        .unwrap();
        defs.insert(
            "Ancient Tomb".into(),
            Definition::ManaLand {
                ability: mtg_core::game::ManaAbility {
                    choices: vec![Mana::Colorless],
                    amount: 2,
                    cost: mtg_core::game::ManaActivationCost::Tap,
                    damage_controller: 2,
                },
            },
        );
        defs.insert(
            "Up the Beanstalk".into(),
            Definition::Enchantment {
                static_abilities: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 0, 1, 0],
                    generic: 1,
                    any_color: false,
                },
                enter_triggers: vec![mtg_core::game::TriggeredAbility {
                    instructions: vec![Instruction::Draw { count: 1 }],
                }],
                cast_triggers: vec![mtg_core::game::CastTrigger {
                    filter: mtg_core::game::CastFilter::ManaValueAtLeast { minimum: 5 },
                    ability: mtg_core::game::CastAbility::Instructions {
                        instructions: vec![Instruction::Draw { count: 1 }],
                    },
                }],
            },
        );
        defs.insert(
            "Essence Warden".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 0, 1, 0],
                    generic: 0,
                    any_color: false,
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: mtg_core::game::CreatureAbilities {
                    draw_watchers: vec![],
                    entry_watchers: vec![mtg_core::game::EntryWatcher {
                        types: [mtg_core::game::CardType::Creature].into(),
                        controller: mtg_core::game::EntryController::Any,
                        another: true,
                        ability: mtg_core::game::EntryTrigger::Instructions(vec![
                            Instruction::GainLife { amount: 1 },
                        ]),
                    }],
                    ..Default::default()
                },
            },
        );
        // Raise the Alarm is an out-of-pool fixture retained from the original
        // Soul Warden test, exercising an actual simultaneous token-entry event.
        defs.insert(
            "Soldier Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: [mtg_core::game::Color::White].into(),
                subtypes: ["Soldier".into()].into(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        defs.insert(
            "Raise the Alarm".into(),
            Definition::Spell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [1, 0, 0, 0, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::CreateTokens {
                    token: "Soldier Token".into(),
                    count: 2,
                }],
            },
        );
        defs.insert(
            "Rough // Tumble".into(),
            Definition::SplitSpell {
                halves: ["Rough".into(), "Tumble".into()],
                cost: ManaCost {
                    generic: 6,
                    required: [0, 0, 0, 2, 0, 0],
                    ..Default::default()
                },
                types: [CardType::Sorcery].into(),
            },
        );
        for (half, generic, amount, flying) in [("Rough", 1, 2, false), ("Tumble", 5, 6, true)] {
            defs.insert(
                half.into(),
                Definition::SplitSpellHalf {
                    card: "Rough // Tumble".into(),
                    cost: ManaCost {
                        generic,
                        required: [0, 0, 0, 1, 0, 0],
                        ..Default::default()
                    },
                    timing: SpellTiming::Sorcery,
                    instructions: vec![Instruction::DamageEachCreatureByFlying { amount, flying }],
                },
            );
        }
        crate::registration::DefinitionFamily::from_definitions("interaction-family", defs)
            .expect("valid family")
    })
}
