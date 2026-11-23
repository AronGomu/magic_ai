//! Host routing for bounded funding. Search reads only the actor's view and
//! payment projections. Every accepted plan still goes through Game::act.
use mtg_core::game::*;
use mtg_policy::{
    WorkBudget,
    controlled::{
        Choice, Prompt, choose_convoke_payment, choose_delve_payment, choose_escape_exiles,
    },
    generalist::DecisionPolicy,
};

const MAX_ACTIVATIONS: usize = 8;
const MAX_PREVIEWS: usize = 24;
const MAX_ANNOUNCEMENTS: usize = 4;
const MAX_PROTECTION_SOURCES: usize = 2;

pub(crate) fn priority(
    game: &Game<'_>,
    view: &View,
    policy: &mut impl DecisionPolicy,
    pooled: &PriorityPrompt,
    budget: &mut WorkBudget,
) -> Result<Choice, String> {
    let fallback = policy.choose(view, Prompt::Priority(pooled), budget)?;
    if !policy.stages_mana() {
        return Ok(fallback);
    }
    // Finish the ordinary decision before spending optional search work.
    // A typed cast choice can itself decline after inspecting legal targets.
    let fallback = crate::finish_choice(game, view, policy, fallback, budget, false)?;
    let funded = if pooled.mana_sources.is_empty() {
        Ok(None)
    } else {
        match fallback {
            Choice::Action(Action::ActivateArtifactExile { source, .. }) => {
                artifact_return_plan(game, view, policy, source, budget)
            }
            Choice::Action(Action::TapLand { .. } | Action::Pass) => {
                priority_plan(game, view, policy, budget)
            }
            _ => Ok(None),
        }
    };
    let ordinary = match funded {
        Ok(Some(action)) => Choice::Action(action),
        Ok(None) => fallback,
        Err(error) if error == WorkBudget::EXHAUSTED => fallback,
        Err(error) => return Err(error),
    };
    let Choice::Action(cast) = &ordinary else {
        return Ok(ordinary);
    };
    let cast = match cast {
        Action::PayWithManaAbilities { action, .. } => action.as_ref(),
        action => action,
    };
    match with_half_budget(budget, |work| {
        protection_plan(game, view, policy, cast, work)
    }) {
        Ok(Some(action)) => Ok(Choice::Action(action)),
        Ok(None) => Ok(ordinary),
        Err(error) if error == WorkBudget::EXHAUSTED => Ok(ordinary),
        Err(error) => Err(error),
    }
}

// Try funding the return before using the same source's tap-only ability.
fn artifact_return_plan(
    game: &Game<'_>,
    view: &View,
    policy: &mut impl DecisionPolicy,
    source: mtg_core::ObjectId,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    budget.spend(1 + view.state.public_objects.len() as u64)?;
    let Ok(prompt) = game.artifact_return_prompt_for_payment(view.state.actor, source, true) else {
        return Ok(None);
    };
    if prompt.creatures.is_empty() {
        return Ok(None);
    }
    let choice = policy.announce_payment(view, Prompt::ArtifactReturn(&prompt), budget)?;
    match choice {
        Choice::Action(action @ Action::ActivateArtifactReturn { .. }) => {
            plan(game, view, &action, budget)
        }
        _ => Ok(None),
    }
}

fn protection_plan(
    game: &Game<'_>,
    view: &View,
    policy: &impl DecisionPolicy,
    cast: &Action,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    let sources = policy.next_spell_protection(view, cast, budget)?;
    if sources.is_empty() {
        return Ok(None);
    }
    let actor = view.state.actor;
    budget.spend(1 + snapshot_size(view))?;
    let Ok(follow_up) = game.mana_payment_prompt(actor, cast, &[]) else {
        return Ok(None);
    };
    if follow_up.convoke.is_some() {
        return Ok(None);
    }
    for source in sources.into_iter().take(MAX_PROTECTION_SOURCES) {
        budget.spend(1 + view.state.public_objects.len() as u64)?;
        let Ok(activation) = game.tap_ability_prompt_for_payment(actor, source, true) else {
            continue;
        };
        let Some(reservation) = ManaReservation::new(&follow_up.cost, &activation.cost) else {
            continue;
        };
        let action = Action::ActivateTapAbility {
            source,
            payment: [0; 6],
        };
        if let Some(action) = search(game, view, &action, Some(&reservation), budget)? {
            return Ok(Some(action));
        }
    }
    Ok(None)
}

struct ManaReservation {
    total: ManaCost,
    activation_payment: [u16; 6],
}

