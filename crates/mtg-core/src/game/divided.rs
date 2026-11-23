//! Incremental spell selection followed by a bounded list of targets/amounts.
//! No enumeration of target subsets or damage partitions; payment commits atomically.
use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageAllocation {
    pub target: ObjectId,
    pub amount: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DividedDamagePrompt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phyrexian: Option<PhyrexianPrompt>,
    #[serde(default, skip_serializing_if = "ManaCost::is_zero")]
    pub alternative_mana: ManaCost,
    pub actor: Player,
    pub spell: ObjectId,
    pub candidates: Vec<ObjectId>,
    pub total_damage: u16,
    pub minimum_targets: u16,
    pub maximum_targets: usize,
    pub cost: ManaCost,
    pub available: [u16; 6],
    pub mana_payable: bool,
    pub alternative: Option<AlternativePrompt>,
}
fn definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<&'a Definition, Error> {
    let object = s.state.objects.get(&spell).ok_or(Error::Object)?;
    permissions::require_cast_origin(defs, s, actor, spell)?;
    let definition = &defs[&object.card];
    let Definition::DividedCreatureDamage {
        timing,
        amount,
        minimum_targets,
        ..
    } = definition
    else {
        return Err(Error::IllegalObject);
    };
    if *amount == 0 || minimum_targets > amount {
        return Err(Error::Unsupported(
            "invalid divided damage definition".into(),
        ));
    }
    if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
        return Err(Error::Timing);
    }
    Ok(definition)
}
impl Game<'_> {
    pub fn divided_damage_prompt(
        &self,
        actor: Player,
        spell: ObjectId,
    ) -> Result<DividedDamagePrompt, Error> {
        self.divided_damage_prompt_for_payment(actor, spell, false)
    }

    pub fn divided_damage_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<DividedDamagePrompt, Error> {
        self.require_priority(actor)?;
        self.divided_damage_prompt_in_window(actor, spell, staged)
    }

    pub(super) fn divided_damage_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<DividedDamagePrompt, Error> {
        let s = &self.snapshot;
        let Definition::DividedCreatureDamage {
            cost,
            amount,
            minimum_targets,
            alternative,
            ..
        } = definition(self.definitions, s, actor, spell)?
        else {
            unreachable!()
        };
        let available = mana_payment::Scope::NoncreatureSpell.available(s, actor);
        let modifiers = spell_costs::for_spell(self.definitions, s, actor, spell)?;
        let cost = modifiers.apply(&permissions::mana_cost(s, actor, spell, cost))?;
        let alternative_mana = alternative.as_ref().map_or_else(
            || Ok(ManaCost::default()),
            |cost| modifiers.apply(&cost.mana_cost()),
        )?;
        let mana_payable = can_pay(&cost, &available);
        let phyrexian = phyrexian::prompt(
            &cost,
            (!staged).then_some(available),
            life::payable(self.definitions, s, actor),
        );
        let alternative = alternative
            .as_ref()
            .and_then(|c| casting::alternative_prompt(self.definitions, s, actor, spell, c))
            .filter(|_| staged || can_pay(&alternative_mana, &available));
        if !staged && !mana_payable && alternative.is_none() && phyrexian.is_none() {
            return Err(Error::Payment);
        }
        let candidates: Vec<_> = s
            .state
            .objects
            .keys()
            .copied()
            .filter(|id| {
                spell_target(
                    self.definitions,
                    s,
                    &targeting::Source::spell(self.definitions, s, actor, spell),
                    &Effect::DamageCreature { amount: *amount },
                    Target::Object(*id),
                )
            })
            .collect();
        if candidates.len() < usize::from(*minimum_targets) {
            return Err(Error::Target);
        }
        Ok(DividedDamagePrompt {
            phyrexian,
            alternative_mana,
            actor,
            spell,
            total_damage: *amount,
            minimum_targets: *minimum_targets,
            maximum_targets: candidates.len().min(usize::from(*amount)),
            candidates,
            cost: cost.clone(),
            available,
            mana_payable,
            alternative,
        })
    }
}
pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    assignments: &[DamageAllocation],
    payment: &CastPayment,
) -> Result<(), Error> {
    let Definition::DividedCreatureDamage {
        cost,
        amount,
        minimum_targets,
        alternative,
        ..
    } = definition(defs, s, actor, spell)?
    else {
        unreachable!()
    };
    validate(assignments, *amount, *minimum_targets, |target| {
        spell_target(
            defs,
            s,
            &targeting::Source::spell(defs, s, actor, spell),
            &Effect::DamageCreature { amount: *amount },
            Target::Object(target),
        )
    })?;
    let wards = targeting::wards(
        defs,
        s,
        actor,
        assignments.iter().map(|a| Target::Object(a.target)),
    );
    let cost_choice =
        casting::pay_cost(defs, s, actor, spell, cost, alternative.as_ref(), payment)?;
    let object = casting::move_to_stack(defs, s, actor, spell)?;
    targeting::stack(
        s,
        Spell {
            cost_choice,
            object,
            controller: actor,
            kind: SpellKind::DividedCreatureDamage {
                assignments: assignments.to_vec(),
            },
        },
        wards,
    )?;
    triggers::spell_cast(defs, s, actor, object)?;
    casting::finish_cast(defs, s)
}
pub(super) fn validate(
    assignments: &[DamageAllocation],
    amount: u16,
    minimum_targets: u16,
    legal: impl Fn(ObjectId) -> bool,
) -> Result<(), Error> {
    if assignments.len() < usize::from(minimum_targets) || assignments.len() > usize::from(amount) {
        return Err(Error::Choice);
    }
    let mut seen = BTreeSet::new();
    let mut sum = 0u32;
    for assignment in assignments {
        if assignment.amount == 0 {
            return Err(Error::Choice);
        }
        if !seen.insert(assignment.target) || !legal(assignment.target) {
            return Err(Error::Target);
        }
        sum += u32::from(assignment.amount);
    }
    // "Any number" permits zero targets. Otherwise every point is allocated when announced.
    if !assignments.is_empty() && sum != u32::from(amount) {
        return Err(Error::Choice);
    }
    Ok(())
}

pub(super) fn resolve(
    defs: &Definitions,
    s: &mut Snapshot,
    source: &targeting::Source,
    damage_source: &prevention::Source,
    assignments: &[DamageAllocation],
    effect: &Effect,
) -> Result<(), Error> {
    // Resolve only against still-legal original identities. No redistribution.
    // The caller performs SBAs after all assignments and spell cleanup, not between targets.
    let events: Vec<_> = assignments
        .iter()
        .filter(|assignment| {
            spell_target(defs, s, source, effect, Target::Object(assignment.target))
        })
        .map(|assignment| prevention::Damage {
            source: damage_source,
            target: Target::Object(assignment.target),
            amount: u32::from(assignment.amount),
        })
        .collect();
    deal_damage_batch(defs, s, &events)?;
    Ok(())
}
