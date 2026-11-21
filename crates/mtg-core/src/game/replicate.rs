//! Mana replicate costs and targeted spell copies (CR 702.56, 707.10).
//! The captured spell retains its casting decisions if the original leaves.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplicatePrompt {
    pub cost: ManaCost,
    /// The limit within the u16 cost model, further bounded by the pool for
    /// casts that do not use staged funding.
    pub maximum: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    adjustment: Option<GenericAdjustment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GenericAdjustment {
    base: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base_required: Option<[u16; 6]>,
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
        let mut base = base.clone();
        if let Some(required) = self.adjustment.as_ref().and_then(|cost| cost.base_required) {
            base.required = required;
        }
        adjusted_cost(&base, generic, &self.cost, times, modifiers)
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
    modifiers.apply_required(&mut result.required)?;
    Ok(result)
}

pub(super) fn prompt(
    base: &ManaCost,
    cost: &ManaCost,
    modifiers: SpellCostModifiers,
    available: Option<&[u16; 6]>,
) -> ReplicatePrompt {
    let (mut low, mut high) = (0u32, u32::from(u16::MAX));
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if adjusted_cost(base, base.generic, cost, mid as u16, modifiers)
            .is_ok_and(|total| available.is_none_or(|pool| can_pay(&total, pool)))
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
            base_required: modifiers.has_required_increase().then_some(base.required),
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
    permissions::require_cast_origin(defs, s, actor, id)?;
    let Definition::ReplicateSpell {
        cost,
        timing,
        effect,
        replicate,
    } = &defs[&object.card]
    else {
        return Err(Error::IllegalObject);
    };
    if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, id) {
        return Err(Error::Timing);
    }
    if !spell_target(
        defs,
        s,
        &targeting::Source::spell(defs, s, actor, id),
        effect,
        target,
    ) {
        return Err(Error::Target);
    }
    let wards = targeting::wards(defs, s, actor, [target]);
    let card = object.card.clone();
    let cost_choice = permissions::free(s, actor, id).then_some(CastCostChoice::WithoutManaCost);
    let base = permissions::mana_cost(s, actor, id, cost);
    let modifiers = spell_costs::for_spell(defs, s, actor, id)?;
    let total = adjusted_cost(&base, base.generic, replicate, times, modifiers)?;
    mana_payment::Scope::NoncreatureSpell.spend(defs, s, actor, &total, payment)?;
    let object = casting::move_to_stack(defs, s, actor, id)?;
    let spell = Spell {
        cost_choice,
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
                count: u32::from(times),
            }],
        )?;
    }
    casting::finish_cast(defs, s)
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
            prompt(&base, &extra, no_modifiers, Some(&[0, 3, 0, 5, 0, 0])).maximum,
            2
        );
        assert_eq!(
            prompt(&base, &extra, no_modifiers, Some(&[0, 2, 0, 9, 0, 0])).maximum,
            1
        );
        assert_eq!(total_cost(&base, &extra, u16::MAX), Err(Error::Capacity));
        assert_eq!(
            prompt(
                &ManaCost::default(),
                &ManaCost::default(),
                no_modifiers,
                Some(&[0; 6])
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
            cost_choice: None,
            object: ObjectId(90),
            controller: Player::One,
            kind: SpellKind::ReplicatedTargeted {
                target: Target::Object(ObjectId(91)),
                effect: Effect::Counter,
                replicate_count: 1,
            },
        };
        let trigger = Spell {
            cost_choice: None,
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
