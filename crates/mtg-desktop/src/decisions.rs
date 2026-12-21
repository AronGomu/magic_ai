//! Human-editable typed choices. The engine remains the final legality check.
use crate::ui::activation_effect_label;
use eframe::egui::{self, Ui};
use mtg_core::{ObjectId, Player, game::*};
use mtg_policy::match_play;
use mtg_runner::session::{Frame, Prompt, Query, Response};
use std::collections::{BTreeMap, BTreeSet};

pub mod board;
mod questions;
use board::{Edit, Group, Offers};

fn count_input<N: egui::emath::Numeric>(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    count: &mut N,
    max: N,
) {
    let label = ui.label(label);
    // The default quarter-unit step rounds away individual arrow presses for integers.
    ui.add(
        egui::DragValue::new(count)
            .range(N::from_f64(0.0)..=max)
            .speed(1.0),
    )
    .labelled_by(label.id);
    // DragValue applies keyboard increments after its range check.
    if *count > max {
        *count = max;
        ui.ctx().request_repaint();
    }
}

fn mana_label(p: &ManaPrompt, mana: Mana) -> String {
    let mut label = if p.amount == 1 {
        format!("Add {mana:?}")
    } else {
        format!("Add {} {mana:?}", p.amount)
    };
    if p.cost == ManaActivationCost::TapSacrifice {
        label.push_str(" (tap and sacrifice)");
    }
    if p.damage_controller > 0 {
        label.push_str(&format!("; deals {} damage to you", p.damage_controller));
    }
    label
}

fn show_mana_cost(ui: &mut Ui, label: &str, cost: &ManaCost) {
    if cost.any_color {
        ui.label("Mana of any color can pay colored symbols.");
    }
    ui.label(format!(
        "{label}: {} generic · W {} U {} B {} R {} G {} C {}",
        cost.generic,
        cost.required[0],
        cost.required[1],
        cost.required[2],
        cost.required[3],
        cost.required[4],
        cost.required[5]
    ));
    for (count, (a, b)) in cost.hybrid.into_iter().zip(HYBRID_COLORS) {
        if count > 0 {
            let colors = ["W", "U", "B", "R", "G"];
            ui.label(format!(
                "{count} × {}/{} (either color per symbol)",
                colors[a], colors[b]
            ));
        }
    }
}

#[derive(Debug, Clone)]
pub enum Intent {
    Query(Query),
    Submit(Response),
}
#[derive(Clone, Copy)]
enum CastForm {
    Pooled,
    Staged,
    DuringResolution(&'static str),
}

impl CastForm {
    fn finish(
        self,
        ui: &mut Ui,
        label: &str,
        cost: Option<ManaCost>,
        action: Option<Action>,
    ) -> Option<Intent> {
        match self {
            Self::Pooled => submit(ui, label, action),
            Self::Staged => {
                let Some(cost) = cost else {
                    return submit(ui, "Continue to payment", None);
                };
                let label = if cost.is_zero() {
                    label
                } else {
                    "Continue to payment"
                };
                announce_payment(ui, label, &cost, action)
            }
            Self::DuringResolution(label) => announce_payment(ui, label, &cost?, action),
        }
    }
}

#[derive(Default)]
pub struct Form {
    board: Offers,
    replacement: Option<ReplacementId>,
    shield_amounts: Vec<u32>,
    card_name: String,
    creature_type: String,
    selected: Vec<ObjectId>,
    convoking: Vec<ObjectId>,
    order: Option<Vec<ObjectId>>,
    target: Option<Target>,
    promise_gift: Option<bool>,
    pay_kicker: Option<bool>,
    mode_targets: Vec<Target>,
    selected_modes: BTreeMap<usize, Vec<Target>>,
    copy_targets: Vec<Option<ObjectId>>,
    modal_copy_targets: Vec<Option<Target>>,
    alternative: Option<ObjectId>,
    sacrifice_lands: Vec<ObjectId>,
    use_alternative: bool,
    additional_payment: Option<AdditionalPayment>,
    life_symbols: [u16; 5],
    life_for: Option<ManaCost>,
    payment: [u16; 6],
    payment_for: Option<ManaCost>,
    repetitions: u16,
    x: u16,
    loyalty_choices: BTreeMap<(ObjectId, usize), (u16, Option<Target>)>,
    mode: Option<usize>,
    graveyard_cast: Option<usize>,
    amounts: BTreeMap<(ObjectId, usize), u32>,
    blocks: BTreeMap<ObjectId, Option<ObjectId>>,
    attack_destinations: BTreeMap<ObjectId, Target>,
    sideboard: Option<match_play::Counts>,
}
fn player(p: Player) -> &'static str {
    if p == Player::One {
        "Player 1"
    } else {
        "Player 2"
    }
}
fn public_and_hand_names(frame: &Frame) -> BTreeMap<ObjectId, String> {
    let mut result = BTreeMap::new();
    if let Some(game) = &frame.game {
        for o in game.state.public_objects.iter().chain(&game.state.own_hand) {
            result.insert(o.id, o.card.clone());
        }
        for s in &game.stack {
            result.entry(s.object).or_insert_with(|| {
                let name = if board::departed(game, &s.kind) {
                    "Ability from an unavailable source".to_owned()
                } else {
                    spell_name(s)
                };
                format!("{name} (#{})", s.object.0)
            });
        }
    }
    result
}

fn names(frame: &Frame, prompt: &Prompt) -> BTreeMap<ObjectId, String> {
    let mut result = public_and_hand_names(frame);
    if let Prompt::Resolution(
        ResolutionPrompt::DiscardHand { cards, .. }
        | ResolutionPrompt::SearchLibrary { cards, .. }
        | ResolutionPrompt::ExilePlayPermission { cards, .. }
        | ResolutionPrompt::SearchNameAndExile { cards, .. }
        | ResolutionPrompt::RevealHandDiscardNonland { cards, .. }
        | ResolutionPrompt::LookAtLibrary { cards, .. }
        | ResolutionPrompt::Surveil { cards, .. }
        | ResolutionPrompt::Scry { cards, .. }
        | ResolutionPrompt::SearchLand { cards, .. }
        | ResolutionPrompt::RevealAndKeep { cards, .. }
        | ResolutionPrompt::OrderTop { cards, .. }
        | ResolutionPrompt::KeepOneAndGraveyard { cards, .. }
        | ResolutionPrompt::Keep { cards, .. },
    ) = prompt
    {
        for o in cards {
            result.insert(o.id, o.card.clone());
        }
    }
    if let Prompt::Triggers(p) = prompt {
        for s in &p.abilities {
            let name = if frame
                .game
                .as_ref()
                .is_some_and(|view| board::departed(view, &s.kind))
            {
                "Ability from an unavailable source".into()
            } else {
                spell_name(s)
            };
            result.insert(s.object, name);
        }
    }
    if let (Prompt::Resolution(ResolutionPrompt::Amass { armies, .. }), Some(game)) =
        (prompt, &frame.game)
    {
        for id in armies {
            if let Some(stats) = game.creatures.iter().find(|c| c.object == *id) {
                let label = format!(
                    "{} — {}/{}, {} damage (#{})",
                    name(&result, *id),
                    stats.power,
                    stats.toughness,
                    stats.damage,
                    id.0
                );
                result.insert(*id, label);
            }
        }
    }
    result
}
fn spell_name(s: &Spell) -> String {
    match &s.kind {
        SpellKind::PlayerTrigger { ability } => format!("{} — triggered ability", ability.name()),
        SpellKind::TriggeredAbility { source_card, .. }
        | SpellKind::TargetedTrigger { source_card, .. }
        | SpellKind::PendingTargetedTrigger { source_card, .. } => {
            format!("{source_card} — ability")
        }
        SpellKind::LinkedGraveyardExile { source_card, .. } => {
            format!("{source_card} — exile cards")
        }
        SpellKind::Ability {
            source_card,
            instructions,
            ..
        } if instructions.as_slice() == [Instruction::Crew] => {
            format!("{source_card} — Crew")
        }
        SpellKind::Ability {
            source_card,
            instructions,
            ..
        } => format!(
            "{source_card} — {}",
            activation_effect_label(instructions)
                .as_deref()
                .unwrap_or("activated ability")
        ),
        SpellKind::TargetedAbility { source_card, .. } => {
            format!("{source_card} — activated ability")
        }
        _ => "Stack object".into(),
    }
}
fn name(names: &BTreeMap<ObjectId, String>, id: ObjectId) -> String {
    names
        .get(&id)
        .cloned()
        .unwrap_or_else(|| "Card or ability".into())
}
fn target_name(names: &BTreeMap<ObjectId, String>, target: Target) -> String {
    match target {
        Target::Player(p) => player(p).into(),
        Target::Object(id) => name(names, id),
    }
}
fn target_label(names: &BTreeMap<ObjectId, String>, target: Target) -> String {
    match target {
        Target::Player(p) => player(p).into(),
        Target::Object(id) => format!("{} (#{})", name(names, id), id.0),
    }
}
fn graveyard_label(names: &BTreeMap<ObjectId, String>, card: ObjectId, owner: Player) -> String {
    format!(
        "{} — {}'s graveyard",
        target_label(names, Target::Object(card)),
        player(owner)
    )
}
fn damage_label(names: &BTreeMap<ObjectId, String>, damage: &DamageEvent) -> String {
    format!(
        "{} (#{}): {} damage to {}",
        name(names, damage.source),
        damage.source.0,
        damage.amount,
        target_name(names, damage.target),
    )
}
fn target(
    ui: &mut Ui,
    board: &mut Offers,
    chosen: &mut Option<Target>,
    targets: &[Target],
    names: &BTreeMap<ObjectId, String>,
) {
    target_buttons(ui, chosen, targets, names);
    board.targets(targets, *chosen);
}

fn target_buttons(
    ui: &mut Ui,
    chosen: &mut Option<Target>,
    targets: &[Target],
    names: &BTreeMap<ObjectId, String>,
) {
    ui.label("Choose a target");
    for (i, t) in targets.iter().enumerate() {
        ui.push_id(i, |ui| {
            ui.radio_value(chosen, Some(*t), target_name(names, *t));
        });
    }
}
fn select_mode_targets(
    ui: &mut Ui,
    board: &mut Offers,
    mode: Option<usize>,
    selected: &mut Vec<Target>,
    candidates: &[Target],
    count: TargetCount,
    names: &BTreeMap<ObjectId, String>,
) {
    selected.retain(|target| candidates.contains(target));
    match count.maximum {
        0 => return,
        1 => ui.label("Choose a target"),
        maximum => ui.label(format!("Choose {}–{maximum} targets", count.minimum)),
    };
    for (index, &target) in candidates.iter().enumerate() {
        let mut checked = selected.contains(&target);
        let enabled = checked || selected.len() < count.maximum;
        let choice = ui.push_id(index, |ui| {
            ui.add_enabled(
                enabled,
                egui::Checkbox::new(&mut checked, target_label(names, target)),
            )
        });
        if choice.inner.changed() {
            if checked {
                selected.push(target);
            } else {
                selected.retain(|&t| t != target);
            }
        }
    }
    for &t in candidates {
        let checked = selected.contains(&t);
        if checked || selected.len() < count.maximum {
            let action = if checked {
                "Remove target"
            } else {
                "Choose target"
            };
            let label =
                mode.map_or_else(|| action.into(), |i| format!("{action} for mode {}", i + 1));
            board.add(t, label, Edit::Mode(mode));
        }
    }
    for &t in selected.iter() {
        board.link(
            t,
            mode.map_or_else(|| "Target".into(), |i| format!("Mode {}", i + 1)),
        );
    }
    ui.small(format!(
        "Targets selected · {} / {}",
        selected.len(),
        count.maximum
    ));
    questions::remaining(ui, selected.len(), count.minimum);
}

fn select(
    ui: &mut Ui,
    selected: &mut Vec<ObjectId>,
    candidates: &[ObjectId],
    names: &BTreeMap<ObjectId, String>,
) {
    select_up_to(ui, selected, candidates, names, usize::MAX);
}

fn select_up_to(
    ui: &mut Ui,
    selected: &mut Vec<ObjectId>,
    candidates: &[ObjectId],
    names: &BTreeMap<ObjectId, String>,
    limit: usize,
) {
    for id in candidates {
        let mut checked = selected.contains(id);
        if ui
            .push_id(id.0, |ui| {
                ui.add_enabled(
                    checked || selected.len() < limit,
                    egui::Checkbox::new(&mut checked, name(names, *id)),
                )
            })
            .inner
            .changed()
        {
            if checked {
                selected.push(*id);
            } else {
                selected.retain(|x| x != id);
            }
        }
    }
}
fn reorder(ui: &mut Ui, order: &mut [ObjectId], names: &BTreeMap<ObjectId, String>) {
    let mut movement = None;
    for (i, id) in order.iter().enumerate() {
        ui.push_id(("order", id.0), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{}. {}", i + 1, name(names, *id)));
                if ui.add_enabled(i > 0, egui::Button::new("Up")).clicked() {
                    movement = Some((i, i - 1));
                }
                if ui
                    .add_enabled(i + 1 < order.len(), egui::Button::new("Down"))
                    .clicked()
                {
                    movement = Some((i, i + 1));
                }
            })
        });
    }
    if let Some((a, b)) = movement {
        order.swap(a, b);
    }
}
fn submit(ui: &mut Ui, label: &str, action: Option<Action>) -> Option<Intent> {
    if ui
        .add_enabled(action.is_some(), egui::Button::new(label))
        .clicked()
    {
        action.map(|a| Intent::Submit(Response::Game(a)))
    } else {
        None
    }
}
fn announce_payment(
    ui: &mut Ui,
    label: &str,
    cost: &ManaCost,
    action: Option<Action>,
) -> Option<Intent> {
    if cost.is_zero() {
        return submit(ui, label, action);
    }
    if ui
        .add_enabled(action.is_some(), egui::Button::new(label))
        .clicked()
    {
        return Some(Intent::Query(Query::ManaPayment {
            action: Box::new(action?),
            abilities: vec![],
        }));
    }
    None
}

impl Form {
    fn untargeted_announcement(
        &mut self,
        ui: &mut Ui,
        prompt: &CostPrompt,
    ) -> Option<(ManaCost, Action)> {
        let spell = prompt.spell;
        let payment = [0; 6];
        let Some(variable) = prompt.x else {
            return Some((prompt.cost.clone(), Action::CastSpell { spell, payment }));
        };
        let label = if variable.pay_life {
            "Choose X life to pay"
        } else {
            "Choose X"
        };
        count_input(ui, label, &mut self.x, variable.maximum);
        let total = variable.total(&prompt.cost, self.x).ok()?;
        Some((
            total,
            Action::CastSpellWithX {
                spell,
                x: self.x,
                payment,
            },
        ))
    }

