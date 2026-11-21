//! Announce first, then fund a locked mana cost inside the normal action transaction.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaUse {
    pub source: ObjectId,
    pub mana: Mana,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaPaymentPrompt {
    pub actor: Player,
    pub cost: ManaCost,
    pub available: [u16; 6],
    pub mana_sources: Vec<ManaPrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adventure: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delve: Option<DelvePrompt>,
}

impl Action {
    /// Fill the allocation without changing any announcement choices.
    pub fn with_mana_allocation(mut self, allocation: [u16; 6]) -> Option<Self> {
        let payment = match &mut self {
            Self::Resolve {
                choice: ResolutionChoice::CastCardCopy { cast: Some(cast) },
            } => {
                **cast = cast.as_ref().clone().with_mana_allocation(allocation)?;
                return Some(self);
            }
            Self::CastAlternative {
                spell,
                target,
                alternative,
            } => {
                return Some(Self::CastPaid {
                    spell: *spell,
                    target: *target,
                    payment: CastPayment::AlternativeAndMana {
                        alternative: alternative.clone(),
                        payment: allocation,
                    },
                });
            }
            Self::Cast { payment, .. }
            | Self::CastCreature { payment, .. }
            | Self::CastCreatureWithDelve { payment, .. }
            | Self::CastSpell { payment, .. }
            | Self::CastSpellWithX { payment, .. }
            | Self::CastMode { payment, .. }
            | Self::CastModeWithTargets { payment, .. }
            | Self::CastTiered { payment, .. }
            | Self::CastSplit { payment, .. }
            | Self::CastReplicate { payment, .. }
            | Self::Equip { payment, .. }
            | Self::Fortify { payment, .. }
            | Self::GainClassLevel { payment, .. }
            | Self::ActivateSacrifice { payment, .. }
            | Self::ActivateArtifactReturn { payment, .. }
            | Self::ActivateChannel { payment, .. }
            | Self::ActivateTapAbility { payment, .. }
            | Self::ResolveSiege {
                cast: true,
                payment,
            }
            | Self::Resolve {
                choice:
                    ResolutionChoice::PayMana {
                        payment: Some(payment),
                    },
            } => payment,
            Self::CastPaid { payment, .. }
            | Self::CastWithGift { payment, .. }
            | Self::CastDividedDamage { payment, .. } => match payment {
                CastPayment::Mana(payment)
                | CastPayment::AlternativeAndMana { payment, .. }
                | CastPayment::Phyrexian { payment, .. } => payment,
                CastPayment::Alternative(alternative) => {
                    *payment = CastPayment::AlternativeAndMana {
                        alternative: alternative.clone(),
                        payment: allocation,
                    };
                    return Some(self);
                }
            },
            _ => return None,
        };
        *payment = allocation;
        Some(self)
    }

