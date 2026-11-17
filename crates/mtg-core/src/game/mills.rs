//! Mill events are emitted after the entire replacement-aware move commits.
//! Other library moves (draw, surveil, search) do not emit mill events.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MillPlayer {
    Any,
    You,
    Opponent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MillSourceZone {
    Battlefield,
    Graveyard,
}
impl MillSourceZone {
    fn zone(self) -> Zone {
        match self {
            Self::Battlefield => Zone::Battlefield,
            Self::Graveyard => Zone::Graveyard,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MillAbility {
    Instructions(Vec<Instruction>),
    /// The source must still have this graveyard identity on resolution.
    MayReturnSourceToHand,
}

/// One trigger per matching card. This is not a batch/"one or more" watcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MillWatcher {
    pub player: MillPlayer,
    pub source_zone: MillSourceZone,
    pub nonland: bool,
    pub ability: MillAbility,
}

/// Post-event identity and characteristics in the public destination (CR 701.17c).
/// The supported graveyard replacements all redirect into face-up exile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MilledCard {
    pub player: Player,
    pub object: ObjectId,
    pub nonland: bool,
}

pub(super) fn mill(
    defs: &Definitions,
    s: &mut Snapshot,
    player: Player,
    count: usize,
) -> Result<Vec<MilledCard>, Error> {
    let cards: Vec<_> = s.turn.as_ref().ok_or(Error::Timing)?.libraries[player.index()]
        .iter()
        .take(count)
        .copied()
        .collect();
    for id in &cards {
        let object = s.state.objects.get(id).ok_or(Error::Object)?;
        if object.zone != Zone::Library || object.owner != player {
            return Err(Error::IllegalObject);
        }
    }
    let moved = zones::move_batch(defs, s, &cards, Zone::Graveyard)?;
    s.turn.as_mut().unwrap().libraries[player.index()].drain(..cards.len());
    let events: Vec<_> = moved
        .into_iter()
        .map(|object| MilledCard {
            player,
            object,
            nonland: !continuous::types(defs, &s.state, object).contains(&CardType::Land),
        })
        .collect();
    let mut detected = vec![];
    for event in &events {
        for source in s
            .state
            .objects
            .values()
            .filter(|o| continuous::printed_abilities(defs, &s.state, o.id))
        {
            for watcher in defs.mill_watchers(&source.card) {
                let controller = if source.zone == Zone::Battlefield {
                    source.controller
                } else {
                    source.owner
                };
                if source.zone != watcher.source_zone.zone() || (watcher.nonland && !event.nonland)
                {
                    continue;
                }
                let matches_player = match watcher.player {
                    MillPlayer::Any => true,
                    MillPlayer::You => event.player == controller,
                    MillPlayer::Opponent => event.player != controller,
                };
                if matches_player {
                    let instructions = match &watcher.ability {
                        MillAbility::Instructions(instructions) => instructions.clone(),
                        MillAbility::MayReturnSourceToHand => {
                            vec![Instruction::MayReturnSourceFromGraveyard]
                        }
                    };
                    detected.push((source.id, source.card.clone(), controller, instructions));
                }
            }
        }
    }
    for (source, card, controller, instructions) in detected {
        triggers::queue(s, source, card, controller, instructions)?;
    }
    Ok(events)
}

#[cfg(test)]
mod tests;
