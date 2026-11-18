//! Damage prevention boundary shared by spells, instructions and combat.
//! All supported preventions prevent the entire event; no ordering decision can
//! change that result. Partial shields/redirection require the shared journal.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePrevention {
    pub target: Target,
    pub from_colors: Option<BTreeSet<Color>>,
}

pub(super) struct Source {
    colors: BTreeSet<Color>,
}
impl Source {
    pub(super) fn object(defs: &Definitions, s: &Snapshot, id: ObjectId) -> Self {
        Self {
            colors: continuous::colors(defs, &s.state, id),
        }
    }
    pub(super) fn spell(defs: &Definitions, s: &Snapshot, spell: &Spell) -> Self {
        let id = spell.kind.source().unwrap_or(spell.object);
        if s.state.objects.contains_key(&id) {
            return Self::object(defs, s, id);
        }
        // Printed fallback for departed ability sources. Full LKI continuous
        // colors are deliberately not claimed by this bounded implementation.
        let card = match &spell.kind {
            SpellKind::Ability { source_card, .. }
            | SpellKind::TargetedAbility { source_card, .. }
            | SpellKind::TriggeredAbility { source_card, .. }
            | SpellKind::TargetedTrigger { source_card, .. }
            | SpellKind::PendingTargetedTrigger { source_card, .. } => source_card,
            _ => {
                return Self {
                    colors: BTreeSet::new(),
                };
            }
        };
        Self {
            colors: defs.colors(card),
        }
    }
}
pub(super) fn prevents(defs: &Definitions, s: &Snapshot, source: &Source, target: Target) -> bool {
    let abilities = |id| continuous::printed_abilities(defs, &s.state, id);
    if s.state.objects.values().any(|o| {
        o.zone == Zone::Battlefield
            && abilities(o.id)
            && defs[&o.card]
                .static_abilities()
                .is_some_and(|a| a.contains(&StaticAbility::DamageCantBePrevented))
    }) {
        return false;
    }
    if s.damage_prevention.iter().any(|p| {
        p.target == target
            && p.from_colors
                .as_ref()
                .is_none_or(|colors| !colors.is_disjoint(&source.colors))
    }) {
        return true;
    }
    if let Target::Object(id) = target
        && let Some(o) = s.state.objects.get(&id)
        && o.zone == Zone::Battlefield
        && abilities(id)
        && let Some(rules) = defs[&o.card].static_abilities()
    {
        return rules.iter().any(|rule| matches!(rule, StaticAbility::PreventDamageFromColor(color) if source.colors.contains(color)));
    }
    false
}
