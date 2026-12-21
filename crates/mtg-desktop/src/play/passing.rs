//! A pass is scheduled only for one already-visible question. The worker's
//! mailbox can skip events, so no mode watches for a future opponent action.
use super::{PlayApp, decision};
use crate::{
    live::{Command, Update},
    ui::preferences::{Preferences, Stops},
};
use eframe::egui::{self, Color32, Context, Ui};
use mtg_core::{
    Player,
    game::{Action, Progress, Step},
};
use mtg_runner::session::{Prompt, Response};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Priority {
    revision: u64,
    sequence: u64,
    completed_games: u32,
    turn: u32,
    active: Player,
    step: Step,
    human: Player,
}

impl Priority {
    fn visible(update: &Update, human: Player) -> Option<Self> {
        let (frame, Prompt::Priority(prompt)) = decision::active(update, human)? else {
            return None;
        };
        let view = frame.game.as_ref()?;
        let turn = view.turn.as_ref()?;
        if update.query.is_some()
            || update.payment_draft.is_some()
            || update.inspection.is_some()
            || update.error.is_some()
            || view.state.priority != human
            || view.progress != Progress::Active
            || !view.stack.is_empty()
            || view.opening.is_some()
            || view.resolving.is_some()
            || view.siege_cast.is_some()
            // The priority form can already be editing X or a loyalty target.
            || !prompt.variable_loyalty.is_empty()
        {
            return None;
        }
        Some(Self {
            revision: frame.revision,
            sequence: update.sequence,
            completed_games: frame.match_view.completed_games,
            turn: turn.number,
            active: turn.active,
            step: turn.step,
            human,
        })
    }

    fn stopped(self, stops: Stops) -> bool {
        stops.blocks(self.active == self.human, self.step)
    }
}

enum Advice {
    Ask,
    ProposePass(u64),
}

fn decide(current: Option<Priority>, stops: Stops, armed: Option<Priority>) -> Advice {
    match current {
        Some(p) if armed == Some(p) && !p.stopped(stops) => Advice::ProposePass(p.revision),
        _ => Advice::Ask,
    }
}

#[derive(Default)]
pub(super) struct Passing {
    timer: Option<(Priority, f64)>,
    submitted: Option<u64>,
}

impl PlayApp {
    pub(crate) fn cancel_pass(&mut self) -> bool {
        self.passing.timer.take().is_some()
    }

    fn opportunity(&self, ctx: &Context) -> Option<Priority> {
        let p = Priority::visible(&self.update, self.human)?;
        (!self.is_busy()
            && !self.cancelling
            && self.error.is_none()
            && self.passing.submitted != Some(p.revision)
            && !self.inspect
            && !self.board.drawer_open()
            && !self.editing_text
            && !ctx.text_edit_focused()
            && !egui::Popup::is_any_open(ctx)
            && ctx.memory(|m| m.top_modal_layer().is_none())
            && ctx.input(|i| {
                i.focused
                    && i.viewport().focused != Some(false)
                    && !i.viewport().close_requested()
                    && !i
                        .events
                        .iter()
                        .any(|e| matches!(e, egui::Event::WindowFocused(false)))
            }))
        .then_some(p)
    }

    pub(super) fn pass_controls(&mut self, ui: &mut Ui) {
        let Some(p) = self.opportunity(ui.ctx()) else {
            self.cancel_pass();
            return;
        };
        if p.stopped(Preferences::applied(ui.ctx()).stops) {
            self.cancel_pass();
            ui.weak("Manual · phase stop");
            return;
        }
        let now = ui.input(|i| i.time);
        // A release from the old prompt must not activate the next prompt.
        ui.push_id(
            (
                "pass-once",
                self.decision.offers().0,
                p.sequence,
                self.passing.timer.is_some(),
            ),
            |ui| {
                if let Some((_, due)) = self.passing.timer {
                    let seconds = (due - now).ceil().max(0.);
                    ui.colored_label(Color32::GOLD, format!("Passing in {seconds} s"));
                    if ui.button("Cancel pass").on_hover_text("Escape").clicked() {
                        self.cancel_pass();
                    }
                } else if ui
                    .button("Pass in 3 s")
                    .on_hover_text("Pass this priority once. Escape cancels.")
                    .clicked()
                {
                    self.passing.timer = Some((p, now + 3.));
                    ui.ctx().request_repaint();
                }
            },
        );
    }

    // Run after the whole board so a click, drawer, inspection or other
    // command on the deadline frame always wins over a scheduled pass.
    pub(super) fn finish_pass(&mut self, ctx: &Context) {
        let Some((armed, due)) = self.passing.timer else {
            return;
        };
        let now = ctx.input(|i| i.time);
        let Advice::ProposePass(revision) = decide(
            self.opportunity(ctx),
            Preferences::applied(ctx).stops,
            Some(armed),
        ) else {
            self.cancel_pass();
            return;
        };
        if now < due {
            ctx.request_repaint_after(Duration::from_secs_f64((due - now).min(0.25)));
            return;
        }
        self.cancel_pass();
        ctx.request_repaint();
        if now > due + 1.
            || ctx.input(|i| {
                i.pointer.any_down()
                    || i.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::Key { pressed: true, .. }
                                | egui::Event::PointerButton { .. }
                                | egui::Event::AccessKitActionRequest(_)
                        )
                    })
            })
        {
            return;
        }
        self.passing.submitted = Some(revision);
        self.send(Command::Submit {
            revision,
            response: Response::Game(Action::Pass),
        });
    }
}
