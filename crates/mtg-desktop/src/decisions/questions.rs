//! Staged questions share the same intents as the original typed forms.
use super::*;

pub(super) fn remaining(ui: &mut Ui, selected: usize, minimum: usize) {
    if selected < minimum {
        ui.small(format!("Choose {} more to continue.", minimum - selected));
    }
}

pub(super) fn starter(ui: &mut Ui, actor: Player) -> Option<Intent> {
    ui.heading("Play or draw?");
    for starter in [actor, actor.opponent()] {
        if ui
            .button(if starter == actor {
                "Play first"
            } else {
                "Draw first"
            })
            .clicked()
        {
            return Some(Intent::Submit(Response::Match(
                match_play::Action::ChooseStarter { starter },
            )));
        }
    }
    None
}

impl Form {
    pub(super) fn opening(
        &mut self,
        ui: &mut Ui,
        prompt: &OpeningPrompt,
        names: &BTreeMap<ObjectId, String>,
    ) -> Option<Intent> {
        match prompt {
            OpeningPrompt::BeginOnBattlefield { candidates, .. } => {
                ui.heading("Opening-hand permanents");
                for id in candidates {
                    if let Some(intent) = submit(
                        ui,
                        &format!("Begin with {} on the battlefield", name(names, *id)),
                        Some(Action::BeginOnBattlefield { card: Some(*id) }),
                    ) {
                        return Some(intent);
                    }
                }
                submit(
                    ui,
                    "Keep remaining cards in hand",
                    Some(Action::BeginOnBattlefield { card: None }),
                )
            }
            OpeningPrompt::Mulligan {
                mulligans,
                may_mulligan,
                ..
            } => {
                ui.heading("Opening hand");
                ui.label(format!("Mulligans taken: {mulligans}"));
                if let Some(intent) =
                    submit(ui, "Keep hand", Some(Action::Mulligan { take: false }))
                {
                    return Some(intent);
                }
                if !may_mulligan {
                    ui.small("No further mulligans are available.");
                }
                submit(
                    ui,
                    "Take a mulligan",
                    may_mulligan.then_some(Action::Mulligan { take: true }),
                )
            }
            OpeningPrompt::Bottom {
                candidates, count, ..
            } => {
                ui.heading(format!("Bottom {count} cards"));
                select_up_to(ui, &mut self.selected, candidates, names, *count);
                ui.small(format!(
                    "Cards selected · {} / {count}",
                    self.selected.len()
                ));
                remaining(ui, self.selected.len(), *count);

                ui.label("Selected cards, top to bottom:");
                reorder(ui, &mut self.selected, names);
                submit(
                    ui,
                    "Confirm bottom cards",
                    (self.selected.len() == *count).then(|| Action::Bottom {
                        cards: self.selected.clone(),
                    }),
                )
            }
        }
    }

    pub(super) fn modes(
        &mut self,
        ui: &mut Ui,
        p: &ModalPrompt,
        names: &BTreeMap<ObjectId, String>,
        cast_form: CastForm,
    ) -> Option<Intent> {
        if let Some(multiple) = &p.multiple {
            ui.heading(format!("Choose 1–{} modes", multiple.maximum));
            self.selected_modes
                .retain(|index, _| multiple.targets.contains_key(index));
            for (i, mode) in p.modes.iter().enumerate() {
                ui.small(format!("Mode {}", i + 1));
                ui.push_id(mode.index, |ui| {
                    let mut selected = self.selected_modes.contains_key(&mode.index);
                    let enabled = selected || self.selected_modes.len() < multiple.maximum;
                    if ui
                        .add_enabled(
                            enabled,
                            egui::Checkbox::new(&mut selected, effect_name(&mode.effect)),
                        )
                        .changed()
                    {
                        if selected {
                            self.selected_modes.insert(mode.index, Vec::new());
                        } else {
                            self.selected_modes.remove(&mode.index);
                        }
                    }
                    if let Some(targets) = self.selected_modes.get_mut(&mode.index) {
                        let options = &multiple.targets[&mode.index];
                        ui.indent("mode-targets", |ui| {
                            select_mode_targets(
                                ui,
                                &mut self.board,
                                Some(mode.index),
                                targets,
                                &options.candidates,
                                options.count,
                                names,
                            );
                        });
                    }
                });
            }
            ui.small(format!(
                "Modes selected · {} / {}",
                self.selected_modes.len(),
                multiple.maximum
            ));
            if self.selected_modes.is_empty() {
                ui.label("Choose at least one mode.");
            } else if self.selected_modes.len() == multiple.maximum
                && p.modes.len() > multiple.maximum
            {
                ui.small("Remove a mode to choose another.");
            }
            let payment = if matches!(cast_form, CastForm::Pooled) {
                self.mana(ui, &multiple.cost, multiple.available)
            } else {
                Some([0; 6])
            };
            let valid = !self.selected_modes.is_empty()
                && self
                    .selected_modes
                    .iter()
                    .all(|(index, targets)| multiple.targets[index].count.allows(targets.len()));
            let action = payment.filter(|_| valid).map(|payment| Action::CastModes {
                spell: p.spell,
                modes: self
                    .selected_modes
                    .iter()
                    .map(|(&index, targets)| ModeSelection {
                        index,
                        targets: targets.clone(),
                    })
                    .collect(),
                payment,
            });
            cast_form.finish(ui, "Cast spell", Some(multiple.cost.clone()), action)
        } else {
            ui.heading("Choose a mode");
            ui.small("Choose one to continue.");
            for (i, mode) in p.modes.iter().enumerate() {
                ui.small(format!("Mode {}", i + 1));
                if ui.button(effect_name(&mode.effect)).clicked() {
                    return Some(Intent::Query(Query::ModeCast {
                        spell: p.spell,
                        mode: mode.index,
                    }));
                }
            }
            None
        }
    }
}
