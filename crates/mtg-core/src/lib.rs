//! Deterministic rules primitives. This is not yet a playable Magic engine.
//! No filesystem, clock, network, UI, or policy dependency belongs here.
pub mod game;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Player {
    One,
    Two,
}
impl Player {
    pub fn opponent(self) -> Self {
        match self {
            Self::One => Self::Two,
            Self::Two => Self::One,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::One => 0,
            Self::Two => 1,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ObjectId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
}
/// Counter kinds with implemented rules. Other counter kinds and replacement
/// effects are not represented by this bounded counter model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CounterKind {
    Void,
    PlusOnePlusOne,
    Loyalty,
    Defense,
    Flying,
    Stun,
    Charge,
    MinusOneMinusOne,
    Fuse,
}
impl CounterKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Void => "Void",
            Self::PlusOnePlusOne => "+1/+1",
            Self::Loyalty => "Loyalty",
            Self::Defense => "Defense",
            Self::Flying => "Flying",
            Self::Stun => "Stun",
            Self::Charge => "Charge",
            Self::MinusOneMinusOne => "-1/-1",
            Self::Fuse => "Fuse",
        }
    }
}
/// Player counters with implemented rules; these are independent of objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PlayerCounterKind {
    Rad,
    Energy,
}
pub type PlayerCounters = [BTreeMap<PlayerCounterKind, u32>; 2];
fn no_player_counters(counters: &PlayerCounters) -> bool {
    counters.iter().all(BTreeMap::is_empty)
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub added_subtypes: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counters: BTreeMap<CounterKind, u16>,
    /// The choice linked to this permanent's as-enters and static abilities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_creature_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_name: Option<String>,
    pub class_level: u8,
    pub token: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spell_copy: bool,
    /// A rule-changing effect on this stack identity, outside its copiable values.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    spell_uncounterable: bool,
    /// A temporary card created by a copy effect, including after it is cast.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub card_copy: bool,
    pub attached_to: Option<ObjectId>,
    pub temporary_stats: [i16; 2],
    pub id: ObjectId,
    /// The physical face under a battlefield copy effect. `card` supplies
    /// the effective definition while the copy lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncopied_face: Option<String>,
    /// The copied values come from a back face.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copies_back_face: bool,
    /// The effect and immediate template that supplied the copied values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_copy: Option<game::PermanentCopyProvenance>,
    #[serde(
        default,
        skip_serializing_if = "game::PermanentCopyAdditions::is_empty"
    )]
    copy_additions: game::PermanentCopyAdditions,
    /// The pair of abilities that exiled this exact object identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exiled_with: Option<game::ExileLink>,
    /// The physical split card represented by this half on the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    split_card: Option<String>,
    pub card: String,
    pub owner: Player,
    pub controller: Player,
    pub zone: Zone,
    pub tapped: bool,
}
impl Object {
    pub(crate) fn is_card(&self) -> bool {
        !self.token && !self.spell_copy && !self.card_copy
    }

    pub(crate) fn counter_count(&self, kind: CounterKind) -> u16 {
        self.counters.get(&kind).copied().unwrap_or(0)
    }

    pub(crate) fn stat_counter_modifier(&self) -> i32 {
        i32::from(self.counter_count(CounterKind::PlusOnePlusOne))
            - i32::from(self.counter_count(CounterKind::MinusOneMinusOne))
    }

