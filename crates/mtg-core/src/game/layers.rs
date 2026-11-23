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

/// Re-evaluate from immutable base values every time, never from the prior result.
/// Printed Devoid applies before other layer-5 effects. Other CDA effects,
/// copy/text substitution, dependency discovery and duration/control readiness
/// are caller obligations. Graveyard-size modifiers require the runtime's
/// card counts, which are absent from these characteristic-only inputs.
pub fn evaluate(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
    evaluate_impl(base, components, None)
}
pub(super) fn evaluate_runtime(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
    graveyard_sizes: [usize; 2],
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
    evaluate_impl(base, components, Some(graveyard_sizes))
}
fn evaluate_impl(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
    graveyard_sizes: Option<[usize; 2]>,
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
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
            // Supported selectors/guards never inspect P/T. Do not evaluate
            // hypothetical arithmetic orders merely to discover dependencies.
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

            // Ignore a cycle only within its strongly connected component;
            // all external prerequisites of every member must be satisfied.
            let ready = graph
                .values()
                .filter(|c| {
                    let group = cycle_group(&graph, c.effect);
                    group.iter().all(|id| {
                        graph[id].depends_on.iter().all(|dependency| {
                            !pending.contains_key(dependency) || group.contains(dependency)
                        })
                    })
                })
                .min_by_key(|c| (c.timestamp, c.effect))
                .unwrap();
            // Even a cycle releases only one effect. CR 613.8c requires a new
            // dependency graph after each application; a cycle may then break.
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
        // Include any subsequent type-layer changes before layer 6 can
        // remove the mana abilities.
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
    let source_controller = c.source.as_ref().map(|(id, _)| values[id].controller);
    let only_sets_land_types = c.change.only_sets_land_types();
    Some(
        values
            .iter()
            .filter(|(_, v)| !only_sets_land_types || v.types.contains(&CardType::Land))
            .filter(|(_, v)| {
                !matches!(c.change, Change::AddCreatureSubtype(_))
                    || v.types.contains(&CardType::Creature)
                    || v.types.contains(&CardType::Kindred)
            })
            .filter(|(id, v)| match &c.affected {
                Affected::AllObjects => true,
                Affected::Object(target) => **id == *target,
                Affected::ObjectControlledBy { object, player } => {
                    **id == *object && v.controller == *player
                }
                Affected::BattlefieldSubtypeControlledBy { subtype, player } => {
                    v.zone == Zone::Battlefield
                        && v.controller == *player
                        && v.subtypes.contains(subtype)
                }
                Affected::Objects(ids) => ids.contains(id),
                Affected::Matching {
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
                Affected::Type(t) => v.types.contains(t),
                Affected::NonbasicLands => v.zone == Zone::Battlefield && v.is_nonbasic_land(),
                Affected::CreaturesOfAnyColor(colors) => v.is_creature_of_any_color(colors),
                Affected::OpposingCreaturesOfType(subtype) => source_controller
                    .is_some_and(|controller| v.is_opposing_creature_of_type(controller, subtype)),
                Affected::CreaturesControlledBySource
                | Affected::OtherCreaturesControlledBySource => {
                    v.zone == Zone::Battlefield
                        && Some(v.controller) == source_controller
                        && v.types.contains(&CardType::Creature)
                        && (c.affected != Affected::OtherCreaturesControlledBySource
                            || c.source.as_ref().is_some_and(|(source, _)| source != *id))
                }
            })
            .map(|(id, _)| *id)
            .collect(),
    )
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
fn cycle_group(pending: &BTreeMap<u64, &Component>, root: u64) -> BTreeSet<u64> {
    pending
        .keys()
        .copied()
        .filter(|id| {
            reaches(pending, root, *id, &mut BTreeSet::new())
                && reaches(pending, *id, root, &mut BTreeSet::new())
        })
        .collect()
}
fn reaches(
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
                    .any(|d| reaches(pending, *d, to, visited))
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
}
