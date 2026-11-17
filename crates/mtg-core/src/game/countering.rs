//! Rule-changing, player-scoped counter prohibitions (CR 611.2c, 701.6).
//! Unlike M01's fixed-object targeting grants, this covers spells already on
//! the stack and future spells/copies, using their controller at the attempt.
use super::*;

pub(super) fn grant_until_cleanup(s: &mut Snapshot, player: Player) {
    s.uncounterable_players.insert(player);
}

pub(super) fn permits(s: &Snapshot, spell: &Spell) -> bool {
    // A spell prohibition does not protect activated or triggered abilities.
    spell.kind.is_ability() || !s.uncounterable_players.contains(&spell.controller)
}

#[cfg(test)]
#[path = "countering_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "countering_shared_native_tests.rs"]
mod shared_native_tests;
