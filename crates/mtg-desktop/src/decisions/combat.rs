//! Combat drafts are scoped to one TurnPrompt. Board and form edits are
//! local until the same enabled confirmation emits the complete declaration.
use super::*;
type Names = BTreeMap<ObjectId, String>;

#[derive(Default)]
pub(super) struct Draft {
    // Absence means not attacking. None means selected but still needs a defender.
    attacks: BTreeMap<ObjectId, Option<Target>>,
    all_at: Option<Target>,
    skip: bool,
    blocks: BTreeMap<ObjectId, ObjectId>,
    damage: BTreeMap<(ObjectId, Target), u32>,
    pub(super) done: bool,
}

pub(super) enum Change {
    Select(ObjectId, bool),
    Defend(ObjectId, Target),
    Block(ObjectId, Option<ObjectId>),
    Damage(ObjectId, Target, u32),
}

fn offer(board: &mut Offers, on: Target, label: impl Into<String>, change: Change) {
    board.add(on, label, Edit::Combat(change));
}

fn line(board: &mut Offers, source: ObjectId, to: Target, label: impl Into<String>) {
    board.links.push(board::Link {
        from: Target::Object(source),
        to,
        label: label.into(),
    });
}

fn confirm(ui: &mut Ui, label: &str, action: Option<Action>, done: bool) -> Option<Intent> {
    let button = ui.add_enabled(action.is_some(), egui::Button::new(label));
    ui.small("Done · Ctrl+Enter");
    action
        .filter(|_| button.clicked() || (done && button.enabled()))
        .map(|a| Intent::Submit(Response::Game(a)))
}

// Keep existing accessible names for unique cards. Distinguish copies when
// the same text would otherwise appear twice in a list.
fn card(names: &Names, id: ObjectId) -> String {
    let title = name(names, id);
    if names.values().filter(|n| **n == title).nth(1).is_some() {
        target_label(names, Target::Object(id))
    } else {
        title
    }
}

fn display(names: &Names, t: Target) -> String {
    match t {
        Target::Player(p) => player(p).into(),
        Target::Object(id) => card(names, id),
    }
}

