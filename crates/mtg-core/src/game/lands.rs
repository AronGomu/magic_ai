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
    pub(super) const ALL: [Self; 5] = [
        Self::Plains,
        Self::Island,
        Self::Swamp,
        Self::Mountain,
        Self::Forest,
    ];

    pub fn subtype(self) -> &'static str {
        match self {
            Self::Plains => "Plains",
            Self::Island => "Island",
            Self::Swamp => "Swamp",
            Self::Mountain => "Mountain",
            Self::Forest => "Forest",
        }
    }

    pub(super) fn intrinsic_ability(self) -> &'static str {
        match self {
            Self::Plains => "{T}: Add {W}",
            Self::Island => "{T}: Add {U}",
            Self::Swamp => "{T}: Add {B}",
            Self::Mountain => "{T}: Add {R}",
            Self::Forest => "{T}: Add {G}",
        }
    }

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

/// Minimum number of other lands with any of these current basic land subtypes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandTypeCount {
    pub types: BTreeSet<BasicLandType>,
    pub minimum: u16,
}

/// Land subtype names in CR 205.3i. Other subtype families survive CR 305.7.
pub(super) fn is_land_subtype(name: &str) -> bool {
    BasicLandType::ALL.iter().any(|t| t.subtype() == name)
        || matches!(
            name,
            "Cave"
                | "Desert"
                | "Gate"
                | "Lair"
                | "Locus"
                | "Mine"
                | "Planet"
                | "Power-Plant"
                | "Sphere"
                | "Tower"
                | "Town"
                | "Urza’s"
                | "Urza's"
        )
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapAbility {
    pub cost: ManaCost,
    pub instructions: Vec<Instruction>,
}

impl Definition {
    /// A printed untargeted nonmana ability supported by the activation form.
    pub fn tap_ability(&self) -> Option<&TapAbility> {
        match self {
            Self::UtilityLand { tap_ability, .. }
            | Self::Artifact {
                ability: Some(ArtifactAbility::Tap(tap_ability) | ArtifactAbility::Pay(tap_ability)),
                ..
            } => Some(tap_ability),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapAbilityPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub cost: ManaCost,
    pub available: [u16; 6],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instructions: Vec<Instruction>,
}

impl Game<'_> {
    pub(super) fn has_activation_target(&self, actor: Player, source: ObjectId) -> bool {
        let Ok(effect) = activation_effect(self.definitions, &self.snapshot, actor, source) else {
            return false;
        };
        let targeting_source = targeting::Source::ability(self.definitions, &self.snapshot, actor, source);
        self.snapshot
            .state
            .objects
            .keys()
            .copied()
            .map(Target::Object)
            .any(|target| {
                spell_target(self.definitions, &self.snapshot, &targeting_source, effect, target)
            })
    }

    pub fn activation_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<ActivationPrompt, Error> {
        self.require_priority(actor)?;
        let effect = activation_effect(self.definitions, &self.snapshot, actor, source)?;
        let targeting_source = targeting::Source::ability(self.definitions, &self.snapshot, actor, source);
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
                        &targeting_source,
                        effect,
                        *target,
                    )
                })
                .collect(),
        })
    }

    pub fn tap_ability_prompt_for_payment(
        &self,
        actor: Player,
        source: ObjectId,
        staged: bool,
    ) -> Result<TapAbilityPrompt, Error> {
        self.require_priority(actor)?;
        let (ability, _) = tap_ability(self.definitions, &self.snapshot, actor, source)?;
        let available = self.snapshot.mana[actor.index()];
        if !staged && !can_pay(&ability.cost, &available) {
            return Err(Error::Payment);
        }
        Ok(TapAbilityPrompt {
            actor,
            source,
            cost: ability.cost.clone(),
            available,
            instructions: ability.instructions.clone(),
        })
    }
}

