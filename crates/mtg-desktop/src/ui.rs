//! Native replay board. Rules execution stays behind the verified model.
#[path = "ui/archive.rs"]
pub(crate) mod archive;
#[path = "ui/board.rs"]
pub(crate) mod board;
#[path = "ui/navigation.rs"]
mod navigation;
#[path = "ui/preferences.rs"]
pub(crate) mod preferences;
use crate::replay::{Content, GamePrompt, Inspection, Position, Replay};
use eframe::egui::{self, Color32, RichText, Ui};
use mtg_core::{
    ObjectId, Player, PublicObject,
    game::{
        Action, CastCostChoice, Effect, EmblemAbility, Instruction, LookChoice, SpellKind, Step,
        Target, View,
    },
};
use mtg_policy::match_play;
use mtg_runner::matches::Phase;
use std::{path::Path, time::Instant};

const BG: Color32 = Color32::from_rgb(16, 23, 27);
const PANEL: Color32 = Color32::from_rgb(25, 35, 40);
const TABLE: Color32 = Color32::from_rgb(26, 48, 43);
const INK: Color32 = Color32::from_rgb(235, 231, 216);
const MUTED: Color32 = Color32::from_rgb(166, 181, 179);
const ACCENT: Color32 = Color32::from_rgb(231, 190, 112);

pub(crate) fn activation_effect_label(instructions: &[Instruction]) -> Option<String> {
    Some(match instructions {
        [Instruction::ExileOpponentsGraveyards] => "Exile each opponent's graveyard".into(),
        [
            Instruction::ExileSourceAndAllGraveyards,
            Instruction::Draw { count: 1 },
        ] => "Exile this permanent and all cards from all graveyards, then draw a card".into(),
        [Instruction::Draw { count: 1 }] => "Draw a card".into(),
        [Instruction::Draw { count }] => format!("Draw {count} cards"),
        [Instruction::Ninjutsu { .. }] => "Ninjutsu".into(),
        [
            Instruction::GetEmblem {
                ability: EmblemAbility::NinjaAnthem,
            },
        ] => "Get an emblem that gives Ninjas you control +1/+1".into(),
        [
            Instruction::Look {
                count,
                choice: LookChoice::Surveil,
            },
            Instruction::DrawForOpponentsWhoLostLifeThisTurn,
        ] => {
            format!("Surveil {count}, then draw if your opponent lost life this turn")
        }
        _ => return None,
    })
}

pub(crate) fn progress(ui: &mut Ui, message: &str) {
    if ui.visuals().image_loading_spinners {
        ui.spinner();
    }
    ui.label(message);
}

/// Native window setup, distinct from inert and embedded test contexts.
pub fn configure_local(ctx: &egui::Context) {
    configure(ctx);
    preferences::store::init(ctx, preferences::store::directory());
}

pub fn configure(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = BG;
    style.visuals.override_text_color = Some(INK);
    // Give keyboard focus a visible border across each expandable row.
    style.visuals.collapsing_header_frame = true;
    style.visuals.selection.bg_fill = Color32::from_rgb(62, 92, 83);
    style.visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.0));
    ctx.set_global_style(style);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Detail {
    Stack,
    Card,
}

struct Load {
    process: crate::worker_process::Process,
    path: String,
    indexed: Option<archive::Entry>,
}

pub struct ReplayApp {
    replay: Option<Replay>,
    path: String,
    title: String,
    error: Option<String>,
    pending: Option<Load>,
    archive: Option<archive::Archive>,
    indexing: Option<archive::Job<()>>,
    navigation: navigation::Controls,
    perspective: Player,
    inspect: bool,
    board: board::BoardState,
    playing: bool,
    last_step: Instant,
    editing_text: bool,
    history: board::History,
}
impl Default for ReplayApp {
    fn default() -> Self {
        Self {
            replay: None,
            path: String::new(),
            title: "No recording open".into(),
            error: None,
            pending: None,
            archive: None,
            indexing: None,
            navigation: Default::default(),
            perspective: Player::One,
            inspect: false,
            board: Default::default(),
            playing: false,
            last_step: Instant::now(),
            editing_text: false,
            history: Default::default(),
        }
    }
}
impl ReplayApp {
    pub fn history_in(root: Option<std::path::PathBuf>) -> Self {
        Self {
            archive: Some(archive::Archive::load(root)),
            ..Default::default()
        }
    }

