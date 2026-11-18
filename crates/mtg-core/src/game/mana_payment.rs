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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Funding {
    abilities: Vec<ManaUse>,
    preview: bool,
}

fn check_window(game: &Game<'_>, actor: Player, action: &Action) -> Result<(), Error> {
    match action {
        Action::Cast { .. }
        | Action::CastPaid { .. }
        | Action::CastAlternative { .. }
        | Action::CastCreature { .. }
        | Action::CastSpell { .. }
        | Action::CastMode { .. }
        | Action::CastDividedDamage { .. }
        | Action::CastReplicate { .. }
        | Action::Equip { .. }
        | Action::Fortify { .. }
        | Action::GainClassLevel { .. }
        | Action::ActivateSacrifice { .. } => game.require_priority(actor),
        Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: Some(_) },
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
        let mut draft = Game {
            definitions: self.definitions,
            snapshot: self.snapshot.clone(),
        };
        draft.snapshot.mana_payment = Some(Funding {
            abilities: abilities.to_vec(),
            preview: true,
        });
        match draft.apply(actor, action) {
            Err(Error::ManaPaymentPreview(prompt)) => Ok(*prompt),
            Err(error) => Err(error),
            Ok(()) => Err(Error::Choice),
        }
    }
}

pub(super) fn commit(
    game: &mut Game<'_>,
    actor: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> Result<(), Error> {
    check_window(game, actor, action)?;
    game.snapshot.mana_payment = Some(Funding {
        abilities: abilities.to_vec(),
        preview: false,
    });
    game.apply(actor, action)?;
    if game.snapshot.mana_payment.is_some() {
        return Err(Error::Choice);
    }
    Ok(())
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
    let mut preview = false;
    if let Some(funding) = s.mana_payment.take() {
        preview = funding.preview;
        if cost.is_zero() {
            return Err(Error::Payment);
        }
        for ability in funding.abilities {
            match mana::activate(defs, s, actor, ability.source, ability.mana) {
                // Interactive replacements can commit information before the
                // proposed payment is known to be legal. Keep these outside
                // the staged slice until funding can carry a choice journal.
                Err(Error::ReplacementRequired(_)) => {
                    return Err(Error::Unsupported(
                        "interactive replacement during staged mana activation".into(),
                    ));
                }
                result => result?,
            }
            continuous::refresh(defs, s)?;
        }
    }
    if !preview {
        validate_payment(cost, payment, &s.mana[actor.index()])?;
    }
    let nonmana = check_nonmana(s)?;
    if preview {
        return Err(Error::ManaPaymentPreview(Box::new(ManaPaymentPrompt {
            actor,
            cost: cost.clone(),
            available: s.mana[actor.index()],
            mana_sources: sources(defs, s, actor),
        })));
    }
    Ok(nonmana)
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
