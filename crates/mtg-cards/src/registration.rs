//! Deterministic registration of immutable, self-contained definition families.
//!
//! Catalogue composition preserves insertion, admission, and support metadata.
use mtg_core::game::{Definition, Definitions};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RegistrationError {
    #[error("duplicate family id: {0}")]
    DuplicateFamily(String),
    #[error("duplicate card name: {0}")]
    DuplicateCard(String),
    #[error("metadata has no owning definition: {0}")]
    InvalidMetadata(String),
}

/// A frozen batch of inline definitions, keyed by exact printed name.
///
/// Includes the complete Definitions metadata, frozen after construction.
/// IDs and names are case-sensitive; no admission or aliasing is inferred.
#[derive(Debug, Clone)]
pub struct DefinitionFamily {
    id: String,
    cards: Definitions,
}

impl DefinitionFamily {
    pub fn new(
        id: impl Into<String>,
        cards: impl IntoIterator<Item = (String, Definition)>,
    ) -> Result<Self, RegistrationError> {
        let mut entries: Vec<_> = cards.into_iter().collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for pair in entries.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(RegistrationError::DuplicateCard(pair[0].0.clone()));
            }
        }
        Ok(Self {
            id: id.into(),
            cards: entries.into_iter().collect(),
        })
    }

    /// Freeze a complete family, including all per-card and naming metadata.
    /// Orphaned metadata is rejected; nameable names need not be implemented.
    pub fn from_definitions(
        id: impl Into<String>,
        cards: Definitions,
    ) -> Result<Self, RegistrationError> {
        Definitions::default()
            .extend_disjoint(&cards)
            .map_err(RegistrationError::InvalidMetadata)?;
        Ok(Self {
            id: id.into(),
            cards,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Iteration is always in lexical card-name order.
    pub fn definitions(&self) -> &BTreeMap<String, Definition> {
        &self.cards
    }
}

/// Add families in lexical ID/name order, rejecting collisions before mutation.
///
/// Duplicate IDs in this batch, duplicate names across families, and collisions
/// with the destination all fail atomically, even for identical definitions.
/// A second registration of a nonempty family therefore fails as well. Existing
/// definitions and their auxiliary metadata are never replaced or reset.
pub fn register_families(
    destination: &mut Definitions,
    families: &[&DefinitionFamily],
) -> Result<(), RegistrationError> {
    let mut ordered = families.to_vec();
    ordered.sort_by_key(|family| family.id());
    for pair in ordered.windows(2) {
        if pair[0].id == pair[1].id {
            return Err(RegistrationError::DuplicateFamily(pair[0].id.clone()));
        }
    }
    let mut cards = BTreeMap::new();
    for family in &ordered {
        for (name, definition) in family.cards.iter() {
            if destination.contains_key(name) || cards.insert(name, definition).is_some() {
                return Err(RegistrationError::DuplicateCard(name.clone()));
            }
        }
    }
    let mut staged = destination.clone();
    for family in ordered {
        staged
            .extend_disjoint(&family.cards)
            .map_err(RegistrationError::InvalidMetadata)?;
    }
    *destination = staged;
    Ok(())
}
