//! Board options are collected from the actual controls for this paint.
//! A card's name, location or art can never grant it an action.
use super::*;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum TargetKey {
    Object(u64),
    Player(u8),
}

impl From<Target> for TargetKey {
    fn from(target: Target) -> Self {
        match target {
            Target::Object(id) => Self::Object(id.0),
            Target::Player(p) => Self::Player(p.index() as u8),
        }
    }
}

#[derive(Default)]
pub struct Offers {
    pub choices: Vec<Choice>,
    by_target: HashMap<TargetKey, Vec<usize>>,
    pub links: Vec<Link>,
    pub source: Option<ObjectId>,
}

pub struct Choice {
    pub on: Target,
    pub label: Arc<str>,
    edit: Edit,
}

pub(super) struct TargetBatch<'a> {
    choices: &'a mut Vec<Choice>,
    indices: &'a mut Vec<usize>,
    on: Target,
}

impl TargetBatch<'_> {
    pub(super) fn add(&mut self, label: impl Into<Arc<str>>, edit: Edit) {
        let index = self.choices.len();
        self.choices.push(Choice {
            on: self.on,
            label: label.into(),
            edit,
        });
        self.indices.push(index);
    }
}

pub struct Link {
    pub from: Target,
    pub to: Target,
    pub label: String,
}

#[derive(Clone, Copy)]
pub(super) enum Group {
    Selected,
    Convoke,
    Lands,
}

pub(super) enum Edit {
    Combat(combat::Change),
    Loyalty(ObjectId, usize),
    Toggle(ObjectId, Group),
    Intent(Box<Intent>),
    Target,
    Mode(Option<usize>),
    Alternative(ObjectId),
    Damage(ObjectId, u32),
}

impl Offers {
    pub(super) fn reset(&mut self, prompt: Option<&Prompt>) {
        self.choices.clear();
        for v in self.by_target.values_mut() {
            v.clear();
        }
        self.links.clear();
        self.source = prompt.and_then(|prompt| match prompt {
            Prompt::ModeCast { cast, .. } | Prompt::TargetedCast(cast) => Some(cast.spell),
            Prompt::Modal(p) => Some(p.spell),
            Prompt::DividedDamage(p) => Some(p.spell),
            Prompt::TriggerTarget(p) => ability_source(&p.ability.kind),
            Prompt::Equip(p) | Prompt::Fortify(p) => Some(p.source),
            Prompt::Activation(p) => Some(p.source),
            Prompt::ChannelActivation(p) => Some(p.source),
            Prompt::ArtifactActivation(p) => Some(p.source),
            Prompt::Crew(p) => Some(p.source),
            Prompt::Ninjutsu(p) => Some(p.source),
            Prompt::SacrificeActivation(p) => Some(p.source),
            Prompt::CreatureCast(p) | Prompt::SpellCast(p) => Some(p.spell),
            _ => None,
        });
    }

    pub(super) fn reserve_choices(&mut self, additional: usize) {
        self.choices.reserve(additional);
    }

    pub(super) fn batch(&mut self, on: Target, reserve: usize) -> TargetBatch<'_> {
        let indices = self.by_target.entry(TargetKey::from(on)).or_default();
        indices.reserve(reserve);
        TargetBatch {
            choices: &mut self.choices,
            indices,
            on,
        }
    }

    pub(super) fn add(&mut self, on: Target, label: impl Into<Arc<str>>, edit: Edit) {
        let index = self.choices.len();
        self.choices.push(Choice {
            on,
            label: label.into(),
            edit,
        });
        self.by_target.entry(TargetKey::from(on)).or_default().push(index);
    }

    pub fn has_choices(&self, on: Target) -> bool {
        self.by_target
            .get(&TargetKey::from(on))
            .is_some_and(|v| !v.is_empty())
    }

    pub fn choices_for(&self, on: Target) -> impl Iterator<Item = (usize, &Choice)> {
        self.by_target
            .get(&TargetKey::from(on))
            .into_iter()
            .flat_map(|indices| indices.iter().map(|&i| (i, &self.choices[i])))
    }

    pub(super) fn toggle(&mut self, id: ObjectId, group: Group, checked: bool, action: &str) {
        let on = Target::Object(id);
        let label = if checked {
            self.link(on, action);
            format!("Remove · {action}")
        } else {
            action.into()
        };
        self.add(on, label, Edit::Toggle(id, group));
    }

    pub(super) fn action(
        &mut self,
        ui: &mut Ui,
        source: ObjectId,
        label: String,
        intent: Intent,
    ) -> Option<Intent> {
        if ui.button(&label).clicked() {
            return Some(intent);
        }
        let label = match &intent {
            Intent::Query(Query::TapActivation(_)) => format!("{label} · tap"),
            Intent::Query(Query::ArtifactActivation(_)) => format!("{label} · artifact"),
            Intent::Query(Query::SacrificeActivation(_)) => format!("{label} · sacrifice"),
            Intent::Query(Query::Activation(_)) => format!("{label} · choose target"),
            Intent::Query(Query::ManaPayment { .. }) => format!("Stage {label}"),
            Intent::Submit(Response::Game(Action::TapLand { .. })) => format!("Commit {label}"),
            _ => label,
        };
        self.add(
            Target::Object(source),
            label,
            Edit::Intent(Box::new(intent)),
        );
        None
    }

    pub(super) fn link(&mut self, to: Target, label: impl Into<String>) {
        if let Some(id) = self.source {
            self.links.push(Link {
                from: Target::Object(id),
                to,
                label: label.into(),
            });
        }
    }

    pub(super) fn targets(&mut self, targets: &[Target], selected: Option<Target>) {
        for &t in targets {
            self.add(t, "Choose target", Edit::Target);
        }
        if let Some(t) = selected.filter(|t| targets.contains(t)) {
            self.link(t, "Target");
        }
    }
}

