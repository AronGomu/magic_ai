//! Hand activation and its unblocked-attacker return cost (CR 702.49).
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NinjutsuPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub attackers: Vec<ObjectId>,
    pub cost: ManaCost,
    pub available: [u16; 6],
}

fn hand_source(s: &Snapshot, actor: Player, source: ObjectId) -> Result<&str, Error> {
    s.state
        .objects
        .get(&source)
        .filter(|object| object.zone == Zone::Hand && object.owner == actor && object.is_card())
        .map(|object| object.card.as_str())
        .ok_or(Error::IllegalObject)
}

fn combat_window(s: &Snapshot, actor: Player) -> Result<&Combat, Error> {
    s.turn
        .as_ref()
        .filter(|turn| {
            actor == s.active
                && turn.pending.is_none()
                && matches!(
                    turn.step,
                    Step::DeclareBlockers
                        | Step::FirstStrikeDamage
                        | Step::CombatDamage
                        | Step::EndCombat
                )
        })
        .map(|turn| &turn.combat)
        .ok_or(Error::Timing)
}

fn activation_cost<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a ManaCost, Error> {
    let name = hand_source(s, actor, source)?;
    let cost = defs.ninjutsu_cost(name).ok_or(Error::IllegalObject)?;
    prohibitions::check_nonmana_activation(defs, s, source)?;
    Ok(cost)
}

impl Game<'_> {
    pub fn ninjutsu_prompt_for_payment(
        &self,
        actor: Player,
        source: ObjectId,
        staged: bool,
    ) -> Result<NinjutsuPrompt, Error> {
        self.require_priority(actor)?;
        let s = &self.snapshot;
        let combat = combat_window(s, actor)?;
        let cost = activation_cost(self.definitions, s, actor, source)?;
        let attackers: Vec<_> = combat
            .attackers
            .iter()
            .filter_map(|(&attacker, attack)| (!attack.blocked).then_some(attacker))
            .collect();
        if attackers.is_empty() {
            return Err(Error::Choice);
        }
        let available = s.mana[actor.index()];
        if !staged && !can_pay(cost, &available) {
            return Err(Error::Payment);
        }
        Ok(NinjutsuPrompt {
            actor,
            source,
            attackers,
            cost: cost.clone(),
            available,
        })
    }
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    attacker: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let attack = |s: &Snapshot| {
        combat_window(s, actor)?
            .attackers
            .get(&attacker)
            .filter(|attack| !attack.blocked)
            .map(|attack| attack.destination)
            .ok_or(Error::Choice)
    };
    attack(s)?;
    let cost = activation_cost(defs, s, actor, source)?;
    let source_card = hand_source(s, actor, source)?.to_owned();
    mana_payment::prepare(defs, s, actor, cost, payment, |s| {
        hand_source(s, actor, source)?;
        attack(s)?;
        Ok(())
    })?;
    let destination = attack(s)?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.stack.push(Spell {
        cost_choice: None,
        object,
        controller: actor,
        kind: SpellKind::Ability {
            source,
            source_card,
            instructions: vec![Instruction::Ninjutsu {
                destination,
                original_ability: object,
            }],
        },
    });
    mana_payment::deduct(s, actor, payment);
    zones::move_cost(defs, s, attacker, ZoneCost::ReturnToHand)?;
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}

pub(super) fn revealed_sources(s: &Snapshot) -> BTreeSet<ObjectId> {
    s.stack
        .iter()
        .filter_map(|spell| match &spell.kind {
            SpellKind::Ability {
                source,
                instructions,
                ..
            } if matches!(instructions.as_slice(), [Instruction::Ninjutsu { original_ability, .. }]
                    if *original_ability == spell.object) =>
            {
                Some(*source)
            }
            _ => None,
        })
        .collect()
}

pub(super) fn resolve(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    destination: Option<Target>,
) -> Result<(), Error> {
    // A new hand object with the same name cannot satisfy this ability.
    if hand_source(s, actor, source).is_ok() {
        entries::enter_tapped_and_attacking(defs, s, source, destination)?;
    }
    Ok(())
}
