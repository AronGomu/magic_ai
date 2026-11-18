//! Source-aware hexproof and shroud. These are targeting restrictions only:
//! no damage prevention, attachment prohibition or other protection semantics.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetingRestriction {
    Shroud,
    Hexproof,
    /// Any overlapping source color qualifies; an empty set restricts no colors.
    HexproofFromColors(BTreeSet<Color>),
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
    let printed = match target {
        Target::Object(id) if continuous::printed_abilities(defs, &s.state, id) => {
            defs.targeting_restrictions(&s.state.objects[&id].card)
        }
        Target::Object(_) => &[],
        Target::Player(_) => &[],
    };
    printed
        .iter()
        .chain(
            s.targeting_grants
                .iter()
                .filter(|g| g.target == target)
                .map(|g| &g.restriction),
        )
        .all(|restriction| match restriction {
            TargetingRestriction::Shroud => false,
            TargetingRestriction::Hexproof => source.controller == controller,
            TargetingRestriction::HexproofFromColors(colors) => {
                source.controller == controller || colors.is_disjoint(&source.colors)
            }
        })
}
pub(super) fn grant(
    s: &mut Snapshot,
    actor: Player,
    restriction: TargetingRestriction,
    player: bool,
    permanents: bool,
) {
    let targets: Vec<_> = player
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
        if !s.targeting_grants.contains(&grant) {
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