impl Form {
    pub fn board_offers(&self) -> &Offers {
        &self.board
    }

    /// The play host consumes a choice in the same frame that produced it.
    /// Selection edits have no worker command and still require confirmation.
    pub fn choose_on_board(&mut self, index: usize) -> Option<Intent> {
        self.board.by_target.clear();
        let Choice { on, edit, .. } = std::mem::take(&mut self.board.choices)
            .into_iter()
            .nth(index)?;
        match edit {
            Edit::Intent(intent) => return Some(*intent),
            Edit::Target => self.target = Some(on),
            Edit::Combat(change) => self.combat.apply(change),
            Edit::Loyalty(source, ability) => {
                self.loyalty_choices.get_mut(&(source, ability))?.1 = Some(on)
            }
            Edit::Toggle(id, group) => {
                let picks = match group {
                    Group::Selected => &mut self.selected,
                    Group::Convoke => &mut self.convoking,
                    Group::Lands => &mut self.sacrifice_lands,
                };
                if picks.contains(&id) {
                    picks.retain(|v| *v != id);
                } else {
                    picks.push(id);
                }
            }
            Edit::Mode(mode) => {
                let picks = if let Some(mode) = mode {
                    self.selected_modes.get_mut(&mode)?
                } else {
                    &mut self.mode_targets
                };
                if picks.contains(&on) {
                    picks.retain(|t| *t != on);
                } else {
                    picks.push(on);
                }
            }
            Edit::Alternative(id) => self.alternative = Some(id),
            Edit::Damage(id, value) => {
                self.amounts.insert((id, 0), value);
            }
        }
        None
    }
}

/// A stack item's id and the object that originated its ability are distinct.
pub fn ability_source(kind: &SpellKind) -> Option<ObjectId> {
    match kind {
        SpellKind::PendingTargetedTrigger { source, .. }
        | SpellKind::TargetedTrigger { source, .. }
        | SpellKind::TriggeredAbility { source, .. }
        | SpellKind::TargetedAbility { source, .. }
        | SpellKind::Ability { source, .. } => Some(*source),
        SpellKind::LinkedGraveyardExile { link, .. } => Some(link.source),
        _ => None,
    }
}

pub fn departed(view: &View, kind: &SpellKind) -> bool {
    ability_source(kind).is_some_and(|id| !view.state.public_objects.iter().any(|o| o.id == id))
}

pub fn caption(view: &View, target: Target) -> String {
    match target {
        Target::Player(p) => player(p).to_owned(),
        Target::Object(id) => {
            let object = view
                .state
                .public_objects
                .iter()
                .chain(&view.state.own_hand)
                .find(|o| o.id == id);
            if let Some(o) = object {
                return format!("{} (#{})", o.card, id.0);
            }
            if view.stack.iter().any(|s| s.object == id) {
                return format!("Stack item #{}", id.0);
            }
            "Unavailable object".into()
        }
    }
}

pub fn stack_targets(kind: &SpellKind) -> Vec<Target> {
    match kind {
        SpellKind::Targeted { target, .. }
        | SpellKind::ReplicatedTargeted { target, .. }
        | SpellKind::Modal { target, .. }
        | SpellKind::TargetedAbility { target, .. }
        | SpellKind::TargetedTrigger {
            target: Some(target),
            ..
        } => vec![*target],
        SpellKind::DividedCreatureDamage { assignments } => assignments
            .iter()
            .map(|a| Target::Object(a.target))
            .collect(),
        SpellKind::TriggeredAbility { instructions, .. } => instructions
            .iter()
            .flat_map(|step| match step {
                Instruction::DividedTriggerDamage { assignments } => assignments.as_slice(),
                _ => &[],
            })
            .map(|a| Target::Object(a.target))
            .collect(),
        SpellKind::ModalDamage { targets, .. } => targets.clone(),
        SpellKind::Modes { modes } => modes
            .iter()
            .flat_map(|m| m.targets.iter().copied())
            .collect(),
        SpellKind::LinkedGraveyardExile { cards, .. } => {
            cards.iter().copied().map(Target::Object).collect()
        }
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_target_index_matches_linear_scan_across_resets() {
        let mut offers = Offers::default();
        let targets = [
            Target::Player(Player::One),
            Target::Player(Player::Two),
            Target::Object(ObjectId(1)),
            Target::Object(ObjectId(2)),
            Target::Object(ObjectId(99)),
        ];
        for pass in 0..2 {
            offers.reset(None);
            offers.add(
                Target::Player(Player::One),
                format!("p1-{pass}"),
                Edit::Target,
            );
            {
                let mut batch = offers.batch(Target::Object(ObjectId(1)), 5);
                for k in 0..5 {
                    batch.add(format!("obj1-{pass}-{k}"), Edit::Target);
                }
            }
            offers.add(
                Target::Object(ObjectId(2)),
                format!("obj2-{pass}"),
                Edit::Target,
            );
            offers.add(
                Target::Object(ObjectId(1)),
                format!("obj1-extra-{pass}"),
                Edit::Target,
            );

            for &t in &targets {
                let linear_has = offers.choices.iter().any(|c| c.on == t);
                assert_eq!(offers.has_choices(t), linear_has);
                let linear: Vec<(usize, &str)> = offers
                    .choices
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.on == t)
                    .map(|(i, c)| (i, c.label.as_ref()))
                    .collect();
                let indexed: Vec<(usize, &str)> = offers
                    .choices_for(t)
                    .map(|(i, c)| (i, c.label.as_ref()))
                    .collect();
                assert_eq!(indexed, linear);
            }
        }
    }
}