impl Draft {
    pub(super) fn apply(&mut self, change: Change) {
        self.skip = false;
        match change {
            Change::Select(id, true) => {
                self.attacks.entry(id).or_default();
            }
            Change::Select(id, false) => {
                self.attacks.remove(&id);
            }
            Change::Defend(id, t) => {
                self.attacks.insert(id, Some(t));
            }
            Change::Block(id, Some(t)) => {
                self.blocks.insert(id, t);
            }
            Change::Block(id, None) => {
                self.blocks.remove(&id);
            }
            Change::Damage(source, t, n) => {
                self.damage.insert((source, t), n);
            }
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        prompt: &TurnPrompt,
        names: &Names,
        step: Option<Step>,
        board: &mut Offers,
    ) -> Option<Intent> {
        let done = std::mem::take(&mut self.done);
        match prompt {
            TurnPrompt::Attackers(p) => self.attackers(ui, p, names, board, done),
            TurnPrompt::Blockers(p) => self.blockers(ui, p, names, board, done),
            TurnPrompt::CombatDamage(p) => self.assign(ui, p, names, board, step, done),
            TurnPrompt::Discard(_) => unreachable!("discard uses its own form"),
        }
    }

    fn attackers(
        &mut self,
        ui: &mut Ui,
        p: &AttackPrompt,
        names: &Names,
        board: &mut Offers,
        done: bool,
    ) -> Option<Intent> {
        ui.heading("Declare attackers");
        let only = match p.destinations.as_slice() {
            [one] => Some(*one),
            _ => None,
        };
        if p.candidates.is_empty() {
            ui.label("No creatures can attack.");
        } else {
            if only.is_none() {
                let label = ui.label("Defender for all");
                egui::ComboBox::from_id_salt("all-at")
                    .selected_text(self.all_at.map_or_else(
                        || "Choose defender".into(),
                        |t| format!("All at {}", display(names, t)),
                    ))
                    .show_ui(ui, |ui| {
                        for &t in &p.destinations {
                            if ui
                                .selectable_value(
                                    &mut self.all_at,
                                    Some(t),
                                    format!("All at {}", display(names, t)),
                                )
                                .clicked()
                            {
                                ui.close();
                            }
                        }
                    })
                    .response
                    .labelled_by(label.id);
            }
            let all = only.or(self.all_at).filter(|t| p.destinations.contains(t));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(all.is_some(), egui::Button::new("Attack all"))
                    .clicked()
                    && let Some(to) = all
                {
                    self.attacks = p.candidates.iter().map(|&id| (id, Some(to))).collect();
                    self.skip = false;
                }
                if ui.button("Clear all").clicked() {
                    *self = Self::default();
                }
            });
            if all.is_none() {
                ui.small("Choose a defender for all or assign each attacker below.");
            }
        }
        for &id in &p.required {
            self.attacks.entry(id).or_default();
        }
        let mut attacks = vec![];
        for &id in &p.candidates {
            ui.push_id(("attacker", id.0), |ui| {
                let title = card(names, id);
                let mut selected = self.attacks.contains_key(&id);
                if p.required.contains(&id) {
                    ui.label(format!("Must attack: {title}"));
                } else {
                    let name = name(names, id);
                    ui.horizontal_wrapped(|ui| {
                        if ui.checkbox(&mut selected, &name).changed() {
                            self.apply(Change::Select(id, selected));
                        }
                        if name != title {
                            ui.small(format!("#{}", id.0));
                        }
                    });
                    offer(
                        board,
                        Target::Object(id),
                        if selected {
                            "Remove attacker"
                        } else {
                            "Attack"
                        },
                        Change::Select(id, !selected),
                    );
                }
                let Some(to) = self.attacks.get_mut(&id) else {
                    return;
                };
                if let Some(t) = only {
                    *to = Some(t);
                } else {
                    let label = ui.label(format!("{title} attacks"));
                    egui::ComboBox::from_id_salt("attack-destination")
                        .selected_text(
                            to.map_or_else(|| "Choose defender".into(), |t| display(names, t)),
                        )
                        .show_ui(ui, |ui| {
                            for &t in &p.destinations {
                                if ui
                                    .selectable_value(to, Some(t), display(names, t))
                                    .clicked()
                                {
                                    ui.close();
                                }
                            }
                        })
                        .response
                        .labelled_by(label.id);
                    for &t in &p.destinations {
                        offer(
                            board,
                            t,
                            format!("{title} attacks {}", display(names, t)),
                            Change::Defend(id, t),
                        );
                    }
                }
                if let Some(destination) = to.filter(|t| p.destinations.contains(t)) {
                    attacks.push(Attack {
                        attacker: id,
                        destination,
                    });
                    line(board, id, destination, "Attack");
                }
            });
        }
        let ready = attacks.len() == self.attacks.len();
        if !ready {
            ui.label("Choose a defender for each selected attacker.");
        }
        let empty = attacks.is_empty() && !p.candidates.is_empty();
        let action = if attacks
            .iter()
            .all(|a| a.destination == Target::Player(p.actor.opponent()))
        {
            Action::DeclareAttackers {
                attackers: attacks.iter().map(|a| a.attacker).collect(),
            }
        } else {
            Action::DeclareAttacks { attacks }
        };
        if empty && self.skip {
            ui.label("You have creatures that can attack. Skip the attack?");
            if ui.button("Keep choosing").clicked() {
                self.skip = false;
                return None;
            }
            return confirm(ui, "Skip attack", ready.then_some(action), done);
        }
        let intent = confirm(ui, "Confirm attackers", ready.then_some(action), done)?;
        if empty {
            self.skip = true;
            ui.ctx().request_repaint();
            None
        } else {
            Some(intent)
        }
    }

    fn blockers(
        &mut self,
        ui: &mut Ui,
        p: &BlockPrompt,
        names: &Names,
        board: &mut Offers,
        done: bool,
    ) -> Option<Intent> {
        ui.heading("Declare blockers");
        if p.legal_pairs.is_empty() {
            ui.label("No legal blocks.");
        } else if ui.button("Clear all").clicked() {
            self.blocks.clear();
        }
        let mut blocks = vec![];
        for id in p
            .legal_pairs
            .iter()
            .map(|b| b.blocker)
            .collect::<BTreeSet<_>>()
        {
            let from = Target::Object(id);
            let before = self.blocks.get(&id).copied();
            let mut selected = before;
            let label = ui.label(format!("{} blocks", card(names, id)));
            egui::ComboBox::from_id_salt(("block", id.0))
                .selected_text(selected.map_or_else(|| "No block".into(), |a| card(names, a)))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut selected, None, "No block")
                        .clicked()
                    {
                        ui.close();
                    }
                    for pair in p.legal_pairs.iter().filter(|b| b.blocker == id) {
                        if ui
                            .selectable_value(
                                &mut selected,
                                Some(pair.attacker),
                                card(names, pair.attacker),
                            )
                            .clicked()
                        {
                            ui.close();
                        }
                    }
                })
                .response
                .labelled_by(label.id);
            if selected != before {
                self.apply(Change::Block(id, selected));
            }
            for pair in p.legal_pairs.iter().filter(|b| b.blocker == id) {
                let t = pair.attacker;
                if Some(t) == selected {
                    blocks.push(pair.clone());
                    line(board, id, Target::Object(t), "Block");
                    offer(board, from, "Remove block", Change::Block(id, None));
                } else {
                    offer(
                        board,
                        from,
                        format!("Block {}", card(names, t)),
                        Change::Block(id, Some(t)),
                    );
                }
            }
        }
        let valid = p
            .menace_attackers
            .iter()
            .all(|id| blocks.iter().filter(|b| b.attacker == *id).count() != 1);
        if !valid {
            ui.label("Creatures with menace need at least two blockers.");
        }
        confirm(
            ui,
            "Confirm blockers",
            valid.then_some(Action::DeclareBlockers { blocks }),
            done,
        )
    }

    fn assign(
        &mut self,
        ui: &mut Ui,
        p: &DamagePrompt,
        names: &Names,
        board: &mut Offers,
        step: Option<Step>,
        done: bool,
    ) -> Option<Intent> {
        ui.heading(if step == Some(Step::FirstStrikeDamage) {
            "First-strike damage"
        } else {
            "Assign combat damage"
        });
        let mut assignments = vec![];
        let mut valid = true;
        for source in &p.sources {
            let id = source.source;
            let title = card(names, id);
            ui.strong(format!("{title} · {} damage", source.power));
            let mut damage = vec![];
            let mut total = 0u64;
            for (i, &to) in source.recipients.iter().enumerate() {
                let n = self.damage.entry((id, to)).or_default();
                let single = source.recipients.len() == 1;
                if single {
                    *n = source.power;
                }
                ui.push_id(("portion", id.0, i), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        count_input(
                            ui,
                            format!("{} · {}", i + 1, display(names, to)),
                            n,
                            source.power,
                        );
                    });
                });
                if let Target::Object(target) = to
                    && let Some((_, threshold)) =
                        source.trample_thresholds.iter().find(|(t, _)| *t == target)
                {
                    ui.small(format!("Lethal for trample · {threshold}"));
                }
                if !single && *n < source.power {
                    offer(
                        board,
                        to,
                        format!("+1 from {title} to {}", display(names, to)),
                        Change::Damage(id, to, *n + 1),
                    );
                }
                if *n > 0 {
                    if !single {
                        offer(
                            board,
                            to,
                            format!("−1 from {title} to {}", display(names, to)),
                            Change::Damage(id, to, *n - 1),
                        );
                    }
                    damage.push(DamagePortion {
                        recipient: to,
                        amount: *n,
                    });
                    line(board, id, to, format!("{n} damage"));
                    total += u64::from(*n);
                }
            }
            if source.trample_to.is_some() {
                ui.small("Trample uses combined damage. The engine checks lethal assignments.");
            }
            let power = u64::from(source.power);
            valid &= total == power;
            if total > power {
                ui.label(format!("Remove {} excess damage", total - power));
            } else {
                ui.label(format!("{} damage remaining", power - total));
            }
            assignments.push(DamageAssignment { source: id, damage });
        }
        confirm(
            ui,
            "Confirm damage",
            valid.then_some(Action::AssignCombatDamage { assignments }),
            done,
        )
    }
}