    pub(crate) fn untap(&mut self) {
        if !self.tapped {
            return;
        }
        // A stun counter replaces the untap, including outside the untap step.
        match self.counters.get(&CounterKind::Stun).copied().unwrap_or(0) {
            0 => self.tapped = false,
            1 => {
                self.counters.remove(&CounterKind::Stun);
            }
            count => {
                self.counters.insert(CounterKind::Stun, count - 1);
            }
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicObject {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub added_subtypes: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counters: BTreeMap<CounterKind, u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_creature_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_name: Option<String>,
    pub class_level: u8,
    pub token: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spell_copy: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub card_copy: bool,
    pub attached_to: Option<ObjectId>,
    pub id: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncopied_face: Option<String>,
    /// The copied values come from a back face.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copies_back_face: bool,
    /// The effect and immediate template that supplied the copied values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_copy: Option<game::PermanentCopyProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exiled_with: Option<game::ExileLink>,
    pub card: String,
    pub owner: Player,
    pub controller: Player,
    pub zone: Zone,
    pub tapped: bool,
}
impl From<&Object> for PublicObject {
    fn from(object: &Object) -> Self {
        Self {
            added_subtypes: object.added_subtypes.clone(),
            counters: object.counters.clone(),
            chosen_creature_type: object.chosen_creature_type.clone(),
            chosen_name: object.chosen_name.clone(),
            class_level: object.class_level,
            token: object.token,
            spell_copy: object.spell_copy,
            card_copy: object.card_copy,
            attached_to: object.attached_to,
            id: object.id,
            uncopied_face: object.uncopied_face.clone(),
            copies_back_face: object.copies_back_face,
            permanent_copy: object.permanent_copy,
            exiled_with: object.exiled_with,
            card: object.card.clone(),
            owner: object.owner,
            controller: object.controller,
            zone: object.zone,
            tapped: object.tapped,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    #[serde(default, skip_serializing_if = "no_player_counters")]
    pub player_counters: PlayerCounters,
    pub actor: Player,
    pub life: [i32; 2],
    pub priority: Player,
    pub own_hand: Vec<PublicObject>,
    pub public_objects: Vec<PublicObject>,
    pub hand_sizes: [usize; 2],
    pub library_sizes: [usize; 2],
}
/// Tracks mutable accesses to state fields that affect continuous-effect
/// evaluation so caches stay sound without manual invalidation calls.
#[derive(Debug, Clone, Default)]
pub(crate) struct Versioned<T> {
    inner: T,
    version: u64,
}
impl<T> Versioned<T> {
    pub(crate) const fn new(inner: T) -> Self {
        Self { inner, version: 0 }
    }
    #[inline(always)]
    pub(crate) fn version(&self) -> u64 {
        self.version
    }
    /// Mutate without invalidating evaluation caches. Callers must only touch
    /// fields that cannot affect continuous-effect evaluation or board summaries.
    #[inline(always)]
    pub(crate) fn inner_mut_unchecked(&mut self) -> &mut T {
        &mut self.inner
    }
}
impl<T: PartialEq> PartialEq for Versioned<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}
impl<T: Eq> Eq for Versioned<T> {}
impl<T: Serialize> Serialize for Versioned<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.inner.serialize(serializer)
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Versioned<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new)
    }
}
impl<T> std::ops::Deref for Versioned<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        &self.inner
    }
}
impl<T> std::ops::DerefMut for Versioned<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        self.version = self.version.wrapping_add(1);
        &mut self.inner
    }
}
fn is_empty_versioned_map<K, V>(map: &Versioned<BTreeMap<K, V>>) -> bool {
    map.inner.is_empty()
}
/// Scenario state: zone transitions and visibility only. Turn and stack rules
/// are deliberately not simulated until supported by rules scenarios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    layers: Versioned<game::continuous::Runtime>,
    #[serde(default, skip_serializing_if = "no_player_counters")]
    player_counters: PlayerCounters,
    /// Controllers of permanents that left the battlefield during this turn.
    #[serde(default)]
    permanent_left_battlefield_this_turn: [bool; 2],
    objects: Versioned<BTreeMap<ObjectId, Object>>,
    /// The physical front of each card with its back face up.
    #[serde(default, skip_serializing_if = "is_empty_versioned_map")]
    transformed_fronts: Versioned<BTreeMap<ObjectId, String>>,
    /// Represented creature card for each physical card cast as an Adventure.
    #[serde(default, skip_serializing_if = "is_empty_versioned_map")]
    adventure_fronts: Versioned<BTreeMap<ObjectId, String>>,
    next_id: u64,
    life: [i32; 2],
    priority: Player,
    #[serde(skip)]
    eval_cache: game::continuous::EvalCache,
}
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RuleError {
    #[error("permanent counters require an object on the battlefield")]
    NotBattlefield,
    #[error("counter capacity exhausted")]
    CounterCapacity,
    #[error("a token outside the battlefield cannot change zones again")]
    TokenCannotMove,
    #[error("a spell copy outside the stack cannot change zones again")]
    CopyCannotMove,
    #[error("unknown object")]
    UnknownObject,
    #[error("object identity exhausted")]
    IdExhausted,
    #[error("object is already in that zone")]
    SameZone,
}
impl Default for State {
    fn default() -> Self {
        Self {
            layers: Default::default(),
            player_counters: Default::default(),
            permanent_left_battlefield_this_turn: [false; 2],
            objects: Versioned::new(BTreeMap::new()),
            transformed_fronts: Versioned::new(BTreeMap::new()),
            adventure_fronts: Versioned::new(BTreeMap::new()),
            next_id: 1,
            life: [20, 20],
            priority: Player::One,
            eval_cache: Default::default(),
        }
    }
}
impl State {
    #[inline(always)]
    pub(crate) fn eval_stamp(&self, defs: &game::Definitions) -> game::continuous::EvalStamp {
        game::continuous::EvalStamp::new(
            self.objects.version(),
            self.layers.version(),
            self.transformed_fronts.version(),
            self.adventure_fronts.version(),
            defs.cache_id(),
        )
    }

