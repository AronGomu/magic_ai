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

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    #[default]
    Decks,
    Development,
}
pub struct ClientApp {
    mode: Mode,
    human: Player,
    yours: String,
    opponent: String,
    catalog: String,
    plan: String,
    fixture: String,
    seed: String,
    pending: Option<Receiver<Result<Prepared, String>>>,
    prepared: Option<Prepared>,
    error: Option<String>,
    active: Option<PlayApp>,
    returning: bool,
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
            pending: None,
            prepared: None,
            error: None,
            active: None,
            returning: false,
        }
    }
}
impl ClientApp {
    pub fn development(config: Config, human: Player, ctx: &egui::Context) -> Self {
        Self {
            mode: Mode::Development,
            human,
            active: Some(PlayApp::development(config, human, ctx)),
            ..Self::default()
        }
    }
    pub fn match_app(&self) -> Option<&PlayApp> {
        self.active.as_ref()
    }
    pub fn is_loading(&self) -> bool {
        self.pending.is_some()
    }
    fn load(&mut self, ctx: &egui::Context) {
        self.prepared = None;
        self.error = None;
        let seed = match self.seed.trim().parse::<u64>() {
            Ok(seed) => seed,
            Err(_) if self.mode == Mode::Development => 0,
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
        let mode = self.mode;
        let fixture = self.fixture.clone();
        let human = self.human;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = match mode {
                Mode::Decks => selection::decks(request),
                Mode::Development => selection::development(fixture.into(), human),
            };
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub fn show(&mut self, root: &mut Ui) {
        if self.returning && self.active.as_ref().is_some_and(PlayApp::can_leave) {
            self.active = None;
            self.returning = false;
        }
        if let Some(app) = &mut self.active {
            egui::Panel::top("match-navigation").show(root, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(!self.returning, egui::Button::new("Choose another match"))
                        .clicked()
                    {
                        app.cancel();
                        self.returning = true;
                    }
                    if self.returning {
                        ui.label("Stopping the session before returning…");
                        ui.ctx()
                            .request_repaint_after(std::time::Duration::from_millis(20));
                    } else {
                        ui.weak("Returning cancels unfinished play. Save completed replays first.");
                    }
                });
            });
            app.show(root);
            return;
        }
        if let Some(rx) = &self.pending {
            let result = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    Some(Err("Input loader stopped. Load the files again.".into()))
                }
            };
            if let Some(result) = result {
                self.pending = None;
                match result {
                    Ok(prepared) => self.prepared = Some(prepared),
                    Err(error) => self.error = Some(error),
                }
            }
        }
        if self.selector(root) {
            self.active = Some(PlayApp::prepared(self.prepared.take().unwrap(), root.ctx()));
        }
    }

    fn selector(&mut self, root: &mut Ui) -> bool {
        let mut start = false;
        egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Magic AI — Choose a match");
                ui.label("Import text decks, review admission, then play against the compiled bot.");
                ui.label("Decks are edited in their source files outside this application.");
                ui.add_space(10.0);
                let mut changed = false;
                ui.add_enabled_ui(self.pending.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        changed |= ui.selectable_value(&mut self.mode, Mode::Decks, "Validated decks").changed();
                        changed |= ui.selectable_value(&mut self.mode, Mode::Development, "Development fixture").changed();
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Your seat");
                        changed |= ui.radio_value(&mut self.human, Player::One, "Player 1").changed();
                        changed |= ui.radio_value(&mut self.human, Player::Two, "Player 2").changed();
                    });
                    match self.mode {
                        Mode::Decks => {
                            ui.label("MTGO/Goldfish text: quantity and card name, with a Sideboard section or SB: rows.");
                            changed |= field(ui, "Your deck file", &mut self.yours, "/path/to/your-deck.txt");
                            changed |= field(ui, "Opponent deck file", &mut self.opponent, "/path/to/opponent.txt");
                            changed |= field(ui, "Card catalog", &mut self.catalog, "/path/to/catalog.json");
                            changed |= field(ui, "Bot sideboard plan (optional)", &mut self.plan, "/path/to/plan.json");
                            ui.weak("Without a plan, the bot keeps its registered deck between games and chooses to play first.");
                            changed |= field(ui, "Seed", &mut self.seed, "1");
                            ui.label("Admission requires known Oracle identities, verified Legacy legality, validated implementations, legal deck sizes and available game definitions.");
                            ui.weak("This development build does not yet ship a qualified play catalog. Raw Oracle metadata is not a play admission catalog.");
                        }
                        Mode::Development => {
                            ui.colored_label(Color32::GOLD, "Development fixtures do not establish deck legality or complete card qualification.");
                            changed |= field(ui, "Match fixture file", &mut self.fixture, "/path/to/match.json");
                            ui.weak("The fixture supplies both decks, seed, bot plans and deterministic work limits.");
                        }
                    }
                    if changed {
                        self.prepared = None;
                        self.error = None;
                    }
                    if ui.button("Load and validate").clicked() {
                        self.load(ui.ctx());
                    }
                });
                if self.pending.is_some() {
                    ui.spinner();
                    ui.label("Loading and checking match inputs…");
                }
                if let Some(error) = &self.error {
                    ui.separator();
                    ui.colored_label(Color32::LIGHT_RED, "Match not admitted");
                    for line in error.split(['\n', ';']) {
                        ui.label(line.trim());
                    }
                }
                if let Some(prepared) = &self.prepared {
                    ui.separator();
                    ui.heading(if prepared.is_development() { "Development fixture ready" } else { "Decks passed catalog admission" });
                    ui.label(format!("Seed {} · Human: Player {} · First choice: Player {}", prepared.config().setup.seed, prepared.human().index()+1, prepared.config().setup.first_chooser.index()+1));
                    ui.label("Review the loaded lists. Start uses these exact contents; load again to pick up file changes.");
                    for player in [prepared.human(), prepared.human().opponent()] {
                        let deck = &prepared.config().setup.decks[player.index()];
                        let role = if player == prepared.human() { "Your deck" } else { "Opponent deck" };
                        ui.collapsing(format!("{role}: {} main / {} sideboard", deck.main.values().map(|n|u64::from(*n)).sum::<u64>(), deck.sideboard.values().map(|n|u64::from(*n)).sum::<u64>()), |ui| {
                            for (name, count) in &deck.main { ui.label(format!("{count} {name}")); }
                            ui.label("Sideboard");
                            for (name, count) in &deck.sideboard { ui.label(format!("{count} {name}")); }
                        });
                    }
                    ui.collapsing("Loaded files", |ui| {
                        for file in prepared.files() {
                            ui.label(format!("{}: {}", file.role, file.path.display()));
                            ui.monospace(&file.sha256);
                        }
                    });
                    start = ui.button(if prepared.is_development() { "Start development match" } else { "Start match" }).clicked();
                }
            });
        });
        start
    }
}
fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> bool {
    let label = ui.label(label);
    ui.add(
        egui::TextEdit::singleline(value)
            .desired_width(650.0)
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
