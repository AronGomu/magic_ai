//! Authoritative continuous effects. Instances, source identities and clocks live
//! in State (and therefore Snapshot and ordinary replay hashes), never in a UI.
use super::*;
use layers::{Affected, Change, Characteristics, Component};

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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ObjectStamp {
    timestamp: u64,
    attachment: Option<ObjectId>,
    ids: BTreeMap<String, u64>,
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
}
pub(super) fn active(defs: &Definitions, state: &State) -> bool {
    !state.layers.effects.is_empty()
        || !state.layers.flying_counter_stamps.is_empty()
        || !state.layers.emblem_anthems.is_empty()
        || defs.has_continuous_effects()
            && state.objects.values().any(|object| {
                object.zone == Zone::Battlefield
                    && !defs.continuous_effects(&object.card).is_empty()
            })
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
    let values = evaluate_state(defs, &s.state)?;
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
    let runtime = &mut state.layers;
    let timestamp = runtime.tick()?;
    runtime.permanent_copy_timestamps.insert(id, timestamp);
    if runtime.objects.contains_key(&id) {
        for index in 0..defs.continuous_effects(&state.objects[&id].card).len() {
            let key = format!("definition:{index}");
            if !runtime.objects[&id].ids.contains_key(&key) {
                let effect = runtime.identity()?;
                runtime
                    .objects
                    .get_mut(&id)
                    .unwrap()
                    .ids
                    .insert(key, effect);
            }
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
    s.state.layers.objects.remove(&source);
}
pub(super) fn cleanup(s: &mut Snapshot) {
    s.state
        .layers
        .effects
        .retain(|e| e.duration != Duration::UntilCleanup);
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
    let Some(active) = &mut s.state.layers.active_turn else {
        return false;
    };
    let previous = std::mem::replace(active, s.active);
    previous != s.active
}

pub(super) fn refresh(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    let live: BTreeSet<_> = s.state.objects.keys().copied().collect();
    s.state.layers.effects.retain(|e| {
        e.targets.iter().any(|id| live.contains(id))
            && (e.duration != Duration::UntilSourceLeaves
                || s.state
                    .objects
                    .get(&e.source)
                    .is_some_and(|o| o.zone == Zone::Battlefield))
    });
    s.state.layers.controlled.retain(|id| live.contains(id));
    s.state.layers.bases.retain(|id, _| live.contains(id));
    s.state
        .layers
        .permanent_copy_timestamps
        .retain(|id, _| live.contains(id));
    s.state.layers.objects.retain(|id, _| {
        s.state
            .objects
            .get(id)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    });
    s.state.layers.active_turn = None;
    for o in s.state.objects.values() {
        if o.zone != Zone::Battlefield {
            continue;
        }
        if defs.continuous_effects(&o.card).iter().any(|effect| {
            matches!(
                effect.selection,
                Selection::SourceDuringControllersTurnWithCounter(_)
            )
        }) {
            s.state.layers.active_turn = Some(s.active);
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
            let mut ids = BTreeMap::new();
            for key in [
                "conditional".to_string(),
                "equipment".into(),
                "anthem".into(),
                "adjustments".into(),
            ]
            .into_iter()
            .chain((0..defs.continuous_effects(&o.card).len()).map(|i| format!("definition:{i}")))
            {
                ids.insert(key, s.state.layers.identity()?);
            }
            s.state.layers.objects.insert(
                o.id,
                ObjectStamp {
                    timestamp,
                    attachment: o.attached_to,
                    ids,
                },
            );
        }
    }
    if !active(defs, &s.state) && s.state.layers.controlled.is_empty() {
        return Ok(());
    }
    let values = evaluate_state(defs, &s.state)?;
    for (id, value) in values {
        if s.state.objects[&id].zone != Zone::Battlefield {
            continue;
        }
        if s.state
            .layers
            .bases
            .get(&id)
            .is_some_and(|p| *p != value.controller)
        {
            s.state.layers.controlled.insert(id);
        } else {
            s.state.layers.controlled.remove(&id);
        }
        control::materialize(s, id, value.controller);
    }
    Ok(())
}
fn base(defs: &Definitions, state: &State) -> BTreeMap<ObjectId, Characteristics> {
    state
        .objects
        .values()
        .map(|o| {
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
                abilities.extend(keywords.iter().map(|k| format!("{k:?}")));
            }
            abilities.extend(o.copy_additions.keywords.iter().map(|k| format!("{k:?}")));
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
            (
                o.id,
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
                        Stats::Fixed { power, toughness } => {
                            (i32::from(*power), i32::from(*toughness))
                        }
                        Stats::GraveyardCardTypes {
                            power_offset,
                            toughness_offset,
                            controller_only,
                        } => {
                            let owner = controller_only.then_some(o.controller);
                            let n = characteristics::graveyard_cards(state, owner)
                                .flat_map(|o| state.faces(o).definition(defs).card_types())
                                .collect::<BTreeSet<_>>()
                                .len() as i32;
                            (
                                n + i32::from(*power_offset),
                                n + i32::from(*toughness_offset),
                            )
                        }
                        Stats::ExiledWithSource => (0, 0),
                    }),
                },
            )
        })
        .collect()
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
pub(super) fn evaluate_state(
    defs: &Definitions,
    state: &State,
) -> Result<BTreeMap<ObjectId, Characteristics>, Error> {
    let mut base = base(defs, state);
    let mut components = vec![];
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
                stamp.ids[&format!("definition:{i}")],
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
    let mut graveyard_sizes = [0; 2];
    for card in characteristics::graveyard_cards(state, None) {
        graveyard_sizes[card.owner.index()] += 1;
    }
    let types = layers::evaluate_runtime(&base, &components, graveyard_sizes).map_err(error)?;
    let grave = |owner: Option<Player>| {
        characteristics::graveyard_cards(state, owner)
            .flat_map(|o| types[&o.id].types.iter().copied())
            .collect::<BTreeSet<_>>()
    };
    for object in state.objects.values() {
        let id = object.id;
        let def = state.faces(object).definition(defs);
        if let Some(stats) = def.printed_stats() {
            base.get_mut(&id).unwrap().stats = Some(match stats {
                Stats::Fixed { power, toughness } => (i32::from(*power), i32::from(*toughness)),
                Stats::GraveyardCardTypes {
                    power_offset,
                    toughness_offset,
                    controller_only,
                } => {
                    let n = if types[&id].abilities.contains("printed") {
                        grave(controller_only.then_some(types[&id].controller)).len() as i32
                    } else {
                        0
                    };
                    (
                        n + i32::from(*power_offset),
                        n + i32::from(*toughness_offset),
                    )
                }
                Stats::ExiledWithSource => {
                    if types[&id].abilities.contains("printed")
                        && types[&id].types.contains(&CardType::Creature)
                    {
                        characteristics::linked_exile_stats(state, object)
                    } else {
                        (0, 0)
                    }
                }
            });
        }
        if object.zone != Zone::Battlefield {
            continue;
        }
        let Some(stamp) = state.layers.objects.get(&id) else {
            continue;
        };
        if let Definition::Creature { abilities, .. } | Definition::TokenCreature { abilities, .. } =
            def
            && let Some(effect) = &abilities.conditional
        {
            let grave = grave(Some(types[&id].controller));
            let enabled = match &effect.condition {
                Condition::ControllerGraveyardContains { types } => types.is_subset(&grave),
                Condition::ControllerGraveyardCardTypes { minimum } => grave.len() >= *minimum,
                Condition::ControllerGraveyardCards { minimum } => {
                    graveyard_sizes[types[&id].controller.index()] >= *minimum
                }
            };
            if enabled {
                let mut changes = vec![Change::ModifyStats(effect.power, effect.toughness)];
                changes.extend(
                    effect
                        .keywords
                        .iter()
                        .map(|k| Change::Ability(format!("{k:?}"))),
                );
                add(
                    &mut components,
                    stamp.ids["conditional"],
                    printed_timestamp(state, id, stamp),
                    Some((id, "printed".into())),
                    Affected::Object(id),
                    &changes,
                )?;
            }
        }
        if let Definition::Equipment {
            power,
            toughness,
            keywords,
            ..
        } = def
            && let Some(target) = object.attached_to
        {
            let mut changes = vec![Change::ModifyStats(*power, *toughness)];
            changes.extend(keywords.iter().map(|k| Change::Ability(format!("{k:?}"))));
            add(
                &mut components,
                stamp.ids["equipment"],
                printed_timestamp(state, id, stamp),
                Some((id, "printed".into())),
                Affected::Object(target),
                &changes,
            )?;
        }
        if let Some([p, t]) = defs.controller_anthem(&object.card) {
            add(
                &mut components,
                stamp.ids["anthem"],
                printed_timestamp(state, id, stamp),
                Some((id, "printed".into())),
                Affected::CreaturesControlledBySource,
                &[Change::ModifyStats(p, t)],
            )?;
        }
        // Counters and resolving prowess bonuses are independent of the ability
        // that produced them; losing prowess does not erase an existing bonus.
        let modifier = object.stat_counter_modifier();
        let p = modifier + i32::from(object.temporary_stats[0]);
        let t = modifier + i32::from(object.temporary_stats[1]);
        if p != 0 || t != 0 {
            // Split counters from i16 temporary bonuses to retain full u16 range.
            let mut changes = vec![Change::ModifyStats(
                object.temporary_stats[0],
                object.temporary_stats[1],
            )];
            let mut remaining = modifier;
            while remaining != 0 {
                let chunk = remaining.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                changes.push(Change::ModifyStats(chunk, chunk));
                remaining -= i32::from(chunk);
            }
            add(
                &mut components,
                stamp.ids["adjustments"],
                stamp.timestamp,
                None,
                Affected::Object(id),
                &changes,
            )?;
        }
    }
    let mut values =
        layers::evaluate_runtime(&base, &components, graveyard_sizes).map_err(error)?;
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
    if !active(defs, state) {
        return None;
    }
    evaluate_state(defs, state)
        .expect("validated persisted continuous effects")
        .remove(&id)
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
    let value = evaluate_state(defs, &projected.state)?.remove(&id).unwrap();
    Ok(EntryCharacteristics {
        types: value.types,
        printed_abilities: value.abilities.contains("printed"),
        controller: value.controller,
    })
}