    pub(crate) fn back_to_history(&mut self) -> bool {
        if self.archive.as_ref().is_some_and(|a| {
            a.selected.is_some() || self.replay.is_some() || self.pending.is_some()
        }) {
            let indexing = self.indexing.take();
            let mut archive = self.archive.take().unwrap();
            archive.selected = None;
            archive.clear_error();
            *self = Self {
                archive: Some(archive),
                indexing,
                ..Default::default()
            };
            return true;
        }
        false
    }

    pub fn from_replay(mut replay: Replay, title: impl Into<String>) -> Self {
        replay.set_perspective(Player::One);
        replay.set_inspection(false);
        Self {
            navigation: navigation::Controls::new(&replay),
            replay: Some(replay),
            title: title.into(),
            ..Default::default()
        }
    }
    pub fn replay(&self) -> Option<&Replay> {
        self.replay.as_ref()
    }
    pub fn is_loading(&self) -> bool {
        self.pending.is_some()
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn open_path(&mut self, path: String, ctx: &egui::Context) {
        if let Some(archive) = &mut self.archive {
            archive.selected = None;
        }
        self.load(path, None, ctx);
    }

    pub(crate) fn open_export(&mut self, entry: archive::Entry, ctx: &egui::Context) {
        self.load(entry.path.to_string_lossy().into_owned(), Some(entry), ctx);
    }

    fn load(&mut self, path: String, indexed: Option<archive::Entry>, ctx: &egui::Context) {
        use crate::worker_process::{Process, Task};
        // An older process can never complete into this request. Retain the
        // actual submitted path even if the user edits the next one.
        self.pending = None;
        self.path = path.clone();
        self.error = None;
        self.playing = false;
        let task = match &indexed {
            Some(entry) => Task::IndexedReplay(entry.path.clone(), entry.sha256),
            None => Task::Replay(path.clone().into()),
        };
        let ctx = ctx.clone();
        self.pending = Some(Load {
            process: Process::start(task, move || ctx.request_repaint()),
            path,
            indexed,
        });
    }

    fn receive(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.indexing.as_ref().and_then(|job| job.poll(ctx)) {
            self.indexing = None;
            if let Err(e) = result {
                self.error = Some(format!("Could not update replay history. {e}"));
            } else if let Some(archive) = &mut self.archive {
                archive.refresh_with_ctx(None, Some(ctx.clone()));
            }
        }
        let Some(result) = self
            .pending
            .as_ref()
            .and_then(|load| load.process.take_replay())
        else {
            return;
        };
        let load = self.pending.take().unwrap();
        match result {
            Ok(transfer) => {
                if let Some(entry) = load.indexed
                    && let Some(archive) = &self.archive
                    && let Some(previous) = archive.selected.as_ref()
                    && previous.path != entry.path
                {
                    self.indexing =
                        Some(entry.remember_waking(archive.root.clone(), Some(ctx.clone())));
                }
                let mut replay = transfer.into_replay();
                self.navigation = navigation::Controls::new(&replay);
                replay.set_perspective(self.perspective);
                replay.set_inspection(self.inspect);
                self.replay = Some(replay);
                self.history = Default::default();
                self.title = Path::new(&load.path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                self.board = Default::default();
            }
            Err(error) => self.error = Some(error),
        }
    }
    fn seek(&mut self, cursor: usize) {
        if let Some(replay) = &mut self.replay {
            if let Err(error) = replay.seek(cursor) {
                self.error = Some(error.to_string());
            }
            self.board = Default::default();
        }
        self.playing = false;
    }
    pub(crate) fn dismiss_drawer(&mut self) -> bool {
        std::mem::take(&mut self.navigation.open) || self.board.dismiss()
    }

    pub fn show(&mut self, root: &mut Ui) {
        self.content(root);
        self.editing_text = root.ctx().text_edit_focused();
    }
    fn content(&mut self, root: &mut Ui) {
        self.receive(root.ctx());
        if !self.editing_text
            && !egui::Popup::is_any_open(root.ctx())
            && root.input(|i| i.key_pressed(egui::Key::Escape))
            && self.dismiss_drawer()
        {
            root.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        }
        let ctx = root.ctx().clone();
        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect::<Vec<_>>()
        });
        if dropped.len() == 1 {
            self.open_path(dropped[0].to_string_lossy().into_owned(), &ctx);
        } else if dropped.len() > 1 {
            self.error = Some("Open one recording at a time".into());
        }
        if !self.editing_text
            && !egui::Popup::is_any_open(&ctx)
            && let Some(replay) = &self.replay
        {
            let navigation_key = self.navigation.keyboard(&ctx, replay);
            let replay = self.replay.as_ref().unwrap();
            let cursor = replay.cursor();
            let last = replay.frame_count() - 1;
            if let Some(target) = navigation_key {
                self.seek(target);
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight))
            {
                self.seek((cursor + 1).min(last));
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft))
            {
                self.seek(cursor.saturating_sub(1));
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Home)) {
                self.seek(0);
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::End)) {
                self.seek(last);
            }
            // Space activates a focused egui widget. Only use it as a
            // transport shortcut when focus is on the replay itself.
            if ctx.memory(|m| m.focused().is_none())
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
                && (cursor < last || self.playing)
            {
                self.toggle_playback();
            }
        }
        if self.navigation.open {
            self.playing = false;
        }
        if self.playing {
            let delay = self.navigation.delay();
            if self.last_step.elapsed() >= delay {
                if let Some(replay) = &mut self.replay {
                    self.playing = replay.step_forward();
                }
                self.board = Default::default();
                self.last_step = Instant::now();
            }
            if self.playing {
                ctx.request_repaint_after(delay.saturating_sub(self.last_step.elapsed()));
            }
        }
        let short = root.available_height() < root.text_style_height(&egui::TextStyle::Body) * 32.;
        let margin = if short { 6 } else { 16 };
        egui::Panel::top("header")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(margin))
            .show(root, |ui| {
                if !short || self.pending.is_some() || self.replay.is_none() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("MAGIC  /  REPLAY")
                            .size(23.0)
                            .color(ACCENT)
                            .strong(),
                    );
                    ui.separator();
                    ui.label(&self.title);
                    if self.pending.is_some() {
                        crate::ui::progress(ui, "Verifying recording…");
                        if ui.button("Cancel replay load").clicked() {
                            self.pending = None;
                            self.error = None;
                        }
                    }
                });
                }
                ui.horizontal(|ui| {
                    if short && self.replay.is_some() && self.pending.is_none(){
                        ui.label(RichText::new("REPLAY").small().color(ACCENT)).on_hover_text(&self.title);
                    }
                    let label = ui.label("Recording");
                    let reserve=ui.fonts_mut(|f| f.layout_no_wrap("Open recording".into(),egui::TextStyle::Button.resolve(ui.style()),INK).rect.width())+48.;
                    let entry = ui.add(
                        egui::TextEdit::singleline(&mut self.path)
                            .desired_width((ui.available_width() - reserve).max(70.0))
                            .hint_text("Path to a game or match .json"),
                    );
                    let submitted = entry.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    entry.labelled_by(label.id);
                    let can_open = self.pending.is_none() && !self.path.trim().is_empty();
                    let clicked = ui
                        .add_enabled(can_open, egui::Button::new("Open recording"))
                        .clicked();
                    if can_open && (clicked || submitted) {
                        self.open_path(self.path.clone(), &ctx);
                    }
                });
                if let Some(error) = &self.error {
                    ui.colored_label(Color32::from_rgb(255, 160, 140), error);
                    ui.label("Check the recording path. For an incompatible recording, use the Magic AI build that created it.");
                }
            });
        egui::Panel::bottom("timeline")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(margin))
            .show(root, |ui| {
                if short {
                    ui.spacing_mut().item_spacing = egui::vec2(6., 4.);
                    ui.spacing_mut().button_padding = egui::vec2(6., 4.);
                }
                self.timeline(ui, short)
            });
        let Some(replay) = &self.replay else {
            egui::CentralPanel::default().show(root, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("saved-matches")
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.heading("Follow every decision.");
                        ui.label("Drop a JSON recording here, or enter its path above.");
                        ui.label(RichText::new("Replay inspection • Read-only").color(MUTED));
                        if let Some(archive) = &mut self.archive {
                            let selected = archive.selected.is_some();
                            if let Some(entry) =
                                archive.show(ui, self.pending.is_some() || self.indexing.is_some())
                            {
                                self.open_export(entry, ui.ctx());
                            } else if selected && archive.selected.is_none() {
                                self.error = None;
                                self.path.clear();
                            }
                        }
                        navigation::follow(ui);
                    });
            });
            return;
        };
        if self.navigation.open {
            let at = egui::CentralPanel::default()
                .show(root, |ui| self.navigation.list(ui, replay))
                .inner;
            if let Some(target) = at {
                self.seek(target);
            }
            return;
        }
        let frame = replay.frame();
        match &frame.content {
            Content::Game(game) => {
                let other_hand = match replay.inspection() {
                    Some(Inspection::Game { checkpoint, .. }) => Some(
                        checkpoint.observations[self.perspective.opponent().index()]
                            .state
                            .own_hand
                            .as_slice(),
                    ),
                    _ => None,
                };
                self.history
                    .rebuild(replay, frame.position, self.perspective);
                let projection = board::Board::replay(game, frame.position, other_hand)
                    .with_history(&self.history);
                egui::CentralPanel::default().show(root, |ui| {
                    let regions = board::Regions::with_layout(
                        ui,
                        preferences::Preferences::applied(ui.ctx()).replay,
                    );
                    regions.decision(ui, |ui| {
                        if !self.board.activity_open() {
                            board::page(ui);
                        }
                        projection.recorded(ui);
                    });
                    projection.show(ui, &regions, &mut self.board, replay.definitions());
                });
            }
            Content::Match(frame) => {
                self.history = Default::default();
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(BG).inner_margin(24))
                    .show(root, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            board::page(ui);
                            ui.heading(format!(
                                "Match score   {}  –  {}",
                                frame.score.wins[0], frame.score.wins[1]
                            ));
                            ui.label(format!(
                                "{} games complete · {} drawn",
                                frame.score.games, frame.score.draws
                            ));
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new(match frame.phase {
                                    Phase::ChooseStarter { chooser } => {
                                        format!("{} chooses who plays first", player(*chooser))
                                    }
                                    Phase::Sideboarding { .. } => {
                                        "Sideboarding between games".into()
                                    }
                                    Phase::Playing { starter, .. } => format!(
                                        "{} plays first · Next shows the opening hands",
                                        player(*starter)
                                    ),
                                    Phase::Finished { winner } => {
                                        format!("{} wins the match", player(*winner))
                                    }
                                })
                                .size(22.0)
                                .color(ACCENT),
                            );
                            ui.add_space(18.0);
                            if matches!(frame.phase, Phase::Sideboarding { .. }) {
                                // A perspective switch would otherwise expose the first
                                // proposed deck via the actor's own observation.
                                ui.label("Decks stay private until sideboarding is complete.");
                                return;
                            }
                            deck_view(ui, frame.observation);
                            if self.inspect {
                                ui.add_space(20.0);
                                ui.colored_label(ACCENT, "Private inspection — opponent's deck");
                                if let Some(other) =
                                    replay.match_observation(self.perspective.opponent())
                                {
                                    deck_view(ui, other);
                                }
                            }
                        });
                    });
            }
        }
    }
    fn toggle_playback(&mut self) {
        self.navigation.open = false;
        self.playing = !self.playing;
        self.last_step = Instant::now();
    }
    fn timeline(&mut self, ui: &mut Ui, short: bool) {
        let Some(replay) = &self.replay else {
            ui.label("Choose a recording to begin.");
            return;
        };
        let cursor = replay.cursor();
        let last = replay.frame_count() - 1;
        let games = replay.game_count();
        let number = match replay.frame().position {
            Position::Game { number, .. } => number,
            _ => 0,
        };
        ui.horizontal_wrapped(|ui| {
            for (label, target, enabled) in [
                ("First", 0, cursor > 0),
                ("Previous", cursor.saturating_sub(1), cursor > 0),
            ] {
                if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                    self.seek(target);
                }
            }
            if ui
                .add_enabled(
                    cursor < last || self.playing,
                    egui::Button::new(if self.playing { "Pause" } else { "Play" }),
                )
                .clicked()
            {
                self.toggle_playback();
            }
            for (label, target) in [("Next", (cursor + 1).min(last)), ("Last", last)] {
                if ui
                    .add_enabled(cursor < last, egui::Button::new(label))
                    .clicked()
                {
                    self.seek(target);
                }
            }
            egui::ComboBox::from_id_salt("game-picker")
                .selected_text(if number == 0 {
                    "Match checkpoint".into()
                } else {
                    format!("Game {number}")
                })
                .show_ui(ui, |ui| {
                    for n in 1..=games as u32 {
                        if ui
                            .selectable_label(number == n, format!("Game {n}"))
                            .clicked()
                        {
                            if let Some(r) = &mut self.replay {
                                let _ = r.seek_game(n, 0);
                            }
                            self.board = Default::default();
                            self.playing = false;
                        }
                    }
                })
                .response
                .on_hover_text("Jump to a game");
            ui.separator();
            for actor in [Player::One, Player::Two] {
                if ui
                    .selectable_label(self.perspective == actor, player(actor))
                    .clicked()
                {
                    self.perspective = actor;
                    self.board = Default::default();
                    if let Some(r) = &mut self.replay {
                        r.set_perspective(actor);
                    }
                }
            }
            if ui
                .checkbox(&mut self.inspect, "Private inspection")
                .changed()
            {
                self.board = Default::default();
                if let Some(r) = &mut self.replay {
                    r.set_inspection(self.inspect);
                }
            }
        });
        ui.horizontal(|ui| {
            if self.navigation.toggle(ui) {
                self.playing = false;
            }
            let mut position = self.replay.as_ref().unwrap().cursor();
            let label = ui.label("Timeline");
            ui.spacing_mut().slider_width = (ui.available_width()
                - ui.text_style_height(&egui::TextStyle::Body) * 9.)
                .max(60.0);
            ui.add(egui::Slider::new(&mut position, 0..=last).show_value(false))
                .labelled_by(label.id);
            if position != self.replay.as_ref().unwrap().cursor() {
                self.seek(position);
            }
            ui.label(format!("Frame {} / {}", position + 1, last + 1));
        });
        if short {
            if self.inspect {
                ui.colored_label(ACCENT, "Private inspection enabled");
            }
            return;
        }
        ui.label(
            RichText::new(if self.inspect {
                "Private inspection enabled · Arrow keys step · Space plays/pauses when no control is focused"
            } else {
                "Player view · Arrow keys step · Space plays/pauses when no control is focused"
            })
            .small()
            .color(if self.inspect { ACCENT } else { MUTED }),
        );
    }
}
impl eframe::App for ReplayApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
fn player(p: Player) -> &'static str {
    match p {
        Player::One => "Player 1",
        Player::Two => "Player 2",
    }
}
pub(crate) fn phase(step: Step) -> &'static str {
    match step {
        Step::Upkeep => "Upkeep",
        Step::Draw => "Draw step",
        Step::PrecombatMain => "Main phase",
        Step::BeginningCombat => "Beginning of combat",
        Step::DeclareAttackers => "Declare attackers",
        Step::DeclareBlockers => "Declare blockers",
        Step::FirstStrikeDamage => "First-strike damage",
        Step::CombatDamage => "Combat damage",
        Step::EndCombat => "End of combat",
        Step::PostcombatMain => "Second main phase",
        Step::End => "End step",
        Step::Cleanup => "Cleanup",
    }
}
fn modification_labels(object: &PublicObject) -> Vec<String> {
    let mut labels: Vec<_> = object
        .counters
        .iter()
        .map(|(kind, count)| format!("{} counters: {count}", kind.label()))
        .collect();
    if let Some(creature_type) = &object.chosen_creature_type {
        labels.push(format!("Chosen creature type: {creature_type}"));
    }
    if !object.added_subtypes.is_empty() {
        labels.push(format!(
            "Additional creature types: {}",
            object
                .added_subtypes
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    labels
}
pub(crate) fn details(
    ui: &mut Ui,
    view: &View,
    other_hand: Option<&[PublicObject]>,
    selected: &mut Option<ObjectId>,
    detail: &mut Detail,
    definitions: &mtg_core::game::Definitions,
    mut actions: impl FnMut(&mut Ui, ObjectId, egui::Rect),
) {
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(detail, Detail::Stack, "Stack");
        ui.selectable_value(detail, Detail::Card, "Card details");
    });
    ui.separator();
    if let Some(name) = &view.named_card {
        ui.label(format!("Named · {name}"));
    }
    if !view.revealed_cards.is_empty() {
        ui.label(format!("Revealed · {}", view.revealed_cards.join(", ")));
    }
    match *detail {
        Detail::Stack => {
            ui.strong("Top resolves first");
            if view.stack.is_empty() {
                ui.label(RichText::new("Nothing waiting to resolve").color(MUTED));
            }
            for (depth, spell) in view.stack.iter().rev().enumerate() {
                use crate::decisions::board::{ability_source, caption, departed, stack_targets};
                let card = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == spell.object)
                    .map(|o| o.card.as_str());
                let name = match &spell.kind {
                    kind if departed(view, kind) => "Ability from an unavailable source".to_owned(),
                    SpellKind::PlayerTrigger { ability } => {
                        format!("{} — triggered ability", ability.name())
                    }
                    SpellKind::PendingTargetedTrigger { source_card, .. }
                    | SpellKind::TargetedTrigger { source_card, .. }
                    | SpellKind::TriggeredAbility { source_card, .. } => {
                        format!("{source_card} — triggered ability")
                    }
                    SpellKind::TargetedAbility { source_card, .. }
                    | SpellKind::LinkedGraveyardExile { source_card, .. } => {
                        format!("{source_card} — activated ability")
                    }
                    SpellKind::Ability {
                        source_card,
                        instructions,
                        ..
                    } => format!(
                        "{source_card} — {}",
                        activation_effect_label(instructions)
                            .as_deref()
                            .unwrap_or("activated ability")
                    ),
                    _ => card.map(str::to_string).unwrap_or_else(|| "Ability".into()),
                };
                egui::Frame::new()
                    .fill(TABLE)
                    .inner_margin(12)
                    .corner_radius(6)
                    .show(ui, |ui| {
                        let title=ui.label(RichText::new(name).strong());
                        ui.small(format!("{} from top · Stack item #{}",depth+1,spell.object.0));
                        actions(ui,spell.object,title.rect);
                        if let Some(source)=ability_source(&spell.kind) && !departed(view,&spell.kind){
                            ui.label(format!("Source · {}",caption(view,Target::Object(source))));
                        }
                        for (i,t) in stack_targets(&spell.kind).into_iter().enumerate() {
                            ui.label(format!("Target {} · {}",i+1,caption(view,t)));
                        }
                        if spell.kind.is_ability() {
                            ui.label(format!(
                                "{} · #{}",
                                player(spell.controller),
                                spell.object.0
                            ));
                            if let SpellKind::TargetedTrigger {
                                effect: Effect::ExileGraveyardCard,
                                target: Some(Target::Object(id)),
                                ..
                            } = &spell.kind
                            {
                                let target = view.state.public_objects.iter().find(|o| o.id == *id);
                                ui.label(match target {
                                    Some(card) => format!(
                                        "Exile {} from {}'s graveyard",
                                        card.card,
                                        player(card.owner)
                                    ),
                                    None => format!("Exile graveyard card #{}", id.0),
                                });
                            }
                        } else {
                            ui.label(player(spell.controller));
                            if let Some(x) = spell.announced_x() {
                                ui.label(format!("X = {x}"));
                            }
                            if let SpellKind::Tiered { name, .. } = &spell.kind {
                                ui.label(name);
                            }
                            if let Some(CastCostChoice::Kicked { .. }) = spell.cost_choice {
                                ui.label("Kicked");
                            }
                            if let SpellKind::Targeted {
                                effect: Effect::ReturnOpponentNonlandPermanentWithGift { recipient, .. },
                                ..
                            } = &spell.kind {
                                ui.label(format!("Gift promised to {}", player(*recipient)));
                            }
                            if view.uncounterable_spells.contains(&spell.object)
                                || view.uncounterable_players.contains(&spell.controller)
                            {
                                ui.label("Can't be countered");
                            }
                        }
                    });
            }
            for &actor in &view.next_spell_uncounterable {
                ui.label(format!("{}'s next spell can't be countered", player(actor)));
            }
        }
        Detail::Card => {
            let object = selected.and_then(|id| {
                view.state
                    .public_objects
                    .iter()
                    .chain(&view.state.own_hand)
                    .chain(&view.revealed_hand)
                    .chain(other_hand.unwrap_or_default())
                    .find(|o| o.id == id)
            });
            if let Some(object) = object {
                let heading = ui.heading(&object.card);
                actions(ui, object.id, heading.rect);
                ui.add_space(10.0);
                let types = view
                    .characteristics
                    .get(&object.id)
                    .map(|current| current.types.clone())
                    .or_else(|| definitions.get(&object.card).map(|d| d.card_types()));
                if let Some(types) = types {
                    ui.label(
                        types
                            .iter()
                            .map(|t| format!("{t:?}"))
                            .collect::<Vec<_>>()
                            .join(" · "),
                    );
                }
                ui.label(format!("Object #{}", object.id.0));
                if let Some(front) = view.transformed_fronts.get(&object.id) {
                    ui.label(format!("Transformed from {front}"));
                }
                ui.label(format!("Owner: {}", player(object.owner)));
                ui.label(format!("Controller: {}", player(object.controller)));
                ui.label(format!("Zone: {:?}", object.zone));
                if object.tapped {
                    ui.label("Tapped");
                }
                if object.token {
                    ui.label("Token");
                }
                for modification in modification_labels(object) {
                    ui.label(modification);
                }
                if let Some(stats) = view.creatures.iter().find(|c| c.object == object.id) {
                    ui.label(format!(
                        "Power / toughness: {} / {}",
                        stats.power, stats.toughness
                    ));
                    ui.label(format!("Marked damage: {}", stats.damage));
                }
                if let Some(name) = &object.chosen_name {
                    ui.label(format!("Chosen card name: {name}"));
                }
                if let Some(target) = object.attached_to {
                    let name = view
                        .state
                        .public_objects
                        .iter()
                        .find(|o| o.id == target)
                        .map_or("another permanent", |o| o.card.as_str());
                    ui.label(format!("Attached to {name}"));
                }
                if matches!(
                    definitions.get(&object.card),
                    Some(mtg_core::game::Definition::Class { .. })
                ) {
                    ui.label(format!("Class level {}", object.class_level));
                }
            } else {
                ui.label("Select a visible card to inspect its state.");
            }
        }
    }
}
fn prompt_label(prompt: Option<GamePrompt<'_>>, actor: Option<Player>) -> String {
    let Some(actor) = actor else {
        return "No pending decision at this checkpoint".into();
    };
    let label = match prompt {
        Some(GamePrompt::Opening(_)) => "opening-hand choice",
        Some(GamePrompt::Replacement(_)) => "choose a replacement effect",
        Some(GamePrompt::Legend(_)) => "choose which legendary permanent to keep",
        Some(GamePrompt::SiegeCast(_)) => "cast the defeated Siege transformed or decline",
        Some(GamePrompt::Resolution(_)) => "resolve a spell or ability",
        Some(GamePrompt::TriggerTarget(_)) => "choose a triggered ability's target",
        Some(GamePrompt::Triggers(_)) => "order triggered abilities",
        Some(GamePrompt::Turn(_)) => "combat or cleanup choice",
        Some(GamePrompt::Priority { .. }) => "priority — cast, activate or pass",
        None => "decision details are private to this player",
    };
    format!("{}: {label}", player(actor))
}
fn action_label(action: &Action) -> &'static str {
    match action {
        Action::PayWithManaAbilities { action, .. } => action_label(action),
        Action::BeginOnBattlefield { .. } => "chose opening-hand permanents",
        Action::Pass => "passed priority",
        Action::Mulligan { take: true } => "took a mulligan",
        Action::Mulligan { take: false } => "kept their hand",
        Action::Bottom { .. } => "put cards on the bottom",
        Action::Resolve { .. } => "made a resolution choice",
        Action::ChooseReplacement { .. } => "chose a replacement effect",
        Action::ChooseEntryCopy { template: Some(_) } => "chose a permanent to copy",
        Action::ChooseEntryCopy { template: None } => "declined to copy a permanent",
        Action::ChooseCreatureType { .. } => "chose a creature type",
        Action::ConfirmReplacement { accept: true, .. } => "accepted a replacement effect",
        Action::ConfirmReplacement { accept: false, .. } => "declined a replacement effect",
        Action::AllocateDamageShield { .. } => "allocated damage prevention",
        Action::KeepLegend { .. } => "kept a legendary permanent",
        Action::OrderTriggers { .. } => "ordered triggers",
        Action::ChooseTriggerTarget { .. } => "chose a trigger target",
        Action::ChooseTriggerDamage { .. } => "assigned triggered damage",
        Action::ActivateSacrificeOption { .. } => "activated a sacrifice ability",
        Action::TapForMana { .. } | Action::TapLand { .. } => "added mana",
        Action::ActivateTapAbility { .. }
        | Action::ActivateArtifactExile { .. }
        | Action::ActivateArtifactExileCards { .. }
        | Action::Crew { .. }
        | Action::ActivateArtifactReturn { .. } => "activated an ability",
        Action::ActivateChannel { .. } => "activated Channel",
        Action::ActivateNinjutsu { .. } => "activated Ninjutsu",
        Action::CastPaid { .. }
        | Action::Cast { .. }
        | Action::CastWithGift { .. }
        | Action::CastAlternative { .. }
        | Action::CastCreature { .. }
        | Action::CastCreatureWithDelve { .. }
        | Action::CastCreatureWithConvoke { .. }
        | Action::CastCreatureWithEscape { .. }
        | Action::CastSpell { .. }
        | Action::CastSpellPaid { .. }
        | Action::CastSpellWithX { .. }
        | Action::CastMode { .. }
        | Action::CastModeWithTargets { .. }
        | Action::CastModes { .. }
        | Action::CastTiered { .. }
        | Action::CastSplit { .. }
        | Action::CastDividedDamage { .. }
        | Action::CastReplicate { .. } => "cast a spell",
        Action::CastKicked { .. } => "cast a kicked spell",
        _ => "made a game decision",
    }
}
fn deck_view(ui: &mut Ui, view: &match_play::View) {
    ui.heading(player(view.actor));
    ui.columns(2, |columns| {
        for (ui, (name, cards)) in columns.iter_mut().zip([
            ("Main deck", &view.own_main),
            ("Sideboard", &view.own_sideboard),
        ]) {
            ui.label(
                RichText::new(format!("{name} · {} cards", cards.values().sum::<u32>()))
                    .color(ACCENT)
                    .strong(),
            );
            for (card, count) in cards {
                ui.label(format!("{count}  {card}"));
            }
        }
    });
    ui.add_space(12.0);
    ui.label(RichText::new("Cards seen from opponent").color(MUTED));
    ui.label(if view.seen_opponent.is_empty() {
        "None yet".into()
    } else {
        view.seen_opponent
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    });
}

