//! Bounded development generalist. Only public metadata, actor views and typed
//! prompts enter selection. Engine application, not this policy, proves legality.
use crate::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, FundingMode, Prompt},
};
use mtg_core::{ObjectId, PublicObject, Zone, game::*};
use std::collections::BTreeSet;

/// Shared staged interface for controlled fixtures and ordinary match hosts.
pub trait DecisionPolicy {
    fn choose(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String>;

    fn stages_mana(&self) -> bool {
        false
    }

    fn announce_payment(
        &mut self,
        _view: &View,
        _prompt: Prompt<'_>,
        _budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        Err("policy does not announce staged payments".into())
    }
}
impl DecisionPolicy for ControlledPolicy {
    fn choose(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        ControlledPolicy::choose(self, view, prompt, budget)
    }
}

pub struct GeneralistPolicy {
    staged: ControlledPolicy,
    definitions: Definitions,
}
impl GeneralistPolicy {
    pub fn new(definitions: &Definitions) -> Self {
        Self {
            staged: ControlledPolicy::new(definitions),
            definitions: definitions.clone(),
        }
    }
    fn land(&self, name: &str) -> bool {
        self.definitions
            .get(name)
            .is_some_and(|d| d.card_types().contains(&CardType::Land))
    }
    // Retain development through three lands; after that prefer spells. This
    // counts only our hand and public battlefield, never the unseen library.
    fn needs_land(&self, view: &View, budget: &mut WorkBudget) -> Result<bool, String> {
        budget.spend((view.state.own_hand.len() + view.state.public_objects.len()) as u64)?;
        Ok(view
            .state
            .own_hand
            .iter()
            .filter(|o| self.land(&o.card))
            .count()
            + view
                .state
                .public_objects
                .iter()
                .filter(|o| {
                    o.controller == view.state.actor
                        && o.zone == Zone::Battlefield
                        && self.land(&o.card)
                })
                .count()
            < 3)
    }
    fn rank(
        &self,
        cards: &[PublicObject],
        need_land: bool,
        budget: &mut WorkBudget,
    ) -> Result<Vec<ObjectId>, String> {
        // Charge a quadratic upper bound before sorting; no wall-clock search.
        let n = cards.len() as u64;
        budget.spend(n.saturating_mul(n.saturating_add(1)))?;
        let mut cards: Vec<_> = cards.iter().collect();
        cards.sort_by_key(|o| {
            (
                self.land(&o.card) != need_land,
                self.definitions
                    .get(&o.card)
                    .map(|d| d.mana_value())
                    .unwrap_or(u32::MAX),
                o.id,
            )
        });
        Ok(cards.into_iter().map(|o| o.id).collect())
    }
}
impl DecisionPolicy for GeneralistPolicy {
    fn stages_mana(&self) -> bool {
        true
    }

    fn announce_payment(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        self.staged
            .choose_with_funding(view, prompt, FundingMode::Announce, budget)
    }

