//! Between-game choices partition the registered pool. They are never deck
//! documents and have no save, import or catalog-admission path.
use super::{Form, Intent, count_input};
use crate::{card_detail, deck_document::CardIndex};
use eframe::egui::{self, Color32, RichText, Ui};
use mtg_cards::Deck;
use mtg_core::Player;
use mtg_policy::match_play::{Action, Counts, Prompt, View};
use mtg_runner::session::{self, Control, Frame, Response, Status};
use std::{
    collections::VecDeque,
    sync::{Arc, mpsc},
};

const MINT: Color32 = Color32::from_rgb(143, 219, 194);
const GOLD: Color32 = Color32::from_rgb(240, 198, 128);
const PANEL: Color32 = Color32::from_rgb(25, 36, 40);

struct Draft {
    registered: Deck,
    pool: Counts,
    current: Deck,
    main: Counts,
    undo: VecDeque<Counts>,
}

impl Draft {
    fn new(view: &View) -> Result<Self, String> {
        let registered = Deck {
            main: view.registered_main.clone(),
            sideboard: view.registered_sideboard.clone(),
        };
        let current = registered
            .sideboarded(view.own_main.clone())
            .map_err(|e| e.to_string())?;
        if current.sideboard != view.own_sideboard {
            return Err("The presented sideboard does not match the registered pool.".into());
        }
        let mut pool = registered.main.clone();
        for (name, n) in &registered.sideboard {
            let count = pool.entry(name.clone()).or_default();
            *count = count
                .checked_add(*n)
                .ok_or("Registered quantity is too large.")?;
        }
        Ok(Self {
            main: current.main.clone(),
            registered,
            pool,
            current,
            undo: Default::default(),
        })
    }

    fn set(&mut self, name: &str, count: u32) {
        if self.pool.get(name).is_none_or(|&max| count > max)
            || self.main.get(name).copied().unwrap_or_default() == count
        {
            return;
        }
        let mut next = self.main.clone();
        if count == 0 {
            next.remove(name);
        } else {
            next.insert(name.to_owned(), count);
        }
        self.replace(next);
    }

    fn replace(&mut self, next: Counts) {
        if self.undo.len() == 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(std::mem::replace(&mut self.main, next));
    }

    fn delta(&self, name: &str) -> i64 {
        let count = |m: &Counts| i64::from(m.get(name).copied().unwrap_or_default());
        count(&self.main) - count(&self.current.main)
    }

    fn proposed(&self, keep: bool) -> &Counts {
        if keep { &self.current.main } else { &self.main }
    }

    fn confirm(&self, keep: bool) -> Result<Intent, mtg_cards::ImportError> {
        let checked = self.registered.sideboarded(self.proposed(keep).clone())?;
        Ok(Intent::Submit(Response::Match(Action::Sideboard {
            main: checked.main,
        })))
    }
}

pub(super) struct Editor {
    actor: Player,
    revision: u64,
    draft: Draft,
    batch: u32,
    keep: bool,
    details: Details,
}

#[derive(Default)]
struct Details {
    selected: Option<String>,
    index: Option<Arc<CardIndex>>,
    lookup: Option<mpsc::Receiver<Arc<CardIndex>>>,
    error: Option<String>,
}

impl Form {
    pub(super) fn sideboard(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        actor: Player,
    ) -> Option<Intent> {
        if frame.game.is_some()
            || actor != frame.match_view.actor
            || !matches!(frame.status, Status::Decision {actor: p, control: Control::Human} if p == actor)
            || !matches!(frame.prompt, Some(session::Prompt::Match(Prompt::Sideboard {actor: p})) if p == actor)
        {
            self.sideboard = None;
            ui.label("Waiting for your sideboard choice.");
            return None;
        }
        if self
            .sideboard
            .as_ref()
            .is_none_or(|s| (s.actor, s.revision) != (actor, frame.revision))
        {
            self.sideboard = None;
            let draft = match Draft::new(&frame.match_view) {
                Ok(draft) => draft,
                Err(error) => {
                    ui.colored_label(Color32::LIGHT_RED, error);
                    return None;
                }
            };
            self.sideboard = Some(Box::new(Editor {
                actor,
                revision: frame.revision,
                draft,
                batch: 1,
                keep: false,
                details: Details::default(),
            }));
        }
        self.sideboard.as_mut()?.show(ui, &frame.match_view)
    }
}

