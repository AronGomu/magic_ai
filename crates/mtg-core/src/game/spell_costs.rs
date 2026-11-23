//! Determine the mana component of the total spell cost before funding (CR 601.2f).
use super::*;

/// Which players' spells a battlefield source modifies, relative to its controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SpellCostPlayer {
    Any,
    Controller,
    Opponent,
    Nonactive,
}

impl SpellCostPlayer {
    fn applies_to(self, actor: Player, controller: Player, active: Player) -> bool {
        match self {
            Self::Any => true,
            Self::Controller => actor == controller,
            Self::Opponent => actor != controller,
            Self::Nonactive => actor != active,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GenericCostChange {
    Increase(u16),
    Reduce(u16),
    ReduceOutsideHand(u16),
    IncreaseRequired {
        mana: Mana,
        amount: u16,
    },
    /// Increase by this much for each spell the caster has already cast this turn.
    IncreasePerPriorSpell(u16),
}

fn no_required_increase(increase: &[u64; 6]) -> bool {
    *increase == [0; 6]
}

fn zero(value: &u64) -> bool {
    *value == 0
}

/// Applicable fixed spell cost adjustments from public sources.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellCostModifiers {
    increase: u64,
    reduce: u64,
    #[serde(default, skip_serializing_if = "no_required_increase")]
    required_increase: [u64; 6],
    #[serde(default, skip_serializing_if = "zero")]
    noncreature_increase: u64,
    #[serde(default, skip_serializing_if = "zero")]
    outside_hand_reduction: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    any_color: bool,
}

/// The X choices before funding, limited by casting permission and cost capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct XCost {
    pub maximum: u16,
    /// X is an additional life payment, independent of the mana cost.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pay_life: bool,
    /// Unused generic reductions after applying the fixed cost and increases.
    discount: u16,
}

impl XCost {
    pub(super) fn life(maximum: i32) -> Self {
        Self {
            maximum: maximum.clamp(0, i32::from(u16::MAX)) as u16,
            pay_life: true,
            discount: 0,
        }
    }

    pub fn total(self, at_zero: &ManaCost, x: u16) -> Result<ManaCost, Error> {
        if x > self.maximum {
            return Err(Error::Choice);
        }
        if self.pay_life {
            return Ok(at_zero.clone());
        }
        let mut total = at_zero.clone();
        total.generic = total
            .generic
            .checked_add(x.saturating_sub(self.discount))
            .ok_or(Error::Capacity)?;
        Ok(total)
    }
}

impl SpellCostModifiers {
    fn with_any_color(mut self, any_color: bool) -> Self {
        self.any_color = any_color;
        self
    }

    pub(super) fn with_generic_reduction(mut self, amount: u16) -> Self {
        self.reduce += u64::from(amount);
        self
    }

    pub(super) fn is_empty(&self) -> bool {
        self.increase == 0
            && self.reduce == 0
            && !self.has_required_increase()
            && self.noncreature_increase == 0
            && self.outside_hand_reduction == 0
            && !self.any_color
    }

    pub(super) fn generic(self, base: u64) -> Result<u16, Error> {
        let total = base.checked_add(self.increase).ok_or(Error::Capacity)?;
        u16::try_from(total.saturating_sub(self.reduce)).map_err(|_| Error::Capacity)
    }

    pub(super) fn has_required_increase(&self) -> bool {
        !no_required_increase(&self.required_increase)
    }

    pub(super) fn apply_required(self, required: &mut [u16; 6]) -> Result<(), Error> {
        for (amount, increase) in required.iter_mut().zip(self.required_increase) {
            let total = u64::from(*amount)
                .checked_add(increase)
                .ok_or(Error::Capacity)?;
            *amount = u16::try_from(total).map_err(|_| Error::Capacity)?;
        }
        Ok(())
    }

    pub(super) fn apply(self, base: &ManaCost) -> Result<ManaCost, Error> {
        self.apply_with_additional_generic(base, 0)
    }

    pub(super) fn apply_with_additional_generic(
        self,
        base: &ManaCost,
        additional: u16,
    ) -> Result<ManaCost, Error> {
        let mut cost = base.clone();
        cost.generic = self.generic(u64::from(base.generic) + u64::from(additional))?;
        self.apply_required(&mut cost.required)?;
        cost.any_color |= self.any_color;
        Ok(cost)
    }

