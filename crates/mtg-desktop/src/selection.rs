//! Load and validate immutable match inputs before a native session starts.
//! Catalog flags remain explicit input evidence, never inferred from definitions.
use mtg_cards::{Catalog, Deck};
use mtg_core::Player;
use mtg_policy::match_play::Plan;
use mtg_runner::{
    matches::{Config, Setup},
    session::{Control, Session},
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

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
/// Construction is restricted to successful admission. Files are not reread when
/// starting a session. Runtime admission still repeats against this owned catalog.
#[derive(Debug)]
pub struct Prepared {
    config: Config,
    catalog: Option<Catalog>,
    human: Player,
    files: Vec<InputFile>,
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
            files: vec![InputFile {
                role: "Development fixture",
                path: "fixtures/matches/forest-creatures.json".into(),
                sha256: format!("{:x}", Sha256::digest(text)),
            }],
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
        &self.files
    }
    pub(crate) fn into_parts(self) -> (Config, Option<Catalog>, Player) {
        (self.config, self.catalog, self.human)
    }
}

fn read(path: &Path, role: &'static str, files: &mut Vec<InputFile>) -> Result<String, String> {
    let fail = |e| format!("{role} ({}): {e}", path.display());
    let metadata = std::fs::metadata(path).map_err(|e| fail(e.to_string()))?;
    if !metadata.is_file() {
        return Err(fail("choose a regular file".into()));
    }
    let bytes = std::fs::read(path).map_err(|e| fail(e.to_string()))?;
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
    let mut files = vec![];
    let parse = |text: &str, role: &str| {
        Deck::parse(text)
            .map_err(|e| format!("{role}: {e}. Correct the source deck file and load again."))
    };
    let human = parse(
        &read(&request.human_deck, "Your deck", &mut files)?,
        "Your deck",
    )?;
    let opponent = parse(
        &read(&request.opponent_deck, "Opponent deck", &mut files)?,
        "Opponent deck",
    )?;
    let catalog: Catalog =
        serde_json::from_str(&read(&request.catalog, "Card catalog", &mut files)?)
            .map_err(|e| format!("Card catalog: expected a play admission catalog with a cards map, not raw Oracle metadata: {e}"))?;
    let errors: Vec<_> = [("Your deck", &human), ("Opponent deck", &opponent)]
        .into_iter()
        .filter_map(|(role, deck)| {
            deck.validate_for_play(&catalog)
                .err()
                .map(|e| format!("{role}: {e}"))
        })
        .collect();
    if !errors.is_empty() {
        return Err(format!(
            "{}\nDecks were not admitted. Correct illegal lists or use a catalog backed by completed card qualification.",
            errors.join("\n")
        ));
    }
    let plan = match request.bot_plan {
        Some(path) => serde_json::from_str::<Plan>(&read(&path, "Bot sideboard plan", &mut files)?)
            .map_err(|e| format!("Bot sideboard plan: invalid plan JSON: {e}"))?,
        None => Plan::default(),
    };
    validate_plan(&plan, &opponent)?;
    let mut decks = [human, opponent];
    if request.human == Player::Two {
        decks.swap(0, 1);
    }
    let mut plans = [Plan::default(), Plan::default()];
    plans[request.human.opponent().index()] = plan;
    let config = Config {
        setup: Setup {
            decks,
            first_chooser: request.human,
            seed: request.seed,
        },
        plans,
        max_games: 10,
        max_decisions: 10_000,
        work_per_decision: 10_000,
    };
    let definitions = mtg_cards::turn_scenario_definitions();
    Session::new(config.clone(), &catalog, &definitions, [Control::Human; 2])
        .map_err(|e| format!("Match cannot start: {e}"))?;
    Ok(Prepared {
        config,
        catalog: Some(catalog),
        human: request.human,
        files,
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
    let definitions = mtg_cards::turn_scenario_definitions();
    Session::development(config.clone(), &definitions, [Control::Human; 2])
        .map_err(|e| format!("Development fixture cannot start: {e}"))?;
    for (plan, deck) in config.plans.iter().zip(&config.setup.decks) {
        validate_plan(plan, deck)?;
    }
    Ok(Prepared {
        config,
        catalog: None,
        human,
        files,
    })
}
