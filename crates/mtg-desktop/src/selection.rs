//! Load and validate immutable match inputs before a native session starts.
//! Catalog flags remain explicit input evidence, never inferred from definitions.
use mtg_cards::{Card, Catalog, Deck};
use mtg_core::Player;
use mtg_desktop::deck_document::{DeckDocument, Id, parse_import};
use mtg_policy::match_play::Plan;
use mtg_runner::{
    matches::{Config, Setup},
    session::{Control, Session},
};
use serde::de::{self, DeserializeSeed, MapAccess, Visitor};
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashSet},
    fmt,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct DeckFiles {
    pub human_deck: PathBuf,
    pub opponent_deck: PathBuf,
    pub catalog: PathBuf,
    pub bot_plan: Option<PathBuf>,
    pub human: Player,
    pub seed: u64,
}
#[derive(Debug, Clone)]
pub struct InputFile {
    pub role: &'static str,
    pub path: PathBuf,
    pub sha256: String,
}
#[derive(Debug, Clone)]
pub struct InputDocument {
    pub role: &'static str,
    pub id: Id,
    pub title: String,
    pub revision: u64,
    pub sha256: String,
}
#[derive(Debug, Default, Clone)]
struct Sources {
    files: Vec<InputFile>,
    documents: Vec<InputDocument>,
}
/// Construction is restricted to successful admission. Files are not reread when
/// starting a session. Runtime admission still repeats against this owned catalog.
#[derive(Debug)]
pub struct Prepared {
    config: Config,
    catalog: Option<Catalog>,
    human: Player,
    sources: Sources,
}
impl Prepared {
    /// Inert review data for the selector baseline. Never run admission or start a session.
    #[cfg(all(test, feature = "gui-tests"))]
    pub(crate) fn preview(human: Player) -> Self {
        let text = include_str!("../../../fixtures/matches/forest-creatures.json");
        Self {
            config: serde_json::from_str(text).unwrap(),
            catalog: None,
            human,
            sources: Sources {
                files: vec![InputFile {
                    role: "Development fixture",
                    path: "fixtures/matches/forest-creatures.json".into(),
                    sha256: format!("{:x}", Sha256::digest(text)),
                }],
                ..Default::default()
            },
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }
    pub fn human(&self) -> Player {
        self.human
    }
    pub fn is_development(&self) -> bool {
        self.catalog.is_none()
    }
    pub fn files(&self) -> &[InputFile] {
        &self.sources.files
    }
    pub fn documents(&self) -> &[InputDocument] {
        &self.sources.documents
    }
    pub fn oracle_id(&self, name: &str) -> Option<&str> {
        self.catalog.as_ref()?.cards.get(name)?.oracle_id.as_deref()
    }
    pub(crate) fn into_parts(self) -> (Config, Option<Catalog>, Player) {
        (self.config, self.catalog, self.human)
    }
}

fn read(path: &Path, role: &'static str, files: &mut Vec<InputFile>) -> Result<String, String> {
    let fail = |e| format!("{role} ({}): {e}", path.display());
    if path.as_os_str().is_empty() {
        return Err(format!("{role}: choose a file in Advanced inputs."));
    }
    use std::{io::Read, os::unix::fs::OpenOptionsExt};
    let mut source = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| fail(e.to_string()))?;
    let metadata = source.metadata().map_err(|e| fail(e.to_string()))?;
    if !metadata.is_file() {
        return Err(fail("choose a regular file".into()));
    }
    let mut bytes = Vec::with_capacity(usize::try_from(metadata.len()).unwrap_or(0));
    source
        .read_to_end(&mut bytes)
        .map_err(|e| fail(e.to_string()))?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let text = String::from_utf8(bytes).map_err(|e| fail(format!("expected UTF-8 text: {e}")))?;
    files.push(InputFile {
        role,
        path: path.to_path_buf(),
        sha256: hash,
    });
    Ok(text)
}

pub fn decks(request: DeckFiles) -> Result<Prepared, String> {
    from_sources(request, [None, None])
}