    fn choose(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        let Prompt::Resolution(p) = prompt else {
            return self
                .staged
                .choose_with_funding(view, prompt, FundingMode::Staged, budget);
        };
        // Validate actor and resolving context through the shared implementation
        // before replacing a heuristic. All other resolution choices are reused.
        let fallback = self.staged.choose(view, Prompt::Resolution(p), budget)?;
        let choice = match p {
            ResolutionPrompt::Keep { cards, count, .. } => {
                let need = self.needs_land(view, budget)?;
                let ranked = self.rank(cards, need, budget)?;
                ResolutionChoice::Keep {
                    hand: ranked[..*count].to_vec(),
                    bottom: ranked[*count..].to_vec(),
                }
            }
            ResolutionPrompt::OrderTop { cards, .. } => {
                let need = self.needs_land(view, budget)?;
                ResolutionChoice::Order {
                    cards: self.rank(cards, need, budget)?,
                }
            }
            ResolutionPrompt::HandToTop {
                candidates, count, ..
            } => {
                budget.spend(
                    (candidates.len() as u64).saturating_mul(view.state.own_hand.len() as u64),
                )?;
                let cards: Vec<_> = candidates
                    .iter()
                    .map(|id| {
                        view.state
                            .own_hand
                            .iter()
                            .find(|o| o.id == *id)
                            .cloned()
                            .ok_or("hand-to-top candidate absent from own hand")
                    })
                    .collect::<Result<_, _>>()?;
                let need = self.needs_land(view, budget)?;
                let ranked = self.rank(&cards, need, budget)?;
                ResolutionChoice::Order {
                    cards: ranked.into_iter().rev().take(*count).collect(),
                }
            }
            ResolutionPrompt::Surveil { cards, .. } => {
                let need = self.needs_land(view, budget)?;
                budget.spend(cards.len() as u64)?;
                let (keep, bin): (Vec<_>, Vec<_>) =
                    cards.iter().partition(|o| self.land(&o.card) == need);
                ResolutionChoice::Surveil {
                    graveyard: bin.iter().map(|o| o.id).collect(),
                    top: keep.iter().map(|o| o.id).collect(),
                }
            }
            ResolutionPrompt::SearchLand { cards, .. } => {
                // Prefer a land adding colors absent from our public sources;
                // ties prefer no entry trigger (e.g. Falls enters tapped), then ID.
                budget.spend((view.state.public_objects.len() + cards.len()) as u64)?;
                let mut colors = BTreeSet::new();
                for o in &view.state.public_objects {
                    if o.controller == view.state.actor
                        && o.zone == Zone::Battlefield
                        && let Some(ability) =
                            self.definitions.get(&o.card).and_then(|d| d.mana_ability())
                    {
                        budget.spend(ability.choices.len() as u64)?;
                        for mana in ability.choices {
                            colors.insert(mana);
                        }
                    }
                }
                let mut best = None;
                for o in cards {
                    let definition = self
                        .definitions
                        .get(&o.card)
                        .ok_or("search candidate metadata missing")?;
                    let ability = definition.mana_ability();
                    let choices = ability
                        .as_ref()
                        .map(|a| a.choices.as_slice())
                        .unwrap_or(&[]);
                    budget.spend(choices.len() as u64)?;
                    let novel = choices.iter().filter(|m| !colors.contains(*m)).count();
                    let key = (
                        std::cmp::Reverse(novel),
                        matches!(definition, Definition::TriggeredLand { .. }),
                        o.id,
                    );
                    if best.as_ref().is_none_or(|(previous, _)| key < *previous) {
                        best = Some((key, o.id));
                    }
                }
                ResolutionChoice::SearchLand {
                    card: best.map(|(_, id)| id),
                }
            }
            _ => return Ok(fallback),
        };
        Ok(Choice::Action(Action::Resolve { choice }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_core::Player;

    fn fixture() -> (Definitions, Setup) {
        let definitions = Definitions::from([
            ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
            (
                "Bolt".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Damage { amount: 3 },
                },
            ),
        ]);
        let setup = Setup {
            active: Player::One,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "Bolt".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "Island".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
            ],
        };
        (definitions, setup)
    }
    #[test]
    fn cantrip_choices_use_land_need_and_partition_only_prompt_cards() {
        let (defs, setup) = fixture();
        let game = Game::new(&defs, &setup).unwrap();
        let mut view = game.observe(Player::One);
        view.resolving = Some(ResolutionView {
            object: ObjectId(99),
            controller: Player::One,
            decision_actor: Player::One,
        });
        let cards = view.state.own_hand.clone();
        let land = cards.iter().find(|o| o.card == "Island").unwrap().id;
        let spell = cards.iter().find(|o| o.card == "Bolt").unwrap().id;
        let mut policy = GeneralistPolicy::new(&defs);
        let prompt = ResolutionPrompt::Keep {
            actor: Player::One,
            cards: cards.clone(),
            count: 1,
        };
        let expected = Choice::Action(Action::Resolve {
            choice: ResolutionChoice::Keep {
                hand: vec![land],
                bottom: vec![spell],
            },
        });
        let choose = |policy: &mut GeneralistPolicy, view: &View| {
            policy
                .choose(
                    view,
                    Prompt::Resolution(&prompt),
                    &mut WorkBudget { remaining: 1000 },
                )
                .unwrap()
        };
        assert_eq!(choose(&mut policy, &view), expected);
        let _inspected = game.snapshot();
        assert_eq!(choose(&mut policy, &view), expected);
        let before = game.snapshot().clone();
        assert!(
            policy
                .choose(
                    &view,
                    Prompt::Resolution(&prompt),
                    &mut WorkBudget { remaining: 1 }
                )
                .is_err()
        );
        assert_eq!(game.snapshot(), &before);
        // Once our known hand already holds three lands, retain the spell.
        view.state.own_hand = vec![cards.iter().find(|o| o.id == land).unwrap().clone(); 3];
        assert_eq!(
            choose(&mut policy, &view),
            Choice::Action(Action::Resolve {
                choice: ResolutionChoice::Keep {
                    hand: vec![spell],
                    bottom: vec![land]
                }
            })
        );
        view.state.actor = Player::Two;
        assert!(
            policy
                .choose(
                    &view,
                    Prompt::Resolution(&prompt),
                    &mut WorkBudget { remaining: 1000 }
                )
                .is_err()
        );
    }
}

#[cfg(test)]
mod search_tests {
    use super::*;
    use mtg_core::Player;
    #[test]
    fn fetch_adds_missing_color_and_never_invents_a_candidate() {
        let defs = Definitions::from([
            ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
            ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
        ]);
        let setup = Setup {
            active: Player::One,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "Island".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Island".into(),
                    owner: Player::One,
                    zone: Zone::Library,
                },
                SetupObject {
                    card: "Mountain".into(),
                    owner: Player::One,
                    zone: Zone::Library,
                },
            ],
        };
        let game = Game::new(&defs, &setup).unwrap();
        let mut view = game.observe(Player::One);
        view.resolving = Some(ResolutionView {
            object: ObjectId(99),
            controller: Player::One,
            decision_actor: Player::One,
        });
        // A search prompt legitimately reveals these library cards to the actor.
        let mut cards = vec![];
        for (id, name) in [(2, "Island"), (3, "Mountain")] {
            let mut card = view.state.public_objects[0].clone();
            card.id = ObjectId(id);
            card.card = name.into();
            card.zone = Zone::Library;
            cards.push(card);
        }
        let mut policy = GeneralistPolicy::new(&defs);
        let prompt = ResolutionPrompt::SearchLand {
            actor: Player::One,
            cards,
        };
        assert_eq!(
            policy
                .choose(
                    &view,
                    Prompt::Resolution(&prompt),
                    &mut WorkBudget { remaining: 1000 }
                )
                .unwrap(),
            Choice::Action(Action::Resolve {
                choice: ResolutionChoice::SearchLand {
                    card: Some(ObjectId(3))
                }
            })
        );
        let empty = ResolutionPrompt::SearchLand {
            actor: Player::One,
            cards: vec![],
        };
        assert_eq!(
            policy
                .choose(
                    &view,
                    Prompt::Resolution(&empty),
                    &mut WorkBudget { remaining: 1000 }
                )
                .unwrap(),
            Choice::Action(Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: None }
            })
        );
    }
}
