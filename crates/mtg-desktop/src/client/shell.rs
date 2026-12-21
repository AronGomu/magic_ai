//! Client routes carry presentation state only. The session remains in ClientApp.
use super::{ClientApp, PlayApp, settings::Settings};
use crate::{live::State, ui::ReplayApp};
use eframe::egui::{self, Color32, Id, Key, Response, RichText, Ui, ViewportCommand};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub(super) enum Route {
    #[default]
    Home,
    Library,
    Editor,
    Setup,
    Review,
    Playing,
    Result,
    History,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Exit {
    Back,
    Rematch,
    Close,
}

#[derive(Clone, Copy)]
enum Dialog {
    Unsaved(Exit),
    Leave(Exit),
    InputHelp,
}

#[derive(Default)]
pub(super) struct Shell {
    pub(super) route: Route,
    history: Vec<(Route, Id)>,
    dialogs: Vec<Dialog>,
    restore: Option<Id>,
    stopping: Option<Exit>,
    replay: Option<Box<ReplayApp>>,
    settings: Option<Box<Settings>>,
}

impl Shell {
    pub(super) fn playing() -> Self {
        Self {
            route: Route::Playing,
            ..Self::default()
        }
    }

    pub(super) fn open(&mut self, route: Route, from: &Response) {
        self.history.push((self.route, from.id));
        self.route = route;
        from.surrender_focus();
        from.ctx.request_repaint();
    }

    pub(super) fn back(&mut self) {
        self.replay = None;
        self.settings = None;
        if let Some((route, focus)) = self.history.pop() {
            self.route = route;
            self.restore = Some(focus);
        } else {
            self.route = Route::Home;
        }
    }
}

impl ClientApp {
    pub fn show(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let closing = ctx.input(|i| i.viewport().close_requested());
        if let Some(settings) = &mut self.shell.settings
            && settings.busy()
        {
            if closing {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            if settings.finish(&ctx) {
                self.shell.back();
            } else if settings.busy() {
                egui::CentralPanel::default().show(root, |ui| {
                    ui.label("Saving settings…");
                });
            }
            ctx.request_repaint_after(Duration::from_millis(32));
            return;
        }
        if self.is_saving() {
            if closing {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            if let Some(exit) = self.finish_save(closing) {
                self.leave(exit, &ctx);
            } else if self.is_saving() {
                egui::CentralPanel::default().show(root, |ui| {
                    crate::ui::progress(ui, "Saving deck…");
                });
                ctx.request_repaint_after(Duration::from_millis(32));
            } else {
                ctx.request_repaint();
            }
            return;
        }
        if let Some(exit) = self.shell.stopping {
            // The close timeout is for process shutdown only. Never let a new
            // match acquire a worker while the old one is being reaped.
            if self.active.as_mut().is_some_and(|p| {
                !p.indexing(&ctx)
                    && if exit == Exit::Close {
                        p.can_leave()
                    } else {
                        p.is_stopped()
                    }
            }) {
                self.active = None;
                self.shell.stopping = None;
                self.shell.route = Route::Setup;
                if exit == Exit::Rematch {
                    self.seed.clear();
                } else {
                    self.original = None;
                }
                if exit == Exit::Close {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
            } else {
                if closing {
                    ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                }
                egui::CentralPanel::default().show(root, |ui| {
                    crate::ui::progress(ui, "Stopping the session before returning…");
                });
                ctx.request_repaint_after(Duration::from_millis(20));
                return;
            }
        }
        if closing && (self.active.is_some() || self.dirty()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.shell.dialogs.is_empty() {
                self.exit(Exit::Close, &ctx);
            }
        }
        // Render just the top dialog. Even AccessKit activation and keyboard
        // shortcuts cannot reach a covered form or a worker command.
        if let Some(&dialog) = self.shell.dialogs.last() {
            self.dialog(&ctx, dialog);
            return;
        }
        if let Some(id) = self.shell.restore {
            // Modal layers stop blocking their owner one frame after dismissal.
            if ctx.memory(|m| m.top_modal_layer().is_none()) {
                ctx.memory_mut(|m| m.request_focus(id));
                self.shell.restore = None;
            } else {
                ctx.request_repaint();
            }
        }
        let live = self.active.is_some();
        let mut back = false;
        let mut rematch = false;
        let watching = self.active.as_ref().is_some_and(PlayApp::replay_open);
        if live || self.shell.route != Route::Home {
            egui::Panel::top("client-navigation").show(root, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let text = if live && !watching {
                        "Choose another match"
                    } else {
                        "Back"
                    };
                    back = ui.button(text).clicked();
                    if self.original.is_some()
                        && self.active.as_ref().is_some_and(PlayApp::can_rematch)
                    {
                        rematch = ui.button("Rematch").clicked();
                    }
                    ui.separator();
                    ui.strong("Magic AI");
                    if live {
                        if ui.max_rect().width()
                            > 36. * ui.text_style_height(&egui::TextStyle::Body)
                        {
                            ui.weak("Save completed replays before leaving.");
                        }
                    } else if ui.button("Keyboard help").clicked() {
                        self.shell.dialogs.push(Dialog::InputHelp);
                    }
                });
            });
        }
        let handled = self
            .active
            .as_mut()
            .is_some_and(|play| play.handle_keys(&ctx));
        // Escape clears egui's text focus before this frame is drawn.
        let escape = if let Some(settings) = &self.shell.settings {
            !settings.editing_text && crate::ui::preferences::take_key(&ctx, Key::Escape)
        } else {
            !handled
                && !egui::Popup::is_any_open(&ctx)
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
        };
        if escape
            && self
                .shell
                .replay
                .as_mut()
                .is_some_and(|app| app.dismiss_drawer())
        {
            ctx.request_repaint();
            return;
        }
        if rematch {
            self.exit(Exit::Rematch, &ctx);
            ctx.request_repaint();
            return;
        }
        if (back || escape) && self.shell.settings.as_mut().is_some_and(|s| s.dismiss()) {
            ctx.request_repaint();
            return;
        }
        if back || escape {
            if !self
                .active
                .as_mut()
                .is_some_and(PlayApp::return_from_replay)
                && !self
                    .shell
                    .replay
                    .as_mut()
                    .is_some_and(|r| r.back_to_history())
            {
                self.exit(Exit::Back, &ctx);
            }
            ctx.request_repaint();
            return;
        }
        if !self.shell.dialogs.is_empty() {
            ctx.request_repaint();
            return;
        }
        if let Some(play) = &mut self.active {
            play.render(root, true);
            self.shell.route = match play.update().state {
                State::Starting | State::Running => Route::Playing,
                State::Finished | State::Cancelled | State::Failed => Route::Result,
            };
            return;
        }
        match self.shell.route {
            Route::Setup | Route::Review => self.setup(root),
            Route::Settings => {
                let settings = self
                    .shell
                    .settings
                    .get_or_insert_with(|| Box::new(Settings::new(&ctx)));
                if settings.show(root) {
                    self.shell.back();
                    ctx.request_repaint();
                } else {
                    settings.editing_text = ctx.text_edit_focused();
                }
            }
            Route::History => self
                .shell
                .replay
                .get_or_insert_with(|| Box::new(ReplayApp::history_in(None)))
                .show(root),
            Route::Playing | Route::Result => unreachable!("only a session owns the board"),
            route => {
                egui::CentralPanel::default().show(root, |ui| {
                    egui::ScrollArea::vertical().id_salt(route).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match route {
                            Route::Home => home(ui, &mut self.shell),
                            Route::Library => self.library(ui),
                            Route::Editor => self.editor(ui),
                            _ => unreachable!(),
                        }
                        follow_focus(ui);
                    });
                });
            }
        }
    }

    fn dirty(&self) -> bool {
        self.shell.route == Route::Editor && self.library.dirty()
    }

    fn exit(&mut self, exit: Exit, ctx: &egui::Context) {
        if exit == Exit::Back && self.cancel_transfer() {
            return;
        }
        if let Some(play) = &mut self.active {
            play.cancel_pass();
            if exit == Exit::Rematch && play.update().saved.is_some() {
                self.leave(exit, ctx);
            } else if matches!(
                play.update().state,
                State::Running | State::Starting | State::Finished
            ) {
                self.shell.dialogs.push(Dialog::Leave(exit));
            } else {
                self.leave(exit, ctx);
            }
        } else if self.dirty() {
            self.shell.dialogs.push(Dialog::Unsaved(exit));
        } else {
            self.leave(exit, ctx);
        }
    }

    fn leave(&mut self, exit: Exit, ctx: &egui::Context) {
        match self.shell.route {
            Route::Editor => self.library.discard(),
            Route::Library => self.library.close(),
            _ => self.invalidate(),
        }
        if let Some(play) = &mut self.active {
            play.cancel();
            self.shell.stopping = Some(exit);
        } else {
            // Close may be followed by another frame. Leave the discarded
            // editor before the viewport delivers its final close event.
            self.original = None;
            self.shell.back();
            if exit == Exit::Close {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        ctx.request_repaint();
    }

    fn dialog(&mut self, ctx: &egui::Context, dialog: Dialog) {
        let mut leave = None;
        let mut dismiss = false;
        let id = Id::unique(("client-dialog", self.shell.dialogs.len()));
        let modal = egui::Modal::new(id).show(ctx, |ui| {
            ui.set_max_width(410.0);
            match dialog {
                Dialog::Leave(exit) => {
                    let unsaved=self.active.as_ref().is_some_and(|p|p.update().state==State::Finished && p.update().saved.is_none());
                    ui.heading("Leave this session?");
                    if unsaved {
                        ui.label("This result has no saved replay. Stay to save it, or leave without keeping the recording.");
                    }else{
                        ui.label("Unfinished play will stop. Saved recordings stay on disk.");
                    }
                    ui.horizontal_wrapped(|ui| {
                        dismiss = ui.button("Stay").clicked();
                        let label=if exit==Exit::Rematch {"Continue without saving"} else {"End session"};
                        if ui.button(label).clicked() { leave = Some(exit); }
                    });
                }
                Dialog::Unsaved(exit) => {
                    ui.heading("Unsaved changes");
                    ui.label("Keep your deck edits before leaving?");
                    ui.horizontal_wrapped(|ui| {
                        dismiss = ui.button("Stay").clicked();
                        if primary(ui, "Save").clicked() {
                            self.save_draft(false,exit,ctx); dismiss = true;
                        }
                        if ui.button("Discard").clicked() {
                            leave = Some(exit);
                        }
                    });
                }
                Dialog::InputHelp => {
                    ui.heading("Keyboard controls");
                    ui.label("Tab and Shift+Tab move between controls. Enter activates a focused button. Escape closes the current dialog or goes back.");
                    ui.label("Page Up and Page Down scroll the replay summary, recorded answer or open log.");
                    dismiss = ui.button("Close help").clicked();
                }
            }
        });
        if dismiss || modal.should_close() || leave.is_some() {
            self.shell.dialogs.pop();
            if let Some(exit) = leave {
                self.leave(exit, ctx);
            }
            ctx.request_repaint();
        }
    }
}

pub(super) fn primary(ui: &mut Ui, title: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(title).strong())
            .fill(Color32::from_rgb(44, 100, 82))
            .min_size(egui::vec2(0., 38.)),
    )
}

