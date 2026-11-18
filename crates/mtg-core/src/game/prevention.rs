//! Plan damage replacements before committing any part of a simultaneous event.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePrevention {
    pub target: Target,
    pub from_colors: Option<BTreeSet<Color>>,
}

pub(super) struct Source {
    object: ObjectId,
    colors: BTreeSet<Color>,
}
impl Source {
    pub(super) fn object(defs: &Definitions, s: &Snapshot, id: ObjectId) -> Self {
        Self {
            object: id,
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
                    object: id,
                    colors: BTreeSet::new(),
                };
            }
        };
        Self {
            object: id,
            colors: defs.colors(card),
        }
    }
}
pub(super) struct Damage<'a> {
    pub source: &'a Source,
    pub target: Target,
    pub amount: u32,
}

#[derive(Clone, Copy)]
enum Adjustment {
    PreventAll,
    Prevent(u16),
    Double,
}
impl Adjustment {
    fn description(self) -> String {
        match self {
            Self::PreventAll => "Prevent all damage".into(),
            Self::Prevent(amount) => format!("Prevent {amount} damage"),
            Self::Double => "Double damage".into(),
        }
    }
}

pub(super) fn plan(
    defs: &Definitions,
    s: &mut Snapshot,
    events: &[Damage<'_>],
) -> Result<Vec<u32>, Error> {
    let mut order = vec![];
    for (index, event) in events.iter().enumerate() {
        if event.amount == 0 {
            continue;
        }
        let actor = match event.target {
            Target::Player(player) => player,
            Target::Object(id) => {
                s.state
                    .objects
                    .get(&id)
                    .filter(|o| o.zone == Zone::Battlefield)
                    .ok_or(Error::Target)?
                    .controller
            }
        };
        order.push((index, actor));
    }
    order.sort_by_key(|(_, actor)| *actor != s.active);
    let mut amounts = vec![0; events.len()];
    for (index, actor) in order {
        amounts[index] = replace(defs, s, actor, &events[index])?;
    }
    Ok(amounts)
}

fn replace(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    event: &Damage<'_>,
) -> Result<u32, Error> {
    let mut effects = BTreeMap::new();
    let mut bypass = false;
    for (o, id, rule) in zones::static_replacements(defs, s) {
        let adjustment = match rule {
            StaticAbility::DamageCantBePrevented => {
                bypass = true;
                continue;
            }
            StaticAbility::DoubleDamage => Adjustment::Double,
            StaticAbility::PreventDamageFromColor(color)
                if event.target == Target::Object(o.id) && event.source.colors.contains(&color) =>
            {
                Adjustment::PreventAll
            }
            StaticAbility::PreventDamageToThis { amount }
                if event.target == Target::Object(o.id) && amount > 0 =>
            {
                Adjustment::Prevent(amount)
            }
            _ => continue,
        };
        effects.insert(
            id,
            (
                zones::option(id, &o.card, adjustment.description()),
                adjustment,
            ),
        );
    }
    if bypass {
        effects.retain(|_, (_, adjustment)| matches!(adjustment, Adjustment::Double));
    } else if let Target::Object(target) = event.target {
        for (ability, p) in s.damage_prevention.iter().enumerate() {
            if p.target == event.target
                && p.from_colors
                    .as_ref()
                    .is_none_or(|colors| !colors.is_disjoint(&event.source.colors))
            {
                let id = ReplacementId {
                    source: target,
                    ability,
                    temporary: true,
                };
                let adjustment = Adjustment::PreventAll;
                effects.insert(
                    id,
                    (
                        zones::option(
                            id,
                            &s.state.objects[&target].card,
                            "Prevent all damage this turn",
                        ),
                        adjustment,
                    ),
                );
            }
        }
    }
    let mut amount = event.amount;
    // Each effect can modify this event once. A zero amount ends the event.
    while amount > 0 && !effects.is_empty() {
        let prompt = ReplacementEvent::Damage {
            damage: DamageEvent {
                source: event.source.object,
                target: event.target,
                amount,
            },
        };
        let options = effects.values().map(|(option, _)| option.clone()).collect();
        let chosen = zones::choose(s, actor, prompt, options)?.unwrap();
        let (_, adjustment) = effects.remove(&chosen).unwrap();
        amount = match adjustment {
            Adjustment::PreventAll => 0,
            Adjustment::Prevent(n) => amount.saturating_sub(n.into()),
            Adjustment::Double => amount.checked_mul(2).ok_or(Error::Capacity)?,
        };
    }
    Ok(amount)
}
