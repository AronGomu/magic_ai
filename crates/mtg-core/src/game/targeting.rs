//! Source-aware targeting, protection, and target-event triggers.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetingRestriction {
    Shroud,
    Hexproof,
    /// Any overlapping source color qualifies; an empty set restricts no colors.
    HexproofFromColors(BTreeSet<Color>),
    ProtectionFromColors(BTreeSet<Color>),
    ProtectionFromCardTypes(BTreeSet<CardType>),
    /// Trigger when targeted by an opponent. The payment is generic mana.
    Ward {
        amount: u16,
    },
    WardWithCost(WardCost),
    HexproofFromAbilities,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WardCost {
    /// Fixed mana in W/U/B/R/G/C order, plus any generic mana.
    Mana {
        required: [u16; 6],
        generic: u16,
    },
    Life(u16),
}
impl TargetingRestriction {
    fn ward_cost(&self) -> Option<WardCost> {
        match self {
            Self::Ward { amount } => Some(WardCost::Mana {
                required: [0; 6],
                generic: *amount,
            }),
            Self::WardWithCost(cost) => Some(*cost),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetingGrant {
    pub target: Target,
    pub restriction: TargetingRestriction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(super) struct SourceQualities {
    pub(super) colors: BTreeSet<Color>,
    types: BTreeSet<CardType>,
}
impl SourceQualities {
    pub(super) fn card(defs: &Definitions, card: &str) -> Self {
        Self {
            colors: defs.colors(card),
            types: defs[card].card_types(),
        }
    }

    pub(super) fn object(defs: &Definitions, state: &State, id: ObjectId) -> Self {
        if let Some(qualities) = continuous::with_current(defs, state, id, |current| Self {
            colors: current.colors.clone(),
            types: current.types.clone(),
        }) {
            return qualities;
        }
        let faces = state.faces(&state.objects[&id]);
        Self {
            colors: faces.colors(defs),
            types: faces.definition(defs).card_types(),
        }
    }
}

pub(super) struct Source {
    pub(super) controller: Player,
    pub(super) object: Option<ObjectId>,
    qualities: SourceQualities,
    is_ability: bool,
}
impl Source {
    pub(super) fn spell_object(&self) -> Option<ObjectId> {
        self.object.filter(|_| !self.is_ability)
    }

    pub(super) fn card(defs: &Definitions, controller: Player, card: &str) -> Self {
        Self {
            controller,
            object: None,
            qualities: SourceQualities::card(defs, card),
            is_ability: false,
        }
    }
    pub(super) fn spell(
        defs: &Definitions,
        s: &Snapshot,
        controller: Player,
        id: ObjectId,
    ) -> Self {
        Self {
            controller,
            object: Some(id),
            qualities: SourceQualities::object(defs, &s.state, id),
            is_ability: false,
        }
    }
    pub(super) fn alternate_spell(
        defs: &Definitions,
        s: &Snapshot,
        controller: Player,
        card: ObjectId,
        face: spell_costs::AlternateCharacteristics<'_>,
    ) -> Result<Self, Error> {
        let qualities = if continuous::active(defs, &s.state) {
            let (projected, spell) =
                spell_costs::project_stack(&s.state, controller, card, Some(face))?;
            SourceQualities::object(defs, &projected, spell)
        } else {
            SourceQualities::card(defs, face.name())
        };
        Ok(Self {
            controller,
            object: Some(card),
            qualities,
            is_ability: false,
        })
    }
    pub(super) fn ability(
        defs: &Definitions,
        s: &Snapshot,
        controller: Player,
        id: ObjectId,
    ) -> Self {
        Self {
            is_ability: true,
            ..Self::spell(defs, s, controller, id)
        }
    }
    pub(super) fn stack(defs: &Definitions, s: &Snapshot, spell: &Spell) -> Self {
        match &spell.kind {
            SpellKind::PendingTargetedTrigger {
                source,
                source_card,
                ..
            }
            | SpellKind::TargetedTrigger {
                source,
                source_card,
                ..
            }
            | SpellKind::TriggeredAbility {
                source,
                source_card,
                ..
            }
            | SpellKind::TargetedAbility {
                source,
                source_card,
                ..
            }
            | SpellKind::LinkedGraveyardExile {
                link: ExileLink { source, .. },
                source_card,
                ..
            }
            | SpellKind::Ability {
                source,
                source_card,
                ..
            } => {
                if s.state.objects.contains_key(source) {
                    Self::ability(defs, s, spell.controller, *source)
                } else if let Some(last_known) = s.departed_damage_sources.get(source) {
                    Self {
                        controller: spell.controller,
                        object: None,
                        qualities: last_known.qualities.clone(),
                        is_ability: true,
                    }
                } else if s.emblems.iter().any(|emblem| emblem.object == *source) {
                    Self {
                        controller: spell.controller,
                        object: None,
                        qualities: SourceQualities::default(),
                        is_ability: true,
                    }
                } else {
                    Self {
                        is_ability: true,
                        ..Self::card(defs, spell.controller, source_card)
                    }
                }
            }
            SpellKind::PlayerTrigger { .. } => Self {
                controller: spell.controller,
                object: None,
                qualities: SourceQualities::default(),
                is_ability: true,
            },
            _ => Self::spell(defs, s, spell.controller, spell.object),
        }
    }
}
fn controller(s: &Snapshot, target: Target) -> Option<Player> {
    match target {
        Target::Player(p) => Some(p),
        Target::Object(id) => s
            .state
            .objects
            .get(&id)
            .filter(|o| o.zone == Zone::Battlefield)
            .map(|o| o.controller),
    }
}
pub(super) fn permits(defs: &Definitions, s: &Snapshot, source: &Source, target: Target) -> bool {
    let controller = match target {
        Target::Player(player) => player,
        Target::Object(id) => match s.state.objects.get(&id) {
            Some(object) if object.zone == Zone::Battlefield => object.controller,
            Some(object) => return !prohibitions::blocks_target(defs, s, object),
            None => return true,
        },
    };
    if source.controller != controller
        && let Target::Object(id) = target
        && characteristics::has_keyword(defs, &s.state, id, Keyword::Hexproof)
    {
        return false;
    }
    let mut active = restrictions(defs, s, target, None);
    matching_protections(active.clone(), &source.qualities)
        .next()
        .is_none()
        && active.all(|restriction| match restriction {
            TargetingRestriction::Shroud => false,
            TargetingRestriction::Hexproof => source.controller == controller,
            TargetingRestriction::HexproofFromAbilities => {
                source.controller == controller || !source.is_ability
            }
            TargetingRestriction::HexproofFromColors(colors) => {
                source.controller == controller || colors.is_disjoint(&source.qualities.colors)
            }
            _ => true,
        })
}

fn restrictions<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    target: Target,
    printed_abilities: Option<bool>,
) -> impl Iterator<Item = &'a TargetingRestriction> + Clone {
    let current = controller(s, target).is_some();
    let printed = match target {
        Target::Object(id)
            if current
                && printed_abilities
                    .unwrap_or_else(|| continuous::printed_abilities(defs, &s.state, id)) =>
        {
            defs.targeting_restrictions(&s.state.objects[&id].card)
        }
        Target::Object(_) => &[],
        Target::Player(_) => &[],
    };
    printed.iter().chain(
        s.targeting_grants
            .iter()
            .filter(move |g| current && g.target == target)
            .map(|g| &g.restriction),
    )
}

pub(super) fn has_any_protection(defs: &Definitions, s: &Snapshot, target: Target) -> bool {
    restrictions(defs, s, target, None).any(|r| {
        matches!(
            r,
            TargetingRestriction::ProtectionFromColors(_)
                | TargetingRestriction::ProtectionFromCardTypes(_)
        )
    })
}

pub(super) fn protections<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    target: Target,
    source: &'a SourceQualities,
) -> impl Iterator<Item = ()> {
    matching_protections(restrictions(defs, s, target, None), source)
}

fn matching_protections<'a>(
    active: impl Iterator<Item = &'a TargetingRestriction> + Clone + 'a,
    source: &'a SourceQualities,
) -> impl Iterator<Item = ()> {
    // A repeated quality is redundant (CR 702.16m). Keep color effects first
    // so existing replacement choices retain their ordering.
    let color_restrictions = active.clone();
    source
        .colors
        .iter()
        .filter_map(move |color| {
            color_restrictions.clone()
                .any(|restriction| {
                    matches!(restriction, TargetingRestriction::ProtectionFromColors(from) if from.contains(color))
                })
                .then_some(())
        })
        .chain(source.types.iter().filter_map(move |card_type| {
            active.clone()
                .any(|restriction| {
                    matches!(restriction, TargetingRestriction::ProtectionFromCardTypes(from) if from.contains(card_type))
                })
                .then_some(())
        }))
}

