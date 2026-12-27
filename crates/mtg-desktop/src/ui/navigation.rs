//! Presentation controls borrow a verified replay. A row is just a canonical
//! cursor and a public position, never a resumable game or an action packet.
use super::preferences::{Preferences, shortcut};
use super::{ACCENT, Replay, phase, player};
use crate::replay::{DecisionKind, DecisionMarker, Navigation, Position};
use eframe::egui::{self, Key, Modifiers, Ui};
use mtg_core::Player;
use std::time::Duration;

const PAGE: usize = 24;

#[derive(Default)]
pub(super) struct Controls {
    index: Navigation,
    pub open: bool,
    actor: Option<Player>,
    hide_passes: bool,
    page: Option<usize>,
    speed: u8,
}

impl Controls {
    pub fn new(replay: &Replay) -> Self {
        Self {
            index: replay.navigation(),
            speed: 2,
            ..Default::default()
        }
    }

    pub fn delay(&self) -> Duration {
        Duration::from_secs_f32(1.0 / f32::from(self.speed.max(1)))
    }

    #[cfg(test)]
    pub(super) fn set_speed(&mut self, speed: u8) {
        self.speed = speed;
    }

    fn includes(&self, replay: &Replay, marker: &DecisionMarker) -> bool {
        self.actor.is_none_or(|actor| actor == marker.actor)
            && (!self.hide_passes || !replay.visible_pass(marker.cursor))
    }

    pub fn keyboard(&mut self, ctx: &egui::Context, replay: &Replay) -> Option<usize> {
        let cursor = replay.cursor();
        let pressed = |m, key| ctx.input_mut(|input| input.consume_key(m, key));
        if shortcut(ctx, Preferences::applied(ctx).decisions) {
            self.open = !self.open;
            self.page = None;
        }
        let previous = pressed(Modifiers::SHIFT, Key::ArrowLeft);
        if previous || pressed(Modifiers::SHIFT, Key::ArrowRight) {
            let mut candidates = self
                .index
                .decisions
                .iter()
                .filter(|d| self.includes(replay, d));
            let next = if previous {
                candidates.rfind(|d| d.cursor < cursor)
            } else {
                candidates.find(|d| d.cursor > cursor)
            };
            self.page = None;
            return Some(next.map_or(cursor, |d| d.cursor));
        }
        let back = pressed(Modifiers::NONE, Key::OpenBracket);
        if back || pressed(Modifiers::NONE, Key::CloseBracket) {
            let at = match replay.frame().position {
                Position::Game { number, .. } => {
                    if back {
                        number.checked_sub(2).map(|n| n as usize)
                    } else {
                        Some(number as usize)
                    }
                }
                Position::Match { .. } => {
                    let i = self.index.games.partition_point(|&c| c < cursor);
                    if back { i.checked_sub(1) } else { Some(i) }
                }
            };
            self.page = None;
            return Some(
                at.and_then(|i| self.index.games.get(i))
                    .copied()
                    .unwrap_or(cursor),
            );
        }
        None
    }

    pub fn toggle(&mut self, ui: &mut Ui) -> bool {
        if ui
            .selectable_label(self.open, "Decisions")
            .on_hover_text(format!(
                "Decision list ({})",
                Preferences::applied(ui.ctx()).decisions
            ))
            .clicked()
        {
            self.open = !self.open;
            self.page = None;
            return true;
        }
        false
    }

    pub fn list(&mut self, ui: &mut Ui, replay: &Replay) -> Option<usize> {
        let mut requested = None;
        let mut reset = false;
        ui.horizontal_wrapped(|ui| {
            ui.heading("Decision list");
            if ui.button("Return to board").clicked() {
                self.open = false;
            }
            ui.label("Playback");
            egui::ComboBox::from_id_salt("replay-speed")
                .selected_text(format!("{} steps/s", self.speed))
                .show_ui(ui, |ui| {
                    for n in [1, 2, 4, 8] {
                        ui.selectable_value(&mut self.speed, n, format!("{n} steps/s"));
                    }
                });
        });
        ui.label(format!("Arrows step frames. Shift + arrows step matching decisions. [ and ] jump games. {} toggles this list.",Preferences::applied(ui.ctx()).decisions));
        ui.horizontal_wrapped(|ui| {
            reset |= ui
                .selectable_value(&mut self.actor, None, "Both players")
                .clicked();
            for actor in [Player::One, Player::Two] {
                reset |= ui
                    .selectable_value(
                        &mut self.actor,
                        Some(actor),
                        format!("{} decisions", player(actor)),
                    )
                    .clicked();
            }
            reset |= ui
                .checkbox(&mut self.hide_passes, "Hide visible passes")
                .changed();
            egui::ComboBox::from_id_salt("replay-turn")
                .selected_text("Jump to turn")
                .show_ui(ui, |ui| {
                    for t in &self.index.turns {
                        let title =
                            format!("Game {} · Turn {} · {}", t.game, t.number, player(t.active));
                        if ui
                            .selectable_label(t.cursor == replay.cursor(), title)
                            .clicked()
                        {
                            requested = Some(t.cursor);
                        }
                    }
                })
                .response
                .on_hover_text("Jump to turn");
        });
        let rows: Vec<_> = self
            .index
            .decisions
            .iter()
            .filter(|d| self.includes(replay, d))
            .collect();
        let pages = rows.len().div_ceil(PAGE).max(1);
        let cursor = replay.cursor();
        if reset {
            self.page = Some(0);
        }
        let page = self
            .page
            .unwrap_or_else(|| rows.partition_point(|d| d.cursor < cursor) / PAGE)
            .min(pages - 1);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(page > 0, egui::Button::new("Previous page"))
                .clicked()
            {
                self.page = Some(page - 1);
            }
            ui.label(format!(
                "{} decisions · Page {} / {pages}",
                rows.len(),
                page + 1
            ));
            if ui
                .add_enabled(page + 1 < pages, egui::Button::new("Next page"))
                .clicked()
            {
                self.page = Some(page + 1);
            }
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt((
                "decision-index",
                self.actor.map(Player::index),
                self.hide_passes,
                page,
            ))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if rows.is_empty() {
                    ui.label("No decisions match these filters.");
                }
                let mut group = None;
                for d in rows.iter().skip(page * PAGE).take(PAGE) {
                    if group != Some(d.game) {
                        group = Some(d.game);
                        ui.colored_label(ACCENT, format!("GAME {}", d.game));
                    }
                    let description = match d.kind {
                        DecisionKind::Turn { number, step } => {
                            format!("Turn {number} · {}", phase(step))
                        }
                        DecisionKind::Starter => "Starter".into(),
                        DecisionKind::Sideboard => "Private sideboard".into(),
                        DecisionKind::Opening => "Opening".into(),
                    };
                    let title = format!(
                        "Frame {} · {} · {description}",
                        d.cursor + 1,
                        player(d.actor)
                    );
                    if ui.selectable_label(cursor == d.cursor, title).clicked() {
                        requested = Some(d.cursor);
                    }
                }
                follow(ui);
            });
        if requested.is_some() {
            self.open = false;
        }
        requested
    }
}

pub(super) fn follow(ui: &Ui) {
    if let Some(id) = ui.memory(|m| m.focused())
        && let Some(control) = ui.ctx().read_response(id)
        && control.gained_focus()
        && control.interact_rect == control.rect.intersect(ui.clip_rect())
    {
        control.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
}
