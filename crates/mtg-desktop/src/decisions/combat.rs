//! Combat drafts are scoped to one TurnPrompt. Board and form edits are
//! local until the same enabled confirmation emits the complete declaration.
use super::*;
use std::{collections::HashMap, sync::Arc};
type Names = BTreeMap<ObjectId, String>;

struct NameIndex<'a> {
    names: &'a Names,
    counts: HashMap<&'a str, u32>,
}

impl<'a> NameIndex<'a> {
    fn new(names: &'a Names) -> Self {
        let mut counts = HashMap::with_capacity(names.len());
        for n in names.values() {
            *counts.entry(n.as_str()).or_insert(0) += 1;
        }
        Self { names, counts }
    }

    // Keep existing accessible names for unique cards. Distinguish copies when
    // the same text would otherwise appear twice in a list.
    fn card(&self, id: ObjectId) -> String {
        match self.names.get(&id) {
            Some(title) if self.counts.get(title.as_str()).copied().unwrap_or(0) > 1 => {
                format!("{title} (#{})", id.0)
            }
            Some(title) => title.clone(),
            None => "Card or ability".into(),
        }
    }

    fn display(&self, t: Target) -> String {
        match t {
            Target::Player(p) => player(p).into(),
            Target::Object(id) => self.card(id),
        }
    }
}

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

fn offer(board: &mut Offers, on: Target, label: impl Into<Arc<str>>, change: Change) {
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

// Keep existing accessible names for unique cards via NameIndex.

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
        let index = NameIndex::new(names);
        match prompt {
            TurnPrompt::Attackers(p) => self.attackers(ui, p, &index, board, done),
            TurnPrompt::Blockers(p) => self.blockers(ui, p, &index, board, done),
            TurnPrompt::CombatDamage(p) => self.assign(ui, p, &index, board, step, done),
            TurnPrompt::Discard(_) => unreachable!("discard uses its own form"),
        }
    }

    fn attackers(
        &mut self,
        ui: &mut Ui,
        p: &AttackPrompt,
        index: &NameIndex<'_>,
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
                        |t| format!("All at {}", index.display(t)),
                    ))
                    .show_ui(ui, |ui| {
                        for &t in &p.destinations {
                            if ui
                                .selectable_value(
                                    &mut self.all_at,
                                    Some(t),
                                    format!("All at {}", index.display(t)),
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
                let title = index.card(id);
                let mut selected = self.attacks.contains_key(&id);
                if p.required.contains(&id) {
                    ui.label(format!("Must attack: {title}"));
                } else {
                    let name = name(index.names, id);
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
                            to.map_or_else(|| "Choose defender".into(), |t| index.display(t)),
                        )
                        .show_ui(ui, |ui| {
                            for &t in &p.destinations {
                                if ui
                                    .selectable_value(to, Some(t), index.display(t))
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
                            format!("{title} attacks {}", index.display(t)),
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
        index: &NameIndex<'_>,
        board: &mut Offers,
        done: bool,
    ) -> Option<Intent> {
        ui.heading("Declare blockers");
        if p.legal_pairs.is_empty() {
            ui.label("No legal blocks.");
        } else if ui.button("Clear all").clicked() {
            self.blocks.clear();
        }
        let mut by_blocker: BTreeMap<ObjectId, Vec<&Block>> = BTreeMap::new();
        let mut attacker_labels: HashMap<u64, String> = HashMap::new();
        let mut block_offer_labels: HashMap<u64, Arc<str>> = HashMap::new();
        for pair in &p.legal_pairs {
            by_blocker.entry(pair.blocker).or_default().push(pair);
            attacker_labels
                .entry(pair.attacker.0)
                .or_insert_with(|| index.card(pair.attacker));
        }
        block_offer_labels.reserve(attacker_labels.len());
        for (&attacker, label) in &attacker_labels {
            block_offer_labels.insert(attacker, Arc::from(format!("Block {label}")));
        }
        let remove_block_label: Arc<str> = Arc::from("Remove block");
        board.reserve_choices(p.legal_pairs.len());

        let mut blocks = vec![];
        for (id, pairs) in by_blocker {
            let from = Target::Object(id);
            let before = self.blocks.get(&id).copied();
            let mut selected = before;
            let label = ui.label(format!("{} blocks", index.card(id)));
            egui::ComboBox::from_id_salt(("block", id.0))
                .selected_text(selected.map_or_else(
                    || "No block".into(),
                    |a| {
                        attacker_labels
                            .get(&a.0)
                            .cloned()
                            .unwrap_or_else(|| index.card(a))
                    },
                ))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut selected, None, "No block")
                        .clicked()
                    {
                        ui.close();
                    }
                    for pair in &pairs {
                        if ui
                            .selectable_value(
                                &mut selected,
                                Some(pair.attacker),
                                attacker_labels[&pair.attacker.0].as_str(),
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
            let mut selected_pair: Option<&Block> = None;
            {
                let mut batch = board.batch(from, pairs.len());
                for pair in pairs {
                    let t = pair.attacker;
                    if Some(t) == selected {
                        selected_pair = Some(pair);
                        batch.add(
                            Arc::clone(&remove_block_label),
                            Edit::Combat(Change::Block(id, None)),
                        );
                    } else {
                        batch.add(
                            Arc::clone(&block_offer_labels[&t.0]),
                            Edit::Combat(Change::Block(id, Some(t))),
                        );
                    }
                }
            }
            if let Some(pair) = selected_pair {
                blocks.push(pair.clone());
                line(board, id, Target::Object(pair.attacker), "Block");
            }
        }
        let valid = if p.menace_attackers.is_empty() {
            true
        } else {
            let mut blocker_counts: HashMap<u64, usize> = HashMap::with_capacity(blocks.len());
            for b in &blocks {
                *blocker_counts.entry(b.attacker.0).or_insert(0) += 1;
            }
            p.menace_attackers
                .iter()
                .all(|id| blocker_counts.get(&id.0).copied().unwrap_or(0) != 1)
        };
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
        index: &NameIndex<'_>,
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
            let title = index.card(id);
            ui.strong(format!("{title} · {} damage", source.power));
            let mut damage = vec![];
            let mut total = 0u64;
            for (i, &to) in source.recipients.iter().enumerate() {
                let n = self.damage.entry((id, to)).or_default();
                let single = source.recipients.len() == 1;
                if single {
                    *n = source.power;
                }
                let recipient_label = index.display(to);
                ui.push_id(("portion", id.0, i), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        count_input(
                            ui,
                            format!("{} · {recipient_label}", i + 1),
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
                        format!("+1 from {title} to {recipient_label}"),
                        Change::Damage(id, to, *n + 1),
                    );
                }
                if *n > 0 {
                    if !single {
                        offer(
                            board,
                            to,
                            format!("−1 from {title} to {recipient_label}"),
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