#[cfg(test)]
mod playback_tests {
    use super::*;
    use mtg_replay::rules::{self, Case};

    #[test]
    fn playback_repaint_delay_tracks_navigation_speed_instead_of_50ms() {
        let case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
        ))
        .unwrap();
        let defs = mtg_cards::turn_scenario_definitions();
        let replay = Replay::game(rules::execute(&case, &defs).unwrap(), &defs).unwrap();
        let mut app = ReplayApp::from_replay(replay, "Playback delay test");
        let ctx = egui::Context::default();
        configure(&ctx);

        let run_once = |app: &mut ReplayApp, time: f64| {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1200., 800.),
                    )),
                    time: Some(time),
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            output.drop_without_applying_deltas();
            delay
        };

        let mut t = 0.0;
        for _ in 0..4 {
            t += 0.25;
            let _ = run_once(&mut app, t);
        }
        app.toggle_playback();
        // Let the Play -> Pause transition settle across animations, then inspect
        // the steady playback repaint delay.
        for _ in 0..3 {
            t += 0.25;
            let _ = run_once(&mut app, t);
        }
        app.last_step = Instant::now();
        t += 0.25;
        let delay_2x = run_once(&mut app, t);
        assert!(
            delay_2x >= std::time::Duration::from_millis(350)
                && delay_2x <= std::time::Duration::from_millis(505),
            "expected ~500 ms repaint delay at 2 steps/s, got {delay_2x:?}"
        );

        // At 1 step/s (1000 ms):
        app.navigation.set_speed(1);
        app.last_step = Instant::now();
        t += 0.016;
        let delay_1x = run_once(&mut app, t);
        assert!(
            delay_1x >= std::time::Duration::from_millis(850)
                && delay_1x <= std::time::Duration::from_millis(1005),
            "expected ~1000 ms repaint delay at 1 step/s, got {delay_1x:?}"
        );

        // At 4 steps/s (250 ms):
        app.navigation.set_speed(4);
        app.last_step = Instant::now();
        t += 0.016;
        let delay_4x = run_once(&mut app, t);
        assert!(
            delay_4x >= std::time::Duration::from_millis(150)
                && delay_4x <= std::time::Duration::from_millis(255),
            "expected ~250 ms repaint delay at 4 steps/s, got {delay_4x:?}"
        );
    }
}

