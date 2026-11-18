//! Attachment legality after targeting has been checked, including untargeted
//! attachment and state-based actions. Shroud, hexproof and ward govern targets.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enchant {
    Permanent(CardType),
    PermanentYouControl(CardType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Aura,
    Equipment,
    Fortification,
}

impl Kind {
    pub(super) fn printed(definition: &Definition) -> Option<Self> {
        match definition {
            Definition::Aura { .. } => Some(Self::Aura),
            Definition::Equipment { .. } => Some(Self::Equipment),
            Definition::Fortification { .. } => Some(Self::Fortification),
            _ => None,
        }
    }

    pub(super) fn subtype(self) -> &'static str {
        match self {
            Self::Aura => "Aura",
            Self::Equipment => "Equipment",
            Self::Fortification => "Fortification",
        }
    }

    fn current(value: &layers::Characteristics) -> Option<Self> {
        [Self::Aura, Self::Equipment, Self::Fortification]
            .into_iter()
            .find(|kind| {
                value.types.contains(&match kind {
                    Self::Aura => CardType::Enchantment,
                    Self::Equipment | Self::Fortification => CardType::Artifact,
                }) && value.subtypes.contains(kind.subtype())
            })
    }

    pub(super) fn recipient(self, defs: &Definitions, s: &Snapshot, target: ObjectId) -> bool {
        match self {
            Self::Equipment => creature_stats(defs, &s.state, target).is_some(),
            Self::Fortification => damageable::is_type(defs, &s.state, target, CardType::Land),
            Self::Aura => false, // Aura recipients depend on their enchant ability.
        }
    }
}

fn enchant_matches(
    defs: &Definitions,
    s: &Snapshot,
    source: ObjectId,
    controller: Player,
    target: ObjectId,
) -> bool {
    let Definition::Aura { enchant, .. } =
        s.state.faces(&s.state.objects[&source]).definition(defs)
    else {
        return false;
    };
    let target_type = match *enchant {
        Enchant::Permanent(t) | Enchant::PermanentYouControl(t) => t,
    };
    damageable::is_type(defs, &s.state, target, target_type)
        && (matches!(enchant, Enchant::Permanent(_))
            || s.state.objects[&target].controller == controller)
}

pub(super) fn spell_recipient(
    defs: &Definitions,
    s: &Snapshot,
    source: ObjectId,
    controller: Player,
    target: ObjectId,
) -> bool {
    s.state
        .objects
        .get(&source)
        .is_some_and(|o| matches!(o.zone, Zone::Hand | Zone::Exile | Zone::Stack))
        && enchant_matches(defs, s, source, controller, target)
}

fn legal(
    defs: &Definitions,
    s: &Snapshot,
    source: ObjectId,
    target: ObjectId,
    kind: Kind,
    current: Option<&layers::Characteristics>,
) -> bool {
    let object = &s.state.objects[&source];
    source != target
        && current.is_none_or(|value| {
            !value.types.contains(&CardType::Creature)
                || (kind == Kind::Fortification && value.types.contains(&CardType::Land))
        })
        && match kind {
            Kind::Aura => {
                current.is_none_or(|v| v.abilities.contains("printed"))
                    && enchant_matches(defs, s, source, object.controller, target)
            }
            _ => kind.recipient(defs, s, target),
        }
        && targeting::protections(
            defs,
            s,
            Target::Object(target),
            &targeting::SourceQualities::object(defs, &s.state, source),
        )
        .next()
        .is_none()
}

pub(super) fn can_attach(
    defs: &Definitions,
    s: &Snapshot,
    source: ObjectId,
    target: ObjectId,
    kind: Kind,
) -> bool {
    s.state.objects.get(&source).is_some_and(|o| {
        if o.zone != Zone::Battlefield {
            return false;
        }
        let current = continuous::current(defs, &s.state, source);
        let actual = current.as_ref().map_or_else(
            || Kind::printed(s.state.faces(o).definition(defs)),
            Kind::current,
        );
        actual == Some(kind) && legal(defs, s, source, target, kind, current.as_ref())
    })
}

pub(super) fn attach(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
    target: ObjectId,
    kind: Kind,
) -> bool {
    if !can_attach(defs, s, source, target, kind) {
        return false;
    }
    if s.state.objects[&source].attached_to != Some(target) {
        continuous::attachment_timestamp(s, source);
        s.state.objects.get_mut(&source).unwrap().attached_to = Some(target);
    }
    true
}

pub(super) fn state_based_changes(
    defs: &Definitions,
    s: &Snapshot,
    dying: &mut BTreeSet<ObjectId>,
) -> Vec<ObjectId> {
    let values = continuous::active(defs, &s.state).then(|| {
        continuous::evaluate_state(defs, &s.state).expect("validated persisted continuous effects")
    });
    let mut detach = vec![];
    for o in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield)
    {
        let current = values.as_ref().and_then(|values| values.get(&o.id));
        let kind = current.map_or_else(
            || Kind::printed(s.state.faces(o).definition(defs)),
            Kind::current,
        );
        if o.attached_to
            .zip(kind)
            .is_some_and(|(target, kind)| legal(defs, s, o.id, target, kind, current))
        {
            continue;
        }
        if kind == Some(Kind::Aura) {
            dying.insert(o.id);
        } else if o.attached_to.is_some() {
            detach.push(o.id);
        }
    }
    detach
}
