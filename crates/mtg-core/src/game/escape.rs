//! Escape with a mana cost and a shared card-type requirement (CR 702.138).
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscapeCandidate {
    pub object: ObjectId,
    pub card: String,
    pub types: BTreeSet<CardType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscapePrompt {
    pub minimum_card_types: usize,
    /// Other cards in the caster's graveyard at this step of the announcement.
    pub candidates: Vec<EscapeCandidate>,
}

impl EscapePrompt {
    pub fn can_pay(&self) -> bool {
        self.candidates
            .iter()
            .flat_map(|card| card.types.iter().copied())
            .collect::<BTreeSet<_>>()
            .len()
            >= self.minimum_card_types
    }

    pub fn selected_types(&self, exile: &[ObjectId]) -> Result<BTreeSet<CardType>, Error> {
        let mut selected: BTreeSet<_> = exile.iter().copied().collect();
        if selected.len() != exile.len() {
            return Err(Error::Payment);
        }
        let types = self
            .candidates
            .iter()
            .filter(|card| selected.remove(&card.object))
            .flat_map(|card| card.types.iter().copied())
            .collect();
        if !selected.is_empty() {
            return Err(Error::Payment);
        }
        Ok(types)
    }
}

fn requirement<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
) -> Result<(&'a ManaCost, usize), Error> {
    let object = s.state.objects.get(&card).ok_or(Error::IllegalObject)?;
    if object.zone != Zone::Graveyard || object.owner != actor || !object.is_card() {
        return Err(Error::IllegalObject);
    }
    let definition = s.state.faces(object).definition(defs);
    let Definition::Creature { abilities, .. } = definition else {
        return Err(Error::IllegalObject);
    };
    let (cost, minimum) = abilities
        .static_abilities
        .iter()
        .find_map(|ability| match ability {
            StaticAbility::Escape {
                cost,
                minimum_card_types,
            } => Some((cost, *minimum_card_types)),
            _ => None,
        })
        .ok_or(Error::IllegalObject)?;
    if !continuous::printed_abilities(defs, &s.state, card) {
        return Err(Error::IllegalObject);
    }
    prohibitions::check_cast(defs, s, Zone::Graveyard)?;
    turns::creature_timing(defs, s, actor, card, definition)?;
    Ok((cost, minimum))
}

fn candidates(
    defs: &Definitions,
    state: &State,
    actor: Player,
    source: ObjectId,
    minimum_card_types: usize,
) -> Result<EscapePrompt, Error> {
    let current = continuous::active(defs, state)
        .then(|| continuous::evaluate_state(defs, state))
        .transpose()?;
    Ok(EscapePrompt {
        minimum_card_types,
        candidates: characteristics::graveyard_cards(state, Some(actor))
            .filter(|object| object.id != source)
            .map(|object| EscapeCandidate {
                object: object.id,
                card: object.card.clone(),
                types: current.as_ref().map_or_else(
                    || state.faces(object).definition(defs).card_types(),
                    |values| values[&object.id].types.clone(),
                ),
            })
            .collect(),
    })
}

pub(super) fn prompt(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    staged: bool,
) -> Result<CreatureCastPrompt, Error> {
    let (base, minimum) = requirement(defs, s, actor, spell)?;
    let escape = candidates(defs, &s.state, actor, spell, minimum)?;
    if !escape.can_pay()
        && !(staged
            && mana_payment::sources(defs, s, actor)
                .iter()
                .any(|source| source.cost == ManaActivationCost::TapSacrifice))
    {
        return Err(Error::Payment);
    }
    let cost = spell_costs::for_spell(defs, s, actor, spell)?.apply(base)?;
    let types = spell_costs::announced_types(defs, s, actor, spell, None)?;
    let available = mana_payment::Scope::for_types(&types).available(s, actor);
    if !staged && !can_pay(&cost, &available) {
        return Err(Error::Payment);
    }
    Ok(CreatureCastPrompt {
        actor,
        spell,
        cost,
        available,
        adventure: None,
        x: None,
        convoke: None,
        delve: None,
        escape: Some(escape),
        alternative: None,
    })
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    card: ObjectId,
    exile: &[ObjectId],
    payment: &[u16; 6],
) -> Result<(), Error> {
    let (base, minimum) = requirement(defs, s, actor, card)?;
    let spell = casting::move_to_stack(defs, s, actor, card)?;
    let cost =
        spell_costs::for_spell_from_zone(defs, s, actor, spell, Zone::Graveyard)?.apply(base)?;
    let scope = mana_payment::Scope::for_spell(defs, s, spell);
    let preview = mana_payment::fund(defs, s, actor, &cost)?;
    // The spell is already on the stack. A mana ability can add a fresh
    // graveyard card or remove a type-changing effect before this payment.
    let escape = candidates(defs, &s.state, actor, card, minimum)?;
    if preview {
        let mut prompt = scope.payment_prompt(defs, s, actor, cost);
        prompt.escape = Some(escape);
        return Err(Error::ManaPaymentPreview(Box::new(prompt)));
    }
    if escape.selected_types(exile)?.len() < minimum {
        return Err(Error::Payment);
    }
    validate_payment(&cost, payment, &scope.available(s, actor))?;
    let exiled = zones::move_cost_batch(defs, s, exile, ZoneCost::Exile)?;
    scope.deduct(s, actor, payment);
    turns::finish_creature_cast(
        defs,
        s,
        actor,
        spell,
        Some(CastCostChoice::Escape { exiled }),
    )?;
    casting::finish_cast(defs, s)
}