pub fn inspect_file(path: &Path, role: &'static str) -> Result<Deck, String> {
    read_deck(path, role, None, &mut Sources::default())
}

fn read_deck(
    path: &Path,
    role: &'static str,
    doc: Option<DeckDocument>,
    sources: &mut Sources,
) -> Result<Deck, String> {
    if let Some(doc) = doc {
        if doc.revision == 0 {
            return Err(format!("{role}: save the draft first."));
        }
        let list = doc.list().map_err(|e| format!("{role}: {e}"))?;
        let sha256 = format!("{:x}", Sha256::digest(list.text()));
        sources.documents.push(InputDocument {
            role,
            id: doc.id,
            title: doc.title,
            revision: doc.revision,
            sha256,
        });
        Ok(doc.deck)
    } else {
        let text = read(path, role, &mut sources.files)?;
        parse_import(&text)
            .map_err(|e| format!("{role}: {e}. Correct the source deck file and load again."))
    }
}

struct BorrowedStr<'de>(Cow<'de, str>);
impl<'de> serde::Deserialize<'de> for BorrowedStr<'de> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct StrVisitor;
        impl<'de> Visitor<'de> for StrVisitor {
            type Value = BorrowedStr<'de>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a string")
            }
            fn visit_borrowed_str<E: de::Error>(self, v: &'de str) -> Result<Self::Value, E> {
                Ok(BorrowedStr(Cow::Borrowed(v)))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(BorrowedStr(Cow::Owned(v.to_owned())))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(BorrowedStr(Cow::Owned(v)))
            }
        }
        deserializer.deserialize_str(StrVisitor)
    }
}

struct FilteredCardsSeed<'a>(&'a HashSet<&'a str>);
impl<'de, 'a> DeserializeSeed<'de> for FilteredCardsSeed<'a> {
    type Value = BTreeMap<String, Card>;
    fn deserialize<D: serde::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<Self::Value, D::Error> {
        struct CardsVisitor<'a>(&'a HashSet<&'a str>);
        impl<'de, 'a> Visitor<'de> for CardsVisitor<'a> {
            type Value = BTreeMap<String, Card>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a map of card names to catalog card records")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut cards = BTreeMap::new();
                while let Some(key) = map.next_key::<BorrowedStr<'de>>()? {
                    if self.0.contains(key.0.as_ref()) {
                        let card = map.next_value::<Card>()?;
                        cards.insert(key.0.into_owned(), card);
                    } else {
                        let _ = map.next_value::<de::IgnoredAny>()?;
                    }
                }
                Ok(cards)
            }
        }
        deserializer.deserialize_map(CardsVisitor(self.0))
    }
}

struct FilteredCatalogSeed<'a>(&'a HashSet<&'a str>);
impl<'de, 'a> DeserializeSeed<'de> for FilteredCatalogSeed<'a> {
    type Value = Catalog;
    fn deserialize<D: serde::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<Self::Value, D::Error> {
        struct CatalogVisitor<'a>(&'a HashSet<&'a str>);
        impl<'de, 'a> Visitor<'de> for CatalogVisitor<'a> {
            type Value = Catalog;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("struct Catalog")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut cards = None;
                while let Some(key) = map.next_key::<BorrowedStr<'de>>()? {
                    match key.0.as_ref() {
                        "cards" => {
                            if cards.is_some() {
                                return Err(de::Error::duplicate_field("cards"));
                            }
                            cards = Some(map.next_value_seed(FilteredCardsSeed(self.0))?);
                        }
                        other => return Err(de::Error::unknown_field(other, &["cards"])),
                    }
                }
                let cards = cards.ok_or_else(|| de::Error::missing_field("cards"))?;
                let catalog = Catalog { cards };
                // Compile-time check: if `Catalog` gains fields, update this visitor too.
                let Catalog { cards: _ } = &catalog;
                Ok(catalog)
            }
        }
        deserializer.deserialize_struct("Catalog", &["cards"], CatalogVisitor(self.0))
    }
}

