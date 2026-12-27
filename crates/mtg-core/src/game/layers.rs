//! Ordered characteristic evaluation. `evaluate` retains the explicit kernel API;
//! authoritative games use `continuous` to allocate clocks/identities and call
//! `evaluate_runtime`, which derives and reevaluates dependencies from predicates
//! and source-ability existence after each application.
use super::*;
use std::num::NonZeroU16;

pub(super) const DEVOID: &str = "Devoid";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Characteristics {
    pub zone: Zone,
    pub name: String,
    pub controller: Player,
    pub types: BTreeSet<CardType>,
    pub supertypes: BTreeSet<String>,
    pub subtypes: BTreeSet<String>,
    pub colors: BTreeSet<Color>,
    /// Stable ability identities; removing an ability removes its source guard.
    pub abilities: BTreeSet<String>,
    /// Each grant is a separate triggered ability, even when two costs match.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted_wards: Vec<WardCost>,
    pub stats: Option<(i32, i32)>,
}
impl Characteristics {
    pub(super) fn apply_devoid(&mut self) {
        if self.abilities.contains(DEVOID) {
            self.colors.clear();
        }
    }

    pub(super) fn is_nonbasic_land(&self) -> bool {
        self.types.contains(&CardType::Land) && !self.supertypes.contains("Basic")
    }

    pub(super) fn is_creature_of_any_color(&self, colors: &BTreeSet<Color>) -> bool {
        self.zone == Zone::Battlefield
            && self.types.contains(&CardType::Creature)
            && !self.colors.is_disjoint(colors)
    }

    pub(super) fn is_opposing_creature_of_type(&self, controller: Player, subtype: &str) -> bool {
        self.zone == Zone::Battlefield
            && self.controller != controller
            && self.types.contains(&CardType::Creature)
            && self.subtypes.contains(subtype)
    }

    pub(super) fn has_basic_land_type(&self, land_type: BasicLandType) -> bool {
        self.types.contains(&CardType::Land) && self.subtypes.contains(land_type.subtype())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Control,
    Text,
    Type,
    Color,
    Ability,
    BaseStats,
    ModifyStats,
    SwitchStats,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    Batch(Vec<Change>),
    LoseAbility(String),
    Control(Player),
    Name(String),
    Types {
        add: BTreeSet<CardType>,
        remove: BTreeSet<CardType>,
    },
    AddTypesAndSubtypes {
        types: BTreeSet<CardType>,
        subtypes: BTreeSet<String>,
    },
    SetCreatureType(String),
    Supertypes {
        add: BTreeSet<String>,
        remove: BTreeSet<String>,
    },
    Subtypes {
        add: BTreeSet<String>,
        remove: BTreeSet<String>,
    },
    /// Creature types can be added to creatures and kindreds (CR 205.3d, 205.3m).
    AddCreatureSubtype(String),
    /// CR 305.7. Replace a land's land subtypes and suppress its copiable
    /// abilities in layer 4. Each new basic land type gives intrinsic mana.
    SetBasicLandTypes(BTreeSet<BasicLandType>),
    Colors(BTreeSet<Color>),
    /// Leave other colors in place.
    AddColors(BTreeSet<Color>),
    RemoveAbilities,
    Ability(String),
    GrantWard(WardCost),
    BaseStats(i32, i32),
    ModifyStats(i16, i16),
    /// Apply the bonus once per full group of cards in the affected object's
    /// current controller's graveyard.
    ModifyStatsPerControllerGraveyard {
        cards: NonZeroU16,
        power: i16,
        toughness: i16,
    },
    SwitchStats,
}
impl Change {
    fn layer(&self) -> Layer {
        match self {
            Self::Batch(changes) => changes[0].layer(),
            Self::LoseAbility(_) => Layer::Ability,
            Self::Control(_) => Layer::Control,
            Self::Name(_) => Layer::Text,
            Self::AddTypesAndSubtypes { .. }
            | Self::SetCreatureType(_)
            | Self::Types { .. }
            | Self::Supertypes { .. }
            | Self::Subtypes { .. }
            | Self::AddCreatureSubtype(_)
            | Self::SetBasicLandTypes(_) => Layer::Type,
            Self::Colors(_) | Self::AddColors(_) => Layer::Color,
            Self::RemoveAbilities | Self::Ability(_) | Self::GrantWard(_) => Layer::Ability,
            Self::BaseStats(..) => Layer::BaseStats,
            Self::ModifyStats(..) | Self::ModifyStatsPerControllerGraveyard { .. } => {
                Layer::ModifyStats
            }
            Self::SwitchStats => Layer::SwitchStats,
        }
    }
    fn only_sets_land_types(&self) -> bool {
        match self {
            Self::SetBasicLandTypes(_) => true,
            Self::Batch(changes) => changes.iter().all(Self::only_sets_land_types),
            _ => false,
        }
    }

