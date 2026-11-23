//! A single staged policy for development fixtures. It does not certify decks.
use crate::{
    WorkBudget,
    decisions::TurnPolicy,
    opening::{LandCountPolicy, OpeningPolicy},
    rules::{
        DamagePolicy, RulesPolicy, cast_actor, first_alternative_payment,
        first_discard_or_life_payment, payment,
    },
};
use mtg_core::{ObjectId, PublicObject, game::*};
use std::collections::BTreeMap;

/// The host obtains the next requested prompt from the authoritative engine.
/// No Game, Snapshot, library order or random tape enters this interface.
pub enum Prompt<'a> {
    Replacement(&'a ReplacementPrompt),
    Legend(&'a LegendPrompt),
    DividedDamage(&'a DividedDamagePrompt),
    Modal(&'a ModalPrompt),
    ModeCast { mode: usize, cast: &'a CastPrompt },
    TieredCast(&'a TieredCastPrompt),
    SplitCast(&'a SplitCastPrompt),
    ClassLevel(&'a ClassLevelPrompt),
    TriggerTarget(&'a TriggerTargetPrompt),
    Equip(&'a EquipPrompt),
    Fortify(&'a FortifyPrompt),
    ArtifactActivation(&'a ArtifactActivationPrompt),
    ArtifactReturn(&'a ArtifactReturnPrompt),
    TapActivation(&'a TapAbilityPrompt),
    Crew(&'a CrewPrompt),
    SacrificeActivation(&'a SacrificeActivationPrompt),
    ChannelActivation(&'a ChannelActivationPrompt),
    Ninjutsu(&'a NinjutsuPrompt),
    Triggers(&'a TriggerPrompt),
    Opening(&'a OpeningPrompt),
    Turn(&'a TurnPrompt),
    SiegeCast(&'a SiegeCastPrompt),
    Resolution(&'a ResolutionPrompt),
    ResolutionCast(&'a ResolutionCastOptions),
    Priority(&'a PriorityPrompt),
    Mana(&'a ManaPrompt),
    Activation(&'a ActivationPrompt),
    TargetedCast(&'a CastPrompt),
    CreatureCast(&'a CostPrompt),
    SpellCast(&'a CostPrompt),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    DividedDamageCast(ObjectId),
    ModalCast(ObjectId),
    ModeCast { spell: ObjectId, mode: usize },
    TieredCast(ObjectId),
    SplitCast(ObjectId),
    ClassSource(ObjectId),
    EquipSource(ObjectId),
    FortifySource(ObjectId),
    ArtifactSource(ObjectId),
    ArtifactReturnSource(ObjectId),
    TapAbilitySource(ObjectId),
    CrewSource(ObjectId),
    SacrificeSource(ObjectId),
    ChannelSource(ObjectId),
    NinjutsuSource(ObjectId),
    Action(Action),
    TargetedCast(ObjectId),
    CreatureCast(ObjectId),
    SpellCast(ObjectId),
    ManaSource(ObjectId),
    AbilitySource(ObjectId),
}
fn playable_cards(view: &View) -> impl Iterator<Item = &mtg_core::PublicObject> {
    let exiled = |card| {
        view.state
            .public_objects
            .iter()
            .find(|o| o.id == card && o.zone == mtg_core::Zone::Exile)
    };
    view.state
        .own_hand
        .iter()
        .chain(
            view.exile_play_permissions
                .iter()
                .filter(|p| {
                    p.player == view.state.actor
                        && view.turn.as_ref().is_some_and(|t| t.number == p.turn)
                })
                .filter_map(move |p| exiled(p.card)),
        )
        .chain(
            view.adventure_permissions
                .iter()
                .chain(&view.found_card_play_permissions)
                .filter(|(_, player)| **player == view.state.actor)
                .filter_map(move |(&card, _)| exiled(card)),
        )
}
fn exile_lookup_work(view: &View) -> u64 {
    (view.exile_play_permissions.len()
        + view.adventure_permissions.len()
        + view.found_card_play_permissions.len()) as u64
        * view.state.public_objects.len() as u64
}
fn playable_lookup_work(view: &View) -> u64 {
    view.state.own_hand.len() as u64 + exile_lookup_work(view)
}

fn casting_card<'a>(
    view: &'a View,
    spell: ObjectId,
    budget: &mut WorkBudget,
) -> Result<Option<&'a PublicObject>, String> {
    if view.resolving.is_some() {
        budget.spend(view.state.public_objects.len() as u64)?;
        Ok(view.state.public_objects.iter().find(|object| {
            object.id == spell
                && object.zone == mtg_core::Zone::Graveyard
                && object.owner == view.state.actor
        }))
    } else {
        budget.spend(playable_lookup_work(view))?;
        Ok(playable_cards(view).find(|object| object.id == spell))
    }
}

fn vehicle_action(
    view: &View,
    p: &PriorityPrompt,
    budget: &mut WorkBudget,
) -> Result<Option<Choice>, String> {
    let attack = view.turn.as_ref().is_some_and(|turn| {
        turn.active == p.actor && matches!(turn.step, Step::PrecombatMain | Step::BeginningCombat)
    });
    let block = view.turn.as_ref().is_some_and(|turn| {
        turn.step == Step::DeclareAttackers
            && turn
                .combat
                .attackers
                .values()
                .any(|a| a.defending_player == Some(p.actor))
    });
    let creature = |id| {
        view.characteristics
            .get(&id)
            .is_some_and(|c| c.types.contains(&CardType::Creature))
    };
    if view.stack.is_empty() && (attack || block) {
        let public = &view.state.public_objects;
        budget.spend(p.crew_sources.len() as u64 * (1 + 2 * public.len() as u64))?;
        for option in &p.crew_sources {
            if creature(option.source) || (attack && !option.ready_to_attack) {
                continue;
            }
            let Some(object) = public.iter().find(|o| o.id == option.source && !o.tapped) else {
                continue;
            };
            // The registered Vehicle needs a linked card to survive animation.
            let link = ExileLink {
                source: object.id,
                copy: object.permanent_copy,
            };
            if public.iter().any(|o| o.exiled_with == Some(link)) {
                return Ok(Some(Choice::CrewSource(object.id)));
            }
        }
    }
    budget.spend(p.graveyard_exile_sources.len() as u64)?;
    Ok(p.graveyard_exile_sources
        .iter()
        .find(|option| option.has_targets && (!(attack || block) || !creature(option.source)))
        .map(|option| Choice::ArtifactSource(option.source)))
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FundingMode {
    Legacy,
    Staged,
    Announce,
}

pub struct DelvePayment {
    pub mana: [u16; 6],
    pub exile: Vec<ObjectId>,
}

pub struct ConvokePayment {
    pub creatures: Vec<ObjectId>,
    pub exile: Vec<ObjectId>,
}

pub fn choose_convoke_payment(
    convoke: &ConvokePrompt,
    delve: Option<&DelvePrompt>,
    cost: &ManaCost,
    budget: &mut WorkBudget,
) -> Result<Option<ConvokePayment>, String> {
    let cards = delve.map_or(&[][..], |delve| delve.candidates.as_slice());
    budget.spend(1024 + convoke.candidates.len() as u64 + cards.len() as u64)?;
    Ok(convoke
        .payment(cost, cards.len())
        .map(|(creatures, count)| ConvokePayment {
            creatures,
            exile: cards.iter().take(count).map(|card| card.object).collect(),
        }))
}

/// Prefer exiling spells for their entry benefit. Use other cards only when
/// needed to make the chosen mana pool sufficient.
pub fn choose_delve_payment(
    delve: &DelvePrompt,
    cost: &ManaCost,
    available: [u16; 6],
    budget: &mut WorkBudget,
) -> Result<Option<DelvePayment>, String> {
    budget.spend(2 * delve.candidates.len() as u64 + if cost.has_hybrid() { 1024 } else { 12 })?;
    let total = u32::from(cost.generic)
        + cost
            .required
            .into_iter()
            .chain(cost.hybrid)
            .chain(cost.phyrexian)
            .map(u32::from)
            .sum::<u32>();
    let short = total.saturating_sub(available.into_iter().map(u32::from).sum());
    if short > u32::from(cost.generic) || short as usize > delve.candidates.len() {
        return Ok(None);
    }
    let (spells, other): (Vec<_>, Vec<_>) =
        delve.candidates.iter().partition(|c| c.instant_or_sorcery);
    let count = spells
        .len()
        .max(short as usize)
        .min(usize::from(cost.generic));
    let mut remaining = cost.clone();
    remaining.generic -= count as u16;
    Ok(remaining.mana_payment(available).map(|mana| DelvePayment {
        mana,
        exile: spells
            .into_iter()
            .chain(other)
            .take(count)
            .map(|c| c.object)
            .collect(),
    }))
}

/// Choose cards that add the most uncovered types, breaking ties in prompt order.
pub fn choose_escape_exiles(
    escape: &EscapePrompt,
    budget: &mut WorkBudget,
) -> Result<Option<Vec<ObjectId>>, String> {
    let mut covered = std::collections::BTreeSet::new();
    let mut exile = Vec::new();
    while covered.len() < escape.minimum_card_types {
        budget.spend(1 + 9 * escape.candidates.len() as u64)?;
        let best = escape
            .candidates
            .iter()
            .rev()
            .map(|card| (card.types.difference(&covered).count(), card))
            .max_by_key(|&(adds, _)| adds);
        let Some((1.., card)) = best else {
            return Ok(None);
        };
        covered.extend(&card.types);
        exile.push(card.object);
    }
    Ok(Some(exile))
}

fn announce_cast_payment(
    cost: &ManaCost,
    available: [u16; 6],
    mana_payable: bool,
    phyrexian: Option<&PhyrexianPrompt>,
    alternative: Option<&AlternativePrompt>,
    budget: &mut WorkBudget,
) -> Result<CastPayment, String> {
    budget.spend(1)?;
    if !mana_payable || matches!(alternative, Some(AlternativePrompt::WithoutManaCost)) {
        if let Some(phyrexian) = phyrexian {
            budget.spend(10)?;
            let mut remaining = phyrexian.maximum_life_symbols;
            let mut life_symbols = [0; 5];
            // Prefer symbols that the existing pool cannot cover. Announce
            // the life choice before the host tries any mana abilities.
            for i in 0..5 {
                let surplus = available[i].saturating_sub(cost.required[i]);
                let unpaid = cost.phyrexian[i].saturating_sub(surplus);
                life_symbols[i] = remaining.min(u32::from(unpaid)) as u16;
                remaining -= u32::from(life_symbols[i]);
            }
            for (symbols, printed) in life_symbols.iter_mut().zip(cost.phyrexian) {
                let extra = remaining.min(u32::from(printed - *symbols));
                *symbols += extra as u16;
                remaining -= extra;
            }
            if life_symbols != [0; 5] {
                return Ok(CastPayment::Phyrexian {
                    life_symbols,
                    payment: [0; 6],
                });
            }
        }
        if let Some(alternative) = alternative {
            return Ok(CastPayment::AlternativeAndMana {
                alternative: first_alternative_payment(alternative)?,
                payment: [0; 6],
            });
        }
    }
    Ok(CastPayment::Mana([0; 6]))
}

fn targeted_action(
    view: &View,
    prompt: &CastPrompt,
    funding: FundingMode,
    budget: &mut WorkBudget,
) -> Result<Action, String> {
    if funding != FundingMode::Announce {
        return DamagePolicy.cast(view, prompt, budget);
    }
    if let Some((target, _)) = DamagePolicy::kicker_target(view, prompt, budget)? {
        return Ok(Action::CastKicked {
            spell: prompt.spell,
            target,
            payment: [0; 6],
        });
    }
    let (target, recipient) = DamagePolicy::target(view, prompt, budget)?;
    let payment = if let Some(additional) = &prompt.discard_or_life {
        budget.spend(1)?;
        CastPayment::ManaAndAdditional {
            additional: first_discard_or_life_payment(additional)?,
            payment: [0; 6],
        }
    } else {
        announce_cast_payment(
            &prompt.cost,
            prompt.available,
            prompt.mana_payable,
            prompt.phyrexian.as_ref(),
            prompt.alternative.as_ref(),
            budget,
        )?
    };
    Ok(prompt.targeted_action(target, recipient, payment))
}

pub struct ControlledPolicy {
    sacrifice_abilities: std::collections::BTreeMap<String, Vec<SacrificeAbility>>,
    loyalty_abilities: std::collections::BTreeMap<String, Vec<LoyaltyAbility>>,
    subtypes: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    graveyard_exile: std::collections::BTreeSet<String>,
    conditional_removal: std::collections::BTreeMap<String, (u32, u32)>,
    mana_abilities: std::collections::BTreeMap<String, ManaAbility>,
    land_effects: std::collections::BTreeMap<String, Effect>,
    graveyard_sweep_taps: std::collections::BTreeSet<String>,
    legendary: std::collections::BTreeSet<String>,
    mana_producing_spells: std::collections::BTreeMap<String, ManaProduction>,
    nonbasic_damage: std::collections::BTreeMap<String, u16>,
    artifact_sweeps: std::collections::BTreeSet<String>,
    life_cost_creature_sweeps: std::collections::BTreeSet<String>,
    untargeted_sacrifices: std::collections::BTreeMap<String, SacrificeFilter>,
    modes: std::collections::BTreeMap<String, Vec<Effect>>,
    types: std::collections::BTreeMap<String, std::collections::BTreeSet<CardType>>,
    opening: LandCountPolicy,
    costs: std::collections::BTreeMap<String, ManaCost>,
    staged_casts: std::collections::BTreeSet<String>,
    sorceries: std::collections::BTreeSet<String>,
    counters: std::collections::BTreeMap<String, CounterKind>,
    attachment_costs: std::collections::BTreeMap<String, (CardType, ManaCost)>,
    class_costs: std::collections::BTreeMap<String, Vec<ManaCost>>,
    nonbasic_lands: std::collections::BTreeSet<String>,
    auras: std::collections::BTreeSet<String>,
    friendly_bounce: std::collections::BTreeSet<String>,
    creature_removal: std::collections::BTreeSet<String>,
    creature_or_planeswalker_removal: std::collections::BTreeSet<String>,
}
#[derive(Clone, Copy)]
enum ManaProduction {
    Fixed(Mana, u16),
    GraveyardThreshold {
        mana: Mana,
        minimum: usize,
        satisfied: u16,
        otherwise: u16,
    },
}

impl ManaProduction {
    fn from_instructions(instructions: &[Instruction]) -> Option<Self> {
        match instructions {
            [Instruction::AddMana { mana, amount }] => Some(Self::Fixed(*mana, *amount)),
            [
                Instruction::Conditional {
                    condition: Condition::ControllerGraveyardCards { minimum },
                    satisfied,
                    otherwise,
                },
            ] => match (satisfied.as_slice(), otherwise.as_slice()) {
                (
                    [
                        Instruction::AddMana {
                            mana,
                            amount: satisfied,
                        },
                    ],
                    [
                        Instruction::AddMana {
                            mana: other_mana,
                            amount: otherwise,
                        },
                    ],
                ) if mana == other_mana => Some(Self::GraveyardThreshold {
                    mana: *mana,
                    minimum: *minimum,
                    satisfied: *satisfied,
                    otherwise: *otherwise,
                }),
                _ => None,
            },
            _ => None,
        }
    }

    fn project(self, view: &View, budget: &mut WorkBudget) -> Result<(Mana, u16), String> {
        Ok(match self {
            Self::Fixed(mana, amount) => (mana, amount),
            Self::GraveyardThreshold {
                mana,
                minimum,
                satisfied,
                otherwise,
            } => {
                budget.spend(view.state.public_objects.len() as u64)?;
                let count = view
                    .state
                    .public_objects
                    .iter()
                    .filter(|card| {
                        card.zone == mtg_core::Zone::Graveyard
                            && card.owner == view.state.actor
                            && !card.token
                            && !card.spell_copy
                            && !card.card_copy
                    })
                    .take(minimum)
                    .count();
                (
                    mana,
                    if count == minimum {
                        satisfied
                    } else {
                        otherwise
                    },
                )
            }
        })
    }
}

#[derive(Clone, Copy)]
enum CounterKind {
    Spell,
    InstantOrSorcery,
    Noncreature,
    CreatureByStats(i32),
    ManaValue(u32),
    ManaValueAtMost(u32),
    Ability,
    TriggeredOrColorless,
}
impl CounterKind {
    fn accepts(self, spell: &Spell, view: &View) -> bool {
        let kind = &spell.kind;
        match self {
            Self::Spell => !kind.is_ability(),
            Self::InstantOrSorcery => {
                !kind.is_ability()
                    && view.characteristics.get(&spell.object).is_some_and(|c| {
                        c.types.contains(&CardType::Instant) || c.types.contains(&CardType::Sorcery)
                    })
            }
            Self::Noncreature => {
                !kind.is_ability()
                    && view
                        .characteristics
                        .get(&spell.object)
                        .is_some_and(|c| !c.types.contains(&CardType::Creature))
            }
            Self::ManaValue(value) => {
                !kind.is_ability() && view.mana_values.get(&spell.object) == Some(&value)
            }
            Self::ManaValueAtMost(maximum) => {
                !kind.is_ability()
                    && view
                        .mana_values
                        .get(&spell.object)
                        .is_some_and(|value| *value <= maximum)
            }
            Self::CreatureByStats(maximum) => {
                !kind.is_ability()
                    && view.characteristics.get(&spell.object).is_some_and(|c| {
                        c.types.contains(&CardType::Creature)
                            && c.stats.is_some_and(|(power, toughness)| {
                                power <= maximum || toughness <= maximum
                            })
                    })
            }
            Self::Ability => kind.is_ability(),
            Self::TriggeredOrColorless => {
                kind.is_triggered_ability()
                    || (!kind.is_ability()
                        && view
                            .characteristics
                            .get(&spell.object)
                            .is_some_and(|c| c.colors.is_empty()))
            }
        }
    }
}
impl ControlledPolicy {
    fn opposing_damageable_permanent(
        actor: mtg_core::Player,
        object: &layers::Characteristics,
    ) -> bool {
        object.zone == mtg_core::Zone::Battlefield
            && object.controller == actor.opponent()
            && (object.types.contains(&CardType::Creature)
                || object.types.contains(&CardType::Planeswalker))
    }

    fn useful_removal(
        &self,
        view: &View,
        name: &str,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        if self.creature_or_planeswalker_removal.contains(name) {
            // Priority and mana prompts precede the source-specific target prompt.
            budget.spend(view.characteristics.len() as u64)?;
            return Ok(view
                .characteristics
                .values()
                .any(|object| Self::opposing_damageable_permanent(view.state.actor, object)));
        }
        if self.creature_removal.contains(name) {
            budget.spend(view.creatures.len() as u64 * view.state.public_objects.len() as u64)?;
            return Ok(view.creatures.iter().any(|creature| {
                view.state.public_objects.iter().any(|object| {
                    object.id == creature.object
                        && object.controller != view.state.actor
                        && self.removal_can_affect(view, name, object)
                })
            }));
        }
        Ok(true)
    }

    fn removal_can_affect(
        &self,
        view: &View,
        spell: &str,
        object: &mtg_core::PublicObject,
    ) -> bool {
        self.conditional_removal
            .get(spell)
            .is_none_or(|&(normal, revolt)| {
                let limit = if view.permanent_left_battlefield_this_turn[view.state.actor.index()] {
                    revolt
                } else {
                    normal
                };
                view.mana_values
                    .get(&object.id)
                    .is_some_and(|value| *value <= limit)
            })
    }
    fn modal_targets(
        &self,
        view: &View,
        effect: &Effect,
        budget: &mut WorkBudget,
    ) -> Result<Vec<Target>, String> {
        if matches!(
            effect,
            Effect::CounterSpellByControllerGraveyardSize
                | Effect::DestroyCreatureByControllerGraveyardSize
        ) {
            let opponent = view.state.actor.opponent();
            budget.spend(view.state.public_objects.len() as u64)?;
            let limit = view
                .state
                .public_objects
                .iter()
                .filter(|object| {
                    object.zone == mtg_core::Zone::Graveyard
                        && object.owner == opponent
                        && !object.token
                        && !object.spell_copy
                        && !object.card_copy
                })
                .count();
            let within_limit = |id| {
                view.mana_values
                    .get(&id)
                    .is_some_and(|value| *value as usize <= limit)
            };
            return Ok(
                if *effect == Effect::CounterSpellByControllerGraveyardSize {
                    budget.spend(view.stack.len() as u64)?;
                    view.stack
                        .iter()
                        .filter(|spell| {
                            spell.controller == opponent
                                && !spell.kind.is_ability()
                                && !view.uncounterable_players.contains(&opponent)
                                && !view.uncounterable_spells.contains(&spell.object)
                                && within_limit(spell.object)
                        })
                        .map(|spell| Target::Object(spell.object))
                        .collect()
                } else {
                    budget.spend(view.characteristics.len() as u64)?;
                    view.characteristics
                        .iter()
                        .filter(|(id, object)| {
                            object.zone == mtg_core::Zone::Battlefield
                                && object.controller == opponent
                                && object.types.contains(&CardType::Creature)
                                && !object.abilities.contains("Indestructible")
                                && within_limit(**id)
                        })
                        .map(|(&id, _)| Target::Object(id))
                        .collect()
                },
            );
        }
        if matches!(effect, Effect::TargetOpponentDiscard { .. }) {
            return Ok(vec![Target::Player(view.state.actor.opponent())]);
        }
        if matches!(
            effect,
            Effect::SurveilThenDraw { .. }
                | Effect::LookKeepOneAndGraveyard { .. }
                | Effect::DamageEachCreatureAndPlaneswalker { .. }
                | Effect::DestroyArtifactsWithManaValueAtMost { .. }
                | Effect::EachOpponentSacrifices { .. }
        ) {
            return Ok(vec![]);
        }
        let mut targets = vec![];
        for object in &view.state.public_objects {
            budget.spend(1)?;
            if object.controller == view.state.actor {
                continue;
            }
            let useful = match effect {
                Effect::CounterIfColor { color } | Effect::CounterSpellOfColor { color } => {
                    budget.spend(view.stack.len() as u64)?;
                    view.characteristics
                        .get(&object.id)
                        .is_some_and(|c| c.colors.contains(color))
                        && view.stack.iter().any(|s| {
                            s.object == object.id
                                && !s.kind.is_ability()
                                && s.controller != view.state.actor
                        })
                }
                Effect::DestroyIfColor { color } | Effect::DestroyPermanentOfColor { color } => {
                    object.zone == mtg_core::Zone::Battlefield
                        && view
                            .characteristics
                            .get(&object.id)
                            .is_some_and(|c| c.colors.contains(color))
                }
                Effect::DestroyArtifact => {
                    object.zone == mtg_core::Zone::Battlefield
                        && view
                            .characteristics
                            .get(&object.id)
                            .is_some_and(|c| c.types.contains(&CardType::Artifact))
                }
                Effect::DamageCreature { .. } => {
                    budget.spend(view.creatures.len() as u64)?;
                    view.creatures.iter().any(|c| c.object == object.id)
                }
                Effect::DamageEachTarget { amount, .. } => {
                    budget.spend(view.creatures.len() as u64)?;
                    object.zone == mtg_core::Zone::Battlefield
                        && view.creatures.iter().any(|c| {
                            c.object == object.id
                                && i64::from(c.toughness) - i64::from(c.damage)
                                    <= i64::from(*amount)
                        })
                }
                Effect::ReturnNonlandPermanent => {
                    object.zone == mtg_core::Zone::Battlefield
                        && view
                            .characteristics
                            .get(&object.id)
                            .is_some_and(|c| !c.types.contains(&CardType::Land))
                }
                _ => false,
            };
            if useful {
                targets.push(Target::Object(object.id));
            }
        }
        if let Effect::DamageEachTarget { amount, .. } = effect
            && view.state.life[view.state.actor.opponent().index()] <= i32::from(*amount)
        {
            targets.insert(0, Target::Player(view.state.actor.opponent()));
        }
        Ok(targets)
    }

    fn useful_mode(
        &self,
        view: &View,
        effect: &Effect,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        match effect {
            Effect::SurveilThenDraw { draw, .. } => {
                Ok(view.state.library_sizes[view.state.actor.index()] >= *draw)
            }
            Effect::LookKeepOneAndGraveyard { .. } => {
                Ok(view.state.library_sizes[view.state.actor.index()] > 0)
            }
            Effect::TargetOpponentDiscard { .. } => {
                Ok(view.state.hand_sizes[view.state.actor.opponent().index()] > 0)
            }
            Effect::DamageEachCreatureAndPlaneswalker { .. } => {
                budget.spend(view.characteristics.len() as u64)?;
                Ok(view
                    .characteristics
                    .values()
                    .any(|object| Self::opposing_damageable_permanent(view.state.actor, object)))
            }
            Effect::DestroyArtifactsWithManaValueAtMost { maximum } => {
                Ok(Self::opposing_artifact_threshold(view, budget)?
                    .is_some_and(|value| u32::from(value) <= *maximum))
            }
            Effect::EachOpponentSacrifices { filter } => {
                Self::opponent_has_sacrifice(view, *filter, budget)
            }
            _ => Ok(!self.modal_targets(view, effect, budget)?.is_empty()),
        }
    }
    fn useful_modes(
        &self,
        view: &View,
        name: &str,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        let Some(modes) = self.modes.get(name) else {
            return Ok(false);
        };
        for effect in modes {
            budget.spend(1)?;
            if self.useful_mode(view, effect, budget)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn loyalty_ability(
        &self,
        view: &View,
        source: ObjectId,
        index: usize,
    ) -> Option<&LoyaltyAbility> {
        let current = view.characteristics.get(&source)?;
        self.loyalty_abilities.get(&current.name)?.get(index)
    }

    fn useful_mana_spell(
        &self,
        view: &View,
        production: ManaProduction,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        let actor = view.state.actor;
        if !view.stack.is_empty()
            || !view.turn.as_ref().is_some_and(|turn| {
                turn.active == actor
                    && matches!(turn.step, Step::PrecombatMain | Step::PostcombatMain)
            })
        {
            return Ok(false);
        }
        // Only count the promised mana. The cast itself can consume the
        // current pool, and the host still has to find its legal funding.
        let mut produced = [0; 6];
        let (mana, amount) = production.project(view, budget)?;
        produced[mana.index()] = amount;
        let current = view.mana[actor.index()];
        for card in &view.state.own_hand {
            budget.spend(1)?;
            if !self.staged_casts.contains(&card.card) {
                continue;
            }
            let Some(types) = self.types.get(&card.card) else {
                continue;
            };
            let creature = types.contains(&CardType::Creature);
            if !creature && !types.contains(&CardType::Planeswalker) {
                continue;
            }
            let Some(base) = self.costs.get(&card.card) else {
                continue;
            };
            budget.spend(view.named_card_restrictions.len() as u64)?;
            let cost = view
                .spell_cost_modifiers
                .for_cast_origin(card.zone)
                .for_spell_type(creature)
                .spell_cost(&card.card, base, &view.named_card_restrictions)
                .map_err(|error| error.to_string())?;
            budget.spend(if cost.has_hybrid() { 2048 } else { 12 })?;
            if cost.mana_payment(current).is_none() && cost.mana_payment(produced).is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn useful_untargeted(
        &self,
        view: &View,
        name: &str,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        if let Some(&production) = self.mana_producing_spells.get(name) {
            return self.useful_mana_spell(view, production, budget);
        }
        if self.artifact_sweeps.contains(name) {
            return Ok(Self::opposing_artifact_threshold(view, budget)?.is_some());
        }
        if self.life_cost_creature_sweeps.contains(name) {
            return Ok(Self::creature_sweep_x(view, u16::MAX, budget)?.is_some());
        }
        if let Some(&filter) = self.untargeted_sacrifices.get(name) {
            return Self::opponent_has_sacrifice(view, filter, budget);
        }
        let Some(amount_per_land) = self.nonbasic_damage.get(name) else {
            return Ok(true);
        };
        let mut damage = [0u64; 2];
        for object in &view.state.public_objects {
            budget.spend(1)?;
            if object.zone == mtg_core::Zone::Battlefield
                && self.nonbasic_lands.contains(&object.card)
            {
                damage[object.controller.index()] += u64::from(*amount_per_land);
            }
        }
        let actor = view.state.actor;
        Ok(damage[actor.opponent().index()] > 0
            && view.state.life[actor.index()] > 0
            && damage[actor.index()] < view.state.life[actor.index()] as u64)
    }

    fn opponent_has_sacrifice(
        view: &View,
        filter: SacrificeFilter,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        budget.spend(view.state.public_objects.len() as u64)?;
        Ok(view.state.public_objects.iter().any(|object| {
            object.zone == mtg_core::Zone::Battlefield
                && object.controller == view.state.actor.opponent()
                && view
                    .characteristics
                    .get(&object.id)
                    .is_some_and(|current| filter.matches(&current.types, object.token))
        }))
    }

    fn opposing_artifact_threshold(
        view: &View,
        budget: &mut WorkBudget,
    ) -> Result<Option<u16>, String> {
        budget.spend(view.state.public_objects.len() as u64)?;
        Ok(view
            .state
            .public_objects
            .iter()
            .filter(|o| {
                o.zone == mtg_core::Zone::Battlefield
                    && o.controller != view.state.actor
                    && view.characteristics.get(&o.id).is_some_and(|c| {
                        c.types.contains(&CardType::Artifact)
                            && !c.abilities.contains("Indestructible")
                    })
            })
            .filter_map(|o| u16::try_from(*view.mana_values.get(&o.id)?).ok())
            .min())
    }

    fn creature_sweep_x(
        view: &View,
        maximum: u16,
        budget: &mut WorkBudget,
    ) -> Result<Option<u16>, String> {
        let actor = view.state.actor;
        let life = view.state.life[actor.index()];
        let maximum = i32::from(maximum).min(life.saturating_sub(1));
        budget.spend(view.creatures.len() as u64)?;
        let mut thresholds = std::collections::BTreeMap::new();
        for creature in &view.creatures {
            if (1..=maximum).contains(&creature.toughness) {
                let controller = view.characteristics[&creature.object].controller;
                *thresholds.entry(creature.toughness).or_insert(0i64) +=
                    if controller == actor { -1 } else { 1 };
            }
        }
        let (mut advantage, mut best) = (0, 0);
        let mut x = None;
        for (threshold, change) in thresholds {
            advantage += change;
            if advantage > best {
                best = advantage;
                x = u16::try_from(threshold).ok();
            }
        }
        Ok(x)
    }

    fn useful_sacrifice_sweep(
        view: &View,
        source: &mtg_core::PublicObject,
        ability: &SacrificeAbility,
        budget: &mut WorkBudget,
    ) -> Result<Option<bool>, String> {
        let Some((counter, filter)) = ability
            .instructions
            .iter()
            .find_map(Instruction::source_counter_sweep)
        else {
            return Ok(None);
        };
        let mana_value = u32::from(source.counters.get(&counter).copied().unwrap_or(0));
        budget.spend(view.state.public_objects.len() as u64)?;
        let mut hits = [0; 2];
        for object in &view.state.public_objects {
            if object.zone == mtg_core::Zone::Battlefield
                && object.id != source.id
                && view.mana_values.get(&object.id) == Some(&mana_value)
                && view.characteristics.get(&object.id).is_some_and(|current| {
                    filter.matches(&current.types) && !current.abilities.contains("Indestructible")
                })
            {
                hits[object.controller.index()] += 1;
            }
        }
        let actor = view.state.actor;
        Ok(Some(hits[actor.opponent().index()] > hits[actor.index()]))
    }

    fn useful_sacrifice_option(
        view: &View,
        instructions: &[Instruction],
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        let actor = view.state.actor;
        match instructions {
            [Instruction::ExileOpponentsGraveyards] => {
                budget.spend(view.state.public_objects.len() as u64)?;
                Ok(view
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.owner == actor.opponent() && o.zone == mtg_core::Zone::Graveyard))
            }
            [Instruction::Draw { count }] => Ok(view.state.library_sizes[actor.index()] >= *count),
            _ => Ok(true),
        }
    }
    fn useful_graveyard_exile(
        &self,
        view: &View,
        name: &str,
        budget: &mut WorkBudget,
    ) -> Result<bool, String> {
        if !self.graveyard_exile.contains(name) {
            return Ok(true);
        }
        budget.spend(view.state.public_objects.len() as u64)?;
        Ok(view.state.public_objects.iter().any(|o| {
            o.zone == mtg_core::Zone::Graveyard
                && o.owner != view.state.actor
                && !o.token
                && !o.spell_copy
                && !o.card_copy
                && (!self
                    .types
                    .get(&o.card)
                    .is_some_and(|types| types.contains(&CardType::Land))
                    || self.nonbasic_lands.contains(&o.card))
        }))
    }
    fn pending_costs(
        &self,
        view: &View,
        legacy_only: bool,
        budget: &mut WorkBudget,
    ) -> Result<Vec<ManaCost>, String> {
        let actor = view.state.actor;
        let sorcery_window = view.stack.is_empty()
            && view.turn.as_ref().is_some_and(|t| {
                t.active == actor && matches!(t.step, Step::PrecombatMain | Step::PostcombatMain)
            });
        let mut costs = vec![];
        budget.spend(exile_lookup_work(view))?;
        for card in playable_cards(view) {
            budget.spend(1)?;
            if legacy_only && self.staged_casts.contains(&card.card) {
                continue;
            }
            if !self.useful_graveyard_exile(view, &card.card, budget)? {
                continue;
            }
            if self.sorceries.contains(&card.card) && !sorcery_window {
                continue;
            }
            if !self.useful_untargeted(view, &card.card, budget)? {
                continue;
            }
            if self.modes.contains_key(&card.card)
                && !self.useful_modes(view, &card.card, budget)?
            {
                continue;
            }
            if let Some(kind) = self.counters.get(&card.card) {
                budget.spend(
                    view.stack.len() as u64 * (1 + view.state.public_objects.len() as u64),
                )?;
                if !view
                    .stack
                    .iter()
                    .any(|spell| spell.controller != actor && kind.accepts(spell, view))
                {
                    continue;
                }
            }
            if !self.useful_removal(view, &card.card, budget)? {
                continue;
            }
            if let Some(cost) = self.costs.get(&card.card) {
                budget.spend(view.named_card_restrictions.len() as u64)?;
                costs.push(
                    view.spell_cost_modifiers
                        .for_cast_origin(card.zone)
                        .for_spell_type(
                            view.characteristics
                                .get(&card.id)
                                .is_some_and(|current| current.types.contains(&CardType::Creature)),
                        )
                        .spell_cost(
                            &card.card,
                            &if card.zone == mtg_core::Zone::Exile
                                && view.adventure_permissions.get(&card.id) != Some(&actor)
                                && view.found_card_play_permissions.get(&card.id) != Some(&actor)
                            {
                                ManaCost::default()
                            } else {
                                cost.clone()
                            },
                            &view.named_card_restrictions,
                        )
                        .map_err(|e| e.to_string())?,
                );
            }
        }
        if legacy_only {
            return Ok(costs);
        }
        if let Some(cost) = self.pending_attachment_cost(view, budget)? {
            costs.push(cost.clone());
        }
        if let Some(cost) = self.pending_class_cost(view, budget)? {
            costs.push(cost.clone());
        }
        for source in &view.state.public_objects {
            if !self.sacrifice_abilities.contains_key(&source.card) {
                continue;
            }
            budget.spend(1 + view.named_card_restrictions.len() as u64)?;
            if source.controller != actor
                || source.zone != mtg_core::Zone::Battlefield
                || named_activation_restricted(view, source)
            {
                continue;
            }
            if let Some(abilities) = self.sacrifice_abilities.get(&source.card) {
                let [ability] = abilities.as_slice() else {
                    // Staged funding gets its cost from the selected ability.
                    continue;
                };
                if let Some(useful) = Self::useful_sacrifice_sweep(view, source, ability, budget)? {
                    if useful {
                        costs.push(ability.cost.clone());
                    }
                    continue;
                }
                budget.spend(view.state.public_objects.len() as u64)?;
                if view.state.public_objects.iter().any(|o| {
                    o.controller == actor
                        && o.zone == mtg_core::Zone::Battlefield
                        && (o.added_subtypes.contains(&ability.subtype)
                            || self
                                .subtypes
                                .get(&o.card)
                                .is_some_and(|ts| ts.contains(&ability.subtype)))
                }) {
                    costs.push(ability.cost.clone());
                }
            }
        }
        Ok(costs)
    }

    fn pending_class_cost<'a>(
        &'a self,
        view: &View,
        budget: &mut WorkBudget,
    ) -> Result<Option<&'a ManaCost>, String> {
        let actor = view.state.actor;
        if !view.stack.is_empty()
            || !view.turn.as_ref().is_some_and(|t| {
                t.active == actor && matches!(t.step, Step::PrecombatMain | Step::PostcombatMain)
            })
        {
            return Ok(None);
        }
        budget.spend(
            view.state.public_objects.len() as u64
                * (1 + view.named_card_restrictions.len() as u64),
        )?;
        Ok(view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == mtg_core::Zone::Battlefield && o.controller == actor)
            .filter(|o| !named_activation_restricted(view, o))
            .find_map(|o| {
                self.class_costs
                    .get(&o.card)
                    .and_then(|costs| costs.get(usize::from(o.class_level.max(1) - 1)))
            }))
    }

    fn pending_attachment_cost<'a>(
        &'a self,
        view: &View,
        budget: &mut WorkBudget,
    ) -> Result<Option<&'a ManaCost>, String> {
        let actor = view.state.actor;
        if !view.stack.is_empty()
            || !view.turn.as_ref().is_some_and(|t| {
                t.active == actor && matches!(t.step, Step::PrecombatMain | Step::PostcombatMain)
            })
        {
            return Ok(None);
        }
        budget.spend(
            view.state.public_objects.len() as u64
                * (view.creatures.len() as u64 + view.named_card_restrictions.len() as u64 + 1),
        )?;
        let has_creature = view.creatures.iter().any(|c| {
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == c.object && o.controller == actor)
        });
        let has_land = view.characteristics.values().any(|v| {
            v.zone == mtg_core::Zone::Battlefield
                && v.controller == actor
                && v.types.contains(&CardType::Land)
        });
        Ok(view
            .state
            .public_objects
            .iter()
            .filter(|o| {
                o.controller == actor
                    && o.zone == mtg_core::Zone::Battlefield
                    && o.attached_to.is_none()
            })
            .filter(|o| !named_activation_restricted(view, o))
            .filter_map(|o| self.attachment_costs.get(&o.card))
            .find_map(|(recipient, cost)| match recipient {
                CardType::Land if has_land => Some(cost),
                CardType::Creature if has_creature => Some(cost),
                _ => None,
            }))
    }
    pub fn new(definitions: &Definitions) -> Self {
        Self {
            sacrifice_abilities: definitions
                .keys()
                .filter_map(|name| {
                    let abilities = definitions.sacrifice_abilities(name);
                    (!abilities.is_empty()).then(|| (name.clone(), abilities.to_vec()))
                })
                .collect(),
            loyalty_abilities: definitions
                .keys()
                .filter_map(|name| {
                    let abilities = definitions.loyalty_abilities(name);
                    (!abilities.is_empty()).then(|| (name.clone(), abilities.to_vec()))
                })
                .collect(),
            subtypes: definitions
                .keys()
                .map(|name| (name.clone(), definitions.creature_subtypes(name)))
                .collect(),
            graveyard_exile: definitions
                .iter()
                .filter_map(|(name, def)| {
                    matches!(
                        def,
                        Definition::TargetedSpell {
                            effect: Effect::SearchGraveyardCardName,
                            ..
                        } | Definition::Instant {
                            effect: Effect::SearchGraveyardCardName,
                            ..
                        } | Definition::AlternativeInstant {
                            effect: Effect::SearchGraveyardCardName,
                            ..
                        } | Definition::ReplicateSpell {
                            effect: Effect::SearchGraveyardCardName,
                            ..
                        }
                    )
                    .then_some(name.clone())
                })
                .collect(),
            graveyard_sweep_taps: definitions
                .iter()
                .filter(|(_, definition)| {
                    definition.tap_ability().is_some_and(|ability| {
                        matches!(
                            ability.instructions.as_slice(),
                            [
                                Instruction::ExileSourceAndAllGraveyards,
                                Instruction::Draw { count: 1 }
                            ]
                        )
                    })
                })
                .map(|(name, _)| name.clone())
                .collect(),
            conditional_removal: definitions
                .iter()
                .filter_map(|(name, def)| {
                    if let Definition::TargetedSpell {
                        effect:
                            Effect::DestroyCreatureByManaValue {
                                maximum,
                                revolt_maximum,
                            },
                        ..
                    } = def
                    {
                        Some((name.clone(), (*maximum, *revolt_maximum)))
                    } else {
                        None
                    }
                })
                .collect(),
            mana_abilities: definitions
                .iter()
                .filter_map(|(name, def)| def.mana_ability().map(|ability| (name.clone(), ability)))
                .collect(),
            land_effects: definitions
                .iter()
                .filter_map(|(name, def)| {
                    if let Definition::ActivatedLand { effect, .. } = def {
                        Some((name.clone(), effect.clone()))
                    } else {
                        None
                    }
                })
                .collect(),
            legendary: definitions
                .keys()
                .filter(|name| definitions.is_legendary(name))
                .cloned()
                .collect(),
            mana_producing_spells: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    let Definition::Spell { instructions, .. } = definition else {
                        return None;
                    };
                    ManaProduction::from_instructions(instructions)
                        .map(|production| (name.clone(), production))
                })
                .collect(),
            nonbasic_damage: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    if let Definition::Spell { instructions, .. } = definition
                        && let [Instruction::DamageEachPlayerForNonbasicLands { amount_per_land }] =
                            instructions.as_slice()
                    {
                        Some((name.clone(), *amount_per_land))
                    } else {
                        None
                    }
                })
                .collect(),
            artifact_sweeps: definitions
                .iter()
                .filter_map(|(name, definition)| match definition {
                    Definition::VariableSpell { instructions, .. }
                        if instructions.as_slice()
                            == [Instruction::DestroyArtifactsWithManaValueAtMostX] =>
                    {
                        Some(name.clone())
                    }
                    _ => None,
                })
                .collect(),
            life_cost_creature_sweeps: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    if let Definition::SpellWithLifeCostX { instructions, .. } = definition
                        && instructions.as_slice()
                            == [Instruction::ReduceCreatureStatsByXUntilEndOfTurn]
                    {
                        Some(name.clone())
                    } else {
                        None
                    }
                })
                .collect(),
            modes: definitions
                .iter()
                .filter_map(|(n, d)| {
                    if let Definition::ModalSpell { modes, .. }
                    | Definition::ModalSpellWithCondition { modes, .. } = d
                    {
                        Some((n.clone(), modes.clone()))
                    } else {
                        None
                    }
                })
                .collect(),
            types: definitions
                .iter()
                .map(|(n, d)| (n.clone(), d.card_types()))
                .collect(),
            opening: LandCountPolicy::new(definitions),
            sorceries: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    if definition.has_flash() {
                        return None;
                    }
                    matches!(
                        definition,
                        Definition::Creature { .. }
                            | Definition::Planeswalker { .. }
                            | Definition::NonSiegeBattle { .. }
                            | Definition::Siege { .. }
                            | Definition::Enchantment { .. }
                            | Definition::Class { .. }
                            | Definition::Artifact { .. }
                            | Definition::Vehicle { .. }
                            | Definition::Equipment { .. }
                            | Definition::Fortification { .. }
                            | Definition::Aura { .. }
                            | Definition::Spell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::AlternativeSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::VariableSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::SpellWithLifeCostX {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::TieredSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::ReplicateSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::TargetedSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::TargetedSpellWithAlternative {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::TargetedKickerSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::GiftBounceSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::TargetedStormSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::DividedCreatureDamage {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::ModalSpell {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                            | Definition::ModalSpellWithCondition {
                                timing: SpellTiming::Sorcery,
                                ..
                            }
                    )
                    .then_some(name.clone())
                })
                .collect(),
            counters: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    let effect = match definition {
                        Definition::ReplicateSpell { effect, .. }
                        | Definition::Instant { effect, .. }
                        | Definition::AlternativeInstant { effect, .. }
                        | Definition::TargetedSpellWithAlternative { effect, .. }
                        | Definition::TargetedSpell { effect, .. }
                        | Definition::TargetedStormSpell { effect, .. } => effect,
                        _ => return None,
                    };
                    match effect {
                        Effect::Counter
                        | Effect::CounterUnlessPay { .. }
                        | Effect::CounterUnlessPayWithTargetDiscount { .. } => {
                            Some((name.clone(), CounterKind::Spell))
                        }
                        Effect::CounterInstantOrSorceryUnlessPay { .. } => {
                            Some((name.clone(), CounterKind::InstantOrSorcery))
                        }
                        Effect::CounterNoncreatureAndExile
                        | Effect::CounterNoncreatureUnlessPay { .. } => {
                            Some((name.clone(), CounterKind::Noncreature))
                        }
                        Effect::CounterSpellWithManaValue { value } => {
                            Some((name.clone(), CounterKind::ManaValue(*value)))
                        }
                        Effect::CounterSpellWithManaValueAtMost { maximum } => {
                            Some((name.clone(), CounterKind::ManaValueAtMost(*maximum)))
                        }
                        Effect::CounterCreatureSpellByStats { maximum } => {
                            Some((name.clone(), CounterKind::CreatureByStats(*maximum)))
                        }
                        Effect::CounterAbility => Some((name.clone(), CounterKind::Ability)),
                        Effect::CounterTriggeredOrColorless => {
                            Some((name.clone(), CounterKind::TriggeredOrColorless))
                        }
                        _ => None,
                    }
                })
                .collect(),
            class_costs: definitions
                .iter()
                .filter_map(|(name, d)| match d {
                    Definition::Class { levels, .. } => Some((
                        name.clone(),
                        levels.iter().map(|l| l.cost.clone()).collect(),
                    )),
                    _ => None,
                })
                .collect(),
            attachment_costs: definitions
                .iter()
                .filter_map(|(name, d)| match d {
                    Definition::Equipment { equip_cost, .. } => {
                        Some((name.clone(), (CardType::Creature, equip_cost.clone())))
                    }
                    Definition::Fortification { fortify_cost, .. } => {
                        Some((name.clone(), (CardType::Land, fortify_cost.clone())))
                    }
                    _ => None,
                })
                .collect(),
            auras: definitions
                .iter()
                .filter(|(_, definition)| matches!(definition, Definition::Aura { .. }))
                .map(|(name, _)| name.clone())
                .collect(),
            friendly_bounce: definitions
                .iter()
                .filter_map(|(name, d)| {
                    matches!(
                        d,
                        Definition::TargetedSpell {
                            effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
                            ..
                        }
                    )
                    .then_some(name.clone())
                })
                .collect(),
            creature_removal: definitions
                .iter()
                .filter_map(|(name, d)| {
                    matches!(
                        d,
                        Definition::DividedCreatureDamage { .. }
                            | Definition::TargetedSpell {
                                effect: Effect::DestroyCreatureByManaValue { .. },
                                ..
                            }
                            | Definition::Instant {
                                effect: Effect::ExileCreatureAndGainLife,
                                ..
                            }
                    )
                    .then_some(name.clone())
                })
                .collect(),
            creature_or_planeswalker_removal: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    let effect = match definition {
                        Definition::Instant { effect, .. }
                        | Definition::AlternativeInstant { effect, .. }
                        | Definition::TargetedSpellWithDiscardOrLife { effect, .. }
                        | Definition::TargetedSpell { effect, .. }
                        | Definition::TargetedKickerSpell { effect, .. }
                        | Definition::ReplicateSpell { effect, .. } => effect,
                        _ => return None,
                    };
                    (matches!(
                        effect,
                        Effect::DamageToCreatureOrPlaneswalker { .. }
                            | Effect::DestroyColoredCreatureOrPlaneswalker { .. }
                    ) || matches!(effect, Effect::DestroyPermanentWithTypes { types, .. }
                            if types.len() == 2 && types.contains(&CardType::Creature)
                                && types.contains(&CardType::Planeswalker)))
                    .then_some(name.clone())
                })
                .collect(),
            untargeted_sacrifices: definitions
                .iter()
                .filter_map(|(name, definition)| {
                    let instructions = match definition {
                        Definition::Spell { instructions, .. }
                        | Definition::AlternativeSpell { instructions, .. } => instructions,
                        _ => return None,
                    };
                    let [Instruction::EachOpponentSacrifices { filter }] = instructions.as_slice()
                    else {
                        return None;
                    };
                    Some((name.clone(), *filter))
                })
                .collect(),
            nonbasic_lands: definitions
                .iter()
                .filter_map(|(name, d)| d.is_nonbasic_land().then_some(name.clone()))
                .collect(),
            staged_casts: definitions
                .iter()
                .filter(|(_, def)| {
                    matches!(
                        def,
                        Definition::Creature { .. }
                            | Definition::Artifact { .. }
                            | Definition::Vehicle { .. }
                            | Definition::Planeswalker { .. }
                            | Definition::NonSiegeBattle { .. }
                            | Definition::Siege { .. }
                            | Definition::Enchantment { .. }
                            | Definition::Class { .. }
                            | Definition::Equipment { .. }
                            | Definition::Fortification { .. }
                            | Definition::Spell { .. }
                            | Definition::AlternativeSpell { .. }
                            | Definition::VariableSpell { .. }
                            | Definition::SpellWithLifeCostX { .. }
                            | Definition::TieredSpell { .. }
                    )
                })
                .map(|(name, _)| name.clone())
                .collect(),
            costs: definitions
                .iter()
                // The combined cost is a characteristic, never a payable casting cost.
                .filter(|(_, d)| !matches!(d, Definition::SplitSpell { .. }))
                .filter(|(_, d)| {
                    !d.static_abilities().is_some_and(|abilities| {
                        abilities.contains(&StaticAbility::CantSpendManaToCast)
                    })
                })
                .filter_map(|(name, d)| d.mana_cost().map(|cost| (name.clone(), cost.clone())))
                .collect(),
        }
    }
    pub fn choose(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        self.choose_with_funding(view, prompt, FundingMode::Legacy, budget)
    }

    pub(crate) fn choose_with_funding(
        &mut self,
        view: &View,
        prompt: Prompt<'_>,
        funding: FundingMode,
        budget: &mut WorkBudget,
    ) -> Result<Choice, String> {
        let allocate = |cost: &ManaCost, available, budget: &mut WorkBudget| {
            if funding == FundingMode::Announce {
                Ok([0; 6])
            } else {
                payment(cost, available, budget)
            }
        };
        let action = match prompt {
            Prompt::ResolutionCast(options) => {
                if view.resolving.as_ref().map(|r| r.decision_actor) != Some(view.state.actor) {
                    return Err("cast permission does not match the resolving actor".into());
                }
                let prompt = match options {
                    ResolutionCastOptions::Targeted(p) => Prompt::TargetedCast(p),
                    ResolutionCastOptions::Tiered(p) => Prompt::TieredCast(p),
                    ResolutionCastOptions::Split(p) => Prompt::SplitCast(p),
                    ResolutionCastOptions::DividedDamage(p) => Prompt::DividedDamage(p),
                    ResolutionCastOptions::Untargeted(p) => Prompt::SpellCast(p),
                    ResolutionCastOptions::Creature(p) => Prompt::CreatureCast(p),
                    ResolutionCastOptions::MultipleModes(p) => Prompt::Modal(p),
                    ResolutionCastOptions::Modal(modes) => {
                        for (mode, cast) in modes {
                            budget.spend(1)?;
                            if self.useful_mode(view, &mode.effect, budget)? {
                                let next = Prompt::ModeCast {
                                    mode: mode.index,
                                    cast,
                                };
                                let choice =
                                    self.choose_with_funding(view, next, funding, budget)?;
                                if choice != Choice::Action(Action::Pass) {
                                    return Ok(choice);
                                }
                            }
                        }
                        return Ok(Choice::Action(Action::Pass));
                    }
                };
                return self.choose_with_funding(view, prompt, funding, budget);
            }
            Prompt::DividedDamage(p) => {
                if !cast_actor(view, p.actor) {
                    return Err("divided-damage prompt does not match actor observation".into());
                }
                budget.spend(
                    p.candidates.len() as u64
                        * (1 + view.state.public_objects.len() as u64
                            + view.creatures.len() as u64),
                )?;
                let mut targets: Vec<_> = p
                    .candidates
                    .iter()
                    .filter_map(|id| {
                        if !view.state.public_objects.iter().any(|o| {
                            o.id == *id
                                && o.controller != p.actor
                                && o.zone == mtg_core::Zone::Battlefield
                        }) {
                            return None;
                        }
                        view.creatures.iter().find(|c| c.object == *id).map(|c| {
                            (
                                (i64::from(c.toughness) - i64::from(c.damage)).max(1) as u64,
                                *id,
                            )
                        })
                    })
                    .collect();
                budget.spend(targets.len() as u64 * (1 + targets.len() as u64))?;
                targets.sort();
                let Some((_, first)) = targets.first().copied() else {
                    return Ok(Choice::Action(Action::Pass));
                };
                let mut remaining = p.total_damage;
                let mut assignments = vec![];
                for (needed, target) in targets {
                    if needed <= u64::from(remaining) && assignments.len() < p.maximum_targets {
                        assignments.push(DamageAllocation {
                            target,
                            amount: needed as u16,
                        });
                        remaining -= needed as u16;
                    }
                }
                if assignments.is_empty() {
                    assignments.push(DamageAllocation {
                        target: first,
                        amount: p.total_damage,
                    });
                } else {
                    assignments[0].amount += remaining;
                }
                if assignments.len() < usize::from(p.minimum_targets) {
                    return Ok(Choice::Action(Action::Pass));
                }
                let payment = if funding == FundingMode::Announce {
                    announce_cast_payment(
                        &p.cost,
                        p.available,
                        p.mana_payable,
                        p.phyrexian.as_ref(),
                        p.alternative.as_ref(),
                        budget,
                    )?
                } else if p.mana_payable {
                    CastPayment::Mana(payment(&p.cost, p.available, budget)?)
                } else if p.phyrexian.is_some() {
                    budget.spend(if p.cost.has_hybrid() { 1024 } else { 18 })?;
                    let paid = p
                        .cost
                        .minimum_life_payment(p.available, view.state.life[p.actor.index()])
                        .ok_or("unpayable Phyrexian divided cast")?;
                    CastPayment::Phyrexian {
                        life_symbols: paid.life_symbols,
                        payment: paid.payment,
                    }
                } else {
                    budget.spend(1)?;
                    let alternative = first_alternative_payment(
                        p.alternative.as_ref().ok_or("no payable divided cast")?,
                    )?;
                    if p.alternative_mana.is_zero() {
                        CastPayment::Alternative(alternative)
                    } else {
                        CastPayment::AlternativeAndMana {
                            alternative,
                            payment: payment(&p.alternative_mana, p.available, budget)?,
                        }
                    }
                };
                Action::CastDividedDamage {
                    spell: p.spell,
                    assignments,
                    payment,
                }
            }
            Prompt::Modal(p) if p.multiple.is_some() => {
                if !cast_actor(view, p.actor) {
                    return Err("modal prompt does not match actor observation".into());
                }
                let multiple = p.multiple.as_ref().unwrap();
                let mut modes = Vec::new();
                for mode in &p.modes {
                    budget.spend(1)?;
                    if !self.useful_mode(view, &mode.effect, budget)? {
                        continue;
                    }
                    let choices = multiple
                        .targets
                        .get(&mode.index)
                        .ok_or("missing modal targets")?;
                    let mut targets = self.modal_targets(view, &mode.effect, budget)?;
                    budget.spend(choices.candidates.len() as u64 * targets.len() as u64)?;
                    targets.retain(|target| choices.candidates.contains(target));
                    targets.truncate(choices.count.maximum);
                    if choices.count.allows(targets.len()) {
                        modes.push(ModeSelection {
                            index: mode.index,
                            targets,
                        });
                    }
                    if modes.len() == multiple.maximum {
                        break;
                    }
                }
                if modes.is_empty() {
                    Action::Pass
                } else {
                    Action::CastModes {
                        spell: p.spell,
                        modes,
                        payment: allocate(&multiple.cost, multiple.available, budget)?,
                    }
                }
            }
            Prompt::Modal(p) => {
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("modal prompt does not match actor observation".into());
                }
                let mut fallback = None;
                for mode in &p.modes {
                    budget.spend(1)?;
                    if self.useful_mode(view, &mode.effect, budget)? {
                        let choice = Choice::ModeCast {
                            spell: p.spell,
                            mode: mode.index,
                        };
                        if matches!(
                            mode.effect,
                            Effect::SurveilThenDraw { .. } | Effect::LookKeepOneAndGraveyard { .. }
                        ) {
                            fallback = Some(choice);
                        } else {
                            return Ok(choice);
                        }
                    }
                }
                if let Some(choice) = fallback {
                    return Ok(choice);
                }
                Action::Pass
            }
            Prompt::ModeCast { mode, cast } => {
                if !cast_actor(view, cast.actor) {
                    return Err("modal target prompt does not match actor observation".into());
                }
                let card = casting_card(view, cast.spell, budget)?
                    .ok_or("modal spell missing from the actor observation")?;
                let effect = self
                    .modes
                    .get(&card.card)
                    .and_then(|m| m.get(mode))
                    .ok_or("invalid mode prompt")?;
                let mut desired = self.modal_targets(view, effect, budget)?;
                if matches!(effect, Effect::DamageEachTarget { .. }) {
                    let opponent = Target::Player(cast.actor.opponent());
                    if !desired.contains(&opponent) {
                        desired.push(opponent);
                    }
                }
                budget.spend(cast.targets.len() as u64 * desired.len() as u64)?;
                let targets = if matches!(effect, Effect::DamageEachTarget { .. }) {
                    desired.retain(|target| cast.targets.contains(target));
                    desired.truncate(cast.target_count.maximum);
                    desired
                } else {
                    let mut filtered = cast.clone();
                    filtered.targets.retain(|t| desired.contains(t));
                    if filtered.targets.is_empty() {
                        vec![]
                    } else {
                        vec![DamagePolicy::target(view, &filtered, budget)?.0]
                    }
                };
                if !cast.target_count.allows(targets.len()) {
                    Action::Pass
                } else {
                    let payment = allocate(&cast.cost, cast.available, budget)?;
                    cast.mode_action(mode, &targets, payment)
                        .ok_or("invalid target count")?
                }
            }
            Prompt::TriggerTarget(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.ability.controller != p.actor {
                    return Err("trigger target prompt does not match actor observation".into());
                }
                if let Some(amount) = p.divided_damage {
                    budget
                        .spend(p.targets.len() as u64 * view.state.public_objects.len() as u64)?;
                    let assignments = p
                        .targets
                        .iter()
                        .find_map(|target| {
                            let Target::Object(id) = target else {
                                return None;
                            };
                            view.state
                                .public_objects
                                .iter()
                                .any(|object| {
                                    object.id == *id && object.controller == p.actor.opponent()
                                })
                                .then_some(DamageAllocation {
                                    target: *id,
                                    amount,
                                })
                        })
                        .into_iter()
                        .collect();
                    return Ok(Choice::Action(Action::ChooseTriggerDamage {
                        ability: p.ability.object,
                        assignments,
                    }));
                }
                let target = if matches!(
                    &p.ability.kind,
                    SpellKind::PendingTargetedTrigger {
                        effect: Effect::Damage { .. } | Effect::DamageThen { .. },
                        ..
                    }
                ) {
                    budget.spend(p.targets.len() as u64)?;
                    p.targets
                        .iter()
                        .find(|target| **target == Target::Player(p.actor.opponent()))
                        .or_else(|| p.targets.first())
                } else if matches!(
                    &p.ability.kind,
                    SpellKind::PendingTargetedTrigger {
                        effect: Effect::ExileGraveyardCard,
                        ..
                    }
                ) {
                    budget
                        .spend(p.targets.len() as u64 * view.state.public_objects.len() as u64)?;
                    p.targets
                        .iter()
                        .find(|&&target| {
                            view.state.public_objects.iter().any(|o| {
                                target == Target::Object(o.id) && o.owner == p.actor.opponent()
                            })
                        })
                        .or_else(|| p.targets.first())
                } else {
                    p.targets.first()
                };
                Action::ChooseTriggerTarget {
                    ability: p.ability.object,
                    target: match target {
                        Some(target) => Some(*target),
                        None if p.minimum == 0 => None,
                        None => return Err("no trigger target".into()),
                    },
                }
            }
            Prompt::ClassLevel(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("Class prompt does not match actor observation".into());
                }
                Action::GainClassLevel {
                    source: p.source,
                    payment: allocate(&p.cost, p.available, budget)?,
                }
            }

            Prompt::Triggers(p) => {
                budget.spend(1 + p.abilities.len() as u64)?;
                if p.actor != view.state.actor
                    || p.abilities.iter().any(|t| t.controller != p.actor)
                {
                    return Err("trigger prompt does not match actor observation".into());
                }
                Action::OrderTriggers {
                    abilities: p.abilities.iter().map(|t| t.object).collect(),
                }
            }
            Prompt::Opening(p) => self.opening.opening(view, p, budget)?,
            Prompt::Turn(p) => TurnPolicy.turn(view, p, budget)?,
            Prompt::SiegeCast(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || view.siege_cast.as_ref() != Some(p) {
                    return Err("Siege prompt does not match actor observation".into());
                }
                // Fixed-size mana solver, followed by one engine-approved source.
                // Every tap returns to the host for a fresh prompt; no priority or
                // exile-play permission is synthesized here.
                budget.spend(1024 + p.mana_sources.len() as u64)?;
                if let Some(payment) = p.cost.mana_payment(p.available) {
                    Action::ResolveSiege {
                        cast: true,
                        payment,
                    }
                } else if let Some((source, mana)) = p
                    .mana_sources
                    .iter()
                    .filter(|s| {
                        s.damage_controller == 0
                            || view.state.life[p.actor.index()] > i32::from(s.damage_controller)
                    })
                    .filter_map(|s| s.choices.first().map(|mana| (s, *mana)))
                    .min_by_key(|(s, _)| {
                        (
                            s.cost == ManaActivationCost::TapSacrifice,
                            s.damage_controller,
                        )
                    })
                {
                    Action::Resolve {
                        choice: ResolutionChoice::TapMana {
                            source: source.source,
                            mana,
                        },
                    }
                } else {
                    Action::ResolveSiege {
                        cast: false,
                        payment: [0; 6],
                    }
                }
            }
            Prompt::Resolution(p) => TurnPolicy.resolution(view, p, budget)?,
            Prompt::Equip(p) | Prompt::Fortify(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("attachment prompt does not match actor observation".into());
                }
                let target = *p.targets.first().ok_or("no attachment target")?;
                let payment = allocate(&p.cost, p.available, budget)?;
                if matches!(prompt, Prompt::Fortify(_)) {
                    Action::Fortify {
                        source: p.source,
                        target,
                        payment,
                    }
                } else {
                    Action::Equip {
                        source: p.source,
                        target,
                        payment,
                    }
                }
            }
            Prompt::TargetedCast(p) => {
                budget.spend(
                    p.targets.len() as u64
                        * (1 + view.stack.len() as u64 + view.state.public_objects.len() as u64),
                )?;
                budget.spend(p.targets.len() as u64 * view.state.public_objects.len() as u64)?;
                let card = casting_card(view, p.spell, budget)?;
                let spell_name = p
                    .adventure
                    .as_deref()
                    .or_else(|| card.map(|o| o.card.as_str()));
                if spell_name.is_some_and(|name| self.auras.contains(name)) {
                    return Ok(Choice::Action(targeted_action(view, p, funding, budget)?));
                }
                let allow_friendly =
                    spell_name.is_some_and(|name| self.friendly_bounce.contains(name));
                let creature_or_planeswalker = spell_name
                    .is_some_and(|name| self.creature_or_planeswalker_removal.contains(name));
                let enemy_target = p.targets.iter().any(|target| {
                    view.state.public_objects.iter().any(|o| {
                        o.zone == mtg_core::Zone::Battlefield
                            && o.controller != p.actor
                            && *target == Target::Object(o.id)
                    })
                });
                let mut filtered = p.clone();
                if filtered.discard_or_life.as_ref().is_some_and(|choice| {
                    choice.discard_candidates.is_empty()
                        && choice
                            .life
                            .is_some_and(|life| i32::from(life) >= view.state.life[p.actor.index()])
                }) {
                    return Ok(Choice::Action(Action::Pass));
                }
                // A legal life payment can still lose the game before the
                // spell resolves. Leave it to humans, and let staged
                // funding try the printed mana cost instead.
                if matches!(&filtered.alternative,
                    Some(AlternativePrompt::ExileCard { life, .. } | AlternativePrompt::PayLife { life })
                    if *life > 0 && i32::from(*life) >= view.state.life[p.actor.index()])
                {
                    filtered.alternative = None;
                    if !p.mana_payable && p.phyrexian.is_none() && funding != FundingMode::Announce
                    {
                        return Ok(Choice::Action(Action::Pass));
                    }
                }
                filtered.targets.retain(|target| {
                    if creature_or_planeswalker {
                        return matches!(target, Target::Object(id)
                            if view.characteristics.get(id).is_some_and(|object|
                                Self::opposing_damageable_permanent(view.state.actor, object)));
                    }
                    if spell_name.is_some_and(|name| self.graveyard_exile.contains(name))
                        && !view.state.public_objects.iter().any(|o| {
                            *target == Target::Object(o.id)
                                && o.owner != p.actor
                                && o.zone == mtg_core::Zone::Graveyard
                        })
                    {
                        return false;
                    }
                    !view.state.public_objects.iter().any(|o| {
                        *target == Target::Object(o.id)
                            && spell_name
                                .is_some_and(|name| !self.removal_can_affect(view, name, o))
                    }) && *target != Target::Player(p.actor)
                        && !view.state.public_objects.iter().any(|o| {
                            o.zone == mtg_core::Zone::Battlefield
                                && o.controller == p.actor
                                && (!allow_friendly || enemy_target)
                                && *target == Target::Object(o.id)
                        })
                        && !view
                            .stack
                            .iter()
                            .any(|s| *target == Target::Object(s.object) && s.controller == p.actor)
                });
                if let Some(kicker) = &mut filtered.kicker {
                    budget.spend(kicker.targets.len() as u64)?;
                    kicker.targets.retain(|target| {
                        matches!(target, Target::Object(id)
                            if view.characteristics.get(id).is_some_and(|object|
                                object.controller != p.actor
                                    && !object.abilities.contains("Indestructible")))
                    });
                }
                if !filtered.has_targets() {
                    Action::Pass
                } else {
                    let action = targeted_action(view, &filtered, funding, budget)?;
                    if let (Some(replicate), Action::Cast { spell, target, .. }) =
                        (&filtered.replicate, &action)
                    {
                        let useful = u16::try_from(filtered.targets.len().saturating_sub(1))
                            .unwrap_or(u16::MAX);
                        let times = useful.min(replicate.maximum);
                        let cost = replicate
                            .total_cost(&filtered.cost, times)
                            .map_err(|e| e.to_string())?;
                        Action::CastReplicate {
                            spell: *spell,
                            target: *target,
                            times,
                            payment: allocate(&cost, filtered.available, budget)?,
                        }
                    } else {
                        action
                    }
                }
            }
            Prompt::TieredCast(p) => {
                if !cast_actor(view, p.actor) {
                    return Err("tiered cast prompt does not match actor observation".into());
                }
                let Some(option) = useful_tier(view, p, budget)? else {
                    return Ok(Choice::Action(Action::Pass));
                };
                Action::CastTiered {
                    spell: p.spell,
                    mode: option.index,
                    payment: allocate(&option.cost, p.available, budget)?,
                }
            }
            Prompt::SplitCast(p) => {
                if !cast_actor(view, p.actor) {
                    return Err("split cast prompt does not match actor observation".into());
                }
                let Some(half) = useful_split_half(view, p, budget)? else {
                    return Ok(Choice::Action(Action::Pass));
                };
                Action::CastSplit {
                    spell: p.spell,
                    half: half.name.clone(),
                    payment: allocate(&half.cost, p.available, budget)?,
                }
            }
            Prompt::CreatureCast(p) | Prompt::SpellCast(p) => {
                budget.spend(1)?;
                if !cast_actor(view, p.actor) {
                    return Err("cast prompt does not match actor observation".into());
                }
                if let Some(variable) = p.x {
                    let card = casting_card(view, p.spell, budget)?
                        .ok_or("variable-cost spell absent from actor observation")?;
                    let x = if self.artifact_sweeps.contains(&card.card) {
                        let Some(x) = Self::opposing_artifact_threshold(view, budget)?
                            .filter(|&x| x <= variable.maximum)
                        else {
                            return Ok(Choice::Action(Action::Pass));
                        };
                        x
                    } else if self.life_cost_creature_sweeps.contains(&card.card) {
                        let Some(x) = Self::creature_sweep_x(view, variable.maximum, budget)?
                        else {
                            return Ok(Choice::Action(Action::Pass));
                        };
                        x
                    } else {
                        0
                    };
                    let cost = variable.total(&p.cost, x).map_err(|e| e.to_string())?;
                    let payment = if funding == FundingMode::Announce {
                        [0; 6]
                    } else {
                        budget.spend(if cost.has_hybrid() { 1024 } else { 12 })?;
                        let Some(payment) = cost.mana_payment(p.available) else {
                            return Ok(Choice::Action(Action::Pass));
                        };
                        payment
                    };
                    Action::CastSpellWithX {
                        spell: p.spell,
                        x,
                        payment,
                    }
                } else if let Some(escape) = &p.escape {
                    let (exile, payment) = if funding == FundingMode::Announce {
                        (vec![], [0; 6])
                    } else {
                        let Some(cards) = choose_escape_exiles(escape, budget)? else {
                            return Ok(Choice::Action(Action::Pass));
                        };
                        (cards, allocate(&p.cost, p.available, budget)?)
                    };
                    Action::CastCreatureWithEscape {
                        spell: p.spell,
                        exile,
                        payment,
                    }
                } else if let Some(alternative) = p.alternative.as_ref().filter(|alternative| {
                    alternative.choice == AlternativePrompt::WithoutManaCost
                        || p.cost.mana_payment(p.available).is_none()
                }) {
                    let choice = first_alternative_payment(&alternative.choice)?;
                    let payment = if alternative.cost.is_zero() {
                        CastPayment::Alternative(choice)
                    } else {
                        CastPayment::AlternativeAndMana {
                            alternative: choice,
                            payment: allocate(&alternative.cost, p.available, budget)?,
                        }
                    };
                    Action::CastSpellPaid {
                        spell: p.spell,
                        payment,
                    }
                } else if matches!(prompt, Prompt::CreatureCast(_)) {
                    let mut cast = Action::CastCreature {
                        spell: p.spell,
                        payment: [0; 6],
                    };
                    if let Some(convoke) = &p.convoke {
                        if funding != FundingMode::Announce {
                            let Some(chosen) =
                                choose_convoke_payment(convoke, p.delve.as_ref(), &p.cost, budget)?
                            else {
                                return Ok(Choice::Action(Action::Pass));
                            };
                            cast = cast
                                .with_convoke_payment(chosen.creatures, chosen.exile)
                                .unwrap();
                        }
                    } else if let Some(delve) = &p.delve {
                        if funding != FundingMode::Announce {
                            let Some(chosen) =
                                choose_delve_payment(delve, &p.cost, p.available, budget)?
                            else {
                                return Ok(Choice::Action(Action::Pass));
                            };
                            cast = cast
                                .with_delve_exiles(chosen.exile)
                                .unwrap()
                                .with_mana_allocation(chosen.mana)
                                .unwrap();
                        }
                    } else {
                        cast = cast
                            .with_mana_allocation(allocate(&p.cost, p.available, budget)?)
                            .unwrap();
                    }
                    cast
                } else {
                    Action::CastSpell {
                        spell: p.spell,
                        payment: allocate(&p.cost, p.available, budget)?,
                    }
                }
            }
            Prompt::SacrificeActivation(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("activation prompt does not match actor observation".into());
                }
                let mut selected = None;
                for option in &p.options {
                    budget.spend(1)?;
                    if Self::useful_sacrifice_option(view, &option.instructions, budget)? {
                        selected = Some(option);
                        break;
                    }
                }
                if !p.options.is_empty() && selected.is_none() {
                    return Ok(Choice::Action(Action::Pass));
                }
                let (candidates, cost) =
                    selected.map_or((&p.candidates, &p.cost), |o| (&o.candidates, &o.cost));
                budget.spend(candidates.len() as u64 * view.state.public_objects.len() as u64)?;
                if candidates.iter().any(|id| {
                    !view.state.public_objects.iter().any(|o| {
                        o.id == *id
                            && o.zone == mtg_core::Zone::Battlefield
                            && o.controller == p.actor
                    })
                }) {
                    return Err("sacrifice candidate absent from public observation".into());
                }
                let sacrifice = *candidates
                    .iter()
                    .min_by_key(|id| {
                        (
                            **id == p.source,
                            view.mana_values.get(id).copied().unwrap_or(u32::MAX),
                            **id,
                        )
                    })
                    .ok_or("no legal sacrifice")?;
                let payment = allocate(cost, p.available, budget)?;
                if let Some(option) = selected {
                    Action::ActivateSacrificeOption {
                        source: p.source,
                        ability: option.index,
                        sacrifice,
                        payment,
                    }
                } else {
                    Action::ActivateSacrifice {
                        source: p.source,
                        sacrifice,
                        payment,
                    }
                }
            }
            Prompt::ChannelActivation(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("Channel prompt does not match actor observation".into());
                }
                Action::ActivateChannel {
                    source: p.source,
                    target: p
                        .targets
                        .as_ref()
                        .and_then(|targets| targets.first().copied()),
                    payment: allocate(&p.cost, p.available, budget)?,
                }
            }
            Prompt::Ninjutsu(p) => {
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("ninjutsu prompt does not match actor observation".into());
                }
                budget.spend(1 + p.attackers.len() as u64 * (1 + view.creatures.len() as u64))?;
                let attacker = p
                    .attackers
                    .iter()
                    .copied()
                    .min_by_key(|id| {
                        (
                            view.creatures
                                .iter()
                                .find(|c| c.object == *id)
                                .map_or(0, |c| c.power),
                            view.mana_values.get(id).copied().unwrap_or_default(),
                            *id,
                        )
                    })
                    .ok_or("ninjutsu prompt has no unblocked attacker")?;
                Action::ActivateNinjutsu {
                    source: p.source,
                    attacker,
                    payment: allocate(&p.cost, p.available, budget)?,
                }
            }
            Prompt::ArtifactActivation(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("activation prompt does not match actor observation".into());
                }
                if let Some(groups) = &p.same_graveyard {
                    let mut cards = groups.cards[p.actor.opponent().index()].clone();
                    if cards.is_empty() {
                        cards.clone_from(&groups.cards[p.actor.index()]);
                    }
                    budget.spend(
                        cards.len() as u64
                            * (1 + u64::from(cards.len().checked_ilog2().unwrap_or(0))),
                    )?;
                    cards.sort_by_key(|id| {
                        std::cmp::Reverse((
                            view.characteristics
                                .get(id)
                                .is_some_and(|c| c.types.contains(&CardType::Creature)),
                            view.mana_values.get(id).copied().unwrap_or_default(),
                            std::cmp::Reverse(*id),
                        ))
                    });
                    cards.truncate(groups.maximum);
                    return Ok(Choice::Action(Action::ActivateArtifactExileCards {
                        source: p.source,
                        cards,
                    }));
                }
                if let Some(targets) = &p.graveyard_targets {
                    budget.spend(
                        targets.len() as u64 * (1 + view.state.public_objects.len() as u64),
                    )?;
                    let card = view
                        .state
                        .public_objects
                        .iter()
                        .filter(|o| o.zone == mtg_core::Zone::Graveyard && targets.contains(&o.id))
                        .max_by_key(|o| {
                            (
                                view.characteristics
                                    .get(&o.id)
                                    .is_some_and(|c| c.types.contains(&CardType::Creature)),
                                o.owner != p.actor,
                                view.mana_values.get(&o.id).copied().unwrap_or_default(),
                                std::cmp::Reverse(o.id),
                            )
                        })
                        .ok_or("no legal graveyard card in the observation")?;
                    return Ok(Choice::Action(Action::ActivateArtifactExile {
                        source: p.source,
                        card: card.id,
                    }));
                }
                let target = p
                    .targets
                    .iter()
                    .find(|t| **t == p.actor.opponent())
                    .or(p.targets.first())
                    .ok_or("no legal player target")?;
                Action::ActivateArtifact {
                    source: p.source,
                    target: *target,
                }
            }
            Prompt::ArtifactReturn(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("activation prompt does not match actor observation".into());
                }
                if p.creatures.is_empty() {
                    Action::Pass
                } else {
                    Action::ActivateArtifactReturn {
                        source: p.source,
                        payment: allocate(&p.cost, view.mana[p.actor.index()], budget)?,
                    }
                }
            }
            Prompt::Crew(p) => {
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("crew prompt does not match actor observation".into());
                }
                budget.spend(
                    1 + p.candidates.len() as u64
                        * (1 + u64::from(p.candidates.len().checked_ilog2().unwrap_or(0))),
                )?;
                let mut candidates: Vec<_> = p.candidates.iter().filter(|c| c.power > 0).collect();
                candidates.sort_by_key(|c| (std::cmp::Reverse(c.power), c.creature));
                let mut remaining = i64::from(p.required_power);
                let mut creatures = vec![];
                for c in candidates {
                    if remaining <= 0 {
                        break;
                    }
                    creatures.push(c.creature);
                    remaining -= i64::from(c.power);
                }
                if remaining > 0 {
                    return Err("crew prompt has insufficient power".into());
                }
                Action::Crew {
                    source: p.source,
                    creatures,
                }
            }
            Prompt::Replacement(p) => {
                budget.spend(1 + p.effects.len() as u64)?;
                if p.actor != view.state.actor {
                    return Err("replacement prompt does not match actor observation".into());
                }
                if let ReplacementEvent::DamageShield { damage_shield } = &p.event {
                    budget.spend(damage_shield.packets.len() as u64)?;
                    let mut remaining = damage_shield.amount;
                    let amounts = damage_shield
                        .packets
                        .iter()
                        .map(|packet| {
                            let amount = remaining.min(packet.amount);
                            remaining -= amount;
                            amount
                        })
                        .collect::<Vec<_>>();
                    if !damage_shield.accepts(&amounts) {
                        return Err("invalid shield allocation prompt".into());
                    }
                    Action::AllocateDamageShield { amounts }
                } else if let ReplacementEvent::EntryCopy { entry_copy, .. } = &p.event {
                    budget.spend(entry_copy.len() as u64)?;
                    Action::ChooseEntryCopy { template: None }
                } else if matches!(p.event, ReplacementEvent::EntryCreatureType { .. }) {
                    budget.spend(view.characteristics.len() as u64)?;
                    let mut counts = BTreeMap::<&str, usize>::new();
                    for creature in view.characteristics.values().filter(|card| {
                        card.zone == mtg_core::Zone::Battlefield
                            && card.controller != p.actor
                            && card.types.contains(&CardType::Creature)
                    }) {
                        budget.spend(creature.subtypes.len() as u64)?;
                        for subtype in &creature.subtypes {
                            if CREATURE_TYPES.binary_search(&subtype.as_str()).is_ok() {
                                *counts.entry(subtype).or_default() += 1;
                            }
                        }
                    }
                    let creature_type = counts
                        .into_iter()
                        .rev()
                        .max_by_key(|&(_, count)| count)
                        .map_or("Human", |(subtype, _)| subtype);
                    Action::ChooseCreatureType {
                        creature_type: creature_type.into(),
                    }
                } else if p.confirm {
                    let [option] = p.effects.as_slice() else {
                        return Err("invalid optional replacement prompt".into());
                    };
                    Action::ConfirmReplacement {
                        effect: option.id,
                        accept: false,
                    }
                } else {
                    // Deterministic development policy using public information.
                    if p.effects.len() < 2 {
                        return Err("invalid replacement prompt".into());
                    }
                    Action::ChooseReplacement {
                        effect: p.effects[0].id,
                    }
                }
            }
            Prompt::Legend(p) => {
                budget.spend(
                    1 + p.candidates.len() as u64 * view.state.public_objects.len() as u64,
                )?;
                if p.actor != view.state.actor || p.candidates.len() < 2 {
                    return Err("legend prompt does not match actor observation".into());
                }
                let mut keep = None;
                for id in &p.candidates {
                    let o = view
                        .state
                        .public_objects
                        .iter()
                        .find(|o| {
                            o.id == *id
                                && o.controller == p.actor
                                && o.card == p.name
                                && o.zone == mtg_core::Zone::Battlefield
                        })
                        .ok_or("legend candidate absent from public observation")?;
                    if keep.is_none() || !o.tapped {
                        keep = Some(o.id);
                    }
                }
                Action::KeepLegend {
                    object: keep.ok_or("empty legend candidates")?,
                }
            }
            Prompt::Activation(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("activation prompt does not match actor observation".into());
                }
                let mut target = None;
                for candidate in &p.targets {
                    for object in &view.state.public_objects {
                        budget.spend(1)?;
                        if *candidate == Target::Object(object.id) && object.controller != p.actor {
                            target = Some(*candidate);
                            break;
                        }
                    }
                    if target.is_some() {
                        break;
                    }
                }
                match target {
                    Some(target) => Action::ActivateLand {
                        source: p.source,
                        target,
                    },
                    None => Action::Pass,
                }
            }
            Prompt::TapActivation(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor || p.actor != view.state.priority {
                    return Err("activation prompt does not match actor observation".into());
                }
                Action::ActivateTapAbility {
                    source: p.source,
                    payment: allocate(&p.cost, p.available, budget)?,
                }
            }
            Prompt::Mana(p) => {
                budget.spend(1)?;
                if p.actor != view.state.actor
                    || p.actor != view.state.priority
                    || p.choices.is_empty()
                {
                    return Err("mana prompt does not match actor observation".into());
                }
                let mut choice = p.choices[0];
                let costs = self.pending_costs(view, funding == FundingMode::Staged, budget)?;
                'costs: for cost in costs {
                    if cost.has_hybrid() {
                        budget.spend(1024)?;
                        let pool = view.mana[p.actor.index()];
                        let before = cost.colored_shortfall(pool);
                        for mana in &p.choices {
                            budget.spend(1024)?;
                            let index = match mana {
                                Mana::White => 0,
                                Mana::Blue => 1,
                                Mana::Black => 2,
                                Mana::Red => 3,
                                Mana::Green => 4,
                                Mana::Colorless => 5,
                            };
                            let mut after = pool;
                            if let Some(amount) = after[index].checked_add(1) {
                                after[index] = amount;
                                if cost.colored_shortfall(after) < before {
                                    choice = *mana;
                                    break 'costs;
                                }
                            }
                        }
                        continue;
                    }
                    for mana in &p.choices {
                        budget.spend(1)?;
                        let index = match mana {
                            Mana::White => 0,
                            Mana::Blue => 1,
                            Mana::Black => 2,
                            Mana::Red => 3,
                            Mana::Green => 4,
                            Mana::Colorless => 5,
                        };
                        if u32::from(cost.required[index])
                            + u32::from(cost.phyrexian.get(index).copied().unwrap_or(0))
                            > u32::from(view.mana[p.actor.index()][index])
                        {
                            choice = *mana;
                            break 'costs;
                        }
                    }
                }
                Action::TapLand {
                    source: p.source,
                    mana: choice,
                }
            }
            Prompt::Priority(p) => {
                budget.spend(1)?;
                if view.state.actor != p.actor || view.state.priority != p.actor {
                    return Err("priority prompt does not match actor observation".into());
                }
                let draw_emblem = Instruction::GetEmblem {
                    ability: EmblemAbility::DrawOnSpellCast,
                };
                for action in &p.loyalty_actions {
                    let Action::ActivateLoyalty {
                        source, ability, ..
                    } = action
                    else {
                        continue;
                    };
                    if self
                        .loyalty_ability(view, *source, *ability)
                        .is_some_and(|ability| ability.instructions.contains(&draw_emblem))
                    {
                        return Ok(Choice::Action(action.clone()));
                    }
                }
                budget.spend(p.artifact_return_sources.len() as u64)?;
                if let Some(option) = p
                    .artifact_return_sources
                    .iter()
                    .find(|option| option.creature_count > 0)
                {
                    return Ok(Choice::ArtifactReturnSource(option.source));
                }
                if funding != FundingMode::Announce
                    && let Some(choice) = vehicle_action(view, p, budget)?
                {
                    return Ok(choice);
                }
                if funding != FundingMode::Announce
                    && let Some(source) = p.artifact_ability_sources.first()
                {
                    return Ok(Choice::ArtifactSource(*source));
                }
                if let Some(land) = p.lands.first() {
                    return Ok(Choice::Action(Action::PlayLand { land: *land }));
                }
                if let Some(source) = p.ninjutsu_sources.first()
                    && !view
                        .stack
                        .last()
                        .is_some_and(|spell| spell.controller == p.actor)
                {
                    return Ok(Choice::NinjutsuSource(*source));
                }
                if view.state.life[p.actor.index()] > 1
                    && let Some(source) = p.fetch_sources.first()
                {
                    return Ok(Choice::Action(Action::ActivateFetch { source: *source }));
                }
                for source in &p.targeted_ability_sources {
                    budget.spend(view.state.public_objects.len() as u64)?;
                    let name = &view
                        .state
                        .public_objects
                        .iter()
                        .find(|o| o.id == *source)
                        .ok_or("land ability source absent")?
                        .card;
                    for object in &view.state.public_objects {
                        budget.spend(1)?;
                        let useful = match self.land_effects.get(name) {
                            Some(Effect::DestroyNonbasicLand) => {
                                self.nonbasic_lands.contains(&object.card)
                            }
                            Some(Effect::ReturnLegendaryCreature) => {
                                self.legendary.contains(&object.card)
                                    && self
                                        .types
                                        .get(&object.card)
                                        .is_some_and(|types| types.contains(&CardType::Creature))
                            }
                            _ => false,
                        };
                        if object.zone == mtg_core::Zone::Battlefield
                            && object.controller != p.actor
                            && useful
                        {
                            return Ok(Choice::AbilitySource(*source));
                        }
                    }
                }
                // Do not counter our own stack entries. Target selection remains
                // a separate engine prompt, not a product of all payments/targets.
                for spell in &p.divided_damage_spells {
                    budget.spend(
                        view.creatures.len() as u64 * (1 + view.state.public_objects.len() as u64),
                    )?;
                    if view.creatures.iter().any(|c| {
                        view.state.public_objects.iter().any(|o| {
                            o.id == c.object
                                && o.controller != p.actor
                                && o.zone == mtg_core::Zone::Battlefield
                        })
                    }) {
                        return Ok(Choice::DividedDamageCast(*spell));
                    }
                }
                for spell in &p.modal_spells {
                    budget.spend(playable_lookup_work(view))?;
                    if let Some(card) = playable_cards(view).find(|o| o.id == *spell)
                        && self.useful_modes(view, &card.card, budget)?
                    {
                        return Ok(Choice::ModalCast(*spell));
                    }
                }
                for spell in &p.spells {
                    budget.spend(1)?;
                    budget.spend(playable_lookup_work(view))?;
                    if let Some(card) = playable_cards(view).find(|o| o.id == *spell)
                        && let name = p.adventure_spells.get(spell).unwrap_or(&card.card)
                        && (!self.useful_graveyard_exile(view, name, budget)?
                            || !self.useful_removal(view, name, budget)?)
                    {
                        continue;
                    }
                    // Exact targets are still supplied by the engine's next prompt.
                    if !view.stack.last().is_some_and(|s| s.controller == p.actor) {
                        return Ok(Choice::TargetedCast(*spell));
                    }
                }
                if let Some(spell) = p.creature_spells.first() {
                    return Ok(Choice::CreatureCast(*spell));
                }
                for spell in &p.untargeted_spells {
                    budget.spend(playable_lookup_work(view))?;
                    if let Some(card) = playable_cards(view).find(|o| o.id == *spell)
                        && self.useful_untargeted(
                            view,
                            p.adventure_spells.get(spell).unwrap_or(&card.card),
                            budget,
                        )?
                    {
                        return Ok(Choice::SpellCast(*spell));
                    }
                }
                if let Some(source) = p.channel_sources.first()
                    && !view.stack.last().is_some_and(|s| s.controller == p.actor)
                {
                    return Ok(Choice::ChannelSource(*source));
                }
                if !p.tap_ability_sources.is_empty()
                    && !self.graveyard_sweep_taps.is_empty()
                    && view.state.library_sizes[p.actor.index()] > 0
                {
                    let public = &view.state.public_objects;
                    budget.spend(public.len() as u64 * (1 + p.tap_ability_sources.len() as u64))?;
                    if public.iter().any(|o| {
                        o.zone == mtg_core::Zone::Graveyard
                            && o.owner != p.actor
                            && !o.token
                            && !o.spell_copy
                            && !o.card_copy
                    }) && let Some(source) = p.tap_ability_sources.iter().find(|&&id| {
                        public
                            .iter()
                            .any(|o| o.id == id && self.graveyard_sweep_taps.contains(&o.card))
                    }) {
                        return Ok(Choice::TapAbilitySource(*source));
                    }
                }
                for source in &p.sacrifice_ability_sources {
                    let card = view
                        .state
                        .public_objects
                        .iter()
                        .find(|o| o.id == *source)
                        .ok_or("missing sacrifice source")?;
                    let abilities = self
                        .sacrifice_abilities
                        .get(&card.card)
                        .ok_or("missing sacrifice metadata")?;
                    let [ability] = abilities.as_slice() else {
                        for ability in abilities {
                            budget.spend(1)?;
                            if (funding == FundingMode::Announce
                                || ability
                                    .cost
                                    .mana_payment(view.mana[p.actor.index()])
                                    .is_some())
                                && Self::useful_sacrifice_option(
                                    view,
                                    &ability.instructions,
                                    budget,
                                )?
                            {
                                return Ok(Choice::SacrificeSource(*source));
                            }
                        }
                        continue;
                    };
                    if Self::useful_sacrifice_sweep(view, card, ability, budget)? == Some(false) {
                        continue;
                    }
                    let counter = ability.instructions.iter().find_map(|i| {
                        if let Instruction::ChooseExiledForFreePlay { counter } = i {
                            Some(*counter)
                        } else {
                            None
                        }
                    });
                    if let Some(counter) = counter {
                        budget.spend(view.state.public_objects.len() as u64)?;
                        if !view.state.public_objects.iter().any(|o| {
                            o.zone == mtg_core::Zone::Exile
                                && o.owner != p.actor
                                && o.counters.get(&counter).copied().unwrap_or(0) > 0
                        }) {
                            continue;
                        }
                    }
                    return Ok(Choice::SacrificeSource(*source));
                }
                let mut recovery = None;
                let mut ninja_emblem = None;
                let mut creature_stun = None;
                for action in &p.loyalty_actions {
                    let Action::ActivateLoyalty {
                        source,
                        ability,
                        target,
                    } = action
                    else {
                        continue;
                    };
                    let Some(ability) = self.loyalty_ability(view, *source, *ability) else {
                        continue;
                    };
                    if ability
                        .instructions
                        .contains(&Instruction::DrawHalfLibraryRoundedUp)
                    {
                        return Ok(Choice::Action(action.clone()));
                    }
                    if ability
                        .instructions
                        .contains(&Instruction::DrawForOpponentsWhoLostLifeThisTurn)
                        && view.state.library_sizes[p.actor.index()] > 0
                        && view.turn.as_ref().is_some_and(|turn| {
                            turn.life_lost_this_turn[p.actor.opponent().index()]
                        })
                    {
                        return Ok(Choice::Action(action.clone()));
                    }
                    if ability.instructions.contains(&Instruction::GetEmblem {
                        ability: EmblemAbility::NinjaAnthem,
                    }) {
                        ninja_emblem.get_or_insert(action);
                    }
                    if let (Some(Effect::TapCreatureAndStun { .. }), Some(Target::Object(target))) =
                        (&ability.effect, target)
                    {
                        budget.spend(
                            (2 * view.state.public_objects.len() + view.creatures.len()) as u64,
                        )?;
                        let power = view
                            .creatures
                            .iter()
                            .find(|c| c.object == *target)
                            .map_or(0, |c| c.power);
                        if power >= 2
                            && view
                                .state
                                .public_objects
                                .iter()
                                .any(|o| o.id == *target && o.controller == p.actor.opponent())
                            && view.state.public_objects.iter().any(|o| {
                                o.id == *source
                                    && o.counters.get(&mtg_core::CounterKind::Loyalty).is_some_and(
                                        |&count| i32::from(count) + i32::from(ability.delta) > 0,
                                    )
                            })
                            && creature_stun.is_none_or(|(prior, _)| power > prior)
                        {
                            creature_stun = Some((power, action));
                        }
                    }
                    if matches!(
                        ability.effect,
                        Some(Effect::ReturnOwnGraveyardSpellWithMana { .. })
                    ) {
                        budget.spend(view.state.public_objects.len() as u64)?;
                        let can_spare = view.state.public_objects.iter().any(|object| {
                            object.id == *source
                                && object
                                    .counters
                                    .get(&mtg_core::CounterKind::Loyalty)
                                    .is_some_and(|count| {
                                        i32::from(*count) + i32::from(ability.delta) > 0
                                    })
                        });
                        if can_spare && recovery.is_none() {
                            recovery = Some(action);
                        }
                    }
                }
                if let Some(action) = recovery {
                    return Ok(Choice::Action(action.clone()));
                }
                if let Some(action) = creature_stun.map(|(_, action)| action).or(ninja_emblem) {
                    return Ok(Choice::Action(action.clone()));
                }
                for option in &p.variable_loyalty {
                    if option.maximum_x < 2 {
                        continue;
                    }
                    budget.spend((option.targets.len() as u64).saturating_mul(
                        view.state.public_objects.len() as u64 + view.creatures.len() as u64,
                    ))?;
                    let target = option.targets.iter().copied().find(|target| {
                        let Target::Object(id) = target else {
                            return false;
                        };
                        view.state.public_objects.iter().any(|object| {
                            object.id == *id
                                && object.controller == p.actor.opponent()
                                && !object.tapped
                        }) && view
                            .creatures
                            .iter()
                            .any(|creature| creature.object == *id && creature.power >= 2)
                    });
                    if let Some(target) = target {
                        return Ok(Choice::Action(Action::ActivateLoyaltyWithX {
                            source: option.source,
                            ability: option.ability,
                            target,
                            x: (option.maximum_x - 1).min(2),
                        }));
                    }
                }
                // An untargeted library ability is useful while the library is
                // nonempty. Conserve own cards; discard only an opponent's card.
                if let Some(action) = p.loyalty_actions.iter().find(|a| {
                    matches!(a, Action::ActivateLoyalty { target: None, .. })
                        && view.state.library_sizes[view.state.actor.index()] > 0
                }) {
                    return Ok(Choice::Action(action.clone()));
                }
                for action in &p.loyalty_actions {
                    let Action::ActivateLoyalty {
                        source,
                        ability,
                        target: Some(Target::Player(player)),
                    } = action
                    else {
                        continue;
                    };
                    if *player != p.actor.opponent() {
                        continue;
                    }
                    let useful =
                        if self
                            .loyalty_ability(view, *source, *ability)
                            .is_some_and(|ability| {
                                matches!(
                                    ability.effect,
                                    Some(Effect::MillTargetAndExileOpponentsGraveyards { .. })
                                )
                            })
                        {
                            budget.spend(view.state.public_objects.len() as u64)?;
                            view.state.library_sizes[player.index()] > 0
                                || view.state.public_objects.iter().any(|object| {
                                    object.owner == *player
                                        && object.zone == mtg_core::Zone::Graveyard
                                })
                        } else {
                            view.state.hand_sizes[player.index()] > 0
                        };
                    if useful {
                        return Ok(Choice::Action(action.clone()));
                    }
                }
                if let Some(source) = p.class_sources.first() {
                    return Ok(Choice::ClassSource(*source));
                }
                for source in &p.equip_sources {
                    budget.spend(view.state.public_objects.len() as u64)?;
                    if view
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.id == *source && o.attached_to.is_none())
                    {
                        return Ok(Choice::EquipSource(*source));
                    }
                }
                for source in &p.fortify_sources {
                    budget.spend(view.state.public_objects.len() as u64)?;
                    if view
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.id == *source && o.attached_to.is_none())
                    {
                        return Ok(Choice::FortifySource(*source));
                    }
                }
                if let Some(&spell) = p.tiered_spells.first()
                    && !view.stack.last().is_some_and(|s| s.controller == p.actor)
                {
                    return Ok(Choice::TieredCast(spell));
                }
                if let Some(&spell) = p.split_spells.first() {
                    return Ok(Choice::SplitCast(spell));
                }
                if funding != FundingMode::Announce
                    && !self
                        .pending_costs(view, funding == FundingMode::Staged, budget)?
                        .is_empty()
                {
                    budget
                        .spend((p.mana_sources.len() + view.state.public_objects.len()) as u64)?;
                    let sources: std::collections::BTreeMap<_, _> = view
                        .state
                        .public_objects
                        .iter()
                        .map(|o| (o.id, &o.card))
                        .collect();
                    let source = p
                        .mana_sources
                        .iter()
                        .filter_map(|id| {
                            let ability = self.mana_abilities.get(*sources.get(id)?)?;
                            (ability.damage_controller == 0
                                || view.state.life[p.actor.index()]
                                    > i32::from(ability.damage_controller))
                            .then_some((
                                *id,
                                (
                                    ability.cost == ManaActivationCost::TapSacrifice,
                                    ability.damage_controller,
                                ),
                            ))
                        })
                        .min_by_key(|(_, cost)| *cost);
                    if let Some((id, _)) = source {
                        return Ok(Choice::ManaSource(id));
                    }
                }
                Action::Pass
            }
        };
        Ok(Choice::Action(action))
    }
}

fn named_activation_restricted(view: &View, source: &PublicObject) -> bool {
    let name = view
        .characteristics
        .get(&source.id)
        .map_or(source.card.as_str(), |current| current.name.as_str());
    nonmana_activation_restricted(name, &view.named_card_restrictions)
}

fn useful_split_half<'a>(
    view: &View,
    prompt: &'a SplitCastPrompt,
    budget: &mut WorkBudget,
) -> Result<Option<&'a SplitCastOption>, String> {
    for half in &prompt.halves {
        budget.spend(1)?;
        let [Instruction::DamageEachCreatureByFlying { amount, flying }] =
            half.instructions.as_slice()
        else {
            continue;
        };
        budget.spend(view.creatures.len() as u64)?;
        let mut losses = [0usize; 2];
        for creature in &view.creatures {
            if i64::from(creature.damage) + i64::from(*amount) >= i64::from(creature.toughness)
                && let Some(current) = view.characteristics.get(&creature.object)
                && current.abilities.contains("Flying") == *flying
                && !current.abilities.contains("Indestructible")
            {
                losses[current.controller.index()] += 1;
            }
        }
        if losses[prompt.actor.opponent().index()] > losses[prompt.actor.index()] {
            return Ok(Some(half));
        }
    }
    Ok(None)
}

fn useful_tier<'a>(
    view: &View,
    prompt: &'a TieredCastPrompt,
    budget: &mut WorkBudget,
) -> Result<Option<&'a TieredOption>, String> {
    budget.spend(view.state.public_objects.len() as u64)?;
    let controllers: std::collections::BTreeMap<_, _> = view
        .state
        .public_objects
        .iter()
        .filter(|object| object.zone == mtg_core::Zone::Battlefield)
        .map(|object| (object.id, object.controller))
        .collect();
    let mut best = None;
    for option in &prompt.modes {
        budget.spend(1)?;
        let [Instruction::DamageEachCreature { amount }] = option.mode.instructions.as_slice()
        else {
            continue;
        };
        budget.spend(view.creatures.len() as u64)?;
        let mut losses = [0usize; 2];
        for creature in &view.creatures {
            if i64::from(creature.damage) + i64::from(*amount) >= i64::from(creature.toughness)
                && let Some(controller) = controllers.get(&creature.object)
                && view
                    .characteristics
                    .get(&creature.object)
                    .is_some_and(|c| !c.abilities.contains("Indestructible"))
            {
                losses[controller.index()] += 1;
            }
        }
        if losses[prompt.actor.opponent().index()] > losses[prompt.actor.index()]
            && best
                .is_none_or(|previous: &TieredOption| option.cost.generic < previous.cost.generic)
        {
            best = Some(option);
        }
    }
    Ok(best)
}
