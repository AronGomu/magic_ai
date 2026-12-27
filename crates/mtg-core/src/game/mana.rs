//! Immediate mana abilities share one validator at priority and during payment.
//! No priority or state-based action boundary is introduced inside resolution.
use super::*;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ManaActivationCost {
    #[default]
    Tap,
    TapSacrifice,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaAbility {
    pub choices: Vec<Mana>,
    pub amount: u16,
    pub cost: ManaActivationCost,
    /// Damage dealt by the source as part of resolving this mana ability.
    pub damage_controller: u16,
}
fn one() -> u16 {
    1
}
fn is_one(n: &u16) -> bool {
    *n == 1
}
fn is_zero(n: &u16) -> bool {
    *n == 0
}
fn is_tap(c: &ManaActivationCost) -> bool {
    *c == ManaActivationCost::Tap
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub choices: Vec<Mana>,
    // Preserve ordinary one-mana land prompts in archived trajectories.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub amount: u16,
    #[serde(default, skip_serializing_if = "is_tap")]
    pub cost: ManaActivationCost,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub damage_controller: u16,
}
impl Definition {
    /// Printed supported mana ability; live queries use `current_ability` below.
    pub fn mana_ability(&self) -> Option<ManaAbility> {
        let choices = match self {
            Self::ManaLand { ability }
            | Self::ArtifactLand { ability }
            | Self::TappedManaLand { ability } => {
                return Some(ability.clone());
            }
            Self::Artifact { mana_ability, .. } => return mana_ability.clone(),
            Self::BasicLand { mana }
            | Self::ModalLandFace { mana, .. }
            | Self::ActivatedLand { mana, .. }
            | Self::UtilityLand { mana, .. } => vec![*mana],
            Self::TypedLand { types, .. }
            | Self::CreatureLand { types, .. }
            | Self::TriggeredLand { types, .. } => types.iter().map(|t| t.mana()).collect(),
            _ => return None,
        };
        Some(ManaAbility {
            choices,
            amount: 1,
            cost: ManaActivationCost::Tap,
            damage_controller: 0,
        })
    }
}
fn current_ability(
    definition: &Definition,
    current: Option<&layers::Characteristics>,
) -> Option<ManaAbility> {
    let printed = definition.mana_ability();
    let Some(value) = current else {
        return printed;
    };
    let has_printed = value.abilities.contains("printed");
    let printed_mana_is_intrinsic = matches!(
        definition,
        Definition::TypedLand { .. }
            | Definition::CreatureLand { .. }
            | Definition::TriggeredLand { .. }
    ) || matches!(definition, Definition::BasicLand { mana }
        if BasicLandType::ALL.iter().any(|t| t.mana() == *mana)
    );
    let mut choices: Vec<_> = BasicLandType::ALL
        .into_iter()
        .filter(|t| {
            value.has_basic_land_type(*t)
                && (has_printed || value.abilities.contains(t.intrinsic_ability()))
        })
        .map(BasicLandType::mana)
        .collect();
    if has_printed
        && !printed_mana_is_intrinsic
        && let Some(ability) = printed
    {
        if choices.is_empty() {
            return Some(ability);
        }
        if ability.amount != 1
            || ability.cost != ManaActivationCost::Tap
            || ability.damage_controller != 0
        {
            return Some(ability);
        }
        choices.extend(ability.choices);
    }
    choices.sort();
    choices.dedup();
    (!choices.is_empty()).then_some(ManaAbility {
        choices,
        amount: 1,
        cost: ManaActivationCost::Tap,
        damage_controller: 0,
    })
}
impl Game<'_> {
    pub fn mana_prompt(&self, actor: Player, source: ObjectId) -> Result<ManaPrompt, Error> {
        self.require_priority(actor)?;
        prompt(self.definitions, &self.snapshot, actor, source)
    }
}
pub(super) fn prompt(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<ManaPrompt, Error> {
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if object.zone != Zone::Battlefield || object.controller != actor || object.tapped {
        return Err(Error::IllegalObject);
    }
    let summary = continuous::summary(defs, &s.state);
    let definition = s.state.faces(object).definition(defs);
    let (ability, has_printed, is_land) = if summary.active {
        continuous::with_current(defs, &s.state, source, |value| {
            (
                current_ability(definition, Some(value)),
                value.abilities.contains("printed"),
                value.types.contains(&CardType::Land),
            )
        })
        .unwrap_or_else(|| {
            (
                current_ability(definition, None),
                true,
                definition.has_card_type(CardType::Land),
            )
        })
    } else {
        (
            definition.mana_ability(),
            true,
            definition.has_card_type(CardType::Land),
        )
    };
    let ability = ability.ok_or(Error::IllegalObject)?;
    prohibitions::check_activation_no_clone(defs, s, object)?;
    if ability.amount == 0 || !continuous::tap_ready(defs, s, source) {
        return Err(Error::IllegalObject);
    }
    if has_printed
        && let Some(minimum) = definition
            .static_abilities()
            .into_iter()
            .flatten()
            .filter_map(|ability| match ability {
                StaticAbility::ManaAbilityRequiresArtifacts(minimum) => Some(*minimum),
                _ => None,
            })
            .max()
        && s.state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield && object.controller == actor)
            .filter(|object| continuous::has_type(defs, &s.state, object.id, CardType::Artifact))
            .take(minimum)
            .count()
            < minimum
    {
        return Err(Error::IllegalObject);
    }
    s.state.life[actor.index()]
        .checked_sub(i32::from(ability.damage_controller))
        .ok_or(Error::Capacity)?;
    // Both supported activation costs tap the source. Replace only the mana
    // production (CR 106.12b); the tap, sacrifice and damage still happen.
    let (choices, amount) = if ability.amount >= 2
        && !ability.choices.is_empty()
        && is_land
        && summary.any_replace_multiple_land_mana
        && continuous::battlefield_static_abilities(defs, &s.state)
            .any(|(_, _, ability)| ability == StaticAbility::ReplaceMultipleLandManaWithColorless)
    {
        // Once replaced, the event produces only one mana. Any other instance
        // of this replacement therefore has nothing further to apply to.
        (vec![Mana::Colorless], 1)
    } else {
        (ability.choices, ability.amount)
    };
    let choices: BTreeSet<_> = choices
        .into_iter()
        .filter(|m| {
            s.mana[actor.index()][m.index()]
                .checked_add(amount)
                .is_some()
        })
        .collect();
    if choices.is_empty() {
        return Err(Error::Capacity);
    }
    Ok(ManaPrompt {
        actor,
        source,
        choices: choices.into_iter().collect(),
        amount,
        cost: ability.cost,
        damage_controller: ability.damage_controller,
    })
}
pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    mana: Mana,
) -> Result<(), Error> {
    let p = prompt(defs, s, actor, source)?;
    if !p.choices.contains(&mana) {
        return Err(Error::Choice);
    }
    s.state.set_tapped(source, true);
    let damage_source =
        (p.damage_controller > 0).then(|| prevention::Source::object(defs, s, source));
    if p.cost == ManaActivationCost::TapSacrifice {
        zones::move_cost(defs, s, source, ZoneCost::Sacrifice)?;
    }
    s.mana[actor.index()][mana.index()] += p.amount;
    if let Some(damage_source) = damage_source {
        deal_damage(
            defs,
            s,
            &damage_source,
            Target::Player(actor),
            u32::from(p.damage_controller),
        )?;
    }
    Ok(())
}
