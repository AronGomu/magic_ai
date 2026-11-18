//! Successful draw events. History exists independently of battlefield watchers;
//! abilities wait for the ordinary post-resolution SBA and APNAP sequence.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DrawPlayer {
    Any,
    You,
    Opponent,
}

impl DrawPlayer {
    fn matches(self, player: Player, controller: Player) -> bool {
        match self {
            Self::Any => true,
            Self::You => player == controller,
            Self::Opponent => player != controller,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DrawReplacement {
    Skip,
    Mill { count: u16 },
    DrawForController { except_first_in_own_draw_step: bool },
    ExileTop,
}

/// Route one draw before inspecting any library, including when it is empty.
/// Changing the drawer keeps the event's applied effects (CR 614.5).
pub(super) fn route(
    defs: &Definitions,
    s: &mut Snapshot,
    mut player: Player,
) -> Result<Option<Player>, Error> {
    let mut applied = BTreeSet::new();
    loop {
        let first_in_own_draw_step = player == s.active
            && s.turn.as_ref().is_some_and(|turn| {
                turn.step == Step::Draw && turn.draws_this_draw_step[player.index()] == 0
            });
        let mut replacements = BTreeMap::new();
        let mut options = vec![];
        for (source, id, rule) in zones::static_replacements(defs, s) {
            let StaticAbility::ReplaceDraw {
                player: filter,
                replacement,
            } = rule
            else {
                continue;
            };
            if applied.contains(&id) || !filter.matches(player, source.controller) {
                continue;
            }
            let description = match replacement {
                DrawReplacement::Skip => "Skip the draw".into(),
                DrawReplacement::Mill { count } => format!("Mill {count} instead of drawing"),
                DrawReplacement::ExileTop => "Exile the top card instead of drawing".into(),
                DrawReplacement::DrawForController {
                    except_first_in_own_draw_step,
                } => {
                    if player == source.controller
                        || (except_first_in_own_draw_step && first_in_own_draw_step)
                    {
                        continue;
                    }
                    format!("{:?} draws instead", source.controller)
                }
            };
            options.push(zones::option(id, &source.card, description));
            replacements.insert(id, (replacement, source.controller));
        }
        let Some(chosen) =
            zones::choose(s, player, ReplacementEvent::Draw { draw: player }, options)?
        else {
            return Ok(Some(player));
        };
        let (replacement, controller) = replacements[&chosen];
        match replacement {
            DrawReplacement::Skip => return Ok(None),
            DrawReplacement::Mill { count } => {
                mills::mill(defs, s, player, usize::from(count))?;
                return Ok(None);
            }
            DrawReplacement::ExileTop => {
                if let Some(id) = pop_library_top(s, player)? {
                    zones::move_object(defs, s, id, Zone::Exile)?;
                }
                return Ok(None);
            }
            DrawReplacement::DrawForController { .. } => {
                applied.insert(chosen);
                player = controller;
            }
        }
    }
}

pub(super) fn pop_library_top(s: &mut Snapshot, player: Player) -> Result<Option<ObjectId>, Error> {
    let library = &mut s.turn.as_mut().ok_or(Error::Timing)?.libraries[player.index()];
    let id = library.front().copied();
    if let Some(id) = id {
        let object = s.state.objects.get(&id).ok_or(Error::Object)?;
        if object.owner != player || object.zone != Zone::Library {
            return Err(Error::IllegalObject);
        }
        library.pop_front();
    }
    Ok(id)
}

/// One ability per successful card drawn. Optional triggers and intervening-if
/// conditions are outside this watcher.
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
            if watcher.player.matches(player, source.controller)
                && !(watcher.except_first_in_own_draw_step && first_in_own_draw_step)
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
