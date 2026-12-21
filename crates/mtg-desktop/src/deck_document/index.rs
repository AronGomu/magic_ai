//! Offline search. An Oracle entry describes a card. It grants no play rights.
use flate2::read::GzDecoder;
use mtg_cards::{Card, Catalog};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, BufRead, BufReader},
    sync::{
        Arc, OnceLock,
        mpsc::{self, Receiver},
    },
};

#[derive(Debug, Deserialize)]
pub struct Face {
    pub name: String,
    pub type_line: Option<String>,
    pub mana_cost: Option<String>,
    pub oracle_text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CardInfo {
    pub oracle_id: String,
    pub layout: String,
    pub name: String,
    pub type_line: Option<String>,
    pub mana_cost: Option<String>,
    pub oracle_text: Option<String>,
    pub rarity: Option<String>,
    pub colors: Option<Vec<String>>,
    pub cmc: Option<f32>,
    #[serde(default)]
    pub card_faces: Vec<Face>,
}

pub struct CardIndex {
    names: Vec<(String, String)>,
    by_name: BTreeMap<String, String>,
    by_id: BTreeMap<String, CardInfo>,
    defined: BTreeSet<String>,
    pub metadata_error: Option<String>,
}

impl CardIndex {
    /// Build in a background thread. The UI only polls the receiver and looks
    /// up existing entries. Wake the frame loop after sending the index.
    pub fn spawn(wake: impl FnOnce() + Send + 'static) -> io::Result<Receiver<Arc<Self>>> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("card-index".into())
            .spawn(move || {
                let bytes =
                    include_bytes!("../../../../data/oracle/oracle-cards-20261114220204.jsonl.gz");
                static INDEX: OnceLock<Arc<CardIndex>> = OnceLock::new();
                let index = INDEX
                    .get_or_init(|| {
                        Arc::new(Self::build(BufReader::new(GzDecoder::new(&bytes[..]))))
                    })
                    .clone();
                if tx.send(index).is_ok() {
                    wake();
                }
            })?;
        Ok(rx)
    }

    fn build(input: impl BufRead) -> Self {
        let mut names = mtg_cards::nameable_card_names().clone();
        let mut published = BTreeMap::new();
        let mut faces = BTreeMap::new();
        let mut by_id = BTreeMap::new();
        let mut metadata_error = None;
        for row in input.lines() {
            let info: CardInfo =
                match row.and_then(|s| serde_json::from_str(&s).map_err(io::Error::other)) {
                    Ok(card) => card,
                    Err(err) => {
                        metadata_error = Some(format!("Incomplete card metadata. {err}"));
                        break;
                    }
                };
            // Match tools/build_card_names.py. Inserts and tokens can repeat a
            // real face name but do not describe the corresponding deck card.
            if matches!(
                info.layout.as_str(),
                "token" | "double_faced_token" | "emblem" | "art_series" | "front_card"
            ) {
                continue;
            }
            names.insert(info.name.clone());
            let record = |map: &mut BTreeMap<String, Option<String>>, name: &str| {
                map.entry(name.to_owned())
                    .and_modify(|entry| {
                        if entry.as_ref() != Some(&info.oracle_id) {
                            *entry = None;
                        }
                    })
                    .or_insert_with(|| Some(info.oracle_id.clone()));
            };
            record(&mut published, &info.name);
            for face in &info.card_faces {
                record(&mut faces, &face.name);
            }
            by_id.insert(info.oracle_id.clone(), info);
        }
        // Lightning Bolt is also a face of another card. Prefer the whole
        // name. Ambiguous names require a catalog identity to show metadata.
        faces.extend(published);
        let by_name = faces
            .into_iter()
            .filter_map(|(name, id)| id.map(|id| (name, id)))
            .collect();
        let defined = mtg_cards::turn_scenario_definitions()
            .iter()
            .filter(|(_, definition)| mtg_runner::matches::is_deck_definition(definition))
            .map(|(name, _)| name.clone())
            .collect();
        Self {
            names: names
                .into_iter()
                .map(|name| (name.to_lowercase(), name))
                .collect(),
            by_name,
            by_id,
            defined,
            metadata_error,
        }
    }

    /// Keep exact spellings in the payload. Prefix matches precede substrings.
    pub fn suggestions(&self, query: &str, limit: usize) -> Vec<&str> {
        let folded = query.trim().to_lowercase();
        if folded.is_empty() {
            return Vec::new();
        }
        let matches = |prefix| {
            let folded = &folded;
            self.names.iter().filter_map(move |(key, name)| {
                (key.starts_with(folded) == prefix && key.contains(folded)).then_some(name.as_str())
            })
        };
        matches(true).chain(matches(false)).take(limit).collect()
    }

    pub fn info(&self, name: &str) -> Option<&CardInfo> {
        self.by_id.get(self.by_name.get(name)?)
    }

    /// Prefer an explicit identity when consulting the selected play catalog.
    /// A catalog alias may have no entry in the public naming list.
    pub fn lookup<'a>(&'a self, name: &str, catalog: Option<&'a Catalog>) -> Lookup<'a> {
        let verdict = catalog.and_then(|c| c.cards.get(name));
        let metadata = match verdict.and_then(|v| v.oracle_id.as_ref()) {
            Some(id) => self.by_id.get(id),
            None => self.info(name),
        };
        Lookup {
            metadata,
            verdict,
            defined: self.defined.contains(name),
        }
    }
}

pub struct Lookup<'a> {
    pub metadata: Option<&'a CardInfo>,
    pub verdict: Option<&'a Card>,
    pub defined: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_names_survive_missing_metadata() {
        let index = CardIndex::build(&b"bad metadata"[..]);
        assert!(index.metadata_error.is_some());
        assert_eq!(index.suggestions(" lightning bOlT ", 1), ["Lightning Bolt"]);
        let forest = index.lookup("Forest", None);
        assert!(forest.defined);
        assert!(forest.metadata.is_none() && forest.verdict.is_none());
    }
}
