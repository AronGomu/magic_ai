//! Host routing for bounded funding. Search reads only the actor's view and
//! payment projections. Every accepted plan still goes through Game::act.
use mtg_core::{ObjectId, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{
        Choice, Prompt, choose_convoke_payment, choose_delve_payment, choose_escape_exiles,
    },
    generalist::DecisionPolicy,
};
use std::collections::{BTreeSet, VecDeque};

const MAX_ACTIVATIONS: usize = 8;
const MAX_PREVIEWS: usize = 24;
const MAX_ANNOUNCEMENTS: usize = 4;
const MAX_PROTECTION_SOURCES: usize = 2;
const MAX_IN_MEMORY_STEPS: usize = 256;

const ALL_MANA: [Mana; 6] = [
    Mana::White,
    Mana::Blue,
    Mana::Black,
    Mana::Red,
    Mana::Green,
    Mana::Colorless,
];

#[cfg(test)]
std::thread_local! {
    static TEST_PREVIEW_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn record_preview_call() {
    TEST_PREVIEW_CALLS.with(|calls| calls.set(calls.get() + 1));
}

#[cfg(not(test))]
fn record_preview_call() {}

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
    source: ObjectId,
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

fn has_staged_announcements(staged: &PriorityPrompt) -> bool {
    staged
        .artifact_return_sources
        .iter()
        .any(|option| option.creature_count > 0)
        || !staged.spells.is_empty()
        || !staged.modal_spells.is_empty()
        || !staged.tiered_spells.is_empty()
        || !staged.split_spells.is_empty()
        || !staged.divided_damage_spells.is_empty()
        || !staged.creature_spells.is_empty()
        || !staged.untargeted_spells.is_empty()
        || !staged.equip_sources.is_empty()
        || !staged.fortify_sources.is_empty()
        || !staged.class_sources.is_empty()
        || !staged.sacrifice_ability_sources.is_empty()
        || !staged.tap_ability_sources.is_empty()
        || !staged.channel_sources.is_empty()
        || !staged.ninjutsu_sources.is_empty()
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
    let mut cached_ordinary_groups: Option<Vec<TapGroup>> = None;
    for _ in 0..MAX_ANNOUNCEMENTS {
        if !has_staged_announcements(&staged) {
            break;
        }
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
        let (Choice::Action(action), cost_check) =
            crate::finish_choice_with_cost(game, view, policy, choice, budget, true)?
        else {
            return Err("policy did not finish its payment announcement".into());
        };
        if let Some(list) = list {
            list.retain(|&id| id != selected);
        }
        if action == Action::Pass {
            continue;
        }
        let is_ordinary_cast = matches!(
            action,
            Action::CastCreature { .. } | Action::CastSpell { .. } | Action::Cast { .. }
        );
        if is_ordinary_cast
            && let Some(check) = &cost_check
            && let Some(groups) = cached_ordinary_groups.as_ref()
        {
            budget.spend(1 + groups.len() as u64)?;
            let Ok(norm_cost) = check.cost.mana_payment_cost([0; 5]) else {
                continue;
            };
            if !is_mana_feasible(check.available, &norm_cost, groups, MAX_ACTIVATIONS) {
                continue;
            }
        }
        let cache_slot = if is_ordinary_cast && cost_check.is_some() {
            Some(&mut cached_ordinary_groups)
        } else {
            None
        };
        if let Some(action) = plan_with_cache(game, view, &action, cache_slot, budget)? {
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
    plan_with_cache(game, view, action, None, budget)
}

fn plan_with_cache(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    ordinary_groups_cache: Option<&mut Option<Vec<TapGroup>>>,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    with_half_budget(budget, |work| {
        search_with_cache(game, view, action, None, ordinary_groups_cache, work)
    })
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

fn choices_mask(choices: &[Mana]) -> u8 {
    choices
        .iter()
        .fold(0u8, |mask, mana| mask | (1u8 << mana.index()))
}

#[derive(Clone)]
struct TapGroup {
    mask: u8,
    amount: u16,
    sources: Vec<ObjectId>,
    used: usize,
}

impl TapGroup {
    fn remaining(&self) -> usize {
        self.sources.len() - self.used
    }

    fn next_source(&self) -> Option<ObjectId> {
        self.sources.get(self.used).copied()
    }
}

fn group_tap_sources<'a>(sources: impl Iterator<Item = &'a ManaPrompt>) -> Vec<TapGroup> {
    let mut groups: Vec<TapGroup> = Vec::new();
    for source in sources {
        let mask = choices_mask(&source.choices);
        if mask == 0 || source.amount == 0 {
            continue;
        }
        if let Some(group) = groups
            .iter_mut()
            .find(|g| g.mask == mask && g.amount == source.amount)
        {
            group.sources.push(source.source);
        } else {
            groups.push(TapGroup {
                mask,
                amount: source.amount,
                sources: vec![source.source],
                used: 0,
            });
        }
    }
    groups
}

/// Upper bound on extra mana producible from at most `max_uses` remaining sources
/// whose choices intersect `color_filter_mask`. Exact when all amounts equal 1.
fn max_mana_from_groups(groups: &[TapGroup], max_uses: usize, color_filter_mask: u8) -> u32 {
    if max_uses == 0 {
        return 0;
    }
    let mut all_unit = true;
    let mut unit_count = 0usize;
    for group in groups {
        let rem = group.remaining();
        if rem == 0 || (group.mask & color_filter_mask) == 0 {
            continue;
        }
        if group.amount != 1 {
            all_unit = false;
            break;
        }
        unit_count = unit_count.saturating_add(rem);
    }
    if all_unit {
        return unit_count.min(max_uses) as u32;
    }
    let mut by_amount: Vec<(u16, usize)> = groups
        .iter()
        .filter_map(|g| {
            let rem = g.remaining();
            (rem > 0 && (g.mask & color_filter_mask) != 0).then_some((g.amount, rem))
        })
        .collect();
    by_amount.sort_unstable_by_key(|a| std::cmp::Reverse(a.0));
    let mut rem_uses = max_uses;
    let mut total = 0u32;
    for (amount, count) in by_amount {
        let take = rem_uses.min(count);
        total = total.saturating_add((take as u32).saturating_mul(u32::from(amount)));
        rem_uses -= take;
        if rem_uses == 0 {
            break;
        }
    }
    total
}

#[derive(Clone, Copy)]
struct FlowEdge {
    to: usize,
    rev: usize,
    cap: u32,
}

fn add_flow_edge(adj: &mut [Vec<FlowEdge>], from: usize, to: usize, cap: u32) {
    if cap == 0 {
        return;
    }
    let rev_from = adj[to].len();
    let rev_to = adj[from].len();
    adj[from].push(FlowEdge {
        to,
        rev: rev_from,
        cap,
    });
    adj[to].push(FlowEdge {
        to: from,
        rev: rev_to,
        cap: 0,
    });
}

fn max_flow(adj: &mut [Vec<FlowEdge>], src: usize, sink: usize) -> u32 {
    let n = adj.len();
    let mut total = 0u32;
    let mut parent = vec![(usize::MAX, 0usize); n];
    let mut queue = VecDeque::with_capacity(n);
    loop {
        parent.fill((usize::MAX, 0));
        parent[src] = (src, 0);
        queue.clear();
        queue.push_back(src);
        while let Some(u) = queue.pop_front() {
            if u == sink {
                break;
            }
            for (ei, edge) in adj[u].iter().enumerate() {
                if edge.cap > 0 && parent[edge.to].0 == usize::MAX {
                    parent[edge.to] = (u, ei);
                    queue.push_back(edge.to);
                }
            }
        }
        if parent[sink].0 == usize::MAX {
            return total;
        }
        let mut push = u32::MAX;
        let mut v = sink;
        while v != src {
            let (u, ei) = parent[v];
            push = push.min(adj[u][ei].cap);
            v = u;
        }
        let mut v = sink;
        while v != src {
            let (u, ei) = parent[v];
            let rev = adj[u][ei].rev;
            adj[u][ei].cap -= push;
            adj[v][rev].cap += push;
            v = u;
        }
        total += push;
    }
}

/// Sound color + hybrid + generic + activation-limit feasibility check.
/// Exact when all remaining sources produce 1 mana; a sound upper bound when
/// some sources produce >= 2 mana (never rejects a playable plan).
fn is_mana_feasible(
    available: [u16; 6],
    norm_cost: &ManaCost,
    groups: &[TapGroup],
    max_uses: usize,
) -> bool {
    let req_sum: u32 = norm_cost.required.into_iter().map(u32::from).sum();
    let hyb_sum: u32 = norm_cost.hybrid.into_iter().map(u32::from).sum();
    let req_and_hyb = req_sum + hyb_sum;
    let total_needed = u32::from(norm_cost.generic) + req_and_hyb;
    let avail_sum: u32 = available.into_iter().map(u32::from).sum();

    if max_uses == 0 {
        return avail_sum >= total_needed && norm_cost.mana_payment(available).is_some();
    }

    let max_added = max_mana_from_groups(groups, max_uses, 0x3F);
    if avail_sum.saturating_add(max_added) < total_needed {
        return false;
    }

    let mut relevant_mask = 0u8;
    for (color, (&required, avail)) in norm_cost.required.iter().zip(available).enumerate() {
        if required > 0 {
            relevant_mask |= 1u8 << color;
            if required > avail {
                let cap_c = max_mana_from_groups(groups, max_uses, 1u8 << color);
                if u32::from(avail).saturating_add(cap_c) < u32::from(required) {
                    return false;
                }
            }
        }
    }
    if req_and_hyb == 0 {
        return true;
    }

    let mut active_hybrids: Vec<(usize, usize, u32)> = Vec::new();
    for (i, (a, b)) in HYBRID_COLORS.into_iter().enumerate() {
        let count = u32::from(norm_cost.hybrid[i]);
        if count > 0 {
            let pair_mask = (1u8 << a) | (1u8 << b);
            relevant_mask |= pair_mask;
            let pair_need =
                u32::from(norm_cost.required[a]) + u32::from(norm_cost.required[b]) + count;
            let pair_avail = u32::from(available[a]) + u32::from(available[b]);
            if pair_avail < pair_need {
                let cap_pair = max_mana_from_groups(groups, max_uses, pair_mask);
                if pair_avail.saturating_add(cap_pair) < pair_need {
                    return false;
                }
            }
            active_hybrids.push((a, b, count));
        }
    }

    // Merge source groups by their projection onto relevant colors so the flow
    // network stays tiny regardless of total land count.
    let mut merged: Vec<(u8, u32)> = Vec::new();
    for group in groups {
        let rem = group.remaining();
        let proj = group.mask & relevant_mask;
        if rem == 0 || proj == 0 {
            continue;
        }
        let cap = (rem.min(max_uses) as u32).saturating_mul(u32::from(group.amount));
        if let Some((_, existing)) = merged.iter_mut().find(|(mask, _)| *mask == proj) {
            *existing = existing.saturating_add(cap).min(max_added);
        } else {
            merged.push((proj, cap.min(max_added)));
        }
    }

    const SRC: usize = 0;
    const SOURCES_CAP: usize = 1;
    const COLOR_BASE: usize = 2;
    const SINK: usize = 8;
    let hyb_base = SINK + 1;
    let group_base = hyb_base + active_hybrids.len();
    let node_count = group_base + merged.len();
    let mut adj = vec![Vec::new(); node_count];

    for (color, &avail) in available.iter().enumerate() {
        if avail > 0 && (relevant_mask & (1u8 << color)) != 0 {
            add_flow_edge(&mut adj, SRC, COLOR_BASE + color, u32::from(avail));
        }
    }
    add_flow_edge(&mut adj, SRC, SOURCES_CAP, max_added);

    for (gi, &(proj_mask, cap)) in merged.iter().enumerate() {
        let g_node = group_base + gi;
        add_flow_edge(&mut adj, SOURCES_CAP, g_node, cap);
        for color in 0..6 {
            if (proj_mask & (1u8 << color)) != 0 {
                add_flow_edge(&mut adj, g_node, COLOR_BASE + color, cap);
            }
        }
    }
    for (color, &required) in norm_cost.required.iter().enumerate() {
        if required > 0 {
            add_flow_edge(&mut adj, COLOR_BASE + color, SINK, u32::from(required));
        }
    }
    for (hi, &(a, b, count)) in active_hybrids.iter().enumerate() {
        let h_node = hyb_base + hi;
        add_flow_edge(&mut adj, COLOR_BASE + a, h_node, count);
        add_flow_edge(&mut adj, COLOR_BASE + b, h_node, count);
        add_flow_edge(&mut adj, h_node, SINK, count);
    }

    max_flow(&mut adj, SRC, SINK) == req_and_hyb
}

enum DirectSolve {
    Solved(Vec<ManaUse>),
    Infeasible,
    Fallback,
}

fn solve_ordinary_in_memory(
    available: [u16; 6],
    norm_cost: &ManaCost,
    groups: &mut [TapGroup],
    max_uses: usize,
    budget: &mut WorkBudget,
) -> Result<DirectSolve, String> {
    budget.spend(1 + groups.len() as u64)?;
    if !is_mana_feasible(available, norm_cost, groups, max_uses) {
        return Ok(DirectSolve::Infeasible);
    }
    let total_needed = u32::from(norm_cost.generic)
        + norm_cost
            .required
            .into_iter()
            .chain(norm_cost.hybrid)
            .map(u32::from)
            .sum::<u32>();
    let mut chosen = Vec::with_capacity(max_uses);
    let mut steps_left = MAX_IN_MEMORY_STEPS;
    dfs_ordinary_in_memory(
        available,
        norm_cost,
        total_needed,
        groups,
        max_uses,
        &mut chosen,
        &mut steps_left,
        budget,
    )
}

#[allow(clippy::too_many_arguments)]
fn dfs_ordinary_in_memory(
    available: [u16; 6],
    norm_cost: &ManaCost,
    total_needed: u32,
    groups: &mut [TapGroup],
    max_uses: usize,
    chosen: &mut Vec<ManaUse>,
    steps_left: &mut usize,
    budget: &mut WorkBudget,
) -> Result<DirectSolve, String> {
    if *steps_left == 0 {
        return Ok(DirectSolve::Fallback);
    }
    *steps_left -= 1;
    budget.spend(1)?;

    let mut active: Vec<(ObjectId, usize)> = groups
        .iter()
        .enumerate()
        .filter_map(|(idx, g)| g.next_source().map(|id| (id, idx)))
        .collect();
    active.sort_unstable_by_key(|&(id, _)| id);

    let missing_required = norm_cost
        .required
        .iter()
        .zip(available)
        .any(|(&required, avail)| required > avail);
    let hybrid_shortfall = if !missing_required && norm_cost.has_hybrid() {
        norm_cost.colored_shortfall(available)
    } else {
        0
    };
    let only_generic = !missing_required && hybrid_shortfall == 0;
    let avail_sum: u32 = available.into_iter().map(u32::from).sum();

    for (source_id, idx) in active {
        let mask = groups[idx].mask;
        let amount = groups[idx].amount;
        for mana in ALL_MANA {
            let color = mana.index();
            if (mask & (1u8 << color)) == 0 {
                continue;
            }
            if missing_required && available[color] >= norm_cost.required[color] {
                continue;
            }
            let Some(next_amount) = available[color].checked_add(amount) else {
                continue;
            };
            let mut next_available = available;
            next_available[color] = next_amount;
            if !missing_required
                && hybrid_shortfall > 0
                && norm_cost.colored_shortfall(next_available) >= hybrid_shortfall
            {
                continue;
            }
            groups[idx].used += 1;
            chosen.push(ManaUse {
                source: source_id,
                mana,
            });
            let next_sum = avail_sum.saturating_add(u32::from(amount));
            if next_sum >= total_needed && norm_cost.mana_payment(next_available).is_some() {
                return Ok(DirectSolve::Solved(std::mem::take(chosen)));
            }
            let rem_uses = max_uses - chosen.len();
            if rem_uses > 0 && is_mana_feasible(next_available, norm_cost, groups, rem_uses) {
                match dfs_ordinary_in_memory(
                    next_available,
                    norm_cost,
                    total_needed,
                    groups,
                    max_uses,
                    chosen,
                    steps_left,
                    budget,
                )? {
                    DirectSolve::Infeasible => {}
                    outcome => return Ok(outcome),
                }
            }
            chosen.pop();
            groups[idx].used -= 1;
            if only_generic {
                break;
            }
        }
    }
    Ok(DirectSolve::Infeasible)
}

enum FinishPrompt {
    Done(Action),
    NeedMore {
        cost: ManaCost,
        escape_needs_cards: bool,
    },
    BudgetExhausted,
}

fn try_finish_prompt(
    action: &Action,
    reservation: Option<&ManaReservation>,
    abilities: Vec<ManaUse>,
    prompt: &ManaPaymentPrompt,
    budget: &mut WorkBudget,
) -> Result<FinishPrompt, String> {
    let escape_exiles = if let Some(escape) = &prompt.escape {
        match choose_escape_exiles(escape, budget) {
            Ok(cards) => cards,
            Err(error) if error == WorkBudget::EXHAUSTED => {
                return Ok(FinishPrompt::BudgetExhausted);
            }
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
                return Ok(FinishPrompt::Done(Action::PayWithManaAbilities {
                    action: Box::new(action),
                    abilities,
                }));
            }
            Ok(None) => delve.minimum_cost(&prompt.cost),
            Err(error) if error == WorkBudget::EXHAUSTED => {
                return Ok(FinishPrompt::BudgetExhausted);
            }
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
            return Ok(FinishPrompt::BudgetExhausted);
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
        return Ok(FinishPrompt::Done(Action::PayWithManaAbilities {
            action: Box::new(action),
            abilities,
        }));
    }
    Ok(FinishPrompt::NeedMore {
        cost,
        escape_needs_cards,
    })
}

fn source_type_signature(view: &View, id: ObjectId) -> u16 {
    let Some(current) = view.characteristics.get(&id) else {
        return 0;
    };
    let mut bits = 0u16;
    for card_type in &current.types {
        let bit = match card_type {
            CardType::Artifact => 0,
            CardType::Battle => 1,
            CardType::Creature => 2,
            CardType::Enchantment => 3,
            CardType::Instant => 4,
            CardType::Land => 5,
            CardType::Planeswalker => 6,
            CardType::Sorcery => 7,
            CardType::Kindred => 8,
        };
        bits |= 1u16 << bit;
    }
    bits
}

fn search(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    reservation: Option<&ManaReservation>,
    budget: &mut WorkBudget,
) -> Result<Option<Action>, String> {
    search_with_cache(game, view, action, reservation, None, budget)
}

fn search_with_cache(
    game: &Game<'_>,
    view: &View,
    action: &Action,
    reservation: Option<&ManaReservation>,
    mut ordinary_groups_cache: Option<&mut Option<Vec<TapGroup>>>,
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
        record_preview_call();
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
                if budget.spend(prompt.mana_sources.len() as u64).is_err() {
                    break;
                }
                let mut seen = BTreeSet::new();
                let mut sac_candidates = Vec::new();
                let room = MAX_PREVIEWS - attempt - 1;
                for source in prompt.mana_sources.iter().filter(|source| {
                    source.cost == ManaActivationCost::TapSacrifice && source.damage_controller == 0
                }) {
                    let key = (
                        choices_mask(&source.choices),
                        source.amount,
                        source.cost == ManaActivationCost::TapSacrifice,
                        source.damage_controller,
                    );
                    if !seen.insert(key) {
                        continue;
                    }
                    if let Some(&mana) = source.choices.first()
                        && sac_candidates.len() < room
                    {
                        sac_candidates.push(ManaUse {
                            source: source.source,
                            mana,
                        });
                    }
                }
                for use_mana in sac_candidates.into_iter().rev() {
                    let mut next = abilities.clone();
                    next.push(use_mana);
                    pending.push(next);
                }
            }
            continue;
        }
        let (cost, escape_needs_cards) =
            match try_finish_prompt(action, reservation, abilities.clone(), &prompt, budget)? {
                FinishPrompt::Done(finished) => return Ok(Some(finished)),
                FinishPrompt::BudgetExhausted => break,
                FinishPrompt::NeedMore {
                    cost,
                    escape_needs_cards,
                } => (cost, escape_needs_cards),
            };
        if abilities.len() == MAX_ACTIVATIONS {
            continue;
        }

        // Escape can use a card sacrificed during funding. Otherwise leave
        // destructive sources to human choice. Always avoid damage here.
        if budget.spend(1 + prompt.mana_sources.len() as u64).is_err() {
            break;
        }
        let Ok(norm_cost) = cost.mana_payment_cost([0; 5]) else {
            continue;
        };
        let remaining_uses = MAX_ACTIVATIONS - abilities.len();
        let usable = |source: &&ManaPrompt| {
            (source.cost == ManaActivationCost::Tap || escape_needs_cards)
                && source.damage_controller == 0
        };

        // For ordinary non-sacrifice, 0-damage Tap sources, solve the exact
        // deterministic Vec<ManaUse> directly in-memory and verify with one
        // final authoritative preview instead of k+1 incremental clones.
        if !escape_needs_cards {
            let mut groups = group_tap_sources(prompt.mana_sources.iter().filter(usable));
            if attempt == 0
                && abilities.is_empty()
                && prompt.convoke.is_none()
                && prompt.delve.is_none()
                && prompt.escape.is_none()
                && let Some(slot) = ordinary_groups_cache.as_deref_mut()
                && slot.is_none()
            {
                *slot = Some(groups.clone());
            }
            match solve_ordinary_in_memory(
                prompt.available,
                &norm_cost,
                &mut groups,
                remaining_uses,
                budget,
            ) {
                Ok(DirectSolve::Infeasible) => continue,
                Ok(DirectSolve::Solved(extra)) => {
                    let mut full_abilities = abilities.clone();
                    full_abilities.extend(extra);
                    if budget
                        .spend(1 + snapshot_size * (1 + full_abilities.len() as u64))
                        .is_err()
                    {
                        break;
                    }
                    record_preview_call();
                    if let Ok(verified) = game.mana_payment_prompt(actor, action, &full_abilities) {
                        match try_finish_prompt(
                            action,
                            reservation,
                            full_abilities,
                            &verified,
                            budget,
                        )? {
                            FinishPrompt::Done(finished) => return Ok(Some(finished)),
                            FinishPrompt::BudgetExhausted => break,
                            FinishPrompt::NeedMore { .. } => {}
                        }
                    }
                }
                Ok(DirectSolve::Fallback) => {}
                Err(error) if error == WorkBudget::EXHAUSTED => break,
                Err(error) => return Err(error),
            }
        } else {
            let has_sacrifice = prompt.mana_sources.iter().any(|source| {
                source.cost == ManaActivationCost::TapSacrifice && source.damage_controller == 0
            });
            if !has_sacrifice {
                continue;
            }
        }

        // Deduplicated DFS fallback (for TapSacrifice / escape-card sourcing or
        // unexpected verification mismatch).
        let mut candidates = Vec::new();
        let room = MAX_PREVIEWS - attempt - 1;
        if room == 0 {
            continue;
        }
        let missing_fixed = cost
            .required
            .iter()
            .zip(prompt.available)
            .any(|(&required, available)| required > available);
        let sacrifice = |source: &&ManaPrompt| {
            escape_needs_cards && source.cost == ManaActivationCost::TapSacrifice
        };
        let sources = prompt.mana_sources.iter().filter(usable);
        let mut seen = BTreeSet::new();
        for source in sources
            .clone()
            .filter(sacrifice)
            .chain(sources.filter(|s| !sacrifice(s)))
        {
            let type_sig = if sacrifice(&source) {
                source_type_signature(view, source.source)
            } else {
                0
            };
            let key = (
                choices_mask(&source.choices),
                source.amount,
                source.cost == ManaActivationCost::TapSacrifice,
                source.damage_controller,
                type_sig,
            );
            if !seen.insert(key) {
                continue;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_core::{Player, Zone};
    use mtg_policy::generalist::GeneralistPolicy;

    fn reset_previews() {
        TEST_PREVIEW_CALLS.with(|calls| calls.set(0));
    }

    fn preview_calls() -> usize {
        TEST_PREVIEW_CALLS.with(std::cell::Cell::get)
    }

    fn obj(card: &str, owner: Player, zone: Zone) -> SetupObject {
        SetupObject {
            card: card.into(),
            owner,
            zone,
        }
    }

    #[test]
    fn unpayable_multicolor_hand_with_40_lands_fails_fast_in_one_preview_per_spell() {
        let defs = mtg_cards::turn_scenario_definitions();
        let mut objects = Vec::new();
        for _ in 0..4 {
            objects.push(obj("Baleful Strix", Player::One, Zone::Hand));
        }
        for _ in 0..40 {
            objects.push(obj("Volcanic Island", Player::One, Zone::Battlefield));
        }
        for _ in 0..40 {
            objects.push(obj("Island", Player::Two, Zone::Battlefield));
        }
        let game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        let mut policy = GeneralistPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 10_000 };
        reset_previews();
        let decision = crate::choose_decision(&game, &mut policy, &mut budget).unwrap();
        assert_eq!(decision.action, Action::Pass);
        // First Baleful Strix caches ordinary tap sources and proves infeasibility in 1 preview;
        // the remaining 3 copies reuse the cached feasibility check with 0 extra previews (down from 96).
        assert_eq!(preview_calls(), 1);
        assert!(
            budget.remaining > 9_000,
            "budget remaining unexpectedly low: {}",
            budget.remaining
        );

        // Single announcement search aborts after exactly 1 preview.
        let view = game.observe(Player::One);
        let cast = Action::CastCreature {
            spell: ObjectId(1),
            payment: [0; 6],
        };
        let mut search_budget = WorkBudget { remaining: 10_000 };
        reset_previews();
        assert_eq!(
            search(&game, &view, &cast, None, &mut search_budget).unwrap(),
            None
        );
        assert_eq!(preview_calls(), 1);
    }

    #[test]
    fn payable_high_cmc_spell_solves_in_two_previews_and_deterministic_order() {
        let defs = mtg_cards::turn_scenario_definitions();
        let mut objects = vec![obj("Craw Wurm", Player::One, Zone::Hand)];
        for _ in 0..60 {
            objects.push(obj("Forest", Player::One, Zone::Battlefield));
        }
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        let mut policy = GeneralistPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 10_000 };
        reset_previews();
        let decision = crate::choose_decision(&game, &mut policy, &mut budget).unwrap();
        // 1 initial preview + 1 final verification preview (instead of 7 incremental clones).
        assert_eq!(preview_calls(), 2);
        assert!(
            budget.remaining > 9_000,
            "budget remaining unexpectedly low: {}",
            budget.remaining
        );
        let expected_abilities: Vec<ManaUse> = (2..=7)
            .map(|id| ManaUse {
                source: ObjectId(id),
                mana: Mana::Green,
            })
            .collect();
        assert_eq!(
            decision.action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastCreature {
                    spell: ObjectId(1),
                    payment: [0, 0, 0, 0, 6, 0],
                }),
                abilities: expected_abilities,
            }
        );
        game.act(decision.actor, &decision.action).unwrap();
        assert_eq!(game.observe(Player::One).stack.len(), 1);
    }

    #[test]
    fn multicolor_dual_conflict_hybrid_and_damage_and_sacrifice_plans_are_valid() {
        // 1) Dual-land color assignment conflict: {U}{R} with Volcanic Island(1) + Island(2).
        let defs = Definitions::from([
            (
                "Volcanic".into(),
                Definition::ManaLand {
                    ability: ManaAbility {
                        choices: vec![Mana::Blue, Mana::Red],
                        amount: 1,
                        cost: ManaActivationCost::Tap,
                        damage_controller: 0,
                    },
                },
            ),
            ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
            ("Swamp".into(), Definition::BasicLand { mana: Mana::Black }),
            (
                "Mountain".into(),
                Definition::BasicLand { mana: Mana::Red },
            ),
            (
                "Pain Tomb".into(),
                Definition::ManaLand {
                    ability: ManaAbility {
                        choices: vec![Mana::Colorless],
                        amount: 2,
                        cost: ManaActivationCost::Tap,
                        damage_controller: 2,
                    },
                },
            ),
            (
                "Izzet Bear".into(),
                Definition::Creature {
                    cost: ManaCost {
                        required: [0, 1, 0, 1, 0, 0],
                        ..Default::default()
                    },
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 2,
                    },
                    additional_types: Default::default(),
                    abilities: Default::default(),
                    keywords: Default::default(),
                },
            ),
            (
                "Hybrid Drake".into(),
                Definition::Creature {
                    cost: ManaCost {
                        generic: 1,
                        // W/U (index 0) and U/B (index 4)
                        hybrid: [1, 0, 0, 0, 1, 0, 0, 0, 0, 0],
                        ..Default::default()
                    },
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 2,
                    },
                    additional_types: Default::default(),
                    abilities: Default::default(),
                    keywords: Default::default(),
                },
            ),
            (
                "Colorless Golem".into(),
                Definition::Creature {
                    cost: ManaCost {
                        generic: 2,
                        ..Default::default()
                    },
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 2,
                    },
                    additional_types: Default::default(),
                    abilities: Default::default(),
                    keywords: Default::default(),
                },
            ),
        ]);

        // Dual conflict test
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![
                    obj("Volcanic", Player::One, Zone::Battlefield),
                    obj("Island", Player::One, Zone::Battlefield),
                    obj("Izzet Bear", Player::One, Zone::Hand),
                ],
            },
        )
        .unwrap();
        let mut policy = GeneralistPolicy::new(&defs);
        reset_previews();
        let decision = crate::choose_decision(
            &game,
            &mut policy,
            &mut WorkBudget { remaining: 10_000 },
        )
        .unwrap();
        assert_eq!(preview_calls(), 2);
        assert_eq!(
            decision.action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastCreature {
                    spell: ObjectId(3),
                    payment: [0, 1, 0, 1, 0, 0],
                }),
                abilities: vec![
                    ManaUse {
                        source: ObjectId(1),
                        mana: Mana::Red,
                    },
                    ManaUse {
                        source: ObjectId(2),
                        mana: Mana::Blue,
                    },
                ],
            }
        );
        game.act(Player::One, &decision.action).unwrap();

        // Hybrid payable test: {1}{W/U}{U/B} with Mountain(1), Volcanic(2), Swamp(3).
        let mut hyb_game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![
                    obj("Mountain", Player::One, Zone::Battlefield),
                    obj("Volcanic", Player::One, Zone::Battlefield),
                    obj("Swamp", Player::One, Zone::Battlefield),
                    obj("Hybrid Drake", Player::One, Zone::Hand),
                ],
            },
        )
        .unwrap();
        reset_previews();
        let hyb_dec = crate::choose_decision(
            &hyb_game,
            &mut policy,
            &mut WorkBudget { remaining: 10_000 },
        )
        .unwrap();
        assert_eq!(preview_calls(), 2);
        assert!(matches!(
            hyb_dec.action,
            Action::PayWithManaAbilities { ref abilities, .. } if abilities.len() == 3
        ));
        hyb_game.act(Player::One, &hyb_dec.action).unwrap();

        // Hybrid unpayable test (only Mountains): fails in 1 preview.
        let unpayable_hyb = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: (0..20)
                    .map(|_| obj("Mountain", Player::One, Zone::Battlefield))
                    .chain([obj("Hybrid Drake", Player::One, Zone::Hand)])
                    .collect(),
            },
        )
        .unwrap();
        reset_previews();
        let unp_dec = crate::choose_decision(
            &unpayable_hyb,
            &mut policy,
            &mut WorkBudget { remaining: 10_000 },
        )
        .unwrap();
        assert_eq!(preview_calls(), 1);
        assert_eq!(unp_dec.action, Action::Pass);

        // Pain/damage land avoidance: funding::search avoids damage_controller > 0,
        // leaving decision to ordinary priority fallback (Pass at life <= 2).
        let pain_game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [2, 20],
                objects: vec![
                    obj("Pain Tomb", Player::One, Zone::Battlefield),
                    obj("Colorless Golem", Player::One, Zone::Hand),
                ],
            },
        )
        .unwrap();
        reset_previews();
        let pain_dec = crate::choose_decision(
            &pain_game,
            &mut policy,
            &mut WorkBudget { remaining: 10_000 },
        )
        .unwrap();
        assert_eq!(preview_calls(), 1);
        assert_eq!(pain_dec.action, Action::Pass);

        // Escape + TapSacrifice symmetry deduplication (8 identical Lotus Petals + 10 Swamps).
        let full_defs = mtg_cards::turn_scenario_definitions();
        let mut escape_objects = vec![
            obj("Nethergoyf", Player::One, Zone::Graveyard),
            obj("Grizzly Bears", Player::One, Zone::Graveyard),
            obj("Forest", Player::One, Zone::Graveyard),
            obj("Brainstorm", Player::One, Zone::Graveyard),
        ];
        for _ in 0..8 {
            escape_objects.push(obj("Lotus Petal", Player::One, Zone::Battlefield));
        }
        for _ in 0..10 {
            escape_objects.push(obj("Swamp", Player::One, Zone::Battlefield));
        }
        let mut escape_game = Game::with_turns(
            &full_defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: escape_objects,
            },
        )
        .unwrap();
        let mut full_policy = GeneralistPolicy::new(&full_defs);
        let mut esc_budget = WorkBudget { remaining: 10_000 };
        reset_previews();
        let esc_dec = crate::choose_decision(&escape_game, &mut full_policy, &mut esc_budget)
            .unwrap();
        assert!(
            preview_calls() <= 4,
            "expected symmetry dedup + direct solver to finish in <= 4 previews, got {}",
            preview_calls()
        );
        assert!(matches!(
            esc_dec.action,
            Action::PayWithManaAbilities { ref abilities, .. } if abilities.len() == 3
        ));
        escape_game.act(Player::One, &esc_dec.action).unwrap();
    }
}