    fn tiered_announcement<'a>(
        &mut self,
        ui: &mut Ui,
        prompt: &'a TieredCastPrompt,
    ) -> Option<(&'a ManaCost, Action)> {
        for option in &prompt.modes {
            let mode = &option.mode;
            let mut label = format!("{} · {{{}}} additional", mode.name, mode.additional_generic);
            if let [Instruction::DamageEachCreature { amount }] = mode.instructions.as_slice() {
                label.push_str(&format!(" · {amount} damage to each creature"));
            }
            ui.radio_value(&mut self.mode, Some(option.index), label);
        }
        let selected = self.mode?;
        let option = prompt.modes.iter().find(|mode| mode.index == selected)?;
        Some((
            &option.cost,
            Action::CastTiered {
                spell: prompt.spell,
                mode: selected,
                payment: [0; 6],
            },
        ))
    }

    fn split_selection<'a>(
        &mut self,
        ui: &mut Ui,
        prompt: &'a SplitCastPrompt,
    ) -> Option<&'a SplitCastOption> {
        for (index, half) in prompt.halves.iter().enumerate() {
            let mut label = half.name.clone();
            if let [Instruction::DamageEachCreatureByFlying { amount, flying }] =
                half.instructions.as_slice()
            {
                let qualifier = if *flying { "with" } else { "without" };
                label.push_str(&format!(
                    " · {amount} damage to each creature {qualifier} flying"
                ));
            }
            ui.radio_value(&mut self.mode, Some(index), label);
        }
        prompt.halves.get(self.mode?)
    }

    fn mana(&mut self, ui: &mut Ui, cost: &ManaCost, available: [u16; 6]) -> Option<[u16; 6]> {
        let cost = cost.mana_payment_cost([0; 5]).ok()?;
        let cost = &cost;
        if self.payment_for.as_ref() != Some(cost) {
            self.payment = cost.required;
            let mut left = cost.generic;
            for (spent, available) in self.payment.iter_mut().zip(available) {
                let n = left.min(available.saturating_sub(*spent));
                *spent += n;
                left -= n;
            }
            if cost.has_hybrid() {
                self.payment = cost.mana_payment(available).unwrap_or([0; 6]);
            }
            self.payment_for = Some(cost.clone());
        }
        show_mana_cost(ui, "Cost", cost);
        ui.label("Choose mana to spend from your pool");
        for (i, label) in ["White", "Blue", "Black", "Red", "Green", "Colorless"]
            .iter()
            .enumerate()
        {
            ui.horizontal_wrapped(|ui| {
                count_input(
                    ui,
                    format!("{label} ({} available)", available[i]),
                    &mut self.payment[i],
                    available[i],
                );
            });
        }
        let required = u32::from(cost.generic)
            + cost
                .required
                .iter()
                .chain(&cost.hybrid)
                .copied()
                .map(u32::from)
                .sum::<u32>();
        let allocated = self.payment.into_iter().map(u32::from).sum::<u32>();
        let valid = cost.validate_mana_payment(self.payment, available).is_ok();
        ui.label(format!("Required {required} · Allocated {allocated}"));
        if allocated < required {
            ui.label(format!("{} mana outstanding", required - allocated));
        } else if allocated > required {
            ui.label(format!("Remove {} excess mana", allocated - required));
        } else if !valid {
            ui.label("Use the required colors from the eligible pool.");
        }
        valid.then_some(self.payment)
    }

    fn discard_or_life(
        &mut self,
        ui: &mut Ui,
        prompt: &DiscardOrLifePrompt,
        names: &BTreeMap<ObjectId, String>,
    ) -> Option<AdditionalPayment> {
        ui.label("Choose an additional cost");
        for &card in &prompt.discard_candidates {
            ui.push_id(card.0, |ui| {
                ui.radio_value(
                    &mut self.additional_payment,
                    Some(AdditionalPayment::Discard { card }),
                    format!("Discard {}", name(names, card)),
                );
            });
        }
        if let Some(life) = prompt.life {
            ui.radio_value(
                &mut self.additional_payment,
                Some(AdditionalPayment::PayLife),
                format!("Pay {life} life"),
            );
        }
        self.additional_payment.filter(|choice| match choice {
            AdditionalPayment::Discard { card } => prompt.discard_candidates.contains(card),
            AdditionalPayment::PayLife => prompt.life.is_some(),
        })
    }

    fn payment(
        &mut self,
        ui: &mut Ui,
        cost: &ManaCost,
        available: [u16; 6],
        mana_payable: Option<bool>,
        alternative_and_mana: (
            Option<&AlternativePrompt>,
            &ManaCost,
            Option<&PhyrexianPrompt>,
        ),
        names: &BTreeMap<ObjectId, String>,
    ) -> Option<CastPayment> {
        // Without a pool constraint this form collects an announcement for staged funding.
        let announce = mana_payable.is_none();
        let mana_payable = mana_payable.unwrap_or(true)
            && !alternative_and_mana
                .0
                .is_some_and(AlternativePrompt::required);
        let mana = |form: &mut Self, ui: &mut Ui, cost: &ManaCost| {
            announce
                .then_some([0; 6])
                .or_else(|| form.mana(ui, cost, available))
        };
        let (alternative, additional, phyrexian) = alternative_and_mana;
        if !mana_payable && phyrexian.is_none() && alternative.is_some() {
            self.use_alternative = true;
        }
        if alternative.is_some() && (mana_payable || phyrexian.is_some()) {
            ui.checkbox(&mut self.use_alternative, "Use alternative cost");
        }
        if self.use_alternative {
            let alternative = alternative?;
            let mut select = |ui: &mut Ui, candidates: &[ObjectId]| {
                for id in candidates {
                    let kind = match alternative {
                        AlternativePrompt::Sneak { .. } | AlternativePrompt::ReturnLand { .. } => {
                            "Return for this cost"
                        }
                        AlternativePrompt::ExileCard { .. } => "Exile for this cost",
                        _ => "Sacrifice for this cost",
                    };
                    self.board
                        .add(Target::Object(*id), kind, Edit::Alternative(*id));
                    ui.push_id(id.0, |ui| {
                        let card = name(names, *id);
                        let label = if matches!(alternative, AlternativePrompt::Sneak { .. }) {
                            format!("Return {card}")
                        } else {
                            card
                        };
                        ui.radio_value(&mut self.alternative, Some(*id), label)
                    });
                }
                let id = self.alternative.filter(|id| candidates.contains(id))?;
                self.board.link(Target::Object(id), "Alternative cost");
                Some(id)
            };
            let alternative = match alternative {
                AlternativePrompt::ExileCard { life, candidates } => {
                    if *life == 0 {
                        ui.label("Exile a card from your hand");
                    } else {
                        ui.label(format!("Pay {life} life and exile a card from your hand"));
                    }
                    AlternativePayment::ExileCard {
                        card: select(ui, candidates)?,
                    }
                }
                AlternativePrompt::ReturnLand { candidates } => {
                    ui.label("Return a land you control to its owner's hand");
                    AlternativePayment::ReturnLand {
                        land: select(ui, candidates)?,
                    }
                }
                AlternativePrompt::Sneak { candidates, .. } => {
                    ui.label("Sneak — Choose an unblocked attacker to return");
                    AlternativePayment::Sneak {
                        attacker: select(ui, candidates)?,
                    }
                }
                AlternativePrompt::WithoutManaCost => {
                    ui.label("Cast without paying the mana cost");
                    AlternativePayment::WithoutManaCost
                }
                AlternativePrompt::PayLife { life } => {
                    ui.label(format!("Pay {life} life"));
                    AlternativePayment::PayLife
                }
                AlternativePrompt::OpponentGainsLife { life } => {
                    ui.label(format!("Have your opponent gain {life} life"));
                    AlternativePayment::OpponentGainsLife
                }
                AlternativePrompt::SacrificeNontokenCreature { color, candidates } => {
                    let color = format!("{color:?}").to_ascii_lowercase();
                    ui.label(format!("Sacrifice a nontoken {color} creature you control"));
                    AlternativePayment::SacrificeCreature {
                        creature: select(ui, candidates)?,
                    }
                }
                AlternativePrompt::SacrificeLands {
                    land_type,
                    count,
                    candidates,
                } => {
                    ui.label(format!(
                        "Choose {count} lands with the {land_type:?} subtype to sacrifice"
                    ));
                    self.sacrifice_lands
                        .retain(|land| candidates.contains(land));
                    select_up_to(ui, &mut self.sacrifice_lands, candidates, names, *count);
                    for &id in candidates {
                        let checked = self.sacrifice_lands.contains(&id);
                        if checked || self.sacrifice_lands.len() < *count {
                            self.board
                                .toggle(id, Group::Lands, checked, "Sacrifice for this cost");
                        }
                    }
                    if self.sacrifice_lands.len() != *count {
                        return None;
                    }
                    AlternativePayment::SacrificeLands {
                        lands: self.sacrifice_lands.clone(),
                    }
                }
                AlternativePrompt::FlashbackSacrificeLand {
                    land_type,
                    candidates,
                    ..
                } => {
                    ui.label(format!("Flashback — Sacrifice a {land_type:?} you control"));
                    AlternativePayment::FlashbackSacrificeLand {
                        land: select(ui, candidates)?,
                    }
                }
                AlternativePrompt::FlashbackSacrificeCreature { candidates, .. } => {
                    ui.label("Flashback — Sacrifice a creature you control");
                    AlternativePayment::FlashbackSacrificeCreature {
                        creature: select(ui, candidates)?,
                    }
                }
            };
            if additional.is_zero() {
                Some(CastPayment::Alternative(alternative))
            } else {
                ui.label(if matches!(alternative, AlternativePayment::Sneak { .. }) {
                    "Mana for Sneak"
                } else {
                    "Additional mana required"
                });
                mana(self, ui, additional).map(|payment| CastPayment::AlternativeAndMana {
                    alternative,
                    payment,
                })
            }
        } else if let Some(phyrexian) = phyrexian {
            if self.life_for.as_ref() != Some(cost) {
                self.life_symbols = if announce {
                    [0; 5]
                } else {
                    cost.minimum_life_payment(
                        available,
                        (phyrexian.maximum_life_symbols * 2) as i32,
                    )?
                    .life_symbols
                };
                self.life_for = Some(cost.clone());
            }
            ui.label("Phyrexian symbols: choose which to pay with two life each");
            for (i, color) in ["White", "Blue", "Black", "Red", "Green"]
                .iter()
                .enumerate()
            {
                if cost.phyrexian[i] > 0 {
                    ui.horizontal_wrapped(|ui| {
                        count_input(
                            ui,
                            format!("{color}: {} symbols", cost.phyrexian[i]),
                            &mut self.life_symbols[i],
                            cost.phyrexian[i],
                        );
                    });
                }
            }
            let count: u32 = self.life_symbols.into_iter().map(u32::from).sum();
            ui.label(format!("Pay {} life", count * 2));
            let adjusted = cost.mana_payment_cost(self.life_symbols).ok()?;
            let mana = mana(self, ui, &adjusted)?;
            (count <= phyrexian.maximum_life_symbols).then_some(CastPayment::Phyrexian {
                life_symbols: self.life_symbols,
                payment: mana,
            })
        } else {
            mana(self, ui, cost)
                .filter(|_| mana_payable)
                .map(CastPayment::Mana)
        }
    }
    pub fn show_payment(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        prompt: &ManaPaymentPrompt,
        announcement: &Action,
        staged: &[ManaUse],
    ) -> Option<Intent> {
        self.board = Offers::default();
        let names = public_and_hand_names(frame);
        let displayed = match announcement {
            Action::Resolve {
                choice: ResolutionChoice::CastFromGraveyard { cast: Some(cast) },
            } => cast.as_ref(),
            Action::Resolve {
                choice: ResolutionChoice::CastCardCopy { cast: Some(cast) },
            } if matches!(
                cast.as_ref(),
                Action::CastKicked { .. }
                    | Action::CastPaid {
                        payment: CastPayment::ManaAndAdditional { .. },
                        ..
                    }
            ) =>
            {
                cast.as_ref()
            }
            _ => announcement,
        };
        let heading = match displayed {
            Action::CastSplit { half, .. } => format!("Fund the cast of {half}"),
            Action::CastKicked { spell, .. } => {
                self.board.source = Some(*spell);
                format!("Fund the kicked cast of {}", name(&names, *spell))
            }
            Action::CastCreatureWithEscape { spell, .. } => {
                self.board.source = Some(*spell);
                format!("Pay the escape cost for {}", name(&names, *spell))
            }
            Action::CastCreature { spell, .. }
            | Action::CastCreatureWithDelve { spell, .. }
            | Action::CastCreatureWithConvoke { spell, .. }
            | Action::CastSpell { spell, .. }
            | Action::CastSpellPaid { spell, .. }
            | Action::CastSpellWithX { spell, .. }
            | Action::Cast { spell, .. }
            | Action::CastPaid { spell, .. }
            | Action::CastWithGift { spell, .. }
            | Action::CastAlternative { spell, .. }
            | Action::CastMode { spell, .. }
            | Action::CastModeWithTargets { spell, .. }
            | Action::CastModes { spell, .. }
            | Action::CastTiered { spell, .. }
            | Action::CastReplicate { spell, .. }
            | Action::CastDividedDamage { spell, .. } => {
                self.board.source = Some(*spell);
                let title = prompt
                    .adventure
                    .clone()
                    .unwrap_or_else(|| name(&names, *spell));
                format!("Fund the cast of {title}")
            }
            Action::Equip { source, target, .. } => {
                self.board.source = Some(*source);
                self.board.link(Target::Object(*target), "Target");
                format!("Fund Equip targeting {}", name(&names, *target))
            }
            Action::Fortify { source, target, .. } => {
                self.board.source = Some(*source);
                self.board.link(Target::Object(*target), "Target");
                format!("Fund Fortify targeting {}", name(&names, *target))
            }
            Action::GainClassLevel { source, .. } => {
                format!("Fund the next level of {}", name(&names, *source))
            }
            Action::ActivateSacrifice { sacrifice, .. }
            | Action::ActivateSacrificeOption { sacrifice, .. } => {
                format!("Fund the ability sacrificing {}", name(&names, *sacrifice))
            }
            Action::ActivateTapAbility { source, .. }
            | Action::ActivateArtifactReturn { source, .. } => {
                format!("Fund the ability of {}", name(&names, *source))
            }
            Action::ActivateChannel { source, .. } => {
                self.board.source = Some(*source);
                format!("Fund Channel for {}", name(&names, *source))
            }
            Action::ActivateNinjutsu {
                source, attacker, ..
            } => {
                self.board.source = Some(*source);
                self.board.link(Target::Object(*attacker), "Return to hand");
                format!("Fund Ninjutsu for {}", name(&names, *source))
            }
            Action::ResolveSiege { .. } => "Fund the transformed cast".into(),
            Action::Resolve {
                choice: ResolutionChoice::CastCardCopy { .. },
            } => "Fund the card copy cast".into(),
            _ => "Fund payment".into(),
        };
        ui.heading(heading);
        ui.small("Preview only. Confirm payment to commit the action and its mana abilities.");
        if let Some(v) = &frame.game {
            let restricted = v.noncreature_spell_mana[prompt.actor.index()];
            if restricted != [0; 6] {
                ui.label(format!(
                    "Noncreature spells only · W {} U {} B {} R {} G {} C {}",
                    restricted[0],
                    restricted[1],
                    restricted[2],
                    restricted[3],
                    restricted[4],
                    restricted[5]
                ));
                ui.small("Only mana eligible for this action appears in the allocation below.");
            }
        }
        match displayed {
            Action::Cast { target, .. }
            | Action::CastPaid { target, .. }
            | Action::CastWithGift { target, .. }
            | Action::CastKicked { target, .. }
            | Action::CastAlternative { target, .. }
            | Action::CastMode { target, .. }
            | Action::CastReplicate { target, .. }
            | Action::ActivateChannel {
                target: Some(target),
                ..
            } => {
                self.board.link(*target, "Target");
                ui.label(format!("Target: {}", target_name(&names, *target)));
            }
            Action::CastDividedDamage { assignments, .. } => {
                for a in assignments {
                    self.board
                        .link(Target::Object(a.target), format!("{} damage", a.amount));
                    ui.label(format!("{} damage to {}", a.amount, name(&names, a.target)));
                }
            }
            Action::CastModeWithTargets { targets, .. } => {
                for &target in targets {
                    self.board.link(target, "Target");
                    ui.label(format!("Target: {}", target_label(&names, target)));
                }
            }
            Action::CastModes { modes, .. } => {
                for mode in modes {
                    ui.label(format!("Mode {}", mode.index + 1));
                    for &target in &mode.targets {
                        self.board.link(target, "Target");
                        ui.label(format!("Target: {}", target_label(&names, target)));
                    }
                }
            }
            Action::ActivateNinjutsu { attacker, .. } => {
                ui.label(format!(
                    "Return {} to its owner's hand",
                    name(&names, *attacker)
                ));
            }
            _ => {}
        }
        if let Action::CastWithGift { recipient, .. } = displayed {
            ui.label(format!("Gift promised to {}", player(*recipient)));
        }
        match displayed {
            Action::CastSpellWithX { x, .. } if prompt.life.is_none() => {
                ui.label(format!("X = {x}"));
            }
            Action::CastMode { mode, .. }
            | Action::CastModeWithTargets { mode, .. }
            | Action::CastTiered { mode, .. } => {
                ui.label(format!("Mode {}", mode + 1));
            }
            Action::CastReplicate { times, .. } => {
                ui.label(format!("Replicate {times} times"));
            }
            Action::CastPaid {
                payment:
                    CastPayment::ManaAndAdditional {
                        additional: AdditionalPayment::Discard { card },
                        ..
                    },
                ..
            } => {
                ui.label(format!("Additional cost: discard {}", name(&names, *card)));
            }
            Action::CastAlternative { alternative, .. }
            | Action::CastPaid {
                payment:
                    CastPayment::Alternative(alternative)
                    | CastPayment::AlternativeAndMana { alternative, .. },
                ..
            }
            | Action::CastSpellPaid {
                payment:
                    CastPayment::Alternative(alternative)
                    | CastPayment::AlternativeAndMana { alternative, .. },
                ..
            }
            | Action::CastDividedDamage {
                payment:
                    CastPayment::Alternative(alternative)
                    | CastPayment::AlternativeAndMana { alternative, .. },
                ..
            } => match alternative {
                AlternativePayment::ExileCard { card } => {
                    ui.label(format!("Alternative cost: exile {}", name(&names, *card)));
                }
                AlternativePayment::ReturnLand { land } => {
                    ui.label(format!("Alternative cost: return {}", name(&names, *land)));
                }
                AlternativePayment::Sneak { attacker } => {
                    ui.label(format!("Sneak cost: return {}", name(&names, *attacker)));
                }
                AlternativePayment::WithoutManaCost => {
                    ui.label("Alternative cost: cast without paying the mana cost");
                }
                AlternativePayment::PayLife => {
                    ui.label("Alternative cost: pay life");
                }
                AlternativePayment::OpponentGainsLife => {
                    ui.label("Alternative cost: your opponent gains life");
                }
                AlternativePayment::SacrificeCreature { creature } => {
                    ui.label(format!(
                        "Sacrifice {} for the alternative cost",
                        name(&names, *creature)
                    ));
                }
                AlternativePayment::SacrificeLands { lands } => {
                    let names = lands.iter().map(|id| name(&names, *id)).collect::<Vec<_>>();
                    ui.label(format!(
                        "Sacrifice {} for the alternative cost",
                        names.join(", ")
                    ));
                }
                AlternativePayment::FlashbackSacrificeLand { land } => {
                    ui.label(format!("Flashback cost: sacrifice {}", name(&names, *land)));
                }
                AlternativePayment::FlashbackSacrificeCreature { creature } => {
                    ui.label(format!(
                        "Flashback cost: sacrifice {}",
                        name(&names, *creature)
                    ));
                }
            },
            Action::CastPaid {
                payment: CastPayment::Phyrexian { life_symbols, .. },
                ..
            }
            | Action::CastSpellPaid {
                payment: CastPayment::Phyrexian { life_symbols, .. },
                ..
            }
            | Action::CastWithGift {
                payment: CastPayment::Phyrexian { life_symbols, .. },
                ..
            }
            | Action::CastDividedDamage {
                payment: CastPayment::Phyrexian { life_symbols, .. },
                ..
            } => {
                let life = life_symbols.iter().copied().map(u32::from).sum::<u32>() * 2;
                ui.label(format!("Pay {life} life for Phyrexian symbols"));
            }
            _ => {}
        }
        if let Some(life) = prompt.life {
            if matches!(
                displayed,
                Action::CastPaid {
                    payment: CastPayment::ManaAndAdditional { .. },
                    ..
                }
            ) {
                ui.label(format!("Additional cost: pay {life} life"));
            } else {
                ui.label(format!("Pay {life} life (X = {life})"));
            }
        }
        let query = |abilities| {
            Intent::Query(Query::ManaPayment {
                action: Box::new(announcement.clone()),
                abilities,
            })
        };
        if let Some(delve) = &prompt.delve {
            self.selected
                .retain(|id| delve.candidates.iter().any(|c| c.object == *id));
        } else if prompt.convoke.is_some() {
            self.selected.clear();
        }
        if prompt.convoke.is_some() {
            ui.label("Mana cannot be spent on this spell.");
        }
        for choice in staged {
            ui.label(format!(
                "{} (#{}): {:?} staged",
                name(&names, choice.source),
                choice.source.0,
                choice.mana
            ));
        }
        if !staged.is_empty() && ui.button("Undo last mana ability").clicked() {
            let mut abilities = staged.to_vec();
            abilities.pop();
            return Some(query(abilities));
        }
        for source in &prompt.mana_sources {
            for &mana in &source.choices {
                let mut abilities = staged.to_vec();
                abilities.push(ManaUse {
                    source: source.source,
                    mana,
                });
                let label = format!(
                    "{} (#{}): {}",
                    name(&names, source.source),
                    source.source.0,
                    mana_label(source, mana)
                );
                if let Some(intent) = self
                    .board
                    .action(ui, source.source, label, query(abilities))
                {
                    return Some(intent);
                }
            }
        }
        let mut announced = announcement.clone();
        let mut cost = prompt.cost.clone();
        if let Some(delve) = &prompt.delve {
            if !delve.candidates.is_empty() {
                ui.label(format!(
                    "Delve: exile up to {} cards from your graveyard",
                    cost.generic
                ));
            }
            for candidate in &delve.candidates {
                let id = candidate.object;
                let mut checked = self.selected.contains(&id);
                let enabled = checked || self.selected.len() < usize::from(cost.generic);
                if enabled {
                    self.board
                        .toggle(id, Group::Selected, checked, "Exile for delve");
                }
                let kind = if candidate.instant_or_sorcery {
                    " · instant or sorcery"
                } else {
                    ""
                };
                let label = format!("{} (#{}){kind}", candidate.card, id.0);
                if ui
                    .push_id(("delve", id.0), |ui| {
                        ui.add_enabled(enabled, egui::Checkbox::new(&mut checked, label))
                    })
                    .inner
                    .changed()
                {
                    if checked {
                        self.selected.push(id);
                    } else {
                        self.selected.retain(|&card| card != id);
                    }
                }
            }
            cost = delve.remaining_cost(&cost, &self.selected).ok()?;
            if prompt.convoke.is_none() {
                announced = announced.with_delve_exiles(self.selected.clone())?;
            }
        }
        if let Some(convoke) = &prompt.convoke {
            self.convoking
                .retain(|id| convoke.candidates.iter().any(|c| c.creature == *id));
            show_mana_cost(ui, "Convoke payment remaining after delve", &cost);
            for candidate in &convoke.candidates {
                let id = candidate.creature;
                let mut checked = self.convoking.contains(&id);
                self.board
                    .toggle(id, Group::Convoke, checked, "Tap for convoke");
                let colors = if candidate.colors.is_empty() {
                    "colorless".into()
                } else {
                    candidate
                        .colors
                        .iter()
                        .map(|color| format!("{color:?}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                if ui
                    .push_id(("convoke", id.0), |ui| {
                        ui.checkbox(
                            &mut checked,
                            format!("Tap {} (#{}) · {colors}", candidate.card, id.0),
                        )
                    })
                    .inner
                    .changed()
                {
                    if checked {
                        self.convoking.push(id);
                    } else {
                        self.convoking.retain(|&creature| creature != id);
                    }
                }
            }
            let action = convoke
                .validate(&cost, &self.convoking)
                .ok()
                .and_then(|()| {
                    announced.with_convoke_payment(self.convoking.clone(), self.selected.clone())
                })
                .map(|action| Action::PayWithManaAbilities {
                    action: Box::new(action),
                    abilities: staged.to_vec(),
                });
            return submit(ui, "Confirm payment", action);
        }
        if let Some(escape) = &prompt.escape {
            self.selected
                .retain(|id| escape.candidates.iter().any(|card| card.object == *id));
            ui.label(format!(
                "Exile cards with at least {} different card types among them",
                escape.minimum_card_types
            ));
            for card in &escape.candidates {
                let id = card.object;
                let types = card
                    .types
                    .iter()
                    .map(|kind| format!("{kind:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let label = format!("{} (#{}) · {types}", card.card, id.0);
                let mut checked = self.selected.contains(&id);
                self.board
                    .toggle(id, Group::Selected, checked, "Exile for escape");
                if ui
                    .push_id(("escape", id.0), |ui| ui.checkbox(&mut checked, label))
                    .inner
                    .changed()
                {
                    if checked {
                        self.selected.push(id);
                    } else {
                        self.selected.retain(|&candidate| candidate != id);
                    }
                }
            }
            let count = escape.selected_types(&self.selected).ok()?.len();
            ui.label(format!("{count} different card types selected"));
            if count < escape.minimum_card_types {
                return submit(ui, "Confirm payment", None);
            }
            announced = announced.with_escape_exiles(self.selected.clone())?;
        }
        let action = self
            .mana(ui, &cost, prompt.available)
            .and_then(|allocation| announced.with_mana_allocation(allocation))
            .map(|action| Action::PayWithManaAbilities {
                action: Box::new(action),
                abilities: staged.to_vec(),
            });
        submit(ui, "Confirm payment", action)
    }

    /// Keep chosen payment objects while reprojecting staged mana sources.
    pub fn reset_payment(&mut self) {
        let selected = std::mem::take(&mut self.selected);
        let convoking = std::mem::take(&mut self.convoking);
        *self = Self {
            selected,
            convoking,
            ..Self::default()
        };
    }

    pub fn show(&mut self, ui: &mut Ui, frame: &Frame, prompt: &Prompt) -> Option<Intent> {
        self.show_with_cast_funding(ui, frame, prompt, CastForm::Pooled, None)
    }

    pub fn show_staged(&mut self, ui: &mut Ui, frame: &Frame, prompt: &Prompt) -> Option<Intent> {
        self.show_with_cast_funding(ui, frame, prompt, CastForm::Staged, None)
    }

    /// Render a staged prompt with labels from the session's card catalogue.
    pub fn show_live(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        prompt: &Prompt,
        definitions: &Definitions,
    ) -> Option<Intent> {
        self.show_with_cast_funding(ui, frame, prompt, CastForm::Staged, Some(definitions))
    }

    fn damage_allocations(
        &mut self,
        ui: &mut Ui,
        names: &BTreeMap<ObjectId, String>,
        candidates: impl Iterator<Item = ObjectId>,
        total: u16,
    ) -> Vec<DamageAllocation> {
        let mut assignments = vec![];
        for id in candidates {
            let n = self.amounts.entry((id, 0)).or_default();
            ui.horizontal_wrapped(|ui| {
                count_input(ui, name(names, id), n, u32::from(total));
            });
            if *n < u32::from(total) {
                self.board.add(
                    Target::Object(id),
                    "Assign one more damage",
                    Edit::Damage(id, *n + 1),
                );
            }
            if *n > 0 {
                self.board.link(Target::Object(id), format!("{n} damage"));
                self.board.add(
                    Target::Object(id),
                    "Remove one damage",
                    Edit::Damage(id, *n - 1),
                );
                assignments.push(DamageAllocation {
                    target: id,
                    amount: *n as u16,
                });
            }
        }
        let assigned = assignments.iter().map(|a| u32::from(a.amount)).sum::<u32>();
        ui.label(format!("Assigned {assigned} / {total} damage"));
        assignments
    }

    fn show_with_cast_funding(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        prompt: &Prompt,
        cast_form: CastForm,
        definitions: Option<&Definitions>,
    ) -> Option<Intent> {
        self.board = Offers::for_prompt(prompt);
        let names = names(frame, prompt);
        match prompt {
            Prompt::Match(match_play::Prompt::ChooseStarter { actor }) => {
                questions::starter(ui, *actor)
            }
            Prompt::Match(match_play::Prompt::Sideboard { .. }) => {
                ui.heading("Sideboard");
                let main = self
                    .sideboard
                    .get_or_insert_with(|| frame.match_view.own_main.clone());
                let mut pool = frame.match_view.registered_main.clone();
                for (name, count) in &frame.match_view.registered_sideboard {
                    *pool.entry(name.clone()).or_default() += count;
                }
                let total: u32 = pool.values().sum();
                ui.label("Choose the number of each card in your main deck.");
                for (card, available) in pool {
                    ui.horizontal_wrapped(|ui| {
                        let count = main.entry(card.clone()).or_default();
                        count_input(ui, card, count, available);
                    });
                }
                let main_size: u32 = main.values().sum();
                ui.label(format!(
                    "Main: {main_size} · Sideboard: {}",
                    total - main_size
                ));
                if ui
                    .add_enabled(
                        main_size >= 60 && total - main_size <= 15,
                        egui::Button::new("Submit sideboard"),
                    )
                    .clicked()
                {
                    return Some(Intent::Submit(Response::Match(
                        match_play::Action::Sideboard {
                            main: main
                                .iter()
                                .filter(|(_, n)| **n > 0)
                                .map(|(n, c)| (n.clone(), *c))
                                .collect(),
                        },
                    )));
                }
                None
            }
            Prompt::Opening(p) => self.opening(ui, p, &names),
            Prompt::Priority(p) => {
                for action in &p.loyalty_actions {
                    let Action::ActivateLoyalty {
                        source,
                        ability,
                        target: chosen,
                    } = action
                    else {
                        continue;
                    };
                    let card = name(&names, *source);
                    let description = definitions
                        .and_then(|defs| defs.loyalty_abilities(&card).get(*ability))
                        .and_then(|ability| {
                            let text = if let Some(Effect::TapCreatureAndStun { counters }) =
                                ability.effect
                            {
                                format!(
                                    "Tap target creature and put {counters} stun counters on it"
                                )
                            } else {
                                activation_effect_label(&ability.instructions)?
                            };
                            let cost = match ability.delta {
                                0 => "0".into(),
                                n => format!("{n:+}"),
                            };
                            Some(format!("{card} ({cost}) · {text}"))
                        })
                        .unwrap_or_else(|| format!("Activate {card} ability {}", ability + 1));
                    let description = chosen.map_or(description.clone(), |target| {
                        format!("{description} targeting {}", target_name(&names, target))
                    });
                    if let Some(intent) = self.board.action(
                        ui,
                        *source,
                        description,
                        Intent::Submit(Response::Game(action.clone())),
                    ) {
                        return Some(intent);
                    }
                }
                for option in &p.variable_loyalty {
                    let key = (option.source, option.ability);
                    let (x, chosen) = self.loyalty_choices.entry(key).or_default();
                    let intent = ui
                        .push_id((option.source.0, option.ability), |ui| {
                            ui.label(format!(
                                "{} ability {} (−X)",
                                name(&names, option.source),
                                option.ability + 1
                            ));
                            *x = (*x).min(option.maximum_x);
                            count_input(ui, "Choose X", x, option.maximum_x);
                            target_buttons(ui, chosen, &option.targets, &names);
                            let label = format!(
                                "{} ability {}",
                                name(&names, option.source),
                                option.ability + 1
                            );
                            for &candidate in &option.targets {
                                self.board.add(
                                    candidate,
                                    format!("Target for {label}"),
                                    Edit::Loyalty(option.source, option.ability),
                                );
                            }
                            if let Some(to) = chosen.filter(|t| option.targets.contains(t)) {
                                self.board.links.push(board::Link {
                                    from: Target::Object(option.source),
                                    to,
                                    label,
                                });
                            }
                            submit(
                                ui,
                                "Activate loyalty ability",
                                chosen.filter(|t| option.targets.contains(t)).map(|target| {
                                    Action::ActivateLoyaltyWithX {
                                        source: option.source,
                                        ability: option.ability,
                                        target,
                                        x: *x,
                                    }
                                }),
                            )
                        })
                        .inner;
                    if intent.is_some() {
                        return intent;
                    }
                }
                ui.heading("Your priority");
                if let Some(intent) = submit(ui, "Pass priority", Some(Action::Pass)) {
                    return Some(intent);
                }
                ui.small("Enter or Space when focused.");
                for id in &p.lands {
                    let face = p
                        .land_faces
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| name(&names, *id));
                    if let Some(intent) = self.board.action(
                        ui,
                        *id,
                        format!("Play {face}"),
                        Intent::Submit(Response::Game(Action::PlayLand { land: *id })),
                    ) {
                        return Some(intent);
                    }
                }
                for id in &p.fetch_sources {
                    if let Some(intent) = self.board.action(
                        ui,
                        *id,
                        format!("Sacrifice {} to search", name(&names, *id)),
                        Intent::Submit(Response::Game(Action::ActivateFetch { source: *id })),
                    ) {
                        return Some(intent);
                    }
                }
                for option in &p.artifact_return_sources {
                    let label = format!("Return creatures with {}", name(&names, option.source));
                    let intent = Intent::Query(Query::ArtifactReturn(option.source));
                    if let Some(intent) = ui
                        .push_id(("artifact return", option.source.0), |ui| {
                            self.board.action(ui, option.source, label, intent)
                        })
                        .inner
                    {
                        return Some(intent);
                    }
                }
                for option in &p.graveyard_exile_sources {
                    let label = format!("Exile cards with {}", name(&names, option.source));
                    let intent = Intent::Query(Query::ArtifactActivation(option.source));
                    if let Some(intent) = ui
                        .push_id(("graveyard exile", option.source.0), |ui| {
                            self.board.action(ui, option.source, label, intent)
                        })
                        .inner
                    {
                        return Some(intent);
                    }
                }
                for option in &p.crew_sources {
                    let label = format!(
                        "Crew {}: {}",
                        option.required_power,
                        name(&names, option.source)
                    );
                    let intent = Intent::Query(Query::Crew(option.source));
                    if let Some(intent) = ui
                        .push_id(("crew", option.source.0), |ui| {
                            self.board.action(ui, option.source, label, intent)
                        })
                        .inner
                    {
                        return Some(intent);
                    }
                }
                type Group<'a> = (&'static str, &'a [ObjectId], fn(ObjectId) -> Query);
                let groups: &[Group<'_>] = &[
                    ("Mana", &p.mana_sources, Query::Mana),
                    ("Cast", &p.spells, Query::TargetedCast),
                    ("Cast creature", &p.creature_spells, Query::CreatureCast),
                    ("Cast", &p.untargeted_spells, Query::SpellCast),
                    ("Choose mode", &p.modal_spells, Query::Modal),
                    ("Choose mode", &p.tiered_spells, Query::TieredCast),
                    ("Choose half", &p.split_spells, Query::SplitCast),
                    (
                        "Divide damage",
                        &p.divided_damage_spells,
                        Query::DividedDamage,
                    ),
                    ("Activate", &p.targeted_ability_sources, Query::Activation),
                    ("Activate", &p.tap_ability_sources, Query::TapActivation),
                    (
                        "Activate from hand",
                        &p.channel_sources,
                        Query::ChannelActivation,
                    ),
                    ("Ninjutsu", &p.ninjutsu_sources, Query::Ninjutsu),
                    (
                        "Activate",
                        &p.artifact_ability_sources,
                        Query::ArtifactActivation,
                    ),
                    ("Equip", &p.equip_sources, Query::Equip),
                    ("Fortify", &p.fortify_sources, Query::Fortify),
                    ("Level up", &p.class_sources, Query::ClassLevel),
                    (
                        "Activate",
                        &p.sacrifice_ability_sources,
                        Query::SacrificeActivation,
                    ),
                ];
                for (group, ids, query) in groups {
                    for id in *ids {
                        let query = query(*id);
                        let group = if matches!(query, Query::CreatureCast(_)) {
                            if p.graveyard_creature_casts.contains(id) {
                                "Cast from graveyard"
                            } else if frame.game.as_ref().is_some_and(|view| {
                                view.characteristics
                                    .get(id)
                                    .is_some_and(|card| card.zone == mtg_core::Zone::Graveyard)
                            }) {
                                "Escape"
                            } else {
                                group
                            }
                        } else if matches!(
                            query,
                            Query::TargetedCast(_)
                                | Query::SpellCast(_)
                                | Query::Modal(_)
                                | Query::TieredCast(_)
                                | Query::SplitCast(_)
                                | Query::DividedDamage(_)
                        ) && frame
                            .game
                            .as_ref()
                            .is_some_and(|view| view.mana_flashback.contains(id))
                        {
                            "Flashback"
                        } else {
                            group
                        };
                        let label = if matches!(query, Query::TargetedCast(_) | Query::SpellCast(_))
                        {
                            p.adventure_spells.get(id)
                        } else {
                            None
                        };
                        if let Some(intent) = ui
                            .push_id((group, id.0), |ui| {
                                let label = label.cloned().unwrap_or_else(|| name(&names, *id));
                                self.board.action(
                                    ui,
                                    *id,
                                    format!("{group}: {label}"),
                                    Intent::Query(query),
                                )
                            })
                            .inner
                        {
                            return Some(intent);
                        }
                    }
                }
                None
            }
            // The live shell supplies the matching accepted draft to show_payment.
            Prompt::ManaPayment(_) => None,
            Prompt::Mana(p) => {
                ui.heading(format!("Mana from {}", name(&names, p.source)));
                ui.small("Using this ability commits it immediately.");
                for mana in &p.choices {
                    let intent = Intent::Submit(Response::Game(Action::TapLand {
                        source: p.source,
                        mana: *mana,
                    }));
                    if let Some(intent) =
                        self.board
                            .action(ui, p.source, mana_label(p, *mana), intent)
                    {
                        return Some(intent);
                    }
                }
                None
            }
            Prompt::Modal(p) => self.modes(ui, p, &names, cast_form),
            Prompt::TieredCast(p) => {
                ui.heading(format!("Cast {}", name(&names, p.spell)));
                let (cost, action) = self.tiered_announcement(ui, p)?;
                let label = if cost.is_zero() {
                    "Cast spell"
                } else {
                    "Continue to payment"
                };
                announce_payment(ui, label, cost, Some(action))
            }
            Prompt::ModeCast { mode, cast: p } if p.target_count != TargetCount::default() => {
                ui.heading(format!("Cast {}", name(&names, p.spell)));
                select_mode_targets(
                    ui,
                    &mut self.board,
                    None,
                    &mut self.mode_targets,
                    &p.targets,
                    p.target_count,
                    &names,
                );
                let payment = if matches!(cast_form, CastForm::Pooled) {
                    self.mana(ui, &p.cost, p.available)
                } else {
                    Some([0; 6])
                };
                let action =
                    payment.and_then(|payment| p.mode_action(*mode, &self.mode_targets, payment));
                cast_form.finish(ui, "Cast spell", Some(p.cost.clone()), action)
            }
            Prompt::SplitCast(p) => {
                ui.heading(format!("Cast {}", name(&names, p.spell)));
                let half = self.split_selection(ui, p)?;
                let payment = match cast_form {
                    CastForm::Pooled => self.mana(ui, &half.cost, p.available),
                    _ => {
                        show_mana_cost(ui, "Cost", &half.cost);
                        Some([0; 6])
                    }
                };
                cast_form.finish(
                    ui,
                    "Cast spell",
                    Some(half.cost.clone()),
                    payment.map(|payment| Action::CastSplit {
                        spell: p.spell,
                        half: half.name.clone(),
                        payment,
                    }),
                )
            }
            Prompt::TargetedCast(p) | Prompt::ModeCast { cast: p, .. } => {
                let title = p
                    .adventure
                    .as_deref()
                    .map_or_else(|| name(&names, p.spell), str::to_owned);
                ui.heading(format!("Cast {title}"));
                let (targets, recipient) = if let Some(gift) = &p.gift {
                    let previous = self.promise_gift;
                    ui.add_enabled_ui(!p.targets.is_empty(), |ui| {
                        ui.radio_value(&mut self.promise_gift, Some(false), "Decline gift");
                    });
                    ui.add_enabled_ui(!gift.targets.is_empty(), |ui| {
                        ui.radio_value(
                            &mut self.promise_gift,
                            Some(true),
                            format!(
                                "Promise {} a tapped {}",
                                player(gift.recipient),
                                gift.tapped_token.trim_end_matches(" Token")
                            ),
                        );
                    });
                    if previous != self.promise_gift {
                        self.target = None;
                    }
                    if self.promise_gift? {
                        (&gift.targets, Some(gift.recipient))
                    } else {
                        (&p.targets, None)
                    }
                } else {
                    (&p.targets, None)
                };
                let kicker = if let Some(kicker) = &p.kicker {
                    show_mana_cost(ui, "Kicker cost", &kicker.additional_cost);
                    let previous = self.pay_kicker;
                    ui.add_enabled_ui(!targets.is_empty(), |ui| {
                        ui.radio_value(&mut self.pay_kicker, Some(false), "Cast without kicker");
                    });
                    ui.add_enabled_ui(!kicker.targets.is_empty(), |ui| {
                        ui.radio_value(&mut self.pay_kicker, Some(true), "Pay kicker");
                    });
                    if previous != self.pay_kicker {
                        self.target = None;
                    }
                    self.pay_kicker?.then_some(kicker.as_ref())
                } else {
                    None
                };
                let targets = kicker.map_or(targets, |kicker| &kicker.targets);
                if self.target.is_some_and(|target| !targets.contains(&target)) {
                    self.target = None;
                }
                target(ui, &mut self.board, &mut self.target, targets, &names);
                if let Some(prompt) = &p.discard_or_life {
                    let additional = self.discard_or_life(ui, prompt, &names);
                    let mana = if matches!(cast_form, CastForm::Pooled) {
                        self.mana(ui, &p.cost, p.available)
                    } else {
                        Some([0; 6])
                    };
                    let action = self.target.zip(additional.zip(mana)).map(
                        |(target, (additional, payment))| {
                            p.targeted_action(
                                target,
                                None,
                                CastPayment::ManaAndAdditional {
                                    additional,
                                    payment,
                                },
                            )
                        },
                    );
                    return cast_form.finish(ui, "Cast spell", Some(p.cost.clone()), action);
                }
                let cost = if let Some(kicker) = kicker {
                    kicker.total_cost.clone()
                } else if let Some(replicate) = &p.replicate {
                    count_input(
                        ui,
                        "Additional copies (replicate)",
                        &mut self.repetitions,
                        replicate.maximum,
                    );
                    replicate.total_cost(&p.cost, self.repetitions).ok()?
                } else {
                    self.target
                        .map_or(&p.cost, |target| p.cost_for_target(target))
                        .clone()
                };
                let payment = self.payment(
                    ui,
                    &cost,
                    p.available,
                    matches!(cast_form, CastForm::Pooled)
                        .then_some(kicker.is_some() || p.mana_payable),
                    (
                        p.alternative.as_ref(),
                        &p.alternative_mana,
                        p.phyrexian.as_ref(),
                    ),
                    &names,
                );
                let cost = cast_payment_cost(&cost, &p.alternative_mana, payment.as_ref());
                let action = self.target.zip(payment).map(|(target, payment)| {
                    if let CastPayment::Mana(mana) = payment {
                        if let Prompt::ModeCast { mode, .. } = prompt {
                            return Action::CastMode {
                                spell: p.spell,
                                mode: *mode,
                                target,
                                payment: mana,
                            };
                        }
                        if kicker.is_some() {
                            return Action::CastKicked {
                                spell: p.spell,
                                target,
                                payment: mana,
                            };
                        }
                        if p.replicate.is_some() && self.repetitions > 0 {
                            return Action::CastReplicate {
                                spell: p.spell,
                                target,
                                times: self.repetitions,
                                payment: mana,
                            };
                        }
                    }
                    p.targeted_action(target, recipient, payment)
                });
                cast_form.finish(ui, "Cast spell", cost, action)
            }
            Prompt::CreatureCast(p) if p.escape.is_some() => {
                ui.heading(format!("Escape {}", name(&names, p.spell)));
                if ui.button("Choose escape payment").clicked() {
                    return Some(Intent::Query(Query::ManaPayment {
                        action: Box::new(Action::CastCreatureWithEscape {
                            spell: p.spell,
                            exile: vec![],
                            payment: [0; 6],
                        }),
                        abilities: vec![],
                    }));
                }
                None
            }
            Prompt::CreatureCast(p) if p.convoke.is_some() => {
                ui.heading(format!("Cast {}", name(&names, p.spell)));
                announce_payment(
                    ui,
                    "Choose convoke payment",
                    &p.cost,
                    Some(Action::CastCreature {
                        spell: p.spell,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::CreatureCast(p) | Prompt::SpellCast(p) if p.alternative.is_some() => {
                let alternative = p.alternative.as_ref()?;
                ui.heading(format!("Cast {}", name(&names, p.spell)));
                let mana_payable = matches!(cast_form, CastForm::Pooled)
                    .then(|| p.cost.mana_payment(p.available).is_some());
                let payment = self.payment(
                    ui,
                    &p.cost,
                    p.available,
                    mana_payable,
                    (Some(&alternative.choice), &alternative.cost, None),
                    &names,
                );
                let cost = cast_payment_cost(&p.cost, &alternative.cost, payment.as_ref());
                let action = payment.map(|payment| match payment {
                    CastPayment::Mana(payment) if matches!(prompt, Prompt::CreatureCast(_)) => {
                        Action::CastCreature {
                            spell: p.spell,
                            payment,
                        }
                    }
                    CastPayment::Mana(payment) => Action::CastSpell {
                        spell: p.spell,
                        payment,
                    },
                    payment => Action::CastSpellPaid {
                        spell: p.spell,
                        payment,
                    },
                });
                cast_form.finish(ui, "Cast spell", cost, action)
            }
            Prompt::CreatureCast(p) if p.x.is_none() => {
                ui.heading(format!("Cast {}", name(&names, p.spell)));
                announce_payment(
                    ui,
                    match cast_form {
                        CastForm::DuringResolution(label) => label,
                        _ => "Cast spell",
                    },
                    &p.cost,
                    Some(Action::CastCreature {
                        spell: p.spell,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::CreatureCast(p) | Prompt::SpellCast(p) => {
                let title = p.adventure.clone().unwrap_or_else(|| name(&names, p.spell));
                ui.heading(format!("Cast {title}"));
                let (cost, action) = self.untargeted_announcement(ui, p)?;
                let label = if p.x.is_some() && !cost.is_zero() {
                    "Continue to payment"
                } else {
                    "Cast spell"
                };
                announce_payment(ui, label, &cost, Some(action))
            }
            Prompt::Activation(p) => {
                ui.heading("Choose ability target");
                target(ui, &mut self.board, &mut self.target, &p.targets, &names);
                submit(
                    ui,
                    "Activate ability",
                    self.target.map(|target| Action::ActivateLand {
                        source: p.source,
                        target,
                    }),
                )
            }
            Prompt::TapActivation(p) => {
                ui.heading(format!("Activate {}", name(&names, p.source)));
                if let Some(label) = activation_effect_label(&p.instructions) {
                    ui.label(label);
                }
                announce_payment(
                    ui,
                    "Pay and tap",
                    &p.cost,
                    Some(Action::ActivateTapAbility {
                        source: p.source,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::ChannelActivation(p) => {
                ui.heading(format!("Activate {}", name(&names, p.source)));
                let chosen = if let Some(targets) = &p.targets {
                    target(ui, &mut self.board, &mut self.target, targets, &names);
                    self.target.filter(|t| targets.contains(t)).map(Some)
                } else {
                    Some(None)
                };
                announce_payment(
                    ui,
                    "Activate Channel",
                    &p.cost,
                    chosen.map(|target| Action::ActivateChannel {
                        source: p.source,
                        target,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::Ninjutsu(p) => {
                ui.heading(format!("Ninjutsu {}", name(&names, p.source)));
                ui.label("Choose an unblocked attacker to return");
                for &attacker in &p.attackers {
                    self.board.add(
                        Target::Object(attacker),
                        "Return for Ninjutsu",
                        Edit::Target,
                    );
                    if self.target == Some(Target::Object(attacker)) {
                        self.board
                            .link(Target::Object(attacker), "Return for Ninjutsu");
                    }
                    ui.push_id(attacker.0, |ui| {
                        ui.radio_value(
                            &mut self.target,
                            Some(Target::Object(attacker)),
                            name(&names, attacker),
                        );
                    });
                }
                let action = match self.target {
                    Some(Target::Object(attacker)) if p.attackers.contains(&attacker) => {
                        Some(Action::ActivateNinjutsu {
                            source: p.source,
                            attacker,
                            payment: [0; 6],
                        })
                    }
                    _ => None,
                };
                announce_payment(ui, "Activate Ninjutsu", &p.cost, action)
            }
            Prompt::SacrificeActivation(p) => {
                let option = if p.options.is_empty() {
                    None
                } else {
                    ui.heading(format!("Activate {}", name(&names, p.source)));
                    for option in &p.options {
                        let label = activation_effect_label(&option.instructions)
                            .unwrap_or_else(|| format!("Ability {}", option.index + 1));
                        ui.radio_value(&mut self.mode, Some(option.index), label);
                    }
                    Some(p.options.iter().find(|o| Some(o.index) == self.mode)?)
                };
                let (candidates, cost) =
                    option.map_or((&p.candidates, &p.cost), |o| (&o.candidates, &o.cost));
                let sacrifice = if candidates.as_slice() == [p.source] {
                    ui.heading(format!("Sacrifice {}", name(&names, p.source)));
                    Some(p.source)
                } else {
                    ui.heading("Choose a permanent to sacrifice");
                    for &id in candidates {
                        self.board
                            .add(Target::Object(id), "Sacrifice for this cost", Edit::Target);
                        if self.target == Some(Target::Object(id)) {
                            self.board
                                .link(Target::Object(id), "Sacrifice for this cost");
                        }
                        ui.push_id(id.0, |ui| {
                            ui.radio_value(
                                &mut self.target,
                                Some(Target::Object(id)),
                                name(&names, id),
                            );
                        });
                    }
                    match self.target {
                        Some(Target::Object(id)) if candidates.contains(&id) => Some(id),
                        _ => None,
                    }
                };
                let action = sacrifice.map(|sacrifice| match option {
                    Some(o) => Action::ActivateSacrificeOption {
                        source: p.source,
                        ability: o.index,
                        sacrifice,
                        payment: [0; 6],
                    },
                    None => Action::ActivateSacrifice {
                        source: p.source,
                        sacrifice,
                        payment: [0; 6],
                    },
                });
                let label = if let Some(option) = option {
                    if !cost.is_zero() {
                        show_mana_cost(ui, "Cost", cost);
                    }
                    match (option.tap, cost.is_zero()) {
                        (true, true) => "Tap and sacrifice",
                        (true, false) => "Pay, tap and sacrifice",
                        (false, true) => "Sacrifice",
                        (false, false) => "Pay and sacrifice",
                    }
                } else if p.tap && cost.is_zero() {
                    "Tap and sacrifice"
                } else if p.tap {
                    "Pay, tap and sacrifice"
                } else {
                    "Pay and sacrifice"
                };
                announce_payment(ui, label, cost, action)
            }
            Prompt::ArtifactActivation(p) => {
                if let Some(groups) = &p.same_graveyard {
                    ui.heading(format!(
                        "Choose up to {} cards from one graveyard",
                        groups.maximum
                    ));
                    for owner in [Player::One, Player::Two] {
                        for &card in &groups.cards[owner.index()] {
                            let label = graveyard_label(&names, card, owner);
                            let mut selected = self.selected.contains(&card);
                            let enabled = selected
                                || self.selected.len() < groups.maximum
                                    && self
                                        .selected
                                        .iter()
                                        .all(|id| groups.cards[owner.index()].contains(id));
                            if enabled {
                                self.board.toggle(
                                    card,
                                    Group::Selected,
                                    selected,
                                    "Choose for exile",
                                );
                            }
                            let changed = ui
                                .push_id(card.0, |ui| {
                                    ui.add_enabled(
                                        enabled,
                                        egui::Checkbox::new(&mut selected, label),
                                    )
                                    .changed()
                                })
                                .inner;
                            if changed {
                                if selected {
                                    self.selected.push(card);
                                } else {
                                    self.selected.retain(|id| *id != card);
                                }
                            }
                        }
                    }
                    let label = if self.selected.is_empty() {
                        "Tap without exiling"
                    } else {
                        "Tap to exile selected cards"
                    };
                    return submit(
                        ui,
                        label,
                        groups.accepts(&self.selected).then(|| {
                            Action::ActivateArtifactExileCards {
                                source: p.source,
                                cards: self.selected.clone(),
                            }
                        }),
                    );
                }
                if let Some(cards) = &p.graveyard_targets {
                    ui.heading("Choose a card in a graveyard");
                    for &card in cards {
                        self.board.add(
                            Target::Object(card),
                            "Choose graveyard target",
                            Edit::Target,
                        );
                        if self.target == Some(Target::Object(card)) {
                            self.board
                                .link(Target::Object(card), "Choose graveyard target");
                        }
                        let mut label = target_label(&names, Target::Object(card));
                        if let Some(object) = frame
                            .game
                            .as_ref()
                            .and_then(|g| g.state.public_objects.iter().find(|o| o.id == card))
                        {
                            label.push_str(&format!(" — {}'s graveyard", player(object.owner)));
                        }
                        ui.push_id(card.0, |ui| {
                            ui.radio_value(&mut self.target, Some(Target::Object(card)), label)
                        });
                    }
                    return submit(
                        ui,
                        "Tap to exile the selected card",
                        match self.target {
                            Some(Target::Object(card)) if cards.contains(&card) => {
                                Some(Action::ActivateArtifactExile {
                                    source: p.source,
                                    card,
                                })
                            }
                            _ => None,
                        },
                    );
                }
                ui.heading("Choose target player");
                target(
                    ui,
                    &mut self.board,
                    &mut self.target,
                    &p.targets
                        .iter()
                        .map(|p| Target::Player(*p))
                        .collect::<Vec<_>>(),
                    &names,
                );
                submit(
                    ui,
                    "Activate ability",
                    self.target.and_then(|target| {
                        if let Target::Player(target) = target {
                            Some(Action::ActivateArtifact {
                                source: p.source,
                                target,
                            })
                        } else {
                            None
                        }
                    }),
                )
            }
            Prompt::Crew(p) => {
                ui.heading(format!(
                    "Tap creatures with total power {} or greater",
                    p.required_power
                ));
                for candidate in &p.candidates {
                    let id = candidate.creature;
                    let label = format!(
                        "{} — {} power",
                        target_label(&names, Target::Object(id)),
                        candidate.power
                    );
                    let mut selected = self.selected.contains(&id);
                    self.board
                        .toggle(id, Group::Selected, selected, "Tap for Crew");
                    if ui
                        .push_id(id.0, |ui| ui.checkbox(&mut selected, label))
                        .inner
                        .changed()
                    {
                        if selected {
                            self.selected.push(id);
                        } else {
                            self.selected.retain(|picked| *picked != id);
                        }
                    }
                }
                let power = p.selected_power(&self.selected);
                ui.label(format!("Selected power: {}", power.unwrap_or_default()));
                submit(
                    ui,
                    "Activate Crew",
                    power
                        .is_some_and(|power| power >= i64::from(p.required_power))
                        .then(|| Action::Crew {
                            source: p.source,
                            creatures: self.selected.clone(),
                        }),
                )
            }
            Prompt::ArtifactReturn(p) => {
                ui.heading("Return exiled creatures");
                if p.creatures.is_empty() {
                    ui.label("No linked creature cards in exile");
                }
                for &card in &p.creatures {
                    ui.label(name(&names, card));
                }
                announce_payment(
                    ui,
                    "Tap and sacrifice",
                    &p.cost,
                    Some(Action::ActivateArtifactReturn {
                        source: p.source,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::Equip(p) | Prompt::Fortify(p) => {
                let fortify = matches!(prompt, Prompt::Fortify(_));
                ui.heading(if fortify {
                    "Fortify a land"
                } else {
                    "Equip a creature"
                });
                target(
                    ui,
                    &mut self.board,
                    &mut self.target,
                    &p.targets
                        .iter()
                        .map(|id| Target::Object(*id))
                        .collect::<Vec<_>>(),
                    &names,
                );
                announce_payment(
                    ui,
                    if fortify {
                        "Pay and fortify"
                    } else {
                        "Pay and equip"
                    },
                    &p.cost,
                    self.target.and_then(|target| {
                        let Target::Object(target) = target else {
                            return None;
                        };
                        Some(if fortify {
                            Action::Fortify {
                                source: p.source,
                                target,
                                payment: [0; 6],
                            }
                        } else {
                            Action::Equip {
                                source: p.source,
                                target,
                                payment: [0; 6],
                            }
                        })
                    }),
                )
            }
            Prompt::ClassLevel(p) => {
                ui.heading(format!("Gain level {}", p.level));
                announce_payment(
                    ui,
                    "Pay for level",
                    &p.cost,
                    Some(Action::GainClassLevel {
                        source: p.source,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::DividedDamage(p) => {
                ui.heading(format!("Divide {} damage", p.total_damage));
                let assignments = self.damage_allocations(
                    ui,
                    &names,
                    p.candidates.iter().copied(),
                    p.total_damage,
                );
                let valid = assignments.len() >= usize::from(p.minimum_targets)
                    && assignments.len() <= p.maximum_targets
                    && (assignments.is_empty()
                        || assignments.iter().map(|a| u32::from(a.amount)).sum::<u32>()
                            == u32::from(p.total_damage));
                let payment = self.payment(
                    ui,
                    &p.cost,
                    p.available,
                    matches!(cast_form, CastForm::Pooled).then_some(p.mana_payable),
                    (
                        p.alternative.as_ref(),
                        &p.alternative_mana,
                        p.phyrexian.as_ref(),
                    ),
                    &names,
                );
                let cost = cast_payment_cost(&p.cost, &p.alternative_mana, payment.as_ref());
                let action = payment
                    .filter(|_| valid)
                    .map(|payment| Action::CastDividedDamage {
                        spell: p.spell,
                        assignments,
                        payment,
                    });
                cast_form.finish(ui, "Cast divided damage", cost, action)
            }
            Prompt::Replacement(p) => {
                if matches!(p.event, ReplacementEvent::EntryCreatureType { .. }) {
                    ui.heading("Choose a creature type");
                    if let [option] = p.effects.as_slice() {
                        ui.label(format!(
                            "{} is entering the battlefield",
                            option.source_card
                        ));
                    }
                    let label = ui.label("Creature type");
                    ui.text_edit_singleline(&mut self.creature_type)
                        .labelled_by(label.id);
                    let query = self.creature_type.trim().to_ascii_lowercase();
                    egui::ComboBox::from_id_salt("entry-creature-types")
                        .selected_text("Browse creature types")
                        .show_ui(ui, |ui| {
                            for &name in CREATURE_TYPES
                                .iter()
                                .filter(|name| name.to_ascii_lowercase().contains(&query))
                            {
                                ui.selectable_value(&mut self.creature_type, name.into(), name);
                            }
                        })
                        .response
                        .labelled_by(label.id);
                    let choice = CREATURE_TYPES
                        .iter()
                        .find(|name| name.eq_ignore_ascii_case(self.creature_type.trim()));
                    return submit(
                        ui,
                        "Confirm creature type",
                        choice.map(|name| Action::ChooseCreatureType {
                            creature_type: (*name).into(),
                        }),
                    );
                }
                if let ReplacementEvent::EntryCopy {
                    entry_copy,
                    entry_object,
                    maximum_mana_value,
                    ..
                } = &p.event
                {
                    ui.heading("Choose an entry copy");
                    if let Some(name) = entry_object.as_ref().and_then(|id| names.get(id)) {
                        ui.label(format!("{name} is entering the battlefield"));
                    }
                    if let Some(maximum) = maximum_mana_value {
                        ui.label(format!("Mana value {maximum} or less"));
                    }
                    for &id in entry_copy {
                        let name = names.get(&id).map(String::as_str).unwrap_or("Permanent");
                        if let Some(intent) = submit(
                            ui,
                            &format!("Copy {name} #{}", id.0),
                            Some(Action::ChooseEntryCopy { template: Some(id) }),
                        ) {
                            return Some(intent);
                        }
                    }
                    return submit(
                        ui,
                        "Enter without copying",
                        Some(Action::ChooseEntryCopy { template: None }),
                    );
                }
                if let ReplacementEvent::DamageShield { damage_shield } = &p.event {
                    ui.heading("Allocate damage prevention");
                    if let [shield] = p.effects.as_slice() {
                        ui.label(format!(
                            "{} can prevent {} damage",
                            shield.source_card, damage_shield.amount
                        ));
                    }
                    self.shield_amounts.resize(damage_shield.packets.len(), 0);
                    for (packet, amount) in
                        damage_shield.packets.iter().zip(&mut self.shield_amounts)
                    {
                        ui.horizontal_wrapped(|ui| {
                            count_input(ui, damage_label(&names, packet), amount, packet.amount);
                        });
                    }
                    return submit(
                        ui,
                        "Prevent damage",
                        damage_shield.accepts(&self.shield_amounts).then(|| {
                            Action::AllocateDamageShield {
                                amounts: self.shield_amounts.clone(),
                            }
                        }),
                    );
                }
                ui.heading(match (&p.event, p.confirm) {
                    (ReplacementEvent::EntryLife { .. }, _) => "Choose how the land enters",
                    (_, true) => "Apply the optional replacement?",
                    _ => "Choose a replacement effect",
                });
                match &p.event {
                    ReplacementEvent::Zone {
                        object,
                        destination,
                        ..
                    } => {
                        let name = names.get(object).map(String::as_str).unwrap_or("the card");
                        ui.label(format!("Moving {name} to {destination:?}"));
                    }
                    ReplacementEvent::Damage { damage } => {
                        ui.label(damage_label(&names, damage));
                    }
                    ReplacementEvent::DamageBatch { damage_batch } => {
                        for damage in damage_batch {
                            ui.label(damage_label(&names, damage));
                        }
                    }
                    ReplacementEvent::DamageShield { .. }
                    | ReplacementEvent::EntryCopy { .. }
                    | ReplacementEvent::EntryCreatureType { .. } => {
                        unreachable!()
                    }
                    ReplacementEvent::EntryLife { .. } => {}
                    ReplacementEvent::Draw { .. } => {
                        ui.label("You would draw a card");
                    }
                    ReplacementEvent::Upkeep { .. } => {
                        ui.label("Your upkeep would begin");
                    }
                    ReplacementEvent::TokenCreation {
                        token_creation,
                        count,
                    } => {
                        ui.label(format!("You would create {count} × {token_creation}"));
                    }
                    ReplacementEvent::TokenEntry { token_entry, .. } => {
                        ui.label(format!("{token_entry} entering the battlefield"));
                    }
                    ReplacementEvent::Destroy { destroy } => {
                        let name = names
                            .get(destroy)
                            .map(String::as_str)
                            .unwrap_or("the permanent");
                        ui.label(format!("{name} would be destroyed"));
                    }
                }
                if p.confirm {
                    let [effect] = p.effects.as_slice() else {
                        return None;
                    };
                    let description = effect.description.as_deref().unwrap_or("Exile instead");
                    ui.label(format!("{}: {description}", effect.source_card));
                    let (accept, decline) = match &p.event {
                        ReplacementEvent::EntryLife { entry_life, .. } => {
                            (format!("Pay {entry_life} life"), "Enter tapped")
                        }
                        _ => ("Accept replacement".into(), "Decline replacement"),
                    };
                    if let Some(intent) = submit(
                        ui,
                        &accept,
                        Some(Action::ConfirmReplacement {
                            effect: effect.id,
                            accept: true,
                        }),
                    ) {
                        return Some(intent);
                    }
                    return submit(
                        ui,
                        decline,
                        Some(Action::ConfirmReplacement {
                            effect: effect.id,
                            accept: false,
                        }),
                    );
                }
                for effect in &p.effects {
                    let description = effect.description.as_deref().unwrap_or("Exile instead");
                    let label = match &effect.damage {
                        Some(damage) => format!("{description} — {}", damage_label(&names, damage)),
                        None => description.into(),
                    };
                    ui.radio_value(
                        &mut self.replacement,
                        Some(effect.id),
                        format!("{} (#{}): {label}", effect.source_card, effect.id.source.0),
                    );
                }
                submit(
                    ui,
                    "Apply replacement",
                    self.replacement
                        .filter(|id| p.effects.iter().any(|e| e.id == *id))
                        .map(|effect| Action::ChooseReplacement { effect }),
                )
            }
            Prompt::Legend(p) => {
                ui.heading(format!("Keep one {}", p.name));
                target(
                    ui,
                    &mut self.board,
                    &mut self.target,
                    &p.candidates
                        .iter()
                        .map(|id| Target::Object(*id))
                        .collect::<Vec<_>>(),
                    &names,
                );
                submit(
                    ui,
                    "Keep this legend",
                    self.target.and_then(|t| {
                        if let Target::Object(object) = t {
                            Some(Action::KeepLegend { object })
                        } else {
                            None
                        }
                    }),
                )
            }
            Prompt::Triggers(p) => {
                ui.heading("Order triggered abilities");
                ui.label("Bottom to top of stack; the last ability resolves first.");
                let order = self
                    .order
                    .get_or_insert_with(|| p.abilities.iter().map(|s| s.object).collect());
                reorder(ui, order, &names);
                submit(
                    ui,
                    "Confirm trigger order",
                    Some(Action::OrderTriggers {
                        abilities: order.clone(),
                    }),
                )
            }
            Prompt::TriggerTarget(p) => {
                if let Some(total) = p.divided_damage {
                    ui.heading(format!("Divide {total} damage"));
                    let candidates = p.targets.iter().filter_map(|target| match target {
                        Target::Object(id) => Some(*id),
                        Target::Player(_) => None,
                    });
                    let assignments = self.damage_allocations(ui, &names, candidates, total);
                    let valid = assignments.is_empty()
                        || assignments
                            .iter()
                            .map(|allocation| u32::from(allocation.amount))
                            .sum::<u32>()
                            == u32::from(total);
                    return submit(
                        ui,
                        "Confirm damage",
                        valid.then_some(Action::ChooseTriggerDamage {
                            ability: p.ability.object,
                            assignments,
                        }),
                    );
                }
                let effect = match &p.ability.kind {
                    SpellKind::PendingTargetedTrigger { effect, .. } => Some(effect),
                    _ => None,
                };
                ui.heading(if effect == Some(&Effect::GrantManaFlashback) {
                    "Choose a card to give flashback"
                } else {
                    "Triggered ability target"
                });
                if matches!(
                    effect,
                    Some(Effect::ExileGraveyardCard | Effect::GrantManaFlashback)
                ) {
                    self.board.targets(&p.targets, self.target);
                    for object in frame.game.iter().flat_map(|g| &g.state.public_objects) {
                        let choice = Target::Object(object.id);
                        if p.targets.contains(&choice) {
                            ui.radio_value(
                                &mut self.target,
                                Some(choice),
                                graveyard_label(&names, object.id, object.owner),
                            );
                        }
                    }
                } else {
                    target(ui, &mut self.board, &mut self.target, &p.targets, &names);
                }
                if p.minimum == 0 {
                    ui.radio_value(&mut self.target, None, "Choose no target");
                }
                submit(
                    ui,
                    "Confirm trigger target",
                    (self.target.is_some() || p.minimum == 0).then_some(
                        Action::ChooseTriggerTarget {
                            ability: p.ability.object,
                            target: self.target,
                        },
                    ),
                )
            }
            Prompt::SiegeCast(p) => {
                ui.heading(format!("Cast {} transformed?", p.front_face));
                ui.label(format!("Back face: {}", p.back_face));
                ui.label("Declining leaves the front face in exile. This permission ends with this choice.");
                if let Some(intent) = announce_payment(
                    ui,
                    "Cast transformed",
                    &p.cost,
                    Some(Action::ResolveSiege {
                        cast: true,
                        payment: [0; 6],
                    }),
                ) {
                    return Some(intent);
                }
                submit(
                    ui,
                    "Decline transformed cast",
                    Some(Action::ResolveSiege {
                        cast: false,
                        payment: [0; 6],
                    }),
                )
            }
            Prompt::Resolution(ResolutionPrompt::CastCardCopy(p)) => {
                ui.heading(format!("Cast a copy of {}?", name(&names, p.original)));
                let resolve = |cast| Action::Resolve {
                    choice: ResolutionChoice::CastCardCopy { cast },
                };
                if let Some(intent) = submit(ui, "Decline cast", Some(resolve(None))) {
                    return Some(intent);
                }
                self.resolution_cast(ui, frame, p.options.as_ref()?, "Cast copy", resolve)
            }
            Prompt::Resolution(ResolutionPrompt::CastFromGraveyard { spells, .. }) => {
                ui.heading("Cast a spell from your graveyard?");
                let resolve = |cast| Action::Resolve {
                    choice: ResolutionChoice::CastFromGraveyard { cast },
                };
                if let Some(intent) = submit(ui, "Decline cast", Some(resolve(None))) {
                    return Some(intent);
                }
                for (index, offer) in spells.iter().enumerate() {
                    let title = match &offer.options {
                        ResolutionCastOptions::Targeted(p) => p.adventure.as_deref(),
                        ResolutionCastOptions::Untargeted(p) => p.adventure.as_deref(),
                        _ => None,
                    };
                    let title = title.map_or_else(|| name(&names, offer.card), str::to_owned);
                    if ui
                        .selectable_label(self.graveyard_cast == Some(index), title)
                        .clicked()
                        && self.graveyard_cast != Some(index)
                    {
                        *self = Self {
                            graveyard_cast: Some(index),
                            ..Self::default()
                        };
                    }
                }
                let offer = spells.get(self.graveyard_cast?)?;
                self.resolution_cast(ui, frame, &offer.options, "Cast from graveyard", resolve)
            }
            Prompt::Resolution(p) => {
                if let ResolutionPrompt::PayLife { target, .. } = p {
                    let protected = frame
                        .game
                        .as_ref()
                        .is_some_and(|view| view.spell_is_uncounterable(*target));
                    ui.heading(if protected {
                        "This spell can't be countered"
                    } else {
                        "Pay to prevent the counter"
                    });
                }
                self.resolution(ui, p, &names)
            }
            Prompt::Turn(p) => self.turn(ui, p, &names),
        }
    }
}

fn cast_payment_cost(
    printed: &ManaCost,
    alternative: &ManaCost,
    payment: Option<&CastPayment>,
) -> Option<ManaCost> {
    match payment? {
        CastPayment::Mana(_) | CastPayment::ManaAndAdditional { .. } => Some(printed.clone()),
        CastPayment::Alternative(_) | CastPayment::AlternativeAndMana { .. } => {
            Some(alternative.clone())
        }
        CastPayment::Phyrexian { life_symbols, .. } => {
            printed.mana_payment_cost(*life_symbols).ok()
        }
    }
}

fn effect_name(effect: &Effect) -> String {
    match effect {
        Effect::GiveControlOfPermanent => "Give a permanent you control to a target player".into(),
        Effect::CounterSpellByControllerGraveyardSize => {
            "Counter target spell with mana value up to the number of cards in its controller's graveyard".into()
        }
        Effect::DestroyCreatureByControllerGraveyardSize => {
            "Destroy target creature with mana value up to the number of cards in its controller's graveyard".into()
        }
        Effect::CounterSpellOfColor { color } => format!("Counter target {color:?} spell"),
        Effect::DestroyPermanentOfColor { color } => format!("Destroy target {color:?} permanent"),
        Effect::CounterIfColor { color } => format!("Counter a {color:?} spell"),
        Effect::DestroyIfColor { color } => format!("Destroy a {color:?} permanent"),
        Effect::DestroyArtifact => "Destroy an artifact".into(),
        Effect::DamageCreature { amount } => format!("Deal {amount} damage to a creature"),
        Effect::DamageEachCreatureAndPlaneswalker { amount } => {
            format!("Deal {amount} damage to each creature and each planeswalker")
        }
        Effect::DestroyArtifactsWithManaValueAtMost { maximum } => {
            format!("Destroy all artifacts with mana value {maximum} or less")
        }
        Effect::EachOpponentSacrifices { filter } => {
            format!(
                "Each opponent sacrifices a {} of their choice",
                sacrifice_label(*filter)
            )
        }
        Effect::DamageEachTarget {
            amount,
            maximum_targets: 2,
        } => format!("Deal {amount} damage to each of one or two targets"),
        Effect::DamageEachTarget {
            amount,
            maximum_targets,
        } => format!("Deal {amount} damage to each of 1–{maximum_targets} targets"),
        Effect::SurveilThenDraw { surveil, draw: 1 } => {
            format!("Surveil {surveil}, then draw a card")
        }
        Effect::SurveilThenDraw { surveil, draw } => {
            format!("Surveil {surveil}, then draw {draw} cards")
        }
        Effect::ReturnNonlandPermanent => {
            "Return target nonland permanent to its owner's hand".into()
        }
        Effect::TargetOpponentDiscard { count: 1 } => "Target opponent discards a card".into(),
        Effect::TargetOpponentDiscard { count } => {
            format!("Target opponent discards {count} cards")
        }
        Effect::LookKeepOneAndGraveyard { count } => {
            format!(
                "Look at your top {count} cards. Put one into your hand and the rest into your graveyard"
            )
        }
        _ => format!("{effect:?}"),
    }
}

fn sacrifice_label(filter: SacrificeFilter) -> &'static str {
    match filter {
        SacrificeFilter::Creature => "creature",
        SacrificeFilter::NontokenCreature => "nontoken creature",
        SacrificeFilter::CreatureToken => "creature token",
        SacrificeFilter::Planeswalker => "planeswalker",
        SacrificeFilter::GreatestManaValueCreatureOrPlaneswalker => {
            "creature or planeswalker with the greatest mana value"
        }
    }
}

impl Form {
    fn resolution_cast(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        options: &ResolutionCastOptions,
        label: &'static str,
        resolve: impl Fn(Option<Box<Action>>) -> Action,
    ) -> Option<Intent> {
        let prompt = match options {
            ResolutionCastOptions::Targeted(cast) => Prompt::TargetedCast(cast.clone()),
            ResolutionCastOptions::DividedDamage(cast) => Prompt::DividedDamage(cast.clone()),
            ResolutionCastOptions::Creature(cast) => Prompt::CreatureCast(cast.clone()),
            ResolutionCastOptions::MultipleModes(prompt) => Prompt::Modal(prompt.clone()),
            ResolutionCastOptions::Modal(modes) => {
                for (mode, _) in modes {
                    ui.radio_value(&mut self.mode, Some(mode.index), effect_name(&mode.effect));
                }
                let mode = self.mode?;
                let (_, cast) = modes.iter().find(|(option, _)| option.index == mode)?;
                Prompt::ModeCast {
                    mode,
                    cast: cast.clone(),
                }
            }
            ResolutionCastOptions::Tiered(cast) => {
                let (cost, action) = self.tiered_announcement(ui, cast)?;
                return announce_payment(ui, label, cost, Some(resolve(Some(Box::new(action)))));
            }
            ResolutionCastOptions::Split(cast) => Prompt::SplitCast(cast.clone()),
            ResolutionCastOptions::Untargeted(cast) if cast.alternative.is_some() => {
                Prompt::SpellCast(cast.clone())
            }
            ResolutionCastOptions::Untargeted(cast) => {
                let (cost, action) = self.untargeted_announcement(ui, cast)?;
                return announce_payment(ui, label, &cost, Some(resolve(Some(Box::new(action)))));
            }
        };
        match self.show_with_cast_funding(
            ui,
            frame,
            &prompt,
            CastForm::DuringResolution(label),
            None,
        ) {
            Some(Intent::Submit(Response::Game(action))) => Some(Intent::Submit(Response::Game(
                resolve(Some(Box::new(action))),
            ))),
            Some(Intent::Query(Query::ManaPayment { action, abilities })) => {
                Some(Intent::Query(Query::ManaPayment {
                    action: Box::new(resolve(Some(action))),
                    abilities,
                }))
            }
            _ => None,
        }
    }

    fn resolution(
        &mut self,
        ui: &mut Ui,
        p: &ResolutionPrompt,
        names: &BTreeMap<ObjectId, String>,
    ) -> Option<Intent> {
        let action = match p {
            ResolutionPrompt::CastCardCopy(_) | ResolutionPrompt::CastFromGraveyard { .. } => {
                unreachable!("rendered by the cast form")
            }
            ResolutionPrompt::ChooseManaColor { .. } => {
                ui.heading("Choose a color of mana");
                for color in Color::ALL {
                    if let Some(intent) = submit(
                        ui,
                        &format!("{color:?}"),
                        Some(Action::Resolve {
                            choice: ResolutionChoice::ChooseManaColor { color },
                        }),
                    ) {
                        return Some(intent);
                    }
                }
                return None;
            }
            ResolutionPrompt::Devour(p) => {
                ui.heading(format!("Devour — {}", p.card));
                ui.label(format!("Sacrifice any number of your creatures. This permanent enters with {} +1/+1 counters for each creature sacrificed. Leave the selection empty to decline.", p.multiplier));
                select(ui, &mut self.selected, &p.candidates, names);
                Some(ResolutionChoice::Devour {
                    creatures: self.selected.clone(),
                })
            }
            ResolutionPrompt::SacrificePermanent { candidates, .. }
            | ResolutionPrompt::ExileGreatestManaValuePermanent { candidates, .. }
            | ResolutionPrompt::ExileCreature { candidates, .. } => {
                let (heading, button) = match p {
                    ResolutionPrompt::SacrificePermanent { filter, .. } => (
                        format!("Choose a {} to sacrifice", sacrifice_label(*filter)),
                        "Sacrifice",
                    ),
                    ResolutionPrompt::ExileGreatestManaValuePermanent { .. } => (
                        "Choose a creature or planeswalker with the greatest mana value to exile"
                            .into(),
                        "Exile",
                    ),
                    _ => ("Choose a creature to exile".into(), "Exile"),
                };
                ui.heading(heading);
                for id in candidates {
                    ui.push_id(id.0, |ui| {
                        ui.radio_value(
                            &mut self.selected,
                            vec![*id],
                            target_label(names, Target::Object(*id)),
                        );
                    });
                }
                let action = match self.selected.as_slice() {
                    [permanent] if candidates.contains(permanent) => Some(Action::Resolve {
                        choice: match p {
                            ResolutionPrompt::ExileCreature { .. } => {
                                ResolutionChoice::ExileCreature {
                                    creature: *permanent,
                                }
                            }
                            ResolutionPrompt::ExileGreatestManaValuePermanent { .. } => {
                                ResolutionChoice::ExilePermanent {
                                    permanent: *permanent,
                                }
                            }
                            _ => ResolutionChoice::SacrificePermanent {
                                permanent: *permanent,
                            },
                        },
                    }),
                    _ => None,
                };
                return submit(ui, button, action);
            }
            ResolutionPrompt::ReturnSourceToHand { source, .. } => {
                ui.heading("Return a card to your hand?");
                ui.label(format!(
                    "Return {} from your graveyard.",
                    name(names, *source)
                ));
                let yes = submit(
                    ui,
                    "Return to hand",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::ReturnSourceToHand { return_card: true },
                    }),
                );
                let no = submit(
                    ui,
                    "Leave in graveyard",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::ReturnSourceToHand { return_card: false },
                    }),
                );
                return yes.or(no);
            }
            ResolutionPrompt::ReturnLinkedCardToHand { cards, .. } => {
                ui.heading("Return an exiled instant or sorcery?");
                for card in cards {
                    ui.push_id(card.id.0, |ui| {
                        ui.radio_value(
                            &mut self.selected,
                            vec![card.id],
                            format!("{} #{}", card.card, card.id.0),
                        );
                    });
                }
                if let Some(intent) = submit(
                    ui,
                    "Return to owner's hand",
                    self.selected
                        .first()
                        .filter(|&&id| cards.iter().any(|card| card.id == id))
                        .map(|&card| Action::Resolve {
                            choice: ResolutionChoice::ReturnLinkedCardToHand { card: Some(card) },
                        }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Leave all cards in exile",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::ReturnLinkedCardToHand { card: None },
                    }),
                );
            }
            ResolutionPrompt::MayMill { count, .. } => {
                ui.heading(format!(
                    "Mill {count} {}?",
                    if *count == 1 { "card" } else { "cards" }
                ));
                let mill = submit(
                    ui,
                    "Mill",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::MayMill { mill: true },
                    }),
                );
                let decline = submit(
                    ui,
                    "Decline milling",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::MayMill { mill: false },
                    }),
                );
                return mill.or(decline);
            }
            ResolutionPrompt::PutMilledCardInHand { cards, .. } => {
                ui.heading("Put a milled card into your hand?");
                for card in cards {
                    ui.push_id(card.id.0, |ui| {
                        ui.radio_value(
                            &mut self.selected,
                            vec![card.id],
                            format!("{} #{}", card.card, card.id.0),
                        );
                    });
                }
                if let Some(intent) = submit(
                    ui,
                    "Put into hand",
                    self.selected
                        .first()
                        .filter(|&&id| cards.iter().any(|card| card.id == id))
                        .map(|&card| Action::Resolve {
                            choice: ResolutionChoice::PutMilledCardInHand { card: Some(card) },
                        }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Decline putting a card into hand",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PutMilledCardInHand { card: None },
                    }),
                );
            }
            ResolutionPrompt::MayPutGraveyardCardOnLibraryTop { target, .. } => {
                ui.heading("Put a card on top of your library?");
                ui.label(format!("{} is in your graveyard.", name(names, *target)));
                let put = submit(
                    ui,
                    "Put on top of library",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card: true },
                    }),
                );
                let leave = submit(
                    ui,
                    "Leave in graveyard",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card: false },
                    }),
                );
                return put.or(leave);
            }
            ResolutionPrompt::MayPutCountersOnSource {
                source,
                kind,
                amount,
                ..
            } => {
                ui.heading(format!("Add counters to {}?", name(names, *source)));
                ui.label(format!("{amount} × {}", kind.label()));
                let put = submit(
                    ui,
                    "Add counters",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PutCountersOnSource { put: true },
                    }),
                );
                let decline = submit(
                    ui,
                    "Decline counters",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PutCountersOnSource { put: false },
                    }),
                );
                return put.or(decline);
            }
            ResolutionPrompt::ExilePlayPermission { cards, .. } => {
                ui.heading("Choose an exiled card");
                ui.label("You may play the chosen card this turn without paying its mana cost. Normal timing and additional costs still apply.");
                for card in cards {
                    ui.push_id(card.id.0, |ui| {
                        ui.radio_value(&mut self.selected, vec![card.id], &card.card)
                    });
                }
                if self.selected.len() == 1 && cards.iter().any(|c| c.id == self.selected[0]) {
                    Some(ResolutionChoice::ExilePlayPermission {
                        card: self.selected[0],
                    })
                } else {
                    None
                }
            }
            ResolutionPrompt::Amass {
                subtype,
                amount,
                armies,
                ..
            } => {
                ui.heading("Choose an Army");
                ui.label(format!(
                    "Add {amount} +1/+1 counters and the {subtype} creature type."
                ));
                for id in armies {
                    ui.push_id(id.0, |ui| {
                        ui.radio_value(&mut self.selected, vec![*id], name(names, *id))
                    });
                }
                if self.selected.len() == 1 && armies.contains(&self.selected[0]) {
                    Some(ResolutionChoice::Amass {
                        army: self.selected[0],
                    })
                } else {
                    None
                }
            }
            ResolutionPrompt::CopyTarget {
                targets, optional, ..
            } => {
                ui.heading("Choose the copy's target");
                ui.radio_value(&mut self.target, None, "Keep the original target");
                target(ui, &mut self.board, &mut self.target, targets, names);
                let copy = submit(
                    ui,
                    "Confirm copy target",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::CopyTarget {
                            target: self.target,
                        },
                    }),
                );
                return if *optional {
                    copy.or_else(|| {
                        submit(
                            ui,
                            "Decline copy",
                            Some(Action::Resolve {
                                choice: ResolutionChoice::DeclineCopy,
                            }),
                        )
                    })
                } else {
                    copy
                };
            }
            ResolutionPrompt::CopyDividedTargets {
                original,
                candidates,
                ..
            } => {
                let SpellKind::DividedCreatureDamage { assignments } = &original.kind else {
                    return None;
                };
                ui.heading("Choose targets for the copy");
                self.copy_targets.resize(assignments.len(), None);
                let mut chosen = BTreeSet::new();
                let mut valid = true;
                for (index, (assignment, target)) in
                    assignments.iter().zip(&mut self.copy_targets).enumerate()
                {
                    egui::ComboBox::from_id_salt(("copy-target", index))
                        .selected_text(format!(
                            "{} damage to {}",
                            assignment.amount,
                            target_name(names, Target::Object(target.unwrap_or(assignment.target)))
                        ))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(target, None, "Keep the original target");
                            for candidate in candidates {
                                ui.selectable_value(
                                    target,
                                    Some(*candidate),
                                    target_name(names, Target::Object(*candidate)),
                                );
                            }
                        });
                    valid &= target.is_none_or(|id| candidates.contains(&id))
                        && chosen.insert(target.unwrap_or(assignment.target));
                }
                if !valid {
                    ui.label("Choose distinct targets for each allocation.");
                }
                valid.then(|| ResolutionChoice::CopyDividedTargets {
                    targets: self.copy_targets.clone(),
                })
            }
            ResolutionPrompt::CopyModalTargets {
                original,
                candidates,
                ..
            } => {
                let SpellKind::ModalDamage { targets, .. } = &original.kind else {
                    return None;
                };
                ui.heading("Choose targets for the copy");
                self.modal_copy_targets.resize(targets.len(), None);
                let mut chosen = BTreeSet::new();
                let mut valid = true;
                for (index, (&original, target)) in
                    targets.iter().zip(&mut self.modal_copy_targets).enumerate()
                {
                    egui::ComboBox::from_id_salt(("modal-copy-target", index))
                        .selected_text(target_label(names, target.unwrap_or(original)))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(target, None, "Keep the original target");
                            for &candidate in candidates {
                                ui.selectable_value(
                                    target,
                                    Some(candidate),
                                    target_label(names, candidate),
                                );
                            }
                        });
                    valid &= target.is_none_or(|t| candidates.contains(&t))
                        && chosen.insert(target.unwrap_or(original));
                }
                if !valid {
                    ui.label("Choose distinct targets for the copy.");
                }
                valid.then(|| ResolutionChoice::CopyModalTargets {
                    targets: self.modal_copy_targets.clone(),
                })
            }
            ResolutionPrompt::CopyModeTargets { targets, .. } => {
                ui.heading("Choose targets for the copy");
                self.modal_copy_targets.resize(targets.len(), None);
                for (index, (slot, target)) in
                    targets.iter().zip(&mut self.modal_copy_targets).enumerate()
                {
                    egui::ComboBox::from_id_salt(("mode-copy-target", index))
                        .selected_text(target_label(names, target.unwrap_or(slot.original)))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(target, None, "Keep the original target");
                            for &candidate in &slot.candidates {
                                ui.selectable_value(
                                    target,
                                    Some(candidate),
                                    target_label(names, candidate),
                                );
                            }
                        });
                }
                Some(ResolutionChoice::CopyModalTargets {
                    targets: self.modal_copy_targets.clone(),
                })
            }
            ResolutionPrompt::CopyGraveyardTargets {
                original, targets, ..
            } => {
                let SpellKind::LinkedGraveyardExile { cards, .. } = &original.kind else {
                    return None;
                };
                ui.heading("Choose targets for the copy");
                self.copy_targets.resize(cards.len(), None);
                for (index, (&original, target)) in
                    cards.iter().zip(&mut self.copy_targets).enumerate()
                {
                    egui::ComboBox::from_id_salt(("graveyard-copy-target", index))
                        .selected_text(target_label(
                            names,
                            Target::Object(target.unwrap_or(original)),
                        ))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(target, None, "Keep the original target");
                            for owner in [Player::One, Player::Two] {
                                for &candidate in &targets.cards[owner.index()] {
                                    ui.selectable_value(
                                        target,
                                        Some(candidate),
                                        graveyard_label(names, candidate, owner),
                                    );
                                }
                            }
                        });
                }
                let valid = targets.accepts_replacements(cards, &self.copy_targets);
                if !valid {
                    ui.label("Choose distinct targets from one graveyard.");
                }
                valid.then(|| ResolutionChoice::CopyGraveyardTargets {
                    cards: self.copy_targets.clone(),
                })
            }
            ResolutionPrompt::Attach {
                equipment,
                creature,
                ..
            } => {
                ui.heading(format!(
                    "Attach {} to {}?",
                    name(names, *equipment),
                    name(names, *creature)
                ));
                if let Some(intent) = submit(
                    ui,
                    "Attach equipment",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::Attach { attach: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Leave unattached",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::Attach { attach: false },
                    }),
                );
            }
            ResolutionPrompt::AttachCreatedToken {
                equipment,
                creatures,
                ..
            } => {
                ui.heading(format!(
                    "Attach {} to a created token?",
                    name(names, *equipment)
                ));
                for id in creatures {
                    ui.push_id(id.0, |ui| {
                        ui.radio_value(
                            &mut self.selected,
                            vec![*id],
                            format!("{} #{}", name(names, *id), id.0),
                        )
                    });
                }
                if let Some(intent) = submit(
                    ui,
                    "Attach equipment",
                    self.selected
                        .first()
                        .copied()
                        .filter(|id| creatures.contains(id))
                        .map(|creature| Action::Resolve {
                            choice: ResolutionChoice::AttachCreatedToken {
                                creature: Some(creature),
                            },
                        }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Skip attachment",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::AttachCreatedToken { creature: None },
                    }),
                );
            }
            ResolutionPrompt::LookAtLibrary {
                player: owner,
                cards,
                ..
            } => {
                ui.heading(format!("Look at {}'s library", player(*owner)));
                for card in cards {
                    ui.label(&card.card);
                }
                Some(ResolutionChoice::AcknowledgeLook)
            }
            ResolutionPrompt::LookAtRandomHandCard {
                player: owner,
                card,
                ..
            } => {
                ui.heading(format!(
                    "Look at a random card in {}'s hand",
                    player(*owner)
                ));
                ui.label(&card.card);
                Some(ResolutionChoice::AcknowledgeLook)
            }
            ResolutionPrompt::NameCard { .. } | ResolutionPrompt::NameNonlandCard { .. } => {
                let nonland = matches!(p, ResolutionPrompt::NameNonlandCard { .. });
                ui.heading(if nonland {
                    "Choose a nonland card name"
                } else {
                    "Choose a card name"
                });
                ui.label("Enter the exact name of a card or one of its faces.");
                let label = ui.label("Card name");
                ui.text_edit_singleline(&mut self.card_name)
                    .labelled_by(label.id);
                let name = self.card_name.trim();
                (!name.is_empty() && (!nonland || mtg_cards::can_name_nonland_card(name)))
                    .then(|| ResolutionChoice::NameCard { name: name.into() })
            }
            ResolutionPrompt::SearchNameAndExile {
                player: owner,
                name: card_name,
                cards,
                candidates,
                scope,
                ..
            } => {
                use mtg_core::game::NamedSearchScope;
                let zone = match scope {
                    NamedSearchScope::All => "cards",
                    NamedSearchScope::HandAndGraveyard => "hand and graveyard",
                    NamedSearchScope::Library => "library",
                };
                ui.heading(format!("Search {}'s {zone}", player(*owner)));
                ui.label(format!(
                    "Exile any number of cards named {card_name}, including zero."
                ));
                self.selected.retain(|id| candidates.contains(id));
                for card in cards {
                    let label = format!("{} — {:?}", card.card, card.zone);
                    if candidates.contains(&card.id) {
                        let mut checked = self.selected.contains(&card.id);
                        if ui.checkbox(&mut checked, label).changed() {
                            if checked {
                                self.selected.push(card.id);
                            } else {
                                self.selected.retain(|id| *id != card.id);
                            }
                        }
                    } else {
                        ui.label(label);
                    }
                }
                Some(ResolutionChoice::ExileNamed {
                    cards: self.selected.clone(),
                })
            }
            ResolutionPrompt::RevealHandDiscardNonland {
                player: owner,
                cards,
                candidates,
                exclude_creatures,
                ..
            } => {
                ui.heading(format!("{}'s revealed hand", player(*owner)));
                for card in cards {
                    ui.label(&card.card);
                }
                let kind = if *exclude_creatures {
                    "noncreature, nonland"
                } else {
                    "nonland"
                };
                if candidates.is_empty() {
                    ui.label(format!("No {kind} card can be discarded."));
                    Some(ResolutionChoice::Discard { card: None })
                } else {
                    ui.label(format!("Choose one {kind} card to discard."));
                    for id in candidates {
                        ui.radio_value(&mut self.alternative, Some(*id), name(names, *id));
                    }
                    self.alternative
                        .filter(|id| candidates.contains(id))
                        .map(|id| ResolutionChoice::Discard { card: Some(id) })
                }
            }
            ResolutionPrompt::Surveil {
                cards, recoverable, ..
            } => {
                ui.heading("Surveil");
                ui.label("Select cards for your graveyard.");
                for id in recoverable {
                    ui.label(format!(
                        "{} goes to your hand if put into your graveyard this way.",
                        name(names, *id)
                    ));
                }
                let ids: Vec<_> = cards.iter().map(|c| c.id).collect();
                select(ui, &mut self.selected, &ids, names);
                let remaining: Vec<_> = ids
                    .iter()
                    .copied()
                    .filter(|id| !self.selected.contains(id))
                    .collect();
                let order = self.order.get_or_insert_with(|| remaining.clone());
                reconcile(order, &remaining);
                ui.label("Remaining cards, top first:");
                reorder(ui, order, names);
                Some(ResolutionChoice::Surveil {
                    graveyard: self.selected.clone(),
                    top: order.clone(),
                })
            }
            ResolutionPrompt::Scry { cards, .. } => {
                ui.heading("Scry");
                ui.label("Select cards to put on the bottom of your library.");
                let ids: Vec<_> = cards.iter().map(|card| card.id).collect();
                select(ui, &mut self.selected, &ids, names);
                let remaining: Vec<_> = ids
                    .into_iter()
                    .filter(|id| !self.selected.contains(id))
                    .collect();
                let top = self.order.get_or_insert_with(|| remaining.clone());
                reconcile(top, &remaining);
                ui.label("Top cards in draw order");
                reorder(ui, top, names);
                ui.label("Bottom cards in draw order");
                reorder(ui, &mut self.selected, names);
                Some(ResolutionChoice::Scry {
                    top: top.clone(),
                    bottom: self.selected.clone(),
                })
            }
            ResolutionPrompt::RevealTop {
                card,
                would_transform,
                ..
            } => {
                ui.heading("Top of your library");
                ui.label(&card.card);
                if let Some(intent) = submit(
                    ui,
                    if *would_transform {
                        "Reveal and transform"
                    } else {
                        "Reveal card"
                    },
                    Some(Action::Resolve {
                        choice: ResolutionChoice::RevealTop { reveal: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Keep private",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::RevealTop { reveal: false },
                    }),
                );
            }
            ResolutionPrompt::MayRevealTopToCounterSpell { spell, .. } => {
                ui.heading("Reveal the top card of your library?");
                if let Some(spell_name) = names.get(spell) {
                    ui.label(format!("Spell · {spell_name}"));
                }
                if let Some(intent) = submit(
                    ui,
                    "Reveal top card",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::RevealTop { reveal: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Decline reveal",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::RevealTop { reveal: false },
                    }),
                );
            }
            ResolutionPrompt::PayMana {
                cost,
                may_copy_spell,
                may_pay_for_effect,
                ..
            } => {
                ui.heading(if *may_copy_spell {
                    "Pay mana for the option to copy"
                } else if *may_pay_for_effect {
                    "Optional mana payment"
                } else {
                    "Pay to prevent the counter"
                });
                if let Some(intent) = announce_payment(
                    ui,
                    "Pay mana",
                    cost,
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PayMana {
                            payment: Some([0; 6]),
                        },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Decline payment",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PayMana { payment: None },
                    }),
                );
            }
            ResolutionPrompt::PayLife {
                amount, can_pay, ..
            } => {
                if let Some(intent) = submit(
                    ui,
                    &format!("Pay {amount} life"),
                    can_pay.then_some(Action::Resolve {
                        choice: ResolutionChoice::PayLife { pay: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Decline payment",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PayLife { pay: false },
                    }),
                );
            }
            ResolutionPrompt::PayEnergy {
                target,
                amount,
                available,
                ..
            } => {
                let creature = name(names, *target);
                ui.heading(format!("Keep {creature}?"));
                ui.label(format!("{available} energy available"));
                if let Some(intent) = submit(
                    ui,
                    &format!("Pay {amount} energy"),
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PayEnergy { pay: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    &format!("Sacrifice {creature}"),
                    Some(Action::Resolve {
                        choice: ResolutionChoice::PayEnergy { pay: false },
                    }),
                );
            }
            ResolutionPrompt::DiscardHand { cards, count, .. } => {
                ui.heading(format!("Discard {count} card(s)"));
                let ids: Vec<_> = cards.iter().map(|o| o.id).collect();
                select(ui, &mut self.selected, &ids, names);
                (self.selected.len() == *count).then(|| ResolutionChoice::DiscardCards {
                    cards: self.selected.clone(),
                })
            }
            ResolutionPrompt::SearchLibrary {
                cards,
                seen,
                may_decline,
                ..
            } => {
                ui.heading("Search library");
                if !seen.is_empty() {
                    ui.label("Cards seen");
                    for card in seen {
                        ui.label(&card.card);
                    }
                }
                if *may_decline && ui.button("Find no card").clicked() {
                    return Some(Intent::Submit(Response::Game(Action::Resolve {
                        choice: ResolutionChoice::SearchLibrary { card: None },
                    })));
                }
                let targets: Vec<_> = cards.iter().map(|c| Target::Object(c.id)).collect();
                target(ui, &mut self.board, &mut self.target, &targets, names);
                self.target.and_then(|t| {
                    if let Target::Object(id) = t
                        && targets.contains(&t)
                    {
                        Some(ResolutionChoice::SearchLibrary { card: Some(id) })
                    } else {
                        None
                    }
                })
            }
            ResolutionPrompt::MaySearchLand { .. } => {
                ui.heading("Search your library for a land with a basic land type?");
                if let Some(intent) = submit(
                    ui,
                    "Search library",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::MaySearchLand { search: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Decline search",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::MaySearchLand { search: false },
                    }),
                );
            }
            ResolutionPrompt::SearchLand { cards, seen, .. } => {
                ui.heading("Search library");
                if !seen.is_empty() {
                    ui.collapsing("Cards in search window", |ui| {
                        for card in seen {
                            ui.label(&card.card);
                        }
                    });
                }
                ui.radio_value(&mut self.target, None, "Find no card");
                let targets: Vec<_> = cards.iter().map(|c| Target::Object(c.id)).collect();
                target(ui, &mut self.board, &mut self.target, &targets, names);
                match self.target {
                    None => Some(ResolutionChoice::SearchLand { card: None }),
                    Some(target @ Target::Object(id)) if targets.contains(&target) => {
                        Some(ResolutionChoice::SearchLand { card: Some(id) })
                    }
                    _ => None,
                }
            }
            ResolutionPrompt::HandToTop {
                candidates, count, ..
            } => {
                ui.heading(format!("Put {count} cards on top"));
                select(ui, &mut self.selected, candidates, names);
                ui.label("Top first:");
                reorder(ui, &mut self.selected, names);
                (self.selected.len() == *count).then(|| ResolutionChoice::Order {
                    cards: self.selected.clone(),
                })
            }
            ResolutionPrompt::OrderTop { cards, .. } => {
                ui.heading("Order the top cards");
                ui.label("Top first:");
                let order = self
                    .order
                    .get_or_insert_with(|| cards.iter().map(|c| c.id).collect());
                reorder(ui, order, names);
                Some(ResolutionChoice::Order {
                    cards: order.clone(),
                })
            }
            ResolutionPrompt::Keep { cards, count, .. } => {
                ui.heading(format!("Put {count} cards into your hand"));
                let ids: Vec<_> = cards.iter().map(|c| c.id).collect();
                select(ui, &mut self.selected, &ids, names);
                let remaining: Vec<_> = ids
                    .iter()
                    .copied()
                    .filter(|id| !self.selected.contains(id))
                    .collect();
                let order = self.order.get_or_insert_with(|| remaining.clone());
                reconcile(order, &remaining);
                ui.label("Cards to bottom, top to bottom:");
                reorder(ui, order, names);
                (self.selected.len() == *count).then(|| ResolutionChoice::Keep {
                    hand: self.selected.clone(),
                    bottom: order.clone(),
                })
            }
            ResolutionPrompt::KeepOneAndGraveyard { cards, .. } => {
                ui.heading("Put one card into your hand");
                for card in cards {
                    ui.push_id(card.id.0, |ui| {
                        ui.radio_value(&mut self.target, Some(Target::Object(card.id)), &card.card);
                    });
                }
                let Some(Target::Object(card)) = self
                    .target
                    .filter(|target| cards.iter().any(|card| *target == Target::Object(card.id)))
                else {
                    return submit(ui, "Confirm choice", None);
                };
                let remaining: Vec<_> = cards
                    .iter()
                    .map(|c| c.id)
                    .filter(|id| *id != card)
                    .collect();
                let order = self.order.get_or_insert_with(|| remaining.clone());
                reconcile(order, &remaining);
                if !order.is_empty() {
                    ui.label("Cards to graveyard (last card on top)");
                    reorder(ui, order, names);
                }
                Some(ResolutionChoice::KeepOneAndGraveyard {
                    card,
                    graveyard: order.clone(),
                })
            }
            ResolutionPrompt::RevealAndKeep {
                cards, candidates, ..
            } => {
                ui.heading("You may reveal one card and put it into your hand");
                ui.label("Put the other cards on the bottom in random order.");
                ui.radio_value(&mut self.target, None, "Keep no card");
                for card in cards {
                    ui.add_enabled_ui(candidates.contains(&card.id), |ui| {
                        ui.radio_value(&mut self.target, Some(Target::Object(card.id)), &card.card);
                    });
                }
                match self.target {
                    None => Some(ResolutionChoice::RevealAndKeep { card: None }),
                    Some(Target::Object(id)) if candidates.contains(&id) => {
                        Some(ResolutionChoice::RevealAndKeep { card: Some(id) })
                    }
                    _ => None,
                }
            }
            ResolutionPrompt::Shuffle { .. } => {
                ui.heading("Shuffle your library?");
                if let Some(intent) = submit(
                    ui,
                    "Shuffle",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::Shuffle { shuffle: true },
                    }),
                ) {
                    return Some(intent);
                }
                return submit(
                    ui,
                    "Keep library order",
                    Some(Action::Resolve {
                        choice: ResolutionChoice::Shuffle { shuffle: false },
                    }),
                );
            }
        };
        submit(
            ui,
            "Confirm choice",
            action.map(|choice| Action::Resolve { choice }),
        )
    }
    fn turn(
        &mut self,
        ui: &mut Ui,
        p: &TurnPrompt,
        names: &BTreeMap<ObjectId, String>,
    ) -> Option<Intent> {
        match p {
            TurnPrompt::Attackers(p) => {
                ui.heading("Declare attackers");
                for id in &p.required {
                    if !self.selected.contains(id) {
                        self.selected.push(*id);
                    }
                }
                select(ui, &mut self.selected, &p.candidates, names);
                if !p.required.is_empty() {
                    ui.label("Highlighted requirements are enforced when you confirm.");
                    for id in &p.required {
                        ui.label(format!("Must attack: {}", name(names, *id)));
                    }
                }
                for id in &self.selected {
                    let destination = self
                        .attack_destinations
                        .entry(*id)
                        .or_insert(Target::Player(p.actor.opponent()));
                    if !p.destinations.contains(destination) {
                        *destination = Target::Player(p.actor.opponent());
                    }
                    let label = ui.label(format!("{} attacks", name(names, *id)));
                    egui::ComboBox::from_id_salt(("attack-destination", id.0))
                        .selected_text(target_name(names, *destination))
                        .show_ui(ui, |ui| {
                            for candidate in &p.destinations {
                                ui.selectable_value(
                                    destination,
                                    *candidate,
                                    target_name(names, *candidate),
                                );
                            }
                        })
                        .response
                        .labelled_by(label.id);
                }
                submit(
                    ui,
                    "Confirm attackers",
                    p.required
                        .iter()
                        .all(|id| self.selected.contains(id))
                        .then(|| {
                            let attacks: Vec<_> = self
                                .selected
                                .iter()
                                .map(|id| Attack {
                                    attacker: *id,
                                    destination: self.attack_destinations[id],
                                })
                                .collect();
                            if attacks
                                .iter()
                                .all(|a| a.destination == Target::Player(p.actor.opponent()))
                            {
                                Action::DeclareAttackers {
                                    attackers: self.selected.clone(),
                                }
                            } else {
                                Action::DeclareAttacks { attacks }
                            }
                        }),
                )
            }
            TurnPrompt::Blockers(p) => {
                ui.heading("Declare blockers");
                let mut sources = vec![];
                for pair in &p.legal_pairs {
                    if !sources.contains(&pair.blocker) {
                        sources.push(pair.blocker);
                    }
                }
                for source in sources {
                    let selected = self.blocks.entry(source).or_default();
                    ui.label(format!("{} blocks:", name(names, source)));
                    egui::ComboBox::from_id_salt(("block", source.0))
                        .selected_text(
                            selected
                                .map(|id| name(names, id))
                                .unwrap_or_else(|| "No block".into()),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(selected, None, "No block");
                            for pair in p.legal_pairs.iter().filter(|p| p.blocker == source) {
                                ui.selectable_value(
                                    selected,
                                    Some(pair.attacker),
                                    name(names, pair.attacker),
                                );
                            }
                        });
                }
                if !p.menace_attackers.is_empty() {
                    ui.label("Creatures with menace need at least two blockers.");
                }
                let blocks: Vec<_> = self
                    .blocks
                    .iter()
                    .filter_map(|(blocker, attacker)| {
                        attacker.map(|attacker| Block {
                            blocker: *blocker,
                            attacker,
                        })
                    })
                    .collect();
                let valid = p
                    .menace_attackers
                    .iter()
                    .all(|id| blocks.iter().filter(|b| b.attacker == *id).count() != 1);
                submit(
                    ui,
                    "Confirm blockers",
                    valid.then_some(Action::DeclareBlockers { blocks }),
                )
            }
            TurnPrompt::CombatDamage(p) => {
                ui.heading("Assign combat damage");
                let mut assignments = vec![];
                let mut valid = true;
                for source in &p.sources {
                    ui.label(format!(
                        "{}: {} damage",
                        name(names, source.source),
                        source.power
                    ));
                    let mut damage = vec![];
                    let mut total = 0u64;
                    for (i, recipient) in source.recipients.iter().enumerate() {
                        let n = self.amounts.entry((source.source, i)).or_default();
                        if source.recipients.len() == 1 {
                            *n = source.power;
                        }
                        ui.horizontal_wrapped(|ui| {
                            count_input(ui, target_name(names, *recipient), n, source.power);
                        });
                        total += u64::from(*n);
                        if *n > 0 {
                            damage.push(DamagePortion {
                                recipient: *recipient,
                                amount: *n,
                            });
                        }
                    }
                    if source.trample_to.is_some() {
                        ui.label("Assign lethal damage to blockers before trampling over; the engine checks combined assignments.");
                    }
                    valid &= total == u64::from(source.power);
                    assignments.push(DamageAssignment {
                        source: source.source,
                        damage,
                    });
                }
                submit(
                    ui,
                    "Confirm damage",
                    valid.then_some(Action::AssignCombatDamage { assignments }),
                )
            }
            TurnPrompt::Discard(p) => {
                ui.heading(format!("Discard {} cards", p.count));
                select(ui, &mut self.selected, &p.candidates, names);
                submit(
                    ui,
                    "Confirm discard",
                    (self.selected.len() == p.count).then(|| Action::Discard {
                        cards: self.selected.clone(),
                    }),
                )
            }
        }
    }
}
fn reconcile(order: &mut Vec<ObjectId>, candidates: &[ObjectId]) {
    order.retain(|id| candidates.contains(id));
    for id in candidates {
        if !order.contains(id) {
            order.push(*id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "gui-tests")]
    #[test]
    fn human_mana_color_choice_submits_the_selected_color() {
        use egui_kittest::{Harness, kittest::Queryable};
        for color in Color::ALL {
            let prompt = ResolutionPrompt::ChooseManaColor { actor: Player::One };
            let mut h = Harness::builder().build_ui_state(
                move |ui, state: &mut (Form, Option<Intent>)| {
                    if let Some(intent) = state.0.resolution(ui, &prompt, &BTreeMap::new()) {
                        state.1 = Some(intent);
                    }
                },
                (Form::default(), None),
            );
            h.run();
            assert!(h.state().1.is_none());
            h.get_by_label(&format!("{color:?}")).click();
            h.run();
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().1.take() else {
                panic!("no mana color submission");
            };
            assert_eq!(
                action,
                Action::Resolve {
                    choice: ResolutionChoice::ChooseManaColor { color },
                }
            );
        }
    }

    #[test]
    fn sourceless_radiation_has_a_human_readable_name() {
        assert_eq!(
            spell_name(&Spell {
                cost_choice: None,
                object: ObjectId(9),
                controller: Player::Two,
                kind: SpellKind::PlayerTrigger {
                    ability: PlayerTriggeredAbility::Radiation
                },
            }),
            "Radiation — triggered ability"
        );
    }
    #[cfg(feature = "gui-tests")]
    #[test]
    fn human_devour_accepts_empty_partial_and_multiple_selections() {
        use egui_kittest::{Harness, kittest::Queryable};
        for count in 0..=2 {
            let prompt = ResolutionPrompt::Devour(DevourPrompt {
                actor: Player::One,
                source: Some(ObjectId(3)),
                card: "Gluttonous Slime".into(),
                multiplier: 1,
                candidates: vec![ObjectId(1), ObjectId(2)],
            });
            let mut h = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
                move |ui, state: &mut (Form, Option<Intent>)| {
                    if let Some(intent) = state.0.resolution(
                        ui,
                        &prompt,
                        &[
                            (ObjectId(1), "Zulaport Cutthroat".into()),
                            (ObjectId(2), "Grizzly Bears".into()),
                        ]
                        .into(),
                    ) {
                        state.1 = Some(intent);
                    }
                },
                (Form::default(), None),
            );
            h.run();
            assert!(h.state().1.is_none());
            for label in ["Zulaport Cutthroat", "Grizzly Bears"]
                .into_iter()
                .take(count)
            {
                h.get_by_label(label).click();
                h.run();
            }
            h.get_by_label("Confirm choice").click();
            h.run();
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().1.take() else {
                panic!("no devour submission")
            };
            assert_eq!(
                action,
                Action::Resolve {
                    choice: ResolutionChoice::Devour {
                        creatures: [ObjectId(1), ObjectId(2)].into_iter().take(count).collect()
                    }
                }
            );
        }
    }
    #[cfg(feature = "gui-tests")]
    #[test]
    fn human_graveyard_return_offers_both_accept_and_decline() {
        use egui_kittest::{Harness, kittest::Queryable};
        for (label, expected) in [("Return to hand", true), ("Leave in graveyard", false)] {
            let prompt = ResolutionPrompt::ReturnSourceToHand {
                actor: Player::One,
                source: ObjectId(7),
            };
            let mut h = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
                move |ui, state: &mut (Form, Option<Intent>)| {
                    if let Some(intent) = state.0.resolution(
                        ui,
                        &prompt,
                        &[(ObjectId(7), "Infesting Radroach".into())].into(),
                    ) {
                        state.1 = Some(intent);
                    }
                },
                (Form::default(), None),
            );
            h.run();
            assert!(h.state().1.is_none());
            h.get_by_label(label).click();
            h.run();
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().1.take() else {
                panic!("no submitted choice")
            };
            assert_eq!(
                action,
                Action::Resolve {
                    choice: ResolutionChoice::ReturnSourceToHand {
                        return_card: expected
                    }
                }
            );
        }
    }
    #[cfg(feature = "gui-tests")]
    #[test]
    fn human_exile_permission_requires_one_card_and_submits_the_selected_identity() {
        use egui_kittest::{
            Harness,
            kittest::{NodeT, Queryable},
        };
        let defs = mtg_cards::turn_scenario_definitions();
        let game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20; 2],
                objects: ["Island", "Lightning Bolt"]
                    .into_iter()
                    .map(|card| SetupObject {
                        card: card.into(),
                        owner: Player::Two,
                        zone: mtg_core::Zone::Exile,
                    })
                    .collect(),
            },
        )
        .unwrap();
        let prompt = ResolutionPrompt::ExilePlayPermission {
            actor: Player::One,
            cards: game.observe(Player::One).state.public_objects,
        };
        let mut h = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
            move |ui, state: &mut (Form, Option<Intent>)| {
                if let Some(intent) = state.0.resolution(ui, &prompt, &BTreeMap::new()) {
                    state.1 = Some(intent);
                }
            },
            (Form::default(), None),
        );
        h.run();
        assert!(
            h.get_by_label("Confirm choice")
                .accesskit_node()
                .is_disabled()
        );
        h.get_by_label("Island").click();
        h.run();
        h.get_by_label("Lightning Bolt").click();
        h.run();
        h.get_by_label("Confirm choice").click();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().1.take() else {
            panic!("no choice submitted")
        };
        assert_eq!(
            action,
            Action::Resolve {
                choice: ResolutionChoice::ExilePlayPermission { card: ObjectId(2) }
            }
        );
    }
    #[cfg(feature = "gui-tests")]
    #[test]
    fn human_amass_requires_one_army_and_submits_the_selected_identity() {
        use egui_kittest::{
            Harness,
            kittest::{NodeT, Queryable},
        };
        let prompt = ResolutionPrompt::Amass {
            actor: Player::One,
            subtype: "Orc".into(),
            amount: 1,
            armies: vec![ObjectId(2), ObjectId(3)],
        };
        let names = BTreeMap::from([
            (ObjectId(2), "First Army".into()),
            (ObjectId(3), "Second Army".into()),
        ]);
        let mut h = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
            move |ui, state: &mut (Form, Option<Intent>)| {
                if let Some(intent) = state.0.resolution(ui, &prompt, &names) {
                    state.1 = Some(intent);
                }
            },
            (Form::default(), None),
        );
        h.run();
        assert!(
            h.get_by_label("Confirm choice")
                .accesskit_node()
                .is_disabled()
        );
        h.get_by_label("First Army").click();
        h.run();
        h.get_by_label("Second Army").click();
        h.run();
        h.get_by_label("Confirm choice").click();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().1.take() else {
            panic!("no submitted Army choice")
        };
        assert_eq!(
            action,
            Action::Resolve {
                choice: ResolutionChoice::Amass { army: ObjectId(3) }
            }
        );
    }
    #[cfg(feature = "gui-tests")]
    #[test]
    fn human_search_controls_allow_zero_or_only_selected_hidden_copies() {
        use egui_kittest::{Harness, kittest::Queryable};
        let case: mtg_replay::rules::Case = serde_json::from_str(include_str!(
            "../../../fixtures/surgical/surgicalPartial.json"
        ))
        .unwrap();
        let defs = mtg_cards::turn_scenario_definitions();
        for partial in [false, true] {
            let mut game =
                Game::with_turns_and_random(&defs, case.setup.as_ref().unwrap(), &[0, 0]).unwrap();
            for decision in &case.decisions[..3] {
                game.act(decision.actor, &decision.action).unwrap();
            }
            let prompt = game.resolution_prompt(Player::One).unwrap().unwrap();
            let mut h = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
                move |ui, state: &mut (Form, Option<Intent>)| {
                    if let Some(intent) = state.0.resolution(ui, &prompt, &BTreeMap::new()) {
                        state.1 = Some(intent);
                    }
                },
                (Form::default(), None),
            );
            h.run();
            assert!(h.query_by_label("Forest — Hand").is_some());
            if partial {
                h.get_by_label("Lightning Bolt — Hand").click();
                h.run();
                h.get_by_label("Lightning Bolt — Library").click();
                h.run();
            }
            h.get_by_label("Confirm choice").click();
            h.run();
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().1.take() else {
                panic!("no submitted search choice")
            };
            assert_eq!(
                action,
                Action::Resolve {
                    choice: ResolutionChoice::ExileNamed {
                        cards: if partial {
                            vec![ObjectId(4), ObjectId(5)]
                        } else {
                            vec![]
                        },
                    }
                }
            );
            game.act(Player::One, &action).unwrap();
            assert_eq!(
                game.observe(Player::One)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.owner == Player::Two
                        && o.zone == mtg_core::Zone::Graveyard
                        && o.card == "Lightning Bolt")
                    .count(),
                2
            );
        }
    }
    #[test]
    fn human_phyrexian_form_supports_mana_and_life_and_enforces_the_life_limit() {
        let cost = ManaCost {
            hybrid: [0; 10],
            phyrexian: [0, 0, 1, 0, 0],
            ..Default::default()
        };
        let defs = Definitions::from([
            (
                "spell".into(),
                Definition::Instant {
                    cost: cost.clone(),
                    effect: Effect::Damage { amount: 1 },
                },
            ),
            ("land".into(), Definition::BasicLand { mana: Mana::Black }),
        ]);
        for symbols in [0, 1] {
            let mut g = Game::new(
                &defs,
                &Setup {
                    active: Player::One,
                    life: [20, 20],
                    objects: vec![
                        SetupObject {
                            card: "spell".into(),
                            owner: Player::One,
                            zone: mtg_core::Zone::Hand,
                        },
                        SetupObject {
                            card: "land".into(),
                            owner: Player::One,
                            zone: mtg_core::Zone::Battlefield,
                        },
                    ],
                },
            )
            .unwrap();
            g.act(
                Player::One,
                &Action::TapLand {
                    source: ObjectId(2),
                    mana: Mana::Black,
                },
            )
            .unwrap();
            let prompt = g.cast_prompt(Player::One, ObjectId(1)).unwrap();
            let mut form = Form {
                life_for: Some(cost.clone()),
                life_symbols: [0, 0, symbols, 0, 0],
                ..Default::default()
            };
            let context = egui::Context::default();
            let mut selected = None;
            let output = context.run_ui(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    selected = form.payment(
                        ui,
                        &cost,
                        prompt.available,
                        Some(true),
                        (None, &ManaCost::default(), prompt.phyrexian.as_ref()),
                        &BTreeMap::new(),
                    );
                });
            });
            output.drop_without_applying_deltas();
            g.act(
                Player::One,
                &Action::CastPaid {
                    spell: ObjectId(1),
                    target: Target::Player(Player::Two),
                    payment: selected.take().unwrap(),
                },
            )
            .unwrap();
            assert_eq!(
                g.observe(Player::One).state.life[0],
                20 - 2 * i32::from(symbols)
            );
            form.life_symbols = [0, 0, 1, 0, 0];
            let output = context.run_ui(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    selected = form.payment(
                        ui,
                        &cost,
                        prompt.available,
                        Some(true),
                        (
                            None,
                            &ManaCost::default(),
                            Some(&PhyrexianPrompt {
                                maximum_life_symbols: 0,
                            }),
                        ),
                        &BTreeMap::new(),
                    );
                });
            });
            output.drop_without_applying_deltas();
            assert!(selected.is_none());
        }
    }
    #[test]
    fn hybrid_form_accepts_all_splits_and_rejects_wrong_colors() {
        let mut cost = ManaCost {
            generic: 2,
            ..Default::default()
        };
        cost.hybrid[3] = 3;
        let context = egui::Context::default();
        let available = [5; 6];
        let render = |form: &mut Form| {
            let mut result = None;
            let output = context.run_ui(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    result = form.mana(ui, &cost, available);
                });
            });
            output.drop_without_applying_deltas();
            result
        };
        let mut form = Form::default();
        assert_eq!(
            cost.validate_mana_payment(render(&mut form).unwrap(), available),
            Ok(())
        );
        for white in 0..=3 {
            form.payment = [white, 2, 0, 0, 3 - white, 0];
            assert_eq!(render(&mut form), Some(form.payment));
        }
        for payment in [[2, 3, 0, 0, 0, 0], [3, 3, 0, 0, 0, 0], [0, 5, 0, 0, 0, 0]] {
            form.payment = payment;
            assert_eq!(render(&mut form), None);
        }
    }
}
