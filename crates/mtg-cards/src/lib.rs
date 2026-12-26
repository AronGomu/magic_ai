//! Strict text-deck ingestion and evidence-aware card support. No network access.
mod bilbo_family;
mod brazen_borrower_family;
mod cantrip_family;
mod chandra_family;
mod combat_family;
mod damage_family;
mod delver_family;
mod engineered_explosives_family;
mod ethereal_forager_family;
mod graveyard_lands_family;
mod interaction_family;
mod kaito_family;
mod mistrise_companions;
mod negation_companions;
pub mod registration;
mod soul_guide_lantern_family;
mod spells_tokens_family;
mod tamiyo_family;
mod veil_companions;
mod veil_family;
pub use cantrip_family::cantrip_family;
pub use mistrise_companions::mistrise_original_definitions;
pub use negation_companions::{
    negation_adventure_definitions, negation_companion_definitions,
    negation_pitch_color_definitions,
};
pub use veil_companions::veil_original_definitions;
pub use veil_family::veil_family;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

fn nameable_card_names_shared() -> &'static Arc<BTreeSet<String>> {
    static NAMES: OnceLock<Arc<BTreeSet<String>>> = OnceLock::new();
    NAMES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Catalogue {
            names: BTreeSet<String>,
        }
        Arc::new(
            serde_json::from_str::<Catalogue>(include_str!(
                "../../../data/oracle/nameable-card-names.json"
            ))
            .expect("pinned generated naming catalogue")
            .names,
        )
    })
}

/// Public naming metadata, independent of playable definitions and deck legality.
pub fn nameable_card_names() -> &'static BTreeSet<String> {
    nameable_card_names_shared().as_ref()
}

fn land_only_card_names_shared() -> &'static Arc<BTreeSet<String>> {
    static NAMES: OnceLock<Arc<BTreeSet<String>>> = OnceLock::new();
    NAMES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Catalogue {
            land_only_names: BTreeSet<String>,
        }
        Arc::new(
            serde_json::from_str::<Catalogue>(include_str!(
                "../../../data/oracle/land-only-card-names.json"
            ))
            .expect("pinned Oracle land names")
            .land_only_names,
        )
    })
}

fn land_only_card_names() -> &'static BTreeSet<String> {
    land_only_card_names_shared().as_ref()
}

pub fn can_name_nonland_card(name: &str) -> bool {
    nameable_card_names().contains(name) && !land_only_card_names().contains(name)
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
                    if let Some(id) = card.oracle_id.as_deref()
                        && !id.is_empty()
                        && id.trim() == id
                    {
                        let entry = identities.entry(id).or_insert((0, card));
                        if entry.1.copy_limit != card.copy_limit {
                            errors.push(format!(
                                "{id}: inconsistent copy limits across catalog aliases"
                            ));
                        }
                        entry.0 += u64::from(*count);
                    } else {
                        errors.push(format!("{name}: Oracle identity missing or malformed"));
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub oracle_id: Option<String>,
    pub legacy_legal: Option<bool>,
    /// None means unlimited; Oracle-specific exceptions must be reviewed.
    pub copy_limit: Option<u32>,
    pub implementation: Implementation,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub cards: BTreeMap<String, Card>,
}

/// Shared read-only definitions for controlled damage scenarios.
pub fn damage_scenario_definitions_ref() -> &'static mtg_core::game::Definitions {
    static DEFS: OnceLock<mtg_core::game::Definitions> = OnceLock::new();
    DEFS.get_or_init(|| {
        let mut defs = mtg_core::game::Definitions::default();
        registration::register_families(&mut defs, &[damage_family::family()])
            .expect("disjoint family");
        defs
    })
}

/// Definitions for controlled damage scenarios. Full card support (including
/// casting the fixture creatures, combat, planeswalkers and battles) is pending.
pub fn damage_scenario_definitions() -> mtg_core::game::Definitions {
    damage_scenario_definitions_ref().clone()
}

mod dauthi;
mod devour;
/// Controlled combat fixtures, using the pinned 2026-11-14 Oracle metadata.
/// These definitions do not promote any corpus card to release support.
mod gust;
mod mill_watchers;

