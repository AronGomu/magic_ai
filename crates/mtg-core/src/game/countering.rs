//! Counter prohibitions (CR 611.2c, 701.6). These affect resolution, leaving
//! target legality unchanged.
use super::*;

pub(super) fn grant_until_cleanup(s: &mut Snapshot, player: Player) {
    s.uncounterable_players.insert(player);
}

pub(super) fn grant_next_spell(s: &mut Snapshot, player: Player) {
    // Multiple pending effects for the same player apply to the same next cast.
    s.next_spell_uncounterable.insert(player);
}

pub(super) fn spell_cast(s: &mut Snapshot, actor: Player, spell: ObjectId) {
    if s.next_spell_uncounterable.remove(&actor) {
        s.state.objects.get_mut(&spell).unwrap().spell_uncounterable = true;
    }
}

pub(super) fn protected_spells(s: &Snapshot) -> BTreeSet<ObjectId> {
    s.stack
        .iter()
        .filter(|spell| protected(s, spell.object))
        .map(|spell| spell.object)
        .collect()
}

fn protected(s: &Snapshot, spell: ObjectId) -> bool {
    s.state
        .objects
        .get(&spell)
        .is_some_and(|object| object.spell_uncounterable)
}

pub(super) fn permits(s: &Snapshot, spell: &Spell) -> bool {
    spell.kind.is_ability()
        || !(s.uncounterable_players.contains(&spell.controller) || protected(s, spell.object))
}

#[cfg(test)]
#[path = "countering_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "countering_shared_native_tests.rs"]
mod shared_native_tests;
