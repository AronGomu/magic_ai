//! Deterministic development policy for the supported damage-scenario slice.
//! This is not the release generalist bot or a complete deck strategy.
use crate::WorkBudget;
use mtg_core::{
    ObjectId, Player,
    game::{Action, CastPayment, CastPrompt, KickerPrompt, PriorityPrompt, Target, View},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriorityChoice {
    TapForMana(ObjectId),
    Cast(ObjectId),
    Pass,
}

/// Policies receive only an actor's observation and the requested choice stage.
/// The caller must submit the resulting action to the authoritative engine.
pub trait RulesPolicy {
    fn priority(
        &mut self,
        view: &View,
        prompt: &PriorityPrompt,
        budget: &mut WorkBudget,
    ) -> Result<PriorityChoice, String>;
    fn cast(
        &mut self,
        view: &View,
        prompt: &CastPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String>;
}

pub(crate) fn cast_actor(view: &View, actor: mtg_core::Player) -> bool {
    view.state.actor == actor
        && view
            .resolving
            .as_ref()
            .map_or(view.state.priority, |r| r.decision_actor)
            == actor
}

#[derive(Default)]
pub struct DamagePolicy;
impl DamagePolicy {
    pub(crate) fn kicker_target<'a>(
        view: &View,
        prompt: &'a CastPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Option<(Target, &'a KickerPrompt)>, String> {
        let Some(kicker) = &prompt.kicker else {
            return Ok(None);
        };
        if !cast_actor(view, prompt.actor) {
            return Err("prompt actor does not match observation/priority".into());
        }
        if !prompt.targets.is_empty() {
            return Ok(None);
        }
        budget.spend(1)?;
        Ok(kicker
            .targets
            .first()
            .map(|&target| (target, kicker.as_ref())))
    }

    pub(crate) fn target(
        view: &View,
        prompt: &CastPrompt,
        budget: &mut WorkBudget,
    ) -> Result<(Target, Option<Player>), String> {
        budget.spend(1)?;
        if !cast_actor(view, prompt.actor) {
            return Err("prompt actor does not match observation/priority".into());
        }
        // Decline the gift when a creature is already a legal target.
        let gift = prompt.gift.as_ref().filter(|_| prompt.targets.is_empty());
        let targets = gift.map_or(&prompt.targets, |gift| &gift.targets);
        let opponent = Target::Player(prompt.actor.opponent());
        let mut target = None;
        for candidate in targets {
            budget.spend(1)?;
            if target.is_none() || *candidate == opponent {
                target = Some(*candidate);
            }
            if *candidate == opponent {
                break;
            }
        }
        target
            .map(|target| (target, gift.map(|gift| gift.recipient)))
            .ok_or_else(|| "no legal target".into())
    }
}
impl RulesPolicy for DamagePolicy {
    fn priority(
        &mut self,
        view: &View,
        prompt: &PriorityPrompt,
        budget: &mut WorkBudget,
    ) -> Result<PriorityChoice, String> {
        budget.spend(1)?;
        if view.state.actor != prompt.actor || view.state.priority != prompt.actor {
            return Err("prompt actor does not match observation/priority".into());
        }
        if let Some(spell) = prompt.spells.first() {
            return Ok(PriorityChoice::Cast(*spell));
        }
        if !view.state.own_hand.is_empty()
            && let Some(source) = prompt.mana_sources.first()
        {
            return Ok(PriorityChoice::TapForMana(*source));
        }
        Ok(PriorityChoice::Pass)
    }
    fn cast(
        &mut self,
        view: &View,
        prompt: &CastPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String> {
        if let Some((target, kicker)) = Self::kicker_target(view, prompt, budget)? {
            return Ok(Action::CastKicked {
                spell: prompt.spell,
                target,
                payment: payment(&kicker.total_cost, prompt.available, budget)?,
            });
        }
        let (target, recipient) = Self::target(view, prompt, budget)?;
        let payment = if let Some(additional) = &prompt.discard_or_life {
            budget.spend(1)?;
            CastPayment::ManaAndAdditional {
                additional: first_discard_or_life_payment(additional)?,
                payment: payment(&prompt.cost, prompt.available, budget)?,
            }
        } else if !prompt.mana_payable
            || matches!(
                prompt.alternative,
                Some(mtg_core::game::AlternativePrompt::WithoutManaCost)
            )
        {
            budget.spend(1)?;
            if prompt.phyrexian.is_some() {
                budget.spend(if prompt.cost.has_hybrid() { 1024 } else { 18 })?;
                let paid = prompt
                    .cost
                    .minimum_life_payment(prompt.available, view.state.life[prompt.actor.index()])
                    .ok_or("unpayable Phyrexian cost")?;
                CastPayment::Phyrexian {
                    life_symbols: paid.life_symbols,
                    payment: paid.payment,
                }
            } else {
                let alternative = first_alternative_payment(
                    prompt
                        .alternative
                        .as_ref()
                        .ok_or("no payable cast option")?,
                )?;
                if prompt.alternative_mana.is_zero() {
                    CastPayment::Alternative(alternative)
                } else {
                    CastPayment::AlternativeAndMana {
                        alternative,
                        payment: payment(&prompt.alternative_mana, prompt.available, budget)?,
                    }
                }
            }
        } else {
            CastPayment::Mana(payment(
                prompt.cost_for_target(target),
                prompt.available,
                budget,
            )?)
        };
        Ok(prompt.targeted_action(target, recipient, payment))
    }
}

pub(crate) fn first_discard_or_life_payment(
    prompt: &mtg_core::game::DiscardOrLifePrompt,
) -> Result<mtg_core::game::AdditionalPayment, String> {
    use mtg_core::game::AdditionalPayment;
    if let Some(&card) = prompt.discard_candidates.first() {
        Ok(AdditionalPayment::Discard { card })
    } else {
        prompt
            .life
            .map(|_| AdditionalPayment::PayLife)
            .ok_or_else(|| "no payable additional cost".into())
    }
}

pub(crate) fn first_alternative_payment(
    prompt: &mtg_core::game::AlternativePrompt,
) -> Result<mtg_core::game::AlternativePayment, String> {
    use mtg_core::game::{AlternativePayment, AlternativePrompt};
    Ok(match prompt {
        AlternativePrompt::ReturnLand { candidates } => AlternativePayment::ReturnLand {
            land: *candidates.first().ok_or("no return-land candidate")?,
        },
        AlternativePrompt::Sneak { candidates, .. } => AlternativePayment::Sneak {
            attacker: *candidates
                .first()
                .ok_or("no unblocked attacker to return")?,
        },
        AlternativePrompt::ExileCard { candidates, .. } => AlternativePayment::ExileCard {
            card: *candidates.first().ok_or("no exile candidate")?,
        },
        AlternativePrompt::WithoutManaCost => AlternativePayment::WithoutManaCost,
        AlternativePrompt::PayLife { .. } => AlternativePayment::PayLife,
        AlternativePrompt::OpponentGainsLife { .. } => AlternativePayment::OpponentGainsLife,
        AlternativePrompt::SacrificeNontokenCreature { candidates, .. } => {
            AlternativePayment::SacrificeCreature {
                creature: *candidates.first().ok_or("no creature to sacrifice")?,
            }
        }
        AlternativePrompt::SacrificeLands {
            count, candidates, ..
        } => AlternativePayment::SacrificeLands {
            lands: candidates
                .get(..*count)
                .ok_or("not enough lands to sacrifice")?
                .to_vec(),
        },
        AlternativePrompt::FlashbackSacrificeLand { candidates, .. } => {
            AlternativePayment::FlashbackSacrificeLand {
                land: *candidates.first().ok_or("no land to sacrifice")?,
            }
        }
        AlternativePrompt::FlashbackSacrificeCreature { candidates, .. } => {
            AlternativePayment::FlashbackSacrificeCreature {
                creature: *candidates.first().ok_or("no creature to sacrifice")?,
            }
        }
    })
}

pub(crate) fn payment(
    cost: &mtg_core::game::ManaCost,
    available: [u16; 6],
    budget: &mut WorkBudget,
) -> Result<[u16; 6], String> {
    let cost = cost.mana_payment_cost([0; 5]).map_err(|e| e.to_string())?;
    if cost.has_hybrid() {
        // Fixed-size capacitated matching; charge before entering the solver.
        budget.spend(1024)?;
        return cost
            .mana_payment(available)
            .ok_or_else(|| "unpayable hybrid mana cost".into());
    }
    let mut payment = cost.required;
    for (required, available) in payment.iter().zip(available) {
        budget.spend(1)?;
        if *required > available {
            return Err("unpayable mandatory mana cost".into());
        }
    }
    let mut generic = cost.generic;
    // Spend colorless on generic first; then use a fixed color order.
    // No search, wall clock, or hidden information influences this choice.
    for index in [5, 0, 1, 2, 3, 4] {
        budget.spend(1)?;
        let used = generic.min(available[index] - payment[index]);
        payment[index] += used;
        generic -= used;
    }
    if generic != 0 {
        return Err("unpayable generic mana cost".into());
    }
    Ok(payment)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_core::{
        Player, Zone,
        game::{
            Definition, Definitions, Effect, Game, Mana, ManaCost, Progress, Setup, SetupObject,
        },
    };

    #[test]
    fn phyrexian_policy_uses_public_life_and_returns_an_engine_legal_payment() {
        let cost = ManaCost {
            hybrid: [0; 10],
            phyrexian: [0, 0, 1, 0, 0],
            ..Default::default()
        };
        let defs = Definitions::from([(
            "spell".into(),
            Definition::Instant {
                cost,
                effect: Effect::Damage { amount: 1 },
            },
        )]);
        let mut game = Game::new(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![SetupObject {
                    card: "spell".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                }],
            },
        )
        .unwrap();
        let prompt = game.cast_prompt(Player::One, ObjectId(1)).unwrap();
        let view = game.observe(Player::One);
        let action = DamagePolicy
            .cast(&view, &prompt, &mut WorkBudget { remaining: 100 })
            .unwrap();
        assert!(
            matches!(&action,Action::CastPaid{payment:mtg_core::game::CastPayment::Phyrexian{life_symbols,..},..} if *life_symbols==[0,0,1,0,0])
        );
        assert!(
            DamagePolicy
                .cast(&view, &prompt, &mut WorkBudget { remaining: 2 })
                .is_err()
        );
        game.act(Player::One, &action).unwrap();
        assert_eq!(game.observe(Player::One).state.life, [18, 20]);
    }

    fn definitions() -> Definitions {
        Definitions::from([
            ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
            (
                "Lightning Bolt".into(),
                Definition::Instant {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                        any_color: false,
                    },
                    effect: Effect::Damage { amount: 3 },
                },
            ),
        ])
    }
    fn setup(hidden: &str) -> Setup {
        Setup {
            active: Player::One,
            life: [20, 3],
            objects: vec![
                SetupObject {
                    card: "Mountain".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Lightning Bolt".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: hidden.into(),
                    owner: Player::Two,
                    zone: Zone::Hand,
                },
            ],
        }
    }
    fn next(
        policy: &mut DamagePolicy,
        game: &Game<'_>,
        budget: &mut WorkBudget,
    ) -> (Player, Action) {
        let actor = game.observe(Player::One).state.priority;
        let view = game.observe(actor);
        let prompt = game.priority_prompt(actor).unwrap();
        let action = match policy.priority(&view, &prompt, budget).unwrap() {
            PriorityChoice::Pass => Action::Pass,
            PriorityChoice::TapForMana(source) => Action::TapForMana { source },
            PriorityChoice::Cast(spell) => policy
                .cast(&view, &game.cast_prompt(actor, spell).unwrap(), budget)
                .unwrap(),
        };
        (actor, action)
    }
    #[test]
    fn policy_finishes_controlled_lethal_scenario_with_repeatable_legal_choices() {
        let defs = definitions();
        let mut traces = vec![];
        for _ in 0..2 {
            let mut game = Game::new(&defs, &setup("Mountain")).unwrap();
            let mut policy = DamagePolicy;
            let mut budget = WorkBudget { remaining: 100 };
            let mut trace = vec![];
            for _ in 0..8 {
                if game.observe(Player::One).progress != Progress::Active {
                    break;
                }
                let (actor, action) = next(&mut policy, &game, &mut budget);
                game.act(actor, &action).unwrap();
                trace.push((actor, action, game.snapshot().clone()));
            }
            assert_eq!(
                game.observe(Player::One).progress,
                Progress::Winner(Player::One)
            );
            assert_eq!(trace.len(), 4);
            traces.push((trace, budget.remaining));
        }
        assert_eq!(traces[0], traces[1]);
    }
    #[test]
    fn hidden_hand_and_privileged_inspection_do_not_change_policy_choices() {
        let defs = definitions();
        let mut a = Game::new(&defs, &setup("Mountain")).unwrap();
        let mut b = Game::new(&defs, &setup("Lightning Bolt")).unwrap();
        let mut policy = DamagePolicy;
        for _ in 0..3 {
            // A privileged consumer can inspect the snapshot; it is never a policy input.
            assert_ne!(a.snapshot(), b.snapshot());
            let mut budget_a = WorkBudget { remaining: 100 };
            let mut budget_b = budget_a;
            let first = next(&mut policy, &a, &mut budget_a);
            let second = next(&mut policy, &b, &mut budget_b);
            assert_eq!(first, second);
            assert_eq!(budget_a.remaining, budget_b.remaining);
            a.act(first.0, &first.1).unwrap();
            b.act(second.0, &second.1).unwrap();
        }
    }
    #[test]
    fn exhausted_work_budget_returns_no_action_and_cannot_mutate_game() {
        let defs = definitions();
        let game = Game::new(&defs, &setup("Mountain")).unwrap();
        let before = game.snapshot().clone();
        let mut budget = WorkBudget { remaining: 0 };
        assert!(
            DamagePolicy
                .priority(
                    &game.observe(Player::One),
                    &game.priority_prompt(Player::One).unwrap(),
                    &mut budget
                )
                .is_err()
        );
        assert_eq!(game.snapshot(), &before);
    }
    #[test]
    fn generic_payment_reserves_required_colors_and_uses_exact_cost() {
        let defs = definitions();
        let game = Game::new(&defs, &setup("Mountain")).unwrap();
        let prompt = CastPrompt {
            discard_or_life: None,
            gift: None,
            kicker: None,
            adventure: None,
            phyrexian: None,
            alternative_mana: ManaCost::default(),
            replicate: None,
            mana_payable: true,
            alternative: None,
            actor: Player::One,
            spell: ObjectId(2),
            targets: vec![Target::Player(Player::Two)],
            target_count: Default::default(),
            target_costs: vec![],
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 1, 0, 1, 0, 0],
                generic: 2,
                any_color: false,
            },
            available: [1, 1, 0, 1, 0, 3],
        };
        let action = DamagePolicy
            .cast(
                &game.observe(Player::One),
                &prompt,
                &mut WorkBudget { remaining: 100 },
            )
            .unwrap();
        assert_eq!(
            action,
            Action::Cast {
                spell: ObjectId(2),
                target: Target::Player(Player::Two),
                payment: [0, 1, 0, 1, 0, 2]
            }
        );
    }
}
