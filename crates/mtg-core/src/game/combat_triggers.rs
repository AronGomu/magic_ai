//! Attack declarations and positive combat damage to players queue triggers
//! at their event boundaries, before the next priority and SBA checks.
use super::*;
use crate::PlayerCounterKind;

/// An attack trigger with a duration, independent of its source's lifetime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackDebuff {
    pub source: ObjectId,
    pub source_card: String,
    pub controller: Player,
    pub power: i16,
}

pub(super) fn delay_debuff(s: &mut Snapshot, spell: &Spell, power: i16) -> Result<(), Error> {
    let (source, source_card) = triggers::origin(s, spell)?;
    s.attack_debuffs.push(AttackDebuff {
        source,
        source_card,
        controller: spell.controller,
        power,
    });
    Ok(())
}

pub(super) fn declared_attack(
    defs: &Definitions,
    s: &mut Snapshot,
    attacker: ObjectId,
    destination: Target,
) -> Result<(), Error> {
    let source = &s.state.objects[&attacker];
    if let Definition::Creature { abilities, .. } | Definition::TokenCreature { abilities, .. } =
        &defs[&source.card]
        && !abilities.attack_triggers.is_empty()
        && continuous::printed_abilities(defs, &s.state, attacker)
    {
        let card = source.card.clone();
        let controller = source.controller;
        let link = ExileLink::of(source);
        for ability in &abilities.attack_triggers {
            let mut instructions = ability.instructions.clone();
            for instruction in &mut instructions {
                if let Instruction::MayReturnLinkedInstantOrSorcery { link: bound @ None } =
                    instruction
                {
                    *bound = Some(link);
                }
            }
            triggers::queue(s, attacker, card.clone(), controller, instructions)?;
        }
    }
    if s.attack_debuffs.is_empty() {
        return Ok(());
    }
    let protected_player = match destination {
        Target::Player(player) => player,
        Target::Object(id) if damageable::is_type(defs, &s.state, id, CardType::Planeswalker) => {
            s.state.objects[&id].controller
        }
        // Attacking a battle is distinct from attacking its protector.
        Target::Object(_) => return Ok(()),
    };
    let delayed: Vec<_> = s
        .attack_debuffs
        .iter()
        .filter(|effect| effect.controller == protected_player)
        .cloned()
        .collect();
    for effect in delayed {
        triggers::queue(
            s,
            effect.source,
            effect.source_card,
            effect.controller,
            vec![Instruction::ContinuousEffect {
                selection: continuous::Selection::Object(attacker),
                changes: vec![layers::Change::ModifyStats(effect.power, 0)],
                duration: continuous::Duration::UntilCleanup,
            }],
        )?;
    }
    Ok(())
}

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
    MayMillThenPutCardInHand {
        card_type: CardType,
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
            CombatDamagePlayerAbility::MayMillThenPutCardInHand { card_type } => {
                Instruction::MayMillThenPutCardInHand {
                    count: dealt as usize,
                    card_type: *card_type,
                }
            }
        };
        triggers::queue(s, source, card.clone(), controller, vec![instruction])?;
    }
    Ok(())
}
