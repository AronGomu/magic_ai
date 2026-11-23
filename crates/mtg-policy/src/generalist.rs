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

    /// Suggest public sources of protection before an ordinary cast. The host
    /// must find an activation that can be paid for while retaining the cast.
    fn next_spell_protection(
        &self,
        _view: &View,
        _cast: &Action,
        _budget: &mut WorkBudget,
    ) -> Result<Vec<ObjectId>, String> {
        Ok(vec![])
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
    protection_sources: BTreeSet<String>,
}
impl GeneralistPolicy {
    pub fn new(definitions: &Definitions) -> Self {
        Self {
            staged: ControlledPolicy::new(definitions),
            definitions: definitions.clone(),
            protection_sources: definitions
                .iter()
                .filter_map(|(name, definition)| match definition {
                    Definition::UtilityLand { tap_ability, .. }
                        if protects_next_spell(&tap_ability.instructions) =>
                    {
                        Some(name.clone())
                    }
                    _ => None,
                })
                .collect(),
        }
    }

    fn choose_staged(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        funding: FundingMode,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        if let Prompt::Priority(p) = prompt
            && p.actor == view.state.actor
            && p.actor == view.state.priority
            && view.stack.last().is_some_and(|spell| {
                spell.controller == p.actor
                    && matches!(&spell.kind, SpellKind::Ability { instructions, .. }
                        if protects_next_spell(instructions))
            })
        {
            // Let the ability resolve before spending the mana left for the cast.
            budget.spend(1)?;
            return Ok(Choice::Action(Action::Pass));
        }
        self.staged
            .choose_with_funding(view, prompt, funding, budget)
    }

    fn open_blue_mana(&self, view: &View, budget: &mut WorkBudget) -> Result<bool, String> {
        let opponent = view.state.actor.opponent();
        if view.mana[opponent.index()][Mana::Blue.index()] > 0 {
            return Ok(true);
        }
        budget.spend(view.state.public_objects.len() as u64)?;
        for object in &view.state.public_objects {
            if object.zone != Zone::Battlefield || object.controller != opponent || object.tapped {
                continue;
            }
            let Some(current) = view.characteristics.get(&object.id) else {
                continue;
            };
            if current.types.contains(&CardType::Land)
                && current.subtypes.contains(BasicLandType::Island.subtype())
            {
                return Ok(true);
            }
            if current.abilities.contains("printed")
                && let Some(ability) = self
                    .definitions
                    .get(&object.card)
                    .and_then(Definition::mana_ability)
            {
                budget.spend(ability.choices.len() as u64)?;
                if ability.choices.contains(&Mana::Blue) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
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

fn protects_next_spell(instructions: &[Instruction]) -> bool {
    matches!(
        instructions,
        [Instruction::NextSpellCantBeCounteredThisTurn]
    )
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
        self.choose_staged(view, prompt, FundingMode::Announce, budget)
    }

    fn next_spell_protection(
        &self,
        view: &View,
        cast: &Action,
        budget: &mut WorkBudget,
    ) -> Result<Vec<ObjectId>, String> {
        let actor = view.state.actor;
        if self.protection_sources.is_empty()
            || view.state.priority != actor
            || !view.stack.is_empty()
            || !view.turn.as_ref().is_some_and(|t| {
                t.active == actor && matches!(t.step, Step::PrecombatMain | Step::PostcombatMain)
            })
            || view.next_spell_uncounterable.contains(&actor)
            || view.uncounterable_players.contains(&actor)
            || view.state.hand_sizes[actor.opponent().index()] == 0
        {
            return Ok(vec![]);
        }
        let (Action::CastCreature { spell, .. }
        | Action::CastCreatureWithDelve { spell, .. }
        | Action::CastCreatureWithConvoke { spell, .. }
        | Action::CastSpell { spell, .. }
        | Action::CastSpellPaid { spell, .. }) = cast
        else {
            return Ok(vec![]);
        };
        // Spend the extra tempo on a substantial cast from hand. An opponent
        // with cards and open blue mana is a risk signal from public information.
        budget.spend(view.state.own_hand.len() as u64)?;
        if view.mana_values.get(spell).is_none_or(|&value| value < 2)
            || !view.state.own_hand.iter().any(|card| card.id == *spell)
        {
            return Ok(vec![]);
        }
        budget.spend(view.state.public_objects.len() as u64)?;
        let sources: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == actor
                    && !object.tapped
                    && self.protection_sources.contains(&object.card)
            })
            .map(|object| object.id)
            .collect();
        if sources.is_empty() || !self.open_blue_mana(view, budget)? {
            return Ok(vec![]);
        }
        Ok(sources)
    }

    fn choose(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        let Prompt::Resolution(p) = prompt else {
            return self.choose_staged(view, prompt, FundingMode::Staged, budget);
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
            ResolutionPrompt::KeepOneAndGraveyard { cards, .. } => {
                let need = self.needs_land(view, budget)?;
                let ranked = self.rank(cards, need, budget)?;
                ResolutionChoice::KeepOneAndGraveyard {
                    card: ranked[0],
                    graveyard: ranked[1..].to_vec(),
                }
            }
            ResolutionPrompt::OrderTop { cards, .. } => {
                let need = self.needs_land(view, budget)?;
                ResolutionChoice::Order {
                    cards: self.rank(cards, need, budget)?,
                }
            }
            ResolutionPrompt::Scry { cards, .. } => {
                let need_land = self.needs_land(view, budget)?;
                let ranked = self.rank(cards, need_land, budget)?;
                let keep = if cards.len() == view.state.library_sizes[view.state.actor.index()] {
                    cards.len()
                } else {
                    budget.spend(cards.len() as u64)?;
                    cards
                        .iter()
                        .filter(|card| self.land(&card.card) == need_land)
                        .count()
                };
                ResolutionChoice::Scry {
                    top: ranked[..keep].to_vec(),
                    bottom: ranked[keep..].to_vec(),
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
            ResolutionPrompt::Surveil {
                cards, recoverable, ..
            } => {
                let need = self.needs_land(view, budget)?;
                budget.spend(cards.len() as u64)?;
                let (mut keep, mut bin): (Vec<_>, Vec<_>) = cards
                    .iter()
                    .partition(|o| !recoverable.contains(&o.id) && self.land(&o.card) == need);
                let draw = match view.stack.last().map(|spell| &spell.kind) {
                    Some(
                        SpellKind::Instructions { instructions, .. }
                        | SpellKind::ModalInstructions { instructions, .. },
                    ) => match instructions.last() {
                        Some(Instruction::Draw { count }) => *count,
                        _ => 0,
                    },
                    Some(SpellKind::Ability { instructions, .. })
                        if instructions.last()
                            == Some(&Instruction::DrawForOpponentsWhoLostLifeThisTurn) =>
                    {
                        usize::from(view.turn.as_ref().is_some_and(|turn| {
                            turn.life_lost_this_turn[view.state.actor.opponent().index()]
                        }))
                    }
                    _ => 0,
                };
                let remaining =
                    view.state.library_sizes[view.state.actor.index()].saturating_sub(bin.len());
                let keep_for_draw = draw.saturating_sub(remaining).min(bin.len());
                keep.extend(bin.drain(..keep_for_draw));
                ResolutionChoice::Surveil {
                    graveyard: bin.iter().map(|o| o.id).collect(),
                    top: keep.iter().map(|o| o.id).collect(),
                }
            }
            ResolutionPrompt::SearchLand {
                cards, searcher, ..
            } if searcher.is_none_or(|p| p == view.state.actor) => {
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
            searcher: None,
            seen: vec![],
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
            searcher: None,
            seen: vec![],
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
