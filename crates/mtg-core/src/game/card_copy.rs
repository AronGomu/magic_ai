//! A temporary card and its identity-bound casting window (CR 707.12).
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardCopyZone {
    Graveyard,
    Exile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionCastOptions {
    Targeted(CastPrompt),
    Modal(Vec<(ModeOption, CastPrompt)>),
    MultipleModes(ModalPrompt),
    Tiered(TieredCastPrompt),
    Split(SplitCastPrompt),
    DividedDamage(DividedDamagePrompt),
    Untargeted(CostPrompt),
    Creature(CostPrompt),
}

pub type CardCopyOptions = ResolutionCastOptions;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardCopyCastPrompt {
    pub actor: Player,
    pub original: ObjectId,
    pub copy: ObjectId,
    pub without_mana_cost: bool,
    pub options: Option<CardCopyOptions>,
}

pub(super) fn template<'a>(
    defs: &Definitions,
    s: &'a Snapshot,
    id: ObjectId,
    zone: CardCopyZone,
) -> Option<&'a crate::Object> {
    let o = s.state.objects.get(&id)?;
    let from = match zone {
        CardCopyZone::Graveyard => Zone::Graveyard,
        CardCopyZone::Exile => Zone::Exile,
    };
    (o.zone == from
        && !o.token
        && !o.spell_copy
        && !o.card_copy
        && !o.copies_back_face
        && o.uncopied_face.is_none()
        && !s.state.transformed_fronts.contains_key(&id)
        && matches!(
            defs.get(&o.card),
            Some(
                Definition::Instant { .. }
                    | Definition::AlternativeInstant { .. }
                    | Definition::TargetedSpellWithAlternative { .. }
                    | Definition::TargetedSpell { .. }
                    | Definition::TargetedSpellWithDiscardOrLife { .. }
                    | Definition::TargetedKickerSpell { .. }
                    | Definition::GiftBounceSpell { .. }
                    | Definition::TargetedStormSpell { .. }
                    | Definition::ReplicateSpell { .. }
                    | Definition::ModalSpell { .. }
                    | Definition::ModalSpellWithCondition { .. }
                    | Definition::TieredSpell { .. }
                    | Definition::SplitSpell { .. }
                    | Definition::DividedCreatureDamage { .. }
                    | Definition::Spell { .. }
                    | Definition::StormSpell { .. }
                    | Definition::AlternativeSpell { .. }
                    | Definition::VariableSpell { .. }
                    | Definition::SpellWithLifeCostX { .. }
            )
        )
        && !defs
            .values()
            .any(|def| matches!(def, Definition::Siege { back_face, .. } if *back_face == o.card)))
    .then_some(o)
}

pub(super) fn create(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    zone: CardCopyZone,
) -> Result<Option<ObjectId>, Error> {
    let Some(original) = template(defs, s, id, zone) else {
        return Ok(None);
    };
    let copy = s
        .state
        .insert(original.card.clone(), actor, original.zone)
        .map_err(|_| Error::Capacity)?;
    s.state.objects.get_mut(&copy).unwrap().card_copy = true;
    Ok(Some(copy))
}

pub(super) fn prompt(
    game: &Game<'_>,
    actor: Player,
    original: ObjectId,
    copy: ObjectId,
    without_mana_cost: bool,
) -> CardCopyCastPrompt {
    CardCopyCastPrompt {
        actor,
        original,
        copy,
        without_mana_cost,
        options: options_in_window(game, actor, copy, true),
    }
}

pub(super) fn options_in_window(
    game: &Game<'_>,
    actor: Player,
    spell: ObjectId,
    staged: bool,
) -> Option<ResolutionCastOptions> {
    let s = &game.snapshot;
    match &game.definitions[&s.state.objects[&spell].card] {
        Definition::ModalSpell { .. } | Definition::ModalSpellWithCondition { .. } => game
            .modal_prompt_in_window(actor, spell, staged)
            .ok()
            .filter(|p| !p.modes.is_empty())
            .map(|p| {
                if p.multiple.is_some() {
                    return CardCopyOptions::MultipleModes(p);
                }
                CardCopyOptions::Modal(
                    p.modes
                        .into_iter()
                        .filter_map(|mode| {
                            let cast = game
                                .mode_cast_prompt_in_window(actor, spell, mode.index, staged)
                                .ok()?;
                            Some((mode, cast))
                        })
                        .collect(),
                )
            }),
        Definition::DividedCreatureDamage { .. } => game
            .divided_damage_prompt_in_window(actor, spell, staged)
            .ok()
            .map(CardCopyOptions::DividedDamage),
        Definition::TieredSpell { .. } => game
            .tiered_prompt_in_window(actor, spell, staged)
            .ok()
            .map(CardCopyOptions::Tiered),
        Definition::SplitSpell { .. } => game
            .split_prompt_in_window(actor, spell, staged)
            .ok()
            .map(CardCopyOptions::Split),
        _ => game
            .cast_prompt_in_window(actor, spell, staged)
            .ok()
            .filter(CastPrompt::has_targets)
            .map(CardCopyOptions::Targeted)
            .or_else(|| {
                game.spell_cast_prompt_for_payment_in_window(actor, spell, staged)
                    .ok()
                    .map(CardCopyOptions::Untargeted)
            }),
    }
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    copy: ObjectId,
    cast: &Action,
) -> Result<(), Error> {
    match cast {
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
            if *spell == copy =>
        {
            casting::announce(defs, s, actor, cast)
        }
        _ => Err(Error::Choice),
    }
}
