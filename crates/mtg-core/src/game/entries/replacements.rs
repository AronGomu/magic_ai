//! Plan replacements on a single pre-entry battlefield. The controller of the
//! pending entry makes choices even if an earlier replacement changed that seat.
use super::*;

pub(in crate::game) struct Entry {
    pub source: Option<ObjectId>,
    pub face: String,
    copy: Option<permanent_copy::CopiedPermanent>,
    pub owner: Player,
    pub controller: Player,
    pub attached_to: Option<ObjectId>,
    pub tapped: bool,
    pub attack_destination: Option<Target>,
    pub exiled: bool,
    pub counters: BTreeMap<crate::CounterKind, u16>,
    chosen_creature_type: Option<String>,
    done: bool,
    applied: BTreeSet<(ReplacementId, Option<String>)>,
}

impl Entry {
    pub fn from_object(object: &crate::Object) -> Self {
        Self::new(
            Some(object.id),
            object.card.clone(),
            object.owner,
            object.controller,
        )
    }

    pub fn new(source: Option<ObjectId>, face: String, owner: Player, controller: Player) -> Self {
        Self {
            source,
            face,
            copy: None,
            owner,
            controller,
            attached_to: None,
            tapped: false,
            attack_destination: None,
            exiled: false,
            counters: BTreeMap::new(),
            chosen_creature_type: None,
            done: false,
            applied: BTreeSet::new(),
        }
    }

    pub fn card(&self) -> &str {
        self.copy.as_ref().map_or(&self.face, |copy| &copy.name)
    }

    pub fn is_copy(&self) -> bool {
        self.copy.is_some()
    }

    /// Project or commit the same face, copy and controller on a fresh object.
    pub fn apply(&self, state: &mut State, id: ObjectId) {
        if state.objects[&id].card != self.face {
            state.set_back_face(id, &self.face);
        }
        let object = state.objects.get_mut(&id).unwrap();
        if let Some(copy) = &self.copy {
            copy.apply(object);
        }
        object.controller = self.controller;
        object.token = self.source.is_none();
        object.attached_to = self.attached_to;
        object
            .chosen_creature_type
            .clone_from(&self.chosen_creature_type);
    }

    fn effect_key(&self, id: ReplacementId) -> (ReplacementId, Option<String>) {
        // An ability on a new effective definition can reuse the old slot.
        // The original ability still cannot apply again if it is gained back.
        let definition =
            (id.source == self.source.unwrap_or(ObjectId(0))).then(|| self.card().into());
        (id, definition)
    }

    fn add_counters(&mut self, kind: crate::CounterKind, count: u16) -> Result<(), Error> {
        if count != 0 {
            let total = self.counters.entry(kind).or_default();
            *total = total.checked_add(count).ok_or(Error::Capacity)?;
        }
        Ok(())
    }
}

enum Change {
    Controller(Player),
    Copy {
        candidates: Vec<ObjectId>,
        maximum_mana_value: Option<u32>,
        additions: PermanentCopyAdditions,
    },
    BackFace(String),
    Tapped,
    PayLifeOrTap(u16),
    Exile,
    ChooseCreatureType,
    Devour(DevourPrompt),
    Counters {
        kind: crate::CounterKind,
        count: u16,
    },
}

impl Change {
    fn priority(&self) -> u8 {
        match self {
            Self::Controller(_) => 0,
            Self::Copy { .. } => 1,
            Self::BackFace(_) => 2,
            Self::Tapped
            | Self::PayLifeOrTap(_)
            | Self::Exile
            | Self::ChooseCreatureType
            | Self::Devour(_)
            | Self::Counters { .. } => 3,
        }
    }
}

struct External {
    source_card: String,
    controller: Player,
    id: ReplacementId,
    rule: StaticAbility,
}

