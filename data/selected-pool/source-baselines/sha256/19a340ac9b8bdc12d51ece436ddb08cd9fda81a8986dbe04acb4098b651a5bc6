//! Strict text-deck ingestion and evidence-aware card support. No network access.
mod cantrip_family;
pub mod registration;
pub use cantrip_family::cantrip_family;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Public naming metadata, independent of playable definitions and deck legality.
pub fn nameable_card_names() -> &'static std::collections::BTreeSet<String> {
    static NAMES: std::sync::OnceLock<std::collections::BTreeSet<String>> =
        std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Catalogue {
            names: std::collections::BTreeSet<String>,
        }
        serde_json::from_str::<Catalogue>(include_str!(
            "../../../data/oracle/nameable-card-names.json"
        ))
        .expect("pinned generated naming catalogue")
        .names
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub main: BTreeMap<String, u32>,
    pub sideboard: BTreeMap<String, u32>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ImportError {
    #[error("line {line}: {message}")]
    Syntax { line: usize, message: String },
    #[error("deck rejected: {0}")]
    Validation(String),
}

impl Deck {
    /// MTGO/Goldfish `N Name`, `SB: N Name`, explicit sideboard section, or
    /// a blank separator after cards. Comments do not change sections.
    pub fn parse(text: &str) -> Result<Self, ImportError> {
        let mut deck = Self::default();
        let mut side = false;
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.trim();
            if line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            if line.is_empty() {
                if !deck.main.is_empty() {
                    side = true;
                }
                continue;
            }
            if line.eq_ignore_ascii_case("sideboard") || line.eq_ignore_ascii_case("sideboard:") {
                side = true;
                continue;
            }
            if line.eq_ignore_ascii_case("deck") && deck.main.is_empty() {
                continue;
            }
            let (row, sb) = match line.strip_prefix("SB:") {
                Some(row) => (row.trim(), true),
                None => (line, side),
            };
            let err = |message: &str| ImportError::Syntax {
                line: index + 1,
                message: message.into(),
            };
            let (count, name) = row
                .split_once(char::is_whitespace)
                .ok_or_else(|| err("expected 'quantity card name'"))?;
            let count = count
                .trim_end_matches('x')
                .parse::<u32>()
                .map_err(|_| err("invalid quantity"))?;
            let name = name.trim();
            if count == 0 || name.is_empty() {
                return Err(err("quantity and name must be nonempty"));
            }
            let section = if sb {
                &mut deck.sideboard
            } else {
                &mut deck.main
            };
            let previous = section.entry(name.to_owned()).or_default();
            *previous = previous
                .checked_add(count)
                .ok_or_else(|| err("quantity overflow"))?;
        }
        if deck.main.is_empty() {
            return Err(ImportError::Validation("empty main deck".into()));
        }
        Ok(deck)
    }

    pub fn text(&self) -> String {
        let mut text = String::new();
        for (name, count) in &self.main {
            text.push_str(&format!("{count} {name}\n"));
        }
        text.push_str("\nSideboard\n");
        for (name, count) in &self.sideboard {
            text.push_str(&format!("{count} {name}\n"));
        }
        text
    }

    /// Partition the registered physical pool into a new main deck and sideboard.
    /// Names are selected from the existing pool, not newly imported aliases.
    /// The caller must validate the registered deck's legality/support separately.
    pub fn sideboarded(&self, main: BTreeMap<String, u32>) -> Result<Self, ImportError> {
        let invalid = |message: &str| ImportError::Validation(message.into());
        let mut pool: BTreeMap<String, u64> = BTreeMap::new();
        for (name, count) in self.main.iter().chain(&self.sideboard) {
            if *count == 0 {
                return Err(invalid("registered pool contains zero quantity"));
            }
            *pool.entry(name.clone()).or_default() += u64::from(*count);
        }
        if main.values().map(|n| u64::from(*n)).sum::<u64>() < 60 {
            return Err(invalid("sideboarded main deck needs at least 60 cards"));
        }
        for (name, count) in &main {
            if *count == 0 {
                return Err(invalid("sideboard choice contains zero quantity"));
            }
            let remaining = pool.get_mut(name).ok_or_else(|| {
                invalid("sideboard choice includes a card outside the registered pool")
            })?;
            *remaining = remaining
                .checked_sub(u64::from(*count))
                .ok_or_else(|| invalid("sideboard choice exceeds the registered card quantity"))?;
        }
        if pool.values().sum::<u64>() > 15 {
            return Err(invalid("sideboard exceeds 15 cards"));
        }
        let sideboard = pool
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(name, count)| (name, count as u32))
            .collect();
        Ok(Self { main, sideboard })
    }

    /// Fail closed: known names are not evidence of legality or implementation.
    pub fn validate_for_play(&self, catalog: &Catalog) -> Result<(), ImportError> {
        let mut errors = Vec::new();
        if self.main.values().map(|n| u64::from(*n)).sum::<u64>() < 60 {
            errors.push("main deck needs at least 60 cards".into());
        }
        if self.sideboard.values().map(|n| u64::from(*n)).sum::<u64>() > 15 {
            errors.push("sideboard exceeds 15 cards".into());
        }
        let mut identities: BTreeMap<&str, (u64, &Card)> = BTreeMap::new();
        for (name, count) in self.main.iter().chain(&self.sideboard) {
            if *count == 0 {
                errors.push(format!("{name}: zero quantity"));
            }
            match catalog.cards.get(name) {
                None => errors.push(format!("{name}: unknown card; acquire Oracle metadata")),
                Some(card) => {
                    if card.legacy_legal != Some(true) {
                        errors.push(format!("{name}: Legacy legality is unverified or illegal"));
                    }
                    if card.implementation != Implementation::Validated {
                        errors.push(format!("{name}: implementation is not validated"));
                    }
                    if let Some(id) = &card.oracle_id {
                        let entry = identities.entry(id).or_insert((0, card));
                        entry.0 += u64::from(*count);
                    } else {
                        errors.push(format!("{name}: Oracle identity missing"));
                    }
                }
            }
        }
        for (id, (count, card)) in identities {
            if let Some(limit) = card.copy_limit
                && count > u64::from(limit)
            {
                errors.push(format!(
                    "{id}: {count} copies exceed limit {limit} across main and sideboard"
                ));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(ImportError::Validation(errors.join("; ")))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Implementation {
    Unsupported,
    Implemented,
    Validated,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub oracle_id: Option<String>,
    pub legacy_legal: Option<bool>,
    /// None means unlimited; Oracle-specific exceptions must be reviewed.
    pub copy_limit: Option<u32>,
    pub implementation: Implementation,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub cards: BTreeMap<String, Card>,
}

/// Definitions for controlled damage scenarios. Full card support (including
/// casting the fixture creatures, combat, planeswalkers and battles) is pending.
pub fn damage_scenario_definitions() -> mtg_core::game::Definitions {
    use mtg_core::game::{CardType, Definition, Effect, Mana, ManaCost, Stats};
    mtg_core::game::Definitions::from([
        ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
        ("Forest".into(), Definition::BasicLand { mana: Mana::Green }),
        (
            "Craw Wurm".into(),
            Definition::CreatureFixture {
                stats: Stats::Fixed {
                    power: 6,
                    toughness: 4,
                },
            },
        ),
        // Sejiri Merfolk's Plains-dependent abilities do not apply in these fixtures:
        // the setup validator below rejects Plains/other unsupported definitions.
        (
            "Sejiri Merfolk".into(),
            Definition::CreatureFixture {
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 1,
                },
            },
        ),
        (
            "Tarmogoyf".into(),
            Definition::CreatureFixture {
                stats: Stats::GraveyardCardTypes {
                    power_offset: 0,
                    toughness_offset: 1,
                },
            },
        ),
        (
            "Clear a Path".into(),
            Definition::GraveyardFixture {
                types: vec![CardType::Sorcery],
            },
        ),
        (
            "Lightning Bolt".into(),
            Definition::Instant {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 0, 0, 1, 0, 0],
                    generic: 0,
                },
                effect: Effect::Damage { amount: 3 },
            },
        ),
    ])
}

