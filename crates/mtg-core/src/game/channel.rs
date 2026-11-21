//! Activated abilities whose source is discarded from its owner's hand.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChannelEffect {
    Targeted(Effect),
    Untargeted(Vec<Instruction>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelAbility {
    pub cost: ManaCost,
    pub legendary_creature_discount: bool,
    pub effect: ChannelEffect,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelActivationPrompt {
    pub actor: Player,
    pub source: ObjectId,
    /// None means this ability has no target. Some always requires one choice.
    pub targets: Option<Vec<Target>>,
    pub cost: ManaCost,
    pub available: [u16; 6],
}

fn hand_source(s: &Snapshot, actor: Player, source: ObjectId) -> Result<&str, Error> {
    s.state
        .objects
        .get(&source)
        .filter(|o| o.zone == Zone::Hand && o.owner == actor && !o.card_copy)
        .map(|o| o.card.as_str())
        .ok_or(Error::IllegalObject)
}

fn ability<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a ChannelAbility, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let card = hand_source(s, actor, source)?;
    let ability = defs.channel_ability(card).ok_or(Error::IllegalObject)?;
    prohibitions::check_nonmana_activation(defs, s, source)?;
    Ok(ability)
}

fn activation_cost(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    ability: &ChannelAbility,
) -> ManaCost {
    let mut cost = ability.cost.clone();
    if ability.legendary_creature_discount {
        let legends = s
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Battlefield && o.controller == actor)
            .filter(|o| {
                if let Some(current) = continuous::current(defs, &s.state, o.id) {
                    current.types.contains(&CardType::Creature)
                        && current.supertypes.contains("Legendary")
                } else {
                    let faces = s.state.faces(o);
                    defs.is_legendary(faces.effective)
                        && faces
                            .definition(defs)
                            .card_types()
                            .contains(&CardType::Creature)
                }
            })
            .take(usize::from(cost.generic))
            .count();
        cost.generic -= legends as u16;
    }
    cost
}

impl Game<'_> {
    pub fn channel_prompt_for_payment(
        &self,
        actor: Player,
        source: ObjectId,
        staged: bool,
    ) -> Result<ChannelActivationPrompt, Error> {
        self.require_priority(actor)?;
        let defs = self.definitions;
        let s = &self.snapshot;
        let ability = ability(defs, s, actor, source)?;
        let cost = activation_cost(defs, s, actor, ability);
        let available = s.mana[actor.index()];
        if !staged && !can_pay(&cost, &available) {
            return Err(Error::Payment);
        }
        let targets = match &ability.effect {
            ChannelEffect::Targeted(effect) => {
                let origin = targeting::Source::ability(defs, s, actor, source);
                let targets = casting::legal_targets(defs, s, &origin, effect);
                if targets.is_empty() {
                    return Err(Error::Target);
                }
                Some(targets)
            }
            ChannelEffect::Untargeted(_) => None,
        };
        Ok(ChannelActivationPrompt {
            actor,
            source,
            targets,
            cost,
            available,
        })
    }
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: Option<Target>,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let ability = ability(defs, s, actor, source)?;
    let source_card = s.state.objects[&source].card.clone();
    let kind = match (&ability.effect, target) {
        (ChannelEffect::Targeted(effect), Some(target))
            if spell_target(
                defs,
                s,
                &targeting::Source::ability(defs, s, actor, source),
                effect,
                target,
            ) =>
        {
            SpellKind::TargetedAbility {
                source,
                source_card,
                target,
                effect: effect.clone(),
            }
        }
        (ChannelEffect::Untargeted(instructions), None) => SpellKind::Ability {
            source,
            source_card,
            instructions: instructions.clone(),
        },
        _ => return Err(Error::Target),
    };
    let wards = targeting::wards(defs, s, actor, target);
    // Lock the discount before funding. Mana abilities can change the
    // battlefield, including sacrificing one of the counted creatures.
    let cost = activation_cost(defs, s, actor, ability);
    mana_payment::prepare(defs, s, actor, &cost, payment, |s| {
        hand_source(s, actor, source).map(|_| ())
    })?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    mana_payment::deduct(s, actor, payment);
    s.departed_damage_sources
        .insert(source, prevention::Source::object(defs, s, source));
    zones::move_cost(defs, s, source, ZoneCost::Discard)?;
    targeting::stack(
        s,
        Spell {
            cost_choice: None,
            object,
            controller: actor,
            kind,
        },
        wards,
    )?;
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}
