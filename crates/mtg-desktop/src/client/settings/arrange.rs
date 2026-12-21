use super::{Pane, Settings, preferences, primary, scale};
use eframe::egui::{self, Color32, Key, RichText, Ui};

impl Pane {
    fn name(self) -> &'static str {
        match self {
            Self::Players => "Player rail",
            Self::Table => "Table",
            Self::Phases => "Phases",
            Self::Opponent => "Opponent",
            Self::Viewer => "Your seat",
            Self::Log => "Log",
            Self::Decision => "Decision",
            Self::Battlefield => "Battlefield",
            Self::Hand => "Hand",
        }
    }
}

impl Settings {
    pub(super) fn arrange(&mut self, ui: &mut Ui) {
        let layout = *self.layout();
        if let Some((pane, mut target)) = self.movement {
            let group = layout.slots(pane);
            let source = group.iter().position(|&item| item == pane).unwrap();
            let pressed = |key| {
                // egui queues directional focus before we see the arrow, even on repeats.
                if ui.input(|i| i.key_pressed(key)) {
                    ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                }
                preferences::take_key(ui.ctx(), key)
            };
            if pressed(Key::ArrowLeft) || pressed(Key::ArrowUp) {
                target = (target + group.len() - 1) % group.len();
            } else if pressed(Key::ArrowRight) || pressed(Key::ArrowDown) {
                target = (target + 1) % group.len();
            }
            let cycled = self.movement != Some((pane, target));
            ui.heading(format!("Move {}", pane.name()));
            ui.label("Use arrows or select a destination. Placing swaps the two areas. Escape puts the area back.");
            let columns = group == layout.columns;
            let position = |index: usize| match (columns, index) {
                (true, 0) => "Left",
                (true, 1) => "Center",
                (true, _) => "Right",
                (_, 0) => "Top",
                (_, i) if i + 1 == group.len() => "Bottom",
                (_, 1) => "Upper middle",
                _ => "Lower middle",
            };
            ui.horizontal_wrapped(|ui| {
                for (i, current) in group.iter().enumerate() {
                    let name = format!("{} · {}", position(i), current.name());
                    let highlighted = target == i;
                    let button =
                        egui::Button::selectable(highlighted, RichText::new(name).strong());
                    let button = if highlighted {
                        button.stroke(egui::Stroke::new(2., Color32::GOLD))
                    } else {
                        button
                    };
                    let response = ui.add(button);
                    if cycled && highlighted {
                        response.request_focus();
                    }
                    if response.clicked() {
                        target = i;
                    }
                }
            });
            ui.strong(format!(
                "Destination {} of {} · {}",
                target + 1,
                group.len(),
                position(target)
            ));
            self.movement = Some((pane, target));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled_ui(source != target, |ui| primary(ui, "Place here"))
                    .inner
                    .clicked()
                {
                    self.layout().swap(pane, target);
                    self.movement = None;
                }
                if ui.button("Put back").clicked() {
                    self.movement = None;
                }
            });
            if source == target {
                ui.weak("This is the current position. Choose a different destination to move.");
            }
            return;
        }

        ui.strong("Move an area");
        ui.weak("Choose an area, then swap places within its row or column.");
        for (description, group) in [
            ("Left to right", &layout.columns[..]),
            ("Player rail · top to bottom", &layout.rail),
            ("Table · top to bottom", &layout.rows),
        ] {
            ui.label(description);
            ui.horizontal_wrapped(|ui| {
                for (i, pane) in group.iter().enumerate() {
                    if ui.button(format!("Move {}", pane.name())).clicked() {
                        self.movement = Some((*pane, i));
                        ui.ctx().request_repaint();
                    }
                }
            });
        }
        ui.separator();
        ui.strong("Area sizes");
        ui.weak("Percentages adapt to keep text readable. When space is tight, open Log and Phases from the table.");
        let layout = self.layout();
        scale(ui, "Player rail width", &mut layout.rail_width, 12..=35);
        scale(ui, "Phase rail width", &mut layout.phase_width, 9..=22);
        scale(ui, "Log height", &mut layout.log_height, 10..=30);
        scale(ui, "Hand height", &mut layout.hand_height, 12..=36);
    }
}

impl Settings {
    /// This map is supplementary. Every highlighted position has a matching
    /// keyboard control and text description in the editor.
    pub(super) fn diagram(&mut self, ui: &mut Ui) {
        use crate::ui::board::Regions;
        let mut layout = *self.layout();
        let columns = self
            .movement
            .is_some_and(|(p, _)| layout.columns.contains(&p));
        if let Some((pane, dest)) = self.movement {
            layout.swap(pane, dest);
        }
        ui.strong(if self.movement.is_some() {
            "Proposed placement"
        } else if self.replay {
            "Replay layout preview"
        } else {
            "Live layout preview"
        });
        let width = ui.available_width().min(850.);
        let (bounds, _) =
            ui.allocate_exact_size(egui::vec2(width, width * 0.56), egui::Sense::hover());
        // Model a wide table, even when the editor occupies half the screen.
        let line = ui.text_style_height(&egui::TextStyle::Body);
        let full = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(line * 93., line * 51.));
        let diagram = ui.new_child(egui::UiBuilder::new().max_rect(full));
        let regions = Regions::with_layout(&diagram, layout);
        let map = egui::emath::RectTransform::from_to(full, bounds);
        for (pane, rect) in regions.diagram(line, columns) {
            let rect = map.transform_rect(rect).shrink(1.);
            let active = self.movement.is_some_and(|(p, _)| pane == p);
            let fill = match pane {
                _ if active => Color32::from_rgb(80, 67, 37),
                Pane::Hand | Pane::Decision => Color32::from_rgb(34, 75, 72),
                Pane::Table | Pane::Battlefield => Color32::from_rgb(23, 47, 45),
                _ => Color32::from_rgb(29, 43, 50),
            };
            ui.painter().rect_filled(rect, 6, fill);
            if active {
                ui.painter()
                    .rect_stroke(rect, 6, (2., Color32::GOLD), egui::StrokeKind::Inside);
            }
            let font = egui::FontId::proportional(
                (rect.width() / pane.name().len() as f32 * 1.4).clamp(10., 17.),
            );
            if rect.width() > 44. && rect.height() > 20. {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    pane.name(),
                    font,
                    if active {
                        Color32::GOLD
                    } else {
                        Color32::from_rgb(220, 236, 230)
                    },
                );
            }
        }
        ui.weak("Wide table · Preview table shows the layout at your current window size.");
    }
}