    #[inline(always)]
    pub(crate) fn set_tapped(&mut self, id: ObjectId, tapped: bool) {
        if let Some(object) = self.objects.inner_mut_unchecked().get_mut(&id) {
            object.tapped = tapped;
        }
    }

    pub(crate) fn untap_object(&mut self, id: ObjectId) {
        let Some(object) = self.objects.get(&id) else {
            return;
        };
        if !object.tapped {
            return;
        }
        if object.counter_count(CounterKind::Stun) > 0 {
            self.objects.get_mut(&id).unwrap().untap();
        } else {
            self.objects.inner_mut_unchecked().get_mut(&id).unwrap().tapped = false;
        }
    }

    pub fn player_counter(&self, player: Player, kind: PlayerCounterKind) -> u32 {
        self.player_counters[player.index()]
            .get(&kind)
            .copied()
            .unwrap_or(0)
    }
    pub fn add_player_counters(
        &mut self,
        player: Player,
        kind: PlayerCounterKind,
        amount: u32,
    ) -> Result<(), RuleError> {
        if amount > 0 {
            let total = self
                .player_counter(player, kind)
                .checked_add(amount)
                .ok_or(RuleError::CounterCapacity)?;
            self.player_counters[player.index()].insert(kind, total);
        }
        Ok(())
    }
    /// Remove as many as possible and keep the public map free of zero entries.
    pub fn remove_player_counters(
        &mut self,
        player: Player,
        kind: PlayerCounterKind,
        amount: u32,
    ) -> u32 {
        let before = self.player_counter(player, kind);
        let removed = before.min(amount);
        let counters = &mut self.player_counters[player.index()];
        if removed == before {
            counters.remove(&kind);
        } else {
            counters.insert(kind, before - removed);
        }
        removed
    }
    pub fn insert(
        &mut self,
        card: String,
        owner: Player,
        zone: Zone,
    ) -> Result<ObjectId, RuleError> {
        let next = self.next_id.checked_add(1).ok_or(RuleError::IdExhausted)?;
        let id = ObjectId(self.next_id);
        self.objects.insert(
            id,
            Object {
                added_subtypes: BTreeSet::new(),
                counters: BTreeMap::new(),
                chosen_creature_type: None,
                chosen_name: None,
                class_level: 1,
                token: false,
                spell_copy: false,
                spell_uncounterable: false,
                card_copy: false,
                attached_to: None,
                temporary_stats: [0; 2],
                id,
                uncopied_face: None,
                copies_back_face: false,
                permanent_copy: None,
                copy_additions: Default::default(),
                exiled_with: None,
                split_card: None,
                card,
                owner,
                controller: owner,
                zone,
                tapped: false,
            },
        );
        self.next_id = next;
        Ok(id)
    }
    /// A fresh identity is allocated on zone change (CR 400.7 default).
    /// Rule exceptions must be implemented by future effect-specific operations.
    pub fn move_object(&mut self, id: ObjectId, zone: Zone) -> Result<ObjectId, RuleError> {
        let object = self.objects.get(&id).ok_or(RuleError::UnknownObject)?;
        // Re-exiling creates a fresh object even without a zone change (CR 400.8).
        if object.zone == zone && zone != Zone::Exile {
            return Err(RuleError::SameZone);
        }
        if (object.spell_copy && object.zone != Zone::Stack)
            || (object.card_copy && object.zone != Zone::Stack && zone != Zone::Stack)
        {
            return Err(RuleError::CopyCannotMove);
        }
        if object.token && object.zone != Zone::Battlefield {
            return Err(RuleError::TokenCannotMove);
        }
        let next = self.next_id.checked_add(1).ok_or(RuleError::IdExhausted)?;
        let new_id = ObjectId(self.next_id);
        let mut object = object.clone();
        if object.zone == Zone::Battlefield {
            self.permanent_left_battlefield_this_turn[object.controller.index()] = true;
        }
        object.id = new_id;
        if let Some(face) = object.uncopied_face.take() {
            object.card = face;
        }
        object.copies_back_face = false;
        object.permanent_copy = None;
        object.copy_additions = Default::default();
        object.exiled_with = None;
        if self.layers.has_flying_counter_stamp(id) {
            self.layers.clear_flying_counter(id);
        }
        if let Some(front) = self.transformed_fronts.remove(&id) {
            if object.zone == Zone::Stack && zone == Zone::Battlefield {
                self.transformed_fronts.insert(new_id, front);
            } else {
                object.card = front;
            }
        }
        if let Some(front) = self.adventure_fronts.remove(&id) {
            object.card = front;
        }
        if let Some(card) = object.split_card.take() {
            object.card = card;
        }
        object.zone = zone;
        object.spell_uncounterable = false;
        object.tapped = false;
        object.class_level = 1;
        object.attached_to = None;
        object.chosen_creature_type = None;
        object.chosen_name = None;
        object.temporary_stats = [0; 2];
        // Counters cease to exist on a zone change; this is not a counter-removal
        // event (CR 122.2). The cloned old object remains available for LKI callers.
        object.counters.clear();
        object.added_subtypes.clear();
        object.controller = object.owner;
        self.objects.remove(&id);
        self.objects.insert(new_id, object);
        self.next_id = next;
        Ok(new_id)
    }
    /// Add counters without checking state-based actions between an effect's
    /// instructions. The caller completes the effect before checking those actions.
    /// Invalid identities/zones and bounded-count overflow leave state unchanged.
    pub fn add_permanent_counters(
        &mut self,
        id: ObjectId,
        kind: CounterKind,
        amount: u16,
    ) -> Result<(), RuleError> {
        let object = self.objects.get(&id).ok_or(RuleError::UnknownObject)?;
        if object.zone != Zone::Battlefield {
            return Err(RuleError::NotBattlefield);
        }
        self.add_counters(id, kind, amount)
    }
    /// Counters can also exist on cards outside the battlefield (CR 122.1).
    pub fn add_counters(
        &mut self,
        id: ObjectId,
        kind: CounterKind,
        amount: u16,
    ) -> Result<(), RuleError> {
        let object = self.objects.get(&id).ok_or(RuleError::UnknownObject)?;
        let count = object
            .counter_count(kind)
            .checked_add(amount)
            .ok_or(RuleError::CounterCapacity)?;
        if amount > 0 {
            if kind == CounterKind::Flying {
                self.layers.stamp_flying_counter(id)?;
            }
            self.objects
                .get_mut(&id)
                .unwrap()
                .counters
                .insert(kind, count);
        }
        Ok(())
    }

