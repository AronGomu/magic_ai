//! Determine the mana component of the total spell cost before funding (CR 601.2f).
use super::*;

/// Which players' spells a battlefield source modifies, relative to its controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SpellCostPlayer {
    Any,
    Controller,
    Opponent,
}

impl SpellCostPlayer {
    fn applies_to(self, actor: Player, controller: Player) -> bool {
        match self {
            Self::Any => true,
            Self::Controller => actor == controller,
            Self::Opponent => actor != controller,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GenericCostChange {
    Increase(u16),
    Reduce(u16),
}

/// Applicable fixed generic increases and reductions from public sources.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellCostModifiers {
    increase: u64,
    reduce: u64,
}

impl SpellCostModifiers {
    pub(super) fn is_empty(&self) -> bool {
        self.increase == 0 && self.reduce == 0
    }

    pub(super) fn generic(self, base: u64) -> Result<u16, Error> {
        let total = base.checked_add(self.increase).ok_or(Error::Capacity)?;
        u16::try_from(total.saturating_sub(self.reduce)).map_err(|_| Error::Capacity)
    }

    pub(super) fn apply(self, base: &ManaCost) -> Result<ManaCost, Error> {
        Ok(ManaCost {
            generic: self.generic(u64::from(base.generic))?,
            ..base.clone()
        })
    }

    fn with_named_tax(mut self, name: &str, restrictions: &[NamedCardRestriction]) -> Self {
        for rule in restrictions.iter().filter(|r| r.name == name) {
            self.increase = self.increase.saturating_add(u64::from(rule.spell_tax));
        }
        self
    }

    /// Apply the observed generic modifiers and any matching public name taxes.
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
        let mut changes = abilities
            .iter()
            .filter_map(|ability| match *ability {
                StaticAbility::ModifySpellCost { player, change }
                    if player.applies_to(actor, source.controller) =>
                {
                    Some(change)
                }
                _ => None,
            })
            .peekable();
        if changes.peek().is_none() || !continuous::printed_abilities(defs, &s.state, source.id) {
            continue;
        }
        for change in changes {
            match change {
                GenericCostChange::Increase(n) => modifiers.increase += u64::from(n),
                GenericCostChange::Reduce(n) => modifiers.reduce += u64::from(n),
            }
        }
    }
    modifiers
}

pub(super) fn for_name(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    name: &str,
) -> SpellCostModifiers {
    modifiers(defs, s, actor).with_named_tax(name, &named::restrictions(defs, s))
}

pub(super) fn for_spell(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<SpellCostModifiers, Error> {
    let object = s.state.objects.get(&spell).ok_or(Error::Object)?;
    let current = continuous::current(defs, &s.state, spell);
    let name = current.as_ref().map_or(object.card.as_str(), |v| &v.name);
    Ok(for_name(defs, s, actor, name))
}