    /// Returns whether a land type was set, for deriving its mana in layer 4.
    fn apply(
        &self,
        value: &mut Characteristics,
        graveyard_sizes: Option<[usize; 2]>,
    ) -> Result<bool, LayerError> {
        match self {
            Self::Batch(changes) => {
                let mut set_land_types = false;
                for change in changes {
                    set_land_types |= change.apply(value, graveyard_sizes)?;
                }
                return Ok(set_land_types);
            }
            Self::LoseAbility(ability) => {
                value.abilities.remove(ability);
            }
            Self::Control(p) => value.controller = *p,
            Self::Name(n) => value.name.clone_from(n),
            Self::Types { add, remove } => {
                value.types.retain(|t| !remove.contains(t));
                value.types.extend(add);
            }
            Self::AddTypesAndSubtypes { types, subtypes } => {
                value.types.extend(types);
                value.subtypes.extend(subtypes.iter().cloned());
            }
            Self::SetCreatureType(subtype) => {
                // CR 205.1a. Instant and sorcery card types are retained.
                value
                    .types
                    .retain(|t| matches!(t, CardType::Instant | CardType::Sorcery));
                value.types.insert(CardType::Creature);
                value.subtypes = [subtype.clone()].into();
            }
            Self::Supertypes { add, remove } => {
                value.supertypes.retain(|t| !remove.contains(t));
                value.supertypes.extend(add.iter().cloned());
            }
            Self::Subtypes { add, remove } => {
                value.subtypes.retain(|t| !remove.contains(t));
                value.subtypes.extend(add.iter().cloned());
            }
            Self::AddCreatureSubtype(subtype) => {
                if value.types.contains(&CardType::Creature)
                    || value.types.contains(&CardType::Kindred)
                {
                    value.subtypes.insert(subtype.clone());
                }
            }
            Self::SetBasicLandTypes(types) => {
                if value.types.contains(&CardType::Land) {
                    value.subtypes.retain(|name| !lands::is_land_subtype(name));
                    value
                        .subtypes
                        .extend(types.iter().map(|t| t.subtype().into()));
                    // At layer 4, rules-text/copiable abilities are the only
                    // abilities present. Independent grants apply in layer 6.
                    value.abilities.clear();
                    return Ok(true);
                }
            }
            Self::Colors(c) => value.colors.clone_from(c),
            Self::AddColors(c) => value.colors.extend(c),
            Self::RemoveAbilities => {
                value.abilities.clear();
                value.granted_wards.clear();
            }
            Self::Ability(a) => {
                value.abilities.insert(a.clone());
            }
            Self::GrantWard(cost) => value.granted_wards.push(*cost),
            Self::BaseStats(p, t) => value.stats = Some((*p, *t)),
            Self::ModifyStats(p, t) => {
                modify_stats(value, i32::from(*p), i32::from(*t))?;
            }
            Self::ModifyStatsPerControllerGraveyard {
                cards,
                power,
                toughness,
            } => {
                let size =
                    graveyard_sizes.ok_or(LayerError::InvalidChange)?[value.controller.index()];
                let groups = i32::try_from(size / usize::from(cards.get()))
                    .map_err(|_| LayerError::StatOverflow)?;
                let bonus = |amount| {
                    groups
                        .checked_mul(i32::from(amount))
                        .ok_or(LayerError::StatOverflow)
                };
                modify_stats(value, bonus(*power)?, bonus(*toughness)?)?;
            }
            Self::SwitchStats => {
                if let Some((p, t)) = &mut value.stats {
                    std::mem::swap(p, t);
                }
            }
        }
        Ok(false)
    }
}

fn modify_stats(value: &mut Characteristics, power: i32, toughness: i32) -> Result<(), LayerError> {
    if let Some((p, t)) = &mut value.stats {
        *p = p.checked_add(power).ok_or(LayerError::StatOverflow)?;
        *t = t.checked_add(toughness).ok_or(LayerError::StatOverflow)?;
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Affected {
    Objects(BTreeSet<ObjectId>),
    Matching {
        zone: Zone,
        card_type: Option<CardType>,
        color: Option<Color>,
        controller: Option<Player>,
    },
    Object(ObjectId),
    ObjectControlledBy {
        object: ObjectId,
        player: Player,
    },
    BattlefieldSubtypeControlledBy {
        subtype: String,
        player: Player,
    },
    CreaturesControlledBySource,
    OtherCreaturesControlledBySource,
    CreaturesOfAnyColor(BTreeSet<Color>),
    OpposingCreaturesOfType(String),
    NonbasicLands,
    Type(CardType),
    AllObjects,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    /// Components of a single effect share identity/timestamp/source. Once it
    /// starts applying, source-ability removal cannot stop later layers (613.6).
    pub effect: u64,
    pub timestamp: u64,
    pub source: Option<(ObjectId, String)>,
    pub affected: Affected,
    pub change: Change,
    /// Same-layer semantic dependencies; cycles use timestamp order (613.8b).
    pub depends_on: BTreeSet<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerError {
    DuplicateComponent,
    InconsistentEffect,
    MissingSource,
    InvalidDependency,
    StatOverflow,
    InvalidChange,
}

const FIELD_CONTROLLER: u8 = 1 << 0;
const FIELD_TYPES: u8 = 1 << 1;
const FIELD_SUPERTYPES: u8 = 1 << 2;
const FIELD_SUBTYPES: u8 = 1 << 3;
const FIELD_COLORS: u8 = 1 << 4;
const FIELD_ABILITIES: u8 = 1 << 5;

#[derive(Clone, Copy)]
struct ReadMasks {
    already_fixed: bool,
    reads_source_guard: bool,
    reads_source_ctrl: bool,
    target_fields: u8,
}

fn change_writes(change: &Change) -> u8 {
    match change {
        Change::Batch(changes) => changes.iter().fold(0, |acc, c| acc | change_writes(c)),
        Change::Control(_) => FIELD_CONTROLLER,
        Change::Name(_)
        | Change::GrantWard(_)
        | Change::BaseStats(..)
        | Change::ModifyStats(..)
        | Change::ModifyStatsPerControllerGraveyard { .. }
        | Change::SwitchStats => 0,
        Change::Types { .. } => FIELD_TYPES,
        Change::AddTypesAndSubtypes { .. } | Change::SetCreatureType(_) => {
            FIELD_TYPES | FIELD_SUBTYPES
        }
        Change::Supertypes { .. } => FIELD_SUPERTYPES,
        Change::Subtypes { .. } | Change::AddCreatureSubtype(_) => FIELD_SUBTYPES,
        // CR 305.7: SetBasicLandTypes replaces land subtypes and clears copiable abilities.
        Change::SetBasicLandTypes(_) => FIELD_SUBTYPES | FIELD_ABILITIES,
        Change::Colors(_) | Change::AddColors(_) => FIELD_COLORS,
        Change::RemoveAbilities | Change::LoseAbility(_) | Change::Ability(_) => FIELD_ABILITIES,
    }
}

fn component_reads(
    c: &Component,
    started: &BTreeSet<u64>,
    sets: &BTreeMap<u64, Vec<ObjectId>>,
) -> ReadMasks {
    if sets.contains_key(&c.effect) {
        return ReadMasks {
            already_fixed: true,
            reads_source_guard: false,
            reads_source_ctrl: false,
            target_fields: 0,
        };
    }
    let reads_source_guard = !started.contains(&c.effect) && c.source.is_some();
    let mut reads_source_ctrl = false;
    let mut target_fields = 0;
    if c.change.only_sets_land_types() || matches!(c.change, Change::AddCreatureSubtype(_)) {
        target_fields |= FIELD_TYPES;
    }
    match &c.affected {
        Affected::AllObjects | Affected::Object(_) | Affected::Objects(_) => {}
        Affected::ObjectControlledBy { .. } => target_fields |= FIELD_CONTROLLER,
        Affected::BattlefieldSubtypeControlledBy { .. } => {
            target_fields |= FIELD_CONTROLLER | FIELD_SUBTYPES;
        }
        Affected::Matching {
            card_type,
            color,
            controller,
            ..
        } => {
            if card_type.is_some() {
                target_fields |= FIELD_TYPES;
            }
            if color.is_some() {
                target_fields |= FIELD_COLORS;
            }
            if controller.is_some() {
                target_fields |= FIELD_CONTROLLER;
            }
        }
        Affected::Type(_) => target_fields |= FIELD_TYPES,
        Affected::NonbasicLands => target_fields |= FIELD_TYPES | FIELD_SUPERTYPES,
        Affected::CreaturesOfAnyColor(_) => target_fields |= FIELD_TYPES | FIELD_COLORS,
        Affected::OpposingCreaturesOfType(_) => {
            reads_source_ctrl = c.source.is_some();
            target_fields |= FIELD_CONTROLLER | FIELD_TYPES | FIELD_SUBTYPES;
        }
        Affected::CreaturesControlledBySource | Affected::OtherCreaturesControlledBySource => {
            reads_source_ctrl = c.source.is_some();
            target_fields |= FIELD_CONTROLLER | FIELD_TYPES;
        }
    }
    ReadMasks {
        already_fixed: false,
        reads_source_guard,
        reads_source_ctrl,
        target_fields,
    }
}

fn can_second_affect_first(
    sec_writes: u8,
    sec_ids: &[ObjectId],
    first: &Component,
    reads: ReadMasks,
) -> bool {
    if reads.already_fixed || sec_writes == 0 || sec_ids.is_empty() {
        return false;
    }
    if reads.reads_source_guard
        && (sec_writes & FIELD_ABILITIES) != 0
        && let Some((source_id, _)) = &first.source
        && sec_ids.binary_search(source_id).is_ok()
    {
        return true;
    }
    if reads.reads_source_ctrl
        && (sec_writes & FIELD_CONTROLLER) != 0
        && let Some((source_id, _)) = &first.source
        && sec_ids.binary_search(source_id).is_ok()
    {
        return true;
    }
    if (sec_writes & reads.target_fields) == 0 {
        return false;
    }
    match &first.affected {
        Affected::Object(target) | Affected::ObjectControlledBy { object: target, .. } => {
            sec_ids.binary_search(target).is_ok()
        }
        Affected::Objects(targets) => sec_ids.iter().any(|id| targets.contains(id)),
        _ => true,
    }
}

/// Re-evaluate from immutable base values every time, never from the prior result.
/// Printed Devoid applies before other layer-5 effects. Other CDA effects,
/// copy/text substitution, dependency discovery and duration/control readiness
/// are caller obligations. Graveyard-size modifiers require the runtime's
/// card counts, which are absent from these characteristic-only inputs.
pub fn evaluate(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
    let any_devoid = base.values().any(|v| v.abilities.contains(DEVOID));
    let mut rt = StagedRuntime::new(base.clone(), components.to_vec(), None, any_devoid)?;
    rt.run_through_type()?;
    rt.run_color_and_ability()?;
    rt.run_stats()?;
    Ok(rt.finish())
}
#[cfg(test)]
pub(super) fn evaluate_runtime(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
    graveyard_sizes: [usize; 2],
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
    let any_devoid = base.values().any(|v| v.abilities.contains(DEVOID));
    let mut rt = StagedRuntime::new(
        base.clone(),
        components.to_vec(),
        Some(graveyard_sizes),
        any_devoid,
    )?;
    rt.run_through_type()?;
    rt.run_color_and_ability()?;
    rt.run_stats()?;
    Ok(rt.finish())
}

pub(super) struct StagedRuntime {
    values: BTreeMap<ObjectId, Characteristics>,
    graveyard_sizes: Option<[usize; 2]>,
    any_devoid: bool,
    seen: BTreeSet<(u64, Layer)>,
    identities: BTreeMap<u64, (u64, Option<(ObjectId, String)>)>,
    by_layer: [Vec<Component>; 8],
    started: BTreeSet<u64>,
    affected_sets: BTreeMap<u64, Vec<ObjectId>>,
}

impl StagedRuntime {
    pub(super) fn new(
        values: BTreeMap<ObjectId, Characteristics>,
        components: Vec<Component>,
        graveyard_sizes: Option<[usize; 2]>,
        any_devoid: bool,
    ) -> Result<Self, LayerError> {
        let mut rt = Self {
            values,
            graveyard_sizes,
            any_devoid,
            seen: BTreeSet::new(),
            identities: BTreeMap::new(),
            by_layer: Default::default(),
            started: BTreeSet::new(),
            affected_sets: BTreeMap::new(),
        };
        rt.add_components(components, None)?;
        Ok(rt)
    }

    pub(super) fn add_components(
        &mut self,
        components: Vec<Component>,
        min_layer: Option<Layer>,
    ) -> Result<(), LayerError> {
        for c in &components {
            validate_change(&c.change)?;
            let layer = c.change.layer();
            debug_assert!(min_layer.is_none_or(|min| layer >= min));
            if !self.seen.insert((c.effect, layer)) {
                return Err(LayerError::DuplicateComponent);
            }
            if let Some(previous) = self.identities.get(&c.effect) {
                if previous.0 != c.timestamp || previous.1 != c.source {
                    return Err(LayerError::InconsistentEffect);
                }
            } else {
                self.identities
                    .insert(c.effect, (c.timestamp, c.source.clone()));
            }
            if c.source
                .as_ref()
                .is_some_and(|(id, _)| !self.values.contains_key(id))
            {
                return Err(LayerError::MissingSource);
            }
        }
        for c in &components {
            let layer = c.change.layer();
            if c.depends_on
                .iter()
                .any(|id| !self.seen.contains(&(*id, layer)))
            {
                return Err(LayerError::InvalidDependency);
            }
        }
        for c in components {
            let idx = c.change.layer() as usize;
            self.by_layer[idx].push(c);
        }
        Ok(())
    }

    pub(super) fn values(&self) -> &BTreeMap<ObjectId, Characteristics> {
        &self.values
    }

    pub(super) fn values_mut(&mut self) -> &mut BTreeMap<ObjectId, Characteristics> {
        &mut self.values
    }

    pub(super) fn run_through_type(&mut self) -> Result<(), LayerError> {
        for layer in [Layer::Control, Layer::Text, Layer::Type] {
            self.run_layer(layer)?;
        }
        Ok(())
    }

    pub(super) fn run_color_and_ability(&mut self) -> Result<(), LayerError> {
        for layer in [Layer::Color, Layer::Ability] {
            self.run_layer(layer)?;
        }
        Ok(())
    }

    pub(super) fn run_stats(&mut self) -> Result<(), LayerError> {
        for layer in [Layer::BaseStats, Layer::ModifyStats, Layer::SwitchStats] {
            self.run_layer(layer)?;
        }
        Ok(())
    }

    pub(super) fn finish(self) -> BTreeMap<ObjectId, Characteristics> {
        self.values
    }

    fn run_layer(&mut self, layer: Layer) -> Result<(), LayerError> {
        if layer == Layer::Color && self.any_devoid {
            for value in self.values.values_mut() {
                value.apply_devoid();
            }
        }
        let mut layer_components = std::mem::take(&mut self.by_layer[layer as usize]);
        if layer_components.is_empty() {
            return Ok(());
        }
        layer_components.sort_by_key(|c| (c.timestamp, c.effect));
        let mut active: Vec<usize> = (0..layer_components.len()).collect();
        let mut lands_with_set_types = BTreeSet::new();
        let infer_deps = self.graveyard_sizes.is_some() && layer < Layer::BaseStats;
        let write_masks: Vec<u8> = if infer_deps && layer_components.len() > 1 {
            layer_components
                .iter()
                .map(|c| change_writes(&c.change))
                .collect()
        } else {
            Vec::new()
        };
        let mut deps: Vec<Vec<usize>> = vec![Vec::new(); layer_components.len()];
        let mut before_plans: Vec<Option<Vec<ObjectId>>> = Vec::new();
        let mut read_masks: Vec<ReadMasks> = Vec::new();
        let mut candidates: Vec<(usize, usize)> = Vec::new();
        let mut overlay: Vec<(ObjectId, Characteristics)> = Vec::new();

        while !active.is_empty() {
            let (ready_pos, precomputed_plan) = if active.len() == 1 {
                (0, None)
            } else {
                for &idx in &active {
                    deps[idx].clear();
                }
                let mut any_pending_dep = false;
                // Preserve explicit semantic dependencies from `layers::evaluate`.
                for &idx in &active {
                    let c = &layer_components[idx];
                    if !c.depends_on.is_empty() {
                        for &other_idx in &active {
                            if c.depends_on.contains(&layer_components[other_idx].effect) {
                                deps[idx].push(other_idx);
                                any_pending_dep = true;
                            }
                        }
                    }
                }
                before_plans.clear();
                if infer_deps {
                    read_masks.clear();
                    for &idx in &active {
                        let c = &layer_components[idx];
                        before_plans.push(plan(c, &self.values, &self.started, &self.affected_sets));
                        read_masks.push(component_reads(c, &self.started, &self.affected_sets));
                    }
                    // Outer over `second`, inner over `first`: compute `second`'s overlay
                    // at most once and only when at least one `first` is not statically independent.
                    for (sec_pos, &sec_idx) in active.iter().enumerate() {
                        let Some(sec_ids) = before_plans[sec_pos].as_deref() else {
                            continue;
                        };
                        let sec_writes = write_masks[sec_idx];
                        if sec_writes == 0 || sec_ids.is_empty() {
                            continue;
                        }
                        candidates.clear();
                        for (first_pos, &first_idx) in active.iter().enumerate() {
                            if first_pos == sec_pos {
                                continue;
                            }
                            if can_second_affect_first(
                                sec_writes,
                                sec_ids,
                                &layer_components[first_idx],
                                read_masks[first_pos],
                            ) {
                                candidates.push((first_pos, first_idx));
                            }
                        }
                        if candidates.is_empty() {
                            continue;
                        }
                        overlay.clear();
                        overlay.reserve(sec_ids.len());
                        let sec_change = &layer_components[sec_idx].change;
                        for &id in sec_ids {
                            let mut value = self.values[&id].clone();
                            sec_change.apply(&mut value, self.graveyard_sizes)?;
                            overlay.push((id, value));
                        }
                        for &(first_pos, first_idx) in &candidates {
                            if plan_differs_with_overlay(
                                &layer_components[first_idx],
                                before_plans[first_pos].as_deref(),
                                &self.values,
                                &overlay,
                                &self.started,
                                &self.affected_sets,
                            ) && !deps[first_idx].contains(&sec_idx)
                            {
                                deps[first_idx].push(sec_idx);
                                any_pending_dep = true;
                            }
                        }
                    }
                }
                let ready_pos = if !any_pending_dep {
                    0
                } else {
                    // `active` is sorted by `(timestamp, effect)`, so the first ready
                    // entry is guaranteed to be the minimum by `(timestamp, effect)`.
                    select_ready_position(&active, &deps)
                };
                let pre = if infer_deps {
                    Some(std::mem::take(&mut before_plans[ready_pos]))
                } else {
                    None
                };
                (ready_pos, pre)
            };

            let idx = active.remove(ready_pos);
            let c = &layer_components[idx];
            let planned = match precomputed_plan {
                Some(p) => p,
                None => plan(c, &self.values, &self.started, &self.affected_sets),
            };
            let Some(affected) = planned else {
                continue;
            };
            let affected_entry = self.affected_sets.entry(c.effect).or_insert(affected);
            self.started.insert(c.effect);
            for &id in affected_entry.iter() {
                let value = self.values.get_mut(&id).unwrap();
                if c.change.apply(value, self.graveyard_sizes)? {
                    lands_with_set_types.insert(id);
                }
            }
        }
        // Include any subsequent type-layer changes before layer 6 can
        // remove the mana abilities.
        for id in lands_with_set_types {
            let value = self.values.get_mut(&id).unwrap();
            value.abilities = BasicLandType::ALL
                .into_iter()
                .filter(|t| value.has_basic_land_type(*t))
                .map(|t| t.intrinsic_ability().into())
                .collect();
        }
        Ok(())
    }
}

fn select_ready_position(active: &[usize], deps: &[Vec<usize>]) -> usize {
    let n = deps.len();
    let mut in_active = vec![false; n];
    for &idx in active {
        in_active[idx] = true;
    }
    let mut visited = vec![false; n];
    let mut group = Vec::new();
    for (pos, &root) in active.iter().enumerate() {
        group.clear();
        for &other in active {
            if reaches_idx(deps, &in_active, root, other, &mut visited)
                && reaches_idx(deps, &in_active, other, root, &mut visited)
            {
                group.push(other);
            }
        }
        let ready = group.iter().all(|&member| {
            deps[member]
                .iter()
                .all(|dep| !in_active[*dep] || group.contains(dep))
        });
        if ready {
            return pos;
        }
    }
    unreachable!("finite non-empty dependency graph always has a sink SCC")
}

fn reaches_idx(
    deps: &[Vec<usize>],
    in_active: &[bool],
    from: usize,
    to: usize,
    visited: &mut [bool],
) -> bool {
    if from == to {
        return true;
    }
    visited.fill(false);
    let mut stack = vec![from];
    visited[from] = true;
    while let Some(cur) = stack.pop() {
        for &next in &deps[cur] {
            if !in_active[next] {
                continue;
            }
            if next == to {
                return true;
            }
            if !visited[next] {
                visited[next] = true;
                stack.push(next);
            }
        }
    }
    false
}

#[inline]
fn object_matches_change_filter(
    only_sets_land_types: bool,
    add_creature_subtype: bool,
    v: &Characteristics,
) -> bool {
    (!only_sets_land_types || v.types.contains(&CardType::Land))
        && (!add_creature_subtype
            || v.types.contains(&CardType::Creature)
            || v.types.contains(&CardType::Kindred))
}

#[inline]
fn object_matches(
    c: &Component,
    only_sets_land_types: bool,
    add_creature_subtype: bool,
    source_controller: Option<Player>,
    id: ObjectId,
    v: &Characteristics,
) -> bool {
    if !object_matches_change_filter(only_sets_land_types, add_creature_subtype, v) {
        return false;
    }
    match &c.affected {
        Affected::AllObjects => true,
        Affected::Object(target) => id == *target,
        Affected::ObjectControlledBy { object, player } => id == *object && v.controller == *player,
        Affected::BattlefieldSubtypeControlledBy { subtype, player } => {
            v.zone == Zone::Battlefield && v.controller == *player && v.subtypes.contains(subtype)
        }
        Affected::Objects(ids) => ids.contains(&id),
        Affected::Matching {
            zone,
            card_type,
            color,
            controller,
        } => {
            v.zone == *zone
                && card_type.is_none_or(|t| v.types.contains(&t))
                && color.is_none_or(|col| v.colors.contains(&col))
                && controller.is_none_or(|p| v.controller == p)
        }
        Affected::Type(t) => v.types.contains(t),
        Affected::NonbasicLands => v.zone == Zone::Battlefield && v.is_nonbasic_land(),
        Affected::CreaturesOfAnyColor(colors) => v.is_creature_of_any_color(colors),
        Affected::OpposingCreaturesOfType(subtype) => source_controller
            .is_some_and(|controller| v.is_opposing_creature_of_type(controller, subtype)),
        Affected::CreaturesControlledBySource | Affected::OtherCreaturesControlledBySource => {
            v.zone == Zone::Battlefield
                && Some(v.controller) == source_controller
                && v.types.contains(&CardType::Creature)
                && (c.affected != Affected::OtherCreaturesControlledBySource
                    || c.source.as_ref().is_some_and(|(source, _)| *source != id))
        }
    }
}

fn plan(
    c: &Component,
    values: &BTreeMap<ObjectId, Characteristics>,
    started: &BTreeSet<u64>,
    sets: &BTreeMap<u64, Vec<ObjectId>>,
) -> Option<Vec<ObjectId>> {
    if let Some(ids) = sets.get(&c.effect) {
        return Some(ids.clone());
    }
    if !started.contains(&c.effect)
        && c.source
            .as_ref()
            .is_some_and(|(id, a)| !values[id].abilities.contains(a))
    {
        return None;
    }
    let only_sets_land_types = c.change.only_sets_land_types();
    let add_creature_subtype = matches!(c.change, Change::AddCreatureSubtype(_));
    match &c.affected {
        Affected::Object(target) => {
            let mut ids = Vec::new();
            if let Some(v) = values.get(target)
                && object_matches_change_filter(only_sets_land_types, add_creature_subtype, v)
            {
                ids.push(*target);
            }
            return Some(ids);
        }
        Affected::ObjectControlledBy { object, player } => {
            let mut ids = Vec::new();
            if let Some(v) = values.get(object)
                && v.controller == *player
                && object_matches_change_filter(only_sets_land_types, add_creature_subtype, v)
            {
                ids.push(*object);
            }
            return Some(ids);
        }
        Affected::Objects(targets) => {
            let mut ids = Vec::with_capacity(targets.len());
            for &target in targets {
                if let Some(v) = values.get(&target)
                    && object_matches_change_filter(only_sets_land_types, add_creature_subtype, v)
                {
                    ids.push(target);
                }
            }
            return Some(ids);
        }
        _ => {}
    }
    let source_controller = c.source.as_ref().map(|(id, _)| values[id].controller);
    Some(
        values
            .iter()
            .filter(|&(id, v)| {
                object_matches(
                    c,
                    only_sets_land_types,
                    add_creature_subtype,
                    source_controller,
                    *id,
                    v,
                )
            })
            .map(|(&id, _)| id)
            .collect(),
    )
}

fn plan_differs_with_overlay(
    first: &Component,
    before: Option<&[ObjectId]>,
    values: &BTreeMap<ObjectId, Characteristics>,
    overlay: &[(ObjectId, Characteristics)],
    started: &BTreeSet<u64>,
    sets: &BTreeMap<u64, Vec<ObjectId>>,
) -> bool {
    if sets.contains_key(&first.effect) {
        return false;
    }
    let lookup = |id: ObjectId| -> &Characteristics {
        match overlay.binary_search_by_key(&id, |(k, _)| *k) {
            Ok(pos) => &overlay[pos].1,
            Err(_) => &values[&id],
        }
    };
    let after_guard_ok = started.contains(&first.effect)
        || !first
            .source
            .as_ref()
            .is_some_and(|(id, a)| !lookup(*id).abilities.contains(a));
    let before_ids = match (before, after_guard_ok) {
        (None, false) => return false,
        (None, true) | (Some(_), false) => return true,
        (Some(ids), true) => ids,
    };
    let only_sets_land_types = first.change.only_sets_land_types();
    let add_creature_subtype = matches!(first.change, Change::AddCreatureSubtype(_));
    let before_src_ctrl = first.source.as_ref().map(|(id, _)| values[id].controller);
    let after_src_ctrl = first.source.as_ref().map(|(id, _)| lookup(*id).controller);
    if before_src_ctrl == after_src_ctrl {
        for (id, after_v) in overlay {
            let before_match = object_matches(
                first,
                only_sets_land_types,
                add_creature_subtype,
                before_src_ctrl,
                *id,
                &values[id],
            );
            let after_match = object_matches(
                first,
                only_sets_land_types,
                add_creature_subtype,
                after_src_ctrl,
                *id,
                after_v,
            );
            if before_match != after_match {
                return true;
            }
        }
        false
    } else {
        let mut cursor = 0usize;
        for (&id, orig_v) in values {
            let after_v = match overlay.binary_search_by_key(&id, |(k, _)| *k) {
                Ok(pos) => &overlay[pos].1,
                Err(_) => orig_v,
            };
            let matches_after = object_matches(
                first,
                only_sets_land_types,
                add_creature_subtype,
                after_src_ctrl,
                id,
                after_v,
            );
            let in_before = before_ids.get(cursor) == Some(&id);
            if matches_after != in_before {
                return true;
            }
            if in_before {
                cursor += 1;
            }
        }
        cursor != before_ids.len()
    }
}
pub(super) fn validate_change(change: &Change) -> Result<(), LayerError> {
    if matches!(change, Change::SetBasicLandTypes(types) if types.is_empty()) {
        return Err(LayerError::InvalidChange);
    }
    if let Change::Batch(changes) = change {
        let Some(first) = changes.first() else {
            return Err(LayerError::InvalidChange);
        };
        for child in changes {
            validate_change(child)?;
            if child.layer() != first.layer() {
                return Err(LayerError::InvalidChange);
            }
        }
    }
    Ok(())
}
pub(super) fn grouped(changes: &[Change]) -> Result<Vec<Change>, LayerError> {
    let mut groups: BTreeMap<Layer, Vec<Change>> = BTreeMap::new();
    for change in changes {
        validate_change(change)?;
        groups
            .entry(change.layer())
            .or_default()
            .push(change.clone());
    }
    Ok(groups.into_values().map(Change::Batch).collect())
}

#[cfg(test)]
pub(super) fn evaluate_runtime_reference(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
    graveyard_sizes: [usize; 2],
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
    let graveyard_sizes = Some(graveyard_sizes);
    let mut seen = BTreeSet::new();
    let mut identities = BTreeMap::new();
    for c in components {
        validate_change(&c.change)?;
        if !seen.insert((c.effect, c.change.layer())) {
            return Err(LayerError::DuplicateComponent);
        }
        if let Some(previous) = identities.insert(c.effect, (c.timestamp, &c.source))
            && previous != (c.timestamp, &c.source)
        {
            return Err(LayerError::InconsistentEffect);
        }
        if c.source
            .as_ref()
            .is_some_and(|(id, _)| !base.contains_key(id))
        {
            return Err(LayerError::MissingSource);
        }
    }
    for c in components {
        if c.depends_on
            .iter()
            .any(|id| !seen.contains(&(*id, c.change.layer())))
        {
            return Err(LayerError::InvalidDependency);
        }
    }
    let mut values = base.clone();
    let mut started = BTreeSet::new();
    let mut affected_sets = BTreeMap::new();
    for layer in [
        Layer::Control,
        Layer::Text,
        Layer::Type,
        Layer::Color,
        Layer::Ability,
        Layer::BaseStats,
        Layer::ModifyStats,
        Layer::SwitchStats,
    ] {
        if layer == Layer::Color {
            for value in values.values_mut() {
                value.apply_devoid();
            }
        }
        let mut lands_with_set_types = BTreeSet::new();
        let mut pending: BTreeMap<_, _> = components
            .iter()
            .filter(|c| c.change.layer() == layer)
            .map(|c| (c.effect, c))
            .collect();
        while !pending.is_empty() {
            let mut inferred: Vec<Component> = pending.values().map(|c| (*c).clone()).collect();
            if graveyard_sizes.is_some() && layer < Layer::BaseStats {
                for first in &mut inferred {
                    let before = plan(first, &values, &started, &affected_sets);
                    for second in pending
                        .values()
                        .filter(|second| second.effect != first.effect)
                    {
                        let mut after = values.clone();
                        if let Some(ids) = plan(second, &values, &started, &affected_sets) {
                            for id in ids {
                                second
                                    .change
                                    .apply(after.get_mut(&id).unwrap(), graveyard_sizes)?;
                            }
                        }
                        if before != plan(first, &after, &started, &affected_sets) {
                            first.depends_on.insert(second.effect);
                        }
                    }
                }
            }
            let graph: BTreeMap<_, _> = inferred.iter().map(|c| (c.effect, c)).collect();
            let ready = graph
                .values()
                .filter(|c| {
                    let group = cycle_group_ref(&graph, c.effect);
                    group.iter().all(|id| {
                        graph[id].depends_on.iter().all(|dependency| {
                            !pending.contains_key(dependency) || group.contains(dependency)
                        })
                    })
                })
                .min_by_key(|c| (c.timestamp, c.effect))
                .unwrap();
            let c = *ready;
            pending.remove(&c.effect);
            let Some(affected) = plan(c, &values, &started, &affected_sets) else {
                continue;
            };
            let affected = affected_sets.entry(c.effect).or_insert(affected).clone();
            started.insert(c.effect);
            for id in affected {
                let value = values.get_mut(&id).unwrap();
                if c.change.apply(value, graveyard_sizes)? {
                    lands_with_set_types.insert(id);
                }
            }
        }
        for id in lands_with_set_types {
            let value = values.get_mut(&id).unwrap();
            value.abilities = BasicLandType::ALL
                .into_iter()
                .filter(|t| value.has_basic_land_type(*t))
                .map(|t| t.intrinsic_ability().into())
                .collect();
        }
    }
    Ok(values)
}

#[cfg(test)]
fn cycle_group_ref(pending: &BTreeMap<u64, &Component>, root: u64) -> BTreeSet<u64> {
    pending
        .keys()
        .copied()
        .filter(|id| {
            reaches_ref(pending, root, *id, &mut BTreeSet::new())
                && reaches_ref(pending, *id, root, &mut BTreeSet::new())
        })
        .collect()
}

#[cfg(test)]
fn reaches_ref(
    pending: &BTreeMap<u64, &Component>,
    from: u64,
    to: u64,
    visited: &mut BTreeSet<u64>,
) -> bool {
    from == to
        || (visited.insert(from)
            && pending.get(&from).is_some_and(|c| {
                c.depends_on
                    .iter()
                    .any(|d| reaches_ref(pending, *d, to, visited))
            }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> BTreeMap<ObjectId, Characteristics> {
        [(
            ObjectId(1),
            Characteristics {
                zone: Zone::Battlefield,
                name: "Gideon Jura".into(),
                controller: Player::One,
                types: [CardType::Planeswalker].into(),
                supertypes: ["Legendary".into()].into(),
                subtypes: Default::default(),
                colors: [Color::White].into(),
                abilities: ["animate".into()].into(),
                granted_wards: vec![],
                stats: None,
            },
        )]
        .into()
    }
    fn component(effect: u64, timestamp: u64, change: Change) -> Component {
        Component {
            effect,
            timestamp,
            source: None,
            affected: Affected::Object(ObjectId(1)),
            change,
            depends_on: Default::default(),
        }
    }
    #[test]
    fn order_animation_and_ability_removal_reapplication() {
        let mut animation = component(
            1,
            1,
            Change::AddTypesAndSubtypes {
                types: [CardType::Creature].into(),
                subtypes: ["Human".into(), "Soldier".into()].into(),
            },
        );
        animation.source = Some((ObjectId(1), "animate".into()));
        let mut stats = component(1, 1, Change::BaseStats(6, 6));
        stats.source = animation.source.clone();
        let effects = vec![
            component(4, 4, Change::Ability("haste".into())),
            component(3, 3, Change::RemoveAbilities),
            stats,
            animation,
        ];
        let result = evaluate(&base(), &effects).unwrap();
        assert_eq!(result[&ObjectId(1)].stats, Some((6, 6)));
        assert!(result[&ObjectId(1)].subtypes.contains("Human"));
        assert!(result[&ObjectId(1)].subtypes.contains("Soldier"));
        assert!(result[&ObjectId(1)].types.contains(&CardType::Planeswalker));
        assert!(result[&ObjectId(1)].types.contains(&CardType::Creature));
        assert_eq!(result[&ObjectId(1)].abilities, ["haste".into()].into());
        assert_eq!(base()[&ObjectId(1)].stats, None);
        // Removing the producer before its first layer prevents starting it.
        let mut b = base();
        b.get_mut(&ObjectId(1)).unwrap().abilities.clear();
        assert_eq!(evaluate(&b, &effects).unwrap()[&ObjectId(1)].stats, None);
    }
    #[test]
    fn dependencies_override_timestamps_and_reconsider_cycle_dependents() {
        let mut red = component(1, 10, Change::Colors([Color::Red].into()));
        let mut blue = component(2, 20, Change::Colors([Color::Blue].into()));
        red.depends_on.insert(2);
        assert_eq!(
            evaluate(&base(), &[red.clone(), blue.clone()]).unwrap()[&ObjectId(1)].colors,
            [Color::Red].into()
        );
        blue.depends_on.insert(1);
        let mut green = component(3, 0, Change::Colors([Color::Green].into()));
        green.depends_on.insert(1);
        // Red applies first in the loop. Green depends only on Red, so it is
        // now ready alongside Blue; Green's earlier timestamp puts it before
        // Blue. It must not wait for an already-broken whole cycle (613.8c).
        assert_eq!(
            evaluate(&base(), &[green, blue, red]).unwrap()[&ObjectId(1)].colors,
            [Color::Blue].into()
        );
    }
    #[test]
    fn type_layer_selects_before_later_color_and_control_selects_anthem() {
        let mut b = base();
        b.insert(
            ObjectId(2),
            Characteristics {
                name: "Knight".into(),
                controller: Player::Two,
                types: [CardType::Creature].into(),
                stats: Some((2, 2)),
                ..b[&ObjectId(1)].clone()
            },
        );
        let control = component(1, 1, Change::Control(Player::Two));
        let mut anthem = component(2, 2, Change::ModifyStats(1, 1));
        anthem.source = Some((ObjectId(1), "animate".into()));
        anthem.affected = Affected::CreaturesControlledBySource;
        assert_eq!(
            evaluate(&b, &[anthem, control]).unwrap()[&ObjectId(2)].stats,
            Some((3, 3))
        );
        let mut color = component(3, 0, Change::Colors([Color::Blue].into()));
        color.affected = Affected::Type(CardType::Creature);
        let types = component(
            4,
            100,
            Change::Types {
                add: [CardType::Creature].into(),
                remove: Default::default(),
            },
        );
        assert_eq!(
            evaluate(&b, &[color, types]).unwrap()[&ObjectId(1)].colors,
            [Color::Blue].into()
        );
    }
    #[test]
    fn devoid_is_applied_in_layer_five_before_additive_colors() {
        let mut b = base();
        b.get_mut(&ObjectId(1))
            .unwrap()
            .abilities
            .insert(DEVOID.into());
        b.insert(ObjectId(2), base().remove(&ObjectId(1)).unwrap());
        let mut type_change = component(
            1,
            10,
            Change::AddTypesAndSubtypes {
                types: [CardType::Creature].into(),
                subtypes: Default::default(),
            },
        );
        type_change.affected = Affected::Matching {
            zone: Zone::Battlefield,
            card_type: None,
            color: Some(Color::White),
            controller: None,
        };
        let mut blue = component(2, 1, Change::AddColors([Color::Blue].into()));
        blue.affected = Affected::AllObjects;
        let remove = component(3, 0, Change::RemoveAbilities);
        let result = evaluate(&b, &[type_change, blue, remove]).unwrap();
        assert!(result[&ObjectId(1)].types.contains(&CardType::Creature));
        assert!(result[&ObjectId(1)].abilities.is_empty());
        assert_eq!(result[&ObjectId(1)].colors, [Color::Blue].into());
        assert_eq!(
            result[&ObjectId(2)].colors,
            [Color::White, Color::Blue].into()
        );
    }
    #[test]
    fn cycle_waits_for_external_prerequisites_of_every_member() {
        let mut red = component(1, 0, Change::Colors([Color::Red].into()));
        red.depends_on.insert(2);
        let mut blue = component(2, 1, Change::Colors([Color::Blue].into()));
        blue.depends_on.extend([1, 3]);
        let green = component(3, 100, Change::Colors([Color::Green].into()));
        assert_eq!(
            evaluate(&base(), &[red, blue, green]).unwrap()[&ObjectId(1)].colors,
            [Color::Blue].into()
        );
    }
    #[test]
    fn rejects_ambiguous_components_and_overflow() {
        let mut missing = component(5, 1, Change::RemoveAbilities);
        missing.depends_on.insert(99);
        assert_eq!(
            evaluate(&base(), &[missing]),
            Err(LayerError::InvalidDependency)
        );
        let c = component(1, 1, Change::RemoveAbilities);
        assert_eq!(
            evaluate(&base(), &[c.clone(), c]),
            Err(LayerError::DuplicateComponent)
        );
        let mut b = base();
        b.get_mut(&ObjectId(1)).unwrap().stats = Some((i32::MAX, 1));
        assert_eq!(
            evaluate(&b, &[component(1, 1, Change::ModifyStats(1, 1))]),
            Err(LayerError::StatOverflow)
        );
    }

    #[test]
    fn optimized_runtime_matches_reference_on_stacked_layers_and_dependencies() {
        let mk = |zone, name: &str, controller, types: &[CardType], supertypes: &[&str], subtypes: &[&str], colors: &[Color], abilities: &[&str], stats| {
            Characteristics {
                zone,
                name: name.into(),
                controller,
                types: types.iter().copied().collect(),
                supertypes: supertypes.iter().map(|s| (*s).into()).collect(),
                subtypes: subtypes.iter().map(|s| (*s).into()).collect(),
                colors: colors.iter().copied().collect(),
                abilities: abilities.iter().map(|s| (*s).into()).collect(),
                granted_wards: vec![],
                stats,
            }
        };
        let mut b = BTreeMap::new();
        // 1: Nonbasic dual land
        b.insert(ObjectId(1), mk(Zone::Battlefield, "Volcanic Island", Player::One, &[CardType::Land], &[], &["Island", "Mountain"], &[], &["printed"], None));
        // 2: Nonbasic land with a static ability (Urborg-style dependency target!)
        b.insert(ObjectId(2), mk(Zone::Battlefield, "Urborg", Player::One, &[CardType::Land], &["Legendary"], &[], &[], &["printed"], None));
        // 3: Blood Moon enchantment
        b.insert(ObjectId(3), mk(Zone::Battlefield, "Blood Moon", Player::One, &[CardType::Enchantment], &[], &[], &[Color::Red], &["printed"], None));
        // 4: Harbinger of the Seas creature
        b.insert(ObjectId(4), mk(Zone::Battlefield, "Harbinger", Player::Two, &[CardType::Creature], &[], &["Merfolk"], &[Color::Blue], &["printed"], Some((2, 2))));
        // 5: Dress Down enchantment
        b.insert(ObjectId(5), mk(Zone::Battlefield, "Dress Down", Player::Two, &[CardType::Enchantment], &[], &[], &[Color::Blue], &["printed"], None));
        // 6: Hexing Squelcher creature
        b.insert(ObjectId(6), mk(Zone::Battlefield, "Squelcher", Player::One, &[CardType::Creature], &[], &["Goblin"], &[Color::Red], &["printed"], Some((2, 2))));
        // 7: Ordinary bear
        b.insert(ObjectId(7), mk(Zone::Battlefield, "Bear", Player::One, &[CardType::Creature], &[], &["Bear"], &[Color::Green], &["printed"], Some((2, 2))));
        // 8: Hidden library card (should stay untouched)
        b.insert(ObjectId(8), mk(Zone::Library, "Island", Player::One, &[CardType::Land], &["Basic"], &["Island"], &[], &["printed"], None));

        // Scenario A: Urborg (ts 1) + Blood Moon (ts 2) + Harbinger (ts 3) + Dress Down (ts 4) + Squelcher (ts 5)
        // Urborg depends on Blood Moon/Harbinger because SetBasicLandTypes removes Urborg's printed ability in Layer 4!
        let components_a = vec![
            Component {
                effect: 10,
                timestamp: 1,
                source: Some((ObjectId(2), "printed".into())),
                affected: Affected::Type(CardType::Land),
                change: Change::Batch(vec![Change::Subtypes {
                    add: ["Swamp".into()].into(),
                    remove: Default::default(),
                }]),
                depends_on: Default::default(),
            },
            Component {
                effect: 11,
                timestamp: 2,
                source: Some((ObjectId(3), "printed".into())),
                affected: Affected::NonbasicLands,
                change: Change::Batch(vec![Change::SetBasicLandTypes([BasicLandType::Mountain].into())]),
                depends_on: Default::default(),
            },
            Component {
                effect: 12,
                timestamp: 3,
                source: Some((ObjectId(4), "printed".into())),
                affected: Affected::NonbasicLands,
                change: Change::Batch(vec![Change::SetBasicLandTypes([BasicLandType::Island].into())]),
                depends_on: Default::default(),
            },
            Component {
                effect: 13,
                timestamp: 4,
                source: Some((ObjectId(5), "printed".into())),
                affected: Affected::Matching {
                    zone: Zone::Battlefield,
                    card_type: Some(CardType::Creature),
                    color: None,
                    controller: None,
                },
                change: Change::Batch(vec![Change::RemoveAbilities]),
                depends_on: Default::default(),
            },
            Component {
                effect: 14,
                timestamp: 5,
                source: Some((ObjectId(6), "printed".into())),
                affected: Affected::OtherCreaturesControlledBySource,
                change: Change::Batch(vec![Change::GrantWard(WardCost::Life(2))]),
                depends_on: Default::default(),
            },
        ];
        let opt_a = evaluate_runtime(&b, &components_a, [0, 0]).unwrap();
        let ref_a = evaluate_runtime_reference(&b, &components_a, [0, 0]).unwrap();
        assert_eq!(opt_a, ref_a);
        // Blood Moon/Harbinger remove Urborg's ability so Urborg does NOT add Swamp to lands; Harbinger (later ts) wins -> Island!
        assert_eq!(opt_a[&ObjectId(1)].subtypes, ["Island".into()].into());
        assert_eq!(opt_a[&ObjectId(2)].subtypes, ["Island".into()].into());
        // Dress Down removes Squelcher's ability in Layer 6 -> Bear gets no Ward!
        assert!(opt_a[&ObjectId(7)].granted_wards.is_empty());

        // Scenario B: Type dependency cycle + control change affecting source controller
        let components_b = vec![
            Component {
                effect: 20,
                timestamp: 10,
                source: None,
                affected: Affected::Object(ObjectId(6)),
                change: Change::Control(Player::Two),
                depends_on: Default::default(),
            },
            Component {
                effect: 21,
                timestamp: 1,
                source: Some((ObjectId(6), "printed".into())),
                affected: Affected::CreaturesControlledBySource,
                change: Change::Control(Player::Two),
                depends_on: Default::default(),
            },
            Component {
                effect: 22,
                timestamp: 2,
                source: None,
                affected: Affected::Type(CardType::Creature),
                change: Change::Types {
                    add: [CardType::Artifact].into(),
                    remove: [CardType::Creature].into(),
                },
                depends_on: Default::default(),
            },
            Component {
                effect: 23,
                timestamp: 3,
                source: None,
                affected: Affected::Type(CardType::Artifact),
                change: Change::Types {
                    add: [CardType::Creature].into(),
                    remove: [CardType::Artifact].into(),
                },
                depends_on: Default::default(),
            },
            Component {
                effect: 24,
                timestamp: 4,
                source: None,
                affected: Affected::Type(CardType::Artifact),
                change: Change::Types {
                    add: [CardType::Land].into(),
                    remove: Default::default(),
                },
                depends_on: Default::default(),
            },
        ];
        let opt_b = evaluate_runtime(&b, &components_b, [2, 3]).unwrap();
        let ref_b = evaluate_runtime_reference(&b, &components_b, [2, 3]).unwrap();
        assert_eq!(opt_b, ref_b);
    }
}
