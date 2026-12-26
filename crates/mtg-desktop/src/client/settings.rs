//! Changes apply only after a successful local write. The preview owns no
//! client, deck editor, session, command sender, or worker.
use super::shell::{follow_focus, primary};
use crate::ui::{
    archive::Job,
    preferences::{self, Layout, Motion, Pane, Preferences, store},
};
use eframe::egui::{self, Color32, Ui};
use std::path::PathBuf;

mod arrange;
mod preview;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Display,
    Arrange,
    Keys,
    Stops,
    Transfer,
}

pub(super) struct Settings {
    draft: Preferences,
    undo: Vec<Preferences>,
    dragging: bool,
    pub(super) editing_text: bool,
    zoom: f32,
    replay: bool,
    page: Page,
    movement: Option<(Pane, usize)>,
    preview: Option<preview::Sample>,
    transfer: String,
    notice: Option<String>,
    dir: Option<PathBuf>,
    warning: Option<String>,
    saving: Option<Job<()>>,
}

impl Settings {
    pub fn new(ctx: &egui::Context) -> Self {
        let (dir, warning) = store::location(ctx);
        Self {
            draft: Preferences::applied(ctx),
            undo: Vec::new(),
            dragging: false,
            editing_text: false,
            zoom: ctx.zoom_factor(),
            replay: false,
            page: Page::Display,
            movement: None,
            preview: None,
            transfer: String::new(),
            notice: None,
            dir,
            warning,
            saving: None,
        }
    }

    pub fn busy(&self) -> bool {
        self.saving.is_some()
    }

    pub fn finish(&mut self, ctx: &egui::Context) -> bool {
        let Some(result) = self.saving.as_ref().and_then(|job| job.poll(ctx)) else {
            return false;
        };
        self.saving = None;
        match result {
            Ok(()) => {
                self.draft.install(ctx);
                ctx.set_zoom_factor(self.zoom);
                store::clear_warning(ctx);
                true
            }
            Err(e) => {
                self.notice = Some(format!(
                    "Could not save settings. {e} Check the directory and try again."
                ));
                false
            }
        }
    }

    pub fn dismiss(&mut self) -> bool {
        if let Some(preview) = &mut self.preview {
            if !preview.dismiss() {
                self.preview = None;
            }
            return true;
        }
        self.movement.take().is_some()
    }

    fn layout(&mut self) -> &mut Layout {
        if self.replay {
            &mut self.draft.replay
        } else {
            &mut self.draft.live
        }
    }