    /// Fill in the graveyard cards chosen in a creature's funding prompt.
    pub fn with_delve_exiles(self, exile: Vec<ObjectId>) -> Option<Self> {
        match self {
            Self::CastCreature { spell, payment } if !exile.is_empty() => {
                Some(Self::CastCreatureWithDelve {
                    spell,
                    exile,
                    payment,
                })
            }
            Self::CastCreature { .. } => Some(self),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Funding {
    abilities: Vec<ManaUse>,
    preview: bool,
}

const MAX_REPLACEMENT_OPTIONS: usize = 8;

pub(super) fn unsupported_replacement() -> Error {
    Error::Unsupported("interactive replacement during staged mana activation".into())
}

/// Visit every possible funding outcome before exposing a prompt. Reject
/// searches that exceed the budget without exposing a partial choice tree.
pub(super) fn funding_outcomes(
    prompt: &ReplacementPrompt,
    decisions: &[zones::Decision],
    mut project: impl FnMut(&[zones::Decision]) -> Result<(), Error>,
) -> Result<(), Error> {
    const MAX_PROJECTIONS: usize = 128;
    let mut pending = Vec::new();
    let enqueue = |prompt: &ReplacementPrompt,
                   decisions: &[zones::Decision],
                   pending: &mut Vec<Vec<zones::Decision>>| {
        if prompt.effects.is_empty() {
            return Err(Error::Choice);
        }
        for option in prompt.effects.iter().rev() {
            let mut branch = decisions.to_vec();
            branch.push(zones::Decision::Replacement {
                prompt: prompt.clone(),
                effect: option.id,
            });
            pending.push(branch);
        }
        Ok(())
    };
    enqueue(prompt, decisions, &mut pending)?;
    for _ in 0..MAX_PROJECTIONS {
        let Some(branch) = pending.pop() else {
            return Ok(());
        };
        match project(&branch) {
            Err(Error::FundingReplacementRequired(prompt)) => {
                enqueue(&prompt, &branch, &mut pending)?;
            }
            result => result?,
        }
    }
    if pending.is_empty() {
        Ok(())
    } else {
        Err(unsupported_replacement())
    }
}

fn check_window(game: &Game<'_>, actor: Player, action: &Action) -> Result<(), Error> {
    match action {
        Action::Cast { .. }
        | Action::CastPaid { .. }
        | Action::CastWithGift { .. }
        | Action::CastAlternative { .. }
        | Action::CastCreature { .. }
        | Action::CastCreatureWithDelve { .. }
        | Action::CastSpell { .. }
        | Action::CastSpellWithX { .. }
        | Action::CastMode { .. }
        | Action::CastModeWithTargets { .. }
        | Action::CastTiered { .. }
        | Action::CastSplit { .. }
        | Action::CastDividedDamage { .. }
        | Action::CastReplicate { .. }
        | Action::Equip { .. }
        | Action::Fortify { .. }
        | Action::GainClassLevel { .. }
        | Action::ActivateSacrifice { .. }
        | Action::ActivateArtifactReturn { .. }
        | Action::ActivateChannel { .. }
        | Action::ActivateTapAbility { .. } => game.require_priority(actor),
        Action::Resolve {
            choice:
                ResolutionChoice::PayMana { payment: Some(_) }
                | ResolutionChoice::CastCardCopy { cast: Some(_) },
        }
        | Action::ResolveSiege { cast: true, .. } => {
            if game.snapshot.progress != Progress::Active {
                return Err(Error::Finished);
            }
            if game.snapshot.replacement.is_some()
                || game.snapshot.devour.is_some()
                || game.snapshot.legends.is_some()
            {
                return Err(Error::PendingDecision);
            }
            Ok(())
        }
        _ => Err(Error::Choice),
    }
}

impl Game<'_> {
    /// Run the announced action up to payment on a private copy. The supplied
    /// allocation is ignored. Abandoning this query leaves the game untouched.
    pub fn mana_payment_prompt(
        &self,
        actor: Player,
        action: &Action,
        abilities: &[ManaUse],
    ) -> Result<ManaPaymentPrompt, Error> {
        check_window(self, actor, action)?;
        let project = |decisions: &[zones::Decision]| {
            let mut draft = Game {
                definitions: self.definitions,
                snapshot: self.snapshot.clone(),
            };
            draft.snapshot.mana_payment = Some(Funding {
                abilities: abilities.to_vec(),
                preview: true,
            });
            draft
                .snapshot
                .zone_decisions
                .extend(decisions.iter().cloned());
            let result = draft.apply(actor, action);
            if !draft.snapshot.zone_decisions.is_empty() {
                return Err(Error::Choice);
            }
            match result {
                Err(Error::ManaPaymentPreview(prompt)) => Ok(prompt),
                Err(error) => Err(funding_error(error)),
                Ok(()) => Err(Error::Choice),
            }
        };
        match project(&[]) {
            Ok(prompt) => Ok(*prompt),
            Err(Error::FundingReplacementRequired(prompt)) => {
                let mut common = None;
                funding_outcomes(&prompt, &[], |decisions| {
                    let projection = project(decisions)?;
                    if common
                        .as_ref()
                        .is_some_and(|previous| *previous != projection)
                    {
                        return Err(unsupported_replacement());
                    }
                    common = Some(projection);
                    Ok(())
                })?;
                Ok(*common.ok_or(Error::Choice)?)
            }
            Err(error) => Err(error),
        }
    }
}

pub(super) fn commit(
    game: &mut Game<'_>,
    actor: Player,
    action: &Action,
    abilities: &[ManaUse],
    probe: bool,
) -> Result<(), Error> {
    check_window(game, actor, action)?;
    game.snapshot.mana_payment = Some(Funding {
        abilities: abilities.to_vec(),
        preview: false,
    });
    // Prove the resolution choice before the outer resolver advances.
    game.snapshot.resolution_funding_probe =
        probe && matches!(action, Action::Resolve { .. } | Action::ResolveSiege { .. });
    let result = game.apply(actor, action).map_err(funding_error);
    if matches!(result, Ok(()) | Err(Error::FundingPaymentValidated))
        && game.snapshot.mana_payment.is_some()
    {
        return Err(Error::Choice);
    }
    result
}

fn funding_error(error: Error) -> Error {
    // A guessed hidden identity and an absent identity are equally unusable.
    if error == Error::Object {
        Error::IllegalObject
    } else {
        error
    }
}

pub(super) fn spend(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    cost: &ManaCost,
    payment: &[u16; 6],
) -> Result<(), Error> {
    prepare(defs, s, actor, cost, payment, |_| Ok(()))?;
    deduct(s, actor, payment);
    Ok(())
}

/// Validate the declared costs and return the checked nonmana payment.
pub(super) fn prepare<T>(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    cost: &ManaCost,
    payment: &[u16; 6],
    check_nonmana: impl FnOnce(&Snapshot) -> Result<T, Error>,
) -> Result<T, Error> {
    let is_preview = fund(defs, s, actor, cost)?;
    if !is_preview {
        validate_payment(cost, payment, &s.mana[actor.index()])?;
    }
    let nonmana = check_nonmana(s)?;
    if is_preview {
        return Err(preview(defs, s, actor, cost.clone(), None));
    }
    Ok(nonmana)
}

/// Run the mana-ability step for the locked total before spending costs.
pub(super) fn fund(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    total: &ManaCost,
) -> Result<bool, Error> {
    let Some(funding) = s.mana_payment.take() else {
        return Ok(false);
    };
    if total.is_zero() {
        return Err(Error::Payment);
    }
    for ability in funding.abilities {
        match mana::activate(defs, s, actor, ability.source, ability.mana) {
            Err(Error::ReplacementRequired(prompt))
                if !prompt.confirm
                    && (matches!(prompt.event, ReplacementEvent::Zone {
                        object, from: Zone::Battlefield, destination: Zone::Graveyard,
                    } if object == ability.source)
                        && prompt.actor == actor
                        && prompt.cost == Some(ZoneCost::Sacrifice)
                        || matches!(prompt.event, ReplacementEvent::Damage { damage }
                            if damage.source == ability.source)
                            && prompt.cost.is_none())
                    && prompt.effects.len() <= MAX_REPLACEMENT_OPTIONS =>
            {
                return Err(Error::FundingReplacementRequired(prompt));
            }
            Err(Error::ReplacementRequired(_)) => return Err(unsupported_replacement()),
            result => result?,
        }
        continuous::refresh(defs, s)?;
    }
    Ok(funding.preview)
}

pub(super) fn preview(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    cost: ManaCost,
    delve: Option<DelvePrompt>,
) -> Error {
    Error::ManaPaymentPreview(Box::new(ManaPaymentPrompt {
        adventure: None,
        actor,
        cost,
        available: s.mana[actor.index()],
        mana_sources: sources(defs, s, actor),
        delve,
    }))
}

pub(super) fn deduct(s: &mut Snapshot, actor: Player, payment: &[u16; 6]) {
    for (pool, spent) in s.mana[actor.index()].iter_mut().zip(payment) {
        *pool -= spent;
    }
}

pub(super) fn sources(defs: &Definitions, s: &Snapshot, actor: Player) -> Vec<ManaPrompt> {
    s.state
        .objects
        .keys()
        .filter_map(|id| mana::prompt(defs, s, actor, *id).ok())
        .collect()
}

#[cfg(test)]
mod tests;
