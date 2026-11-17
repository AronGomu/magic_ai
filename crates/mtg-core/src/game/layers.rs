//! Explicit continuous-effect evaluation (CR 613). This seam does not discover
//! effects from Oracle text or install effects into the game action/replay model.
//! Callers supply semantic dependencies (613.8), timestamps and base values.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Characteristics {
    pub name: String,
    pub controller: Player,
    pub types: BTreeSet<CardType>,
    pub supertypes: BTreeSet<String>,
    pub subtypes: BTreeSet<String>,
    pub colors: BTreeSet<Color>,
    /// Stable ability identities; removing an ability removes its source guard.
    pub abilities: BTreeSet<String>,
    pub stats: Option<(i32, i32)>,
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
#[derive(Debug, Clone)]
pub enum Change {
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
    Supertypes {
        add: BTreeSet<String>,
        remove: BTreeSet<String>,
    },
    Subtypes {
        add: BTreeSet<String>,
        remove: BTreeSet<String>,
    },
    Colors(BTreeSet<Color>),
    RemoveAbilities,
    Ability(String),
    BaseStats(i32, i32),
    ModifyStats(i16, i16),
    SwitchStats,
}
impl Change {
    fn layer(&self) -> Layer {
        match self {
            Self::Control(_) => Layer::Control,
            Self::Name(_) => Layer::Text,
            Self::AddTypesAndSubtypes { .. }
            | Self::Types { .. }
            | Self::Supertypes { .. }
            | Self::Subtypes { .. } => Layer::Type,
            Self::Colors(_) => Layer::Color,
            Self::RemoveAbilities | Self::Ability(_) => Layer::Ability,
            Self::BaseStats(..) => Layer::BaseStats,
            Self::ModifyStats(..) => Layer::ModifyStats,
            Self::SwitchStats => Layer::SwitchStats,
        }
    }
    fn apply(&self, value: &mut Characteristics) {
        match self {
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
            Self::Supertypes { add, remove } => {
                value.supertypes.retain(|t| !remove.contains(t));
                value.supertypes.extend(add.iter().cloned());
            }
            Self::Subtypes { add, remove } => {
                value.subtypes.retain(|t| !remove.contains(t));
                value.subtypes.extend(add.iter().cloned());
            }
            Self::Colors(c) => value.colors.clone_from(c),
            Self::RemoveAbilities => value.abilities.clear(),
            Self::Ability(a) => {
                value.abilities.insert(a.clone());
            }
            Self::BaseStats(p, t) => value.stats = Some((*p, *t)),
            Self::ModifyStats(p, t) => {
                if let Some(stats) = &mut value.stats {
                    stats.0 += i32::from(*p);
                    stats.1 += i32::from(*t);
                }
            }
            Self::SwitchStats => {
                if let Some((p, t)) = &mut value.stats {
                    std::mem::swap(p, t);
                }
            }
        }
    }
}
#[derive(Debug, Clone)]
pub enum Affected {
    Object(ObjectId),
    CreaturesControlledBySource,
    Type(CardType),
}
#[derive(Debug, Clone)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerError {
    DuplicateComponent,
    InconsistentEffect,
    MissingSource,
    InvalidDependency,
    StatOverflow,
}

/// Re-evaluate from immutable base values every time, never from the prior result.
/// Copy/CDA/text substitution, automatic dependency discovery and duration/control
/// readiness integration are caller obligations, not implied by this API.
pub fn evaluate(
    base: &BTreeMap<ObjectId, Characteristics>,
    components: &[Component],
) -> Result<BTreeMap<ObjectId, Characteristics>, LayerError> {
    let mut seen = BTreeSet::new();
    let mut identities = BTreeMap::new();
    for c in components {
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
        let mut pending: BTreeMap<_, _> = components
            .iter()
            .filter(|c| c.change.layer() == layer)
            .map(|c| (c.effect, c))
            .collect();
        while !pending.is_empty() {
            // A cycle is ignored only within its strongly connected component:
            // downstream dependents must still wait for the entire cycle.
            let ready = pending
                .values()
                .filter(|c| {
                    let group = cycle_group(&pending, c.effect);
                    group.iter().all(|id| {
                        pending[id].depends_on.iter().all(|dependency| {
                            !pending.contains_key(dependency) || group.contains(dependency)
                        })
                    })
                })
                .min_by_key(|c| (c.timestamp, c.effect))
                .unwrap();
            let root = ready.effect;
            let mut group: Vec<_> = pending
                .values()
                .filter(|c| {
                    reaches(&pending, root, c.effect, &mut BTreeSet::new())
                        && reaches(&pending, c.effect, root, &mut BTreeSet::new())
                })
                .copied()
                .collect();
            group.sort_by_key(|c| (c.timestamp, c.effect));
            for c in group {
                pending.remove(&c.effect);
                if !started.contains(&c.effect)
                    && c.source
                        .as_ref()
                        .is_some_and(|(id, a)| !values[id].abilities.contains(a))
                {
                    continue;
                }
                let source_controller = c.source.as_ref().map(|(id, _)| values[id].controller);
                // Freeze the affected set for this component before mutating objects.
                let affected: Vec<_> = values
                    .iter()
                    .filter(|(id, v)| match c.affected {
                        Affected::Object(target) => **id == target,
                        Affected::Type(t) => v.types.contains(&t),
                        Affected::CreaturesControlledBySource => {
                            Some(v.controller) == source_controller
                                && v.types.contains(&CardType::Creature)
                        }
                    })
                    .map(|(id, _)| *id)
                    .collect();
                let affected = affected_sets.entry(c.effect).or_insert(affected).clone();
                started.insert(c.effect);
                for id in affected {
                    let value = values.get_mut(&id).unwrap();
                    if let (Change::ModifyStats(p, t), Some((power, toughness))) =
                        (&c.change, value.stats)
                        && (power.checked_add(i32::from(*p)).is_none()
                            || toughness.checked_add(i32::from(*t)).is_none())
                    {
                        return Err(LayerError::StatOverflow);
                    }
                    c.change.apply(value);
                }
            }
        }
    }
    Ok(values)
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
                name: "Gideon Jura".into(),
                controller: Player::One,
                types: [CardType::Planeswalker].into(),
                supertypes: ["Legendary".into()].into(),
                subtypes: Default::default(),
                colors: [Color::White].into(),
                abilities: ["animate".into()].into(),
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
    fn dependencies_override_timestamps_and_cycles_do_not_release_dependents() {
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
        assert_eq!(
            evaluate(&base(), &[green, blue, red]).unwrap()[&ObjectId(1)].colors,
            [Color::Green].into()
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
