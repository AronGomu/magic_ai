//! Plan replacements on a single pre-entry battlefield. The controller of the
//! pending entry makes choices even if an earlier replacement changed that seat.
use super::*;

pub(super) struct Entry {
    pub source: Option<ObjectId>,
    pub face: String,
    pub copy: Option<String>,
    pub owner: Player,
    pub controller: Player,
    pub tapped: bool,
    pub exiled: bool,
    pub counters: u16,
    done: bool,
    applied: BTreeSet<(ReplacementId, Option<String>)>,
}

impl Entry {
    pub fn new(source: Option<ObjectId>, face: String, owner: Player, controller: Player) -> Self {
        Self {
            source,
            face,
            copy: None,
            owner,
            controller,
            tapped: false,
            exiled: false,
            counters: 0,
            done: false,
            applied: BTreeSet::new(),
        }
    }

    pub fn card(&self) -> &str {
        self.copy.as_deref().unwrap_or(&self.face)
    }

    fn effect_key(&self, id: ReplacementId) -> (ReplacementId, Option<String>) {
        // An ability on a new effective definition can reuse the old slot.
        // The original ability still cannot apply again if it is gained back.
        let definition =
            (id.source == self.source.unwrap_or(ObjectId(0))).then(|| self.card().into());
        (id, definition)
    }
}

enum Change {
    Controller(Player),
    Copy(Vec<ObjectId>),
    BackFace(String),
    Tapped,
    Exile,
    Devour(DevourPrompt),
}

impl Change {
    fn priority(&self) -> u8 {
        match self {
            Self::Controller(_) => 0,
            Self::Copy(_) => 1,
            Self::BackFace(_) => 2,
            Self::Tapped | Self::Exile | Self::Devour(_) => 3,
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
) -> Result<Vec<ObjectId>, Error> {
    let mut sacrifices = vec![];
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
        let mut choices = options(defs, s, entry, &external, &sacrifices)?;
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
            Change::Copy(entry_copy) => {
                let event = ReplacementEvent::EntryCopy {
                    entry_copy,
                    entry_object: entry.source,
                    entry_index: index,
                };
                if let Some(template) =
                    zones::choose_entry_copy(s, entry.controller, event, option)?
                {
                    entry.copy = Some(s.state.objects[&template].card.clone());
                }
            }
            Change::BackFace(face) => entry.face = face,
            Change::Tapped => entry.tapped = true,
            Change::Exile => {
                entry.exiled = true;
                entry.done = true;
            }
            Change::Devour(prompt) => {
                let count = devour::choose(s, prompt, &mut sacrifices)?;
                entry.counters = entry.counters.checked_add(count).ok_or(Error::Capacity)?;
            }
        }
    }
    Ok(sacrifices)
}

fn copy_templates(defs: &Definitions, s: &Snapshot, template_type: CardType) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && matches!(
                    defs[&o.card],
                    Definition::Creature { .. }
                        | Definition::CreatureFixture { .. }
                        | Definition::TokenCreature { .. }
                        | Definition::Artifact { .. }
                        | Definition::Enchantment { .. }
                        | Definition::Equipment { .. }
                )
                && !defs[&o.card].chooses_card_name()
                && continuous::types(defs, &s.state, o.id).contains(&template_type)
        })
        .map(|o| o.id)
        .collect()
}

fn options(
    defs: &Definitions,
    s: &Snapshot,
    entry: &Entry,
    external: &[External],
    sacrifices: &[ObjectId],
) -> Result<Vec<(ReplacementOption, Change)>, Error> {
    let card = entry.card();
    let definition = &defs[card];
    let intrinsically_tapped = matches!(
        definition,
        Definition::TriggeredLand {
            enters_tapped: true,
            ..
        }
    );
    let intrinsic_abilities = definition.static_abilities().into_iter().flatten();
    if external.is_empty()
        && !intrinsically_tapped
        && !intrinsic_abilities.clone().any(|rule| {
            matches!(
                rule,
                StaticAbility::Devour { .. } | StaticAbility::MayEnterAsCopy { .. }
            )
        })
    {
        return Ok(vec![]);
    }
    let object = entry.source.map(|id| &s.state.objects[&id]);
    let (types, printed) =
        continuous::entering(defs, s, entry.source, card, entry.owner, entry.controller)?;
    let creature = types.contains(&CardType::Creature);
    let mut choices = vec![];
    for &External {
        ref source_card,
        controller: source_controller,
        id,
        rule,
    } in external
    {
        if entry.applied.contains(&entry.effect_key(id)) {
            continue;
        }
        let (description, change) = match rule {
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
                    Change::Copy(candidates),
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
    if !printed {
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
    if intrinsically_tapped {
        let id = intrinsic(0);
        if !entry.applied.contains(&entry.effect_key(id)) {
            choices.push((
                zones::option(id, source_card, "Enter tapped"),
                Change::Tapped,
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
                    Change::Copy(candidates),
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
            _ => continue,
        };
        choices.push((zones::option(id, source_card, description), change));
    }
    Ok(choices)
}
