//! Mana replicate costs and targeted spell copies (CR 702.56, 707.10).
//! The captured spell retains its casting decisions if the original leaves.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplicatePrompt {
    pub cost: ManaCost,
    /// Affordable repetitions using the current pool, within the u16 cost model.
    pub maximum: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    adjustment: Option<GenericAdjustment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GenericAdjustment {
    base: u16,
    modifiers: SpellCostModifiers,
}

impl ReplicatePrompt {
    /// Compute the announced total from the cast prompt's zero-repetition cost.
    pub fn total_cost(&self, base: &ManaCost, times: u16) -> Result<ManaCost, Error> {
        let (generic, modifiers) = self
            .adjustment
            .as_ref()
            .map_or((base.generic, SpellCostModifiers::default()), |cost| {
                (cost.base, cost.modifiers)
            });
        adjusted_cost(base, generic, &self.cost, times, modifiers)
    }
}

pub fn total_cost(base: &ManaCost, replicate: &ManaCost, times: u16) -> Result<ManaCost, Error> {
    adjusted_cost(
        base,
        base.generic,
        replicate,
        times,
        SpellCostModifiers::default(),
    )
}

fn adjusted_cost(
    base: &ManaCost,
    base_generic: u16,
    replicate: &ManaCost,
    times: u16,
    modifiers: SpellCostModifiers,
) -> Result<ManaCost, Error> {
    let mut result = base.clone();
    for (total, extra) in result.hybrid.iter_mut().zip(replicate.hybrid) {
        *total = extra
            .checked_mul(times)
            .and_then(|n| total.checked_add(n))
            .ok_or(Error::Capacity)?;
    }
    for (total, extra) in result.phyrexian.iter_mut().zip(replicate.phyrexian) {
        *total = extra
            .checked_mul(times)
            .and_then(|n| total.checked_add(n))
            .ok_or(Error::Capacity)?;
    }
    for (total, extra) in result.required.iter_mut().zip(replicate.required) {
        *total = extra
            .checked_mul(times)
            .and_then(|n| total.checked_add(n))
            .ok_or(Error::Capacity)?;
    }
    let generic = u64::from(base_generic) + u64::from(replicate.generic) * u64::from(times);
    result.generic = modifiers.generic(generic)?;
    Ok(result)
}

