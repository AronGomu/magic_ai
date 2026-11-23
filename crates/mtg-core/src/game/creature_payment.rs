//! Pay fixed creature costs with delve, or with convoke when mana cannot be spent.
use super::*;

#[derive(Default)]
pub(super) struct Payment<'a> {
    pub mana: [u16; 6],
    pub exile: &'a [ObjectId],
    pub convoke: Option<&'a [ObjectId]>,
}

fn has(definition: &Definition, ability: StaticAbility) -> bool {
    definition
        .static_abilities()
        .is_some_and(|abilities| abilities.contains(&ability))
}

pub(super) fn uses_special_payment(definition: &Definition) -> bool {
    has(definition, StaticAbility::Delve) || has(definition, StaticAbility::CantSpendManaToCast)
}

pub(super) fn evoke(definition: &Definition) -> Option<AlternativeCost> {
    definition
        .static_abilities()?
        .iter()
        .find_map(|ability| match ability {
            StaticAbility::EvokeExileColor(color) => Some(AlternativeCost::PayLifeAndExile {
                life: 0,
                color: *color,
            }),
            _ => None,
        })
}

pub(super) fn cast_evoked(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    payment: &CastPayment,
) -> Result<(), Error> {
    let definition = turns::creature_definition(defs, s, actor, spell)?;
    let alternative = evoke(definition).ok_or(Error::Payment)?;
    if !matches!(
        payment,
        CastPayment::Alternative(AlternativePayment::ExileCard { .. })
            | CastPayment::AlternativeAndMana {
                alternative: AlternativePayment::ExileCard { .. },
                ..
            }
    ) || !continuous::printed_abilities(defs, &s.state, spell)
    {
        return Err(Error::Payment);
    }
    let choice = casting::pay_cost(
        defs,
        s,
        actor,
        spell,
        definition.mana_cost().unwrap(),
        Some(&alternative),
        payment,
    )?;
    let object = casting::move_to_stack(defs, s, actor, spell)?;
    turns::finish_creature_cast(defs, s, actor, object, choice)
}

pub(super) fn offer(
    defs: &Definitions,
    s: &Snapshot,
    definition: &Definition,
    prompt: &mut CreatureCastPrompt,
    staged: bool,
) -> Result<(), Error> {
    let actor = prompt.actor;
    let cost = &prompt.cost;
    if let Some(alternative) = evoke(definition)
        && continuous::printed_abilities(defs, &s.state, prompt.spell)
        && let Some(choice) =
            casting::alternative_prompt(defs, s, actor, prompt.spell, &alternative)
    {
        let cost = spell_costs::for_spell(defs, s, actor, prompt.spell)?
            .apply(&alternative.mana_cost())?;
        if staged || can_pay(&cost, &prompt.available) {
            prompt.alternative = Some(AlternativeCastOption { choice, cost });
        }
    }
    let has_delve = prompt.x.is_none() && cost.generic > 0 && has(definition, StaticAbility::Delve);
    prompt.delve = has_delve.then(|| delve::candidates(defs, s, actor, prompt.spell));
    if has(definition, StaticAbility::CantSpendManaToCast) {
        let convoke = convoke_prompt(defs, s, actor, definition)?;
        let cards = prompt.delve.as_ref().map_or(0, |d| d.candidates.len());
        if convoke.payment(cost, cards).is_none() {
            if !staged || !has_delve {
                return Err(Error::Payment);
            }
            let sacrifices = mana_payment::sources(defs, s, actor)
                .into_iter()
                .filter(|source| {
                    let object = &s.state.objects[&source.source];
                    source.cost == ManaActivationCost::TapSacrifice
                        && object.owner == actor
                        && object.is_card()
                        && !convoke
                            .candidates
                            .iter()
                            .any(|c| c.creature == source.source)
                })
                .count();
            if sacrifices == 0 || convoke.payment(cost, cards + sacrifices).is_none() {
                return Err(Error::Payment);
            }
        }
        prompt.available = [0; 6];
        prompt.convoke = Some(convoke);
    } else if !staged
        && prompt.alternative.is_none()
        && !prompt.delve.as_ref().map_or_else(
            || can_pay(cost, &prompt.available),
            |delve| can_pay(&delve.minimum_cost(cost), &prompt.available),
        )
    {
        return Err(Error::Payment);
    }
    Ok(())
}

