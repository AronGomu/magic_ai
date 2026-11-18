//! Copies placed on the stack by effects, including replicate (CR 707.10).
use super::*;

pub(super) fn instant_or_sorcery<'a>(
    defs: &Definitions,
    s: &'a Snapshot,
    id: ObjectId,
) -> Option<(&'a Spell, &'a str)> {
    let object = s.state.objects.get(&id)?;
    let spell = s.stack.iter().find(|spell| spell.object == id)?;
    let types = defs[&object.card].card_types();
    (object.zone == Zone::Stack
        && !spell.kind.is_ability()
        && (types.contains(&CardType::Instant) || types.contains(&CardType::Sorcery)))
    .then_some((spell, &object.card))
}

pub(super) fn single_target(kind: &SpellKind) -> Option<(&Effect, Target)> {
    match kind {
        SpellKind::Targeted { effect, target }
        | SpellKind::Modal { effect, target, .. }
        | SpellKind::ReplicatedTargeted { effect, target, .. } => Some((effect, *target)),
        _ => None,
    }
}

pub(super) fn can_retarget(kind: &SpellKind) -> bool {
    single_target(kind).is_some()
        || matches!(kind, SpellKind::DividedCreatureDamage { assignments } if !assignments.is_empty())
}

pub(super) fn divided_candidates(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
) -> Vec<ObjectId> {
    s.state
        .objects
        .keys()
        .copied()
        .filter(|id| legal_divided_target(defs, s, source, *id))
        .collect()
}

fn legal_divided_target(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    id: ObjectId,
) -> bool {
    spell_target(
        defs,
        s,
        source,
        &Effect::DamageCreature { amount: 1 },
        Target::Object(id),
    )
}

pub(super) enum NewTargets<'a> {
    Keep,
    Single(Target),
    Divided(&'a [Option<ObjectId>]),
}

pub(super) fn copy_single(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    original: &Spell,
    card: &str,
    target: Option<Target>,
) -> Result<(), Error> {
    single_target(&original.kind).ok_or(Error::Choice)?;
    place(
        defs,
        s,
        actor,
        original,
        card,
        target.map_or(NewTargets::Keep, NewTargets::Single),
    )
}

pub(super) fn place(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    original: &Spell,
    card: &str,
    new_targets: NewTargets<'_>,
) -> Result<(), Error> {
    // The copy uses the printed qualities of the captured spell and its new
    // controller. Fixed effects on the original identity do not apply to it.
    let source = targeting::Source::card(defs, actor, card);
    let mut kind = original.kind.clone();
    match (&mut kind, new_targets) {
        (_, NewTargets::Keep) => {}
        (
            SpellKind::Targeted { effect, target }
            | SpellKind::Modal { effect, target, .. }
            | SpellKind::ReplicatedTargeted { effect, target, .. },
            NewTargets::Single(new),
        ) => {
            if !spell_target(defs, s, &source, effect, new) {
                return Err(Error::Target);
            }
            *target = new;
        }
        (SpellKind::DividedCreatureDamage { assignments }, NewTargets::Divided(targets)) => {
            if targets.len() != assignments.len() {
                return Err(Error::Choice);
            }
            let mut seen = BTreeSet::new();
            for (assignment, new) in assignments.iter_mut().zip(targets) {
                if let Some(id) = new {
                    if !legal_divided_target(defs, s, &source, *id) {
                        return Err(Error::Target);
                    }
                    assignment.target = *id;
                }
                if !seen.insert(assignment.target) {
                    return Err(Error::Target);
                }
            }
        }
        _ => return Err(Error::Choice),
    }

    let targets: Vec<_> = match &kind {
        SpellKind::DividedCreatureDamage { assignments } => assignments
            .iter()
            .map(|assignment| Target::Object(assignment.target))
            .collect(),
        SpellKind::Instructions { .. } => vec![],
        _ => vec![single_target(&kind).ok_or(Error::IllegalObject)?.1],
    };
    let wards = targeting::wards(defs, s, actor, targets);
    // An independent spell, with no physical card and no cast event.
    let object = s
        .state
        .insert(card.into(), actor, Zone::Stack)
        .map_err(|_| Error::Capacity)?;
    s.state.objects.get_mut(&object).unwrap().spell_copy = true;
    targeting::stack(
        s,
        Spell {
            object,
            controller: actor,
            kind,
            cost_choice: original.cost_choice.clone(),
        },
        wards,
    )
}
