//! Death triggers look back at the whole pre-event battlefield (CR 603.10a).
//! Replaced destinations are already decided; token cleanup happens later.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeathSubject {
    This,
    Another,
    Any,
}

/// One trigger per matching creature death. No intervening-if, optional,
/// "one or more", graveyard-active or delayed death watchers are implied.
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
    let dying: Vec<_> = ids
        .iter()
        .zip(destinations)
        .filter_map(|(id, zone)| {
            let object = &s.state.objects[id];
            (*zone == Zone::Graveyard
                && object.zone == Zone::Battlefield
                && creature_stats(defs, &s.state, *id).is_some())
            .then_some(object)
        })
        .collect();
    let mut result = vec![];
    if dying.is_empty() {
        return result;
    }
    for source in s.state.objects.values().filter(|o| {
        o.zone == Zone::Battlefield && continuous::printed_abilities(defs, &s.state, o.id)
    }) {
        for watcher in defs.death_watchers(&source.card) {
            for object in &dying {
                let matches_subject = match watcher.subject {
                    DeathSubject::This => object.id == source.id,
                    DeathSubject::Another => object.id != source.id,
                    DeathSubject::Any => true,
                };
                let matches_controller = match watcher.controller {
                    EntryController::Any => true,
                    EntryController::You => object.controller == source.controller,
                    EntryController::Opponent => object.controller != source.controller,
                };
                let matches_subtypes = watcher.subtypes.is_subset(
                    &characteristics::creature_subtypes(defs, &s.state, object.id)
                        .unwrap_or_default(),
                );
                if matches_subject
                    && matches_controller
                    && matches_subtypes
                    && !(watcher.nontoken && object.token)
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