pub(super) fn plan(
    defs: &Definitions,
    s: &mut Snapshot,
    entries: &mut [Entry],
    modification: Option<&EntryModification>,
) -> Result<Vec<ObjectId>, Error> {
    let mut sacrifices = vec![];
    let mut life_payments = [0u32; 2];
    let external: Vec<_> = zones::static_replacements(defs, s)
        .filter(|(_, _, rule)| {
            matches!(
                rule,
                StaticAbility::ControlOpponentCreatureEntry
                    | StaticAbility::MayCopyPermanentEntry { .. }
                    | StaticAbility::PermanentsEnterBackFaceUp { .. }
                    | StaticAbility::PermanentsEnterTapped { .. }
                    | StaticAbility::ExileUncastCreatureEntry
            )
        })
        .map(|(source, id, rule)| External {
            source_card: source.card.clone(),
            controller: source.controller,
            id,
            rule,
        })
        .collect();
    while let Some((index, entry)) = entries
        .iter_mut()
        .enumerate()
        .filter(|(_, entry)| !entry.done)
        .min_by_key(|(_, entry)| entry.controller != s.active)
    {
        let mut choices = options(defs, s, entry, &external, &sacrifices, modification)?;
        // CR 616.1b–f. Rebuild the priority tiers after each decision.
        if let Some(first) = choices.iter().map(|(_, change)| change.priority()).min() {
            choices.retain(|(_, change)| change.priority() == first);
        }
        let event = match entry.source {
            Some(object) => ReplacementEvent::Zone {
                object,
                from: s.state.objects[&object].zone,
                destination: Zone::Battlefield,
            },
            None => ReplacementEvent::TokenEntry {
                token_entry: entry.face.clone(),
                token_index: index,
            },
        };
        let Some(chosen) = zones::choose(
            s,
            entry.controller,
            event,
            choices.iter().map(|(option, _)| option.clone()).collect(),
        )?
        else {
            entry.done = true;
            continue;
        };
        entry.applied.insert(entry.effect_key(chosen));
        let (option, change) = choices
            .into_iter()
            .find(|(option, _)| option.id == chosen)
            .unwrap();
        match change {
            Change::Controller(controller) => entry.controller = controller,
            Change::Copy {
                candidates,
                maximum_mana_value,
                additions,
            } => {
                let event = ReplacementEvent::EntryCopy {
                    entry_copy: candidates,
                    entry_object: entry.source,
                    entry_index: index,
                    maximum_mana_value,
                };
                if let Some(template) =
                    zones::choose_entry_copy(s, entry.controller, event, option)?
                {
                    entry.copy = Some(
                        permanent_copy::CopiedPermanent::capture(
                            &s.state,
                            template,
                            PermanentCopyEffect::Entry(chosen),
                        )
                        .with_additions(defs, additions),
                    );
                }
            }
            Change::BackFace(face) => entry.face = face,
            Change::Tapped => entry.tapped = true,
            Change::PayLifeOrTap(amount) => {
                let payment = &mut life_payments[entry.controller.index()];
                let total = payment
                    .checked_add(u32::from(amount))
                    .ok_or(Error::Capacity)?;
                let event = ReplacementEvent::EntryLife {
                    entry_life: amount,
                    entry_index: index,
                };
                if life::can_pay(defs, s, entry.controller, total)
                    && zones::confirm(s, entry.controller, event, option)?
                {
                    *payment = total;
                } else {
                    entry.tapped = true;
                }
            }
            Change::Exile => {
                entry.exiled = true;
                entry.done = true;
            }
            Change::ChooseCreatureType => {
                entry.chosen_creature_type = Some(zones::choose_creature_type(
                    s,
                    entry.controller,
                    index,
                    option,
                )?);
            }
            Change::Devour(prompt) => {
                let count = devour::choose(s, prompt, &mut sacrifices)?;
                entry.add_counters(crate::CounterKind::PlusOnePlusOne, count)?;
            }
            Change::Counters { kind, count } => entry.add_counters(kind, count)?,
        }
    }
    for player in [Player::One, Player::Two] {
        life::pay(defs, s, player, life_payments[player.index()])?;
    }
    Ok(sacrifices)
}

fn copy_templates(defs: &Definitions, s: &Snapshot, template_type: CardType) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| permanent_copy::template(defs, s, o.id, Some(template_type)))
        .map(|o| o.id)
        .collect()
}