pub(super) fn prompt(
    base: &ManaCost,
    cost: &ManaCost,
    modifiers: SpellCostModifiers,
    available: &[u16; 6],
) -> ReplicatePrompt {
    let (mut low, mut high) = (0u32, u32::from(u16::MAX));
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if adjusted_cost(base, base.generic, cost, mid as u16, modifiers)
            .is_ok_and(|total| can_pay(&total, available))
        {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    ReplicatePrompt {
        cost: cost.clone(),
        maximum: low as u16,
        adjustment: (!modifiers.is_empty()).then_some(GenericAdjustment {
            base: base.generic,
            modifiers,
        }),
    }
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    target: Target,
    times: u16,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let object = s.state.objects.get(&id).ok_or(Error::Object)?;
    permissions::require_origin(s, actor, id)?;
    let Definition::ReplicateSpell {
        cost,
        timing,
        effect,
        replicate,
    } = &defs[&object.card]
    else {
        return Err(Error::IllegalObject);
    };
    if *timing == SpellTiming::Sorcery && !turns::sorcery_timing(s, actor) {
        return Err(Error::Timing);
    }
    if !spell_target(
        defs,
        s,
        &targeting::Source::object(defs, s, actor, id),
        effect,
        target,
    ) {
        return Err(Error::Target);
    }
    let wards = targeting::wards(defs, s, actor, [target]);
    let card = object.card.clone();
    let base = permissions::mana_cost(s, actor, id, cost);
    let modifiers = spell_costs::for_spell(defs, s, actor, id)?;
    let total = adjusted_cost(&base, base.generic, replicate, times, modifiers)?;
    mana_payment::spend(defs, s, actor, &total, payment)?;
    let object = casting::move_to_stack(defs, s, actor, id)?;
    let spell = Spell {
        object,
        controller: actor,
        kind: SpellKind::ReplicatedTargeted {
            target,
            effect: effect.clone(),
            replicate_count: times,
        },
    };
    targeting::stack(s, spell.clone(), wards)?;
    triggers::spell_cast(defs, s, actor, object)?;
    if times > 0 {
        triggers::queue(
            s,
            object,
            card.clone(),
            actor,
            vec![Instruction::CopyReplicatedSpell {
                original: Box::new(spell),
                card,
                count: times,
            }],
        )?;
    }
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}

pub(super) fn target(spell: &Spell) -> Result<(&Effect, Target), Error> {
    match &spell.kind {
        SpellKind::ReplicatedTargeted { effect, target, .. } => Ok((effect, *target)),
        _ => Err(Error::Unsupported(
            "replicate requires a supported targeted spell".into(),
        )),
    }
}

pub(super) fn copy(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    original: &Spell,
    card: &str,
    new_target: Option<Target>,
) -> Result<(), Error> {
    let (effect, old_target) = target(original)?;
    if let Some(target) = new_target
        && !spell_target(
            defs,
            s,
            &targeting::Source::card(defs, actor, card),
            effect,
            target,
        )
    {
        return Err(Error::Target);
    }
    let wards = targeting::wards(defs, s, actor, [new_target.unwrap_or(old_target)]);
    let mut kind = original.kind.clone();
    if let (SpellKind::ReplicatedTargeted { target, .. }, Some(new)) = (&mut kind, new_target) {
        *target = new;
    }
    // A copy is a spell, but not a card or a token. Its printed characteristics
    // are represented by this immutable definition; no casting event occurs.
    let object = s
        .state
        .insert(card.into(), actor, Zone::Stack)
        .map_err(|_| Error::Capacity)?;
    s.state.objects.get_mut(&object).unwrap().spell_copy = true;
    targeting::stack(
        s,
        Spell {
            object,
            controller: actor,
            kind,
        },
        wards,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn additional_costs_preserve_required_colors_and_reject_overflow() {
        let base = ManaCost {
            hybrid: [0; 10],
            phyrexian: [0; 5],
            required: [0, 1, 0, 0, 0, 0],
            generic: 1,
        };
        let extra = ManaCost {
            hybrid: [0; 10],
            phyrexian: [0; 5],
            required: [0, 1, 0, 0, 0, 0],
            generic: 2,
        };
        assert_eq!(
            total_cost(&base, &extra, 2).unwrap(),
            ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 3, 0, 0, 0, 0],
                generic: 5
            }
        );
        let no_modifiers = SpellCostModifiers::default();
        assert_eq!(
            prompt(&base, &extra, no_modifiers, &[0, 3, 0, 5, 0, 0]).maximum,
            2
        );
        assert_eq!(
            prompt(&base, &extra, no_modifiers, &[0, 2, 0, 9, 0, 0]).maximum,
            1
        );
        assert_eq!(total_cost(&base, &extra, u16::MAX), Err(Error::Capacity));
        assert_eq!(
            prompt(
                &ManaCost::default(),
                &ManaCost::default(),
                no_modifiers,
                &[0; 6]
            )
            .maximum,
            u16::MAX
        );
    }

    #[test]
    fn copy_identity_exhaustion_rolls_back_the_pending_resolution() {
        let defs = Definitions::from([(
            "spell".into(),
            Definition::ReplicateSpell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                effect: Effect::Counter,
                replicate: ManaCost::default(),
            },
        )]);
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![],
            },
        )
        .unwrap();
        let spell = Spell {
            object: ObjectId(90),
            controller: Player::One,
            kind: SpellKind::ReplicatedTargeted {
                target: Target::Object(ObjectId(91)),
                effect: Effect::Counter,
                replicate_count: 1,
            },
        };
        let trigger = Spell {
            object: ObjectId(92),
            controller: Player::One,
            kind: SpellKind::TriggeredAbility {
                source: spell.object,
                source_card: "spell".into(),
                instructions: vec![],
            },
        };
        resolution::begin(
            &defs,
            &mut g.snapshot,
            trigger,
            vec![Instruction::CopyReplicatedSpell {
                original: Box::new(spell),
                card: "spell".into(),
                count: 1,
            }],
        )
        .unwrap();
        g.snapshot.state.next_id = u64::MAX;
        let before = g.snapshot.clone();
        assert_eq!(
            g.act(
                Player::One,
                &Action::Resolve {
                    choice: ResolutionChoice::CopyTarget { target: None }
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(g.snapshot, before);
    }
}
