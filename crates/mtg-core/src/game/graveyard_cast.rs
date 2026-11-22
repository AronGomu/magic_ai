//! A casting permission that lasts only while an ability is resolving.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraveyardCastOption {
    pub card: ObjectId,
    pub options: ResolutionCastOptions,
}

/// CR 400.7h links the resulting stack identity to the resolving cast effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellGraveyardExile {
    pub source: ObjectId,
    pub source_card: String,
}

fn owned_card(s: &Snapshot, actor: Player, card: ObjectId) -> bool {
    s.state.objects.get(&card).is_some_and(|object| {
        object.zone == Zone::Graveyard && object.owner == actor && object.is_card()
    })
}

pub(super) fn in_window(s: &Snapshot, actor: Player, card: ObjectId) -> bool {
    resolution::permits_graveyard_cast(s, actor) && owned_card(s, actor, card)
}

fn spell_type(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
    face: Option<spell_costs::AlternateCharacteristics<'_>>,
) -> Result<bool, Error> {
    let types = spell_costs::announced_types(defs, s, actor, card, face)?;
    Ok([CardType::Artifact, CardType::Instant, CardType::Sorcery]
        .iter()
        .any(|kind| types.contains(kind)))
}

pub(super) fn permits(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
    face: Option<spell_costs::AlternateCharacteristics<'_>>,
) -> Result<bool, Error> {
    if !in_window(s, actor, card) {
        return Ok(false);
    }
    spell_type(defs, s, actor, card, face)
}

pub(super) fn has_eligible_card(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
) -> Result<bool, Error> {
    if prohibitions::check_cast(defs, s, Zone::Graveyard).is_err() {
        return Ok(false);
    }
    for object in s.state.objects.values() {
        if !owned_card(s, actor, object.id) {
            continue;
        }
        if spell_type(defs, s, actor, object.id, None)? {
            return Ok(true);
        }
        if let Some(name) = defs.adventure(&object.card)
            && spell_type(
                defs,
                s,
                actor,
                object.id,
                Some(spell_costs::AlternateCharacteristics::Adventure(name)),
            )?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn options(game: &Game<'_>, actor: Player, staged: bool) -> Vec<GraveyardCastOption> {
    game.snapshot
        .state
        .objects
        .keys()
        .copied()
        .filter(|&card| owned_card(&game.snapshot, actor, card))
        .flat_map(|card| {
            let ordinary = card_copy::options_in_window(game, actor, card, staged);
            let creature = game
                .creature_cast_prompt_in_window(actor, card, staged)
                .ok()
                // Variable creature spells already use the untargeted cast form.
                .filter(|prompt| prompt.x.is_none())
                .map(ResolutionCastOptions::Creature);
            ordinary
                .into_iter()
                .chain(creature)
                .map(move |options| GraveyardCastOption { card, options })
        })
        .collect()
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    action: &Action,
) -> Result<(), Error> {
    let card = match action {
        Action::Cast { spell, .. }
        | Action::CastPaid { spell, .. }
        | Action::CastWithGift { spell, .. }
        | Action::CastKicked { spell, .. }
        | Action::CastAlternative { spell, .. }
        | Action::CastMode { spell, .. }
        | Action::CastModeWithTargets { spell, .. }
        | Action::CastModes { spell, .. }
        | Action::CastTiered { spell, .. }
        | Action::CastSplit { spell, .. }
        | Action::CastDividedDamage { spell, .. }
        | Action::CastReplicate { spell, .. }
        | Action::CastSpell { spell, .. }
        | Action::CastSpellPaid { spell, .. }
        | Action::CastSpellWithX { spell, .. }
        | Action::CastCreature { spell, .. }
        | Action::CastCreatureWithDelve { spell, .. }
        | Action::CastCreatureWithConvoke { spell, .. }
            if in_window(s, actor, *spell) =>
        {
            *spell
        }
        _ => return Err(Error::Choice),
    };
    let (source, source_card) = triggers::origin(s, &s.resolving.as_ref().unwrap().spell)?;
    casting::announce(defs, s, actor, action)?;
    debug_assert!(!s.state.objects.contains_key(&card));
    let spell = s
        .stack
        .last()
        .expect("announcement put a spell on the stack")
        .object;
    if characteristics::is_instant_or_sorcery(defs, &s.state, spell) {
        s.spell_graveyard_exile.insert(
            spell,
            SpellGraveyardExile {
                source,
                source_card,
            },
        );
    }
    Ok(())
}