    /// Add announced mana costs before applying the increases and reductions.
    pub(super) fn apply_with_additional_mana(
        self,
        base: &ManaCost,
        additional: &ManaCost,
        times: u16,
    ) -> Result<ManaCost, Error> {
        let mut cost = base.clone();
        for (total, extra) in cost
            .required
            .iter_mut()
            .chain(&mut cost.hybrid)
            .chain(&mut cost.phyrexian)
            .zip(
                additional
                    .required
                    .into_iter()
                    .chain(additional.hybrid)
                    .chain(additional.phyrexian),
            )
        {
            *total = extra
                .checked_mul(times)
                .and_then(|amount| total.checked_add(amount))
                .ok_or(Error::Capacity)?;
        }
        let generic = u64::from(base.generic) + u64::from(additional.generic) * u64::from(times);
        cost.generic = self.generic(generic)?;
        self.apply_required(&mut cost.required)?;
        cost.any_color |= self.any_color;
        Ok(cost)
    }

    pub(super) fn variable(self, base: &ManaCost, free: bool) -> Result<(ManaCost, XCost), Error> {
        let cost = self.apply(base)?;
        if free {
            // CR 107.3b: an alternative cost that does not include X forces zero.
            return Ok((
                cost,
                XCost {
                    maximum: 0,
                    pay_life: false,
                    discount: 0,
                },
            ));
        }
        let before_reductions = self.increase + u64::from(base.generic);
        let discount =
            u16::try_from(self.reduce.saturating_sub(before_reductions)).unwrap_or(u16::MAX);
        let maximum = (u16::MAX - cost.generic).saturating_add(discount);
        Ok((
            cost,
            XCost {
                maximum,
                pay_life: false,
                discount,
            },
        ))
    }

    fn with_named_tax(mut self, name: &str, restrictions: &[NamedCardRestriction]) -> Self {
        for rule in restrictions.iter().filter(|r| r.name == name) {
            self.increase = self.increase.saturating_add(u64::from(rule.spell_tax));
        }
        self
    }

    /// Select the fixed increases that apply to the spell's announced type.
    pub fn for_spell_type(mut self, is_creature: bool) -> Self {
        if !is_creature {
            self.increase = self.increase.saturating_add(self.noncreature_increase);
        }
        self.noncreature_increase = 0;
        self
    }

    /// Apply reductions that depend on the card's zone before announcement.
    pub fn for_cast_origin(mut self, origin: Zone) -> Self {
        if origin != Zone::Hand {
            self.reduce = self.reduce.saturating_add(self.outside_hand_reduction);
        }
        self.outside_hand_reduction = 0;
        self
    }

    /// Apply the observed spell cost modifiers and any matching public name taxes.
    pub fn spell_cost(
        self,
        name: &str,
        base: &ManaCost,
        restrictions: &[NamedCardRestriction],
    ) -> Result<ManaCost, Error> {
        self.with_named_tax(name, restrictions).apply(base)
    }
}

pub(super) fn modifiers(defs: &Definitions, s: &Snapshot, actor: Player) -> SpellCostModifiers {
    let mut modifiers = SpellCostModifiers::default();
    let prior_casts = s
        .turn
        .as_ref()
        .map_or(0, |turn| turn.spells_cast[actor.index()]);
    for source in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield)
    {
        let definition = s.state.faces(source).definition(defs);
        let Some(abilities) = definition.static_abilities() else {
            continue;
        };
        let mut abilities = abilities
            .iter()
            .filter(|ability| match **ability {
                StaticAbility::ModifySpellCost { player, .. } => {
                    player.applies_to(actor, source.controller, s.active)
                }
                StaticAbility::IncreaseNoncreatureSpellCost(_) => true,
                _ => false,
            })
            .peekable();
        if abilities.peek().is_none() || !continuous::printed_abilities(defs, &s.state, source.id) {
            continue;
        }
        for ability in abilities {
            match *ability {
                StaticAbility::IncreaseNoncreatureSpellCost(n) => {
                    modifiers.noncreature_increase += u64::from(n);
                }
                StaticAbility::ModifySpellCost { change, .. } => match change {
                    GenericCostChange::Increase(n) => modifiers.increase += u64::from(n),
                    GenericCostChange::Reduce(n) => modifiers.reduce += u64::from(n),
                    GenericCostChange::ReduceOutsideHand(n) => {
                        modifiers.outside_hand_reduction += u64::from(n);
                    }
                    GenericCostChange::IncreaseRequired { mana, amount } => {
                        modifiers.required_increase[mana.index()] += u64::from(amount);
                    }
                    GenericCostChange::IncreasePerPriorSpell(n) => {
                        modifiers.increase += u64::from(n) * u64::from(prior_casts);
                    }
                },
                _ => unreachable!("only spell cost abilities passed the filter"),
            }
        }
    }
    modifiers
}

