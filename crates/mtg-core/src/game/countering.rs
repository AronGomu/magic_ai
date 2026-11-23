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

pub(super) fn protected_spells(defs: &Definitions, s: &Snapshot) -> BTreeSet<ObjectId> {
    s.stack
        .iter()
        .filter(|spell| !spell.kind.is_ability() && individually_protected(defs, s, spell.object))
        .map(|spell| spell.object)
        .collect()
}

fn individually_protected(defs: &Definitions, s: &Snapshot, spell: ObjectId) -> bool {
    s.state.objects.get(&spell).is_some_and(|object| {
        let face = s.state.faces(object);
        object.spell_uncounterable
            || ((defs.has_uncounterable_spell(face.effective)
                || face
                    .definition(defs)
                    .static_abilities()
                    .is_some_and(|abilities| {
                        abilities.contains(&StaticAbility::ThisSpellCantBeCountered)
                    }))
                && continuous::printed_abilities(defs, &s.state, spell))
    })
}

fn protected_controllers<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
) -> impl Iterator<Item = Player> + 'a {
    s.state.objects.values().filter_map(move |source| {
        (source.zone == Zone::Battlefield
            && s.state
                .faces(source)
                .definition(defs)
                .static_abilities()
                .is_some_and(|abilities| {
                    abilities.contains(&StaticAbility::SpellsYouControlCantBeCountered)
                })
            && continuous::printed_abilities(defs, &s.state, source.id))
        .then_some(source.controller)
    })
}

pub(super) fn protected_players(defs: &Definitions, s: &Snapshot) -> BTreeSet<Player> {
    s.uncounterable_players
        .iter()
        .copied()
        .chain(protected_controllers(defs, s))
        .collect()
}

pub(super) fn permits(defs: &Definitions, s: &Snapshot, spell: &Spell) -> bool {
    spell.kind.is_ability()
        || !(s.uncounterable_players.contains(&spell.controller)
            || individually_protected(defs, s, spell.object)
            || protected_controllers(defs, s).any(|player| player == spell.controller))
}

#[cfg(test)]
#[path = "countering_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "countering_shared_native_tests.rs"]
mod shared_native_tests;
