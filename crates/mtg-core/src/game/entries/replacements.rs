//! Plan replacements on a single pre-entry battlefield. The controller of the
//! pending entry makes choices even if an earlier replacement changed that seat.
use super::*;

pub(super) struct Entry {
    pub source: Option<ObjectId>,
    pub card: String,
    pub owner: Player,
    pub controller: Player,
    pub tapped: bool,
    pub exiled: bool,
    pub counters: u16,
    done: bool,
    applied: BTreeSet<ReplacementId>,
}

impl Entry {
    pub fn new(source: Option<ObjectId>, card: String, owner: Player, controller: Player) -> Self {
        Self {
            source,
            card,
            owner,
            controller,
            tapped: false,
            exiled: false,
            counters: 0,
            done: false,
            applied: BTreeSet::new(),
        }
    }
}

enum Change {
    Controller(Player),
    Tapped,
    Exile,
    Devour(DevourPrompt),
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
        // CR 616.1b precedes ordinary replacements (616.1e). Copy, back-face
        // and effect-specific self-replacement producers are outside this model.
        if choices
            .iter()
            .any(|(_, change)| matches!(change, Change::Controller(_)))
        {
            choices.retain(|(_, change)| matches!(change, Change::Controller(_)));
        }
        let event = match entry.source {
            Some(object) => ReplacementEvent::Zone {
                object,
                from: s.state.objects[&object].zone,
                destination: Zone::Battlefield,
            },
            None => ReplacementEvent::TokenEntry {
                token_entry: entry.card.clone(),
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
        entry.applied.insert(chosen);
        let (_, change) = choices
            .into_iter()
            .find(|(option, _)| option.id == chosen)
            .unwrap();
        match change {
            Change::Controller(controller) => entry.controller = controller,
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

fn options(
    defs: &Definitions,
    s: &Snapshot,
    entry: &Entry,
    external: &[External],
    sacrifices: &[ObjectId],
) -> Result<Vec<(ReplacementOption, Change)>, Error> {
    let definition = &defs[&entry.card];
    let intrinsically_tapped = matches!(
        definition,
        Definition::TriggeredLand {
            enters_tapped: true,
            ..
        }
    );
    if external.is_empty() && !intrinsically_tapped && !devour::has(definition) {
        return Ok(vec![]);
    }
    let object = entry.source.map(|id| &s.state.objects[&id]);
    let (types, printed) = continuous::entering(
        defs,
        s,
        entry.source,
        &entry.card,
        entry.owner,
        entry.controller,
    )?;
    let creature = types.contains(&CardType::Creature);
    let mut choices = vec![];
    for &External {
        ref source_card,
        controller: source_controller,
        id,
        rule,
    } in external
    {
        if entry.applied.contains(&id) {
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
    // Token entries have no rules object yet. ID zero is reserved and the
    // surrounding TokenEntry event binds these options to the pending token.
    let intrinsic = |ability| ReplacementId {
        source: entry.source.unwrap_or(ObjectId(0)),
        ability,
        temporary: false,
    };
    if intrinsically_tapped {
        let id = intrinsic(0);
        if !entry.applied.contains(&id) {
            choices.push((
                zones::option(id, &entry.card, "Enter tapped"),
                Change::Tapped,
            ));
        }
    }
    for (index, ability) in definition
        .static_abilities()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let StaticAbility::Devour { multiplier } = *ability else {
            continue;
        };
        let id = intrinsic(index);
        if entry.applied.contains(&id) {
            continue;
        }
        let candidates = devour::candidates(defs, s, entry.controller, sacrifices);
        if !candidates.is_empty() {
            choices.push((
                zones::option(id, &entry.card, format!("Devour {multiplier}")),
                Change::Devour(DevourPrompt {
                    actor: entry.controller,
                    source: entry.source,
                    card: entry.card.clone(),
                    multiplier,
                    candidates,
                }),
            ));
        }
    }
    Ok(choices)
}