fn convoke_prompt(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    definition: &Definition,
) -> Result<ConvokePrompt, Error> {
    if has(definition, StaticAbility::Convoke) {
        convoke::candidates(defs, s, actor)
    } else {
        Ok(ConvokePrompt { candidates: vec![] })
    }
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    definition: &Definition,
    payment: &Payment<'_>,
) -> Result<(ObjectId, Option<CastCostChoice>), Error> {
    let free = permissions::free(s, actor, id);
    let base = permissions::mana_cost(s, actor, id, definition.mana_cost().unwrap())
        .mana_payment_cost([0; 5])?;
    let any_color = permissions::can_spend_any_color(s, actor, id);
    let origin = s.state.objects[&id].zone;
    let spell = casting::move_to_stack(defs, s, actor, id)?;
    let mut total =
        spell_costs::for_spell_from_zone(defs, s, actor, spell, origin)?.apply(&base)?;
    total.any_color |= any_color;
    let scope = mana_payment::Scope::for_spell(defs, s, spell);
    let cant_spend_mana = has(definition, StaticAbility::CantSpendManaToCast);
    let zero_cost = cant_spend_mana && total.is_zero();
    let preview = if zero_cost {
        mana_payment::fund_zero(s)?
    } else {
        mana_payment::fund(defs, s, actor, &total)?
    };

    // Mana abilities can add graveyard cards or remove possible convokers.
    // Both payment methods look at the post-funding state (CR 601.2g–h).
    let printed = continuous::printed_abilities(defs, &s.state, spell);
    let delve = (printed
        && total.generic > 0
        && has(definition, StaticAbility::Delve)
        && (preview || !payment.exile.is_empty()))
    .then(|| delve::candidates(defs, s, actor, spell));
    let cost = match &delve {
        Some(delve) => delve.remaining_cost(&total, payment.exile)?,
        None if payment.exile.is_empty() => total,
        None => return Err(Error::Payment),
    };
    let convoke = (cant_spend_mana && printed)
        .then(|| convoke_prompt(defs, s, actor, definition))
        .transpose()?;
    if preview {
        let mut prompt = scope.payment_prompt(defs, s, actor, cost);
        if convoke.is_some() {
            prompt.available = [0; 6];
        }
        if zero_cost {
            prompt.mana_sources.clear();
        }
        prompt.convoke = convoke;
        prompt.delve = delve.filter(|_| payment.exile.is_empty());
        return Err(Error::ManaPaymentPreview(Box::new(prompt)));
    }
    if let Some(convoke) = convoke {
        if payment.mana != [0; 6] {
            return Err(Error::Payment);
        }
        let creatures = payment.convoke.unwrap_or_default();
        convoke.validate(&cost, creatures)?;
        for id in creatures {
            s.state.objects.get_mut(id).unwrap().tapped = true;
        }
    } else {
        if payment.convoke.is_some() {
            return Err(Error::Payment);
        }
        validate_payment(&cost, &payment.mana, &scope.available(s, actor))?;
    }
    let choice = if payment.exile.is_empty() {
        free.then_some(CastCostChoice::WithoutManaCost)
    } else {
        Some(CastCostChoice::Delve {
            exiled: zones::move_cost_batch(defs, s, payment.exile, ZoneCost::Exile)?,
            without_mana_cost: free,
        })
    };
    scope.deduct(s, actor, &payment.mana);
    Ok((spell, choice))
}