    pub(crate) fn remove_counters(
        &mut self,
        id: ObjectId,
        kind: CounterKind,
        amount: u32,
    ) -> Result<(), RuleError> {
        let object = self.objects.get_mut(&id).ok_or(RuleError::UnknownObject)?;
        let remaining = u32::from(object.counter_count(kind)).saturating_sub(amount) as u16;
        if remaining == 0 {
            object.counters.remove(&kind);
            if kind == CounterKind::Flying && self.layers.has_flying_counter_stamp(id) {
                self.layers.clear_flying_counter(id);
            }
        } else {
            object.counters.insert(kind, remaining);
        }
        Ok(())
    }
    pub fn observe(&self, actor: Player) -> Observation {
        let mut result = Observation {
            player_counters: self.player_counters.clone(),
            actor,
            life: self.life,
            priority: self.priority,
            own_hand: vec![],
            public_objects: vec![],
            hand_sizes: [0, 0],
            library_sizes: [0, 0],
        };
        for object in self.objects.values() {
            match object.zone {
                Zone::Library => result.library_sizes[object.owner.index()] += 1,
                Zone::Hand => {
                    result.hand_sizes[object.owner.index()] += 1;
                    if object.owner == actor {
                        result.own_hand.push(object.into())
                    }
                }
                _ => result.public_objects.push(object.into()),
            }
        }
        result
    }
    /// Privileged inspection is a separate API, never passed into policies.
    pub fn inspect(&self) -> Vec<&Object> {
        self.objects.values().collect()
    }
}

