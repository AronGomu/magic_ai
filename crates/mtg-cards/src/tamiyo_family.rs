//! Tamiyo's two faces and the predefined Clue artifact token.
use crate::registration::DefinitionFamily;
use mtg_core::game::*;
use std::sync::OnceLock;

pub(crate) fn family() -> &'static DefinitionFamily {
    static FAMILY: OnceLock<DefinitionFamily> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let mut defs = Definitions::default();
        let front = "Tamiyo, Inquisitive Student";
        defs.insert(
            front.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 0,
                    toughness: 3,
                },
                keywords: [Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    attack_triggers: vec![TriggeredAbility {
                        instructions: vec![Instruction::CreateTokens {
                            token: "Clue Token".into(),
                            count: 1,
                        }],
                    }],
                    draw_watchers: vec![DrawWatcher {
                        player: DrawPlayer::You,
                        except_first_in_own_draw_step: false,
                        draw_number: Some(3),
                        ability: EntryTrigger::Instructions(vec![
                            Instruction::ExileSourceAndReturnTransformed,
                        ]),
                    }],
                    ..Default::default()
                },
            },
        );
        defs.mark_legendary(front).unwrap();
        defs.set_creature_subtypes(front, ["Moonfolk".into(), "Wizard".into()])
            .unwrap();

        let back = "Tamiyo, Seasoned Scholar";
        defs.insert(
            back.into(),
            Definition::PlaneswalkerBackFace {
                front_face: front.into(),
                loyalty: 2,
                subtype: "Tamiyo".into(),
            },
        );
        defs.mark_legendary(back).unwrap();
        defs.set_color_indicator(back, [Color::Green, Color::Blue].into())
            .unwrap();
        defs.set_loyalty_abilities(
            back,
            vec![
                LoyaltyAbility {
                    variable: None,
                    delta: 2,
                    effect: None,
                    instructions: vec![Instruction::DebuffAttacksUntilNextTurn { power: -1 }],
                },
                LoyaltyAbility {
                    variable: None,
                    delta: -3,
                    effect: Some(Effect::ReturnOwnGraveyardSpellWithMana {
                        color: Color::Green,
                    }),
                    instructions: vec![],
                },
                LoyaltyAbility {
                    variable: None,
                    delta: -7,
                    effect: None,
                    instructions: vec![
                        Instruction::DrawHalfLibraryRoundedUp,
                        Instruction::GetEmblem {
                            ability: EmblemAbility::NoMaximumHandSize,
                        },
                    ],
                },
            ],
        )
        .unwrap();

        defs.insert(
            "Clue Token".into(),
            Definition::TokenArtifact {
                subtypes: ["Clue".into()].into(),
            },
        );
        defs.set_sacrifice_ability(
            "Clue Token",
            SacrificeAbility {
                tap: false,
                sacrifice_source: true,
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                subtype: String::new(),
                instructions: vec![Instruction::Draw { count: 1 }],
            },
        )
        .unwrap();
        DefinitionFamily::from_definitions("tamiyo", defs).expect("complete Tamiyo family")
    })
}
