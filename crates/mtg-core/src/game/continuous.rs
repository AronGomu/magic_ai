//! Authoritative continuous effects. Instances, source identities and clocks live
//! in State (and therefore Snapshot and ordinary replay hashes), never in a UI.
use super::*;
use layers::{Affected, Change, Characteristics, Component};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EvalStamp {
    objects: u64,
    layers: u64,
    transformed_fronts: u64,
    adventure_fronts: u64,
    defs_id: u64,
}
impl EvalStamp {
    #[inline(always)]
    pub(crate) const fn new(
        objects: u64,
        layers: u64,
        transformed_fronts: u64,
        adventure_fronts: u64,
        defs_id: u64,
    ) -> Self {
        Self {
            objects,
            layers,
            transformed_fronts,
            adventure_fronts,
            defs_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BoardSummary {
    pub active: bool,
    pub any_attached_equipment: bool,
    pub any_controller_anthem: bool,
    pub any_cant_activate_artifacts: bool,
    pub any_cant_activate_creatures: bool,
    pub any_replace_multiple_land_mana: bool,
    pub any_cant_cast_from_gy_or_lib: bool,
    pub any_gy_cant_be_targeted: bool,
    pub any_creatures_cant_enter_from_gy_or_lib: bool,
    pub any_named_card_rules: bool,
    pub any_battle: bool,
    pub any_devoid: bool,
}

#[derive(Debug)]
struct CachedEval {
    stamp: EvalStamp,
    summary: BoardSummary,
    values: OnceLock<Arc<BTreeMap<ObjectId, Characteristics>>>,
}

#[derive(Debug, Default)]
pub(crate) struct EvalCache {
    cell: Mutex<Option<Arc<CachedEval>>>,
}
impl Clone for EvalCache {
    fn clone(&self) -> Self {
        let guard = self.cell.lock().unwrap_or_else(|e| e.into_inner());
        Self {
            cell: Mutex::new(guard.clone()),
        }
    }
}
impl PartialEq for EvalCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for EvalCache {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selection {
    Object(ObjectId),
    Source,
    SourceDuringControllersTurnWithCounter(crate::CounterKind),
    /// The battlefield permanent this source is currently attached to.
    AttachedPermanent,
    CreaturesYouControl,
    OtherCreaturesYouControl,
    /// Battlefield creatures with at least one of the listed current colors.
    CreaturesOfAnyColor(BTreeSet<Color>),
    OpposingCreaturesOfChosenType,
    NonbasicLands,
    Matching {
        zone: Zone,
        card_type: Option<CardType>,
        color: Option<Color>,
        controller: Option<Player>,
    },
    /// All tracked cards, spells and permanents, including cards in hidden zones.
    AllObjects,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Duration {
    UntilCleanup,
    UntilSourceLeaves,
    Indefinite,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticEffect {
    pub selection: Selection,
    pub changes: Vec<Change>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Instance {
    id: u64,
    timestamp: u64,
    source: ObjectId,
    targets: BTreeSet<ObjectId>,
    changes: Vec<Change>,
    duration: Duration,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct StampIds {
    conditional: u64,
    equipment: u64,
    anthem: u64,
    adjustments: u64,
    definitions: Vec<u64>,
    extra: BTreeMap<String, u64>,
}
impl Serialize for StampIds {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        if !self.extra.is_empty() || self.definitions.len() > 10 {
            let mut map = self.extra.clone();
            map.insert("adjustments".into(), self.adjustments);
            map.insert("anthem".into(), self.anthem);
            map.insert("conditional".into(), self.conditional);
            for (i, &id) in self.definitions.iter().enumerate() {
                map.insert(format!("definition:{i}"), id);
            }
            map.insert("equipment".into(), self.equipment);
            return map.serialize(serializer);
        }
        const DEF_KEYS: [&str; 10] = [
            "definition:0",
            "definition:1",
            "definition:2",
            "definition:3",
            "definition:4",
            "definition:5",
            "definition:6",
            "definition:7",
            "definition:8",
            "definition:9",
        ];
        // Emit keys in exact BTreeMap<String, u64> lexicographical order.
        let mut map = serializer.serialize_map(Some(4 + self.definitions.len()))?;
        map.serialize_entry("adjustments", &self.adjustments)?;
        map.serialize_entry("anthem", &self.anthem)?;
        map.serialize_entry("conditional", &self.conditional)?;
        for (i, &id) in self.definitions.iter().enumerate() {
            map.serialize_entry(DEF_KEYS[i], &id)?;
        }
        map.serialize_entry("equipment", &self.equipment)?;
        map.end()
    }
}
impl<'de> Deserialize<'de> for StampIds {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut raw = BTreeMap::<String, u64>::deserialize(deserializer)?;
        let adjustments = raw.remove("adjustments").unwrap_or(0);
        let anthem = raw.remove("anthem").unwrap_or(0);
        let conditional = raw.remove("conditional").unwrap_or(0);
        let equipment = raw.remove("equipment").unwrap_or(0);
        let mut defs_indexed = BTreeMap::new();
        let mut extra = BTreeMap::new();
        for (k, v) in raw {
            if let Some(rest) = k.strip_prefix("definition:")
                && let Ok(index) = rest.parse::<usize>()
                && format!("definition:{index}") == k
            {
                defs_indexed.insert(index, v);
            } else {
                extra.insert(k, v);
            }
        }
        let mut definitions = Vec::with_capacity(defs_indexed.len());
        for (expected, (index, v)) in defs_indexed.into_iter().enumerate() {
            if index == expected {
                definitions.push(v);
            } else {
                extra.insert(format!("definition:{index}"), v);
            }
        }
        Ok(Self {
            conditional,
            equipment,
            anthem,
            adjustments,
            definitions,
            extra,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ObjectStamp {
    timestamp: u64,
    attachment: Option<ObjectId>,
    ids: StampIds,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CounterStamp {
    identity: u64,
    timestamp: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct EmblemAnthem {
    identity: u64,
    timestamp: u64,
    player: Player,
    subtype: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct Runtime {
    clock: u64,
    next_id: u64,
    effects: Vec<Instance>,
    objects: BTreeMap<ObjectId, ObjectStamp>,
    bases: BTreeMap<ObjectId, Player>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    permanent_copy_timestamps: BTreeMap<ObjectId, u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    flying_counter_stamps: BTreeMap<ObjectId, CounterStamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    active_turn: Option<Player>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    emblem_anthems: Vec<EmblemAnthem>,
    controlled: BTreeSet<ObjectId>,
}
fn error(e: layers::LayerError) -> Error {
    Error::Unsupported(format!("invalid continuous effect: {e:?}"))
}
pub(super) fn validate(changes: &[Change]) -> Result<(), Error> {
    if changes.is_empty() {
        return Err(Error::Unsupported("empty continuous effect".into()));
    }
    layers::grouped(changes).map_err(error)?;
    fn ability(c: &Change) -> bool {
        match c {
            Change::Batch(v) => v.iter().all(ability),
            Change::Ability(a) | Change::LoseAbility(a) => {
                serde_json::from_value::<Keyword>(serde_json::Value::String(a.clone())).is_ok()
            }
            _ => true,
        }
    }
    if !changes.iter().all(ability) {
        return Err(Error::Unsupported(
            "only modeled keyword abilities may be granted or individually removed".into(),
        ));
    }
    Ok(())
}
impl Runtime {
    fn tick(&mut self) -> Result<u64, Error> {
        self.clock = self.clock.checked_add(1).ok_or(Error::Capacity)?;
        Ok(self.clock)
    }
    fn identity(&mut self) -> Result<u64, Error> {
        self.next_id = self.next_id.checked_add(1).ok_or(Error::Capacity)?;
        Ok(self.next_id)
    }
    pub(crate) fn stamp_flying_counter(
        &mut self,
        object: ObjectId,
    ) -> Result<(), crate::RuleError> {
        let timestamp = self
            .clock
            .checked_add(1)
            .ok_or(crate::RuleError::CounterCapacity)?;
        let identity = match self.flying_counter_stamps.get(&object) {
            Some(stamp) => stamp.identity,
            None => self
                .identity()
                .map_err(|_| crate::RuleError::CounterCapacity)?,
        };
        self.clock = timestamp;
        self.flying_counter_stamps.insert(
            object,
            CounterStamp {
                identity,
                timestamp,
            },
        );
        Ok(())
    }
    pub(crate) fn clear_flying_counter(&mut self, object: ObjectId) {
        self.flying_counter_stamps.remove(&object);
    }
    pub(crate) fn has_flying_counter_stamp(&self, object: ObjectId) -> bool {
        self.flying_counter_stamps.contains_key(&object)
    }
}

fn compute_summary(defs: &Definitions, state: &State) -> BoardSummary {
    let mut active = !state.layers.effects.is_empty()
        || !state.layers.flying_counter_stamps.is_empty()
        || !state.layers.emblem_anthems.is_empty();
    let has_cont_defs = defs.has_continuous_effects();
    let has_anthem_defs = defs.has_controller_anthems();
    let mut s = BoardSummary {
        active,
        any_attached_equipment: false,
        any_controller_anthem: false,
        any_cant_activate_artifacts: false,
        any_cant_activate_creatures: false,
        any_replace_multiple_land_mana: false,
        any_cant_cast_from_gy_or_lib: false,
        any_gy_cant_be_targeted: false,
        any_creatures_cant_enter_from_gy_or_lib: false,
        any_named_card_rules: false,
        any_battle: false,
        any_devoid: false,
    };
    for o in state.objects.values() {
        let faces = state.faces(o);
        if !s.any_devoid && defs.has_devoid(faces.effective) {
            s.any_devoid = true;
        }
        if o.zone != Zone::Battlefield {
            continue;
        }
        if !active && has_cont_defs && !defs.continuous_effects(&o.card).is_empty() {
            active = true;
        }
        if o.attached_to.is_some()
            && matches!(faces.definition(defs), Definition::Equipment { .. })
        {
            s.any_attached_equipment = true;
        }
        if has_anthem_defs && defs.controller_anthem(faces.effective).is_some() {
            s.any_controller_anthem = true;
        }
        let def = &defs[&o.card];
        if matches!(
            def,
            Definition::NonSiegeBattle { .. } | Definition::Siege { .. }
        ) {
            s.any_battle = true;
        }
        if o.chosen_name.is_some() && def.chooses_card_name() {
            s.any_named_card_rules = true;
        }
        if let Some(abilities) = def.static_abilities() {
            for ability in abilities {
                match ability {
                    StaticAbility::CantActivateArtifactAbilities => {
                        s.any_cant_activate_artifacts = true;
                    }
                    StaticAbility::CantActivateCreatureAbilities => {
                        s.any_cant_activate_creatures = true;
                    }
                    StaticAbility::ReplaceMultipleLandManaWithColorless => {
                        s.any_replace_multiple_land_mana = true;
                    }
                    StaticAbility::CantCastFromGraveyardsOrLibraries => {
                        s.any_cant_cast_from_gy_or_lib = true;
                    }
                    StaticAbility::CardsInGraveyardsCantBeTargeted => {
                        s.any_gy_cant_be_targeted = true;
                    }
                    StaticAbility::CreatureCardsCantEnterFromGraveyardsOrLibraries => {
                        s.any_creatures_cant_enter_from_gy_or_lib = true;
                    }
                    _ => {}
                }
            }
        }
    }
    s.active = active;
    s
}

fn cached_entry(defs: &Definitions, state: &State) -> Arc<CachedEval> {
    let stamp = state.eval_stamp(defs);
    {
        let guard = state
            .eval_cache
            .cell
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.as_ref()
            && entry.stamp == stamp
        {
            return Arc::clone(entry);
        }
    }
    let summary = compute_summary(defs, state);
    let entry = Arc::new(CachedEval {
        stamp,
        summary,
        values: OnceLock::new(),
    });
    let mut guard = state
        .eval_cache
        .cell
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(existing) = guard.as_ref()
        && existing.stamp == stamp
    {
        return Arc::clone(existing);
    }
    *guard = Some(Arc::clone(&entry));
    entry
}

pub(super) fn summary(defs: &Definitions, state: &State) -> BoardSummary {
    let stamp = state.eval_stamp(defs);
    {
        let guard = state
            .eval_cache
            .cell
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.as_ref()
            && entry.stamp == stamp
        {
            return entry.summary;
        }
    }
    cached_entry(defs, state).summary
}

pub(super) fn active(defs: &Definitions, state: &State) -> bool {
    summary(defs, state).active
}

pub(super) fn evaluated_arc(
    defs: &Definitions,
    state: &State,
) -> Result<Option<Arc<BTreeMap<ObjectId, Characteristics>>>, Error> {
    let stamp = state.eval_stamp(defs);
    {
        let guard = state
            .eval_cache
            .cell
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.as_ref()
            && entry.stamp == stamp
        {
            if !entry.summary.active {
                return Ok(None);
            }
            if let Some(values) = entry.values.get() {
                return Ok(Some(Arc::clone(values)));
            }
        }
    }
    let entry = cached_entry(defs, state);
    if !entry.summary.active {
        return Ok(None);
    }
    if let Some(values) = entry.values.get() {
        return Ok(Some(Arc::clone(values)));
    }
    let computed = Arc::new(evaluate_state_uncached(defs, state, entry.summary.any_devoid)?);
    let stored = entry.values.get_or_init(|| Arc::clone(&computed));
    Ok(Some(Arc::clone(stored)))
}

pub(super) fn with_current<R>(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    f: impl FnOnce(&Characteristics) -> R,
) -> Option<R> {
    // Always release the cache lock before invoking `f` so nested queries cannot deadlock.
    let values = evaluated_arc(defs, state).expect("validated persisted continuous effects")?;
    values.get(&id).map(f)
}

fn attached_permanent(state: &State, source: ObjectId) -> Option<ObjectId> {
    let attachment = state.objects.get(&source)?;
    let target = attachment.attached_to?;
    (attachment.zone == Zone::Battlefield
        && state
            .objects
            .get(&target)
            .is_some_and(|object| object.zone == Zone::Battlefield))
    .then_some(target)
}

fn affected(selection: &Selection, state: &State, source: ObjectId) -> Option<Affected> {
    Some(match selection {
        Selection::AllObjects => Affected::AllObjects,
        Selection::Object(id) => Affected::Object(*id),
        Selection::Source => Affected::Object(source),
        Selection::SourceDuringControllersTurnWithCounter(counter) => {
            if state.objects[&source].counter_count(*counter) == 0 {
                return None;
            }
            Affected::ObjectControlledBy {
                object: source,
                player: state.layers.active_turn?,
            }
        }
        Selection::AttachedPermanent => Affected::Object(attached_permanent(state, source)?),
        Selection::CreaturesYouControl => Affected::CreaturesControlledBySource,
        Selection::OtherCreaturesYouControl => Affected::OtherCreaturesControlledBySource,
        Selection::CreaturesOfAnyColor(colors) => Affected::CreaturesOfAnyColor(colors.clone()),
        Selection::OpposingCreaturesOfChosenType => {
            Affected::OpposingCreaturesOfType(state.objects[&source].chosen_creature_type.clone()?)
        }
        Selection::NonbasicLands => Affected::NonbasicLands,
        Selection::Matching {
            zone,
            card_type,
            color,
            controller,
        } => Affected::Matching {
            zone: *zone,
            card_type: *card_type,
            color: *color,
            controller: *controller,
        },
    })
}
fn selected(
    selection: &Selection,
    s: &Snapshot,
    source: ObjectId,
    actor: Player,
    values: &BTreeMap<ObjectId, Characteristics>,
) -> BTreeSet<ObjectId> {
    let attached = attached_permanent(&s.state, source);
    values
        .iter()
        .filter(|(id, v)| match selection {
            Selection::AllObjects => true,
            Selection::Object(target) => **id == *target,
            Selection::Source => **id == source,
            Selection::SourceDuringControllersTurnWithCounter(counter) => {
                **id == source
                    && v.controller == s.active
                    && s.state.objects[&source].counter_count(*counter) > 0
            }
            Selection::AttachedPermanent => Some(**id) == attached,
            Selection::CreaturesYouControl | Selection::OtherCreaturesYouControl => {
                v.zone == Zone::Battlefield
                    && v.controller == actor
                    && v.types.contains(&CardType::Creature)
                    && (*selection != Selection::OtherCreaturesYouControl || **id != source)
            }
            Selection::CreaturesOfAnyColor(colors) => v.is_creature_of_any_color(colors),
            Selection::OpposingCreaturesOfChosenType => {
                values.get(&source).is_some_and(|source_value| {
                    s.state.objects[&source]
                        .chosen_creature_type
                        .as_deref()
                        .is_some_and(|subtype| {
                            v.is_opposing_creature_of_type(source_value.controller, subtype)
                        })
                })
            }
            Selection::NonbasicLands => v.zone == Zone::Battlefield && v.is_nonbasic_land(),
            Selection::Matching {
                zone,
                card_type,
                color,
                controller,
            } => {
                v.zone == *zone
                    && card_type.is_none_or(|t| v.types.contains(&t))
                    && color.is_none_or(|c| v.colors.contains(&c))
                    && controller.is_none_or(|p| v.controller == p)
            }
        })
        .map(|(id, _)| *id)
        .collect()
}
pub(super) fn install(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
    actor: Player,
    selection: Selection,
    changes: Vec<Change>,
    duration: Duration,
) -> Result<(), Error> {
    validate(&changes)?;
    if duration == Duration::UntilSourceLeaves
        && !s
            .state
            .objects
            .get(&source)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    {
        // CR 611.2b: an already-ended source lifetime never starts.
        return Ok(());
    }
    let values = evaluate_state_arc(defs, &s.state)?;
    let targets = selected(&selection, s, source, actor, &values);
    install_fixed(&mut s.state, source, targets, changes, duration)?;
    refresh(defs, s)
}
pub(super) fn install_fixed(
    state: &mut State,
    source: ObjectId,
    targets: BTreeSet<ObjectId>,
    changes: Vec<Change>,
    duration: Duration,
) -> Result<(), Error> {
    let id = state.layers.identity()?;
    let timestamp = state.layers.tick()?;
    state.layers.effects.push(Instance {
        id,
        timestamp,
        source,
        targets,
        changes,
        duration,
    });
    Ok(())
}
/// The permanent retains its own timestamp. The copy receives a new one
/// for the static abilities it grants (CR 613.7a–b).
pub(super) fn record_permanent_copy(
    defs: &Definitions,
    state: &mut State,
    id: ObjectId,
) -> Result<(), Error> {
    let count = defs.continuous_effects(&state.objects[&id].card).len();
    let runtime = &mut *state.layers;
    let timestamp = runtime.tick()?;
    runtime.permanent_copy_timestamps.insert(id, timestamp);
    if runtime.objects.contains_key(&id) {
        let existing = runtime.objects[&id].ids.definitions.len();
        for _ in existing..count {
            let effect = runtime.identity()?;
            runtime
                .objects
                .get_mut(&id)
                .unwrap()
                .ids
                .definitions
                .push(effect);
        }
    }
    Ok(())
}

pub(super) fn record_control(
    s: &mut Snapshot,
    source: ObjectId,
    target: ObjectId,
    controller: Player,
) -> Result<(), Error> {
    let base = s.state.objects[&target].controller;
    let id = s
        .state
        .layers
        .next_id
        .checked_add(1)
        .ok_or(Error::Capacity)?;
    let timestamp = s.state.layers.clock.checked_add(1).ok_or(Error::Capacity)?;
    s.state.layers.bases.entry(target).or_insert(base);
    s.state.layers.next_id = id;
    s.state.layers.clock = timestamp;
    s.state.layers.effects.push(Instance {
        id,
        timestamp,
        source,
        targets: [target].into(),
        changes: vec![Change::Control(controller)],
        duration: Duration::Indefinite,
    });
    Ok(())
}
pub(super) fn tap_ready(defs: &Definitions, s: &Snapshot, id: ObjectId) -> bool {
    characteristics::creature_stats(defs, &s.state, id).is_none()
        || !s.tap_unready.contains(&id)
        || characteristics::has_keyword(defs, &s.state, id, Keyword::Haste)
}
pub(super) fn attachment_timestamp(s: &mut Snapshot, source: ObjectId) {
    if s.state.layers.objects.contains_key(&source) {
        s.state.layers.objects.remove(&source);
    }
}
pub(super) fn cleanup(s: &mut Snapshot) {
    if s.state
        .layers
        .effects
        .iter()
        .any(|e| e.duration == Duration::UntilCleanup)
    {
        s.state
            .layers
            .effects
            .retain(|e| e.duration != Duration::UntilCleanup);
    }
}
pub(super) fn add_emblem_anthem(
    state: &mut State,
    player: Player,
    subtype: &str,
) -> Result<(), Error> {
    let identity = state.layers.identity()?;
    let timestamp = state.layers.tick()?;
    state.layers.emblem_anthems.push(EmblemAnthem {
        identity,
        timestamp,
        player,
        subtype: subtype.into(),
    });
    Ok(())
}

pub(super) fn update_active_turn(s: &mut Snapshot) -> bool {
    let Some(previous) = s.state.layers.active_turn else {
        return false;
    };
    if previous == s.active {
        return false;
    }
    s.state.layers.active_turn = Some(s.active);
    true
}

pub(super) fn refresh(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    if s.state.layers.effects.iter().any(|e| {
        !e.targets.iter().any(|id| s.state.objects.contains_key(id))
            || (e.duration == Duration::UntilSourceLeaves
                && !s
                    .state
                    .objects
                    .get(&e.source)
                    .is_some_and(|o| o.zone == Zone::Battlefield))
    }) {
        let objects = &*s.state.objects;
        s.state.layers.effects.retain(|e| {
            e.targets.iter().any(|id| objects.contains_key(id))
                && (e.duration != Duration::UntilSourceLeaves
                    || objects
                        .get(&e.source)
                        .is_some_and(|o| o.zone == Zone::Battlefield))
        });
    }
    if s.state
        .layers
        .controlled
        .iter()
        .any(|id| !s.state.objects.contains_key(id))
    {
        let objects = &*s.state.objects;
        s.state
            .layers
            .controlled
            .retain(|id| objects.contains_key(id));
    }
    if s.state
        .layers
        .bases
        .keys()
        .any(|id| !s.state.objects.contains_key(id))
    {
        let objects = &*s.state.objects;
        s.state
            .layers
            .bases
            .retain(|id, _| objects.contains_key(id));
    }
    if s.state
        .layers
        .permanent_copy_timestamps
        .keys()
        .any(|id| !s.state.objects.contains_key(id))
    {
        let objects = &*s.state.objects;
        s.state
            .layers
            .permanent_copy_timestamps
            .retain(|id, _| objects.contains_key(id));
    }
    if s.state.layers.objects.keys().any(|id| {
        !s.state
            .objects
            .get(id)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    }) {
        let objects = &*s.state.objects;
        s.state.layers.objects.retain(|id, _| {
            objects
                .get(id)
                .is_some_and(|o| o.zone == Zone::Battlefield)
        });
    }

    let mut desired_active_turn = None;
    let mut needs_object_updates = false;
    let has_cont_defs = defs.has_continuous_effects();
    for o in s.state.objects.values() {
        if o.zone != Zone::Battlefield {
            continue;
        }
        if desired_active_turn.is_none()
            && has_cont_defs
            && defs.continuous_effects(&o.card).iter().any(|effect| {
                matches!(
                    effect.selection,
                    Selection::SourceDuringControllersTurnWithCounter(_)
                )
            })
        {
            desired_active_turn = Some(s.active);
        }
        if !s.state.layers.bases.contains_key(&o.id)
            || s.state
                .layers
                .objects
                .get(&o.id)
                .is_none_or(|stamp| stamp.attachment != o.attached_to)
        {
            needs_object_updates = true;
        }
    }
    if s.state.layers.active_turn != desired_active_turn {
        s.state.layers.active_turn = desired_active_turn;
    }
    if needs_object_updates {
        for o in s.state.objects.values() {
            if o.zone != Zone::Battlefield {
                continue;
            }
            s.state.layers.bases.entry(o.id).or_insert(o.controller);
            if !s.state.layers.objects.contains_key(&o.id) && s.turn.is_some() {
                s.tap_unready.insert(o.id);
            }
            let stale = s
                .state
                .layers
                .objects
                .get(&o.id)
                .is_none_or(|stamp| stamp.attachment != o.attached_to);
            if stale {
                let timestamp = s.state.layers.tick()?;
                let conditional = s.state.layers.identity()?;
                let equipment = s.state.layers.identity()?;
                let anthem = s.state.layers.identity()?;
                let adjustments = s.state.layers.identity()?;
                let def_count = defs.continuous_effects(&o.card).len();
                let mut definitions = Vec::with_capacity(def_count);
                for _ in 0..def_count {
                    definitions.push(s.state.layers.identity()?);
                }
                s.state.layers.objects.insert(
                    o.id,
                    ObjectStamp {
                        timestamp,
                        attachment: o.attached_to,
                        ids: StampIds {
                            conditional,
                            equipment,
                            anthem,
                            adjustments,
                            definitions,
                            extra: BTreeMap::new(),
                        },
                    },
                );
            }
        }
    }
    if !active(defs, &s.state) && s.state.layers.controlled.is_empty() {
        return Ok(());
    }
    let values = evaluate_state_arc(defs, &s.state)?;
    let mut control_updates = Vec::new();
    for (&id, value) in values.iter() {
        let object = &s.state.objects[&id];
        if object.zone != Zone::Battlefield {
            continue;
        }
        let should_be_controlled = s
            .state
            .layers
            .bases
            .get(&id)
            .is_some_and(|p| *p != value.controller);
        let is_controlled = s.state.layers.controlled.contains(&id);
        if should_be_controlled != is_controlled || object.controller != value.controller {
            control_updates.push((id, value.controller, should_be_controlled));
        }
    }
    for (id, controller, should_be_controlled) in control_updates {
        if should_be_controlled {
            s.state.layers.controlled.insert(id);
        } else {
            s.state.layers.controlled.remove(&id);
        }
        control::materialize(s, id, controller);
    }
    Ok(())
}
fn base_object(
    defs: &Definitions,
    state: &State,
    o: &crate::Object,
    compute_graveyard_stats: bool,
    grave_types_cache: &mut [Option<BTreeSet<CardType>>; 3],
) -> Characteristics {
    let faces = state.faces(o);
    let def = faces.definition(defs);
    let mut abilities = BTreeSet::from(["printed".into()]);
    if defs.has_devoid(faces.effective) {
        abilities.insert(layers::DEVOID.into());
    }
    if def.has_flash() {
        abilities.insert("Flash".into());
    }
    if let Some(keywords) = def.printed_creature_keywords() {
        abilities.extend(keywords.iter().map(|k| k.as_str().into()));
    }
    abilities.extend(o.copy_additions.keywords.iter().map(|k| k.as_str().into()));
    let mut subtypes = defs.creature_subtypes(faces.effective);
    subtypes.extend(o.copy_additions.creature_subtypes.iter().cloned());
    match def {
        Definition::TokenArtifact { subtypes: printed } => subtypes.extend(printed.clone()),
        Definition::Vehicle { .. } => {
            subtypes.insert("Vehicle".into());
        }
        Definition::PlaneswalkerBackFace { subtype, .. }
        | Definition::Planeswalker {
            subtype: Some(subtype),
            ..
        } => {
            subtypes.insert(subtype.clone());
        }
        _ => {}
    }
    if let Some(kind) = attachments::Kind::printed(def) {
        subtypes.insert(kind.subtype().into());
    }
    if matches!(def, Definition::Class { .. }) {
        subtypes.insert("Class".into());
    }
    if o.zone == Zone::Stack && defs.is_adventure_spell(faces.effective) {
        subtypes.insert("Adventure".into());
    }
    subtypes.extend(o.added_subtypes.iter().cloned());
    match def {
        Definition::TypedLand { types, .. }
        | Definition::CreatureLand { types, .. }
        | Definition::TriggeredLand { types, .. } => {
            subtypes.extend(types.iter().map(|t| t.subtype().into()))
        }
        Definition::BasicLand { mana } => {
            subtypes.extend(
                BasicLandType::ALL
                    .into_iter()
                    .filter(|t| t.mana() == *mana)
                    .map(|t| t.subtype().into()),
            );
        }
        _ => {}
    }
    let mut supertypes = BTreeSet::new();
    if matches!(def, Definition::BasicLand { .. }) {
        supertypes.insert("Basic".into());
    }
    if defs.is_legendary(faces.effective) {
        supertypes.insert("Legendary".into());
    }
    if defs.is_snow(faces.effective) {
        supertypes.insert("Snow".into());
    }
    Characteristics {
        zone: o.zone,
        name: faces.effective.into(),
        controller: state
            .layers
            .bases
            .get(&o.id)
            .copied()
            .unwrap_or(o.controller),
        types: def.card_types(),
        supertypes,
        subtypes,
        colors: faces.copiable_colors(defs),
        abilities,
        granted_wards: vec![],
        stats: def.printed_stats().map(|stats| match stats {
            Stats::Fixed { power, toughness } => (i32::from(*power), i32::from(*toughness)),
            Stats::GraveyardCardTypes {
                power_offset,
                toughness_offset,
                controller_only,
            } => {
                if !compute_graveyard_stats {
                    (0, 0)
                } else {
                    let slot = if *controller_only {
                        o.controller.index()
                    } else {
                        2
                    };
                    let owner = controller_only.then_some(o.controller);
                    let types = grave_types_cache[slot].get_or_insert_with(|| {
                        characteristics::graveyard_cards(state, owner)
                            .flat_map(|card| state.faces(card).definition(defs).card_types())
                            .collect()
                    });
                    let n = types.len() as i32;
                    (
                        n + i32::from(*power_offset),
                        n + i32::from(*toughness_offset),
                    )
                }
            }
            Stats::ExiledWithSource => (0, 0),
        }),
    }
}
fn add(
    components: &mut Vec<Component>,
    id: u64,
    timestamp: u64,
    source: Option<(ObjectId, String)>,
    affected: Affected,
    changes: &[Change],
) -> Result<(), Error> {
    for change in layers::grouped(changes).map_err(error)? {
        components.push(Component {
            effect: id,
            timestamp,
            source: source.clone(),
            affected: affected.clone(),
            change,
            depends_on: BTreeSet::new(),
        });
    }
    Ok(())
}
fn printed_timestamp(state: &State, id: ObjectId, stamp: &ObjectStamp) -> u64 {
    stamp.timestamp.max(
        state
            .layers
            .permanent_copy_timestamps
            .get(&id)
            .copied()
            .unwrap_or(0),
    )
}
pub(super) fn evaluate_state_arc(
    defs: &Definitions,
    state: &State,
) -> Result<Arc<BTreeMap<ObjectId, Characteristics>>, Error> {
    let entry = cached_entry(defs, state);
    if let Some(values) = entry.values.get() {
        return Ok(Arc::clone(values));
    }
    let computed = Arc::new(evaluate_state_uncached(defs, state, entry.summary.any_devoid)?);
    if entry.summary.active {
        let stored = entry.values.get_or_init(|| Arc::clone(&computed));
        return Ok(Arc::clone(stored));
    }
    Ok(computed)
}
pub(super) fn evaluate_state(
    defs: &Definitions,
    state: &State,
) -> Result<BTreeMap<ObjectId, Characteristics>, Error> {
    Ok((*evaluate_state_arc(defs, state)?).clone())
}
fn evaluate_state_uncached(
    defs: &Definitions,
    state: &State,
    any_devoid: bool,
) -> Result<BTreeMap<ObjectId, Characteristics>, Error> {
    let mut unused_grave = [None, None, None];
    let mut base = BTreeMap::new();
    let mut graveyard_sizes = [0usize; 2];
    let mut dynamic_stat_ids = Vec::new();
    let mut conditional_sources = Vec::new();
    let mut components = Vec::new();

    for o in state.objects.values() {
        if o.zone == Zone::Graveyard && o.is_card() {
            graveyard_sizes[o.owner.index()] += 1;
        }
        let def = state.faces(o).definition(defs);
        if matches!(
            def.printed_stats(),
            Some(Stats::GraveyardCardTypes { .. } | Stats::ExiledWithSource)
        ) {
            dynamic_stat_ids.push(o.id);
        }
        base.insert(o.id, base_object(defs, state, o, false, &mut unused_grave));
        if o.zone != Zone::Battlefield {
            continue;
        }
        let Some(stamp) = state.layers.objects.get(&o.id) else {
            continue;
        };
        if let Definition::Creature { abilities, .. } | Definition::TokenCreature { abilities, .. } =
            def
            && abilities.conditional.is_some()
        {
            conditional_sources.push(o.id);
        }
        if let Definition::Equipment {
            power,
            toughness,
            keywords,
            ..
        } = def
            && let Some(target) = o.attached_to
        {
            let mut changes = Vec::with_capacity(1 + keywords.len());
            changes.push(Change::ModifyStats(*power, *toughness));
            changes.extend(keywords.iter().map(|k| Change::Ability(k.as_str().into())));
            add(
                &mut components,
                stamp.ids.equipment,
                printed_timestamp(state, o.id, stamp),
                Some((o.id, "printed".into())),
                Affected::Object(target),
                &changes,
            )?;
        }
        if let Some([p, t]) = defs.controller_anthem(&o.card) {
            add(
                &mut components,
                stamp.ids.anthem,
                printed_timestamp(state, o.id, stamp),
                Some((o.id, "printed".into())),
                Affected::CreaturesControlledBySource,
                &[Change::ModifyStats(p, t)],
            )?;
        }
        // Counters and resolving prowess bonuses are independent of the ability
        // that produced them; losing prowess does not erase an existing bonus.
        let modifier = o.stat_counter_modifier();
        let p = modifier + i32::from(o.temporary_stats[0]);
        let t = modifier + i32::from(o.temporary_stats[1]);
        if p != 0 || t != 0 {
            let mut changes = vec![Change::ModifyStats(
                o.temporary_stats[0],
                o.temporary_stats[1],
            )];
            let mut remaining = modifier;
            while remaining != 0 {
                let chunk = remaining.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                changes.push(Change::ModifyStats(chunk, chunk));
                remaining -= i32::from(chunk);
            }
            add(
                &mut components,
                stamp.ids.adjustments,
                stamp.timestamp,
                None,
                Affected::Object(o.id),
                &changes,
            )?;
        }
    }
    for e in state.layers.effects.iter().filter(|e| {
        e.duration != Duration::UntilSourceLeaves
            || state
                .objects
                .get(&e.source)
                .is_some_and(|o| o.zone == Zone::Battlefield)
    }) {
        let targets = e
            .targets
            .iter()
            .filter(|id| state.objects.contains_key(id))
            .copied()
            .collect();
        add(
            &mut components,
            e.id,
            e.timestamp,
            None,
            Affected::Objects(targets),
            &e.changes,
        )?;
    }
    // A keyword counter grants its ability in layer 6 at its own timestamp.
    for (&id, stamp) in &state.layers.flying_counter_stamps {
        if state
            .objects
            .get(&id)
            .is_some_and(|o| o.counters.contains_key(&crate::CounterKind::Flying))
        {
            add(
                &mut components,
                stamp.identity,
                stamp.timestamp,
                None,
                Affected::Object(id),
                &[Change::Ability("Flying".into())],
            )?;
        }
    }
    for (id, stamp) in &state.layers.objects {
        let Some(object) = state
            .objects
            .get(id)
            .filter(|o| o.zone == Zone::Battlefield)
        else {
            continue;
        };
        for (i, effect) in defs.continuous_effects(&object.card).iter().enumerate() {
            let Some(affected) = affected(&effect.selection, state, *id) else {
                continue;
            };
            add(
                &mut components,
                stamp.ids.definitions[i],
                printed_timestamp(state, *id, stamp),
                Some((*id, "printed".into())),
                affected,
                &effect.changes,
            )?;
        }
    }
    for anthem in &state.layers.emblem_anthems {
        add(
            &mut components,
            anthem.identity,
            anthem.timestamp,
            None,
            Affected::BattlefieldSubtypeControlledBy {
                subtype: anthem.subtype.clone(),
                player: anthem.player,
            },
            &[Change::ModifyStats(1, 1)],
        )?;
    }

    let mut rt = layers::StagedRuntime::new(base, components, Some(graveyard_sizes), any_devoid)
        .map_err(error)?;
    // Layers 2-4 finalize controller and card types for every object.
    rt.run_through_type().map_err(error)?;

    // Lazily cache graveyard card types derived from Layer-4 types: [P1, P2, Both].
    let mut grave_types_cache: [Option<BTreeSet<CardType>>; 3] = [None, None, None];
    fn get_grave_types<'a>(
        state: &State,
        cache: &'a mut [Option<BTreeSet<CardType>>; 3],
        values: &BTreeMap<ObjectId, Characteristics>,
        owner: Option<Player>,
    ) -> &'a BTreeSet<CardType> {
        let slot = owner.map_or(2, Player::index);
        cache[slot].get_or_insert_with(|| {
            characteristics::graveyard_cards(state, owner)
                .flat_map(|o| values[&o.id].types.iter().copied())
                .collect()
        })
    }

    if !conditional_sources.is_empty() {
        let mut conditional_components = Vec::new();
        for id in conditional_sources {
            let object = &state.objects[&id];
            let def = state.faces(object).definition(defs);
            let (Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. }) = def
            else {
                continue;
            };
            let Some(effect) = &abilities.conditional else {
                continue;
            };
            let controller = rt.values()[&id].controller;
            let enabled = match &effect.condition {
                Condition::ControllerGraveyardContains { types } => types.is_subset(
                    get_grave_types(state, &mut grave_types_cache, rt.values(), Some(controller)),
                ),
                Condition::ControllerGraveyardCardTypes { minimum } => {
                    get_grave_types(state, &mut grave_types_cache, rt.values(), Some(controller))
                        .len()
                        >= *minimum
                }
                Condition::ControllerGraveyardCards { minimum } => {
                    graveyard_sizes[controller.index()] >= *minimum
                }
            };
            if enabled {
                let stamp = &state.layers.objects[&id];
                let mut changes = Vec::with_capacity(1 + effect.keywords.len());
                changes.push(Change::ModifyStats(effect.power, effect.toughness));
                changes.extend(
                    effect
                        .keywords
                        .iter()
                        .map(|k| Change::Ability(k.as_str().into())),
                );
                add(
                    &mut conditional_components,
                    stamp.ids.conditional,
                    printed_timestamp(state, id, stamp),
                    Some((id, "printed".into())),
                    Affected::Object(id),
                    &changes,
                )?;
            }
        }
        if !conditional_components.is_empty() {
            rt.add_components(conditional_components, Some(layers::Layer::Ability))
                .map_err(error)?;
        }
    }

    // Layers 5-6 finalize colors and abilities (including "printed").
    rt.run_color_and_ability().map_err(error)?;

    // Layer 7a CDAs depend on Layer-2 controller, Layer-4 types, and Layer-6 "printed".
    if !dynamic_stat_ids.is_empty() {
        let mut computed_stats = Vec::with_capacity(dynamic_stat_ids.len());
        for id in dynamic_stat_ids {
            let object = &state.objects[&id];
            let def = state.faces(object).definition(defs);
            let current = &rt.values()[&id];
            let stats = match def.printed_stats() {
                Some(Stats::GraveyardCardTypes {
                    power_offset,
                    toughness_offset,
                    controller_only,
                }) => {
                    let n = if current.abilities.contains("printed") {
                        let owner = controller_only.then_some(current.controller);
                        get_grave_types(state, &mut grave_types_cache, rt.values(), owner).len()
                            as i32
                    } else {
                        0
                    };
                    (
                        n + i32::from(*power_offset),
                        n + i32::from(*toughness_offset),
                    )
                }
                Some(Stats::ExiledWithSource) => {
                    if current.abilities.contains("printed")
                        && current.types.contains(&CardType::Creature)
                    {
                        characteristics::linked_exile_stats(state, object)
                    } else {
                        (0, 0)
                    }
                }
                _ => continue,
            };
            computed_stats.push((id, stats));
        }
        let values_mut = rt.values_mut();
        for (id, stats) in computed_stats {
            values_mut.get_mut(&id).unwrap().stats = Some(stats);
        }
    }

    rt.run_stats().map_err(error)?;
    let mut values = rt.finish();
    for (id, value) in &mut values {
        if value.zone != Zone::Battlefield && value.controller != state.objects[id].controller {
            return Err(Error::Unsupported(
                "non-battlefield control effects are not supported".into(),
            ));
        }
        if value.types.contains(&CardType::Creature) {
            value.stats.get_or_insert((0, 0));
        } else {
            value.stats = None;
        }
    }
    Ok(values)
}
pub(super) fn current(defs: &Definitions, state: &State, id: ObjectId) -> Option<Characteristics> {
    with_current(defs, state, id, Clone::clone)
}

pub(super) struct EntryCharacteristics {
    pub types: BTreeSet<CardType>,
    pub printed_abilities: bool,
    pub controller: Player,
}

/// Evaluate only one newcomer in the pre-event battlefield. A fresh identity
/// discards effects on the object in its previous zone.
pub(super) fn entering(
    defs: &Definitions,
    s: &Snapshot,
    entry: &entries::Entry,
    modification: Option<&entries::EntryModification>,
) -> Result<EntryCharacteristics, Error> {
    if modification.is_none()
        && defs.continuous_effects(entry.card()).is_empty()
        && !active(defs, &s.state)
    {
        return Ok(EntryCharacteristics {
            types: defs[entry.card()].card_types(),
            printed_abilities: true,
            controller: entry.controller,
        });
    }
    let mut projected = s.clone();
    let id = match entry.source {
        Some(source) => projected.state.move_object(source, Zone::Battlefield),
        None => projected
            .state
            .insert(entry.face.clone(), entry.owner, Zone::Battlefield),
    }
    .map_err(|_| Error::Capacity)?;
    entry.apply(&mut projected.state, id);
    damageable::initialize(defs, &mut projected.state, id)?;
    if let Some(modification) = modification {
        modification.add_counter(&mut projected.state, id)?;
        modification.install(&mut projected.state, &[id])?;
    }
    refresh(defs, &mut projected)?;
    let values = evaluate_state_arc(defs, &projected.state)?;
    let value = &values[&id];
    Ok(EntryCharacteristics {
        types: value.types.clone(),
        printed_abilities: value.abilities.contains("printed"),
        controller: value.controller,
    })
}

pub(super) fn printed_abilities(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    with_current(defs, state, id, |v| v.abilities.contains("printed")).unwrap_or(true)
}
pub(super) fn battlefield_static_abilities<'a>(
    defs: &'a Definitions,
    state: &'a State,
) -> impl Iterator<Item = (&'a crate::Object, usize, StaticAbility)> + 'a {
    state
        .objects
        .values()
        .filter(|object| object.zone == Zone::Battlefield)
        .filter_map(|object| {
            let abilities = defs[&object.card]
                .static_abilities()
                .filter(|abilities| !abilities.is_empty())?;
            printed_abilities(defs, state, object.id).then_some((object, abilities))
        })
        .flat_map(|(object, abilities)| {
            abilities
                .iter()
                .cloned()
                .enumerate()
                .map(move |(index, ability)| (object, index, ability))
        })
}
pub(super) fn types(defs: &Definitions, state: &State, id: ObjectId) -> BTreeSet<CardType> {
    with_current(defs, state, id, |v| v.types.clone()).unwrap_or_else(|| {
        state
            .faces(&state.objects[&id])
            .definition(defs)
            .card_types()
    })
}
pub(super) fn has_type(defs: &Definitions, state: &State, id: ObjectId, kind: CardType) -> bool {
    with_current(defs, state, id, |v| v.types.contains(&kind)).unwrap_or_else(|| {
        state
            .faces(&state.objects[&id])
            .definition(defs)
            .has_card_type(kind)
    })
}
pub(super) fn has_any_type(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    predicate: impl Fn(CardType) -> bool,
) -> bool {
    with_current(defs, state, id, |v| v.types.iter().copied().any(&predicate)).unwrap_or_else(|| {
        state
            .faces(&state.objects[&id])
            .definition(defs)
            .has_any_card_type(predicate)
    })
}
pub(super) fn colors(defs: &Definitions, state: &State, id: ObjectId) -> BTreeSet<Color> {
    with_current(defs, state, id, |v| v.colors.clone())
        .unwrap_or_else(|| state.faces(&state.objects[&id]).colors(defs))
}
pub(super) fn has_color(defs: &Definitions, state: &State, id: ObjectId, color: Color) -> bool {
    with_current(defs, state, id, |v| v.colors.contains(&color))
        .unwrap_or_else(|| state.faces(&state.objects[&id]).colors(defs).contains(&color))
}
pub(super) fn is_colorless(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    with_current(defs, state, id, |v| v.colors.is_empty())
        .unwrap_or_else(|| state.faces(&state.objects[&id]).colors(defs).is_empty())
}
pub(super) fn has_planeswalker_subtype(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    subtype: &str,
) -> bool {
    if let Some(found) = with_current(defs, state, id, |value| {
        value.types.contains(&CardType::Planeswalker) && value.subtypes.contains(subtype)
    }) {
        return found;
    }
    matches!(
        state.faces(&state.objects[&id]).definition(defs),
        Definition::PlaneswalkerBackFace { subtype: printed, .. }
            | Definition::Planeswalker { subtype: Some(printed), .. } if printed == subtype
    )
}

pub(super) fn nonbasic(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    with_current(defs, state, id, Characteristics::is_nonbasic_land).unwrap_or_else(|| {
        state
            .faces(&state.objects[&id])
            .definition(defs)
            .is_nonbasic_land()
    })
}
pub(super) fn is_legendary(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    with_current(defs, state, id, |v| v.supertypes.contains("Legendary"))
        .unwrap_or_else(|| defs.is_legendary(&state.objects[&id].card))
}
pub(super) fn object_name(defs: &Definitions, state: &State, id: ObjectId) -> String {
    with_current(defs, state, id, |v| v.name.clone())
        .unwrap_or_else(|| state.objects[&id].card.clone())
}
#[inline]
fn is_visible(object: &crate::Object, actor: Player) -> bool {
    !matches!(object.zone, Zone::Library | Zone::Hand)
        || (object.zone == Zone::Hand && object.owner == actor)
}
pub(super) fn visible(
    defs: &Definitions,
    state: &State,
    actor: Player,
) -> BTreeMap<ObjectId, Characteristics> {
    let summary = summary(defs, state);
    #[cfg(test)]
    assert_eq!(
        summary,
        compute_summary(defs, state),
        "stale BoardSummary in EvalCache"
    );
    if summary.active {
        let values = evaluated_arc(defs, state)
            .expect("validated persisted continuous effects")
            .expect("active summary implies evaluated values");
        #[cfg(test)]
        {
            let uncached = evaluate_state_uncached(defs, state, summary.any_devoid)
                .expect("validated persisted continuous effects");
            assert_eq!(*values, uncached, "stale evaluated Characteristics in EvalCache");
        }
        return values
            .iter()
            .filter(|(id, _)| is_visible(&state.objects[id], actor))
            .map(|(&id, v)| (id, v.clone()))
            .collect();
    }
    // Pre-collect attached equipment bonuses/keywords in one pass only if any exist.
    let mut equipment_by_target: BTreeMap<ObjectId, (i32, i32, Vec<Keyword>)> = BTreeMap::new();
    if summary.any_attached_equipment {
        for eq in state.objects.values() {
            if eq.zone == Zone::Battlefield
                && let Some(target) = eq.attached_to
                && let Definition::Equipment {
                    power,
                    toughness,
                    keywords,
                    ..
                } = state.faces(eq).definition(defs)
            {
                let entry = equipment_by_target
                    .entry(target)
                    .or_insert_with(|| (0, 0, Vec::new()));
                entry.0 += i32::from(*power);
                entry.1 += i32::from(*toughness);
                entry.2.extend(keywords.iter().copied());
            }
        }
    }
    // Pre-collect controller anthem totals in one pass only if any exist.
    let mut anthems = [(0i32, 0i32); 2];
    if summary.any_controller_anthem {
        for source in state.objects.values() {
            if source.zone == Zone::Battlefield
                && let Some([p, t]) = defs.controller_anthem(state.faces(source).effective)
            {
                let total = &mut anthems[source.controller.index()];
                total.0 += i32::from(p);
                total.1 += i32::from(t);
            }
        }
    }
    let mut grave_types_cache: [Option<BTreeSet<CardType>>; 3] = [None, None, None];
    let mut graveyard_sizes: Option<[usize; 2]> = None;
    let mut values = BTreeMap::new();
    for object in state.objects.values().filter(|o| is_visible(o, actor)) {
        let id = object.id;
        let mut v = base_object(defs, state, object, true, &mut grave_types_cache);
        v.apply_devoid();
        let def = state.faces(object).definition(defs);
        if object.zone == Zone::Battlefield {
            if matches!(def, Definition::Vehicle { .. }) {
                v.stats = None;
            } else if let Some((mut power, mut toughness)) = match def.printed_stats() {
                Some(Stats::ExiledWithSource) => {
                    Some(characteristics::linked_exile_stats(state, object))
                }
                Some(_) => v.stats,
                None => None,
            } {
                if let Definition::Creature { abilities, .. }
                | Definition::TokenCreature { abilities, .. } = def
                    && let Some(effect) = &abilities.conditional
                {
                    let enabled = match &effect.condition {
                        Condition::ControllerGraveyardContains { types } => {
                            let gt = grave_types_cache[object.controller.index()]
                                .get_or_insert_with(|| {
                                    characteristics::graveyard_cards(state, Some(object.controller))
                                        .flat_map(|c| state.faces(c).definition(defs).card_types())
                                        .collect()
                                });
                            types.is_subset(gt)
                        }
                        Condition::ControllerGraveyardCardTypes { minimum } => {
                            let gt = grave_types_cache[object.controller.index()]
                                .get_or_insert_with(|| {
                                    characteristics::graveyard_cards(state, Some(object.controller))
                                        .flat_map(|c| state.faces(c).definition(defs).card_types())
                                        .collect()
                                });
                            gt.len() >= *minimum
                        }
                        Condition::ControllerGraveyardCards { minimum } => {
                            let sizes = graveyard_sizes.get_or_insert_with(|| {
                                let mut counts = [0usize; 2];
                                for c in characteristics::graveyard_cards(state, None) {
                                    counts[c.owner.index()] += 1;
                                }
                                counts
                            });
                            sizes[object.controller.index()] >= *minimum
                        }
                    };
                    if enabled {
                        power += i32::from(effect.power);
                        toughness += i32::from(effect.toughness);
                        v.abilities
                            .extend(effect.keywords.iter().map(|k| k.as_str().into()));
                    }
                }
                power += i32::from(object.temporary_stats[0]);
                toughness += i32::from(object.temporary_stats[1]);
                let counter_modifier = object.stat_counter_modifier();
                power += counter_modifier;
                toughness += counter_modifier;
                if let Some((ep, et, _)) = equipment_by_target.get(&id) {
                    power += *ep;
                    toughness += *et;
                }
                if summary.any_controller_anthem {
                    let (ap, at) = anthems[object.controller.index()];
                    power += ap;
                    toughness += at;
                }
                v.stats = Some((power, toughness));
            }
            if let Some((_, _, kws)) = equipment_by_target.get(&id) {
                v.abilities.extend(kws.iter().map(|k| k.as_str().into()));
            }
        } else if matches!(def, Definition::Vehicle { .. }) {
            v.stats = None;
        }
        values.insert(id, v);
    }
    values
}

#[cfg(test)]
#[path = "continuous_tests.rs"]
mod tests;
