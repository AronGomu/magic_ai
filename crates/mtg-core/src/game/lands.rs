//! Intrinsic mana abilities from basic land subtypes (CR 305.6).
use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BasicLandType {
    Plains,
    Island,
    Swamp,
    Mountain,
    Forest,
}
impl BasicLandType {
    pub fn mana(self) -> Mana {
        match self {
            Self::Plains => Mana::White,
            Self::Island => Mana::Blue,
            Self::Swamp => Mana::Black,
            Self::Mountain => Mana::Red,
            Self::Forest => Mana::Green,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivationPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub targets: Vec<Target>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandActivationCost {
    Tap,
    TapSacrifice,
}
impl Game<'_> {
    pub fn activation_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<ActivationPrompt, Error> {
        self.require_priority(actor)?;
        let effect = activation_effect(self.definitions, &self.snapshot, actor, source)?;
        Ok(ActivationPrompt {
            actor,
            source,
            targets: self
                .snapshot
                .state
                .objects
                .keys()
                .copied()
                .map(Target::Object)
                .filter(|target| {
                    spell_target(
                        self.definitions,
                        &self.snapshot,
                        &targeting::Source::object(self.definitions, &self.snapshot, actor, source),
                        effect,
                        *target,
                    )
                })
                .collect(),
        })
    }
}

fn activation_effect<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a Effect, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if !continuous::printed_abilities(defs, &s.state, source)
        || object.zone != Zone::Battlefield
        || object.controller != actor
        || object.tapped
        || !continuous::tap_ready(defs, s, source)
    {
        return Err(Error::IllegalObject);
    }
    let Definition::ActivatedLand { effect, .. } = &defs[&object.card] else {
        return Err(Error::IllegalObject);
    };
    if !continuous::printed_abilities(defs, &s.state, source) {
        return Err(Error::IllegalObject);
    }
    named::require_nonmana_activation(defs, s, source)?;
    Ok(effect)
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: Target,
) -> Result<(), Error> {
    let effect = activation_effect(defs, s, actor, source)?.clone();
    // Targets are selected before paying costs: targeting the source itself is legal.
    if !spell_target(
        defs,
        s,
        &targeting::Source::object(defs, s, actor, source),
        &effect,
        target,
    ) {
        return Err(Error::Target);
    }
    let wards = targeting::wards(defs, s, actor, [target]);
    let source_card = s.state.objects[&source].card.clone();
    let ability_id = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    let Definition::ActivatedLand { cost, .. } = defs[&source_card] else {
        unreachable!()
    };
    s.state.objects.get_mut(&source).unwrap().tapped = true;
    if cost == LandActivationCost::TapSacrifice {
        zones::move_cost(defs, s, source, ZoneCost::Sacrifice)?;
    }
    targeting::stack(
        s,
        Spell {
            cost_choice: None,
            object: ability_id,
            controller: actor,
            kind: SpellKind::TargetedAbility {
                source,
                source_card,
                target,
                effect,
            },
        },
        wards,
    )?;
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}

pub(super) fn fetch_types<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a BTreeSet<BasicLandType>, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if !continuous::printed_abilities(defs, &s.state, source)
        || object.zone != Zone::Battlefield
        || object.controller != actor
        || object.tapped
        || !continuous::tap_ready(defs, s, source)
    {
        return Err(Error::IllegalObject);
    }
    let Definition::FetchLand { types } = &defs[&object.card] else {
        return Err(Error::IllegalObject);
    };
    named::require_nonmana_activation(defs, s, source)?;
    if !life::can_pay(defs, s, actor, 1) {
        return Err(Error::Payment);
    }
    Ok(types)
}

/// Fetchland activation pays costs now; its independent stack ability resolves
/// later. The synthetic stack identity is not a physical card in any zone.
pub(super) fn fetch(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<(), Error> {
    let types = fetch_types(defs, s, actor, source)?;
    let instructions = vec![
        Instruction::SearchLand {
            types: types.clone(),
        },
        Instruction::Shuffle,
    ];
    let source_card = s.state.objects[&source].card.clone();
    let ability_id = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.state.objects.get_mut(&source).unwrap().tapped = true;
    life::pay(defs, s, actor, 1)?;
    zones::move_cost(defs, s, source, ZoneCost::Sacrifice)?;
    s.stack.push(Spell {
        cost_choice: None,
        object: ability_id,
        controller: actor,
        kind: SpellKind::Ability {
            source,
            source_card,
            instructions,
        },
    });
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}
pub(super) fn matches_current(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    requested: &BTreeSet<BasicLandType>,
) -> bool {
    if let Some(value) = continuous::current(defs, state, id) {
        return value.types.contains(&CardType::Land)
            && requested
                .iter()
                .any(|t| value.subtypes.contains(&format!("{t:?}")));
    }
    matches_types(&defs[&state.objects[&id].card], requested)
}
pub(super) fn matches_types(def: &Definition, requested: &BTreeSet<BasicLandType>) -> bool {
    match def {
        Definition::TypedLand { types } | Definition::TriggeredLand { types, .. } => {
            !types.is_disjoint(requested)
        }
        Definition::BasicLand { mana } => requested.iter().any(|t| t.mana() == *mana),
        _ => false,
    }
}
