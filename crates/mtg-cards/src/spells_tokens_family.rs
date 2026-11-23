//! Counterspells, selection, token and equipment controlled definitions.
use mtg_core::game::*;
pub(super) fn family() -> &'static crate::registration::DefinitionFamily {
    static FAMILY: std::sync::OnceLock<crate::registration::DefinitionFamily> =
        std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        defs.insert(
            "Guttersnipe".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 2,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    cast_triggers: vec![CastTrigger {
                        filter: CastFilter::InstantOrSorcery,
                        ability: CastAbility::Instructions {
                            instructions: vec![Instruction::DamageEachOpponent { amount: 2 }],
                        },
                    }],
                    ..Default::default()
                },
            },
        );
        defs.set_creature_subtypes("Guttersnipe", ["Goblin".into(), "Shaman".into()])
            .unwrap();
        defs.insert(
            "Abrade".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                timing: mtg_core::game::SpellTiming::Instant,
                modes: vec![
                    mtg_core::game::Effect::DamageCreature { amount: 3 },
                    mtg_core::game::Effect::DestroyArtifact,
                ],
            },
        );
        for (name, required, color) in [
            ("Pyroblast", [0, 0, 0, 1, 0, 0], mtg_core::game::Color::Blue),
            ("Hydroblast", [0, 1, 0, 0, 0, 0], mtg_core::game::Color::Red),
        ] {
            defs.insert(
                name.into(),
                Definition::ModalSpell {
                    cost: ManaCost {
                        any_color: false,
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required,
                        generic: 0,
                    },
                    timing: mtg_core::game::SpellTiming::Instant,
                    modes: vec![
                        mtg_core::game::Effect::CounterIfColor { color },
                        mtg_core::game::Effect::DestroyIfColor { color },
                    ],
                },
            );
        }
        defs.insert(
            "Dark Ritual".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::AddMana {
                    mana: Mana::Black,
                    amount: 3,
                }],
            },
        );
        defs.insert(
            "Cabal Ritual".into(),
            Definition::Spell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Conditional {
                    condition: Condition::ControllerGraveyardCards { minimum: 7 },
                    satisfied: vec![Instruction::AddMana {
                        mana: Mana::Black,
                        amount: 5,
                    }],
                    otherwise: vec![Instruction::AddMana {
                        mana: Mana::Black,
                        amount: 3,
                    }],
                }],
            },
        );
        defs.insert(
            "Personal Tutor".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::SearchLibraryForTypesShuffleTop {
                    types: [CardType::Sorcery].into(),
                }],
            },
        );
        defs.insert(
            "Enlightened Tutor".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [1, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::SearchLibraryForTypesShuffleTop {
                    types: [CardType::Artifact, CardType::Enchantment].into(),
                }],
            },
        );
        defs.insert(
            "Unmask".into(),
            Definition::TargetedSpellWithAlternative {
                cost: ManaCost {
                    generic: 3,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::RevealHandDiscardNonland { life_loss: 0 },
                alternative: AlternativeCost::PayLifeAndExile {
                    life: 0,
                    color: Color::Black,
                },
            },
        );
        defs.insert(
            "Elemental Eruption".into(),
            Definition::StormSpell {
                cost: ManaCost {
                    generic: 4,
                    required: [0, 0, 0, 2, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::CreateTokens {
                    token: "Dragon Elemental".into(),
                    count: 1,
                }],
            },
        );
        defs.insert(
            "Dragon Elemental".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 4,
                    toughness: 4,
                },
                colors: [Color::Red].into(),
                subtypes: ["Dragon".into(), "Elemental".into()].into(),
                keywords: [Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    cast_triggers: vec![CastTrigger {
                        filter: CastFilter::NoncreatureSpell,
                        ability: CastAbility::Instructions {
                            instructions: vec![Instruction::BoostSourceUntilEndOfTurn {
                                power: 1,
                                toughness: 1,
                            }],
                        },
                    }],
                    ..Default::default()
                },
            },
        );
        defs.insert(
            "Empty the Warrens".into(),
            Definition::StormSpell {
                cost: ManaCost {
                    generic: 3,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::CreateTokens {
                    token: "Goblin Token".into(),
                    count: 2,
                }],
            },
        );
        defs.insert(
            "Tendrils of Agony".into(),
            Definition::TargetedStormSpell {
                cost: ManaCost {
                    generic: 2,
                    required: [0, 0, 2, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::DrainPlayer { amount: 2 },
            },
        );
        defs.insert(
            "Grapeshot".into(),
            Definition::TargetedStormSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::Damage { amount: 1 },
            },
        );
        defs.insert(
            "Weather the Storm".into(),
            Definition::StormSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GainLife { amount: 3 }],
            },
        );
        defs.insert(
            "Sudden Impact".into(),
            Definition::Instant {
                cost: ManaCost {
                    generic: 3,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                effect: Effect::DamagePlayerByHandSize,
            },
        );
        defs.insert(
            "Sear".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                effect: Effect::DamageToCreatureOrPlaneswalker {
                    amount: DamageAmount::Fixed(4),
                },
            },
        );
        defs.insert(
            "Rip Apart".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [1, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                modes: vec![
                    Effect::DamageToCreatureOrPlaneswalker {
                        amount: DamageAmount::Fixed(3),
                    },
                    Effect::DestroyArtifactOrEnchantment,
                ],
            },
        );
        defs.insert(
            "Izzet Charm".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                modes: vec![
                    Effect::CounterNoncreatureUnlessPay { amount: 2 },
                    Effect::DamageCreature { amount: 2 },
                    Effect::DrawThenDiscard {
                        draw: 2,
                        discard: 2,
                    },
                ],
            },
        );
        defs.insert(
            "Minor Misstep".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::CounterSpellWithManaValueAtMost { maximum: 1 },
            },
        );
        defs.insert(
            "Spell Snare".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::CounterSpellWithManaValue { value: 2 },
            },
        );
        defs.insert(
            "Thought Scour".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::MillTargetThenDraw { mill: 2, draw: 1 },
            },
        );
        defs.insert(
            "Ashes to Ashes".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [0, 0, 2, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                modes: vec![Effect::ExileNonartifactCreaturesAndDamageCaster { amount: 5 }],
            },
        );
        defs.insert(
            "Swan Song".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::CounterSpellAndCreateToken {
                    types: [CardType::Enchantment, CardType::Instant, CardType::Sorcery].into(),
                    token: "Bird Token".into(),
                },
            },
        );
        defs.insert(
            "Bird Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                colors: [Color::Blue].into(),
                subtypes: ["Bird".into()].into(),
                keywords: [Keyword::Flying].into(),
                abilities: Default::default(),
            },
        );
        let ashiok = "Ashiok, Dream Render";
        defs.insert(
            ashiok.into(),
            Definition::Planeswalker {
                subtype: Some("Ashiok".into()),
                cost: ManaCost {
                    generic: 1,
                    hybrid: [0, 0, 0, 0, 2, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                loyalty: 5,
                static_abilities: [StaticAbility::OpponentsEffectsCantSearchOwnLibraries].into(),
            },
        );
        defs.mark_legendary(ashiok).unwrap();
        defs.set_loyalty_abilities(
            ashiok,
            vec![LoyaltyAbility {
                delta: -1,
                effect: Some(Effect::MillTargetAndExileOpponentsGraveyards { count: 4 }),
                instructions: vec![],
                variable: None,
            }],
        )
        .unwrap();
        defs.insert(
            "Stern Scolding".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::CounterCreatureSpellByStats { maximum: 2 },
            },
        );
        defs.insert(
            "Liliana's Defeat".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::DestroyColoredCreatureOrPlaneswalker {
                    color: Color::Black,
                    life_loss_for_planeswalker_subtype: "Liliana".into(),
                    life_loss: 3,
                },
            },
        );
        defs.insert(
            "Bloodchief's Thirst".into(),
            Definition::TargetedKickerSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::DestroyPermanentWithTypes {
                    types: [CardType::Creature, CardType::Planeswalker].into(),
                    maximum_mana_value: Some(2),
                },
                kicker: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 2,
                    ..Default::default()
                },
                kicked_effect: Effect::DestroyPermanentWithTypes {
                    types: [CardType::Creature, CardType::Planeswalker].into(),
                    maximum_mana_value: None,
                },
            },
        );
        defs.insert(
            "Bitter Triumph".into(),
            Definition::TargetedSpellWithDiscardOrLife {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::DestroyPermanentWithTypes {
                    types: [CardType::Creature, CardType::Planeswalker].into(),
                    maximum_mana_value: None,
                },
                life: 3,
            },
        );
        defs.insert(
            "Feed the Swarm".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::DestroyOpponentPermanentAndLoseLife {
                    types: [CardType::Creature, CardType::Enchantment].into(),
                },
            },
        );
        defs.insert(
            "Strategic Betrayal".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::TargetOpponentExilesCreatureAndGraveyard,
            },
        );
        defs.insert(
            "End of the Hunt".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::TargetOpponentExilesGreatestManaValuePermanent,
            },
        );
        defs.insert(
            "Sheoldred's Edict".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                modes: [
                    SacrificeFilter::NontokenCreature,
                    SacrificeFilter::CreatureToken,
                    SacrificeFilter::Planeswalker,
                ]
                .into_iter()
                .map(|filter| Effect::EachOpponentSacrifices { filter })
                .collect(),
            },
        );
        defs.insert(
            "Once Upon a Time".into(),
            Definition::AlternativeSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Look {
                    count: 5,
                    choice: LookChoice::RevealAndKeepOne {
                        required_any_type: [CardType::Creature, CardType::Land].into(),
                        excluded_types: Default::default(),
                    },
                }],
                alternative: AlternativeCost::WithoutManaCostIfFirstSpell,
            },
        );
        defs.insert(
            "Flare of Malice".into(),
            Definition::AlternativeSpell {
                cost: ManaCost {
                    required: [0, 0, 2, 0, 0, 0],
                    generic: 2,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::EachOpponentSacrifices {
                    filter: SacrificeFilter::GreatestManaValueCreatureOrPlaneswalker,
                }],
                alternative: AlternativeCost::SacrificeNontokenCreature {
                    color: Color::Black,
                },
            },
        );
        defs.insert(
            "Drown in the Loch".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [0, 1, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                modes: vec![
                    Effect::CounterSpellByControllerGraveyardSize,
                    Effect::DestroyCreatureByControllerGraveyardSize,
                ],
            },
        );
        defs.insert(
            "Prismari Charm".into(),
            Definition::ModalSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 1, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                modes: vec![
                    Effect::SurveilThenDraw {
                        surveil: 2,
                        draw: 1,
                    },
                    Effect::DamageEachTarget {
                        amount: 1,
                        maximum_targets: 2,
                    },
                    Effect::ReturnNonlandPermanent,
                ],
            },
        );
        defs.insert(
            "Wail of the Forgotten".into(),
            Definition::ModalSpellWithCondition {
                cost: ManaCost {
                    required: [0, 1, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                condition: ModeCondition::PermanentCardsInGraveyard { minimum: 8 },
                modes: vec![
                    Effect::ReturnNonlandPermanent,
                    Effect::TargetOpponentDiscard { count: 1 },
                    Effect::LookKeepOneAndGraveyard { count: 3 },
                ],
            },
        );
        for (name, required, color) in [
            ("Red Elemental Blast", [0, 0, 0, 1, 0, 0], Color::Blue),
            ("Blue Elemental Blast", [0, 1, 0, 0, 0, 0], Color::Red),
        ] {
            defs.insert(
                name.into(),
                Definition::ModalSpell {
                    cost: ManaCost {
                        required,
                        ..Default::default()
                    },
                    timing: SpellTiming::Instant,
                    modes: vec![
                        Effect::CounterSpellOfColor { color },
                        Effect::DestroyPermanentOfColor { color },
                    ],
                },
            );
        }
        defs.insert(
            "Force of Will".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 2, 0, 0, 0, 0],
                    generic: 3,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::Counter,
                alternative: mtg_core::game::AlternativeCost::PayLifeAndExile {
                    life: 1,
                    color: mtg_core::game::Color::Blue,
                },
            },
        );
        defs.insert(
            "Force of Negation".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 2, 0, 0, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::CounterNoncreatureAndExile,
                alternative: mtg_core::game::AlternativeCost::ExileOnOpponentsTurn {
                    color: mtg_core::game::Color::Blue,
                },
            },
        );
        defs.insert(
            "Daze".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                effect: mtg_core::game::Effect::CounterUnlessPay { amount: 1 },
                alternative: mtg_core::game::AlternativeCost::ReturnLand {
                    land_type: mtg_core::game::BasicLandType::Island,
                },
            },
        );
        defs.insert(
            "Mystical Dispute".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 2,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::CounterUnlessPayWithTargetDiscount {
                    amount: 3,
                    color: Color::Blue,
                    discount: 2,
                },
            },
        );
        defs.insert(
            "Long Goodbye".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::DestroyPermanentWithTypes {
                    types: [CardType::Creature, CardType::Planeswalker].into(),
                    maximum_mana_value: Some(3),
                },
            },
        );
        defs.mark_spell_uncounterable("Long Goodbye")
            .expect("registered instant");
        defs.insert(
            "Sudden Edict".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 1,
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::TargetPlayerSacrifices {
                    filter: SacrificeFilter::Creature,
                },
            },
        );
        defs.mark_split_second("Sudden Edict")
            .expect("registered instant");
        defs.insert(
            "Dismember".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 1,
                    phyrexian: [0, 0, 2, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::ChangeCharacteristics {
                    target_type: Some(CardType::Creature),
                    changes: vec![layers::Change::ModifyStats(-5, -5)],
                    duration: continuous::Duration::UntilCleanup,
                },
            },
        );
        defs.insert(
            "Hurkyl's Recall".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                effect: Effect::ReturnArtifactsOwnedByTarget,
            },
        );
        defs.insert(
            "Submerge".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 4,
                    ..Default::default()
                },
                effect: Effect::PutCreatureOnLibraryTop,
                alternative: AlternativeCost::WithoutManaCostIfLandTypes {
                    you_control: BasicLandType::Island,
                    opponent_controls: BasicLandType::Forest,
                },
            },
        );
        defs.insert(
            "Snuff Out".into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 3,
                    ..Default::default()
                },
                effect: Effect::DestroyCreatureNotOfColor {
                    color: Color::Black,
                    can_regenerate: false,
                },
                alternative: AlternativeCost::PayLifeIfLandType {
                    life: 4,
                    land_type: BasicLandType::Swamp,
                },
            },
        );
        defs.insert(
            "Massacre".into(),
            Definition::AlternativeSpell {
                cost: ManaCost {
                    required: [0, 0, 2, 0, 0, 0],
                    generic: 2,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::ContinuousEffect {
                    selection: continuous::Selection::Matching {
                        zone: mtg_core::Zone::Battlefield,
                        card_type: Some(CardType::Creature),
                        color: None,
                        controller: None,
                    },
                    changes: vec![layers::Change::ModifyStats(-2, -2)],
                    duration: continuous::Duration::UntilCleanup,
                }],
                alternative: AlternativeCost::WithoutManaCostIfLandTypes {
                    you_control: BasicLandType::Swamp,
                    opponent_controls: BasicLandType::Plains,
                },
            },
        );
        defs.insert(
            "Reverent Silence".into(),
            Definition::AlternativeSpell {
                cost: ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    generic: 3,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::DestroyPermanentsOfType {
                    card_type: CardType::Enchantment,
                }],
                alternative: AlternativeCost::OpponentGainsLifeIfLandType {
                    life: 6,
                    land_type: BasicLandType::Forest,
                },
            },
        );
        defs.insert(
            "Ruination".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 3,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::DestroyNonbasicLands],
            },
        );
        defs.insert(
            "Infernal Contract".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 0, 3, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![
                    Instruction::Draw { count: 4 },
                    Instruction::LoseHalfLifeRoundedUp,
                ],
            },
        );
        defs.insert(
            "Pest Control".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [1, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::DestroyNonlandsWithManaValueAtMost { maximum: 1 }],
            },
        );
        defs.set_channel_ability(
            "Pest Control",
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
            "Supreme Verdict".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [2, 1, 0, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::DestroyPermanentsOfType {
                    card_type: CardType::Creature,
                }],
            },
        );
        defs.mark_spell_uncounterable("Supreme Verdict")
            .expect("registered sorcery");
        defs.insert(
            "Glistening Deluge".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 0, 2, 0, 0, 0],
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![
                    Instruction::ContinuousEffect {
                        selection: continuous::Selection::Matching {
                            zone: mtg_core::Zone::Battlefield,
                            card_type: Some(CardType::Creature),
                            color: None,
                            controller: None,
                        },
                        changes: vec![layers::Change::ModifyStats(-1, -1)],
                        duration: continuous::Duration::UntilCleanup,
                    },
                    Instruction::ContinuousEffect {
                        selection: continuous::Selection::CreaturesOfAnyColor(
                            [Color::Green, Color::White].into(),
                        ),
                        changes: vec![layers::Change::ModifyStats(-2, -2)],
                        duration: continuous::Duration::UntilCleanup,
                    },
                ],
            },
        );
        defs.insert(
            "Toxic Deluge".into(),
            Definition::SpellWithLifeCostX {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    generic: 2,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::ReduceCreatureStatsByXUntilEndOfTurn],
            },
        );
        defs.insert(
            "Boomerang Basics".into(),
            Definition::TargetedSpell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                timing: SpellTiming::Sorcery,
                effect: mtg_core::game::Effect::ReturnNonlandPermanentAndDrawIfControlled,
            },
        );
        defs.insert(
            "Monk Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: [mtg_core::game::Color::White].into(),
                subtypes: ["Monk".into()].into(),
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
                            instructions: vec![Instruction::BoostSourceUntilEndOfTurn {
                                power: 1,
                                toughness: 1,
                            }],
                        },
                    }],
                    conditional: None,
                    ..Default::default()
                },
            },
        );
        let mut otter = defs["Monk Token"].clone();
        if let Definition::TokenCreature {
            colors, subtypes, ..
        } = &mut otter
        {
            *colors = [mtg_core::game::Color::Blue, mtg_core::game::Color::Red].into();
            *subtypes = ["Otter".into()].into();
        }
        defs.insert("Otter Token".into(), otter);
        let otter_trigger = mtg_core::game::TriggeredAbility {
            instructions: vec![Instruction::CreateToken {
                token: "Otter Token".into(),
                may_attach_source: false,
            }],
        };
        defs.insert(
            "Stormchaser's Talent".into(),
            Definition::Class {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 0,
                    any_color: false,
                },
                enter_triggers: vec![otter_trigger.clone()],
                levels: vec![
                    mtg_core::game::ClassLevel {
                        cost: ManaCost {
                            hybrid: [0; 10],
                            phyrexian: [0; 5],
                            required: [0, 1, 0, 0, 0, 0],
                            generic: 3,
                            any_color: false,
                        },
                        on_gain: Some(mtg_core::game::Effect::ReturnGraveyardSpell),
                        cast_triggers: vec![],
                    },
                    mtg_core::game::ClassLevel {
                        cost: ManaCost {
                            hybrid: [0; 10],
                            phyrexian: [0; 5],
                            required: [0, 1, 0, 0, 0, 0],
                            generic: 5,
                            any_color: false,
                        },
                        on_gain: None,
                        cast_triggers: vec![mtg_core::game::CastTrigger {
                            filter: mtg_core::game::CastFilter::InstantOrSorcery,
                            ability: mtg_core::game::CastAbility::Instructions {
                                instructions: otter_trigger.instructions,
                            },
                        }],
                    },
                ],
            },
        );
        defs.insert(
            "Cori-Steel Cutter".into(),
            Definition::Equipment {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    generic: 1,
                    required: [0, 0, 0, 1, 0, 0],
                    any_color: false,
                },
                equip_cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    generic: 1,
                    required: [0, 0, 0, 1, 0, 0],
                    any_color: false,
                },
                power: 1,
                toughness: 1,
                keywords: [Keyword::Trample, Keyword::Haste].into(),
                cast_triggers: vec![mtg_core::game::CastTrigger {
                    filter: mtg_core::game::CastFilter::SecondSpell,
                    ability: mtg_core::game::CastAbility::Instructions {
                        instructions: vec![Instruction::CreateToken {
                            token: "Monk Token".into(),
                            may_attach_source: true,
                        }],
                    },
                }],
            },
        );
        defs.insert(
            "Flow State".into(),
            Definition::Spell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic: 1,
                    any_color: false,
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::Conditional {
                    condition: mtg_core::game::Condition::ControllerGraveyardContains {
                        types: [
                            mtg_core::game::CardType::Instant,
                            mtg_core::game::CardType::Sorcery,
                        ]
                        .into(),
                    },
                    satisfied: vec![Instruction::Look {
                        count: 3,
                        choice: LookChoice::Keep { count: 2 },
                    }],
                    otherwise: vec![Instruction::Look {
                        count: 3,
                        choice: LookChoice::Keep { count: 1 },
                    }],
                }],
            },
        );
        crate::registration::DefinitionFamily::from_definitions("spells-tokens", defs)
            .expect("valid family")
    })
}
