//! Copies placed directly on the stack, including replicate (CR 707.10).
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

pub(super) fn ability(s: &Snapshot, id: ObjectId) -> Option<(&Spell, &str)> {
    let item = s.stack.iter().find(|item| item.object == id)?;
    let card = match &item.kind {
        SpellKind::Ability { source_card, .. }
        | SpellKind::TargetedAbility { source_card, .. }
        | SpellKind::LinkedGraveyardExile { source_card, .. }
        | SpellKind::TriggeredAbility { source_card, .. }
        | SpellKind::TargetedTrigger { source_card, .. } => source_card,
        _ => return None,
    };
    Some((item, card))
}

pub(super) fn single_target(kind: &SpellKind) -> Option<(&Effect, Target)> {
    match kind {
        SpellKind::Targeted { effect, target }
        | SpellKind::Modal { effect, target, .. }
        | SpellKind::ReplicatedTargeted { effect, target, .. }
        | SpellKind::TargetedAbility { effect, target, .. }
        | SpellKind::TargetedTrigger {
            effect,
            target: Some(target),
            ..
        } => Some((effect, *target)),
        _ => None,
    }
}

pub(super) fn source(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    original: &Spell,
    card: &str,
) -> targeting::Source {
    if original.kind.is_ability() {
        let mut source = targeting::Source::stack(defs, s, original);
        source.controller = actor;
        source
    } else {
        // Fixed effects on the original spell's identity do not apply to its copy.
        targeting::Source::card(defs, actor, card)
    }
}

pub(super) fn permits_retarget(
    s: &Snapshot,
    original: &Spell,
    actor: Player,
    effect: &Effect,
    target: Target,
) -> bool {
    if !original.kind.is_ability() {
        return true;
    }
    match (effect, target) {
        (Effect::Equip | Effect::Fortify, Target::Object(id)) => s
            .state
            .objects
            .get(&id)
            .is_some_and(|o| o.controller == actor),
        _ => {
            !original.kind.is_triggered_ability()
                || triggers::permits_target(s, actor, effect, target)
        }
    }
}

pub(super) fn can_retarget(kind: &SpellKind) -> bool {
    single_target(kind).is_some()
        || matches!(kind, SpellKind::DividedCreatureDamage { assignments } if !assignments.is_empty())
        || matches!(kind, SpellKind::ModalDamage { targets, .. } if !targets.is_empty())
        || matches!(kind, SpellKind::Modes { modes } if modes.iter().any(|mode| !mode.targets.is_empty()))
        || matches!(kind, SpellKind::LinkedGraveyardExile { cards, .. } if !cards.is_empty())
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
    Modal(&'a [Option<Target>]),
    Graveyard(&'a [Option<ObjectId>]),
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
    let source = source(defs, s, actor, original, card);
    let mut kind = original.kind.clone();
    match (&mut kind, new_targets) {
        (_, NewTargets::Keep) => {}
        (
            SpellKind::Targeted { effect, target }
            | SpellKind::Modal { effect, target, .. }
            | SpellKind::ReplicatedTargeted { effect, target, .. }
            | SpellKind::TargetedAbility { effect, target, .. }
            | SpellKind::TargetedTrigger {
                effect,
                target: Some(target),
                ..
            },
            NewTargets::Single(new),
        ) => {
            if !spell_target(defs, s, &source, effect, new)
                || !permits_retarget(s, original, actor, effect, new)
            {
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
        (
            SpellKind::ModalDamage {
                targets, amount, ..
            },
            NewTargets::Modal(replacements),
        ) => {
            if targets.len() != replacements.len() {
                return Err(Error::Choice);
            }
            let effect = Effect::Damage { amount: *amount };
            let mut seen = BTreeSet::new();
            for (target, replacement) in targets.iter_mut().zip(replacements) {
                if let Some(new) = replacement {
                    if !spell_target(defs, s, &source, &effect, *new) {
                        return Err(Error::Target);
                    }
                    *target = *new;
                }
                if !seen.insert(*target) {
                    return Err(Error::Target);
                }
            }
        }
        (SpellKind::Modes { modes }, NewTargets::Modal(replacements)) => {
            if replacements.len() != modes.iter().map(|mode| mode.targets.len()).sum::<usize>() {
                return Err(Error::Choice);
            }
            let mut replacements = replacements.iter();
            for mode in modes {
                let mut seen = BTreeSet::new();
                for target in &mut mode.targets {
                    if let Some(new) = *replacements.next().unwrap() {
                        if !spell_target(defs, s, &source, &mode.effect, new) {
                            return Err(Error::Target);
                        }
                        *target = new;
                    }
                    if !seen.insert(*target) {
                        return Err(Error::Target);
                    }
                }
                if !casting::mode_target_shape(&mode.effect, &mode.targets) {
                    return Err(Error::Target);
                }
            }
        }
        (
            SpellKind::LinkedGraveyardExile { link, cards, .. },
            NewTargets::Graveyard(replacements),
        ) => {
            let legal = artifacts::same_graveyard_targets(defs, s, &source, *link, cards.len());
            if !legal.accepts_replacements(cards, replacements) {
                return Err(Error::Target);
            }
            for (card, replacement) in cards.iter_mut().zip(replacements) {
                if let Some(id) = replacement {
                    *card = *id;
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
        SpellKind::ModalDamage { targets, .. } => targets.clone(),
        SpellKind::Modes { modes } => modes
            .iter()
            .flat_map(|mode| mode.targets.iter().copied())
            .collect(),
        SpellKind::LinkedGraveyardExile { cards, .. } => {
            cards.iter().map(|&id| Target::Object(id)).collect()
        }
        SpellKind::Instructions { .. }
        | SpellKind::ModalInstructions { .. }
        | SpellKind::Tiered { .. }
        | SpellKind::Ability { .. }
        | SpellKind::TriggeredAbility { .. }
        | SpellKind::TargetedTrigger { target: None, .. } => vec![],
        _ => vec![single_target(&kind).ok_or(Error::IllegalObject)?.1],
    };
    let wards = targeting::wards(defs, s, actor, targets);
    let object = if kind.is_ability() {
        // Like an ordinary ability, the copy exists only as a stack entry.
        // The cloned kind keeps the original source identity and announcement.
        let id = ObjectId(s.state.next_id);
        s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
        id
    } else {
        let id = s
            .state
            .insert(card.into(), actor, Zone::Stack)
            .map_err(|_| Error::Capacity)?;
        s.state.objects.get_mut(&id).unwrap().spell_copy = true;
        id
    };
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
