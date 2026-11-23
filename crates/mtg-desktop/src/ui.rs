//! Native replay-board spike. Rules execution stays behind the verified model.
use crate::replay::{Content, GameFrame, GamePrompt, Inspection, Position, Replay};
use eframe::egui::{self, Color32, RichText, Ui};
use mtg_core::{
    ObjectId, Player, PublicObject, Zone,
    game::{
        Action, CastCostChoice, Effect, EmblemAbility, Instruction, LookChoice, Progress,
        SpellKind, Step, Target, View,
    },
};
use mtg_policy::match_play;
use mtg_runner::matches::Phase;
use std::{
    path::Path,
    time::{Duration, Instant},
};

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

pub fn configure(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = BG;
    style.visuals.override_text_color = Some(INK);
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
    Zone(Player, Zone),
}

pub struct ReplayApp {
    replay: Option<Replay>,
    path: String,
    title: String,
    error: Option<String>,
    pending: Option<crate::worker_process::Process>,
    perspective: Player,
    inspect: bool,
    selected: Option<ObjectId>,
    detail: Detail,
    playing: bool,
    last_step: Instant,
    path_has_focus: bool,
}
impl Default for ReplayApp {
    fn default() -> Self {
        Self {
            replay: None,
            path: String::new(),
            title: "No recording open".into(),
            error: None,
            pending: None,
            perspective: Player::One,
            inspect: false,
            selected: None,
            detail: Detail::Stack,
            playing: false,
            last_step: Instant::now(),
            path_has_focus: false,
        }
    }
}
impl ReplayApp {
    pub fn from_replay(mut replay: Replay, title: impl Into<String>) -> Self {
        replay.set_perspective(Player::One);
        replay.set_inspection(false);
        Self {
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
        // Replacing or dropping a load cancels its own process; there is no
        // process-global permit that a stuck verification can retain.
        self.pending = None;
        self.path = path.clone();
        self.error = None;
        self.playing = false;
        let ctx = ctx.clone();
        self.pending = Some(crate::worker_process::Process::start(
            crate::worker_process::Task::Replay(path.into()),
            move || ctx.request_repaint(),
        ));
    }
    fn receive(&mut self) {
        let Some(result) = self
            .pending
            .as_ref()
            .and_then(|process| process.take_replay())
        else {
            return;
        };
        self.pending = None;
        match result {
            Ok(transfer) => {
                let mut replay = transfer.into_replay();
                replay.set_perspective(self.perspective);
                replay.set_inspection(self.inspect);
                self.replay = Some(replay);
                self.title = Path::new(&self.path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                self.selected = None;
                self.detail = Detail::Stack;
            }
            Err(error) => self.error = Some(error),
        }
    }
    fn seek(&mut self, cursor: usize) {
        if let Some(replay) = &mut self.replay {
            if let Err(error) = replay.seek(cursor) {
                self.error = Some(error.to_string());
            }
            self.selected = None;
        }
        self.playing = false;
    }
    pub fn show(&mut self, root: &mut Ui) {
        self.receive();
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
        if !self.path_has_focus
            && let Some(replay) = &self.replay
        {
            let cursor = replay.cursor();
            let last = replay.frame_count() - 1;
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)) {
                self.seek((cursor + 1).min(last));
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)) {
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
        if self.playing {
            if self.last_step.elapsed() >= Duration::from_millis(650) {
                if let Some(replay) = &mut self.replay {
                    self.playing = replay.step_forward();
                }
                self.selected = None;
                self.last_step = Instant::now();
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        egui::Panel::top("header")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(16))
            .show(root, |ui| {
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
                        ui.spinner();
                        ui.label("Verifying recording…");
                        if ui.button("Cancel replay load").clicked() {
                            self.pending = None;
                            self.error = None;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    let label = ui.label("Recording");
                    let entry = ui.add(
                        egui::TextEdit::singleline(&mut self.path)
                            .desired_width((ui.available_width() - 160.0).max(160.0))
                            .hint_text("Path to a game or match .json"),
                    );
                    self.path_has_focus = entry.has_focus();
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
            .frame(egui::Frame::new().fill(PANEL).inner_margin(16))
            .show(root, |ui| self.timeline(ui));
        let Some(replay) = &self.replay else {
            egui::CentralPanel::default().show(root, |ui| {
                ui.add_space(70.0); ui.heading("Follow every decision.");
                ui.label("Open a verified game or match recording to explore the board, stack and choices.");
                ui.add_space(16.0); ui.label("Drop a JSON recording here, or enter its path above.");
                ui.label(RichText::new("Replay inspection • Read-only").color(MUTED));
            });
            return;
        };
        let frame = replay.frame();
        let inspection = replay.inspection();
        let selected = &mut self.selected;
        let detail = &mut self.detail;
        match &frame.content {
            Content::Game(game) => {
                let narrow = root.available_width() < 1100.0;
                let other_hand = match &inspection {
                    Some(Inspection::Game { checkpoint, .. }) => Some(
                        checkpoint.observations[self.perspective.opponent().index()]
                            .state
                            .own_hand
                            .as_slice(),
                    ),
                    _ => None,
                };
                // Narrow windows stack the detail pane below the board inside a scroll area.
                if !narrow {
                    egui::Panel::right("details")
                        .exact_size(310.0)
                        .frame(egui::Frame::new().fill(PANEL).inner_margin(18))
                        .show(root, |ui| {
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                details(
                                    ui,
                                    game,
                                    other_hand,
                                    selected,
                                    detail,
                                    replay.definitions(),
                                )
                            });
                        });
                }
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(BG).inner_margin(18))
                    .show(root, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("board-scroll")
                            .show(ui, |ui| {
                                let before_detail = *detail;
                                let before_selected = *selected;
                                game_heading(ui, game, frame.position);
                                player_area(
                                    ui,
                                    game,
                                    self.perspective.opponent(),
                                    other_hand,
                                    selected,
                                    detail,
                                    replay.definitions(),
                                );
                                ui.add_space(10.0);
                                player_area(
                                    ui,
                                    game,
                                    self.perspective,
                                    Some(&game.observation.state.own_hand),
                                    selected,
                                    detail,
                                    replay.definitions(),
                                );
                                if narrow {
                                    ui.add_space(18.0);
                                    let pane = ui
                                        .scope(|ui| {
                                            details(
                                                ui,
                                                game,
                                                other_hand,
                                                selected,
                                                detail,
                                                replay.definitions(),
                                            )
                                        })
                                        .response
                                        .rect;
                                    if *detail != before_detail
                                        || (*selected != before_selected && selected.is_some())
                                    {
                                        ui.scroll_to_rect(pane, Some(egui::Align::Min));
                                    }
                                }
                            });
                    });
            }
            Content::Match(frame) => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(BG).inner_margin(24))
                    .show(root, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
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
        self.playing = !self.playing;
        self.last_step = Instant::now();
    }
    fn timeline(&mut self, ui: &mut Ui) {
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
                    "Match setup".into()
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
                            self.selected = None;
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
                    self.selected = None;
                    if let Some(r) = &mut self.replay {
                        r.set_perspective(actor);
                    }
                }
            }
            if ui
                .checkbox(&mut self.inspect, "Private inspection")
                .changed()
            {
                self.selected = None;
                if let Some(r) = &mut self.replay {
                    r.set_inspection(self.inspect);
                }
            }
        });
        ui.horizontal(|ui| {
            let mut position = self.replay.as_ref().unwrap().cursor();
            let label = ui.label("Timeline");
            ui.spacing_mut().slider_width = (ui.available_width() - 180.0).max(100.0);
            ui.add(egui::Slider::new(&mut position, 0..=last).show_value(false))
                .labelled_by(label.id);
            if position != self.replay.as_ref().unwrap().cursor() {
                self.seek(position);
            }
            ui.label(format!("Frame {} / {}", position + 1, last + 1));
        });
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
fn game_heading(ui: &mut Ui, game: &GameFrame<'_>, position: Position) {
    let Position::Game { number, checkpoint } = position else {
        return;
    };
    ui.horizontal_wrapped(|ui| {
        ui.heading(format!("Game {number}"));
        if let Some(turn) = &game.observation.turn {
            ui.label(format!(
                "Turn {} · {} · {}",
                turn.number,
                player(turn.active),
                phase(turn.step)
            ));
        } else {
            ui.label("Opening hands");
        }
        ui.label(RichText::new(format!("Decision {checkpoint}")).color(MUTED));
    });
    match game.observation.progress {
        Progress::Winner(p) => {
            ui.colored_label(ACCENT, format!("{} wins this game", player(p)));
        }
        Progress::Draw => {
            ui.colored_label(ACCENT, "This game is a draw");
        }
        _ => {}
    }
    ui.add_space(8.0);
}
pub(crate) fn player_area(
    ui: &mut Ui,
    game: &GameFrame<'_>,
    actor: Player,
    hand: Option<&[PublicObject]>,
    selected: &mut Option<ObjectId>,
    detail: &mut Detail,
    definitions: &mtg_core::game::Definitions,
) {
    let view = game.observation;
    let index = actor.index();
    let revealed: Vec<_> = view
        .revealed_hand
        .iter()
        .filter(|card| card.owner == actor)
        .collect();
    let hidden_count = view.state.hand_sizes[index].saturating_sub(revealed.len());
    let own = actor == view.state.actor;
    egui::Frame::new()
        .fill(if own { TABLE } else { PANEL })
        .corner_radius(10)
        .inner_margin(14)
        .stroke(egui::Stroke::new(
            1.0,
            if game.decision_actor == Some(actor) {
                ACCENT
            } else {
                Color32::from_rgb(49, 67, 67)
            },
        ))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(player(actor)).strong().size(20.0));
                ui.label(
                    RichText::new(format!("{} life", view.state.life[index]))
                        .size(24.0)
                        .color(ACCENT),
                );
                for (kind, count) in &view.state.player_counters[index] {
                    match kind {
                        mtg_core::PlayerCounterKind::Rad => {
                            ui.label(format!("{count} rad counters"));
                        }
                        mtg_core::PlayerCounterKind::Energy => {
                            ui.label(format!("{count} energy"));
                        }
                    }
                }
                if game.decision_actor == Some(actor) {
                    ui.label(RichText::new("TO ACT").small().color(ACCENT));
                }
                ui.label(format!(
                    "Library {} · Hand {}",
                    view.state.library_sizes[index], view.state.hand_sizes[index]
                ));
                for emblem in view.emblems.iter().filter(|emblem| emblem.player == actor) {
                    ui.label(match emblem.ability {
                        EmblemAbility::NoMaximumHandSize => "Emblem · No maximum hand size",
                        EmblemAbility::DrawOnSpellCast => {
                            "Emblem · Whenever you cast a spell, draw a card"
                        }
                        EmblemAbility::NinjaAnthem => "Emblem · Ninjas you control get +1/+1",
                    });
                }
                for (zone, name) in [(Zone::Graveyard, "graveyard"), (Zone::Exile, "exile")] {
                    let count = view
                        .state
                        .public_objects
                        .iter()
                        .filter(|o| o.zone == zone && o.owner == actor)
                        .count();
                    if ui
                        .small_button(format!("{} {name} ({count})", player(actor)))
                        .clicked()
                    {
                        *detail = Detail::Zone(actor, zone);
                    }
                }
            });
            let mana = view.mana[index];
            if mana.iter().any(|n| *n > 0) {
                ui.label(format!(
                    "Mana   W {}   U {}   B {}   R {}   G {}   C {}",
                    mana[0], mana[1], mana[2], mana[3], mana[4], mana[5]
                ));
            }
            let restricted = view.noncreature_spell_mana[index];
            if restricted.iter().any(|n| *n > 0) {
                ui.label(format!(
                    "Noncreature spells only   W {}   U {}   B {}   R {}   G {}   C {}",
                    restricted[0],
                    restricted[1],
                    restricted[2],
                    restricted[3],
                    restricted[4],
                    restricted[5]
                ));
            }
            ui.label(RichText::new("BATTLEFIELD").small().color(MUTED));
            let objects: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield && o.controller == actor)
                .collect();
            if objects.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new("Battlefield empty").color(MUTED));
                ui.add_space(8.0);
            } else {
                ui.horizontal_wrapped(|ui| {
                    for object in objects {
                        card(ui, object, view, selected, detail, definitions);
                    }
                });
            }
            ui.add_space(10.0);
            ui.label(
                RichText::new(if own {
                    "YOUR HAND"
                } else if !revealed.is_empty() && hidden_count == 0 {
                    "OPPONENT HAND · REVEALED"
                } else if hand.is_some() {
                    "OPPONENT HAND · PRIVATE INSPECTION"
                } else if !revealed.is_empty() {
                    "OPPONENT HAND · PARTIALLY REVEALED"
                } else {
                    "OPPONENT HAND · HIDDEN"
                })
                .small()
                .color(if !own && (hand.is_some() || !revealed.is_empty()) {
                    ACCENT
                } else {
                    MUTED
                }),
            );
            egui::ScrollArea::horizontal()
                .id_salt(("hand", actor.index()))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(cards) = hand {
                            if cards.is_empty() {
                                ui.label("Empty hand");
                            }
                            for object in cards {
                                card(ui, object, view, selected, detail, definitions);
                            }
                        } else {
                            for object in &revealed {
                                card(ui, object, view, selected, detail, definitions);
                            }
                            for _ in 0..hidden_count {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(58.0, 78.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter()
                                    .rect_filled(rect, 7, Color32::from_rgb(43, 65, 69));
                                ui.painter().rect_stroke(
                                    rect.shrink(7.0),
                                    4,
                                    egui::Stroke::new(1.0, MUTED),
                                    egui::StrokeKind::Inside,
                                );
                            }
                        }
                    });
                });
        });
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
fn card(
    ui: &mut Ui,
    object: &PublicObject,
    view: &View,
    selected: &mut Option<ObjectId>,
    detail: &mut Detail,
    definitions: &mtg_core::game::Definitions,
) {
    let stats = view.creatures.iter().find(|c| c.object == object.id);
    let mut label = object.card.clone();
    if object.token {
        label.push_str("\nToken");
    }
    if let Some(name) = &object.chosen_name {
        label.push_str(&format!("\nNaming: {name}"));
    }
    for modification in modification_labels(object) {
        label.push_str(&format!("\n{modification}"));
    }
    if let Some(stats) = stats {
        label.push_str(&format!("\n{} / {}", stats.power, stats.toughness));
        if stats.damage > 0 {
            label.push_str(&format!(" · {} damage", stats.damage));
        }
    }
    if matches!(
        definitions.get(&object.card),
        Some(mtg_core::game::Definition::Class { .. })
    ) {
        label.push_str(&format!("\nLevel {}", object.class_level));
    }
    if object.tapped {
        label.push_str("\nTapped");
    }
    if object.attached_to.is_some() {
        label.push_str("\nAttached");
    }
    let fill = if object.tapped {
        Color32::from_rgb(57, 61, 61)
    } else {
        Color32::from_rgb(48, 70, 65)
    };
    let size = egui::vec2(140.0, 92.0);
    let id = ui.make_persistent_id(("card", object.id.0));
    // Reserve the full tile before creating its ID scope so the wrapping
    // battlefield layout can move it to the next row.
    let response = ui
        .allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| {
                ui.add_sized(
                    size,
                    egui::Button::new(RichText::new(label).color(INK))
                        .wrap()
                        .fill(fill)
                        .selected(*selected == Some(object.id)),
                )
            })
            .inner
        })
        .inner;
    if response.clicked() {
        *selected = Some(object.id);
        *detail = Detail::Card;
    }
}
pub(crate) fn details(
    ui: &mut Ui,
    game: &GameFrame<'_>,
    other_hand: Option<&[PublicObject]>,
    selected: &mut Option<ObjectId>,
    detail: &mut Detail,
    definitions: &mtg_core::game::Definitions,
) {
    ui.horizontal(|ui| {
        ui.selectable_value(detail, Detail::Stack, "Stack");
        ui.selectable_value(detail, Detail::Card, "Card details");
    });
    ui.separator();
    let view = game.observation;
    if let Some(name) = &view.named_card {
        ui.label(format!("Named · {name}"));
    }
    if !view.revealed_cards.is_empty() {
        ui.label(format!("Revealed · {}", view.revealed_cards.join(", ")));
    }
    match *detail {
        Detail::Stack => {
            ui.heading(format!("Stack · {}", view.stack.len()));
            if view.stack.is_empty() {
                ui.label(RichText::new("Nothing waiting to resolve").color(MUTED));
            }
            for spell in view.stack.iter().rev() {
                let card = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == spell.object)
                    .map(|o| o.card.as_str());
                let name = match &spell.kind {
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
                        ui.label(RichText::new(name).strong());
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
            ui.add_space(18.0);
            ui.heading("Decision");
            ui.label(prompt_label(game.prompt, game.decision_actor));
            if let Some(previous) = &game.previous_decision {
                ui.add_space(10.0);
                ui.label(RichText::new("Previous action").color(MUTED));
                ui.label(format!(
                    "{}: {}",
                    player(previous.actor),
                    previous
                        .action
                        .map(action_label)
                        .unwrap_or("private choice")
                ));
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
                ui.heading(&object.card);
                ui.add_space(10.0);
                if let Some(definition) = definitions.get(&object.card) {
                    ui.label(
                        definition
                            .card_types()
                            .iter()
                            .map(|t| format!("{t:?}"))
                            .collect::<Vec<_>>()
                            .join(" · "),
                    );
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
        Detail::Zone(actor, zone) => {
            ui.heading(format!("{} · {:?}", player(actor), zone));
            let cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == actor && o.zone == zone)
                .collect();
            if cards.is_empty() {
                ui.label("No cards in this zone");
            }
            for object in cards {
                if ui.button(&object.card).clicked() {
                    *selected = Some(object.id);
                    *detail = Detail::Card;
                }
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

#[cfg(all(test, feature = "gui-tests"))]
mod radiation_tests {
    use super::*;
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
                    let mut selected = None;
                    let mut detail = Detail::Stack;
                    player_area(
                        ui,
                        &frame,
                        Player::Two,
                        None,
                        &mut selected,
                        &mut detail,
                        &definitions,
                    );
                    details(ui, &frame, None, &mut selected, &mut detail, &definitions);
                });
            h.run();
            h.get_by_label("4 rad counters");
            h.get_by_label("Radiation — triggered ability");
        }
    }
}