fn tap_source(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<(), Error> {
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if object.zone != Zone::Battlefield
        || object.controller != actor
        || object.tapped
        || !continuous::tap_ready(defs, s, source)
    {
        return Err(Error::IllegalObject);
    }
    Ok(())
}

fn tap_ability<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<(&'a TapAbility, bool), Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if object.zone != Zone::Battlefield || object.controller != actor {
        return Err(Error::IllegalObject);
    }
    let definition = s.state.faces(object).definition(defs);
    let ability = definition.tap_ability().ok_or(Error::IllegalObject)?;
    let requires_tap = !matches!(
        definition,
        Definition::Artifact {
            ability: Some(ArtifactAbility::Pay(_)),
            ..
        }
    );
    if requires_tap {
        tap_source(defs, s, actor, source)?;
    }
    prohibitions::check_nonmana_activation(defs, s, source)?;
    Ok((ability, requires_tap))
}

pub(super) fn activate_tap_ability(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let (ability, requires_tap) = tap_ability(defs, s, actor, source)?;
    let source_card = s.state.objects[&source].card.clone();
    // Funding occurs before the final tap cost. Using the source for mana
    // would leave it unable to pay that cost.
    match mana_payment::prepare(defs, s, actor, &ability.cost, payment, |s| {
        if requires_tap {
            tap_source(defs, s, actor, source)
        } else {
            Ok(())
        }
    }) {
        Err(Error::ManaPaymentPreview(mut prompt)) if requires_tap => {
            prompt.mana_sources.retain(|m| m.source != source);
            return Err(Error::ManaPaymentPreview(prompt));
        }
        result => result?,
    }
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    mana_payment::deduct(s, actor, payment);
    if requires_tap {
        s.state.objects.get_mut(&source).unwrap().tapped = true;
    }
    s.stack.push(Spell {
        cost_choice: None,
        object,
        controller: actor,
        kind: SpellKind::Ability {
            source,
            source_card,
            instructions: ability.instructions.clone(),
        },
    });
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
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
    tap_source(defs, s, actor, source)?;
    let object = &s.state.objects[&source];
    let Definition::ActivatedLand { effect, .. } = &defs[&object.card] else {
        return Err(Error::IllegalObject);
    };
    prohibitions::check_nonmana_activation(defs, s, source)?;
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
        &targeting::Source::ability(defs, s, actor, source),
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

pub(super) fn fetch_definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a Definition, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    tap_source(defs, s, actor, source)?;
    let object = &s.state.objects[&source];
    let definition = &defs[&object.card];
    if !matches!(
        definition,
        Definition::FetchLand { .. } | Definition::BasicFetchLand
    ) {
        return Err(Error::IllegalObject);
    }
    prohibitions::check_nonmana_activation(defs, s, source)?;
    if !life::can_pay(defs, s, actor, 1) {
        return Err(Error::Payment);
    }
    Ok(definition)
}

/// Fetchland activation pays costs now; its independent stack ability resolves
/// later. The synthetic stack identity is not a physical card in any zone.
pub(super) fn fetch(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<(), Error> {
    let search = match fetch_definition(defs, s, actor, source)? {
        Definition::FetchLand { types } => Instruction::SearchLand {
            types: types.clone(),
        },
        Definition::BasicFetchLand => Instruction::SearchBasicLand,
        _ => unreachable!(),
    };
    let instructions = vec![search, Instruction::Shuffle];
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
        return requested.iter().any(|t| value.has_basic_land_type(*t));
    }
    matches_types(&defs[&state.objects[&id].card], requested)
}
pub(super) fn matches_search(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    types: &BTreeSet<BasicLandType>,
    basic_only: bool,
) -> bool {
    if !basic_only {
        return matches_current(defs, state, id, types);
    }
    if let Some(value) = continuous::current(defs, state, id) {
        return value.types.contains(&CardType::Land) && value.supertypes.contains("Basic");
    }
    matches!(
        state.faces(&state.objects[&id]).definition(defs),
        Definition::BasicLand { .. }
    )
}
pub(super) fn matches_types(def: &Definition, requested: &BTreeSet<BasicLandType>) -> bool {
    match def {
        Definition::TypedLand { types, .. }
        | Definition::CreatureLand { types, .. }
        | Definition::TriggeredLand { types, .. } => !types.is_disjoint(requested),
        Definition::BasicLand { mana } => requested.iter().any(|t| t.mana() == *mana),
        _ => false,
    }
}
