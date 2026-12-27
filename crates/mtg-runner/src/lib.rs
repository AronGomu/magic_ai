//! Bounded development self-play over controlled fixtures, not certified decks.
mod funding;
pub mod gauntlet;
pub mod matches;
mod recording;
mod seeded;
pub mod session;
use mtg_core::game::Game;
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, Prompt},
    generalist::{DecisionPolicy, GeneralistPolicy},
};
use mtg_replay::rules::{Case, Decision, Flow, Recording};

/// Select through the ordinary host routing, then validate/apply the action.
pub fn policy_step(
    game: &mut Game<'_>,
    policy: &mut impl DecisionPolicy,
    budget: &mut WorkBudget,
) -> Result<Decision, String> {
    let decision = choose_decision(game, policy, budget)?;
    game.act(decision.actor, &decision.action)
        .map_err(|e| e.to_string())?;
    Ok(decision)
}

/// Host routing reads the game; the policy sees only the decision actor's view
/// and engine-generated prompts. Selection may update policy bookkeeping and
/// consume work, but cannot mutate the game. The caller must apply the returned
/// decision through `Game::act`; selection alone does not establish legality.
pub fn choose_decision(
    game: &Game<'_>,
    policy: &mut impl DecisionPolicy,
    budget: &mut WorkBudget,
) -> Result<Decision, String> {
    let actor = game.decision_actor().ok_or("game has no decision actor")?;
    let view = game.observe(actor);
    let choice = if let Some(p) = game.replacement_prompt(actor).map_err(|e| e.to_string())? {
        policy.choose(&view, Prompt::Replacement(&p), budget)?
    } else if let Some(p) = game.legend_prompt(actor).map_err(|e| e.to_string())? {
        policy.choose(&view, Prompt::Legend(&p), budget)?
    } else if let Some(p) = game.opening_prompt(actor).map_err(|e| e.to_string())? {
        policy.choose(&view, Prompt::Opening(&p), budget)?
    } else if let Some(p) = game
        .trigger_target_prompt(actor)
        .map_err(|e| e.to_string())?
    {
        policy.choose(&view, Prompt::TriggerTarget(&p), budget)?
    } else if let Some(p) = game.trigger_prompt(actor).map_err(|e| e.to_string())? {
        policy.choose(&view, Prompt::Triggers(&p), budget)?
    } else if let Some(p) = game.siege_cast_prompt(actor).map_err(|e| e.to_string())? {
        funding::resolution(game, &view, policy, Prompt::SiegeCast(&p), budget)?
    } else if let Some(p) = game
        .resolution_prompt_for_payment(actor, policy.stages_mana())
        .map_err(|e| e.to_string())?
    {
        funding::resolution(game, &view, policy, Prompt::Resolution(&p), budget)?
    } else if let Some(p) = game.turn_prompt(actor).map_err(|e| e.to_string())? {
        policy.choose(&view, Prompt::Turn(&p), budget)?
    } else {
        let p = game.priority_prompt(actor).map_err(|e| e.to_string())?;
        funding::priority(game, &view, policy, &p, budget)?
    };
    let choice = finish_choice(game, &view, policy, choice, budget, false)?;
    let Choice::Action(action) = choice else {
        return Err("policy did not finish selecting an action".into());
    };
    Ok(Decision { actor, action })
}

pub(crate) struct OrdinaryCostCheck {
    pub(crate) cost: mtg_core::game::ManaCost,
    pub(crate) available: [u16; 6],
}

fn finish_choice(
    game: &Game<'_>,
    view: &mtg_core::game::View,
    policy: &mut impl DecisionPolicy,
    choice: Choice,
    budget: &mut WorkBudget,
    announce: bool,
) -> Result<Choice, String> {
    Ok(finish_choice_with_cost(game, view, policy, choice, budget, announce)?.0)
}

