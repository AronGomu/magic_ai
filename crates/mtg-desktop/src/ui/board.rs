//! Borrowed board projections. Only the live host owns a form or sends commands.
//! Replay supplies redacted decision contexts and the preview only a visible view.
use super::preferences::{Layout as BoardLayout, Pane, Preferences, shortcut};
use super::{
    ACCENT, BG, Detail, INK, MUTED, PANEL, TABLE, action_label, details, phase, player,
    prompt_label,
};
use crate::decisions::board::Offers;
use crate::replay::{GameFrame, Position};
use eframe::egui::{self, Align, Color32, Id, Layout, Rect, Response, RichText, Ui};
use mtg_core::{
    ObjectId, Player, PublicObject, Zone,
    game::{CreatureState, Definitions, EmblemAbility, Progress, Step, Target, View},
};
use mtg_runner::session::{Frame, Prompt, Status};
use std::collections::HashMap;

#[path = "activity.rs"]
mod activity;
pub(crate) use activity::History;
#[path = "actions.rs"]
mod actions;
#[path = "lanes.rs"]
mod lanes;
#[path = "zones.rs"]
mod zones;

const EDGE: Color32 = Color32::from_rgb(50, 70, 72);
const MINT: Color32 = Color32::from_rgb(143, 219, 194);
pub(crate) const STEPS: [Step; 12] = [
    Step::Upkeep,
    Step::Draw,
    Step::PrecombatMain,
    Step::BeginningCombat,
    Step::DeclareAttackers,
    Step::DeclareBlockers,
    Step::FirstStrikeDamage,
    Step::CombatDamage,
    Step::EndCombat,
    Step::PostcombatMain,
    Step::End,
    Step::Cleanup,
];

#[derive(Default)]
pub(crate) struct BoardState {
    chosen: Option<usize>,
    anchors: std::collections::BTreeMap<Target, Rect>,
    selected: Option<ObjectId>,
    drawer: Option<Drawer>,
    log: activity::Filter,
    zone: zones::Options,
    pin: Option<zones::Pin>,
    opener: Option<Id>,
    restore: Option<Id>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Drawer {
    Info(Detail),
    Phases,
    Activity,
    Zones,
    Zone(Player, Zone),
}

impl BoardState {
    pub(crate) fn drawer_open(&self) -> bool {
        self.drawer.is_some() || self.pin.is_some()
    }

    pub(super) fn activity_open(&self) -> bool {
        self.drawer == Some(Drawer::Activity)
    }

    pub(crate) fn advance(&mut self) {
        // Preserve only readers that re-project each row from the next view.
        if !self.activity_open() {
            let pin = self.pin.take();
            *self = Self {
                pin,
                ..Default::default()
            };
        }
    }

    pub(crate) fn dismiss(&mut self) -> bool {
        if self.drawer.take().is_some() {
            self.restore = self.opener.take();
        } else if let Some(pin) = self.pin.take() {
            self.restore = pin.opener;
        } else {
            return false;
        }
        self.selected = None;
        self.log = Default::default();
        self.zone = Default::default();
        true
    }

    fn open(&mut self, drawer: Drawer, opener: Id) {
        // Directory buttons disappear when their zone opens.
        if !(self.drawer == Some(Drawer::Zones) && matches!(drawer, Drawer::Zone(..))) {
            self.opener = Some(opener);
        }
        self.drawer = Some(drawer);
        self.selected = None;
        self.log = Default::default();
        self.zone = Default::default();
    }