pub(super) fn issues(ui: &mut Ui, message: &str) {
    for line in message
        .split(['\n', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        ui.label(line);
    }
}

pub(crate) fn follow_focus(ui: &mut Ui) {
    if let Some(id) = ui.memory(|m| m.focused())
        && let Some(control) = ui.ctx().read_response(id)
        && control.gained_focus()
        && ui.max_rect().intersects(control.rect)
    {
        control.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
}

fn home(ui: &mut Ui, shell: &mut Shell) {
    let gold = Color32::from_rgb(240, 198, 128);
    let muted = Color32::from_rgb(169, 192, 186);
    let room = ui.available_width();
    let width = (room - 32.).clamp(240., 960.).min(room);
    ui.add_space((ui.available_height() * 0.13).min(100.));
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        ui.add_space((room - width) * 0.5);
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::vec2(12., 12.);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Magic AI").strong().size(25.));
                ui.separator();
                ui.label(RichText::new("Local play").color(muted));
            });
            ui.add_space(6.);
            egui::Frame::new()
                .fill(Color32::from_rgb(25, 54, 49))
                .stroke(egui::Stroke::new(1., Color32::from_rgb(53, 91, 79)))
                .corner_radius(14)
                .inner_margin(26)
                .show(ui, |ui| {
                    let top = ui.max_rect().right_top();
                    let show_art = width > 620.;

                    if show_art {
                        ui.set_min_height(172.);
                        emblem(ui, top + egui::vec2(-102., 77.), gold);
                        ui.set_max_width((width - 310.).max(300.));
                    }
                    ui.label(
                        RichText::new("LEGACY     /     FIRST TO TWO WINS")
                            .size(13.)
                            .color(gold)
                            .strong(),
                    );
                    ui.label(
                        RichText::new("Play against Generalist").size(if width > 740. {
                            34.
                        } else {
                            28.
                        }),
                    );
                    ui.label(
                        "Choose both decks and your seat, then review the match before you start.",
                    );
                    ui.add_space(7.);
                    let start = primary(ui, "Set up a match");
                    if start.clicked() {
                        shell.open(Route::Setup, &start);
                    }
                    ui.set_min_width((width - 54.).max(0.));
                });
            ui.add_space(4.);
            let options = [
                (Route::Library, "Decks", "Manage decks for both seats."),
                (
                    Route::History,
                    "Open replay",
                    "Verify and explore a recording.",
                ),
                (Route::Settings, "Settings", "Adjust the desktop display."),
            ];
            let mut row = |ui: &mut Ui, (route, title, detail)| {
                let button = ui.add_sized([ui.available_width(), 44.], egui::Button::new(title));
                if button.clicked() {
                    shell.open(route, &button);
                }
                ui.label(RichText::new(detail).color(muted));
            };
            if width > 590. {
                ui.columns(3, |columns| {
                    for (column, link) in columns.iter_mut().zip(options) {
                        row(column, link);
                    }
                });
            } else {
                for link in options {
                    row(ui, link);
                }
            }
        });
    });
}

