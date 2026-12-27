//! Native live board. The worker alone owns the engine and calls bot policies.
use crate::{
    decisions::{Form, Intent},
    live::{Command, State, Update, Worker, sealed},
    ui::{
        ReplayApp, archive,
        board::{self, Board, BoardState, History, Regions},
    },
};
use eframe::egui::{self, Color32, Ui};
use mtg_core::{Player, game::Definitions};
use mtg_runner::{
    matches::Config,
    session::{Control, Status},
};

#[path = "play/decision.rs"]
mod decision;
#[path = "play/passing.rs"]
mod passing;

struct Pending {
    serial: u64,
    editing: bool,
    export: Option<std::path::PathBuf>,
}

// An ordinary build has exactly one source. In the baseline a frame has no
// connection to a process and commands cannot escape the test receiver.
enum Source {
    Live(Worker),
    #[cfg(all(test, feature = "gui-tests"))]
    Baseline(std::sync::mpsc::Sender<Command>),
}

pub struct PlayApp {
    source: Source,
    update: Update,
    definitions: Definitions,
    human: Player,
    development: bool,
    inspect: bool,
    pending: Option<Pending>,
    cancelling: bool,
    decision: decision::Decision,
    passing: passing::Passing,
    editing_text: bool,
    board: BoardState,
    history: History,
    error: Option<String>,
    output: String,
    replay: Option<ReplayApp>,
    history_root: Option<std::path::PathBuf>,
    published: Option<archive::Entry>,
    indexing: Option<archive::Job<()>>,
    index_error: Option<String>,
}
impl PlayApp {
    pub fn development(config: Config, human: Player, ctx: &egui::Context) -> Self {
        let wake = ctx.clone();
        let worker = Worker::development(config, human, move || wake.request_repaint());
        Self::new(worker, human, true)
    }
    pub fn prepared(prepared: crate::selection::Prepared, ctx: &egui::Context) -> Self {
        let human = prepared.human();
        let development = prepared.is_development();
        let wake = ctx.clone();
        let worker = Worker::prepared(prepared, move || wake.request_repaint());
        Self::new(worker, human, development)
    }
    fn new(worker: Worker, human: Player, development: bool) -> Self {
        let update = worker.snapshot();
        Self::from_update(Source::Live(worker), update, human, development)
    }
    #[cfg(all(test, feature = "gui-tests"))]
    pub(crate) fn baseline(
        update: Update,
        human: Player,
        sent: std::sync::mpsc::Sender<Command>,
    ) -> Self {
        let mut app = Self::from_update(Source::Baseline(sent), update, human, true);
        app.error = app.update.error.clone();
        app
    }
    fn from_update(source: Source, update: Update, human: Player, development: bool) -> Self {
        let mut update = update;
        // Publication is accepted only in reply to this instance's own command.
        update.saved = None;
        update.saved_sha256 = None;
        if update.frame.as_ref().is_some_and(sealed) {
            update.inspection = None;
        }
        let mut history = History::default();
        history.live(human, None, update.frame.as_ref(), update.sequence > 1);
        Self {
            history,
            source,
            update,
            definitions: crate::worker_process::cached_turn_scenario_definitions().clone(),
            human,
            development,
            inspect: false,
            pending: None,
            cancelling: false,
            decision: Default::default(),
            passing: Default::default(),
            editing_text: false,
            board: Default::default(),
            error: None,
            output: String::new(),
            replay: None,
            history_root: None,
            published: None,
            indexing: None,
            index_error: None,
        }
    }
    /// Test-only shell around an already running real process. Does not inject
    /// Session state, frames, revisions or responses.
    #[cfg(all(test, feature = "gui-tests"))]
    #[allow(dead_code)] // Used by the exact-source integration shell, not lib unit tests.
    pub(crate) fn siege_test_worker(worker: Worker, human: Player) -> Self {
        Self::new(worker, human, true)
    }
    #[cfg(feature = "gui-tests")]
    pub fn set_history_directory(&mut self, root: std::path::PathBuf) {
        self.history_root = Some(root);
    }

