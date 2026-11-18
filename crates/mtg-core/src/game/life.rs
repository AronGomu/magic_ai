//! Shared life gain and payment.
use super::*;

pub(super) fn can_pay(s: &Snapshot, player: Player, amount: u16) -> bool {
    amount == 0 || s.state.life[player.index()] >= i32::from(amount)
}

pub(super) fn pay(s: &mut Snapshot, player: Player, amount: u16) -> Result<(), Error> {
    if !can_pay(s, player, amount) {
        return Err(Error::Payment);
    }
    s.state.life[player.index()] -= i32::from(amount);
    Ok(())
}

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
