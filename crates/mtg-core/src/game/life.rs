//! Shared life loss, gain and payment.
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

pub(super) fn can_gain(defs: &Definitions, s: &Snapshot) -> bool {
    !restricted(defs, s, StaticAbility::PlayersCantGainLife)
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
    lose(s, player, amount)
}

pub(super) fn lose(s: &mut Snapshot, player: Player, amount: u32) -> Result<(), Error> {
    let index = player.index();
    s.state.life[index] = i32::try_from(i64::from(s.state.life[index]) - i64::from(amount))
        .map_err(|_| Error::Capacity)?;
    if amount > 0
        && let Some(losses) = s
            .turn
            .as_mut()
            .and_then(|turn| turn.life_lost_this_turn.as_mut())
    {
        losses[index] = true;
    }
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
    if amount == 0 || !can_gain(defs, s) {
        return Ok(());
    }
    s.state.life[player.index()] =
        i32::try_from(i64::from(s.state.life[player.index()]) + i64::from(amount))
            .map_err(|_| Error::Capacity)?;
    Ok(())
}
