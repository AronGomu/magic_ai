//! Deterministic development decisions for controlled turn and cantrip fixtures.
//! Inputs are actor-visible observations and engine prompts, never snapshots.
use crate::WorkBudget;
use mtg_core::game::*;
use std::collections::BTreeSet;

#[derive(Default)]
pub struct TurnPolicy;
impl TurnPolicy {
    pub fn turn(
        &mut self,
        view: &View,
        prompt: &TurnPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String> {
        budget.spend(1)?;
        let actor = match prompt {
            TurnPrompt::Attackers(p) => p.actor,
            TurnPrompt::Blockers(p) => p.actor,
            TurnPrompt::CombatDamage(p) => p.actor,
            TurnPrompt::Discard(p) => p.actor,
        };
        if actor != view.state.actor || view.turn.is_none() {
            return Err("turn prompt does not match actor observation".into());
        }
        Ok(match prompt {
            TurnPrompt::Attackers(p) => {
                budget.spend(p.candidates.len() as u64)?;
                budget.spend(p.destinations.len() as u64)?;
                if let Some(destination) = p
                    .destinations
                    .iter()
                    .find(|d| matches!(d, Target::Object(_)))
                {
                    Action::DeclareAttacks {
                        attacks: p
                            .candidates
                            .iter()
                            .map(|id| Attack {
                                attacker: *id,
                                destination: *destination,
                            })
                            .collect(),
                    }
                } else {
                    Action::DeclareAttackers {
                        attackers: p.candidates.clone(),
                    }
                }
            }
            TurnPrompt::Blockers(p) => {
                // Assign each blocker once, in prompt order. Menace receives two
                // available blockers together or none, never an illegal singleton.
                let mut used = BTreeSet::new();
                let mut considered = BTreeSet::new();
                let mut blocks = vec![];
                for pair in &p.legal_pairs {
                    budget.spend(1)?;
                    if !considered.insert(pair.attacker) {
                        continue;
                    }
                    let needed = if p.menace_attackers.contains(&pair.attacker) {
                        2
                    } else {
                        1
                    };
                    let mut chosen = vec![];
                    for candidate in &p.legal_pairs {
                        budget.spend(1)?;
                        if candidate.attacker == pair.attacker && !used.contains(&candidate.blocker)
                        {
                            chosen.push(candidate.clone());
                            if chosen.len() == needed {
                                break;
                            }
                        }
                    }
                    if chosen.len() == needed {
                        for block in chosen {
                            used.insert(block.blocker);
                            blocks.push(block);
                        }
                    }
                }
                Action::DeclareBlockers { blocks }
            }
            TurnPrompt::CombatDamage(p) => {
                let mut assignments = vec![];
                for source in &p.sources {
                    budget.spend(1)?;
                    let mut remaining = source.power;
                    let mut damage = vec![];
                    if let Some(destination) = source.trample_to {
                        for (blocker, lethal) in &source.trample_thresholds {
                            budget.spend(1)?;
                            let amount = remaining.min(*lethal);
                            damage.push(DamagePortion {
                                recipient: Target::Object(*blocker),
                                amount,
                            });
                            remaining -= amount;
                        }
                        damage.push(DamagePortion {
                            recipient: destination,
                            amount: remaining,
                        });
                    } else {
                        let recipient = *source
                            .recipients
                            .first()
                            .ok_or("damage source has no recipients")?;
                        damage.push(DamagePortion {
                            recipient,
                            amount: remaining,
                        });
                    }
                    assignments.push(DamageAssignment {
                        source: source.source,
                        damage,
                    });
                }
                Action::AssignCombatDamage { assignments }
            }
            TurnPrompt::Discard(p) => {
                budget.spend(p.candidates.len() as u64)?;
                if p.count > p.candidates.len() {
                    return Err("invalid discard count".into());
                }
                Action::Discard {
                    cards: p.candidates.iter().rev().take(p.count).copied().collect(),
                }
            }
        })
    }

    pub fn resolution(
        &mut self,
        view: &View,
        prompt: &ResolutionPrompt,
        budget: &mut WorkBudget,
    ) -> Result<Action, String> {
        budget.spend(1)?;
        if view.state.actor != prompt.actor()
            || view.resolving.as_ref().map(|r| r.decision_actor) != Some(prompt.actor())
        {
            return Err("resolution prompt does not match actor observation".into());
        }
        let choice = match prompt {
            ResolutionPrompt::ChooseManaColor { .. } => {
                ResolutionChoice::ChooseManaColor { color: Color::Blue }
            }
            ResolutionPrompt::DiscardHand { cards, count, .. } => ResolutionChoice::DiscardCards {
                cards: cards.iter().take(*count).map(|o| o.id).collect(),
            },
            ResolutionPrompt::SearchLibrary { cards, .. } => ResolutionChoice::SearchLibrary {
                card: cards.first().map(|o| o.id),
            },
            ResolutionPrompt::Devour(p) => {
                budget.spend(p.candidates.len() as u64)?;
                // The development policy conserves its creatures. Empty is the
                // explicit legal decline; humans can select any legal subset.
                ResolutionChoice::Devour { creatures: vec![] }
            }
            ResolutionPrompt::SacrificePermanent { candidates, .. }
            | ResolutionPrompt::ExileGreatestManaValuePermanent { candidates, .. }
            | ResolutionPrompt::ExileCreature { candidates, .. } => {
                budget.spend(candidates.len() as u64)?;
                let permanent = candidates
                    .iter()
                    .copied()
                    .min_by_key(|id| (view.mana_values.get(id).copied().unwrap_or(0), *id))
                    .ok_or("no eligible permanent")?;
                match prompt {
                    ResolutionPrompt::ExileCreature { .. } => ResolutionChoice::ExileCreature {
                        creature: permanent,
                    },
                    ResolutionPrompt::ExileGreatestManaValuePermanent { .. } => {
                        ResolutionChoice::ExilePermanent { permanent }
                    }
                    _ => ResolutionChoice::SacrificePermanent { permanent },
                }
            }
            ResolutionPrompt::ReturnSourceToHand { .. } => {
                ResolutionChoice::ReturnSourceToHand { return_card: true }
            }
            ResolutionPrompt::ReturnLinkedCardToHand { actor, cards } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::ReturnLinkedCardToHand {
                    card: cards
                        .iter()
                        .find(|card| card.owner == *actor)
                        .map(|card| card.id),
                }
            }
            ResolutionPrompt::MayPutGraveyardCardOnLibraryTop { .. } => {
                ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card: true }
            }
            ResolutionPrompt::MayPutCountersOnSource { .. } => {
                ResolutionChoice::PutCountersOnSource { put: true }
            }
            ResolutionPrompt::MayMill { .. } => ResolutionChoice::MayMill { mill: true },
            ResolutionPrompt::PutMilledCardInHand { cards, .. } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::PutMilledCardInHand {
                    card: cards.first().map(|card| card.id),
                }
            }
            ResolutionPrompt::ExilePlayPermission { cards, .. } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::ExilePlayPermission {
                    card: cards.first().ok_or("no eligible exiled card")?.id,
                }
            }
            ResolutionPrompt::Amass { armies, .. } => {
                budget.spend(armies.len() as u64)?;
                ResolutionChoice::Amass {
                    army: *armies.first().ok_or("no eligible Army")?,
                }
            }
            ResolutionPrompt::CopyTarget {
                original, targets, ..
            } if matches!(original.kind, SpellKind::ReplicatedTargeted { .. }) => {
                // Spread counter copies over enemy stack entries that the original
                // and earlier copies do not already target. No hidden inputs.
                let mut target = None;
                for candidate in targets {
                    budget.spend(1 + 2 * view.stack.len() as u64)?;
                    let enemy = view.stack.iter().any(|s| {
                        *candidate == Target::Object(s.object) && s.controller != view.state.actor
                    });
                    let covered = view.stack.iter().any(|s| s.controller == view.state.actor && matches!(s.kind, SpellKind::ReplicatedTargeted { target, .. } if target == *candidate));
                    if enemy && !covered {
                        target = Some(*candidate);
                        break;
                    }
                }
                ResolutionChoice::CopyTarget { target }
            }
            ResolutionPrompt::CastCardCopy(_) => ResolutionChoice::CastCardCopy { cast: None },
            ResolutionPrompt::CastFromGraveyard { .. } => {
                ResolutionChoice::CastFromGraveyard { cast: None }
            }
            ResolutionPrompt::CopyTarget {
                optional: true,
                targets,
                ..
            } => {
                budget.spend(targets.len() as u64)?;
                let opponent = Target::Player(view.state.actor.opponent());
                if targets.contains(&opponent) {
                    ResolutionChoice::CopyTarget {
                        target: Some(opponent),
                    }
                } else {
                    ResolutionChoice::DeclineCopy
                }
            }
            ResolutionPrompt::CopyTarget { .. } => ResolutionChoice::CopyTarget { target: None },
            ResolutionPrompt::CopyDividedTargets { original, .. } => {
                let SpellKind::DividedCreatureDamage { assignments } = &original.kind else {
                    return Err("divided copy prompt requires damage allocations".into());
                };
                budget.spend(assignments.len() as u64)?;
                ResolutionChoice::CopyDividedTargets {
                    targets: vec![None; assignments.len()],
                }
            }
            ResolutionPrompt::CopyModalTargets { original, .. } => {
                let SpellKind::ModalDamage { targets, .. } = &original.kind else {
                    return Err("modal copy prompt requires announced targets".into());
                };
                budget.spend(targets.len() as u64)?;
                ResolutionChoice::CopyModalTargets {
                    targets: vec![None; targets.len()],
                }
            }
            ResolutionPrompt::CopyModeTargets { targets, .. } => {
                budget.spend(targets.len() as u64)?;
                ResolutionChoice::CopyModalTargets {
                    targets: vec![None; targets.len()],
                }
            }
            ResolutionPrompt::CopyGraveyardTargets { original, .. } => {
                let SpellKind::LinkedGraveyardExile { cards, .. } = &original.kind else {
                    return Err("graveyard copy prompt requires announced cards".into());
                };
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::CopyGraveyardTargets {
                    cards: vec![None; cards.len()],
                }
            }
            ResolutionPrompt::Attach { .. } => ResolutionChoice::Attach { attach: true },
            ResolutionPrompt::AttachCreatedToken { creatures, .. } => {
                ResolutionChoice::AttachCreatedToken {
                    creature: Some(*creatures.first().ok_or("no eligible created token")?),
                }
            }
            ResolutionPrompt::LookAtLibrary { .. }
            | ResolutionPrompt::LookAtRandomHandCard { .. } => ResolutionChoice::AcknowledgeLook,
            ResolutionPrompt::SearchNameAndExile {
                actor,
                player,
                candidates,
                ..
            } => {
                budget.spend(candidates.len() as u64)?;
                ResolutionChoice::ExileNamed {
                    cards: if actor == player {
                        vec![]
                    } else {
                        candidates.clone()
                    },
                }
            }
            ResolutionPrompt::NameCard { source, .. } => {
                let mut name = None;
                for object in &view.state.public_objects {
                    budget.spend(1)?;
                    if object.controller != view.state.actor
                        && object.zone == mtg_core::Zone::Battlefield
                        && !object.token
                    {
                        name = Some(object.card.clone());
                        break;
                    }
                }
                budget.spend(view.state.public_objects.len() as u64)?;
                ResolutionChoice::NameCard {
                    name: name
                        .or_else(|| {
                            view.state
                                .public_objects
                                .iter()
                                .find(|o| o.id == *source)
                                .map(|o| o.card.clone())
                        })
                        .ok_or("naming source missing")?,
                }
            }
            ResolutionPrompt::NameNonlandCard { source, .. } => {
                // Use the public spell's own name as a deterministic blind guess.
                budget.spend(view.state.public_objects.len() as u64)?;
                let spell = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == *source)
                    .ok_or("naming spell missing")?;
                ResolutionChoice::NameCard {
                    name: spell.card.clone(),
                }
            }
            ResolutionPrompt::RevealHandDiscardNonland { candidates, .. } => {
                budget.spend(candidates.len() as u64)?;
                ResolutionChoice::Discard {
                    card: candidates.first().copied(),
                }
            }
            ResolutionPrompt::RevealAndKeep { candidates, .. } => {
                budget.spend(candidates.len() as u64)?;
                ResolutionChoice::RevealAndKeep {
                    card: candidates.first().copied(),
                }
            }
            ResolutionPrompt::PayMana {
                cost,
                available,
                mana_sources,
                ..
            } => {
                budget.spend(6)?;
                if cost.mana_payment(*available).is_some() {
                    ResolutionChoice::PayMana {
                        payment: Some(crate::rules::payment(cost, *available, budget)?),
                    }
                } else if let Some((source, mana)) = {
                    let missing_required = cost
                        .required
                        .iter()
                        .zip(available)
                        .any(|(required, pool)| required > pool);
                    budget.spend(mana_sources.len() as u64)?;
                    mana_sources
                        .iter()
                        .filter(|source| {
                            source.damage_controller == 0
                                || view.state.life[view.state.actor.index()]
                                    > i32::from(source.damage_controller)
                        })
                        .filter_map(|source| {
                            let mana = source.choices.iter().copied().find(|mana| {
                                !missing_required
                                    || available[mana.index()] < cost.required[mana.index()]
                            })?;
                            Some((source, mana))
                        })
                        .min_by_key(|(source, _)| {
                            (
                                source.cost == mtg_core::game::ManaActivationCost::TapSacrifice,
                                source.damage_controller,
                            )
                        })
                } {
                    budget.spend(1)?;
                    ResolutionChoice::TapMana {
                        source: source.source,
                        mana,
                    }
                } else {
                    ResolutionChoice::PayMana { payment: None }
                }
            }
            ResolutionPrompt::PayLife {
                target,
                amount,
                can_pay,
                ..
            } => {
                budget.spend(1)?;
                ResolutionChoice::PayLife {
                    pay: *can_pay
                        && !view.spell_is_uncounterable(*target)
                        && (*amount == 0
                            || view.state.life[view.state.actor.index()] > i32::from(*amount)),
                }
            }
            ResolutionPrompt::PayEnergy { .. } => {
                budget.spend(1)?;
                ResolutionChoice::PayEnergy { pay: true }
            }
            ResolutionPrompt::Surveil {
                cards, recoverable, ..
            } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::Surveil {
                    graveyard: recoverable.clone(),
                    top: cards
                        .iter()
                        .map(|c| c.id)
                        .filter(|id| !recoverable.contains(id))
                        .collect(),
                }
            }
            ResolutionPrompt::Scry { cards, .. } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::Scry {
                    top: cards.iter().map(|c| c.id).collect(),
                    bottom: vec![],
                }
            }
            ResolutionPrompt::RevealTop {
                would_transform, ..
            } => {
                budget.spend(1)?;
                ResolutionChoice::RevealTop {
                    reveal: *would_transform,
                }
            }
            ResolutionPrompt::MayRevealTopToCounterSpell { spell, .. } => {
                budget.spend(1)?;
                ResolutionChoice::RevealTop {
                    reveal: view.stack.iter().any(|item| item.object == *spell)
                        && !view.spell_is_uncounterable(*spell),
                }
            }
            ResolutionPrompt::MaySearchLand { actor } => {
                budget.spend(1)?;
                ResolutionChoice::MaySearchLand {
                    search: view.state.library_sizes[actor.index()] > 0,
                }
            }
            ResolutionPrompt::SearchLand {
                cards, searcher, ..
            } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::SearchLand {
                    card: cards
                        .first()
                        .filter(|_| searcher.is_none_or(|p| p == view.state.actor))
                        .map(|c| c.id),
                }
            }
            ResolutionPrompt::HandToTop {
                candidates, count, ..
            } => {
                budget.spend(candidates.len() as u64)?;
                if *count > candidates.len() {
                    return Err("invalid hand-to-top count".into());
                }
                ResolutionChoice::Order {
                    cards: candidates.iter().rev().take(*count).copied().collect(),
                }
            }
            ResolutionPrompt::OrderTop { cards, .. } => {
                budget.spend(cards.len() as u64)?;
                ResolutionChoice::Order {
                    cards: cards.iter().map(|c| c.id).collect(),
                }
            }
            ResolutionPrompt::Keep { cards, count, .. } => {
                budget.spend(cards.len() as u64)?;
                if *count > cards.len() {
                    return Err("invalid keep count".into());
                }
                ResolutionChoice::Keep {
                    hand: cards.iter().take(*count).map(|c| c.id).collect(),
                    bottom: cards.iter().skip(*count).map(|c| c.id).collect(),
                }
            }
            ResolutionPrompt::KeepOneAndGraveyard { cards, .. } => {
                budget.spend(cards.len() as u64)?;
                let (card, rest) = cards.split_first().ok_or("no library cards to keep")?;
                ResolutionChoice::KeepOneAndGraveyard {
                    card: card.id,
                    graveyard: rest.iter().map(|card| card.id).collect(),
                }
            }
            ResolutionPrompt::Shuffle { .. } => ResolutionChoice::Shuffle { shuffle: false },
        };
        Ok(Action::Resolve { choice })
    }
}