#[cfg(all(test, feature = "gui-tests"))]
mod radiation_tests {
    use super::*;
    use crate::replay::GameFrame;
    use egui_kittest::{Harness, kittest::Queryable};
    use mtg_core::game::{Game, PlayerTriggeredAbility, Setup, Spell};
    #[test]
    fn both_perspectives_show_rad_counters_and_sourceless_stack_label() {
        for perspective in [Player::One, Player::Two] {
            let definitions = mtg_cards::turn_scenario_definitions();
            let game = Game::with_turns(
                &definitions,
                &Setup {
                    active: Player::One,
                    life: [20; 2],
                    objects: vec![],
                },
            )
            .unwrap();
            let mut view = game.observe(perspective);
            view.state.player_counters[1].insert(mtg_core::PlayerCounterKind::Rad, 4);
            view.stack.push(Spell {
                cost_choice: None,
                object: ObjectId(9),
                controller: Player::Two,
                kind: SpellKind::PlayerTrigger {
                    ability: PlayerTriggeredAbility::Radiation,
                },
            });
            let mut board = board::BoardState::default();
            let mut h = Harness::builder()
                .with_size([1000.0, 900.0])
                .build_ui(move |ui| {
                    let frame = GameFrame {
                        observation: &view,
                        decision_actor: Some(Player::Two),
                        prompt: None,
                        previous_decision: None,
                        next_decision: None,
                        match_score: None,
                    };
                    let projection = board::Board::replay(
                        &frame,
                        Position::Game {
                            number: 1,
                            checkpoint: 0,
                        },
                        None,
                    );
                    let regions = board::Regions::measure(ui);
                    projection.show(ui, &regions, &mut board, &definitions);
                });
            h.run();
            h.get_by_label("4 rad counters");
            h.get_by_label("Stack · 1").click_accesskit();
            h.run();
            h.get_by_label("Radiation — triggered ability");
        }
    }
}
