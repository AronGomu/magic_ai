//! Native live board. The worker alone owns the engine and calls bot policies.
use crate::{
    decisions::{Form, Intent},
    live::{Command, State, Update, Worker},
    replay::{GameFrame, GamePrompt},
    ui::{self, Detail, ReplayApp},
};
use eframe::egui::{self, Color32, Ui};
use mtg_core::{
    ObjectId, Player,
    game::{Definitions, ManaPaymentPrompt},
};
use mtg_runner::{
    matches::Config,
    session::{Control, Frame, Prompt, Status},
};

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
    pending: Option<u64>,
    cancelling: bool,
    form: Form,
    form_key: Option<(u64, Prompt)>,
    payment_form: Option<(ManaPaymentPrompt, Form)>,
    selected: Option<ObjectId>,
    detail: Detail,
    error: Option<String>,
    output: String,
    replay: Option<ReplayApp>,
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
        Self {
            source,
            update,
            definitions: mtg_cards::turn_scenario_definitions(),
            human,
            development,
            inspect: false,
            pending: None,
            cancelling: false,
            form: Form::default(),
            form_key: None,
            payment_form: None,
            selected: None,
            detail: Detail::Stack,
            error: None,
            output: String::new(),
            replay: None,
        }
    }
    /// Test-only shell around an already running real process. Does not inject
    /// Session state, frames, revisions or responses.
    #[cfg(all(test, feature = "gui-tests"))]
    #[allow(dead_code)] // Used by the exact-source integration shell, not lib unit tests.
    pub(crate) fn siege_test_worker(worker: Worker, human: Player) -> Self {
        Self::new(worker, human, true)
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
        self.cancelling = true;
        self.inspect = false;
        self.selected = None;
        self.pending = None;
        self.form = Form::default();
        self.form_key = None;
        self.payment_form = None;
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
            || (self.cancelling && matches!(self.update.state, State::Starting | State::Running))
    }
    fn send(&mut self, command: Command) {
        self.error = None;
        let result = match &self.source {
            Source::Live(worker) => worker.send(command),
            #[cfg(all(test, feature = "gui-tests"))]
            Source::Baseline(sent) => {
                sent.send(command).unwrap();
                Ok(1)
            }
        };
        match result {
            Ok(id) => self.pending = Some(id),
            Err(e) => self.error = Some(e),
        }
    }
    fn receive(&mut self) {
        let Some(worker) = self.worker() else { return };
        let update = worker.snapshot();
        if update.sequence != self.update.sequence {
            if self.pending.is_some_and(|id| update.acknowledged >= id)
                || matches!(update.state, State::Cancelled | State::Failed)
            {
                self.pending = None;
            }
            if update.frame.as_ref().map(|f| f.revision)
                != self.update.frame.as_ref().map(|f| f.revision)
            {
                self.selected = None;
                self.form = Form::default();
                self.form_key = None;
                self.payment_form = None;
            }
            self.error = update.error.clone();
            self.update = update;
        }
    }
    pub fn show(&mut self, root: &mut Ui) {
        self.render(root, false);
    }

    /// The client owns the leave confirmation when it hosts the board.
    pub(crate) fn render(&mut self, root: &mut Ui, embedded: bool) {
        self.receive();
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
        egui::Panel::top("live-header").show(root, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("MAGIC / PLAY");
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
                        self.pending.is_none() && !self.cancelling,
                        egui::Checkbox::new(&mut self.inspect, "Private inspection"),
                    )
                    .changed()
                {
                    self.selected = None;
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
                if let Some(frame) = &self.update.frame {
                    ui.label(format!(
                        "Match score {} – {}",
                        frame.match_view.wins[0], frame.match_view.wins[1]
                    ));
                }
            });
            if self.inspect {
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
        let Some(frame) = self.update.frame.clone() else {
            egui::CentralPanel::default().show(root, |ui| {
                if self.update.state == State::Cancelled {
                    ui.heading("Session cancelled");
                    ui.label(
                        "No result was created by cancellation. You can choose another match.",
                    );
                } else if self.update.state == State::Failed {
                    ui.label("Could not start this match.");
                } else {
                    ui.spinner();
                    ui.label("Preparing the match…");
                }
            });
            return;
        };
        let wide = root.available_width() >= 1100.0;
        if wide {
            egui::Panel::right("live-choices")
                .exact_size(420.0)
                .show(root, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("choices-scroll")
                        .show(ui, |ui| self.choices(ui, &frame));
                });
        }
        egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("live-board")
                .show(ui, |ui| {
                    if !wide {
                        self.choices(ui, &frame);
                        ui.separator();
                    }
                    self.board(ui, &frame);
                });
        });
    }
    fn choices(&mut self, ui: &mut Ui, frame: &Frame) {
        match self.update.state {
            State::Cancelled => {
                ui.heading("Session cancelled");
                ui.label("No match result was recorded.");
                return;
            }
            State::Failed => {
                ui.heading("Session stopped");
                ui.label("A technical failure is not a game result.");
                return;
            }
            State::Finished => {
                ui.heading("Match complete");
                if let Status::Finished(result) = &frame.status {
                    ui.label(format!(
                        "Player {} wins",
                        if result.winner == Some(Player::One) {
                            1
                        } else {
                            2
                        }
                    ));
                }
                let label = ui.label("Recording filename");
                ui.add(
                    egui::TextEdit::singleline(&mut self.output)
                        .hint_text("/path/to/match.json")
                        .background_color(Color32::from_rgb(25, 35, 40)),
                )
                .labelled_by(label.id);
                if ui
                    .add_enabled(
                        self.pending.is_none() && !self.output.trim().is_empty(),
                        egui::Button::new("Save verified replay"),
                    )
                    .clicked()
                {
                    self.send(Command::Save(self.output.clone().into()));
                }
                if let Some(error) = &self.error {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                if let Some(path) = self.update.saved.clone() {
                    ui.label(format!("Saved {}", path.display()));
                    if ui.button("Open replay").clicked() {
                        let mut replay = ReplayApp::default();
                        replay.open_path(path.to_string_lossy().into_owned(), ui.ctx());
                        self.replay = Some(replay);
                    }
                }
                return;
            }
            _ => (),
        }
        if self.cancelling {
            ui.label("Stopping after the current engine step…");
            return;
        }
        if !matches!(frame.status,Status::Decision{actor,control:Control::Human}if actor==self.human)
        {
            ui.spinner();
            ui.label("Opponent or game engine is working…");
            return;
        }
        let prompt = self
            .update
            .query
            .as_ref()
            .or(frame.prompt.as_ref())
            .cloned();
        let Some(prompt) = prompt else {
            ui.label("Waiting for a decision…");
            return;
        };
        let mut intent = None;
        let mut navigation = None;
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            if self.update.query.is_some() && ui.button("Back to actions").clicked() {
                navigation = Some(Command::Back);
            }
            intent = match (&prompt, &self.update.payment_draft) {
                (Prompt::ManaPayment(payment), Some(draft)) => {
                    if matches!(
                        self.form_key.as_ref(),
                        Some((
                            _,
                            Prompt::TargetedCast(_)
                                | Prompt::ModeCast { .. }
                                | Prompt::TieredCast(_)
                                | Prompt::SplitCast(_)
                                | Prompt::DividedDamage(_)
                                | Prompt::Ninjutsu(_)
                        ))
                    ) && ui.button("Edit announcement").clicked()
                    {
                        navigation = Some(Command::EditPayment {
                            revision: frame.revision,
                        });
                    }
                    let (prior, form) = self
                        .payment_form
                        .get_or_insert_with(|| (payment.clone(), Form::default()));
                    if prior != payment {
                        *prior = payment.clone();
                        form.reset_payment();
                    }
                    form.show_payment(ui, frame, payment, &draft.action, &draft.abilities)
                }
                _ => {
                    self.payment_form = None;
                    let key = (frame.revision, prompt.clone());
                    if self.form_key.as_ref() != Some(&key) {
                        self.form = Form::default();
                        self.form_key = Some(key);
                    }
                    self.form.show_live(ui, frame, &prompt, &self.definitions)
                }
            };
        });
        if let Some(command) = navigation {
            self.send(command);
        } else if let Some(intent) = intent {
            self.send(match intent {
                Intent::Query(query) => Command::Query {
                    revision: frame.revision,
                    query,
                },
                Intent::Submit(response) => Command::Submit {
                    revision: frame.revision,
                    response,
                },
            });
        }
    }
    fn board(&mut self, ui: &mut Ui, frame: &Frame) {
        if let Some(view) = &frame.game {
            ui.heading(format!("Game {}", frame.match_view.completed_games + 1));
            if let Some(turn) = &view.turn {
                ui.label(format!(
                    "Turn {} · Player {} · {}",
                    turn.number,
                    if turn.active == Player::One { 1 } else { 2 },
                    ui::phase(turn.step)
                ));
            }
            let game = GameFrame {
                observation: view,
                decision_actor: if let Status::Decision { actor, .. } = frame.status {
                    Some(actor)
                } else {
                    None
                },
                prompt: frame.prompt.as_ref().and_then(replay_prompt),
                previous_decision: None,
                next_decision: None,
                match_score: None,
            };
            let other = if self.inspect {
                self.update
                    .inspection
                    .as_ref()
                    .and_then(|f| f.game.as_ref())
                    .map(|v| v.state.own_hand.as_slice())
            } else {
                None
            };
            ui::player_area(
                ui,
                &game,
                self.human.opponent(),
                other,
                &mut self.selected,
                &mut self.detail,
                &self.definitions,
            );
            ui.add_space(10.0);
            ui::player_area(
                ui,
                &game,
                self.human,
                Some(&view.state.own_hand),
                &mut self.selected,
                &mut self.detail,
                &self.definitions,
            );
            ui.add_space(10.0);
            ui::details(
                ui,
                &game,
                other,
                &mut self.selected,
                &mut self.detail,
                &self.definitions,
            );
        } else {
            ui.heading(if self.update.state == State::Finished {
                "Final decks"
            } else if frame.match_view.completed_games == 0 {
                "Match setup"
            } else {
                "Between games"
            });
            ui.label(format!(
                "{} games complete",
                frame.match_view.completed_games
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
}
fn replay_prompt(p: &Prompt) -> Option<GamePrompt<'_>> {
    Some(match p {
        Prompt::Replacement(p) => GamePrompt::Replacement(p),
        Prompt::Legend(p) => GamePrompt::Legend(p),
        Prompt::Opening(p) => GamePrompt::Opening(p),
        Prompt::SiegeCast(p) => GamePrompt::SiegeCast(p),
        Prompt::Resolution(p) => GamePrompt::Resolution(p),
        Prompt::TriggerTarget(p) => GamePrompt::TriggerTarget(p),
        Prompt::Triggers(p) => GamePrompt::Triggers(p),
        Prompt::Turn(p) => GamePrompt::Turn(p),
        Prompt::Priority(p) => GamePrompt::Priority {
            sacrifices: None,
            channels: None,
            ninjutsu: None,
            prompt: p,
            casts: &[],
            activations: &[],
        },
        // Match decisions and staged queries belong to the live form only.
        Prompt::Match(_)
        | Prompt::Modal(_)
        | Prompt::ModeCast { .. }
        | Prompt::TieredCast(_)
        | Prompt::SplitCast(_)
        | Prompt::DividedDamage(_)
        | Prompt::ClassLevel(_)
        | Prompt::Equip(_)
        | Prompt::Fortify(_)
        | Prompt::ArtifactActivation(_)
        | Prompt::ArtifactReturn(_)
        | Prompt::Crew(_)
        | Prompt::SacrificeActivation(_)
        | Prompt::ChannelActivation(_)
        | Prompt::Ninjutsu(_)
        | Prompt::TapActivation(_)
        | Prompt::Activation(_)
        | Prompt::Mana(_)
        | Prompt::ManaPayment(_)
        | Prompt::TargetedCast(_)
        | Prompt::CreatureCast(_)
        | Prompt::SpellCast(_) => return None,
    })
}
impl eframe::App for PlayApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
