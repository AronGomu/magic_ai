//! Between-game choices consume only the actor's deck and observed public cards.
use crate::WorkBudget;
use mtg_core::Player;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub type Counts = BTreeMap<String, u32>;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub actor: Player,
    pub wins: [u8; 2],
    pub draws: u32,
    pub completed_games: u32,
    /// Counts of the last presented decks; pending exchanges remain private.
    pub main_sizes: [u64; 2],
    pub sideboard_sizes: [u64; 2],
    pub own_main: Counts,
    pub own_sideboard: Counts,
    pub registered_main: Counts,
    pub registered_sideboard: Counts,
    pub seen_opponent: BTreeSet<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Prompt {
    ChooseStarter { actor: Player },
    Sideboard { actor: Player },
}
impl Prompt {
    pub fn actor(&self) -> Player {
        match self {
            Self::ChooseStarter { actor } | Self::Sideboard { actor } => *actor,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    ChooseStarter { starter: Player },
    Sideboard { main: Counts },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub when_seen_any: BTreeSet<String>,
    pub bring_in: Counts,
    pub take_out: Counts,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub play_first: bool,
    pub rules: Vec<Rule>,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            play_first: true,
            rules: vec![],
        }
    }
}
impl Plan {
    /// The first matching plan is applied to the registered main deck anew,
    /// avoiding repeated exchanges accumulating after several games.
    pub fn choose(
        &self,
        view: &View,
        prompt: &Prompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String> {
        budget.spend(1)?;
        if prompt.actor() != view.actor {
            return Err("match prompt/actor mismatch".into());
        }
        match prompt {
            Prompt::ChooseStarter { .. } => Ok(Action::ChooseStarter {
                starter: if self.play_first {
                    view.actor
                } else {
                    view.actor.opponent()
                },
            }),
            Prompt::Sideboard { .. } => {
                budget.spend(view.registered_main.len() as u64)?;
                let mut main = view.registered_main.clone();
                for rule in &self.rules {
                    budget.spend(1 + rule.when_seen_any.len() as u64)?;
                    if !rule.when_seen_any.is_empty()
                        && rule.when_seen_any.is_disjoint(&view.seen_opponent)
                    {
                        continue;
                    }
                    for (name, count) in &rule.take_out {
                        budget.spend(1)?;
                        if *count == 0 {
                            return Err("zero sideboard plan quantity".into());
                        }
                        let n = main
                            .get_mut(name)
                            .ok_or("sideboard plan removes an absent main-deck card")?;
                        *n = n
                            .checked_sub(*count)
                            .ok_or("sideboard plan removes too many copies")?;
                    }
                    main.retain(|_, n| *n > 0);
                    for (name, count) in &rule.bring_in {
                        budget.spend(1)?;
                        if *count == 0
                            || *count > view.registered_sideboard.get(name).copied().unwrap_or(0)
                        {
                            return Err("sideboard plan adds unavailable copies".into());
                        }
                        let n = main.entry(name.clone()).or_default();
                        *n = n
                            .checked_add(*count)
                            .ok_or("sideboard plan quantity overflow")?;
                    }
                    break;
                }
                Ok(Action::Sideboard { main })
            }
        }
    }
}