/// Shared read-only definitions for turn/opening/match scenarios.
pub fn turn_scenario_definitions_ref() -> &'static mtg_core::game::Definitions {
    static DEFS: OnceLock<mtg_core::game::Definitions> = OnceLock::new();
    DEFS.get_or_init(|| {
        let mut defs = damage_scenario_definitions();
        // Damage-only fixture creatures must not become castable turn definitions.
        defs.retain(|_, d| !matches!(d, mtg_core::game::Definition::CreatureFixture { .. }));
        registration::register_families(
            &mut defs,
            &[
                brazen_borrower_family::family(),
                cantrip_family(),
                chandra_family::family(),
                bilbo_family::family(),
                engineered_explosives_family::family(),
                ethereal_forager_family::family(),
                graveyard_lands_family::family(),
                soul_guide_lantern_family::family(),
                spells_tokens_family::family(),
                interaction_family::family(),
                kaito_family::family(),
                veil_family(),
                combat_family::family(),
                gust::family(),
                dauthi::family(),
                mill_watchers::family(),
                devour::family(),
                delver_family::family(),
                tamiyo_family::family(),
            ],
        )
        .expect("disjoint turn families");
        defs.set_nameable_cards_shared(Arc::clone(nameable_card_names_shared()));
        defs.set_land_only_names_shared(Arc::clone(land_only_card_names_shared()));
        defs
    })
}

pub fn turn_scenario_definitions() -> mtg_core::game::Definitions {
    turn_scenario_definitions_ref().clone()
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
    fn blank_or_padded_catalog_identity_cannot_admit_a_deck() {
        let deck = Deck::parse("60 Mountain").unwrap();
        for id in ["", " ", " mountain", "mountain "] {
            let catalog = Catalog {
                cards: BTreeMap::from([(
                    "Mountain".into(),
                    Card {
                        oracle_id: Some(id.into()),
                        legacy_legal: Some(true),
                        copy_limit: None,
                        implementation: Implementation::Validated,
                    },
                )]),
            };
            let error = deck.validate_for_play(&catalog).unwrap_err().to_string();
            assert!(
                error.contains("Oracle identity missing or malformed"),
                "{error}"
            );
        }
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
    fn unlimited_alias_cannot_bypass_another_alias_copy_limit() {
        let card = Card {
            oracle_id: Some("matching-identity".into()),
            legacy_legal: Some(true),
            copy_limit: None,
            implementation: Implementation::Validated,
        };
        let catalog = Catalog {
            cards: BTreeMap::from([
                ("Front".into(), card.clone()),
                (
                    "Front // Back".into(),
                    Card {
                        copy_limit: Some(4),
                        ..card
                    },
                ),
            ]),
        };
        for list in [
            "60 Front\nSideboard\n1 Front // Back",
            "60 Front // Back\nSideboard\n1 Front",
        ] {
            let error = Deck::parse(list)
                .unwrap()
                .validate_for_play(&catalog)
                .unwrap_err()
                .to_string();
            assert!(
                error.contains("inconsistent copy limits across catalog aliases"),
                "{error}"
            );
        }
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

    #[test]
    fn cached_turn_and_damage_definitions_match_uncached_serde_sha256() {
        use sha2::{Digest, Sha256};

        for (reference, owned) in [
            (
                damage_scenario_definitions_ref(),
                damage_scenario_definitions(),
            ),
            (turn_scenario_definitions_ref(), turn_scenario_definitions()),
        ] {
            let uncached = format!("{:x}", Sha256::digest(serde_json::to_vec(&owned).unwrap()));
            assert_eq!(reference.content_hash().unwrap(), uncached);
            assert_eq!(owned.content_hash().unwrap(), uncached);
            assert_eq!(*reference, owned);
        }
        // Regression check against unmodified baseline turn_scenario_definitions content hash.
        assert_eq!(
            turn_scenario_definitions_ref().content_hash().unwrap(),
            "a6de34f482656a33843df22720c5e18495abb89b920e088097a246e85e243ea1"
        );
    }
}