/// Stream-deserialize a play admission catalog, keeping only entries needed by
/// the two decks while still validating overall JSON syntax and Catalog schema.
fn deserialize_filtered_catalog(
    text: &str,
    needed: &HashSet<&str>,
) -> Result<Catalog, serde_json::Error> {
    let mut de = serde_json::Deserializer::from_str(text);
    let catalog = FilteredCatalogSeed(needed).deserialize(&mut de)?;
    de.end()?;
    Ok(catalog)
}

/// Inputs are ordered by role, independently of the chosen starting seat.
/// A saved document supersedes only the matching role's file path.
pub fn from_sources(
    request: DeckFiles,
    [yours, theirs]: [Option<DeckDocument>; 2],
) -> Result<Prepared, String> {
    let mut sources = Sources::default();
    let lists = [
        read_deck(&request.human_deck, "Your deck", yours, &mut sources),
        read_deck(
            &request.opponent_deck,
            "Opponent deck",
            theirs,
            &mut sources,
        ),
    ];
    let needed: HashSet<&str> = lists
        .iter()
        .flatten()
        .flat_map(|deck| {
            deck.main
                .keys()
                .chain(deck.sideboard.keys())
                .map(String::as_str)
        })
        .collect();
    let catalog = read(&request.catalog, "Card catalog", &mut sources.files).and_then(|text| {
        deserialize_filtered_catalog(&text, &needed).map_err(|e| {
            format!("Card catalog: expected a play admission catalog with a cards map, not raw Oracle metadata: {e}")
        })
    });
    let plan = match request.bot_plan {
        Some(path) => read(&path, "Bot sideboard plan", &mut sources.files).and_then(|text| {
            serde_json::from_str::<Plan>(&text)
                .map_err(|e| format!("Bot sideboard plan: invalid plan JSON: {e}"))
        }),
        None => Ok(Plan::default()),
    };
    admit(lists, catalog, plan, request.human, request.seed, sources)
}

/// Validate both roles even if a different input failed. Admission is pure:
/// no paths, mutable library handles, or UI state are read by this function.
fn admit(
    lists: [Result<Deck, String>; 2],
    catalog: Result<Catalog, String>,
    plan: Result<Plan, String>,
    human: Player,
    seed: u64,
    sources: Sources,
) -> Result<Prepared, String> {
    let mut errors = Vec::new();
    let definitions = crate::worker_process::cached_turn_scenario_definitions();
    for (role, list) in ["Your deck", "Opponent deck"].into_iter().zip(&lists) {
        match list {
            Err(error) => errors.push(error.clone()),
            Ok(deck) => {
                if let Ok(ref catalog) = catalog
                    && let Err(error) = deck.validate_for_play(catalog)
                {
                    errors.push(format!("{role}: {error}"));
                }
                for name in deck.main.keys().chain(deck.sideboard.keys()) {
                    if !definitions
                        .get(name)
                        .is_some_and(mtg_runner::matches::is_deck_definition)
                    {
                        errors.push(format!("{role}: {name}: no supported game definition"));
                    }
                }
            }
        }
    }
    if let Err(e) = &catalog {
        errors.push(e.clone());
    }
    if let Err(e) = &plan {
        errors.push(e.clone());
    }
    if let (Ok(plan), Ok(deck)) = (&plan, &lists[1])
        && let Err(e) = validate_plan(plan, deck)
    {
        errors.push(e);
    }
    if !errors.is_empty() {
        errors.push("Decks were not admitted. Correct the inputs and load again.".into());
        return Err(errors.join("\n"));
    }
    let catalog = catalog?;
    let plan = plan?;
    let [yours, theirs] = lists;
    let mut decks = [yours?, theirs?];
    if human == Player::Two {
        decks.swap(0, 1);
    }
    let mut plans = [Plan::default(), Plan::default()];
    plans[human.opponent().index()] = plan;
    let config = Config {
        setup: Setup {
            decks,
            first_chooser: human,
            seed,
        },
        plans,
        max_games: 10,
        max_decisions: 10_000,
        work_per_decision: 10_000,
    };
    Session::new(config.clone(), &catalog, definitions, [Control::Human; 2])
        .map_err(|e| format!("Match cannot start: {e}"))?;
    Ok(Prepared {
        config,
        catalog: Some(catalog),
        human,
        sources,
    })
}