    pub fn update(&self) -> &Update {
        &self.update
    }
    fn worker(&self) -> Option<&Worker> {
        match &self.source {
            Source::Live(worker) => Some(worker),
            #[cfg(all(test, feature = "gui-tests"))]
            Source::Baseline(_) => None,
        }
    }
    pub fn cancel(&mut self) {
        self.cancel_pass();
        self.cancelling = true;
        self.inspect = false;
        self.board = Default::default();
        self.history = History::default();
        self.pending = None;
        self.decision = Default::default();
        self.editing_text = false;
        self.replay = None;
        if let Some(worker) = self.worker() {
            worker.cancel();
            self.receive();
        }
    }
    pub fn is_stopped(&self) -> bool {
        self.worker().is_none_or(Worker::is_stopped)
    }
    pub fn can_leave(&self) -> bool {
        self.worker().is_none_or(Worker::can_leave)
    }
    pub fn is_busy(&self) -> bool {
        self.pending.is_some()
            || self.indexing.is_some()
            || (self.cancelling && matches!(self.update.state, State::Starting | State::Running))
    }
    fn send(&mut self, command: Command) {
        self.cancel_pass();
        if self.pending.is_some() || self.cancelling {
            return;
        }
        let editing = matches!(command, Command::EditPayment { .. });
        let export = if let Command::Save(ref path) = command {
            Some(path.clone())
        } else {
            None
        };
        self.error = None;
        let result = match &self.source {
            Source::Live(worker) => worker.send(command),
            #[cfg(all(test, feature = "gui-tests"))]
            Source::Baseline(sent) => {
                sent.send(command).unwrap();
                Ok(self.update.acknowledged + 1)
            }
        };
        match result {
            Ok(serial) => {
                self.pending = Some(Pending {
                    serial,
                    editing,
                    export,
                })
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn receive(&mut self) {
        let update = {
            let Some(worker) = self.worker() else { return };
            worker.snapshot_if_newer(self.update.sequence)
        };
        if let Some(update) = update {
            self.apply_update(update);
        }
    }

    pub(crate) fn apply_update(&mut self, mut update: Update) {
        if update.sequence <= self.update.sequence {
            return;
        }
        // Even a same-revision refresh ends a timer. Sequence gaps can
        // conceal events that the presentation cannot reconstruct.
        self.cancel_pass();
        let before = self.update.frame.as_ref();
        let after = update.frame.as_ref();
        if after.is_some_and(sealed) {
            update.inspection = None;
        }
        if before
            .zip(after)
            .is_some_and(|(old, new)| old.revision > new.revision)
        {
            return;
        }
        // Transport progress can report an unrelated refresh before it
        // acknowledges our command. Keep controls locked until that serial.
        let stopped = matches!(update.state, State::Cancelled | State::Failed);
        let completed = self
            .pending
            .take_if(|p| stopped || update.acknowledged >= p.serial);
        let skipped = update.sequence > self.update.sequence.saturating_add(1);
        if stopped || self.cancelling {
            self.board = Default::default();
            self.history = Default::default();
            self.inspect = false;
        } else {
            let same_game = self.history.live(self.human, before, after, skipped);
            if !same_game {
                self.board = Default::default();
            } else if before.map(|f| f.revision) != after.map(|f| f.revision) {
                self.board.advance();
            }
        }
        self.decision.update(
            &self.update,
            &update,
            self.human,
            completed.as_ref().is_some_and(|p| p.editing),
        );
        // Cancellation cannot create a receipt or invalidate an earlier
        // successful publication. The file is already owned by the user.
        if !stopped
            && !self.cancelling
            && let Some(sent) = completed
            && let Some(target) = sent.export
            && update.error.is_none()
        {
            if sent.serial == update.acknowledged
                && update.saved.as_ref() == Some(&target)
                && let Some(hash) = update.saved_sha256
                && self.update.state == State::Finished
                && update.state == State::Finished
                && let Some((old, new)) = before.zip(after)
                && old.revision == new.revision
                && old.status == new.status
                && let Status::Finished(summary) = &new.status
            {
                let entry = archive::Entry::new(target, hash, summary);
                self.indexing = Some(entry.remember(self.history_root.clone()));
                self.index_error = None;
                self.published = Some(entry);
            } else {
                update.error=Some("Save confirmation did not match this export. Check the destination before retrying.".into());
            }
        }
        update.saved = self.published.as_ref().map(|e| e.path.clone());
        update.saved_sha256 = self.published.as_ref().map(|e| e.sha256);
        self.error = update.error.clone();
        self.update = update;
    }
    pub(crate) fn replay_open(&self) -> bool {
        self.replay.is_some()
    }

    pub(crate) fn return_from_replay(&mut self) -> bool {
        self.replay.take().is_some()
    }

    pub(crate) fn can_rematch(&self) -> bool {
        self.update.state == State::Finished
            && !self.is_busy()
            && self.replay.is_none()
            && self
                .update
                .frame
                .as_ref()
                .is_some_and(|f| matches!(f.status, Status::Finished(_)))
    }

    pub(crate) fn indexing(&mut self, ctx: &egui::Context) -> bool {
        if let Some(result) = self.indexing.as_ref().and_then(|job| job.poll(ctx)) {
            self.indexing = None;
            self.index_error = result
                .err()
                .map(|e| format!("Replay saved. Could not update local history. {e}"));
        }
        self.indexing.is_some()
    }

    pub(crate) fn dismiss_drawer(&mut self) -> bool {
        if let Some(replay) = &mut self.replay {
            replay.dismiss_drawer()
        } else {
            self.board.dismiss()
        }
    }
    // egui removes text focus at the start of an Escape frame. Remember
    // who owned it so DragValue can still see Escape and discard the edit.
    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context) -> bool {
        // Consume before receive() so a shortcut cannot confirm the next revision.
        self.decision.set_combat_done(false);
        if self.editing_text || egui::Popup::is_any_open(ctx) {
            return true;
        }
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Enter | egui::Key::Space | egui::Key::Escape,
                        repeat: true,
                        ..
                    }
                )
            })
        });
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::Enter)) {
            if !self.is_busy() && !self.board.drawer_open() {
                self.decision.set_combat_done(true);
            }
            return true;
        }
        if !ctx.input(|i| i.key_pressed(egui::Key::Escape) && i.modifiers.is_none()) {
            return false;
        }
        if !self.cancel_pass()
            && !self.dismiss_drawer()
            && !self.return_from_replay()
            && !self.is_busy()
        {
            let Some(previous) = self.decision.previous(&self.update, self.human) else {
                return false;
            };
            self.send(previous);
        }
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        ctx.request_repaint();
        true
    }

    pub fn show(&mut self, root: &mut Ui) {
        self.handle_keys(root.ctx());
        self.render(root, false);
    }

    /// The client owns the leave confirmation when it hosts the board.
    pub(crate) fn render(&mut self, root: &mut Ui, embedded: bool) {
        self.receive();
        // Collapsing headers read the context style, scrolling reads the UI style.
        let saved = if self.pending.is_some()
            || self
                .update
                .frame
                .as_ref()
                .is_some_and(|f| matches!(f.status, Status::Decision { .. }))
        {
            let styles = (root.style().clone(), root.ctx().global_style());
            let instant = |s: &mut egui::Style| {
                crate::ui::preferences::motion(s, crate::ui::preferences::Motion::Off)
            };
            instant(root.style_mut());
            root.ctx().global_style_mut(instant);
            Some(styles)
        } else {
            None
        };
        self.content(root, embedded);
        self.finish_pass(root.ctx());
        if let Some((local, global)) = saved {
            root.set_style(local);
            root.ctx().set_global_style(global);
        }
        self.editing_text = root.ctx().text_edit_focused();
    }

    fn content(&mut self, root: &mut Ui, embedded: bool) {
        self.indexing(root.ctx());
        if self.replay.is_some() {
            let mut back = false;
            egui::Panel::top("back-to-match").show(root, |ui| {
                back = ui.button("Back to finished match").clicked();
            });
            if back {
                self.replay = None;
            } else {
                self.replay.as_mut().unwrap().show(root);
                return;
            }
        }
        let stopped = matches!(self.update.state, State::Failed | State::Cancelled);
        let private = !stopped && self.update.frame.as_ref().is_some_and(sealed);
        egui::Panel::top("live-header").show(root, |ui| {
            ui.horizontal_wrapped(|ui| {
                if !embedded {
                    ui.heading("MAGIC / PLAY");
                }
                ui.label(if self.development {
                    "Development match"
                } else {
                    "Catalog-validated match"
                });
                ui.label(if self.human == Player::One {
                    "You are Player 1"
                } else {
                    "You are Player 2"
                });
                if ui
                    .add_enabled(
                        !stopped
                            && self.pending.is_none()
                            && !self.cancelling
                            && (!private || self.inspect),
                        egui::Checkbox::new(&mut self.inspect, "Private inspection"),
                    )
                    .changed()
                {
                    self.board = Default::default();
                    self.send(Command::Inspect(self.inspect));
                }
                if !embedded
                    && ui
                        .add_enabled(
                            !self.cancelling
                                && matches!(
                                    self.update.state,
                                    State::Starting | State::Running | State::Finished
                                ),
                            egui::Button::new("Cancel session"),
                        )
                        .clicked()
                {
                    self.cancel();
                }
                self.pass_controls(ui);
                if !stopped
                    && let Some(frame) = &self.update.frame
                    && (frame.game.is_none()
                        || ui.max_rect().width()
                            > 36. * ui.text_style_height(&egui::TextStyle::Body))
                {
                    ui.add(
                        egui::Label::new(format!(
                            "Match score {} – {}",
                            frame.match_view.wins[0], frame.match_view.wins[1]
                        ))
                        .extend(),
                    );
                }
            });
            if private {
                ui.small("Private inspection is paused between games while decks may be changing.");
            } else if self.inspect {
                ui.colored_label(
                    Color32::GOLD,
                    "Private inspection enabled — opponent information is visible",
                );
            }
            if self.update.state != State::Finished
                && let Some(error) = &self.error
            {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
        });
        let has_frame = !stopped && self.update.frame.is_some();
        if !has_frame {
            egui::CentralPanel::default().show(root, |ui| {
                if self.update.state == State::Cancelled {
                    ui.heading("Session cancelled");
                    ui.label(
                        "No result was created by cancellation. You can choose another match.",
                    );
                } else if self.update.state == State::Failed {
                    ui.label(if self.update.frame.is_some() {
                        "Session stopped. A technical failure is not a game result."
                    } else {
                        "Could not start this match."
                    });
                } else {
                    crate::ui::progress(ui, "Preparing the match…");
                }
            });
            return;
        }
        let has_game = self
            .update
            .frame
            .as_ref()
            .is_some_and(|frame| frame.game.is_some());
        if !has_game
            && matches!(
                decision::active(&self.update, self.human),
                Some((
                    _,
                    mtg_runner::session::Prompt::Match(
                        mtg_policy::match_play::Prompt::Sideboard { .. }
                    )
                ))
            )
        {
            egui::CentralPanel::default().show(root, |ui| self.choices(ui));
            return;
        }
        if has_game {
            egui::CentralPanel::default().show(root, |ui| {
                let regions = Regions::measure(ui);
                regions.decision(ui, |ui| self.choices(ui));
                let revision = {
                    let Some(frame) = self.update.frame.as_ref() else {
                        return;
                    };
                    let Some(view) = frame.game.as_ref() else {
                        return;
                    };
                    let inspected = self
                        .update
                        .inspection
                        .as_ref()
                        .filter(|other| {
                            self.inspect
                                && other.revision == frame.revision
                                && other.match_view.completed_games
                                    == frame.match_view.completed_games
                        })
                        .and_then(|other| other.game.as_ref())
                        .filter(|v| v.state.actor == self.human.opponent())
                        .map(|v| v.state.own_hand.as_slice());
                    let offers = (!self.is_busy()
                        && decision::active(&self.update, self.human).is_some())
                    .then(|| self.decision.offers());
                    let board =
                        Board::live(frame, view, self.update.query.as_ref(), inspected, offers)
                            .with_history(&self.history);
                    board.show(ui, &regions, &mut self.board, &self.definitions);
                    frame.revision
                };
                if let Some(index) = self.board.take_choice()
                    && let Some(command) = self.decision.choose(index, revision)
                {
                    self.send(command);
                }
            });
            return;
        }
        let wide = root.available_width() >= 1100.0;
        if wide {
            egui::Panel::right("live-choices")
                .exact_size(420.0)
                .show(root, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("choices-scroll")
                        .show(ui, |ui| {
                            self.choices(ui);
                            board::follow(ui);
                        });
                });
        }
        egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("live-board")
                .show(ui, |ui| {
                    if !wide {
                        self.choices(ui);
                        ui.separator();
                    }
                    board::page(ui);
                    self.match_decks(ui);
                    board::follow(ui);
                });
        });
    }
    fn choices(&mut self, ui: &mut Ui) {
        if self.update.state == State::Finished {
            let Some(Status::Finished(result)) = self.update.frame.as_ref().map(|f| &f.status)
            else {
                ui.label("Match result unavailable.");
                return;
            };
            ui.heading("Match complete");
            ui.colored_label(Color32::GOLD, archive::outcome(result));
            ui.strong(archive::score(result));
            ui.separator();
            let label = ui.label("Recording filename");
            ui.add(
                egui::TextEdit::singleline(&mut self.output)
                    .hint_text("/path/to/match.json")
                    .background_color(Color32::from_rgb(25, 35, 40)),
            )
            .labelled_by(label.id);
            if ui
                .add_enabled(
                    !self.is_busy() && !self.output.trim().is_empty(),
                    egui::Button::new("Save verified replay"),
                )
                .clicked()
            {
                self.send(Command::Save(self.output.clone().into()));
            }
            if let Some(error) = &self.error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            if self.pending.as_ref().is_some_and(|p| p.export.is_some()) {
                crate::ui::progress(ui, "Verifying and saving replay…");
            } else if self.indexing.is_some() {
                ui.label("Adding to replay history…");
            } else if self.output.trim().is_empty() {
                ui.weak("Enter a new filename to save a verified recording.");
            }
            if let Some(error) = &self.index_error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            if let Some(entry) = &self.published {
                ui.label(format!("Saved {}", entry.path.display()));
                if ui
                    .add_enabled(!self.is_busy(), egui::Button::new("Open replay"))
                    .clicked()
                {
                    let mut replay = ReplayApp::default();
                    replay.open_export(entry.clone(), ui.ctx());
                    self.replay = Some(replay);
                }
            }
            return;
        }
        if self.cancelling {
            ui.label("Stopping after the current engine step…");
            return;
        }
        if decision::active(&self.update, self.human).is_none() {
            crate::ui::progress(ui, "Opponent or game engine is working…");
            return;
        }
        let command = ui
            .add_enabled_ui(self.pending.is_none(), |ui| {
                self.decision
                    .show(ui, &self.update, self.human, &self.definitions)
            })
            .inner;
        if let Some(command) = command {
            self.send(command);
        }
    }
    fn match_decks(&self, ui: &mut Ui) {
        let Some(frame) = self.update.frame.as_ref() else {
            return;
        };
        ui.heading(if self.update.state == State::Finished {
            "Final decks"
        } else if frame.match_view.completed_games == 0 {
            "Match setup"
        } else {
            "Between games"
        });
        ui.label(format!(
            "{} games complete · {} drawn",
            frame.match_view.completed_games, frame.match_view.draws
        ));
        ui.collapsing("Your main deck", |ui| {
            for (card, count) in &frame.match_view.own_main {
                ui.label(format!("{count} {card}"));
            }
        });
        ui.collapsing("Your sideboard", |ui| {
            for (card, count) in &frame.match_view.own_sideboard {
                ui.label(format!("{count} {card}"));
            }
        });
        if self.inspect
            && let Some(other) = &self.update.inspection
        {
            ui.collapsing("Opponent's deck — private inspection", |ui| {
                for (card, count) in &other.match_view.own_main {
                    ui.label(format!("{count} {card}"));
                }
                ui.label("Sideboard");
                for (card, count) in &other.match_view.own_sideboard {
                    ui.label(format!("{count} {card}"));
                }
            });
        }
    }
}
impl eframe::App for PlayApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