impl ManaReservation {
    fn new(cast: &ManaCost, activation: &ManaCost) -> Option<Self> {
        // An exact fixed activation payment leaves a provably payable pool
        // for the cast. The ability goes on the stack and spends only its cost.
        if activation.generic != 0 || activation.has_hybrid() || activation.has_phyrexian() {
            return None;
        }
        let mut total = cast.clone();
        for (required, extra) in total.required.iter_mut().zip(activation.required) {
            *required = required.checked_add(extra)?;
        }
        Some(Self {
            total,
            activation_payment: activation.required,
        })
    }
}

fn priority_plan(
    game: &Game<'_>,
    view: &View,
    policy: &mut impl DecisionPolicy,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    let prompt_work = 1 + view.state.public_objects.len() as u64 + view.state.own_hand.len() as u64;
    budget.spend(prompt_work)?;
    let mut staged = game
        .priority_prompt_for_payment(view.state.actor, true)
        .map_err(|e| e.to_string())?;
    for _ in 0..MAX_ANNOUNCEMENTS {
        let choice = policy.announce_payment(view, Prompt::Priority(&staged), budget)?;
        let (selected, list) = match choice {
            Choice::ArtifactReturnSource(id) => {
                staged
                    .artifact_return_sources
                    .retain(|option| option.source != id);
                (id, None)
            }
            Choice::TargetedCast(id) => (id, Some(&mut staged.spells)),
            Choice::ModalCast(id) => (id, Some(&mut staged.modal_spells)),
            Choice::TieredCast(id) => (id, Some(&mut staged.tiered_spells)),
            Choice::SplitCast(id) => (id, Some(&mut staged.split_spells)),
            Choice::DividedDamageCast(id) => (id, Some(&mut staged.divided_damage_spells)),
            Choice::CreatureCast(id) => (id, Some(&mut staged.creature_spells)),
            Choice::SpellCast(id) => (id, Some(&mut staged.untargeted_spells)),
            Choice::EquipSource(id) => (id, Some(&mut staged.equip_sources)),
            Choice::FortifySource(id) => (id, Some(&mut staged.fortify_sources)),
            Choice::ClassSource(id) => (id, Some(&mut staged.class_sources)),
            Choice::SacrificeSource(id) => (id, Some(&mut staged.sacrifice_ability_sources)),
            Choice::TapAbilitySource(id) => (id, Some(&mut staged.tap_ability_sources)),
            Choice::ChannelSource(id) => (id, Some(&mut staged.channel_sources)),
            Choice::NinjutsuSource(id) => (id, Some(&mut staged.ninjutsu_sources)),
            _ => break,
        };
        budget.spend(prompt_work)?;
        let Choice::Action(action) =
            crate::finish_choice(game, view, policy, choice, budget, true)?
        else {
            return Err("policy did not finish its payment announcement".into());
        };
        if let Some(list) = list {
            list.retain(|&id| id != selected);
        }
        if action != Action::Pass
            && let Some(action) = plan(game, view, &action, budget)?
        {
            return Ok(Some(action));
        }
    }
    Ok(None)
}

pub(crate) fn resolution(
    game: &Game<'_>,
    view: &View,
    policy: &mut impl DecisionPolicy,
    prompt: Prompt<'_>,
    budget: &mut WorkBudget,
) -> Result<Choice, String> {
    if let Prompt::Resolution(ResolutionPrompt::CastFromGraveyard { spells, .. }) = prompt {
        let staged = policy.stages_mana();
        let announced = with_half_budget(budget, |work| {
            if !staged {
                return graveyard_plan(game, view, policy, spells, false, work);
            }
            // Spells payable from the current pool, including zero-cost casts,
            // can use the ordinary choice without a funding transaction.
            let actor = view.state.actor;
            work.spend(1 + snapshot_size(view))?;
            let Some(ResolutionPrompt::CastFromGraveyard { spells: pooled, .. }) = game
                .resolution_prompt_for_payment(actor, false)
                .map_err(|error| error.to_string())?
            else {
                return Err("missing graveyard cast window".into());
            };
            if let Some(action) = graveyard_plan(game, view, policy, &pooled, false, work)? {
                return Ok(Some(action));
            }
            graveyard_plan(game, view, policy, spells, true, work)
        });
        return match announced {
            Ok(Some(action)) => Ok(Choice::Action(action)),
            Ok(None) => policy.choose(view, prompt, budget),
            Err(error) if error == WorkBudget::EXHAUSTED => policy.choose(view, prompt, budget),
            Err(error) => Err(error),
        };
    }
    if !policy.stages_mana() {
        return policy.choose(view, prompt, budget);
    }

    let (cost, available, sources, action, decline) = match prompt {
        Prompt::Resolution(ResolutionPrompt::PayMana {
            cost,
            available,
            mana_sources,
            ..
        }) => (
            cost,
            *available,
            mana_sources,
            Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: Some([0; 6]),
                },
            },
            Action::Resolve {
                choice: ResolutionChoice::PayMana { payment: None },
            },
        ),
        Prompt::SiegeCast(p) => (
            &p.cost,
            p.available,
            &p.mana_sources,
            Action::ResolveSiege {
                cast: true,
                payment: [0; 6],
            },
            Action::ResolveSiege {
                cast: false,
                payment: [0; 6],
            },
        ),
        _ => return policy.choose(view, prompt, budget),
    };
    budget.spend(if cost.has_hybrid() { 1024 } else { 6 })?;
    if cost.mana_payment(available).is_some() {
        return policy.choose(view, prompt, budget);
    }
    if sources.is_empty() {
        return Ok(Choice::Action(decline));
    }
    Ok(Choice::Action(
        plan(game, view, &action, budget)?.unwrap_or(decline),
    ))
}

