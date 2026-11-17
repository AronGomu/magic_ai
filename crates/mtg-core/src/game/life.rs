//! Shared life gain uses current battlefield prohibitions, after prior effects.
use super::*;

pub(super) fn gain(
    defs: &Definitions,
    s: &mut Snapshot,
    player: Player,
    amount: u32,
) -> Result<(), Error> {
    if amount == 0
        || s.state.objects.values().any(|o| {
            o.zone == Zone::Battlefield
                && continuous::printed_abilities(defs, &s.state, o.id)
                && defs[&o.card].static_abilities().is_some_and(|abilities| {
                    abilities.contains(&StaticAbility::PlayersCantGainLife)
                })
        })
    {
        return Ok(());
    }
    s.state.life[player.index()] =
        i32::try_from(i64::from(s.state.life[player.index()]) + i64::from(amount))
            .map_err(|_| Error::Capacity)?;
    Ok(())
}