pub(super) struct Ward {
    source: ObjectId,
    source_card: String,
    controller: Player,
    cost: WardCost,
}

/// Capture the abilities when targets are chosen, before costs alter the board.
pub(super) fn wards(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    targets: impl IntoIterator<Item = Target>,
) -> Vec<Ward> {
    let mut seen = BTreeSet::new();
    let mut sources = targets
        .into_iter()
        .filter_map(|target| {
            let Target::Object(source) = target else {
                return None;
            };
            (seen.insert(source) && controller(s, target) == Some(actor.opponent()))
                .then_some(source)
        })
        .peekable();
    let characteristics = (sources.peek().is_some() && continuous::active(defs, &s.state)).then(
        || {
            continuous::evaluate_state_arc(defs, &s.state)
                .expect("validated persisted continuous effects")
        },
    );
    let mut wards = Vec::new();
    for source in sources {
        let current = characteristics.as_ref().map(|values| &values[&source]);
        let printed = current.map(|value| value.abilities.contains("printed"));
        let granted = current
            .into_iter()
            .flat_map(|value| value.granted_wards.iter().copied());
        for cost in restrictions(defs, s, Target::Object(source), printed)
            .filter_map(TargetingRestriction::ward_cost)
            .chain(granted)
        {
            wards.push(Ward {
                source,
                source_card: s.state.objects[&source].card.clone(),
                controller: actor.opponent(),
                cost,
            });
        }
    }
    wards
}

