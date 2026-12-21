//! The play host owns one decision at a time. An accepted funding preview
//! can suspend an announcement, but never changes the session revision.
use super::{
    Command, Control, Definitions, Form, Frame, Intent, Player, State, Status, Ui, Update,
};
use mtg_core::game::TurnPrompt;
use mtg_runner::session::{Prompt, Query};
use std::sync::atomic::{AtomicU64, Ordering};

fn actor(prompt: &Prompt) -> Player {
    match prompt {
        Prompt::Match(p) => p.actor(),
        Prompt::Opening(p) => p.actor(),
        Prompt::Resolution(p) => p.actor(),
        Prompt::Replacement(p) => p.actor,
        Prompt::Legend(p) => p.actor,
        Prompt::TriggerTarget(p) => p.actor,
        Prompt::Triggers(p) => p.actor,
        Prompt::SiegeCast(p) => p.actor,
        Prompt::Turn(p) => match p {
            TurnPrompt::Attackers(p) => p.actor,
            TurnPrompt::Blockers(p) => p.actor,
            TurnPrompt::CombatDamage(p) => p.actor,
            TurnPrompt::Discard(p) => p.actor,
        },
        Prompt::Priority(p) => p.actor,
        Prompt::Modal(p) => p.actor,
        Prompt::ModeCast { cast, .. } | Prompt::TargetedCast(cast) => cast.actor,
        Prompt::TieredCast(p) => p.actor,
        Prompt::SplitCast(p) => p.actor,
        Prompt::DividedDamage(p) => p.actor,
        Prompt::ClassLevel(p) => p.actor,
        Prompt::Equip(p) => p.actor,
        Prompt::Fortify(p) => p.actor,
        Prompt::ArtifactActivation(p) => p.actor,
        Prompt::ArtifactReturn(p) => p.actor,
        Prompt::Crew(p) => p.actor,
        Prompt::SacrificeActivation(p) => p.actor,
        Prompt::ChannelActivation(p) => p.actor,
        Prompt::Ninjutsu(p) => p.actor,
        Prompt::TapActivation(p) => p.actor,
        Prompt::Activation(p) => p.actor,
        Prompt::Mana(p) => p.actor,
        Prompt::ManaPayment(p) => p.actor,
        Prompt::CreatureCast(p) | Prompt::SpellCast(p) => p.actor,
    }
}

/// A question belongs to the human only when both the observation and the
/// decision are theirs. The separate inspection view is never consulted.
pub(super) fn active(update: &Update, human: Player) -> Option<(&Frame, &Prompt)> {
    let frame = update.frame.as_ref()?;
    let base = frame.prompt.as_ref()?;
    let prompt = update.query.as_ref().unwrap_or(base);
    (update.state == State::Running
        && matches!(frame.status, Status::Decision {actor, control: Control::Human} if actor == human)
        && frame.match_view.actor == human
        && frame.game.as_ref().is_none_or(|v| v.state.actor == human)
        && actor(base) == human
        && actor(prompt) == human
        && matches!(prompt, Prompt::ManaPayment(_)) == update.payment_draft.is_some())
        .then_some((frame, prompt))
}

pub(super) struct Decision {
    form: Form,
    origin: Option<Box<(Option<Prompt>, Form)>>,
    // Even two sessions on the same screen may reuse the same revision and
    // object ids. Their inputs and egui's retained text buffers must not.
    scope: u64,
}

fn next_scope() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Default for Decision {
    fn default() -> Self {
        Self {
            form: Form::default(),
            origin: None,
            scope: next_scope(),
        }
    }
}

impl Decision {
    pub(super) fn update(&mut self, old: &Update, new: &Update, human: Player, editing: bool) {
        let (Some((before, _)), Some((after, _))) = (active(old, human), active(new, human)) else {
            *self = Self::default();
            return;
        };
        if before.revision != after.revision || before.prompt != after.prompt {
            *self = Self::default();
            return;
        }
        if old.query == new.query && old.payment_draft == new.payment_draft {
            return; // A rejection or inspection refresh is not a new question.
        }
        self.scope = next_scope();
        match (&old.payment_draft, &new.payment_draft) {
            (None, Some(_)) => {
                self.origin = Some(Box::new((
                    old.query.clone(),
                    std::mem::take(&mut self.form),
                )));
            }
            (Some(a), Some(b)) if a.action == b.action => self.form.reset_payment(),
            (Some(_), None) if editing && new.error.is_none() => {
                self.form = self
                    .origin
                    .take()
                    .filter(|o| o.0 == new.query)
                    .map(|o| o.1)
                    .unwrap_or_default();
            }
            _ => *self = Self::default(),
        }
    }

    /// Escape walks one stage back. Back to actions explicitly abandons the
    /// entire announcement. Neither action can submit a game response.
    pub(super) fn previous(&self, update: &Update, human: Player) -> Option<Command> {
        let (frame, _) = active(update, human)?;
        let revision = frame.revision;
        Some(match update.query.as_ref()? {
            Prompt::ModeCast { cast, .. } => Command::Query {
                revision,
                query: Query::Modal(cast.spell),
            },
            Prompt::ManaPayment(_) if self.origin.is_some() => Command::EditPayment { revision },
            _ => Command::Back,
        })
    }

    pub(super) fn set_combat_done(&mut self, done: bool) {
        self.form.set_combat_done(done);
    }

    pub(super) fn offers(&self) -> (u64, &crate::decisions::board::Offers) {
        (self.scope, self.form.board_offers())
    }

    pub(super) fn choose(&mut self, index: usize, revision: u64) -> Option<Command> {
        self.form
            .choose_on_board(index)
            .map(|intent| command(revision, intent))
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        update: &Update,
        human: Player,
        defs: &Definitions,
    ) -> Option<Command> {
        let (frame, prompt) = active(update, human)?;
        let revision = frame.revision;
        ui.push_id(("decision", self.scope), |ui| {
            if let Some(previous) = self.previous(update, human) {
                if ui.button("Back to actions").clicked() {
                    return Some(Command::Back);
                }
                let label = match previous {
                    Command::EditPayment { .. } => Some("Edit announcement"),
                    Command::Query { .. } => Some("Change mode"),
                    _ => None,
                };
                if let Some(label) = label
                    && ui.button(label).clicked()
                {
                    return Some(previous);
                }
            }
            match prompt {
                Prompt::Triggers(p) => {
                    ui.label(format!("Pending triggers · {}", p.abilities.len()));
                }
                Prompt::TriggerTarget(_) => {
                    ui.label("Pending trigger · choose targets");
                }
                _ => {}
            }
            let intent = match (prompt, &update.payment_draft) {
                (Prompt::ManaPayment(payment), Some(draft)) => {
                    self.form
                        .show_payment(ui, frame, payment, &draft.action, &draft.abilities)
                }
                _ => self.form.show_live(ui, frame, prompt, defs),
            };
            if let Some(view) = &frame.game {
                use crate::decisions::board::caption;
                for (i, link) in self.form.board_offers().links.iter().enumerate() {
                    ui.label(format!(
                        "{} · {} · {} › {}",
                        i + 1,
                        link.label,
                        caption(view, link.from),
                        caption(view, link.to)
                    ));
                }
            }
            intent.map(|intent| command(revision, intent))
        })
        .inner
    }
}

fn command(revision: u64, intent: Intent) -> Command {
    match intent {
        Intent::Query(query) => Command::Query { revision, query },
        Intent::Submit(response) => Command::Submit { revision, response },
    }
}
