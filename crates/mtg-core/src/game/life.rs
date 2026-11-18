//! Shared life gain and payment.
use super::*;

pub(super) fn payable(defs: &Definitions, s: &Snapshot, player: Player) -> i32 {
    if restricted(defs, s, StaticAbility::PlayersCantPayLife) {
        0
    } else {
        s.state.life[player.index()].max(0)
    }
}

pub(super) fn can_pay(defs: &Definitions, s: &Snapshot, player: Player, amount: u32) -> bool {
    amount == 0 || i64::from(amount) <= i64::from(payable(defs, s, player))
}

pub(super) fn pay(
    defs: &Definitions,
    s: &mut Snapshot,
    player: Player,
    amount: u32,
) -> Result<(), Error> {
    if !can_pay(defs, s, player, amount) {
        return Err(Error::Payment);
    }
    s.state.life[player.index()] -= i32::try_from(amount).map_err(|_| Error::Capacity)?;
    Ok(())
}

fn restricted(defs: &Definitions, s: &Snapshot, rule: StaticAbility) -> bool {
    s.state.objects.values().any(|o| {
        o.zone == Zone::Battlefield
            && continuous::printed_abilities(defs, &s.state, o.id)
            && defs[&o.card]
                .static_abilities()
                .is_some_and(|abilities| abilities.contains(&rule))
    })
}

pub(super) fn gain(
    defs: &Definitions,
    s: &mut Snapshot,
    player: Player,
    amount: u32,
) -> Result<(), Error> {
    if amount == 0 || restricted(defs, s, StaticAbility::PlayersCantGainLife) {
        return Ok(());
    }
    s.state.life[player.index()] =
        i32::try_from(i64::from(s.state.life[player.index()]) + i64::from(amount))
            .map_err(|_| Error::Capacity)?;
    Ok(())
}