fn options(
    defs: &Definitions,
    s: &Snapshot,
    entry: &Entry,
    external: &[External],
    sacrifices: &[ObjectId],
    modification: Option<&EntryModification>,
) -> Result<Vec<(ReplacementOption, Change)>, Error> {
    let card = entry.card();
    let definition = &defs[card];
    let life_for_untapped = match *definition {
        Definition::ModalLandFace {
            life_for_untapped, ..
        } => Some(life_for_untapped),
        Definition::TypedLand {
            life_for_untapped, ..
        } => life_for_untapped,
        _ => None,
    };
    let (intrinsically_tapped, land_requirement) = match definition {
        Definition::TappedManaLand { .. } => (true, None),
        Definition::TriggeredLand {
            enters_tapped,
            enters_tapped_unless,
            ..
        } => (
            *enters_tapped,
            enters_tapped_unless
                .as_ref()
                .map(|count| (&count.types, usize::from(count.minimum))),
        ),
        Definition::UtilityLand {
            untapped_with: Some(types),
            ..
        } => (false, Some((types, 1))),
        _ => (false, None),
    };
    let intrinsic_abilities = definition.static_abilities().into_iter().flatten();
    if external.is_empty()
        && !intrinsically_tapped
        && land_requirement.is_none()
        && life_for_untapped.is_none()
        && !intrinsic_abilities.clone().any(|rule| {
            matches!(
                rule,
                StaticAbility::Devour { .. }
                    | StaticAbility::MayEnterAsCopy { .. }
                    | StaticAbility::MayEnterAsCopyWithinManaSpent { .. }
                    | StaticAbility::EnterWithCountersForDelvedSpells
                    | StaticAbility::EnterWithCounters { .. }
                    | StaticAbility::ChooseCreatureTypeOnEntry
                    | StaticAbility::Sunburst
                    | StaticAbility::EnterWithCountersEqualToX(_)
            )
        })
    {
        return Ok(vec![]);
    }
    let object = entry.source.map(|id| &s.state.objects[&id]);
    let projection = continuous::entering(defs, s, entry, modification)?;
    let types = &projection.types;
    let creature = types.contains(&CardType::Creature);
    let mut choices = vec![];
    for &External {
        ref source_card,
        controller: source_controller,
        id,
        ref rule,
    } in external
    {
        if entry.applied.contains(&entry.effect_key(id)) {
            continue;
        }
        let (description, change) = match *rule {
            StaticAbility::ControlOpponentCreatureEntry
                if creature && entry.controller != source_controller =>
            {
                (
                    format!("Enter under {source_controller:?}'s control"),
                    Change::Controller(source_controller),
                )
            }
            StaticAbility::MayCopyPermanentEntry {
                entrant_type,
                template_type,
                controller,
            } if types.contains(&entrant_type)
                && controller.matches(entry.controller, source_controller) =>
            {
                let candidates = copy_templates(defs, s, template_type);
                if candidates.is_empty() {
                    continue;
                }
                (
                    format!("May copy a {template_type:?}"),
                    Change::Copy {
                        candidates,
                        maximum_mana_value: None,
                        additions: Default::default(),
                    },
                )
            }
            StaticAbility::PermanentsEnterBackFaceUp { controller }
                if entry.source.is_some()
                    && controller.matches(entry.controller, source_controller) =>
            {
                let Definition::Siege { back_face, .. } = &defs[&entry.face] else {
                    continue;
                };
                (
                    "Enter back face up".into(),
                    Change::BackFace(back_face.clone()),
                )
            }
            StaticAbility::PermanentsEnterTapped {
                card_type,
                controller,
            } if card_type.is_none_or(|kind| types.contains(&kind))
                && controller.matches(entry.controller, source_controller) =>
            {
                ("Enter tapped".into(), Change::Tapped)
            }
            StaticAbility::ExileUncastCreatureEntry
                if creature && object.is_some_and(|o| !o.token && o.zone != Zone::Stack) =>
            {
                ("Exile instead of entering".into(), Change::Exile)
            }
            _ => continue,
        };
        choices.push((zones::option(id, source_card, description), change));
    }
    if !projection.printed_abilities {
        return Ok(choices);
    }
    let source_card = if object.is_some_and(|o| {
        o.zone == Zone::Library || (o.zone == Zone::Hand && o.owner != entry.controller)
    }) {
        "Entering card"
    } else {
        card
    };
    // Token entries have no rules object yet. ID zero is reserved and the
    // surrounding TokenEntry event binds these options to the pending token.
    let intrinsic = |ability| ReplacementId {
        source: entry.source.unwrap_or(ObjectId(0)),
        ability,
        temporary: false,
    };
    // Only other lands on the pre-entry battlefield count. Entries being
    // planned as part of the same batch are still outside it (CR 614.12).
    if intrinsically_tapped
        || land_requirement.is_some_and(|(types, minimum)| {
            s.state
                .objects
                .values()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == projection.controller
                        && !sacrifices.contains(&object.id)
                        && lands::matches_current(defs, &s.state, object.id, types)
                })
                .take(minimum)
                .count()
                < minimum
        })
    {
        let id = intrinsic(0);
        if !entry.applied.contains(&entry.effect_key(id)) {
            choices.push((
                zones::option(id, source_card, "Enter tapped"),
                Change::Tapped,
            ));
        }
    }
    if let Some(amount) = life_for_untapped {
        let id = intrinsic(0);
        if !entry.applied.contains(&entry.effect_key(id)) {
            choices.push((
                zones::option(
                    id,
                    source_card,
                    format!("Enter tapped unless you pay {amount} life"),
                ),
                Change::PayLifeOrTap(amount),
            ));
        }
    }
    for (index, ability) in intrinsic_abilities.enumerate() {
        let id = intrinsic(index);
        if entry.applied.contains(&entry.effect_key(id)) {
            continue;
        }
        let (description, change) = match *ability {
            StaticAbility::MayEnterAsCopy { template_type } => {
                let candidates = copy_templates(defs, s, template_type);
                if candidates.is_empty() {
                    continue;
                }
                (
                    format!("May copy a {template_type:?}"),
                    Change::Copy {
                        candidates,
                        maximum_mana_value: None,
                        additions: Default::default(),
                    },
                )
            }
            StaticAbility::MayEnterAsCopyWithinManaSpent {
                template_type,
                ref additions,
            } => {
                // CR 400.7d. Look up payment on the spell becoming this permanent.
                // A token or a card put directly onto the battlefield has no payment.
                let maximum = entry
                    .source
                    .and_then(|id| s.stack.iter().find(|spell| spell.object == id))
                    .and_then(|spell| match spell.kind {
                        SpellKind::VariableCreature { mana_spent, .. } => Some(mana_spent),
                        _ => None,
                    })
                    .unwrap_or(0);
                let candidates: Vec<_> = s
                    .state
                    .objects
                    .values()
                    .filter(|object| {
                        object.zone == Zone::Battlefield
                            && !sacrifices.contains(&object.id)
                            && s.mana_value(defs, object) <= maximum
                            && continuous::types(defs, &s.state, object.id).contains(&template_type)
                            && !s.state.faces(object).definition(defs).chooses_card_name()
                    })
                    .map(|object| object.id)
                    .collect();
                if candidates.is_empty() {
                    continue;
                }
                (
                    format!("May copy a {template_type:?} with mana value {maximum} or less"),
                    Change::Copy {
                        candidates,
                        maximum_mana_value: Some(maximum),
                        additions: additions.clone(),
                    },
                )
            }
            StaticAbility::Devour { multiplier } => {
                let candidates = devour::candidates(defs, s, entry.controller, sacrifices);
                if candidates.is_empty() {
                    continue;
                }
                (
                    format!("Devour {multiplier}"),
                    Change::Devour(DevourPrompt {
                        actor: entry.controller,
                        source: entry.source,
                        card: source_card.into(),
                        multiplier,
                        candidates,
                    }),
                )
            }
            StaticAbility::ChooseCreatureTypeOnEntry => {
                ("Choose a creature type".into(), Change::ChooseCreatureType)
            }
            StaticAbility::EnterWithCountersForDelvedSpells => {
                let count = entry
                    .source
                    .map_or(0, |spell| delve::entry_counters(defs, s, spell));
                if count == 0 {
                    continue;
                }
                (
                    format!("Enter with {count} +1/+1 counters"),
                    Change::Counters {
                        kind: crate::CounterKind::PlusOnePlusOne,
                        count,
                    },
                )
            }
            StaticAbility::EnterWithCounters { kind, count } if count > 0 => (
                format!("Enter with {count} {} counters", kind.label()),
                Change::Counters { kind, count },
            ),
            StaticAbility::EnterWithCountersEqualToX(kind) => {
                let Some(resolution) = s
                    .resolving
                    .as_ref()
                    .filter(|r| Some(r.spell.object) == entry.source)
                else {
                    continue;
                };
                let SpellKind::VariableArtifact { x, .. } = resolution.spell.kind else {
                    continue;
                };
                if x == 0 {
                    continue;
                }
                (
                    format!("Enter with {x} {} counters", kind.label()),
                    Change::Counters { kind, count: x },
                )
            }
            StaticAbility::Sunburst => {
                // CR 702.44: read the cost of the resolving spell and ignore
                // type-changing effects when selecting the kind of counter.
                let Some(SpellKind::VariableArtifact { colors_spent, .. }) = s
                    .resolving
                    .as_ref()
                    .map(|resolution| &resolution.spell)
                    .filter(|spell| Some(spell.object) == entry.source)
                    .map(|spell| &spell.kind)
                else {
                    continue;
                };
                if colors_spent.is_empty() {
                    continue;
                }
                let count = colors_spent.len() as u16;
                let (kind, label) = if definition.card_types().contains(&CardType::Creature) {
                    (crate::CounterKind::PlusOnePlusOne, "+1/+1")
                } else {
                    (crate::CounterKind::Charge, "charge")
                };
                (
                    format!("Enter with {count} {label} counters"),
                    Change::Counters { kind, count },
                )
            }
            _ => continue,
        };
        choices.push((zones::option(id, source_card, description), change));
    }
    Ok(choices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copied_values_override_a_physical_back_face_until_departure() {
        let permanent = |generic| Definition::Enchantment {
            cost: ManaCost {
                generic,
                ..Default::default()
            },
            static_abilities: Default::default(),
            cast_triggers: vec![],
            enter_triggers: vec![],
        };
        let defs = Definitions::from([
            (
                "Highwater Lock".into(),
                Definition::Siege {
                    cost: ManaCost {
                        generic: 5,
                        ..Default::default()
                    },
                    defense: 3,
                    back_face: "Highwater Revetment".into(),
                    enter_triggers: vec![],
                },
            ),
            ("Highwater Revetment".into(), permanent(7)),
            ("Tidal Brace".into(), permanent(2)),
        ]);

        for (template, expected) in [
            (None, 5),
            (Some(("Highwater Revetment", true)), 0),
            (Some(("Tidal Brace", false)), 2),
        ] {
            let mut state = State::default();
            let id = state
                .insert("Highwater Lock".into(), Player::One, Zone::Battlefield)
                .unwrap();
            let mut entry = Entry::new(
                Some(id),
                "Highwater Revetment".into(),
                Player::One,
                Player::Two,
            );
            entry.copy = template.map(|(name, back)| {
                let original = if back { "Highwater Lock" } else { name };
                let template = state
                    .insert(original.into(), Player::One, Zone::Battlefield)
                    .unwrap();
                if back {
                    state.set_back_face(template, name);
                }
                permanent_copy::CopiedPermanent::capture(
                    &state,
                    template,
                    PermanentCopyEffect::Entry(ReplacementId {
                        source: id,
                        ability: 0,
                        temporary: false,
                    }),
                )
            });
            entry.apply(&mut state, id);
            let faces = state.object_faces(id).unwrap();
            assert_eq!(faces.original, "Highwater Lock");
            assert_eq!(faces.underlying, "Highwater Revetment");
            assert!(faces.is_back_face_up());
            assert_eq!(faces.mana_value(&defs), expected);

            let fresh = state.move_object(id, Zone::Exile).unwrap();
            let reset = state.object_faces(fresh).unwrap();
            assert!(!reset.copying && !reset.copies_back_face && !reset.is_back_face_up());
            assert_eq!(reset.effective, "Highwater Lock");
            assert_eq!(reset.mana_value(&defs), 5);
            assert_eq!(state.objects[&fresh].controller, Player::One);
        }
    }
}