// A local card-back motif. The screen does not depend on downloaded artwork.
fn emblem(ui: &Ui, center: egui::Pos2, gold: Color32) {
    let painter = ui.painter();
    for index in [-1, 1, 0] {
        let angle = index as f32 * 0.32;
        let rotation = egui::emath::Rot2::from_angle(angle);
        let point = |x, y| {
            center + egui::vec2(angle * 148., angle.abs() * 52.) + rotation * egui::vec2(x, y)
        };
        let corners = |w: f32, h: f32| vec![point(-w, -h), point(w, -h), point(w, h), point(-w, h)];
        let line = egui::Stroke::new(
            1.,
            if index == 0 {
                gold
            } else {
                Color32::from_rgb(107, 159, 137)
            },
        );
        painter.add(egui::Shape::convex_polygon(
            corners(48., 68.),
            Color32::from_rgb(16, 39, 39),
            line,
        ));
        painter.add(egui::Shape::closed_line(corners(42., 62.), line));
        painter.circle_stroke(point(0., 0.), 29., line);
        for i in 0..8 {
            let a = std::f32::consts::FRAC_PI_4 * i as f32;
            let arrow = |d: f32, step: f32| point((a + step).cos() * d, (a + step).sin() * d);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    arrow(38., 0.),
                    arrow(11., 0.39),
                    arrow(5., 0.),
                    arrow(11., -0.39),
                ],
                line.color,
                egui::Stroke::NONE,
            ));
        }
    }
}