    fn toggle(&mut self, button: &Response, drawer: Drawer, hotkey: bool) {
        if hotkey || button.clicked() {
            if self.drawer == Some(drawer) {
                self.dismiss();
            } else {
                self.open(drawer, button.id);
            }
            button.ctx.request_repaint();
        }
    }
}

enum Mode<'a> {
    Live { title: &'static str, priority: bool },
    Replay(&'a GameFrame<'a>, usize),
    Preview,
}

pub(crate) struct Board<'a> {
    view: &'a View,
    creatures: HashMap<u64, &'a CreatureState>,
    actor: Option<Player>,
    number: u32,
    score: Option<([u8; 2], u32)>,
    mode: Mode<'a>,
    layout: BoardLayout,
    history: Option<&'a History>,
    offers: Option<(u64, &'a Offers)>,
    inspected: Option<&'a [PublicObject]>,
}

fn creature_map(view: &View) -> HashMap<u64, &CreatureState> {
    let mut map = HashMap::with_capacity(view.creatures.len());
    for c in &view.creatures {
        map.entry(c.object.0).or_insert(c);
    }
    map
}

impl<'a> Board<'a> {
    pub(crate) fn live(
        frame: &'a Frame,
        view: &'a View,
        query: Option<&Prompt>,
        inspected: Option<&'a [PublicObject]>,
        offers: Option<(u64, &'a Offers)>,
    ) -> Self {
        let actor = match frame.status {
            Status::Decision { actor, .. } => Some(actor),
            _ => None,
        };
        let prompt = query.or(frame.prompt.as_ref());
        let question = match prompt {
            Some(Prompt::Priority(_)) => "Priority",
            Some(Prompt::Opening(_)) => "Opening hand",
            Some(Prompt::ManaPayment(_)) => "Payment",
            Some(Prompt::Turn(_)) => "Turn decision",
            Some(Prompt::Resolution(_)) => "Resolution",
            Some(_) => "Decision",
            None => "Waiting",
        };
        let score = &frame.match_view;
        Self {
            view,
            creatures: creature_map(view),
            actor,
            number: score.completed_games + 1,
            score: Some((score.wins, score.draws)),
            offers,
            history: None,
            layout: Default::default(),
            mode: Mode::Live {
                title: question,
                priority: matches!(prompt, Some(Prompt::Priority(_))),
            },
            inspected,
        }
    }

    pub(crate) fn replay(
        game: &'a GameFrame<'a>,
        position: Position,
        inspected: Option<&'a [PublicObject]>,
    ) -> Self {
        let Position::Game { number, checkpoint } = position else {
            unreachable!("game content has a game position")
        };
        Self {
            view: game.observation,
            creatures: creature_map(game.observation),
            actor: game.decision_actor,
            number,
            score: game.match_score.map(|s| (s.wins, s.draws)),
            offers: None,
            history: None,
            layout: Default::default(),
            mode: Mode::Replay(game, checkpoint),
            inspected,
        }
    }

    pub(crate) fn preview(view: &'a View, actor: Player) -> Self {
        Self {
            view,
            creatures: creature_map(view),
            actor: Some(actor),
            number: 1,
            score: None,
            offers: None,
            history: None,
            layout: Default::default(),
            mode: Mode::Preview,
            inspected: None,
        }
    }

    pub(crate) fn with_history(mut self, history: &'a History) -> Self {
        self.history = Some(history);
        self
    }

    pub(crate) fn show(
        mut self,
        ui: &mut Ui,
        regions: &Regions,
        state: &mut BoardState,
        defs: &Definitions,
    ) {
        self.layout = regions.layout;
        state.chosen = None;
        state.anchors.clear();
        let viewer = self.view.state.actor;
        if let Some(id) = state.restore.take() {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let mut board = region(ui, "table", regions.table);
        let mut rail = region(ui, "players", regions.rail);
        for (seat, rect) in [
            (viewer.opponent(), regions.opponent),
            (viewer, regions.viewer),
        ] {
            let mut seat_ui = region(&mut rail, seat.index(), rect);
            self.player_area(&mut seat_ui, seat, state);
        }
        if let Some(rect) = regions.phases {
            let mut phases = region(ui, "turn", rect);
            scroll(&mut phases, "turn-scroll", |ui| self.phases(ui));
        }
        if let Some(rect) = regions.activity {
            let mut activity = region(&mut rail, "activity", rect);
            scroll(&mut activity, "activity-scroll", |ui| {
                if state.activity_open() {
                    ui.strong("Activity");
                    ui.weak("Log open on the board");
                } else {
                    self.activity(ui, None);
                }
            });
        }
        self.toolbar(&mut board, state, regions.phases.is_none());
        let available = board.available_rect_before_wrap();
        let (middle, hand) =
            regions.rows(available, board.text_style_height(&egui::TextStyle::Body));
        let mut field = region(&mut board, "field", middle);
        if state.drawer.is_some() {
            self.drawer(&mut field, state, defs);
        } else if state.pin.is_some() {
            self.pinned(&mut field, state, defs);
        } else {
            self.battlefield(&mut field, state, defs);
        }
        let mut hand_ui = region(&mut board, "hand", hand);
        self.hand(&mut hand_ui, viewer, state, defs);
        self.overlay(ui, state);
        if state.chosen.is_some() && state.drawer.is_some() {
            state.dismiss();
        }
    }
}

/// Keep a separate scroll region for the form. Hiding a secondary rail never
/// shrinks a form just to make room for a phase label or a long activity list.
pub(crate) struct Regions {
    layout: BoardLayout,
    rail: Rect,
    table: Rect,
    opponent: Rect,
    viewer: Rect,
    phases: Option<Rect>,
    activity: Option<Rect>,
    decision: Rect,
}

impl Regions {
    pub(crate) fn measure(ui: &Ui) -> Self {
        Self::with_layout(ui, Preferences::applied(ui.ctx()).live)
    }
    pub(crate) fn with_layout(ui: &Ui, layout: BoardLayout) -> Self {
        use Pane::*;
        let all = ui.available_rect_before_wrap();
        let height = ui.text_style_height(&egui::TextStyle::Body);
        let width = |s: &str| {
            ui.fonts_mut(|f| {
                f.layout_no_wrap(
                    s.to_owned(),
                    egui::TextStyle::Button.resolve(ui.style()),
                    INK,
                )
                .rect
                .width()
            })
        };
        let text_scale = f32::from(layout.decision_text) / 100.;
        let fraction = |axis: f32, p: u8| axis * f32::from(p) / 100.;
        let side_w = (width("Confirm damage assignment") * text_scale + 54.)
            .max(245.)
            .max(fraction(all.width(), layout.rail_width))
            .min(all.width() * 0.43);
        let turn_w = (width("Beginning of combat") + 44.)
            .max(158.)
            .max(fraction(all.width(), layout.phase_width));
        let min_table = (width("Player 1 · Main phase") + 60.) * 2.5;
        let separate =
            all.width() >= side_w + turn_w + min_table + 20. && all.height() >= 26. * height;
        let table_w = (all.width() - side_w - 8. - if separate { turn_w + 8. } else { 0. }).max(0.);
        let mut x = all.left();
        let mut rail = Rect::NOTHING;
        let mut table = Rect::NOTHING;
        let mut phases = None;
        for pane in layout.columns {
            let w = match pane {
                Players => side_w,
                Table => table_w,
                Phases if separate => turn_w,
                _ => continue,
            };
            let rect = Rect::from_min_size(egui::pos2(x, all.top()), egui::vec2(w, all.height()));
            match pane {
                Players => rail = rect,
                Table => table = rect,
                _ => phases = Some(rect),
            }
            x += w + 8.;
        }
        let seat_h = (height * 5. + 18.).min(rail.height() * 0.24);
        let log_h = fraction(rail.height(), layout.log_height);
        let free = rail.height() - 2. * seat_h - 12.;
        let show_log =
            rail.height() >= 33. * height && free - log_h - 6. >= height * 8. * text_scale;
        let mut y = rail.top();
        let mut opponent = Rect::NOTHING;
        let mut viewer = Rect::NOTHING;
        let mut decision = Rect::NOTHING;
        let mut activity = None;
        for pane in layout.rail {
            let h = match pane {
                Opponent | Viewer => seat_h,
                Log if show_log => log_h,
                Decision => (free - if show_log { log_h + 6. } else { 0. }).max(0.),
                _ => continue,
            };
            let rect = Rect::from_min_size(egui::pos2(rail.left(), y), egui::vec2(rail.width(), h));
            match pane {
                Opponent => opponent = rect,
                Viewer => viewer = rect,
                Decision => decision = rect,
                _ => activity = Some(rect),
            }
            y += h + 6.;
        }
        Self {
            layout,
            rail,
            table,
            opponent,
            viewer,
            phases,
            activity,
            decision,
        }
    }

    fn rows(&self, available: Rect, line: f32) -> (Rect, Rect) {
        let h = available.height().max(0.);
        let hand_h = (h * f32::from(self.layout.hand_height) / 100.)
            .max(3.5 * line + 22.)
            .min(h * 0.38);
        let mut hand = available;
        let mut field = available;
        if self.layout.rows[0] == Pane::Hand {
            hand.max.y = available.top() + hand_h;
            field.min.y = (hand.bottom() + 6.).min(available.bottom());
        } else {
            hand.min.y = available.bottom() - hand_h;
            field.max.y = (hand.top() - 6.).max(available.top());
        }
        (field, hand)
    }

    /// Reuse the board's responsive split calculations for the settings map.
    pub(crate) fn diagram(&self, line: f32, columns: bool) -> Vec<(Pane, Rect)> {
        use Pane::*;
        let mut panes = if columns {
            vec![(Players, self.rail), (Table, self.table)]
        } else {
            let (field, hand) = self.rows(self.table, line);
            let mut rows = vec![
                (Opponent, self.opponent),
                (Decision, self.decision),
                (Viewer, self.viewer),
                (Battlefield, field),
                (Hand, hand),
            ];
            if let Some(log) = self.activity {
                rows.push((Log, log));
            }
            rows
        };
        if let Some(phases) = self.phases {
            panes.push((Phases, phases));
        }
        panes
    }

    pub(crate) fn decision(&self, ui: &mut Ui, show: impl FnOnce(&mut Ui)) {
        let mut form = region(ui, "decision", self.decision);
        if self.layout.decision_text != 100 {
            for font in form.style_mut().text_styles.values_mut() {
                font.size *= f32::from(self.layout.decision_text) / 100.;
            }
        }
        scroll(&mut form, "form", show);
    }
}

fn region(ui: &mut Ui, name: impl std::hash::Hash + std::fmt::Debug, bounds: Rect) -> Ui {
    use egui::emath::GuiRounding;
    // The scroll offset is rounded to physical pixels. Align percentage-based
    // pane edges with it so the last focused row can scroll completely into view.
    let bounds = bounds.round_to_pixels(ui.ctx().pixels_per_point());
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(name)
            .max_rect(bounds)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(bounds));
    child.spacing_mut().item_spacing = egui::vec2(6., 5.);
    child.spacing_mut().button_padding = egui::vec2(7., 5.);
    child
}

fn scroll(ui: &mut Ui, id: &'static str, show: impl FnOnce(&mut Ui)) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 8, PANEL);
    let mut inner = region(ui, id, rect.shrink(8.));
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(&mut inner, |ui| {
            ui.set_width(ui.available_width());
            show(ui);
            follow(ui);
        });
}

// Scroll passive text without requiring a focus stop on every row.
pub(crate) fn page(ui: &Ui) {
    if ui.is_enabled() && !ui.ctx().text_edit_focused() && !egui::Popup::is_any_open(ui.ctx()) {
        for (key, direction) in [(egui::Key::PageDown, -1.), (egui::Key::PageUp, 1.)] {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                ui.scroll_with_delta_animation(
                    egui::vec2(0., direction * ui.clip_rect().height() * 0.8),
                    egui::style::ScrollAnimation::none(),
                );
            }
        }
    }
}

pub(crate) fn follow(ui: &Ui) {
    if let Some(id) = ui.memory(|m| m.focused())
        && let Some(control) = ui.ctx().read_response(id)
        && control.gained_focus()
        && ui.max_rect().intersects(control.rect)
    {
        control.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
}

impl Board<'_> {
    fn has_priority_prompt(&self) -> bool {
        match self.mode {
            Mode::Live { priority, .. } => priority,
            Mode::Replay(game, _) => matches!(
                game.prompt,
                Some(crate::replay::GamePrompt::Priority { .. })
            ),
            Mode::Preview => false,
        }
    }

    pub(crate) fn recorded(&self, ui: &mut Ui) {
        if let Mode::Replay(game, checkpoint) = self.mode {
            ui.label(
                RichText::new(format!("DECISION {checkpoint}"))
                    .small()
                    .color(ACCENT),
            );
            ui.strong("Decision prompt");
            ui.label(prompt_label(game.prompt, game.decision_actor));
            if let Some(crate::replay::GamePrompt::Priority {
                casts, activations, ..
            }) = game.prompt
            {
                ui.label(format!(
                    "{} cast options · {} activations",
                    casts.len(),
                    activations.len()
                ));
            }
            ui.separator();
            ui.strong("Recorded answer");
            if let Some(answer) = &game.next_decision {
                ui.label(format!(
                    "{} · {}",
                    player(answer.actor),
                    answer.action.map(action_label).unwrap_or("private choice")
                ));
            } else {
                ui.weak("No further decision recorded.");
            }
        }
    }

    fn player_area(&self, ui: &mut Ui, seat: Player, state: &mut BoardState) {
        let i = seat.index();
        let data = &self.view.state;
        let to_act = self.actor == Some(seat);
        let own = data.actor == seat;
        let inline_zones = ui.available_height()
            >= ui.text_style_height(&egui::TextStyle::Small) * 5. + 22.
            && data.player_counters[i].is_empty();
        scroll(ui, "seat", |ui| {
            ui.horizontal_wrapped(|ui| {
                let right = ui.available_rect_before_wrap().right();
                let mut header = ui.strong(player(seat)).rect;
                header.max.x = right;
                state.anchor(ui, Target::Player(seat), header);
                ui.label(
                    RichText::new(format!("{} life", data.life[i]))
                        .color(if own { MINT } else { ACCENT })
                        .strong(),
                );
                if to_act {
                    ui.label(RichText::new("TO ACT").small().color(ACCENT));
                }
            });
            self.menu(ui, state, Target::Player(seat));
            ui.label(
                RichText::new(format!(
                    "Library {} · Hand {}",
                    data.library_sizes[i], data.hand_sizes[i]
                ))
                .small()
                .color(MUTED),
            );
            for (counter, count) in &data.player_counters[i] {
                let kind = match counter {
                    mtg_core::PlayerCounterKind::Rad => "rad counters",
                    mtg_core::PlayerCounterKind::Energy => "energy",
                };
                ui.label(format!("{count} {kind}"));
            }
            if inline_zones && state.drawer != Some(Drawer::Zones) {
                ui.horizontal_wrapped(|ui| self.zone_buttons(ui, seat, state));
            }
            for (title, pool) in [
                ("Mana", self.view.mana[i]),
                (
                    "Noncreature spells only",
                    self.view.noncreature_spell_mana[i],
                ),
            ] {
                if pool.iter().any(|&v| v > 0) {
                    ui.label(format!(
                        "{title}   W {}   U {}   B {}   R {}   G {}   C {}",
                        pool[0], pool[1], pool[2], pool[3], pool[4], pool[5]
                    ));
                }
            }
            for emblem in self.view.emblems.iter().filter(|e| e.player == seat) {
                ui.label(match emblem.ability {
                    EmblemAbility::NoMaximumHandSize => "Emblem · No maximum hand size",
                    EmblemAbility::DrawOnSpellCast => {
                        "Emblem · Whenever you cast a spell, draw a card"
                    }
                    EmblemAbility::NinjaAnthem => "Emblem · Ninjas you control get +1/+1",
                });
            }
        });
    }

    fn phase_label(&self, step: Step) -> &'static str {
        if self.layout.short_phases {
            match step {
                Step::Draw => "Draw",
                Step::PrecombatMain => "Main 1",
                Step::BeginningCombat => "Combat",
                Step::DeclareAttackers => "Attack",
                Step::DeclareBlockers => "Block",
                Step::FirstStrikeDamage => "First strike",
                Step::CombatDamage => "Damage",
                Step::EndCombat => "Combat end",
                Step::PostcombatMain => "Main 2",
                Step::End => "End",
                _ => phase(step),
            }
        } else {
            phase(step)
        }
    }