/// Each column (or stacked pane at large font sizes) scrolls independently.
/// Keyboard focus belongs to the field, even when it is below the fold.
fn pane<R>(ui: &mut Ui, id: &str, bounds: egui::Rect, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(bounds));
    child.set_clip_rect(ui.clip_rect().intersect(bounds));
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().button_padding = egui::vec2(8., 5.);
            let result = contents(ui);
            if let Some(focus) = ui.memory(|m| m.focused())
                && let Some(control) = ui.ctx().read_response(focus)
                && control.gained_focus()
                // Offscreen rows may overlap the other pane's content coordinates.
                // Follow only controls clipped by this scroll area.
                && control.interact_rect == control.rect.intersect(ui.clip_rect())
            {
                control.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
            }
            result
        })
        .inner
}

impl Editor {
    fn show(&mut self, ui: &mut Ui, view: &View) -> Option<Intent> {
        let bounds = ui.available_rect_before_wrap().intersect(ui.clip_rect());
        let body = ui.text_style_height(&egui::TextStyle::Body);
        let mut pool = bounds;
        let mut review = bounds;
        if bounds.width() > body * 41. {
            review.min.x = bounds.right() - (body * 22.).min(bounds.width() * 0.41);
            pool.max.x = review.left() - 12.;
        } else {
            review.min.y = bounds.top() + bounds.height() * 0.52;
            pool.max.y = review.top() - 8.;
        }
        pane(ui, "registered-pool", pool, |ui| {
            ui.add_enabled_ui(!self.keep, |ui| self.cards(ui));
        });
        pane(ui, "partition", review, |ui| self.review(ui, view))
    }

    fn cards(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Sideboard");
            ui.weak("Your registered pool");
        });
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("Copies per move");
            let max = self.draft.pool.values().max().copied().unwrap_or(1);
            ui.add(
                egui::DragValue::new(&mut self.batch)
                    .range(1..=max)
                    .speed(1.),
            )
            .labelled_by(label.id);
            self.batch = self.batch.clamp(1, max);
            ui.weak("Or edit any main count directly.");
        });
        let mut change = None;
        for (name, &total) in &self.draft.pool {
            let main = self
                .draft
                .proposed(self.keep)
                .get(name)
                .copied()
                .unwrap_or_default();
            let side = total - main;
            let delta = self.draft.delta(name);
            ui.push_id(name, |ui| {
                egui::Frame::new()
                    .fill(PANEL)
                    .corner_radius(7)
                    .inner_margin(10)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(MINT, "Main");
                            let mut next = main;
                            count_input(ui, RichText::new(name).strong(), &mut next, total);
                            if next != main {
                                change = Some((name.clone(), next));
                            }
                            ui.label(format!("{side} in sideboard · {total} total"));
                            if !self.keep && delta != 0 {
                                ui.colored_label(GOLD, format!("{delta:+} main"));
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            for (into_main, to, available) in
                                [(true, "main", side), (false, "sideboard", main)]
                            {
                                let amount = self.batch;
                                let response = ui.add_enabled(
                                    available >= amount,
                                    egui::Button::new(format!("To {to} · {amount}")),
                                );
                                ui.ctx().accesskit_node_builder(response.id, |node| {
                                    node.set_label(format!("Move {amount} {name} to {to}"))
                                });
                                if response
                                    .on_disabled_hover_text(format!(
                                        "Only {available} available to move."
                                    ))
                                    .clicked()
                                {
                                    change = Some((
                                        name.clone(),
                                        if into_main {
                                            main + amount
                                        } else {
                                            main - amount
                                        },
                                    ));
                                }
                            }
                            let open = self.details.selected.as_ref() == Some(name);
                            let response = ui.selectable_label(open, "Details");
                            ui.ctx().accesskit_node_builder(response.id, |node| {
                                node.set_label(format!("Details for {name}"))
                            });
                            if response.clicked() {
                                self.details.selected = (!open).then(|| name.clone());
                                if !open {
                                    response.scroll_to_me_animation(
                                        Some(egui::Align::Min),
                                        egui::style::ScrollAnimation::none(),
                                    );
                                }
                            }
                        });
                        if self.details.selected.as_ref() == Some(name) {
                            ui.separator();
                            self.details.show(ui, name);
                        }
                    });
            });
        }
        if let Some((name, n)) = change {
            self.draft.set(&name, n);
            ui.ctx().request_repaint();
        }
    }
}