mod dauthi;
mod devour;
/// Controlled combat fixtures, using the pinned 2026-11-14 Oracle metadata.
/// These definitions do not promote any corpus card to release support.
mod gust;
mod mill_watchers;

pub fn turn_scenario_definitions() -> mtg_core::game::Definitions {
    use mtg_core::game::{
        Definition, Instruction, Keyword, LookChoice, Mana, ManaCost, SpellTiming, Stats,
    };
    let mut defs = damage_scenario_definitions();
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
                ability: mtg_core::game::EntryTrigger::Targeted(mtg_core::game::Effect::Damage {
                    amount: 1,
                }),
            },
            mtg_core::game::DeathWatcher {
                subject: mtg_core::game::DeathSubject::Another,
                controller: mtg_core::game::EntryController::You,
                nontoken: false,
                subtypes: ["Goblin".into()].into(),
                ability: mtg_core::game::EntryTrigger::Targeted(mtg_core::game::Effect::Damage {
                    amount: 1,
                }),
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
    // Graveyard replacement sources; complete card qualification remains separate.
    for (name, cost, player, include_tokens, enter_triggers) in [
        (
            "Rest in Peace",
            ManaCost {
                hybrid: [0; 10],
                required: [1, 0, 0, 0, 0, 0],
                generic: 1,
                phyrexian: [0; 5],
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

    use mtg_core::game::BasicLandType::*;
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
            },
        );
    }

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
    defs.insert(
        "Abrade".into(),
        Definition::ModalSpell {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 0, 0, 1, 0, 0],
                generic: 1,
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
        "Force of Will".into(),
        Definition::AlternativeInstant {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 2, 0, 0, 0, 0],
                generic: 3,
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
            },
            effect: mtg_core::game::Effect::CounterUnlessPay { amount: 1 },
            alternative: mtg_core::game::AlternativeCost::ReturnLand { land_type: Island },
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
                draw_watchers: vec![],
                entry_watchers: vec![],
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![mtg_core::game::CastTrigger {
                    filter: mtg_core::game::CastFilter::NoncreatureSpell,
                    ability: mtg_core::game::TriggeredAbility {
                        instructions: vec![Instruction::BoostSourceUntilEndOfTurn {
                            power: 1,
                            toughness: 1,
                        }],
                    },
                }],
                conditional: None,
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
            },
            enter_triggers: vec![otter_trigger.clone()],
            levels: vec![
                mtg_core::game::ClassLevel {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0, 1, 0, 0, 0, 0],
                        generic: 3,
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
                    },
                    on_gain: None,
                    cast_triggers: vec![mtg_core::game::CastTrigger {
                        filter: mtg_core::game::CastFilter::InstantOrSorcery,
                        ability: otter_trigger,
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
            },
            equip_cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                generic: 1,
                required: [0, 0, 0, 1, 0, 0],
            },
            power: 1,
            toughness: 1,
            keywords: [Keyword::Trample, Keyword::Haste].into(),
            cast_triggers: vec![mtg_core::game::CastTrigger {
                filter: mtg_core::game::CastFilter::SecondSpell,
                ability: mtg_core::game::TriggeredAbility {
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
            },
            static_abilities: [mtg_core::game::StaticAbility::SuppressCreatureEntryTriggers].into(),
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
        "Doorkeeper Thrull".into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [1, 0, 0, 0, 0, 0],
                generic: 1,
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
    defs.insert(
        "Disruptor Flute".into(),
        Definition::Artifact {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0; 6],
                generic: 2,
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
        "Fatal Push".into(),
        Definition::TargetedSpell {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 0, 1, 0, 0, 0],
                generic: 0,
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
            },
            timing: SpellTiming::Sorcery,
            effect: mtg_core::game::Effect::RevealHandDiscardNonland { life_loss: 2 },
        },
    );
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
            },
            enter_triggers: vec![mtg_core::game::TriggeredAbility {
                instructions: vec![Instruction::Draw { count: 1 }],
            }],
            cast_triggers: vec![mtg_core::game::CastTrigger {
                filter: mtg_core::game::CastFilter::ManaValueAtLeast { minimum: 5 },
                ability: mtg_core::game::TriggeredAbility {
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
            },
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::CreateTokens {
                token: "Soldier Token".into(),
                count: 2,
            }],
        },
    );
    defs.insert(
        "Mishra's Bauble".into(),
        Definition::Artifact {
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            cost: ManaCost::default(),
            ability: Some(mtg_core::game::ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 }),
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
            },
            effect: mtg_core::game::Effect::Counter,
        },
    );
    defs.insert("Island".into(), Definition::BasicLand { mana: Mana::Blue });
    for (name, generic, timing, instructions) in [
        (
            "Brainstorm",
            0,
            SpellTiming::Instant,
            vec![
                Instruction::Draw { count: 3 },
                Instruction::HandToTop { count: 2 },
            ],
        ),
        (
            "Ponder",
            0,
            SpellTiming::Sorcery,
            vec![
                Instruction::Look {
                    count: 3,
                    choice: LookChoice::OrderTop,
                },
                Instruction::MayShuffle,
                Instruction::Draw { count: 1 },
            ],
        ),
        (
            "Stock Up",
            2,
            SpellTiming::Sorcery,
            vec![Instruction::Look {
                count: 5,
                choice: LookChoice::Keep { count: 2 },
            }],
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Spell {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 0, 0, 0],
                    generic,
                },
                timing,
                instructions,
            },
        );
    }
    defs.insert(
        "Consign to Memory".into(),
        Definition::ReplicateSpell {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 1, 0, 0, 0, 0],
                generic: 0,
            },
            timing: SpellTiming::Instant,
            effect: mtg_core::game::Effect::CounterTriggeredOrColorless,
            replicate: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0; 6],
                generic: 1,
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
            },
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::DamageEachPlayerForNonbasicLands {
                amount_per_land: 2,
            }],
        },
    );
    defs.retain(|_, d| !matches!(d, Definition::CreatureFixture { .. }));
    defs.insert(
        "Dragon's Rage Channeler".into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 0, 0, 1, 0, 0],
                generic: 0,
            },
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: mtg_core::game::CreatureAbilities {
                draw_watchers: vec![],
                entry_watchers: vec![],
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![mtg_core::game::CastTrigger {
                    filter: mtg_core::game::CastFilter::NoncreatureSpell,
                    ability: mtg_core::game::TriggeredAbility {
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
            },
        },
    );
    defs.insert("Plains".into(), Definition::BasicLand { mana: Mana::White });
    defs.insert("Swamp".into(), Definition::BasicLand { mana: Mana::Black });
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
    gust::add(&mut defs);
    dauthi::add(&mut defs);
    mill_watchers::add(&mut defs);
    devour::add(&mut defs);
    defs.set_nameable_cards(nameable_card_names().iter().cloned());
    defs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_and_duplicates() {
        let d =
            Deck::parse("Deck\n2 Lightning Bolt\n2x Lightning Bolt\n60 Mountain\nSB: 1 Pyroblast")
                .unwrap();
        assert_eq!(d.main["Lightning Bolt"], 4);
        assert_eq!(d.sideboard["Pyroblast"], 1);
        assert_eq!(Deck::parse(&d.text()).unwrap(), d);
    }
    #[test]
    fn count_overflow_and_zero_rejected() {
        for t in [
            "0 Island",
            "4294967296 Island",
            "4294967295 Island\n1 Island",
        ] {
            assert!(Deck::parse(t).is_err());
        }
    }
    #[test]
    fn unknown_is_not_supported() {
        let d = Deck::parse("60 Mountain").unwrap();
        assert!(d.validate_for_play(&Catalog::default()).is_err());
    }
    #[test]
    fn aliases_share_copy_limit() {
        let card = Card {
            oracle_id: Some("same".into()),
            legacy_legal: Some(true),
            copy_limit: Some(4),
            implementation: Implementation::Validated,
        };
        let catalog = Catalog {
            cards: BTreeMap::from([
                ("Front".into(), card.clone()),
                ("Front // Back".into(), card),
            ]),
        };
        let d = Deck::parse("60 Front\nSideboard\n1 Front // Back").unwrap();
        assert!(
            d.validate_for_play(&catalog)
                .unwrap_err()
                .to_string()
                .contains("61 copies")
        );
    }
    #[test]
    fn all_archived_featured_lists_parse() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks");
        let mut count = 0;
        for path in std::fs::read_dir(dir).unwrap() {
            let text = std::fs::read_to_string(path.unwrap().path()).unwrap();
            let deck = Deck::parse(&text).unwrap();
            assert_eq!(Deck::parse(&deck.text()).unwrap(), deck);
            assert!(deck.validate_for_play(&Catalog::default()).is_err());
            count += 1;
        }
        assert_eq!(count, 20);
    }
}
