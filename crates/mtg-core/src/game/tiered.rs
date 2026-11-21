//! The mandatory mode and additional mana cost of an untargeted tiered spell.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TieredMode {
    pub name: String,
    pub additional_generic: u16,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TieredOption {
    pub index: usize,
    pub mode: TieredMode,
    pub cost: ManaCost,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TieredCastPrompt {
    pub actor: Player,
    pub spell: ObjectId,
    pub available: [u16; 6],
    pub modes: Vec<TieredOption>,
}

impl Game<'_> {
    pub fn tiered_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<TieredCastPrompt, Error> {
        self.require_priority(actor)?;
        self.tiered_prompt_in_window(actor, spell, staged)
    }

    pub(super) fn tiered_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<TieredCastPrompt, Error> {
        let s = &self.snapshot;
        let (base, modifiers, modes) = terms(self.definitions, s, actor, spell)?;
        let available = mana_payment::Scope::NoncreatureSpell.available(s, actor);
        let modes: Vec<_> = modes
            .iter()
            .enumerate()
            .filter_map(|(index, mode)| {
                let cost = modifiers
                    .apply_with_additional_generic(&base, mode.additional_generic)
                    .ok()?;
                (staged || can_pay(&cost, &available)).then(|| TieredOption {
                    index,
                    mode: mode.clone(),
                    cost,
                })
            })
            .collect();
        if modes.is_empty() {
            return Err(Error::Payment);
        }
        Ok(TieredCastPrompt {
            actor,
            spell,
            available,
            modes,
        })
    }
}

fn terms<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<(ManaCost, SpellCostModifiers, &'a [TieredMode]), Error> {
    permissions::require_cast_origin(defs, s, actor, spell).map_err(|error| match error {
        Error::Object => Error::IllegalObject,
        other => other,
    })?;
    let Definition::TieredSpell {
        cost,
        timing,
        modes,
    } = &defs[&s.state.objects[&spell].card]
    else {
        return Err(Error::IllegalObject);
    };
    if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
        return Err(Error::Timing);
    }
    Ok((
        permissions::mana_cost(s, actor, spell, cost),
        spell_costs::for_spell(defs, s, actor, spell)?,
        modes,
    ))
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    mode: usize,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let (base, modifiers, modes) = terms(defs, s, actor, spell)?;
    let selected = modes.get(mode).ok_or(Error::Mode)?;
    let cost = modifiers.apply_with_additional_generic(&base, selected.additional_generic)?;
    let cost_choice = permissions::free(s, actor, spell).then_some(CastCostChoice::WithoutManaCost);
    mana_payment::Scope::NoncreatureSpell.spend(defs, s, actor, &cost, payment)?;
    let object = casting::move_to_stack(defs, s, actor, spell)?;
    targeting::stack(
        s,
        Spell {
            object,
            controller: actor,
            kind: SpellKind::Tiered {
                mode,
                name: selected.name.clone(),
                instructions: selected.instructions.clone(),
            },
            cost_choice,
        },
        vec![],
    )?;
    triggers::spell_cast(defs, s, actor, object)?;
    casting::finish_cast(defs, s)
}