pub(super) fn stack(s: &mut Snapshot, spell: Spell, wards: Vec<Ward>) -> Result<(), Error> {
    let target = spell.object;
    let payer = spell.controller;
    let is_trigger = spell.kind.is_triggered_ability();
    s.stack.push(spell);
    for ward in wards {
        let instruction = match ward.cost {
            WardCost::Mana { required, generic } if required == [0; 6] => Instruction::Ward {
                target,
                payer,
                amount: generic,
            },
            cost => Instruction::WardWithCost {
                target,
                payer,
                cost,
            },
        };
        let trigger = triggers::new_trigger(
            s,
            ward.source,
            ward.source_card,
            ward.controller,
            vec![instruction],
        )?;
        // Choosing a waiting trigger's targets starts a later APNAP batch.
        // A copy placed during resolution creates a regular waiting trigger.
        if is_trigger && s.resolving.is_none() {
            s.next_trigger_batch.push(trigger);
        } else {
            s.waiting_triggers.push(trigger);
        }
    }
    Ok(())
}
pub(super) fn grant(
    s: &mut Snapshot,
    actor: Player,
    restriction: TargetingRestriction,
    player: bool,
    permanents: bool,
) {
    let is_ward = restriction.ward_cost().is_some();
    let targets: Vec<_> = (player && !is_ward)
        .then_some(Target::Player(actor))
        .into_iter()
        .chain(
            s.state
                .objects
                .values()
                .filter(|o| permanents && o.zone == Zone::Battlefield && o.controller == actor)
                .map(|o| Target::Object(o.id)),
        )
        .collect();
    for target in targets {
        let grant = TargetingGrant {
            target,
            restriction: restriction.clone(),
        };
        if is_ward || !s.targeting_grants.contains(&grant) {
            s.targeting_grants.push(grant);
        }
    }
}
pub(super) fn visible(
    defs: &Definitions,
    s: &Snapshot,
    characteristics: &BTreeMap<ObjectId, layers::Characteristics>,
) -> Vec<TargetingGrant> {
    let mut result: Vec<_> = s
        .targeting_grants
        .iter()
        .filter(|g| controller(s, g.target).is_some())
        .cloned()
        .collect();
    for (id, value) in characteristics
        .iter()
        .filter(|(_, value)| value.zone == Zone::Battlefield)
    {
        let printed = if value.abilities.contains("printed") {
            defs.targeting_restrictions(&s.state.objects[id].card)
        } else {
            &[]
        };
        result.extend(
            printed
                .iter()
                .cloned()
                .chain(
                    value
                        .abilities
                        .contains("Hexproof")
                        .then_some(TargetingRestriction::Hexproof),
                )
                .chain(
                    value
                        .granted_wards
                        .iter()
                        .copied()
                        .map(TargetingRestriction::WardWithCost),
                )
                .map(|restriction| TargetingGrant {
                    target: Target::Object(*id),
                    restriction,
                }),
        );
    }
    result
}

#[cfg(test)]
#[path = "targeting_tests.rs"]
mod tests;
