//! Source-aware targeting, color protection, and target-event triggers.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetingRestriction {
    Shroud,
    Hexproof,
    /// Any overlapping source color qualifies; an empty set restricts no colors.
    HexproofFromColors(BTreeSet<Color>),
    ProtectionFromColors(BTreeSet<Color>),
    /// Trigger when targeted by an opponent. The payment is generic mana.
    Ward {
        amount: u16,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetingGrant {
    pub target: Target,
    pub restriction: TargetingRestriction,
}

pub(super) struct Source {
    controller: Player,
    colors: BTreeSet<Color>,
}
impl Source {
    pub(super) fn card(defs: &Definitions, controller: Player, card: &str) -> Self {
        Self {
            controller,
            colors: defs.colors(card),
        }
    }
    pub(super) fn object(
        defs: &Definitions,
        s: &Snapshot,
        controller: Player,
        id: ObjectId,
    ) -> Self {
        Self {
            controller,
            colors: continuous::colors(defs, &s.state, id),
        }
    }
    pub(super) fn stack(defs: &Definitions, s: &Snapshot, spell: &Spell) -> Self {
        match &spell.kind {
            SpellKind::PendingTargetedTrigger {
                source,
                source_card,
                ..
            }
            | SpellKind::TargetedTrigger {
                source,
                source_card,
                ..
            }
            | SpellKind::TriggeredAbility {
                source,
                source_card,
                ..
            }
            | SpellKind::TargetedAbility {
                source,
                source_card,
                ..
            }
            | SpellKind::Ability {
                source,
                source_card,
                ..
            } => {
                if s.state.objects.contains_key(source) {
                    Self::object(defs, s, spell.controller, *source)
                } else if let Some(last_known) = s.departed_damage_sources.get(source) {
                    Self {
                        controller: spell.controller,
                        colors: last_known.colors.clone(),
                    }
                } else {
                    Self::card(defs, spell.controller, source_card)
                }
            }
            SpellKind::PlayerTrigger { .. } => Self {
                controller: spell.controller,
                colors: BTreeSet::new(),
            },
            _ => Self::object(defs, s, spell.controller, spell.object),
        }
    }
}
fn controller(s: &Snapshot, target: Target) -> Option<Player> {
    match target {
        Target::Player(p) => Some(p),
        Target::Object(id) => s
            .state
            .objects
            .get(&id)
            .filter(|o| o.zone == Zone::Battlefield)
            .map(|o| o.controller),
    }
}
pub(super) fn permits(defs: &Definitions, s: &Snapshot, source: &Source, target: Target) -> bool {
    let Some(controller) = controller(s, target) else {
        return true;
    };
    restrictions(defs, s, target).all(|restriction| match restriction {
        TargetingRestriction::Shroud => false,
        TargetingRestriction::Hexproof => source.controller == controller,
        TargetingRestriction::HexproofFromColors(colors) => {
            source.controller == controller || colors.is_disjoint(&source.colors)
        }
        TargetingRestriction::ProtectionFromColors(colors) => colors.is_disjoint(&source.colors),
        TargetingRestriction::Ward { .. } => true,
    })
}

fn restrictions<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    target: Target,
) -> impl Iterator<Item = &'a TargetingRestriction> {
    let current = controller(s, target).is_some();
    let printed = match target {
        Target::Object(id) if current && continuous::printed_abilities(defs, &s.state, id) => {
            defs.targeting_restrictions(&s.state.objects[&id].card)
        }
        Target::Object(_) => &[],
        Target::Player(_) => &[],
    };
    printed.iter().chain(
        s.targeting_grants
            .iter()
            .filter(move |g| current && g.target == target)
            .map(|g| &g.restriction),
    )
}

pub(super) fn protections<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    target: Target,
    colors: &'a BTreeSet<Color>,
) -> impl Iterator<Item = Color> {
    colors.iter().copied().filter(move |color| {
        restrictions(defs, s, target).any(|restriction| {
            matches!(restriction, TargetingRestriction::ProtectionFromColors(from) if from.contains(color))
        })
    })
}

pub(super) struct Ward {
    source: ObjectId,
    source_card: String,
    controller: Player,
    amount: u16,
}

/// Capture the abilities when targets are chosen, before costs alter the board.
pub(super) fn wards(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    targets: impl IntoIterator<Item = Target>,
) -> Vec<Ward> {
    let mut seen = BTreeSet::new();
    let mut wards = Vec::new();
    for target in targets {
        let Target::Object(source) = target else {
            continue;
        };
        if !seen.insert(source) || controller(s, target) != Some(actor.opponent()) {
            continue;
        }
        for restriction in restrictions(defs, s, target) {
            if let TargetingRestriction::Ward { amount } = restriction {
                wards.push(Ward {
                    source,
                    source_card: s.state.objects[&source].card.clone(),
                    controller: actor.opponent(),
                    amount: *amount,
                });
            }
        }
    }
    wards
}

pub(super) fn stack(s: &mut Snapshot, spell: Spell, wards: Vec<Ward>) -> Result<(), Error> {
    let target = spell.object;
    let payer = spell.controller;
    let is_trigger = spell.kind.is_triggered_ability();
    s.stack.push(spell);
    for ward in wards {
        let trigger = triggers::new_trigger(
            s,
            ward.source,
            ward.source_card,
            ward.controller,
            vec![Instruction::Ward {
                target,
                payer,
                amount: ward.amount,
            }],
        )?;
        // Ward caused by choosing a trigger's targets goes on the stack
        // after all triggers in the current APNAP batch (CR 603.3b).
        if is_trigger {
            s.next_trigger_batch.push(trigger);
        } else {
            s.waiting_triggers.push(trigger);
        }
    }
    Ok(())
}
pub(super) fn grant(
    s: &mut Snapshot,
    actor: Player,
    restriction: TargetingRestriction,
    player: bool,
    permanents: bool,
) {
    let targets: Vec<_> = (player && !matches!(restriction, TargetingRestriction::Ward { .. }))
        .then_some(Target::Player(actor))
        .into_iter()
        .chain(
            s.state
                .objects
                .values()
                .filter(|o| permanents && o.zone == Zone::Battlefield && o.controller == actor)
                .map(|o| Target::Object(o.id)),
        )
        .collect();
    for target in targets {
        let grant = TargetingGrant {
            target,
            restriction: restriction.clone(),
        };
        if matches!(grant.restriction, TargetingRestriction::Ward { .. })
            || !s.targeting_grants.contains(&grant)
        {
            s.targeting_grants.push(grant);
        }
    }
}
pub(super) fn visible(defs: &Definitions, s: &Snapshot) -> Vec<TargetingGrant> {
    let mut result: Vec<_> = s
        .targeting_grants
        .iter()
        .filter(|g| controller(s, g.target).is_some())
        .cloned()
        .collect();
    for o in s.state.objects.values().filter(|o| {
        o.zone == Zone::Battlefield && continuous::printed_abilities(defs, &s.state, o.id)
    }) {
        result.extend(
            defs.targeting_restrictions(&o.card)
                .iter()
                .cloned()
                .map(|restriction| TargetingGrant {
                    target: Target::Object(o.id),
                    restriction,
                }),
        );
    }
    result
}

#[cfg(test)]
#[path = "targeting_tests.rs"]
mod tests;
