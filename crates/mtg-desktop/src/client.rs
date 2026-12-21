//! Native match selection. File I/O/admission run off the UI thread; starting
//! consumes the exact reviewed snapshot and returning waits for worker shutdown.
use crate::{
    play::PlayApp,
    selection::{self, DeckFiles, Prepared},
};
use eframe::egui::{self, Color32, Ui};
use mtg_core::Player;
use mtg_runner::matches::Config;
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[cfg(all(test, feature = "gui-tests"))]
mod baseline;
mod library;
mod sample;
mod settings;
mod setup;
mod shell;
use shell::{Route, Shell};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    #[default]
    Decks,
    Development,
}
type Validation = (u64, Result<Prepared, String>);
pub struct ClientApp {
    generation: u64,
    mode: Mode,
    human: Player,
    yours: String,
    opponent: String,
    catalog: String,
    plan: String,
    fixture: String,
    seed: String,
    pending: Option<Receiver<Validation>>,
    prepared: Option<Prepared>,
    error: Option<String>,
    active: Option<PlayApp>,
    original: Option<std::sync::Arc<selection::Registration>>,
    shell: Shell,
    library: library::Browser,
}
impl Default for ClientApp {
    fn default() -> Self {
        let bundled_fixture = std::env::current_exe().ok().and_then(|exe| {
            let path = exe
                .parent()?
                .join("../share/magic-ai/forest-creatures.json");
            path.is_file().then(|| path.display().to_string())
        });
        Self {
            mode: Mode::Decks,
            human: Player::One,
            yours: String::new(),
            opponent: String::new(),
            catalog: String::new(),
            plan: String::new(),
            fixture: bundled_fixture
                .unwrap_or_else(|| "fixtures/matches/featured-izzet-mirror.json".into()),
            seed: "1".into(),
            generation: 0,
            pending: None,
            prepared: None,
            error: None,
            active: None,
            original: None,
            shell: Shell::default(),
            library: library::Browser::default(),
        }
    }
}
impl ClientApp {
    pub fn development(config: Config, human: Player, ctx: &egui::Context) -> Self {
        Self {
            mode: Mode::Development,
            human,
            original: Some(std::sync::Arc::new(selection::Registration::fixture(
                config.clone(),
                human,
            ))),
            active: Some(PlayApp::development(config, human, ctx)),
            shell: Shell::playing(),
            ..Self::default()
        }
    }
    pub fn match_app(&self) -> Option<&PlayApp> {
        self.active.as_ref()
    }
    pub fn is_loading(&self) -> bool {
        self.pending.is_some()
    }
    fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.pending = None;
        self.prepared = None;
        self.library.clear_previews();
        self.error = None;
    }

    fn load(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() || self.active.is_some() {
            return;
        }
        self.invalidate();
        let generation = self.generation;
        let documents = self.library.choices.clone();
        let seed = match self.seed.trim().parse::<u64>() {
            Ok(seed) => seed,
            Err(_) if self.mode == Mode::Development && self.original.is_none() => 0,
            Err(_) => {
                self.error =
                    Some("Seed must be a whole number from 0 to 18446744073709551615.".into());
                return;
            }
        };
        let request = DeckFiles {
            human_deck: self.yours.clone().into(),
            opponent_deck: self.opponent.clone().into(),
            catalog: self.catalog.clone().into(),
            bot_plan: (!self.plan.trim().is_empty()).then(|| self.plan.clone().into()),
            human: self.human,
            seed,
        };
        let original = self.original.clone();
        let mode = self.mode;
        let fixture = self.fixture.clone();
        let human = self.human;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = if let Some(registered) = original {
                registered.revalidate(seed)
            } else {
                match mode {
                    Mode::Decks => selection::from_sources(request, documents),
                    Mode::Development => selection::development(fixture.into(), human),
                }
            };
            let _ = tx.send((generation, result));
            ctx.request_repaint();
        });
    }
    fn accept_validation(&mut self, (generation, result): Validation) {
        if self.generation != generation || self.pending.is_none() {
            return;
        }
        self.pending = None;
        match result {
            Ok(prepared) => self.prepared = Some(prepared),
            Err(error) => self.error = Some(error),
        }
    }

    fn setup(&mut self, root: &mut Ui) {
        let checking = self.pending.is_some();
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(reply) => self.accept_validation(reply),
                Err(TryRecvError::Disconnected) => self.accept_validation((
                    self.generation,
                    Err("Input loader stopped. Load the inputs again.".into()),
                )),
                Err(TryRecvError::Empty) => (),
            }
        }
        self.shell.route = if self.prepared.is_some() {
            Route::Review
        } else {
            Route::Setup
        };
        if self.selector(root, checking && self.pending.is_none())
            && self.shell.route == Route::Review
            && let Some(prepared) = self.prepared.take()
        {
            self.shell.route = Route::Playing;
            self.original = Some(std::sync::Arc::new(selection::Registration::from_review(
                &prepared,
            )));
            self.active = Some(PlayApp::prepared(prepared, root.ctx()));
        }
    }
}

fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> bool {
    let label = ui.label(label);
    ui.add(
        egui::TextEdit::singleline(value)
            .desired_width(650.0_f32.min(ui.available_width()))
            .hint_text(hint)
            .background_color(Color32::from_rgb(25, 35, 40)),
    )
    .labelled_by(label.id)
    .changed()
}
impl eframe::App for ClientApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
