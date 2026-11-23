//! Library search restrictions apply to the searching player at resolution.
use super::*;

/// Which searching players are affected, relative to the source's controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SearchPlayer {
    Any,
    You,
    Opponent,
}

impl SearchPlayer {
    fn applies(self, actor: Player, controller: Player) -> bool {
        match self {
            Self::Any => true,
            Self::You => actor == controller,
            Self::Opponent => actor != controller,
        }
    }
}

/// The tightest live restriction wins. Zero means skip the library search.
pub(super) fn limit(defs: &Definitions, s: &Snapshot, actor: Player) -> usize {
    limit_for_library(defs, s, actor, actor)
}

pub(super) fn limit_for_library(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    library_owner: Player,
) -> usize {
    let cause = s
        .resolving
        .as_ref()
        .map(|resolution| resolution.spell.controller);
    s.state
        .objects
        .values()
        .filter(|source| source.zone == Zone::Battlefield)
        .filter_map(|source| {
            let abilities = s.state.faces(source).definition(defs).static_abilities()?;
            let limit = abilities
                .iter()
                .filter_map(|ability| match *ability {
                    StaticAbility::CantSearchLibraries(player)
                        if player.applies(actor, source.controller) =>
                    {
                        Some(0)
                    }
                    StaticAbility::OpponentsEffectsCantSearchOwnLibraries
                        if cause == Some(actor)
                            && actor == library_owner
                            && actor != source.controller =>
                    {
                        Some(0)
                    }
                    StaticAbility::LimitLibrarySearch { player, cards }
                        if player.applies(actor, source.controller) =>
                    {
                        Some(usize::from(cards))
                    }
                    _ => None,
                })
                .min()?;
            continuous::printed_abilities(defs, &s.state, source.id).then_some(limit)
        })
        .min()
        .unwrap_or(usize::MAX)
}

/// Transfer the private library decision while preserving the searching
/// player's restrictions and the library affected by the resolving effect.
pub(super) fn chooser(defs: &Definitions, s: &Snapshot, searcher: Player) -> Option<Player> {
    chooser_for_library(defs, s, searcher, searcher)
}

pub(super) fn chooser_for_library(
    defs: &Definitions,
    s: &Snapshot,
    searcher: Player,
    owner: Player,
) -> Option<Player> {
    let opponent = searcher.opponent();
    let own_library_exiler = owner == searcher && exile_beneficiary(defs, s, searcher).is_some();
    (own_library_exiler
        || s.state.objects.values().any(|source| {
            source.zone == Zone::Battlefield
                && source.controller == opponent
                && s.state
                    .faces(source)
                    .definition(defs)
                    .static_abilities()
                    .is_some_and(|abilities| {
                        abilities.contains(&StaticAbility::ChooseOpponentLibrarySearch)
                    })
                && continuous::printed_abilities(defs, &s.state, source.id)
        }))
    .then_some(opponent)
}

/// Find the live beneficiary before the searched card changes zones.
pub(super) fn exile_beneficiary(
    defs: &Definitions,
    s: &Snapshot,
    searcher: Player,
) -> Option<Player> {
    let opponent = searcher.opponent();
    s.state
        .objects
        .values()
        .any(|source| {
            source.zone == Zone::Battlefield
                && source.controller == opponent
                && s.state
                    .faces(source)
                    .definition(defs)
                    .static_abilities()
                    .is_some_and(|abilities| {
                        abilities
                            .contains(&StaticAbility::ExileCardsFoundInOpponentsLibrarySearches)
                    })
                && continuous::printed_abilities(defs, &s.state, source.id)
        })
        .then_some(opponent)
}

pub(super) fn exile_found_card(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    beneficiary: Player,
) -> Result<(), Error> {
    let owner = s.state.objects.get(&id).ok_or(Error::Object)?.owner;
    let exiled = zones::move_object(defs, s, id, Zone::Exile)?;
    s.turn.as_mut().ok_or(Error::Timing)?.libraries[owner.index()].retain(|card| *card != id);
    s.found_card_play_permissions.insert(exiled, beneficiary);
    Ok(())
}
