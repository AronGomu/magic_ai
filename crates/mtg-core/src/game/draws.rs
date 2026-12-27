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
/// Each effect gets one opportunity per draw, including across a drawer change (CR 614.5).
pub(super) fn route(
    defs: &Definitions,
    s: &mut Snapshot,
    mut player: Player,
) -> Result<Option<Player>, Error> {
    let mut considered = BTreeSet::new();
    loop {
        let turn = s.turn.as_ref().ok_or(Error::Timing)?;
        let first_in_own_draw_step = player == s.active
            && turn.step == Step::Draw
            && turn.draws_this_draw_step[player.index()] == 0;
        let mut replacements = BTreeMap::new();
        let mut options = vec![];
        for (source, id, rule) in zones::static_replacements(defs, s) {
            let (filter, replacement, optional) = match rule {
                // An external replacement cannot modify a prohibited draw (CR 614.17c).
                // Check the current drawer again after every redirection.
                StaticAbility::LimitDrawsPerTurn {
                    player: affected,
                    max,
                } if affected.matches(player, source.controller)
                    && turn.draws_this_turn[player.index()] >= u32::from(max) =>
                {
                    return Ok(None);
                }
                StaticAbility::ReplaceDraw {
                    player,
                    replacement,
                } => (player, replacement, false),
                StaticAbility::MayReplaceDraw {
                    player,
                    replacement,
                } => (player, replacement, true),
                _ => continue,
            };
            if considered.contains(&id) || !filter.matches(player, source.controller) {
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
            let option = zones::option(
                id,
                &source.card,
                if optional {
                    format!("Optional: {description}")
                } else {
                    description
                },
            );
            options.push(option.clone());
            replacements.insert(
                id,
                (replacement, source.controller, optional.then_some(option)),
            );
        }
        let event = ReplacementEvent::Draw { draw: player };
        let Some(chosen) = zones::choose(s, player, event.clone(), options)? else {
            return Ok(Some(player));
        };
        let (replacement, controller, optional) = replacements.remove(&chosen).unwrap();
        considered.insert(chosen);
        if let Some(option) = optional
            && !zones::confirm(s, player, event, option)?
        {
            continue;
        }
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

/// Watches successful draws, either all matching draws or one ordinal per turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawWatcher {
    pub player: DrawPlayer,
    pub except_first_in_own_draw_step: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draw_number: Option<u32>,
    pub ability: EntryTrigger,
}

pub(super) fn card_drawn(
    defs: &Definitions,
    s: &mut Snapshot,
    player: Player,
) -> Result<(), Error> {
    let turn = s.turn.as_mut().ok_or(Error::Timing)?;
    let count = &mut turn.draws_this_turn[player.index()];
    *count = count.checked_add(1).ok_or(Error::Capacity)?;
    let draw_number = *count;
    let first_in_own_draw_step = if turn.step == Step::Draw {
        let count = &mut turn.draws_this_draw_step[player.index()];
        *count = count.checked_add(1).ok_or(Error::Capacity)?;
        player == s.active && *count == 1
    } else {
        false
    };
    let mut detected = vec![];
    for source in s.state.objects.values().filter(|o| {
        o.zone == Zone::Battlefield
            && defs.has_draw_watchers(&o.card)
            && continuous::printed_abilities(defs, &s.state, o.id)
    }) {
        for watcher in defs.draw_watchers(&source.card) {
            if watcher.player.matches(player, source.controller)
                && !(watcher.except_first_in_own_draw_step && first_in_own_draw_step)
                && watcher
                    .draw_number
                    .is_none_or(|number| number == draw_number)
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
