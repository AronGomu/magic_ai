//! Library search prohibitions apply to the searching player at resolution.
use super::*;

/// Which searching players are affected, relative to the source's controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SearchPlayer {
    Any,
    You,
    Opponent,
}

pub(super) fn permitted(defs: &Definitions, s: &Snapshot, actor: Player) -> bool {
    !s.state.objects.values().any(|source| {
        source.zone == Zone::Battlefield
            && defs[&source.card]
                .static_abilities()
                .is_some_and(|abilities| {
                    abilities.iter().any(|ability| match ability {
                        StaticAbility::CantSearchLibraries(SearchPlayer::Any) => true,
                        StaticAbility::CantSearchLibraries(SearchPlayer::You) => {
                            actor == source.controller
                        }
                        StaticAbility::CantSearchLibraries(SearchPlayer::Opponent) => {
                            actor != source.controller
                        }
                        _ => false,
                    })
                })
            && continuous::printed_abilities(defs, &s.state, source.id)
    })
}
