//! Successful draw events. History exists independently of battlefield watchers;
//! abilities wait for the ordinary post-resolution SBA and APNAP sequence.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrawPlayer {
    Any,
    You,
    Opponent,
}

/// One ability per successful card drawn. This does not implement draw
/// replacements, optional triggers or intervening-if conditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawWatcher {
    pub player: DrawPlayer,
    pub except_first_in_own_draw_step: bool,
    pub ability: EntryTrigger,
}

pub(super) fn card_drawn(
    defs: &Definitions,
    s: &mut Snapshot,
    player: Player,
) -> Result<(), Error> {
    let turn = s.turn.as_mut().ok_or(Error::Timing)?;
    let first_in_own_draw_step = if turn.step == Step::Draw {
        let count = &mut turn.draws_this_draw_step[player.index()];
        *count = count.checked_add(1).ok_or(Error::Capacity)?;
        player == s.active && *count == 1
    } else {
        false
    };
    let mut detected = vec![];
    for source in s.state.objects.values().filter(|o| {
        o.zone == Zone::Battlefield && continuous::printed_abilities(defs, &s.state, o.id)
    }) {
        let watchers = match &defs[&source.card] {
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => &abilities.draw_watchers,
            _ => continue,
        };
        for watcher in watchers {
            let matches_player = match watcher.player {
                DrawPlayer::Any => true,
                DrawPlayer::You => player == source.controller,
                DrawPlayer::Opponent => player != source.controller,
            };
            if matches_player && !(watcher.except_first_in_own_draw_step && first_in_own_draw_step)
            {
                detected.push((
                    source.id,
                    source.card.clone(),
                    source.controller,
                    watcher.ability.clone(),
                ));
            }
        }
    }
    for (source, card, controller, ability) in detected {
        match ability {
            EntryTrigger::Instructions(instructions) => {
                triggers::queue(s, source, card, controller, instructions)?
            }
            EntryTrigger::Targeted(effect) => {
                triggers::queue_targeted(s, source, card, controller, effect)?
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