/// An explicit, portable random-outcome tape. Adapters share outcomes, not PRNG seeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RandomTape {
    values: Vec<u64>,
    cursor: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    generator: Option<GameRandomGenerator>,
}
/// Counter-mode SHA-256 stream; independent of policy state and host timing.
/// Domain, integer byte order and rejection sampling are part of algorithm v1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GameRandomGenerator {
    seed: u64,
    counter: u64,
}
impl GameRandomGenerator {
    fn choose(&mut self, bound: u64) -> Result<u64, &'static str> {
        use sha2::{Digest, Sha256};
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let next = self
                .counter
                .checked_add(1)
                .ok_or("game random counter exhausted")?;
            let mut hash = Sha256::new();
            hash.update(b"Magic_AI game random v1\0");
            hash.update(self.seed.to_le_bytes());
            hash.update(self.counter.to_le_bytes());
            let digest = hash.finalize();
            let word = u64::from_le_bytes(digest[..8].try_into().unwrap());
            self.counter = next;
            // A multiple of bound accepted words: no modulo bias.
            if word >= threshold {
                return Ok(word % bound);
            }
        }
    }
}
impl RandomTape {
    pub const SEEDED_ALGORITHM: &'static str = "sha256-counter-le64-rejection-v1";
    /// Generate each game outcome only when its actual exclusive bound is known.
    /// Export consumed outcomes to a tape for independent deterministic replay.
    pub fn seeded(seed: u64) -> Self {
        Self {
            values: vec![],
            cursor: 0,
            generator: Some(GameRandomGenerator { seed, counter: 0 }),
        }
    }
    pub fn outcomes(&self) -> &[u64] {
        &self.values[..self.cursor]
    }
    pub fn new(values: Vec<u64>) -> Self {
        Self {
            values,
            cursor: 0,
            generator: None,
        }
    }
    pub fn choose(&mut self, exclusive_bound: u64) -> Result<u64, &'static str> {
        if exclusive_bound == 0 {
            return Err("random outcome out of range");
        }
        if self.cursor == self.values.len()
            && let Some(mut generator) = self.generator.clone()
        {
            let value = generator.choose(exclusive_bound)?;
            self.values.push(value);
            self.generator = Some(generator);
        }
        let value = *self
            .values
            .get(self.cursor)
            .ok_or("random tape exhausted")?;
        if exclusive_bound == 0 || value >= exclusive_bound {
            return Err("random outcome out of range");
        }
        self.cursor += 1;
        Ok(value)
    }
    pub fn consumed(&self) -> usize {
        self.cursor
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters_accumulate_and_failed_or_zero_additions_are_atomic() {
        let mut state = State::default();
        let id = state
            .insert("Army".into(), Player::One, Zone::Battlefield)
            .unwrap();
        let empty = state.clone();
        state
            .add_permanent_counters(id, CounterKind::PlusOnePlusOne, 0)
            .unwrap();
        assert_eq!(state, empty);
        assert!(
            serde_json::to_value(&state).unwrap()["objects"]["1"]
                .get("counters")
                .is_none()
        );
        state
            .add_permanent_counters(id, CounterKind::PlusOnePlusOne, 2)
            .unwrap();
        state
            .add_permanent_counters(id, CounterKind::PlusOnePlusOne, u16::MAX - 2)
            .unwrap();
        assert_eq!(
            state.objects[&id].counters[&CounterKind::PlusOnePlusOne],
            u16::MAX
        );
        let before = state.clone();
        assert_eq!(
            state.add_permanent_counters(id, CounterKind::PlusOnePlusOne, 1),
            Err(RuleError::CounterCapacity)
        );
        assert_eq!(state, before);
        assert_eq!(
            state.add_permanent_counters(ObjectId(99), CounterKind::PlusOnePlusOne, 1),
            Err(RuleError::UnknownObject)
        );
        assert_eq!(state, before);
        for zone in [
            Zone::Hand,
            Zone::Library,
            Zone::Graveyard,
            Zone::Exile,
            Zone::Stack,
        ] {
            let id = state.insert("card".into(), Player::Two, zone).unwrap();
            let before = state.clone();
            assert_eq!(
                state.add_permanent_counters(id, CounterKind::PlusOnePlusOne, 1),
                Err(RuleError::NotBattlefield)
            );
            assert_eq!(state, before);
        }
    }

    #[test]
    fn counters_clear_only_on_successful_zone_changes_and_lki_keeps_the_old_value() {
        for token in [false, true] {
            for destination in [Zone::Graveyard, Zone::Exile, Zone::Hand, Zone::Library] {
                let mut state = State::default();
                let id = state
                    .insert("Army".into(), Player::One, Zone::Battlefield)
                    .unwrap();
                state.objects.get_mut(&id).unwrap().token = token;
                state
                    .add_permanent_counters(id, CounterKind::PlusOnePlusOne, 3)
                    .unwrap();
                let lki = state.objects[&id].clone();
                let before = state.clone();
                assert_eq!(
                    state.move_object(id, Zone::Battlefield),
                    Err(RuleError::SameZone)
                );
                assert_eq!(state, before);
                state.next_id = u64::MAX;
                let before = state.clone();
                assert_eq!(
                    state.move_object(id, destination),
                    Err(RuleError::IdExhausted)
                );
                assert_eq!(state, before);
                state.next_id = 2;
                let fresh = state.move_object(id, destination).unwrap();
                assert_ne!(id, fresh);
                assert!(state.objects[&fresh].counters.is_empty());
                assert_eq!(lki.counters[&CounterKind::PlusOnePlusOne], 3);
                if !token {
                    let returned = state.move_object(fresh, Zone::Battlefield).unwrap();
                    assert!(state.objects[&returned].counters.is_empty());
                }
            }
        }
    }

    #[test]
    fn counters_survive_serialization_and_are_visible_to_both_players() {
        let mut state = State::default();
        state
            .insert("Army".into(), Player::One, Zone::Battlefield)
            .unwrap();
        let mut saved = serde_json::to_value(&state).unwrap();
        saved["objects"]["1"]["counters"] = serde_json::json!({"PlusOnePlusOne": 2});
        let restored: State = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(serde_json::to_value(&restored).unwrap(), saved);
        for player in [Player::One, Player::Two] {
            let visible = serde_json::to_value(restored.observe(player)).unwrap();
            assert_eq!(
                visible["public_objects"][0]["counters"]["PlusOnePlusOne"],
                2
            );
        }
    }

    #[test]
    fn departure_history_uses_last_controller_and_only_successful_battlefield_moves() {
        for zone in [Zone::Hand, Zone::Library, Zone::Graveyard, Zone::Exile] {
            let mut s = State::default();
            let id = s
                .insert("permanent".into(), Player::One, Zone::Battlefield)
                .unwrap();
            s.objects.get_mut(&id).unwrap().controller = Player::Two;
            let before = s.clone();
            assert_eq!(
                s.move_object(id, Zone::Battlefield),
                Err(RuleError::SameZone)
            );
            assert_eq!(s, before);
            s.next_id = u64::MAX;
            let before = s.clone();
            assert_eq!(s.move_object(id, zone), Err(RuleError::IdExhausted));
            assert_eq!(s, before);
            s.next_id = 2;
            s.move_object(id, zone).unwrap();
            assert_eq!(s.permanent_left_battlefield_this_turn, [false, true]);
        }
        let mut s = State::default();
        let id = s.insert("card".into(), Player::One, Zone::Hand).unwrap();
        let id = s.move_object(id, Zone::Graveyard).unwrap();
        s.move_object(id, Zone::Exile).unwrap();
        assert_eq!(s.permanent_left_battlefield_this_turn, [false; 2]);
    }

    #[test]
    fn token_departure_counts_before_the_token_ceases_to_exist() {
        let mut s = State::default();
        let id = s
            .insert("token".into(), Player::One, Zone::Battlefield)
            .unwrap();
        s.objects.get_mut(&id).unwrap().token = true;
        let departed = s.move_object(id, Zone::Graveyard).unwrap();
        assert_eq!(s.permanent_left_battlefield_this_turn, [true, false]);
        assert_eq!(
            s.move_object(departed, Zone::Hand),
            Err(RuleError::TokenCannotMove)
        );
    }
    #[test]
    fn illegal_transition_is_atomic() {
        let mut s = State::default();
        let id = s.insert("Island".into(), Player::One, Zone::Hand).unwrap();
        let before = s.clone();
        assert!(s.move_object(id, Zone::Hand).is_err());
        assert_eq!(s, before);
        assert!(s.move_object(ObjectId(999), Zone::Exile).is_err());
        assert_eq!(s, before);
    }
    #[test]
    fn zone_change_invalidates_old_identity() {
        let mut s = State::default();
        let a = s.insert("Island".into(), Player::One, Zone::Hand).unwrap();
        let b = s.move_object(a, Zone::Battlefield).unwrap();
        assert_ne!(a, b);
        assert_eq!(
            s.move_object(a, Zone::Graveyard),
            Err(RuleError::UnknownObject)
        );
    }
    #[test]
    fn inspector_does_not_change_policy_observation() {
        let mut s = State::default();
        s.insert("Secret".into(), Player::Two, Zone::Hand).unwrap();
        s.insert("Future".into(), Player::One, Zone::Library)
            .unwrap();
        let before = s.observe(Player::One);
        assert_eq!(s.inspect().len(), 2);
        assert_eq!(before, s.observe(Player::One));
        let text = serde_json::to_string(&before).unwrap();
        assert!(!text.contains("Secret"));
        assert!(!text.contains("Future"));
    }
    #[test]
    fn seeded_game_random_has_portable_vectors_and_exports_exact_bounded_tape() {
        let bounds = [
            60,
            59,
            58,
            2,
            u64::MAX,
            (1u64 << 63) + 1,
            7,
            (1u64 << 63) + 1,
        ];
        let mut generated = RandomTape::seeded(0);
        let values: Vec<_> = bounds
            .into_iter()
            .map(|bound| generated.choose(bound).unwrap())
            .collect();
        assert_eq!(
            values,
            vec![
                49,
                54,
                35,
                1,
                15116040374376174003,
                5746912186675888565,
                3,
                2298883507888330845
            ]
        );
        assert_eq!(generated.generator.as_ref().unwrap().counter, 10);
        assert_eq!(generated.outcomes(), values);
        let mut tape = RandomTape::new(values.clone());
        for (bound, value) in bounds.into_iter().zip(values) {
            assert_eq!(tape.choose(bound), Ok(value));
        }
        let mut restored: RandomTape =
            serde_json::from_str(&serde_json::to_string(&generated).unwrap()).unwrap();
        assert_eq!(restored.choose(43), generated.choose(43));
        assert_eq!(restored, generated);
    }
    #[test]
    fn seeded_random_errors_leave_counter_and_tape_unchanged() {
        let mut tape = RandomTape::seeded(1);
        let before = tape.clone();
        assert!(tape.choose(0).is_err());
        assert_eq!(tape, before);
        tape.generator.as_mut().unwrap().counter = u64::MAX;
        let before = tape.clone();
        assert!(tape.choose(2).is_err());
        assert_eq!(tape, before);
    }
    #[test]
    fn tape_failure_does_not_consume_randomness() {
        let mut t = RandomTape::new(vec![2]);
        assert!(t.choose(2).is_err());
        assert_eq!(t.consumed(), 0);
        assert_eq!(t.choose(3), Ok(2));
        assert!(t.choose(3).is_err());
    }
}
