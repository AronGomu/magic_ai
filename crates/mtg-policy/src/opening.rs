//! Small deterministic opening strategy using public card metadata and own hand.
//! Archetype plans, pregame abilities and the release generalist strategy remain.
use crate::WorkBudget;
use mtg_core::game::{Action, Definition, Definitions, OpeningPrompt, View};
use std::collections::{BTreeSet, HashSet};

pub trait OpeningPolicy {
    fn opening(
        &mut self,
        view: &View,
        prompt: &OpeningPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String>;
}
#[derive(Clone)]
pub struct LandCountPolicy {
    lands: HashSet<String>,
}
impl LandCountPolicy {
    pub(crate) fn is_opening_land(def: &Definition) -> bool {
        matches!(
            def,
            Definition::BasicLand { .. }
                | Definition::ManaLand { .. }
                | Definition::ArtifactLand { .. }
                | Definition::TappedManaLand { .. }
                | Definition::UtilityLand { .. }
                | Definition::TypedLand { .. }
                | Definition::CreatureLand { .. }
                | Definition::TriggeredLand { .. }
                | Definition::FetchLand { .. }
                | Definition::BasicFetchLand
                | Definition::ActivatedLand { .. }
        )
    }

    pub(crate) fn from_lands(lands: HashSet<String>) -> Self {
        Self { lands }
    }

    pub fn new(definitions: &Definitions) -> Self {
        Self {
            lands: definitions
                .iter()
                .filter_map(|(name, def)| Self::is_opening_land(def).then_some(name.clone()))
                .collect(),
        }
    }
}
impl LandCountPolicy {
    pub(crate) fn choose_opening(
        &self,
        view: &View,
        prompt: &OpeningPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String> {
        budget.spend(1 + view.state.own_hand.len() as u64)?;
        if view.state.actor != prompt.actor()
            || view.opening.as_ref().map(|o| o.actor) != Some(prompt.actor())
        {
            return Err("opening prompt does not match actor observation".into());
        }
        let hand = &view.state.own_hand;
        let lands = hand.iter().filter(|o| self.lands.contains(&o.card)).count();
        Ok(match prompt {
            OpeningPrompt::BeginOnBattlefield { candidates, .. } => {
                if !candidates.iter().all(|id| hand.iter().any(|o| o.id == *id)) {
                    return Err("opening permanent absent from own hand".into());
                }
                Action::BeginOnBattlefield {
                    card: candidates.first().copied(),
                }
            }
            OpeningPrompt::Mulligan {
                mulligans,
                may_mulligan,
                ..
            } => Action::Mulligan {
                take: *may_mulligan
                    && *mulligans < 3
                    && (!(2..=5).contains(&lands) || lands == hand.len()),
            },
            OpeningPrompt::Bottom {
                candidates, count, ..
            } => {
                let own: BTreeSet<_> = hand.iter().map(|o| o.id).collect();
                if *count > hand.len()
                    || candidates.len() != own.len()
                    || candidates.iter().copied().collect::<BTreeSet<_>>() != own
                {
                    return Err("bottom prompt does not match own hand".into());
                }
                // Prefer retaining up to three lands, then nonlands. Stable IDs
                // break ties; future draws and the opponent's hand are unavailable.
                let keep = hand.len() - count;
                let keep_lands = lands.min(3).min(keep);
                let mut retained = BTreeSet::new();
                for o in hand
                    .iter()
                    .filter(|o| self.lands.contains(&o.card))
                    .take(keep_lands)
                {
                    retained.insert(o.id);
                }
                for o in hand
                    .iter()
                    .filter(|o| !self.lands.contains(&o.card))
                    .take(keep - retained.len())
                {
                    retained.insert(o.id);
                }
                for o in hand {
                    if retained.len() == keep {
                        break;
                    }
                    retained.insert(o.id);
                }
                Action::Bottom {
                    cards: hand
                        .iter()
                        .filter(|o| !retained.contains(&o.id))
                        .map(|o| o.id)
                        .collect(),
                }
            }
        })
    }
}
impl OpeningPolicy for LandCountPolicy {
    fn opening(
        &mut self,
        view: &View,
        prompt: &OpeningPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String> {
        self.choose_opening(view, prompt, budget)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use mtg_core::{
        Player,
        game::{Game, Mana, OpeningSetup},
    };
    fn definitions() -> Definitions {
        [
            ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
            ("Forest".into(), Definition::BasicLand { mana: Mana::Green }),
        ]
        .into()
    }
    fn setup() -> OpeningSetup {
        OpeningSetup {
            starting_player: Player::One,
            decks: [vec!["Mountain".into(); 60], vec!["Forest".into(); 60]],
            random_outcomes: vec![0; 600],
        }
    }
    #[test]
    fn policy_mulligans_to_four_legally_with_repeatable_private_observations() {
        let defs = definitions();
        let input = setup();
        let run = || {
            let mut game = Game::start(&defs, &input).unwrap();
            let mut policy = LandCountPolicy::new(&defs);
            let mut decisions = vec![];
            while game.observe(Player::One).opening.is_some() {
                let actor = game.decision_actor().unwrap();
                let view = game.observe(actor);
                let prompt = game.opening_prompt(actor).unwrap().unwrap();
                let mut budget = WorkBudget { remaining: 8 };
                let action = policy.opening(&view, &prompt, &mut budget).unwrap();
                game.act(actor, &action).unwrap();
                decisions.push((actor, action));
            }
            assert_eq!(game.observe(Player::One).state.hand_sizes, [4, 4]);
            (decisions, game.snapshot().clone())
        };
        assert_eq!(run(), run());
    }
    #[test]
    fn hidden_metadata_random_tape_and_inspection_do_not_change_choice() {
        let defs = definitions();
        let input = setup();
        let game = Game::start(&defs, &input).unwrap();
        let mut changed = input;
        changed.decks[1] = vec!["Mountain".into(); 60];
        changed.random_outcomes.extend([1, 2, 3]);
        let other = Game::start(&defs, &changed).unwrap();
        let actor = Player::One;
        let mut policy = LandCountPolicy::new(&defs);
        let choice = |policy: &mut LandCountPolicy, game: &Game<'_>| {
            policy
                .opening(
                    &game.observe(actor),
                    &game.opening_prompt(actor).unwrap().unwrap(),
                    &mut WorkBudget { remaining: 8 },
                )
                .unwrap()
        };
        let before = choice(&mut policy, &game);
        let _privileged = game.snapshot();
        assert_eq!(before, choice(&mut policy, &other));
        assert_eq!(before, choice(&mut policy, &game));
        assert!(
            policy
                .opening(
                    &game.observe(actor),
                    &game.opening_prompt(actor).unwrap().unwrap(),
                    &mut WorkBudget { remaining: 7 }
                )
                .is_err()
        );
    }
}
