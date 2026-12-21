//! Editable deck files are deliberately independent of play admission.
use mtg_cards::{Deck, ImportError};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt, io, path::Path};

pub mod edits;
mod index;
mod store;
pub use index::{CardIndex, CardInfo, Face, Lookup};
pub use store::{DeckStore, Error, Library, data_root};

const VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, Hash, Eq, PartialEq, PartialOrd, Ord)]
#[serde(try_from = "String")]
pub struct Id(String);

impl Id {
    pub fn new() -> io::Result<Self> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(io::Error::other)?;
        Ok(Self(format!("{:032x}", u128::from_be_bytes(bytes))))
    }
}
impl TryFrom<String> for Id {
    type Error = &'static str;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        if s.len() == 32
            && s.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        {
            Ok(Self(s))
        } else {
            Err("invalid document identifier")
        }
    }
}
impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    pub id: Id,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeckDocument {
    pub version: u32,
    pub id: Id,
    /// Zero only for a new, unsaved document.
    pub revision: u64,
    pub title: String,
    pub folder: Option<Folder>,
    pub format_hint: String,
    pub deck: Deck,
    /// Preserve original input (including newlines) across failed imports.
    pub unresolved: Option<String>,
    /// Display only. Card name → printing ID → number of copies.
    #[serde(default)]
    pub printings: BTreeMap<String, BTreeMap<String, u32>>,
    #[serde(default)]
    pub order: Vec<String>,
    pub modified_ms: u64,
    #[serde(default)]
    pub trashed: bool,
}

impl DeckDocument {
    pub fn new(title: impl Into<String>) -> io::Result<Self> {
        Ok(Self {
            version: VERSION,
            id: Id::new()?,
            revision: 0,
            title: title.into(),
            folder: None,
            format_hint: "Legacy".into(),
            deck: Deck::default(),
            unresolved: None,
            printings: BTreeMap::new(),
            order: Vec::new(),
            modified_ms: 0,
            trashed: false,
        })
    }

    pub fn copy(&self) -> io::Result<Self> {
        Ok(Self {
            id: Id::new()?,
            revision: 0,
            modified_ms: 0,
            title: format!("{} (copy)", self.title),
            trashed: false,
            ..self.clone()
        })
    }

    pub fn totals(&self) -> [u64; 2] {
        [&self.deck.main, &self.deck.sideboard]
            .map(|rows| rows.values().copied().map(u64::from).sum())
    }

    pub fn replace_text(&mut self, text: String) -> Result<(), ImportError> {
        match parse_import(&text) {
            Ok(deck) => {
                self.deck = deck;
                self.unresolved = None;
                self.order.clear();
                self.printings.clear();
                Ok(())
            }
            Err(err) => {
                self.unresolved = Some(text);
                Err(err)
            }
        }
    }

    /// Take a canonical list only when it represents the current draft. All
    /// catalog, plan and runtime validation still belongs to match setup.
    pub fn list(&self) -> Result<&Deck, Error> {
        self.validate()?;
        if self.trashed {
            return Err(Error::Invalid("Restore this deck from Trash first."));
        }
        if self.unresolved.is_some() {
            return Err(Error::Invalid("Resolve the pending import first."));
        }
        if self.deck.main.is_empty() {
            return Err(Error::Invalid("Add a card to the main deck first."));
        }
        Ok(&self.deck)
    }

    fn validate(&self) -> Result<(), Error> {
        if self.version != VERSION {
            return Err(Error::Version(self.version));
        }
        for (name, count) in self.deck.main.iter().chain(&self.deck.sideboard) {
            if *count == 0
                || name.trim().is_empty()
                || name.trim() != name
                || name.contains(['\n', '\r'])
            {
                return Err(Error::Invalid(
                    "Deck rows need a positive count and a single card name.",
                ));
            }
        }
        for (name, allocations) in &self.printings {
            let count = [&self.deck.main, &self.deck.sideboard]
                .map(|m| u64::from(*m.get(name).unwrap_or(&0)))
                .into_iter()
                .sum::<u64>();
            if allocations
                .iter()
                .any(|(id, n)| id.trim().is_empty() || *n == 0)
                || allocations.values().copied().map(u64::from).sum::<u64>() > count
            {
                return Err(Error::Invalid(
                    "Printing assignments must fit the current deck.",
                ));
            }
        }
        Ok(())
    }

    pub fn export(&self, path: &Path, confirmed: bool) -> Result<(), Error> {
        let list = self.list()?;
        if !confirmed {
            return Err(Error::Invalid(EXPORT_WARNING));
        }
        store::export(path, list.text().as_bytes())
    }
}

pub const EXPORT_WARNING: &str = "Plain text keeps only main and sideboard quantities and names. The title, folder, printing choices and display order stay in your library.";

/// Preserve the engine's exact codec and line numbers. Exclude row decorations
/// it would otherwise silently interpret as part of the published card name.
pub fn parse_import(input: &str) -> Result<Deck, ImportError> {
    let parsed = Deck::parse(input);
    for (i, line) in input.trim_start_matches('\u{feff}').lines().enumerate() {
        if matches!(parsed, Err(ImportError::Syntax { line, .. }) if line <= i) {
            break;
        }
        let row = line.trim();
        if row.starts_with('#') || row.starts_with("//") {
            continue;
        }
        let unsupported = |text: &str| ImportError::Syntax {
            line: i + 1,
            message: text.into(),
        };
        if row.to_ascii_lowercase().starts_with("https://")
            || row.to_ascii_lowercase().starts_with("http://")
        {
            return Err(unsupported(
                "URL import is unavailable. Paste MTGO or Goldfish text.",
            ));
        }
        let mut fields = row.split_whitespace().rev();
        let last = fields.next().unwrap_or_default();
        let set = fields.next().unwrap_or_default();
        if (set.starts_with('(')
            && set.ends_with(')')
            && last.starts_with(|c: char| c.is_ascii_digit()))
            || (last.starts_with('[') && last.ends_with(']'))
        {
            return Err(unsupported(
                "Remove the Arena or printing suffix and keep quantity and name.",
            ));
        }
    }
    parsed
}

#[cfg(test)]
mod tests;