/// Validate each rule's registered pool exchange, including rules whose trigger
/// has not been seen yet. The policy still decides which rule applies in play.
fn validate_plan(plan: &Plan, deck: &Deck) -> Result<(), String> {
    for (index, rule) in plan.rules.iter().enumerate() {
        let mut main = deck.main.clone();
        let fail = |e: &str| format!("Bot sideboard plan, rule {}: {e}", index + 1);
        for (name, count) in &rule.take_out {
            let n = main
                .get_mut(name)
                .ok_or_else(|| fail(&format!("{name} is absent from the registered main deck")))?;
            if *count == 0 || *count > *n {
                return Err(fail(&format!("invalid removal quantity for {name}")));
            }
            *n -= count;
        }
        main.retain(|_, n| *n > 0);
        for (name, count) in &rule.bring_in {
            if *count == 0 || *count > deck.sideboard.get(name).copied().unwrap_or(0) {
                return Err(fail(&format!(
                    "{name} is unavailable in that sideboard quantity"
                )));
            }
            let n = main.entry(name.clone()).or_default();
            *n = n
                .checked_add(*count)
                .ok_or_else(|| fail("quantity overflow"))?;
        }
        deck.sideboarded(main).map_err(|e| fail(&e.to_string()))?;
    }
    Ok(())
}

pub fn development(path: PathBuf, human: Player) -> Result<Prepared, String> {
    let mut files = vec![];
    let config: Config = serde_json::from_str(&read(&path, "Development fixture", &mut files)?)
        .map_err(|e| format!("Development fixture: invalid match JSON: {e}"))?;
    development_inputs(
        config,
        human,
        Sources {
            files,
            ..Default::default()
        },
    )
}

fn development_inputs(config: Config, human: Player, sources: Sources) -> Result<Prepared, String> {
    let definitions = crate::worker_process::cached_turn_scenario_definitions();
    Session::development(config.clone(), definitions, [Control::Human; 2])
        .map_err(|e| format!("Development fixture cannot start: {e}"))?;
    for (plan, deck) in config.plans.iter().zip(&config.setup.decks) {
        validate_plan(plan, deck)?;
    }
    Ok(Prepared {
        config,
        catalog: None,
        human,
        sources,
    })
}

/// Frozen inputs only. There is no transition from a registration to a
/// worker without validating a fresh Prepared value first.
#[cfg(feature = "gui")]
pub(crate) struct Registration {
    pub config: Config,
    pub human: Player,
    catalog: Option<Catalog>,
    sources: Sources,
}

#[cfg(feature = "gui")]
impl Registration {
    pub fn from_review(ready: &Prepared) -> Self {
        Self {
            config: ready.config.clone(),
            human: ready.human,
            catalog: ready.catalog.clone(),
            sources: ready.sources.clone(),
        }
    }

    pub fn fixture(config: Config, human: Player) -> Self {
        Self {
            config,
            human,
            catalog: None,
            sources: Sources::default(),
        }
    }

    pub fn revalidate(&self, seed: u64) -> Result<Prepared, String> {
        let human = self.human;
        if let Some(catalog) = &self.catalog {
            let lists = [human, human.opponent()]
                .map(|seat| Ok(self.config.setup.decks[seat.index()].clone()));
            let plan = self.config.plans[human.opponent().index()].clone();
            admit(
                lists,
                Ok(catalog.clone()),
                Ok(plan),
                human,
                seed,
                self.sources.clone(),
            )
        } else {
            let mut config = self.config.clone();
            config.setup.seed = seed;
            development_inputs(config, human, self.sources.clone())
        }
    }
}