#[derive(Clone, Copy)]
pub(super) enum AlternateCharacteristics<'a> {
    Back(&'a str),
    Adventure(&'a str),
    Split(&'a str),
}

impl<'a> AlternateCharacteristics<'a> {
    pub(super) fn name(self) -> &'a str {
        match self {
            Self::Back(name) | Self::Adventure(name) | Self::Split(name) => name,
        }
    }

    fn apply(self, state: &mut State, spell: ObjectId) {
        match self {
            Self::Back(name) => state.set_back_face(spell, name),
            Self::Adventure(name) => state.set_adventure_spell(spell, name),
            Self::Split(name) => state.set_split_half(spell, name),
        }
    }
}

/// Project the new stack identity, including the announced face, without funding
/// the spell. Effects on the origin identity do not follow it to the stack.
pub(super) fn project_stack(
    state: &State,
    actor: Player,
    card: ObjectId,
    alternate: Option<AlternateCharacteristics<'_>>,
) -> Result<(State, ObjectId), Error> {
    let mut projected = state.clone();
    let spell = projected
        .move_object(card, Zone::Stack)
        .map_err(|_| Error::Capacity)?;
    projected.objects.get_mut(&spell).unwrap().controller = actor;
    if let Some(face) = alternate {
        face.apply(&mut projected, spell);
    }
    Ok((projected, spell))
}

pub(super) fn for_alternate_characteristics(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
    face: AlternateCharacteristics<'_>,
) -> Result<SpellCostModifiers, Error> {
    let origin = s.state.objects.get(&card).ok_or(Error::Object)?.zone;
    let modifiers = modifiers(defs, s, actor)
        .for_cast_origin(origin)
        .with_named_tax(face.name(), &named::restrictions(defs, s))
        .with_any_color(permissions::can_spend_any_color(s, actor, card));
    select_spell_type(defs, s, actor, card, Some(face), modifiers)
}

pub(super) fn for_spell(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<SpellCostModifiers, Error> {
    let origin = s.state.objects.get(&spell).ok_or(Error::Object)?.zone;
    for_spell_from_zone(defs, s, actor, spell, origin)
}

pub(super) fn for_spell_from_zone(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    origin: Zone,
) -> Result<SpellCostModifiers, Error> {
    let object = s.state.objects.get(&spell).ok_or(Error::Object)?;
    let current = continuous::current(defs, &s.state, spell);
    let name = current.as_ref().map_or(object.card.as_str(), |v| &v.name);
    let modifiers = modifiers(defs, s, actor)
        .for_cast_origin(origin)
        .with_named_tax(name, &named::restrictions(defs, s))
        .with_any_color(permissions::can_spend_any_color(s, actor, spell));
    select_spell_type(defs, s, actor, spell, None, modifiers)
}

pub(super) fn for_variable_spell(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    printed: &ManaCost,
) -> Result<(ManaCost, XCost), Error> {
    let base = permissions::mana_cost(s, actor, spell, printed).mana_payment_cost([0; 5])?;
    for_spell(defs, s, actor, spell)?.variable(&base, permissions::free(s, actor, spell))
}

fn select_spell_type(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    alternate: Option<AlternateCharacteristics<'_>>,
    modifiers: SpellCostModifiers,
) -> Result<SpellCostModifiers, Error> {
    if modifiers.noncreature_increase == 0 {
        return Ok(modifiers);
    }
    let types = announced_types(defs, s, actor, spell, alternate)?;
    Ok(modifiers.for_spell_type(types.contains(&CardType::Creature)))
}

pub(super) fn announced_types(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    alternate: Option<AlternateCharacteristics<'_>>,
) -> Result<BTreeSet<CardType>, Error> {
    let card = &s.state.objects[&spell];
    let types = if !continuous::active(defs, &s.state) {
        alternate
            .map_or_else(
                || s.state.faces(card).definition(defs),
                |face| &defs[face.name()],
            )
            .card_types()
    } else if card.zone == Zone::Stack {
        continuous::types(defs, &s.state, spell)
    } else {
        // Costs are locked after announcement (CR 601.2a, 601.2f).
        let (projected, id) = project_stack(&s.state, actor, spell, alternate)?;
        continuous::evaluate_state(defs, &projected)?
            .remove(&id)
            .unwrap()
            .types
    };
    Ok(types)
}
