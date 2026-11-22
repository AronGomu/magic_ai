//! Death triggers look back at the whole pre-event battlefield (CR 603.10a).
//! Replaced destinations are already decided; token cleanup happens later.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeathSubject {
    This,
    Another,
    Any,
    /// This permanent goes to a graveyard, regardless of its last known type.
    ThisPermanent,
}

/// One trigger per matching battlefield-to-graveyard move. The creature-death
/// subjects require the moved object to have been a creature on the battlefield.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeathWatcher {
    pub subject: DeathSubject,
    pub controller: EntryController,
    pub nontoken: bool,
    /// All listed subtypes must match the dying creature's pre-event state.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub subtypes: BTreeSet<String>,
    pub ability: EntryTrigger,
}

pub(super) struct Detected {
    source: ObjectId,
    card: String,
    controller: Player,
    ability: EntryTrigger,
}
impl Detected {
    pub(super) fn queue(self, s: &mut Snapshot) -> Result<(), Error> {
        match self.ability {
            EntryTrigger::Instructions(instructions) => {
                triggers::queue(s, self.source, self.card, self.controller, instructions)
            }
            EntryTrigger::Targeted(effect) => {
                triggers::queue_targeted(s, self.source, self.card, self.controller, effect)
            }
        }
    }
}

pub(super) fn collect(
    defs: &Definitions,
    s: &Snapshot,
    ids: &[ObjectId],
    destinations: &[Zone],
) -> Vec<Detected> {
    let departures: Vec<_> = ids
        .iter()
        .zip(destinations)
        .filter_map(|(id, zone)| {
            let object = &s.state.objects[id];
            if *zone != Zone::Graveyard || object.zone != Zone::Battlefield {
                return None;
            }
            Some((object, creature_stats(defs, &s.state, *id).is_some()))
        })
        .collect();
    let mut result = vec![];
    if departures.is_empty() {
        return result;
    }
    for source in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield)
    {
        let watchers = defs.death_watchers(&source.card);
        if watchers.is_empty() || !continuous::printed_abilities(defs, &s.state, source.id) {
            continue;
        }
        for watcher in watchers {
            for &(object, is_creature) in &departures {
                let matches_subject = match watcher.subject {
                    DeathSubject::This => is_creature && object.id == source.id,
                    DeathSubject::Another => is_creature && object.id != source.id,
                    DeathSubject::Any => is_creature,
                    DeathSubject::ThisPermanent => object.id == source.id,
                };
                let matches_controller = match watcher.controller {
                    EntryController::Any => true,
                    EntryController::You => object.controller == source.controller,
                    EntryController::Opponent => object.controller != source.controller,
                };
                if matches_subject
                    && matches_controller
                    && !(watcher.nontoken && object.token)
                    && (watcher.subtypes.is_empty()
                        || characteristics::creature_subtypes(defs, &s.state, object.id)
                            .is_some_and(|subtypes| watcher.subtypes.is_subset(&subtypes)))
                {
                    result.push(Detected {
                        source: source.id,
                        card: source.card.clone(),
                        controller: source.controller,
                        ability: watcher.ability.clone(),
                    });
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests;