fn finish_choice_with_cost(
    game: &Game<'_>,
    view: &mtg_core::game::View,
    policy: &mut impl DecisionPolicy,
    choice: Choice,
    budget: &mut WorkBudget,
    announce: bool,
) -> Result<(Choice, Option<OrdinaryCostCheck>), String> {
    let actor = view.state.actor;
    let mut choose = |prompt: Prompt<'_>, budget: &mut WorkBudget| {
        if announce {
            policy.announce_payment(view, prompt, budget)
        } else {
            policy.choose(view, prompt, budget)
        }
    };
    let choice = match choice {
        Choice::ModalCast(id) => choose(
            Prompt::Modal(
                &game
                    .modal_prompt_for_payment(actor, id, announce)
                    .map_err(|e| e.to_string())?,
            ),
            budget,
        )?,
        other => other,
    };
    Ok(match choice {
        Choice::DividedDamageCast(id) => (
            choose(
                Prompt::DividedDamage(
                    &game
                        .divided_damage_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::ModeCast { spell, mode } => (
            choose(
                Prompt::ModeCast {
                    mode,
                    cast: &game
                        .mode_cast_prompt_for_payment(actor, spell, mode, announce)
                        .map_err(|e| e.to_string())?,
                },
                budget,
            )?,
            None,
        ),
        Choice::TieredCast(id) => (
            choose(
                Prompt::TieredCast(
                    &game
                        .tiered_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::SplitCast(id) => (
            choose(
                Prompt::SplitCast(
                    &game
                        .split_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::ClassSource(id) => (
            choose(
                Prompt::ClassLevel(
                    &game
                        .class_level_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::EquipSource(id) => (
            choose(
                Prompt::Equip(
                    &game
                        .equip_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::FortifySource(id) => (
            choose(
                Prompt::Fortify(
                    &game
                        .fortify_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::SacrificeSource(id) => (
            choose(
                Prompt::SacrificeActivation(
                    &game
                        .sacrifice_activation_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::ChannelSource(id) => (
            choose(
                Prompt::ChannelActivation(
                    &game
                        .channel_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::NinjutsuSource(id) => (
            choose(
                Prompt::Ninjutsu(
                    &game
                        .ninjutsu_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::ArtifactSource(id) => (
            choose(
                Prompt::ArtifactActivation(
                    &game
                        .artifact_activation_prompt(actor, id)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::ArtifactReturnSource(id) => (
            choose(
                Prompt::ArtifactReturn(
                    &game
                        .artifact_return_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::TapAbilitySource(id) => (
            choose(
                Prompt::TapActivation(
                    &game
                        .tap_ability_prompt_for_payment(actor, id, announce)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::CrewSource(id) => (
            choose(
                Prompt::Crew(&game.crew_prompt(actor, id).map_err(|e| e.to_string())?),
                budget,
            )?,
            None,
        ),
        Choice::AbilitySource(id) => (
            choose(
                Prompt::Activation(
                    &game
                        .activation_prompt(actor, id)
                        .map_err(|e| e.to_string())?,
                ),
                budget,
            )?,
            None,
        ),
        Choice::ManaSource(id) => (
            choose(
                Prompt::Mana(&game.mana_prompt(actor, id).map_err(|e| e.to_string())?),
                budget,
            )?,
            None,
        ),
        Choice::TargetedCast(id) => {
            let prompt = game
                .cast_prompt_for_payment(actor, id, announce)
                .map_err(|e| e.to_string())?;
            let cost_check = (prompt.kicker.is_none()
                && prompt.discard_or_life.is_none()
                && prompt.phyrexian.is_none()
                && prompt.alternative.is_none()
                && prompt.replicate.is_none()
                && prompt.target_costs.is_empty())
            .then(|| OrdinaryCostCheck {
                cost: prompt.cost.clone(),
                available: prompt.available,
            });
            (choose(Prompt::TargetedCast(&prompt), budget)?, cost_check)
        }
        Choice::CreatureCast(id) => {
            let prompt = game
                .creature_cast_prompt_for_payment(actor, id, announce)
                .map_err(|e| e.to_string())?;
            let cost_check = (prompt.convoke.is_none()
                && prompt.delve.is_none()
                && prompt.escape.is_none()
                && prompt.alternative.is_none()
                && prompt.x.is_none())
            .then(|| OrdinaryCostCheck {
                cost: prompt.cost.clone(),
                available: prompt.available,
            });
            (choose(Prompt::CreatureCast(&prompt), budget)?, cost_check)
        }
        Choice::SpellCast(id) => {
            let prompt = game
                .spell_cast_prompt_for_payment(actor, id, announce)
                .map_err(|e| e.to_string())?;
            let cost_check = (prompt.convoke.is_none()
                && prompt.delve.is_none()
                && prompt.escape.is_none()
                && prompt.alternative.is_none()
                && prompt.x.is_none())
            .then(|| OrdinaryCostCheck {
                cost: prompt.cost.clone(),
                available: prompt.available,
            });
            (choose(Prompt::SpellCast(&prompt), budget)?, cost_check)
        }
        action => (action, None),
    })
}

/// Replaces a fixture's scripted choices with bounded autonomous decisions.
/// The resulting replay proves reproducibility, not independent rules correctness.
pub fn self_play(
    case: Case,
    definitions: &mtg_core::game::Definitions,
    max_decisions: usize,
    work_per_decision: u64,
) -> Result<Recording, String> {
    let game = match (case.flow, &case.setup, &case.opening) {
        (Flow::Turns, Some(s), None) => {
            Game::with_turns_and_random(definitions, s, &case.random_outcomes)
        }
        (Flow::Opening, None, Some(s)) => Game::start(definitions, s),
        _ => return Err("self-play requires a Turns or Opening fixture".into()),
    }
    .map_err(|e| e.to_string())?;
    finish_self_play(
        case,
        definitions,
        game,
        max_decisions,
        work_per_decision,
        false,
    )
}

/// Explore an opening game with a separate seeded game stream, then bind every
/// generated outcome into an ordinary explicit-tape recording. This remains a
/// development fixture entry point, not a deck qualification bypass for real play.
pub fn self_play_seeded(
    case: Case,
    definitions: &mtg_core::game::Definitions,
    seed: u64,
    max_decisions: usize,
    work_per_decision: u64,
) -> Result<Recording, String> {
    if case.flow != Flow::Opening || case.setup.is_some() || !case.random_outcomes.is_empty() {
        return Err(
            "seeded self-play requires an Opening fixture without explicit outcomes".into(),
        );
    }
    let opening = case
        .opening
        .as_ref()
        .ok_or("seeded self-play requires opening decks")?;
    let game = Game::start_seeded(definitions, opening, seed).map_err(|e| e.to_string())?;
    finish_self_play(
        case,
        definitions,
        game,
        max_decisions,
        work_per_decision,
        true,
    )
}

fn finish_self_play(
    case: Case,
    definitions: &mtg_core::game::Definitions,
    mut game: Game<'_>,
    max_decisions: usize,
    work_per_decision: u64,
    export_random: bool,
) -> Result<Recording, String> {
    let mut log = recording::GameLog::new(case, &game)?;
    let mut policy = GeneralistPolicy::new(definitions);
    while game.decision_actor().is_some() {
        if log.len() == max_decisions {
            return Err(format!(
                "self-play decision limit exhausted after {} decisions; no game result",
                log.len()
            ));
        }
        let index = log.len();
        let actor = game.decision_actor();
        let decision = policy_step(
            &mut game,
            &mut policy,
            &mut WorkBudget {
                remaining: work_per_decision,
            },
        )
        .map_err(|e| format!("self-play decision {index}, actor {actor:?}: {e}"))?;
        log.push(decision, &game)?;
    }
    log.finish(&game, definitions, export_random, false)
}