pub(super) fn printed_abilities(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    current(defs, state, id).is_none_or(|v| v.abilities.contains("printed"))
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
    current(defs, state, id)
        .map(|v| v.types)
        .unwrap_or_else(|| {
            state
                .faces(&state.objects[&id])
                .definition(defs)
                .card_types()
        })
}
pub(super) fn colors(defs: &Definitions, state: &State, id: ObjectId) -> BTreeSet<Color> {
    current(defs, state, id)
        .map(|v| v.colors)
        .unwrap_or_else(|| state.faces(&state.objects[&id]).colors(defs))
}
pub(super) fn has_planeswalker_subtype(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    subtype: &str,
) -> bool {
    if let Some(value) = current(defs, state, id) {
        return value.types.contains(&CardType::Planeswalker) && value.subtypes.contains(subtype);
    }
    matches!(
        state.faces(&state.objects[&id]).definition(defs),
        Definition::PlaneswalkerBackFace { subtype: printed, .. }
            | Definition::Planeswalker { subtype: Some(printed), .. } if printed == subtype
    )
}

pub(super) fn nonbasic(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    current(defs, state, id)
        .map(|v| v.is_nonbasic_land())
        .unwrap_or_else(|| {
            state
                .faces(&state.objects[&id])
                .definition(defs)
                .is_nonbasic_land()
        })
}
pub(super) fn visible(
    defs: &Definitions,
    state: &State,
    actor: Player,
) -> BTreeMap<ObjectId, Characteristics> {
    let values = if active(defs, state) {
        evaluate_state(defs, state).expect("validated persisted continuous effects")
    } else {
        let mut values = base(defs, state);
        for (id, v) in &mut values {
            v.apply_devoid();
            if state.objects[id].zone == Zone::Battlefield {
                v.stats = characteristics::creature_stats(defs, state, *id);
            } else if matches!(
                state.faces(&state.objects[id]).definition(defs),
                Definition::Vehicle { .. }
            ) {
                v.stats = None;
            }
            if state.objects[id].zone == Zone::Battlefield {
                let object = &state.objects[id];
                if let Definition::Creature { abilities, .. }
                | Definition::TokenCreature { abilities, .. } =
                    state.faces(object).definition(defs)
                    && let Some(effect) = &abilities.conditional
                    && effect.condition.evaluate(defs, state, object.controller)
                {
                    v.abilities
                        .extend(effect.keywords.iter().map(|k| format!("{k:?}")));
                }
                for equipment in state
                    .objects
                    .values()
                    .filter(|e| e.zone == Zone::Battlefield && e.attached_to == Some(*id))
                {
                    if let Definition::Equipment { keywords, .. } =
                        state.faces(equipment).definition(defs)
                    {
                        v.abilities
                            .extend(keywords.iter().map(|k| format!("{k:?}")));
                    }
                }
            }
        }
        values
    };
    values
        .into_iter()
        .filter(|(id, _)| {
            let o = &state.objects[id];
            !matches!(o.zone, Zone::Library | Zone::Hand)
                || o.zone == Zone::Hand && o.owner == actor
        })
        .collect()
}

#[cfg(test)]
#[path = "continuous_tests.rs"]
mod tests;