impl Details {
    fn show(&mut self, ui: &mut Ui, name: &str) {
        if self.index.is_none() && self.lookup.is_none() && self.error.is_none() {
            let ctx = ui.ctx().clone();
            match CardIndex::spawn(move || ctx.request_repaint()) {
                Ok(rx) => self.lookup = Some(rx),
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        if let Some(rx) = &self.lookup {
            match rx.try_recv() {
                Ok(index) => {
                    self.index = Some(index);
                    self.lookup = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.error = Some("Card details unavailable.".into());
                    self.lookup = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.label("Loading card details…");
                    return;
                }
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        card_detail::show(ui, name, self.index.as_ref().and_then(|i| i.info(name)));
    }
}

impl Editor {
    fn review(&mut self, ui: &mut Ui, view: &View) -> Option<Intent> {
        let d = &mut self.draft;
        ui.horizontal_wrapped(|ui| {
            ui.heading("Review your deck");
            ui.colored_label(
                GOLD,
                format!(
                    "Games completed · {}    Draws · {}",
                    view.completed_games, view.draws
                ),
            );
        });
        let sum = |list: &Counts| list.values().map(|&n| u64::from(n)).sum::<u64>();
        let main = d.proposed(self.keep);
        let result = d.confirm(self.keep);
        ui.strong(format!(
            "Main: {} · Sideboard: {}",
            sum(main),
            sum(&d.pool) - sum(main)
        ));
        if let Err(e) = &result {
            let reason = match e {
                mtg_cards::ImportError::Validation(reason) => reason.clone(),
                error => error.to_string(),
            };
            ui.colored_label(Color32::LIGHT_RED, format!("Draft incomplete · {reason}"));
        }
        ui.small("Once accepted, this choice is final.");
        if self.keep {
            ui.label("Keep the last presented deck without your edits?");
            return ui
                .horizontal_wrapped(|ui| {
                    if ui.button("Confirm current deck").clicked() {
                        return result.ok();
                    }
                    if ui.button("Back to edits").clicked() {
                        self.keep = false;
                    }
                    None
                })
                .inner;
        }
        let mut submit = false;
        ui.horizontal_wrapped(|ui| {
            submit = ui
                .add_enabled(
                    result.is_ok(),
                    egui::Button::new("Submit sideboard").fill(egui::Color32::from_rgb(39, 85, 73)),
                )
                .clicked();
            if ui.button("Keep current").clicked() {
                self.keep = true;
            }
        });
        if submit {
            return result.ok();
        }
        let changed = d.main != d.current.main;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!d.undo.is_empty(), egui::Button::new("Undo last change"))
                .clicked()
                && let Some(previous) = d.undo.pop_back()
            {
                d.main = previous;
                ui.ctx().request_repaint();
            }
            if ui
                .add_enabled(changed, egui::Button::new("Reset to current"))
                .clicked()
            {
                d.replace(d.current.main.clone());
                ui.ctx().request_repaint();
            }
        });
        ui.separator();
        ui.strong("Changes to main");
        if !changed {
            ui.weak("No changes to the last presented deck.");
        }
        for name in d.pool.keys() {
            let delta = d.delta(name);
            if delta != 0 {
                ui.label(format!("{delta:+}  {name}"));
            }
        }
        if !view.seen_opponent.is_empty() {
            ui.separator();
            ui.strong("Previously seen from opponent");
            for name in &view.seen_opponent {
                ui.label(name);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_registered_pool_bounds_every_edit_and_the_final_command() {
        let registered = Deck {
            main: Counts::from([("Island".into(), 60)]),
            sideboard: Counts::from([("Forest".into(), 15)]),
        };
        let mut d = Draft {
            main: registered.main.clone(),
            registered: registered.clone(),
            pool: Counts::from([("Island".into(), 60), ("Forest".into(), 15)]),
            current: registered.clone(),
            undo: VecDeque::new(),
        };
        d.set("Forest", 16);
        d.set("Plains", 1);
        assert!(d.undo.is_empty());
        for (name, n) in [("Island", 59), ("Forest", 16), ("Plains", 1), ("Forest", 0)] {
            d.main = registered.main.clone();
            d.main.insert(name.into(), n);
            assert!(d.confirm(false).is_err());
            assert!(d.confirm(true).is_ok());
        }
        d.main = registered.main.clone();
        d.set("Forest", 1);
        d.set("Forest", 0);
        assert_eq!(d.main, registered.main);
        assert_eq!(d.registered, registered);
    }
}
