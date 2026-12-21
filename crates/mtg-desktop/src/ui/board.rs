//! Borrowed board projections. Only the live host owns a form or sends commands.
//! Replay supplies redacted decision contexts and the preview only a visible view.
use super::{
    ACCENT, BG, Detail, INK, MUTED, PANEL, TABLE, action_label, details, phase, player,
    prompt_label,
};
use crate::decisions::board::Offers;
use crate::replay::{GameFrame, Position};
use eframe::egui::{self, Align, Color32, Id, Layout, Rect, Response, RichText, Ui};
use mtg_core::{
    ObjectId, Player, PublicObject, Zone,
    game::{Definitions, EmblemAbility, Progress, Step, Target, View},
};
use mtg_runner::session::{Frame, Prompt, Status};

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

    pub(crate) fn advance(&mut self) {
        // Preserve only readers that re-project each row from the next view.
        if self.drawer != Some(Drawer::Activity) {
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

    fn toggle(&mut self, button: &Response, drawer: Drawer) {
        if button.clicked() {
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
    Live {
        title: &'static str,
        priority: bool,
    },
    Replay(&'a GameFrame<'a>, usize),
    #[cfg(all(test, feature = "gui-tests"))]
    Preview,
}

pub(crate) struct Board<'a> {
    view: &'a View,
    actor: Option<Player>,
    number: u32,
    score: Option<([u8; 2], u32)>,
    mode: Mode<'a>,
    history: Option<&'a History>,
    offers: Option<(u64, &'a Offers)>,
    inspected: Option<&'a [PublicObject]>,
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
            actor,
            number: score.completed_games + 1,
            score: Some((score.wins, score.draws)),
            offers,
            history: None,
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
            actor: game.decision_actor,
            number,
            score: game.match_score.map(|s| (s.wins, s.draws)),
            offers: None,
            history: None,
            mode: Mode::Replay(game, checkpoint),
            inspected,
        }
    }

    #[cfg(all(test, feature = "gui-tests"))]
    pub(crate) fn preview(view: &'a View, actor: Player) -> Self {
        Self {
            view,
            actor: Some(actor),
            number: 1,
            score: None,
            offers: None,
            history: None,
            mode: Mode::Preview,
            inspected: None,
        }
    }

    pub(crate) fn with_history(mut self, history: &'a History) -> Self {
        self.history = Some(history);
        self
    }

    pub(crate) fn show(
        &self,
        ui: &mut Ui,
        regions: &Regions,
        state: &mut BoardState,
        defs: &Definitions,
    ) {
        state.chosen = None;
        state.anchors.clear();
        let viewer = self.view.state.actor;
        if let Some(id) = state.restore.take() {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let mut board = region(ui, "table", regions.table);
        let mut rail = region(ui, "players", regions.left);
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
                if state.drawer == Some(Drawer::Activity) {
                    ui.strong("Activity");
                    ui.weak("Log open on the board");
                } else {
                    self.activity(ui, None);
                }
            });
        }
        self.toolbar(&mut board, state, regions.phases.is_none());
        let available = board.available_rect_before_wrap();
        let hand_height = (board.text_style_height(&egui::TextStyle::Body) * 5. + 32.)
            .min(available.height() * 0.36)
            .max(0.);
        let hand = Rect::from_min_max(
            egui::pos2(available.left(), available.bottom() - hand_height),
            available.max,
        );
        let middle = Rect::from_min_max(
            available.min,
            egui::pos2(available.right(), (hand.top() - 6.).max(available.top())),
        );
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
    left: Rect,
    table: Rect,
    opponent: Rect,
    viewer: Rect,
    phases: Option<Rect>,
    activity: Option<Rect>,
    decision: Rect,
}

impl Regions {
    pub(crate) fn measure(ui: &Ui) -> Self {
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
        let left_w = (width("Confirm damage assignment") + 54.)
            .max(245.)
            .min(all.width() * 0.43);
        let right_w = (width("Beginning of combat") + 44.).max(158.);
        let minimum_board = (width("Player 1 · Main phase") + 60.) * 2.5;
        let right = (all.width() >= left_w + right_w + minimum_board + 20.
            && all.height() >= 26. * height)
            .then(|| Rect::from_min_max(egui::pos2(all.right() - right_w, all.top()), all.max));
        let left = Rect::from_min_size(all.min, egui::vec2(left_w, all.height()));
        let table = Rect::from_min_max(
            egui::pos2(left.right() + 8., all.top()),
            egui::pos2(right.map_or(all.right(), |r| r.left() - 8.), all.bottom()),
        );
        let seat_h = (height * 5. + 18.).min(left.height() * 0.24);
        let opponent = Rect::from_min_size(left.min, egui::vec2(left.width(), seat_h));
        let viewer = Rect::from_min_max(egui::pos2(left.left(), left.bottom() - seat_h), left.max);
        let activity = (left.height() >= 33. * height).then(|| {
            Rect::from_min_size(
                egui::pos2(left.left(), opponent.bottom() + 6.),
                egui::vec2(left.width(), (left.height() * 0.16).min(height * 7.)),
            )
        });
        let top = activity.unwrap_or(opponent).bottom() + 6.;
        let decision = Rect::from_min_max(
            egui::pos2(left.left(), top),
            egui::pos2(left.right(), (viewer.top() - 6.).max(top)),
        );
        Self {
            left,
            table,
            opponent,
            viewer,
            phases: right,
            activity,
            decision,
        }
    }

    pub(crate) fn decision(&self, ui: &mut Ui, show: impl FnOnce(&mut Ui)) {
        let mut form = region(ui, "decision", self.decision);
        scroll(&mut form, "form", show);
    }
}

fn region(ui: &mut Ui, name: impl std::hash::Hash + std::fmt::Debug, bounds: Rect) -> Ui {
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

fn follow(ui: &Ui) {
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
            #[cfg(all(test, feature = "gui-tests"))]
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
                                RichText::new(format!("› {}", phase(step)))
                                    .strong()
                                    .color(MINT),
                            );
                        });
                } else {
                    ui.label(RichText::new(phase(step)).small().color(MUTED));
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
                        phase(turn.step)
                    ));
                } else {
                    ui.label(format!(
                        "Turn {} · {} · {}",
                        turn.number,
                        player(turn.active),
                        phase(turn.step)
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
            let mut toggle = |label: &str, drawer: Drawer| {
                let button = ui.selectable_label(state.drawer == Some(drawer), label);
                state.toggle(&button, drawer);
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