    fn phases(&self, ui: &mut Ui) {
        ui.label(RichText::new("TURN").small().color(ACCENT));
        if let Some(turn) = &self.view.turn {
            ui.strong(format!("{} · {}", turn.number, player(turn.active)));
            ui.separator();
            for step in STEPS {
                if step == turn.step {
                    egui::Frame::new()
                        .fill(TABLE)
                        .inner_margin(5)
                        .corner_radius(5)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("› {}", self.phase_label(step)))
                                    .strong()
                                    .color(MINT),
                            );
                        });
                } else {
                    ui.label(RichText::new(self.phase_label(step)).small().color(MUTED));
                }
            }
        } else {
            ui.label("Opening hands");
        }
        ui.separator();
        ui.label(RichText::new("MATCH").small().color(ACCENT));
        ui.strong(format!("Game {}", self.number));
        if let Some(([first, second], draws)) = self.score {
            ui.label(format!("P1 {first}   ·   P2 {second}"));
            ui.label(format!("Draws {draws}"));
        } else {
            ui.weak("Single game");
        }
    }

    fn toolbar(&self, ui: &mut Ui, state: &mut BoardState, collapsed: bool) {
        let compact = ui.available_width() < 25. * ui.text_style_height(&egui::TextStyle::Body);
        ui.horizontal_wrapped(|ui| {
            if compact {
                ui.strong(format!("G{}", self.number));
            } else {
                ui.strong(format!("Game {}", self.number));
            }
            if let Some(turn) = &self.view.turn {
                if compact {
                    ui.small(format!(
                        "Turn {} · P{} · {}",
                        turn.number,
                        turn.active.index() + 1,
                        self.phase_label(turn.step)
                    ));
                } else {
                    ui.label(format!(
                        "Turn {} · {} · {}",
                        turn.number,
                        player(turn.active),
                        self.phase_label(turn.step)
                    ));
                }
            } else {
                ui.label("Opening hands");
            }
            match self.view.progress {
                Progress::Winner(p) => {
                    ui.colored_label(ACCENT, format!("{} wins this game", player(p)));
                }
                Progress::Draw => {
                    ui.colored_label(ACCENT, "This game is a draw");
                }
                _ => {
                    if let Some(actor) = self.actor {
                        if compact {
                            ui.label(
                                RichText::new(format!("P{} to act", actor.index() + 1))
                                    .small()
                                    .color(ACCENT),
                            );
                        } else {
                            ui.colored_label(ACCENT, format!("{} to act", player(actor)));
                        }
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let phases = collapsed || state.drawer == Some(Drawer::Phases);
            let keys = Preferences::applied(ui.ctx());
            let mut toggle = |label: &str, drawer: Drawer| {
                let key = match drawer {
                    Drawer::Activity => Some(keys.log),
                    Drawer::Zones => Some(keys.zones),
                    _ => None,
                };
                let mut button = ui.selectable_label(state.drawer == Some(drawer), label);
                let mut hotkey = false;
                if let Some(key) = key
                    && !matches!(self.mode, Mode::Preview)
                {
                    hotkey = shortcut(ui.ctx(), key);
                    button = button.on_hover_text(format!("{label} ({key})"));
                }
                state.toggle(&button, drawer, hotkey);
            };
            toggle(
                &format!("Stack · {}", self.view.stack.len()),
                Drawer::Info(Detail::Stack),
            );
            toggle("Zones", Drawer::Zones);
            toggle("Log", Drawer::Activity);
            if phases {
                toggle("Phases", Drawer::Phases);
            }
        });
    }

    fn drawer(&self, ui: &mut Ui, state: &mut BoardState, defs: &Definitions) {
        let Some(drawer) = state.drawer else { return };
        if ui.button("Return to battlefield").clicked() {
            state.dismiss();
            ui.ctx().request_repaint();
            return;
        }
        scroll(ui, "drawer", |ui| match drawer {
            Drawer::Info(mut detail) => {
                let mut selected = state.selected;
                details(
                    ui,
                    self.view,
                    self.inspected,
                    &mut selected,
                    &mut detail,
                    defs,
                    |ui, id, rect| {
                        let target = Target::Object(id);
                        state.anchor(ui, target, rect);
                        self.menu(ui, state, target);
                    },
                );
                state.selected = selected;
                state.drawer = Some(Drawer::Info(detail));
            }
            Drawer::Zones => {
                for seat in [self.view.state.actor, self.view.state.actor.opponent()] {
                    ui.strong(player(seat));
                    self.zone_buttons(ui, seat, state);
                }
            }
            Drawer::Zone(seat, zone) => self.zone_panel(ui, seat, zone, state, defs),
            Drawer::Activity => self.activity(ui, Some(&mut state.log)),
            Drawer::Phases => self.phases(ui),
        });
    }
}

/// Opening a new filter must also start a fresh text undo history, even if a
/// different perspective later opens the very same drawer.
#[derive(Default)]
struct Search {
    text: String,
    session: Option<u64>,
}

impl Search {
    fn show(&mut self, ui: &mut Ui, title: &'static str) {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = *self
            .session
            .get_or_insert_with(|| NEXT.fetch_add(1, Ordering::Relaxed));
        ui.horizontal_wrapped(|ui| {
            let label = ui.label(title);
            let width = (ui.available_width() - 70.).clamp(72., 240.);
            ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .id_salt((title, id))
                    .desired_width(width),
            )
            .labelled_by(label.id);
            if ui.button("Reset").clicked() {
                *self = Self::default();
            }
        });
    }
    fn query(&self) -> String {
        self.text.trim().to_lowercase()
    }
}