fn graveyard_plan(
    game: &Game<'_>,
    view: &View,
    policy: &mut impl DecisionPolicy,
    spells: &[GraveyardCastOption],
    staged: bool,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    for spell in spells.iter().take(MAX_ANNOUNCEMENTS) {
        budget.spend(1)?;
        let prompt = Prompt::ResolutionCast(&spell.options);
        let choice = if staged {
            policy.announce_payment(view, prompt, budget)?
        } else {
            policy.choose(view, prompt, budget)?
        };
        let Choice::Action(cast) = choice else {
            return Err("policy did not finish the graveyard cast announcement".into());
        };
        if cast == Action::Pass {
            continue;
        }
        let action = Action::Resolve {
            choice: ResolutionChoice::CastFromGraveyard {
                cast: Some(Box::new(cast)),
            },
        };
        if !staged {
            return Ok(Some(action));
        }
        if let Some(funded) = search(game, view, &action, None, budget)? {
            return Ok(Some(funded));
        }
    }
    Ok(None)
}

fn plan(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    with_half_budget(budget, |work| search(game, view, action, None, work))
}

fn with_half_budget<T>(
    budget: &mut WorkBudget,
    f: impl FnOnce(&mut WorkBudget) -> Result<T, String>,
) -> Result<T, String> {
    // Keep work available for normal routing and further announcements if
    // this optional search spends its allotment without finding payment.
    let limit = budget.remaining.div_ceil(2);
    let mut work = WorkBudget { remaining: limit };
    let result = f(&mut work);
    budget.spend(limit - work.remaining)?;
    result
}

fn snapshot_size(view: &View) -> u64 {
    view.state.public_objects.len() as u64
        + view.stack.len() as u64
        + view
            .state
            .library_sizes
            .iter()
            .chain(&view.state.hand_sizes)
            .map(|&count| count as u64)
            .sum::<u64>()
}

