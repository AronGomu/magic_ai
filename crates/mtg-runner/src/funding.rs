//! Host routing for bounded funding. Search reads only the actor's view and
//! payment projections. Every accepted plan still goes through Game::act.
use mtg_core::game::*;
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, Prompt},
    generalist::DecisionPolicy,
};

const MAX_ACTIVATIONS: usize = 8;
const MAX_PREVIEWS: usize = 24;
const MAX_ANNOUNCEMENTS: usize = 4;

pub(crate) fn priority(
    game: &Game<'_>,
    view: &View,
    policy: &mut impl DecisionPolicy,
    pooled: &PriorityPrompt,
    budget: &mut WorkBudget,
) -> Result<Choice, String> {
    let fallback = policy.choose(view, Prompt::Priority(pooled), budget)?;
    if !policy.stages_mana() || pooled.mana_sources.is_empty() {
        return Ok(fallback);
    }
    // Finish the ordinary decision before spending optional search work.
    // A typed cast choice can itself decline after inspecting legal targets.
    let fallback = crate::finish_choice(game, view, policy, fallback, budget, false)?;
    if !matches!(
        fallback,
        Choice::Action(Action::TapLand { .. } | Action::Pass)
    ) {
        return Ok(fallback);
    }

    match priority_plan(game, view, policy, budget) {
        Ok(Some(action)) => Ok(Choice::Action(action)),
        Ok(None) => Ok(fallback),
        Err(error) if error == WorkBudget::EXHAUSTED => Ok(fallback),
        Err(error) => Err(error),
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
            Choice::TargetedCast(id) => (id, &mut staged.spells),
            Choice::ModalCast(id) => (id, &mut staged.modal_spells),
            Choice::DividedDamageCast(id) => (id, &mut staged.divided_damage_spells),
            Choice::CreatureCast(id) => (id, &mut staged.creature_spells),
            Choice::SpellCast(id) => (id, &mut staged.untargeted_spells),
            Choice::EquipSource(id) => (id, &mut staged.equip_sources),
            Choice::FortifySource(id) => (id, &mut staged.fortify_sources),
            Choice::ClassSource(id) => (id, &mut staged.class_sources),
            Choice::SacrificeSource(id) => (id, &mut staged.sacrifice_ability_sources),
            _ => break,
        };
        budget.spend(prompt_work)?;
        let Choice::Action(action) =
            crate::finish_choice(game, view, policy, choice, budget, true)?
        else {
            return Err("policy did not finish its payment announcement".into());
        };
        list.retain(|&id| id != selected);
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

fn plan(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    // Keep work available for normal routing and further announcements if
    // this optional search spends its allotment without finding payment.
    let limit = budget.remaining.div_ceil(2);
    let mut work = WorkBudget { remaining: limit };
    let result = search(game, view, action, &mut work);
    budget.spend(limit - work.remaining)?;
    result
}

fn search(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    let actor = view.state.actor;
    let snapshot_size = view.state.public_objects.len() as u64
        + view.stack.len() as u64
        + view
            .state
            .library_sizes
            .iter()
            .map(|&n| n as u64)
            .sum::<u64>()
        + view.state.hand_sizes.iter().map(|&n| n as u64).sum::<u64>();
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
        if budget
            .spend(if prompt.cost.has_hybrid() { 1024 } else { 6 })
            .is_err()
        {
            break;
        }
        if let Some(payment) = prompt.cost.mana_payment(prompt.available) {
            let action = action
                .clone()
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

        // Leave destructive or damaging sources to human choice. Fill fixed
        // deficits first, then try permitted colors in engine source order.
        // Two source passes, with at most six unique color choices each.
        if budget.spend(8 * prompt.mana_sources.len() as u64).is_err() {
            break;
        }
        let usable = |source: &&ManaPrompt| {
            source.cost == ManaActivationCost::Tap && source.damage_controller == 0
        };
        let potential = prompt.available.into_iter().map(u64::from).sum::<u64>()
            + prompt
                .mana_sources
                .iter()
                .filter(usable)
                .map(|source| u64::from(source.amount))
                .sum::<u64>();
        let needed = u64::from(prompt.cost.generic)
            + prompt
                .cost
                .required
                .into_iter()
                .chain(prompt.cost.hybrid)
                .chain(prompt.cost.phyrexian)
                .map(u64::from)
                .sum::<u64>();
        if potential < needed {
            continue;
        }
        let mut candidates = Vec::new();
        let room = MAX_PREVIEWS - attempt - 1;
        let missing_fixed = prompt
            .cost
            .required
            .iter()
            .zip(prompt.available)
            .any(|(&required, available)| required > available);
        for source in prompt.mana_sources.iter().filter(usable) {
            for &mana in &source.choices {
                let color = mana.index();
                if (!missing_fixed || prompt.available[color] < prompt.cost.required[color])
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