    pub fn show(&mut self, root: &mut Ui) -> bool {
        let layout = *self.layout();
        if let Some(sample) = &mut self.preview {
            if sample.show(root, layout, self.draft.motion, self.replay) {
                self.preview = None;
                root.ctx().request_repaint();
            }
            return false;
        }
        let mut cancel = false;
        let mut save = false;
        let mut undo = false;
        let before = self.draft;
        egui::Panel::top("settings-controls")
            .frame(
                egui::Frame::new()
                    .inner_margin(10)
                    .fill(egui::Color32::from_rgb(25, 35, 40)),
            )
            .show(root, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.heading("Settings");
                    if ui
                        .add_enabled(
                            !self.undo.is_empty() && self.movement.is_none(),
                            egui::Button::new("Undo"),
                        )
                        .clicked()
                    {
                        self.draft = self.undo.pop().unwrap();
                        self.notice = None;
                        undo = true;
                    }
                    if ui
                        .add_enabled(self.movement.is_none(), egui::Button::new("Preview table"))
                        .clicked()
                    {
                        self.preview = Some(preview::Sample::default());
                    }
                    ui.add_enabled_ui(
                        self.movement.is_none()
                            && self.draft.validate().is_ok()
                            && self.dir.is_some(),
                        |ui| {
                            save = primary(ui, "Apply settings").clicked();
                        },
                    );
                    cancel = ui.button("Cancel").clicked();
                });
                if let Some(warning) = &self.warning {
                    ui.colored_label(Color32::GOLD, warning);
                }
                if let Err(message) = self.draft.validate() {
                    ui.colored_label(Color32::LIGHT_RED, message);
                } else if self.dir.is_none() && self.warning.is_none() {
                    ui.label("Preview only. No settings directory is connected.");
                } else if let Some(message) = &self.notice {
                    ui.label(message);
                } else if self.movement.is_some() {
                    ui.label("Place the area or put it back before applying changes.");
                } else {
                    ui.weak(
                    "Preview changes here. Apply saves them on this device. Back discards them.",
                );
                }
                ui.add_enabled_ui(self.movement.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (page, name) in [
                            (Page::Display, "Display"),
                            (Page::Arrange, "Arrange"),
                            (Page::Stops, "Phase stops"),
                            (Page::Keys, "Shortcuts"),
                            (Page::Transfer, "Import / export"),
                        ] {
                            if ui.selectable_value(&mut self.page, page, name).clicked() {
                                self.notice = None;
                            }
                        }
                    });
                });
            });
        egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("settings", self.page as u8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if matches!(self.page, Page::Display | Page::Arrange) {
                        ui.add_enabled_ui(self.movement.is_none(), |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.selectable_value(&mut self.replay, false, "Live layout");
                                ui.selectable_value(&mut self.replay, true, "Replay layout");
                                if ui.button("Reset layout").clicked() {
                                    *self.layout() = Layout::default();
                                }
                            });
                        });
                        ui.separator();
                    }
                    if matches!(self.page, Page::Display | Page::Arrange)
                        && ui.available_width() >= 1160.
                    {
                        ui.columns(2, |cols| {
                            self.content(&mut cols[0]);
                            self.diagram(&mut cols[1]);
                        });
                    } else {
                        self.content(ui);
                        if matches!(self.page, Page::Display | Page::Arrange) {
                            ui.add_space(12.);
                            self.diagram(ui);
                        }
                    }
                    follow_focus(ui);
                });
        });
        if !undo && before != self.draft && !self.dragging {
            if self.undo.len() == 32 {
                self.undo.remove(0);
            }
            self.undo.push(before);
        }
        self.dragging =
            root.ctx().dragged_id().is_some() && (self.dragging || before != self.draft);
        if save
            && !cancel
            && self.movement.is_none()
            && self.draft.validate().is_ok()
            && let Some(dir) = self.dir.clone()
        {
            let next = self.draft;
            self.saving = Some(Job::start_with_wake(Some(root.ctx().clone()), move || {
                store::save(&dir, next)
            }));
        }
        if self.busy() || self.preview.is_some() || before != self.draft {
            root.ctx().request_repaint();
        }
        cancel
    }

    fn content(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Display => self.display(ui),
            Page::Arrange => self.arrange(ui),
            Page::Keys => self.keys(ui),
            Page::Stops => self.stops(ui),
            Page::Transfer => self.transfer(ui),
        }
    }

    fn display(&mut self, ui: &mut Ui) {
        let layout = self.layout();
        ui.horizontal_wrapped(|ui| {
            ui.strong("Presets");
            for (name, preset) in [
                ("Default", Layout::default()),
                ("Compact", Layout::compact()),
                ("Large text", Layout::large()),
            ] {
                if ui.selectable_label(*layout == preset, name).clicked() {
                    *layout = preset;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Decision text");
            for n in [100, 125, 150] {
                ui.selectable_value(&mut layout.decision_text, n, format!("{n}%"));
            }
        });
        ui.checkbox(&mut layout.short_phases, "Short phase labels");
        ui.checkbox(&mut layout.bold_names, "Emphasize card names");
        scale(ui, "Hand height", &mut layout.hand_height, 12..=36);
        ui.separator();
        ui.strong("Across the app");
        ui.horizontal_wrapped(|ui| {
            ui.label("Motion");
            ui.selectable_value(&mut self.draft.motion, Motion::Off, "Off");
            ui.selectable_value(&mut self.draft.motion, Motion::Reduced, "Reduced");
            ui.selectable_value(&mut self.draft.motion, Motion::Normal, "Normal");
        });
        ui.weak("Reduced and Off make transitions instant. Live choices never wait for animation.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Display scale for this session");
            for (z, l) in [(1., "1×"), (1.25, "1.25×"), (1.5, "1.5×")] {
                ui.selectable_value(&mut self.zoom, z, l);
            }
        });
    }

    fn stops(&mut self, ui: &mut Ui) {
        use crate::ui::{board::STEPS, phase};
        ui.set_max_width(ui.available_width().min(900.));
        ui.heading("Phase stops");
        ui.label(
            "Passing is manual by default. Check a step to keep it manual every time it occurs.",
        );
        ui.label("At unchecked steps you can choose Pass in 3 s when you have priority and the stack is empty. Press Escape to cancel. A timer applies only to the current choice.");
        let stops = &mut self.draft.stops;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Stop at every step").clicked() {
                stops.own.fill(true);
                stops.opponent.fill(true);
            }
            if ui.button("Clear stops").clicked() {
                *stops = Default::default();
            }
        });
        ui.separator();
        ui.columns(2, |cols| {
            for (ui, (turn, checks)) in cols.iter_mut().zip([
                ("Your turn", &mut stops.own),
                ("Opponent’s turn", &mut stops.opponent),
            ]) {
                ui.strong(turn);
                for (step, checked) in STEPS.into_iter().zip(checks) {
                    let name = phase(step);
                    let response = ui.checkbox(checked, name);
                    ui.ctx().accesskit_node_builder(response.id, |node| {
                        node.set_label(format!("{turn} · {name}"))
                    });
                }
            }
        });
        ui.separator();
        ui.weak("Passing until an opponent acts and yielding through the stack are unavailable. The client can miss intermediate events.");
    }

    fn keys(&mut self, ui: &mut Ui) {
        ui.heading("Panel shortcuts");
        ui.label("Choose a different letter for each panel. Shortcuts pause while editing text or using a menu or dialog.");
        for (label, binding) in [
            ("Zones panel", &mut self.draft.zones),
            ("Activity log", &mut self.draft.log),
            ("Replay decisions", &mut self.draft.decisions),
        ] {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt(label)
                    .selected_text(binding.to_string())
                    .show_ui(ui, |ui| {
                        for c in 'A'..='Z' {
                            ui.selectable_value(binding, c, c.to_string());
                        }
                    })
                    .response
                    .on_hover_text(label);
                ui.label(label);
            });
        }
        ui.separator();
        ui.strong("Reserved keys");
        ui.label("Tab and Shift+Tab move focus. Enter or Space activates a control. Escape closes the top layer. Ctrl+Enter confirms combat.");
        ui.label("Use arrows to move an area. In replay, arrows step frames, Shift+arrows step decisions, brackets jump games, and Home and End reach the endpoints.");
    }

    fn transfer(&mut self, ui: &mut Ui) {
        ui.heading("Transfer both layouts");
        ui.label("Export the current draft as text to copy, or paste settings below. Import checks the text before updating the draft. Apply settings saves it.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export settings").clicked() {
                self.transfer = serde_json::to_string_pretty(&self.draft).unwrap();
                self.notice = Some("Export ready. Select and copy the settings text below.".into());
            }
            if ui.button("Import settings").clicked() {
                match Preferences::decode(self.transfer.as_bytes()) {
                    Ok(next) => {
                        self.draft = next;
                        self.notice =
                            Some("Imported into the draft. Preview before applying.".into());
                    }
                    Err(e) => {
                        self.notice = Some(format!("Import rejected. {e} The draft is unchanged."))
                    }
                }
            }
        });
        let label = ui.label("Settings text");
        ui.add(
            egui::TextEdit::multiline(&mut self.transfer)
                .font(egui::TextStyle::Monospace)
                .desired_rows(10)
                .desired_width(ui.available_width()),
        )
        .labelled_by(label.id);
    }
}

fn scale(ui: &mut Ui, name: &str, value: &mut u8, range: std::ops::RangeInclusive<u8>) {
    ui.horizontal_wrapped(|ui| {
        let label = ui.label(name);
        ui.add(egui::Slider::new(value, range).suffix("%"))
            .labelled_by(label.id);
    });
}
