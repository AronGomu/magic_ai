//! Scrolling card lanes use visible object identity, never a name or list index.
use super::super::modification_labels;
use super::{
    ACCENT, Align, BG, Board, BoardState, Detail, Drawer, EDGE, INK, Layout, MINT, MUTED, PANEL,
    TABLE, player, region,
};
use eframe::egui::{self, Color32, RichText, Ui};
use mtg_core::{
    Player, PublicObject, Zone,
    game::{CardType, Definition, Definitions, Target},
};

#[derive(PartialEq, Eq)]
enum Group {
    Creatures,
    Other,
    Lands,
}

impl Board<'_> {
    fn group(&self, object: &PublicObject, defs: &Definitions) -> Group {
        let has = |kind| {
            self.view.characteristics.get(&object.id).map_or_else(
                || {
                    defs.get(&object.card)
                        .is_some_and(|d| d.card_types().contains(&kind))
                },
                |active| active.types.contains(&kind),
            )
        };
        if self.creatures.contains_key(&object.id.0) || has(CardType::Creature) {
            Group::Creatures
        } else if has(CardType::Land) {
            Group::Lands
        } else {
            Group::Other
        }
    }

    pub(super) fn battlefield(&self, ui: &mut Ui, state: &mut BoardState, defs: &Definitions) {
        let rect = ui.available_rect_before_wrap();
        let mid = rect.center().y;
        let viewer = self.view.state.actor;
        let line = ui.text_style_height(&egui::TextStyle::Small) + 5.;
        let mut upper = rect;
        upper.max.y = (mid - line * 0.5).max(rect.top());
        let mut lower = rect;
        lower.min.y = (mid + line * 0.5).min(rect.bottom());
        let mut label = region(
            ui,
            "divider",
            egui::Rect::from_min_max(upper.left_bottom(), lower.right_top()),
        );
        label.horizontal(|ui| {
            ui.label(RichText::new("BATTLEFIELD").small().color(MUTED));
            if self.view.turn.is_some() && self.has_priority_prompt() {
                ui.label(
                    RichText::new(format!("Priority · {}", player(self.view.state.priority)))
                        .small()
                        .color(ACCENT),
                );
            }
            ui.painter().hline(
                ui.available_rect_before_wrap().x_range(),
                mid,
                egui::Stroke::new(1., EDGE),
            );
        });
        for (seat, bounds) in [(viewer.opponent(), upper), (viewer, lower)] {
            let fill = if seat == viewer { TABLE } else { PANEL };
            ui.painter().rect_filled(bounds, 9, fill);
            let mut half = region(
                ui,
                ("half", seat.index()),
                bounds.shrink(if bounds.height() < 5. * line { 3. } else { 7. }),
            );
            egui::ScrollArea::vertical()
                .id_salt(("side", seat.index()))
                .auto_shrink([false, false])
                .show(&mut half, |ui| {
                    ui.set_width(ui.available_width());
                    if seat != viewer {
                        self.hand(ui, seat, state, defs);
                    }
                    let objects: Vec<_> = self
                        .view
                        .state
                        .public_objects
                        .iter()
                        .filter(|o| o.zone == Zone::Battlefield && o.controller == seat)
                        .map(|o| (o, self.group(o, defs)))
                        .collect();
                    if objects.is_empty() {
                        ui.weak("Battlefield empty");
                    }
                    let groups = if seat == viewer {
                        [Group::Creatures, Group::Other, Group::Lands]
                    } else {
                        [Group::Lands, Group::Other, Group::Creatures]
                    };
                    for group in groups {
                        let cards = objects.iter().filter(|(_, g)| *g == group).map(|(o, _)| *o);
                        let title = match group {
                            Group::Creatures => "Creatures",
                            Group::Lands => "Lands",
                            Group::Other => "Permanents",
                        };
                        if cards.clone().next().is_some() {
                            if bounds.height() >= 5. * line {
                                ui.label(
                                    RichText::new(format!("{} · {title}", player(seat)))
                                        .small()
                                        .color(MUTED),
                                );
                            }
                            self.row(ui, (seat.index(), title), cards, state, defs);
                        }
                    }
                });
        }
    }

    pub(super) fn hand(
        &self,
        ui: &mut Ui,
        seat: Player,
        state: &mut BoardState,
        defs: &Definitions,
    ) {
        let own = seat == self.view.state.actor;
        let hand = if own {
            Some(self.view.state.own_hand.as_slice())
        } else {
            self.inspected
        };
        let revealed = self.view.revealed_hand.iter().filter(|c| c.owner == seat);
        let count = self.view.state.hand_sizes[seat.index()];
        let shown = revealed.clone().count();
        let title = if own {
            "YOUR HAND"
        } else if shown > 0 && shown == count {
            "OPPONENT HAND · REVEALED"
        } else if hand.is_some() {
            "OPPONENT HAND · PRIVATE INSPECTION"
        } else if shown > 0 {
            "OPPONENT HAND · PARTIALLY REVEALED"
        } else {
            "OPPONENT HAND · HIDDEN"
        };
        egui::ScrollArea::vertical()
            .id_salt(("hand", seat.index()))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(title)
                            .small()
                            .color(if own { MINT } else { ACCENT }),
                    );
                    ui.weak(count.to_string());
                    if hand.is_none() {
                        for _ in 0..count.saturating_sub(shown).min(14) {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(10., 15.), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 2, EDGE);
                            ui.painter().rect_stroke(
                                rect.shrink(2.),
                                1,
                                egui::Stroke::new(1., MUTED),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                });
                if hand.is_some_and(|cards| cards.is_empty()) {
                    ui.weak("Empty hand");
                }
                if let Some(cards) = hand {
                    self.row(ui, "visible-hand", cards.iter(), state, defs);
                } else if shown > 0 {
                    self.row(ui, "revealed-hand", revealed, state, defs);
                }
            });
    }

    fn row<'a>(
        &self,
        ui: &mut Ui,
        salt: impl std::hash::Hash + std::fmt::Debug,
        cards: impl Iterator<Item = &'a PublicObject>,
        state: &mut BoardState,
        defs: &Definitions,
    ) {
        let mut focus = None;
        egui::ScrollArea::horizontal()
            .id_salt(salt)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let accesskit = ui
                    .ctx()
                    .accesskit_node_builder(ui.scope_id(), |_| ())
                    .is_some();
                ui.horizontal_top(|ui| {
                    for object in cards {
                        let response = self.card(ui, object, state, defs, accesskit);
                        if response.gained_focus() {
                            response
                                .scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
                            focus = Some(response.rect);
                        }
                    }
                });
            });
        // The horizontal ScrollArea consumes both axes. Repeat the request
        // for its vertical parent after the row has finished.
        if let Some(rect) = focus {
            ui.scroll_to_rect_animation(rect, None, egui::style::ScrollAnimation::none());
        }
    }

    fn card(
        &self,
        ui: &mut Ui,
        object: &PublicObject,
        state: &mut BoardState,
        defs: &Definitions,
        accesskit: bool,
    ) -> egui::Response {
        let height = ui.text_style_height(&egui::TextStyle::Button);
        let in_hand = object.zone == Zone::Hand;
        let squeezed = ui.clip_rect().height() < 4. * height;
        let size = egui::vec2(
            (height * 7.).clamp(112., 166.),
            if squeezed {
                height + 12.
            } else if in_hand {
                // Leave room for the hand label and count above the scrolling row.
                let header =
                    ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
                (height * 4.4)
                    .clamp(70., 94.)
                    .min(ui.clip_rect().height() - header)
            } else {
                (height * 3.4).clamp(56., 78.)
            },
        );
        let id = egui::Id::unique((
            "board-card",
            self.number,
            self.view.state.actor.index(),
            object.id.0,
        ));
        let selected = state.selected == Some(object.id);
        let expected_rect = egui::Rect::from_min_size(ui.cursor().min, size);
        // Skip text layout and painting for clipped off-screen cards in large lanes
        // while keeping keyboard focusability and full AccessKit visibility.
        if !accesskit && !selected && !ui.is_rect_visible(expected_rect) {
            let response = ui
                .allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                    ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| {
                        ui.set_width(size.x);
                        ui.allocate_exact_size(size, egui::Sense::click()).1
                    })
                    .inner
                })
                .inner;
            if response.clicked() {
                state.open(Drawer::Info(Detail::Card), response.id);
                state.selected = Some(object.id);
                ui.ctx().request_repaint();
            }
            return response;
        }
        let stats = self.creatures.get(&object.id.0).copied();
        let mut label = object.card.clone();
        if object.token {
            label.push_str("\nToken");
        }
        if object.card_copy || object.permanent_copy.is_some() || object.spell_copy {
            label.push_str("\nCopy");
        }
        if let Some(front) = self.view.transformed_fronts.get(&object.id) {
            label.push_str(&format!("\nTransformed from {front}"));
        } else if object.copies_back_face {
            label.push_str("\nCopied back face");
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
        if matches!(defs.get(&object.card), Some(Definition::Class { .. })) {
            label.push_str(&format!("\nLevel {}", object.class_level));
        }
        if object.tapped {
            label.push_str("\nTapped");
        }
        if let Some(parent) = object.attached_to {
            label.push_str(&format!("\nAttached to #{}", parent.0));
        }
        let accent = if object.tapped {
            MUTED
        } else if stats.is_some() {
            ACCENT
        } else {
            MINT
        };
        let fill = if object.tapped {
            Color32::from_rgb(50, 56, 62)
        } else if in_hand {
            Color32::from_rgb(28, 48, 54)
        } else {
            BG
        };
        let response = ui
            .allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| {
                    ui.set_width(size.x);
                    ui.add(
                        egui::Button::new({
                            let text = RichText::new(label);
                            let text = if squeezed { text.small() } else { text };
                            if self.layout.bold_names {
                                text.strong()
                            } else {
                                text.color(INK)
                            }
                        })
                        .wrap()
                        .min_size(size)
                        .fill(fill)
                        .stroke(egui::Stroke::new(1., EDGE))
                        .selected(selected),
                    )
                })
                .inner
            })
            .inner;
        let rect = response.rect;
        let target = Target::Object(object.id);
        state.anchor(ui, target, rect);
        if self.actionable(target) {
            ui.painter().text(
                rect.left_top() + egui::vec2(4., 4.),
                egui::Align2::LEFT_TOP,
                "›",
                egui::FontId::proportional(14.),
                MINT,
            );
            response
                .clone()
                .on_hover_text("Open available actions and details");
        }
        ui.painter().hline(
            (rect.left() + 6.)..=(rect.right() - 6.),
            rect.top() + 3.,
            egui::Stroke::new(2., accent),
        );
        if response.has_focus() || selected {
            ui.painter().rect_stroke(
                rect,
                5,
                egui::Stroke::new(2., ACCENT),
                egui::StrokeKind::Inside,
            );
        }
        if response.clicked() {
            state.open(Drawer::Info(Detail::Card), response.id);
            state.selected = Some(object.id);
            ui.ctx().request_repaint();
        }
        response
    }
}