fn search(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    reservation: Option<&ManaReservation>,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    let actor = view.state.actor;
    let snapshot_size = snapshot_size(view);
    let mut pending = vec![Vec::new()];
    for attempt in 0..MAX_PREVIEWS {
        let Some(abilities) = pending.pop() else {
            break;
        };
        if budget
            .spend(1 + snapshot_size * (1 + abilities.len() as u64))
            .is_err()
        {
            break;
        }
        let prompt = match game.mana_payment_prompt(actor, action, &abilities) {
            Ok(prompt) => prompt,
            Err(Error::IllegalObject | Error::Payment | Error::Unsupported(_)) => continue,
            Err(error) => return Err(error.to_string()),
        };
        if let Some(convoke) = &prompt.convoke {
            match choose_convoke_payment(convoke, prompt.delve.as_ref(), &prompt.cost, budget) {
                Ok(Some(chosen)) => {
                    let action = action
                        .clone()
                        .with_convoke_payment(chosen.creatures, chosen.exile)
                        .ok_or("announced action cannot pay with convoke")?;
                    return Ok(Some(Action::PayWithManaAbilities {
                        action: Box::new(action),
                        abilities,
                    }));
                }
                Ok(None) => {}
                Err(error) if error == WorkBudget::EXHAUSTED => break,
                Err(error) => return Err(error),
            }
            // Only a sacrifice can provide additional delve cards in this search.
            if prompt.delve.is_some() && abilities.len() < MAX_ACTIVATIONS {
                budget.spend(prompt.mana_sources.len() as u64)?;
                for source in prompt
                    .mana_sources
                    .iter()
                    .rev()
                    .filter(|source| {
                        source.cost == ManaActivationCost::TapSacrifice
                            && source.damage_controller == 0
                    })
                    .take(MAX_PREVIEWS - attempt - 1)
                {
                    if let Some(&mana) = source.choices.first() {
                        let mut next = abilities.clone();
                        next.push(ManaUse {
                            source: source.source,
                            mana,
                        });
                        pending.push(next);
                    }
                }
            }
            continue;
        }
        let escape_exiles = if let Some(escape) = &prompt.escape {
            match choose_escape_exiles(escape, budget) {
                Ok(cards) => cards,
                Err(error) if error == WorkBudget::EXHAUSTED => break,
                Err(error) => return Err(error),
            }
        } else {
            None
        };
        let escape_needs_cards = prompt.escape.is_some() && escape_exiles.is_none();
        let cost = if let Some(delve) = &prompt.delve {
            match choose_delve_payment(delve, &prompt.cost, prompt.available, budget) {
                Ok(Some(chosen)) => {
                    let action = action
                        .clone()
                        .with_delve_exiles(chosen.exile)
                        .and_then(|action| action.with_mana_allocation(chosen.mana))
                        .ok_or("announced action cannot pay with delve")?;
                    return Ok(Some(Action::PayWithManaAbilities {
                        action: Box::new(action),
                        abilities,
                    }));
                }
                Ok(None) => delve.minimum_cost(&prompt.cost),
                Err(error) if error == WorkBudget::EXHAUSTED => break,
                Err(error) => return Err(error),
            }
        } else {
            reservation
                .map_or(&prompt.cost, |reserve| &reserve.total)
                .clone()
        };
        let pooled = prompt.available.into_iter().map(u64::from).sum::<u64>();
        let needed = u64::from(cost.generic)
            + cost
                .required
                .into_iter()
                .chain(cost.hybrid)
                .chain(cost.phyrexian)
                .map(u64::from)
                .sum::<u64>();
        // The ordinary allocation pays every symbol with mana. A partial
        // pool cannot succeed, so reserve the matching budget for real candidates.
        let payment = if prompt.delve.is_none() && !escape_needs_cards && pooled >= needed {
            if budget
                .spend(if cost.has_hybrid() { 1024 } else { 6 })
                .is_err()
            {
                break;
            }
            cost.mana_payment(prompt.available)
        } else {
            None
        };
        if let Some(payment) = payment {
            let payment = reservation.map_or(payment, |reserve| reserve.activation_payment);
            let mut action = action.clone();
            if let Some(cards) = escape_exiles {
                action = action
                    .with_escape_exiles(cards)
                    .ok_or("announced action cannot pay an escape cost")?;
            }
            let action = action
                .with_mana_allocation(payment)
                .ok_or("announced action lacks a mana allocation")?;
            return Ok(Some(Action::PayWithManaAbilities {
                action: Box::new(action),
                abilities,
            }));
        }
        if abilities.len() == MAX_ACTIVATIONS {
            continue;
        }

        // Escape can use a card sacrificed during funding. Otherwise leave
        // destructive sources to human choice. Always avoid damage here.
        // Two source passes, with at most six unique color choices each.
        if budget.spend(8 * prompt.mana_sources.len() as u64).is_err() {
            break;
        }
        let usable = |source: &&ManaPrompt| {
            (source.cost == ManaActivationCost::Tap || escape_needs_cards)
                && source.damage_controller == 0
        };
        let potential = pooled
            + prompt
                .mana_sources
                .iter()
                .filter(usable)
                .map(|source| u64::from(source.amount))
                .sum::<u64>();
        if potential < needed {
            continue;
        }
        let mut candidates = Vec::new();
        let room = MAX_PREVIEWS - attempt - 1;
        let missing_fixed = cost
            .required
            .iter()
            .zip(prompt.available)
            .any(|(&required, available)| required > available);
        let sacrifice = |source: &&ManaPrompt| {
            escape_needs_cards && source.cost == ManaActivationCost::TapSacrifice
        };
        let sources = prompt.mana_sources.iter().filter(usable);
        for source in sources
            .clone()
            .filter(sacrifice)
            .chain(sources.filter(|s| !sacrifice(s)))
        {
            for &mana in &source.choices {
                let color = mana.index();
                if (sacrifice(&source)
                    || !missing_fixed
                    || prompt.available[color] < cost.required[color])
                    && candidates.len() < room
                {
                    candidates.push(ManaUse {
                        source: source.source,
                        mana,
                    });
                }
            }
        }
        // Keep the best descendants and only as many alternatives as we can
        // still visit. All probing happens on private copies.
        pending.drain(..pending.len().saturating_sub(room - candidates.len()));
        pending.extend(candidates.into_iter().rev().map(|use_mana| {
            let mut next = abilities.clone();
            next.push(use_mana);
            next
        }));
    }
    Ok(None)
}
