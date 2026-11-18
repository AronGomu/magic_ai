//! CR 729: a source-less ability controlled by the active player. Counter count
//! and the intervening-if condition are evaluated again on resolution.
use super::*;
use crate::PlayerCounterKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerTriggeredAbility {
    Radiation,
}
impl PlayerTriggeredAbility {
    pub fn name(self) -> &'static str {
        match self {
            Self::Radiation => "Radiation",
        }
    }
}

pub(super) fn precombat_main(s: &mut Snapshot) -> Result<(), Error> {
    if s.state.player_counter(s.active, PlayerCounterKind::Rad) == 0 {
        return Ok(());
    }
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.waiting_triggers.push(Spell {
        cost_choice: None,
        object,
        controller: s.active,
        kind: SpellKind::PlayerTrigger {
            ability: PlayerTriggeredAbility::Radiation,
        },
    });
    Ok(())
}

pub(super) fn resolve(defs: &Definitions, s: &mut Snapshot, player: Player) -> Result<(), Error> {
    let count = s.state.player_counter(player, PlayerCounterKind::Rad);
    if count == 0 {
        return Ok(());
    }
    let cards = mills::mill(
        defs,
        s,
        player,
        usize::try_from(count).map_err(|_| Error::Capacity)?,
    )?;
    let nonland = u32::try_from(cards.iter().filter(|card| card.nonland).count())
        .map_err(|_| Error::Capacity)?;
    // This is life loss, not damage; life-gain prevention cannot prevent it.
    // Radiation-specific life-loss replacements are not yet supported.
    s.state.life[player.index()] = s.state.life[player.index()]
        .checked_sub(i32::try_from(nonland).map_err(|_| Error::Capacity)?)
        .ok_or(Error::Capacity)?;
    s.state
        .remove_player_counters(player, PlayerCounterKind::Rad, nonland);
    Ok(())
}

#[cfg(test)]
mod tests;
