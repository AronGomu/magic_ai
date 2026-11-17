//! Supported source abilities triggered by positive combat damage to a player.
//! Detect before SBAs, preserving the damaged player, amount and controller.
use super::*;
use crate::PlayerCounterKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatDamageAmount {
    Fixed(u32),
    Dealt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatDamagePlayerAbility {
    AddCounters {
        kind: PlayerCounterKind,
        amount: CombatDamageAmount,
    },
}

pub(super) fn detect(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
    player: Player,
    dealt: u32,
) -> Result<(), Error> {
    if dealt == 0 || !continuous::printed_abilities(defs, &s.state, source) {
        return Ok(());
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    let card = object.card.clone();
    let controller = object.controller;
    for ability in defs.combat_damage_player_abilities(&card) {
        let instruction = match ability {
            CombatDamagePlayerAbility::AddCounters { kind, amount } => {
                Instruction::AddPlayerCounters {
                    player,
                    kind: *kind,
                    amount: match amount {
                        CombatDamageAmount::Fixed(n) => *n,
                        CombatDamageAmount::Dealt => dealt,
                    },
                }
            }
        };
        triggers::queue(s, source, card.clone(), controller, vec![instruction])?;
    }
    Ok(())
}
