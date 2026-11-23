//! Entry, Class-level and cast triggers. Collect during events; stack only at priority
//! boundaries, after resolution and SBAs (CR 603.2–603.3).
use super::*;

#[cfg(test)]
#[path = "triggers/graveyard_arrival_tests.rs"]
mod graveyard_arrival_tests;

#[cfg(test)]
mod suppression_tests {
    use super::*;
    use Player::{One as A, Two as B};

    fn creature(abilities: CreatureAbilities) -> Definition {
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 2,
            },
            keywords: BTreeSet::new(),
            abilities,
        }
    }

    #[test]
    fn entry_suppression_depends_on_entering_type_and_live_battlefield_source() {
        // Synthetic artifacts and lands let the suppression predicate be tested
        // without pretending a partially implemented real card is supported.
        for ability in [
            StaticAbility::SuppressCreatureEntryTriggers,
            StaticAbility::SuppressArtifactAndCreatureEntryTriggers,
        ] {
            for source_zone in [Zone::Battlefield, Zone::Hand, Zone::Graveyard, Zone::Exile] {
                for controller in [A, B] {
                    for source_is_creature in [false, true] {
                        for kind in [
                            CardType::Creature,
                            CardType::Artifact,
                            CardType::Enchantment,
                            CardType::Land,
                        ] {
                            let instruction = Instruction::Draw { count: 1 };
                            let trigger = TriggeredAbility {
                                instructions: vec![instruction.clone()],
                            };
                            let entering = match kind {
                                CardType::Creature => creature(CreatureAbilities {
                                    enter_triggers: vec![EntryTrigger::Instructions(vec![
                                        instruction,
                                    ])],
                                    ..Default::default()
                                }),
                                CardType::Artifact => Definition::Artifact {
                                    mana_ability: None,
                                    cost: ManaCost::default(),
                                    enter_triggers: vec![trigger],
                                    static_abilities: BTreeSet::new(),
                                    ability: None,
                                },
                                CardType::Enchantment => Definition::Class {
                                    cost: ManaCost::default(),
                                    enter_triggers: vec![trigger],
                                    levels: vec![],
                                },
                                CardType::Land => Definition::TriggeredLand {
                                    types: BTreeSet::new(),
                                    enters_tapped: false,
                                    enter_triggers: vec![trigger],
                                    enters_tapped_unless: None,
                                    untapped_triggers: vec![],
                                },
                                _ => unreachable!(),
                            };
                            let suppressor = if source_is_creature {
                                creature(CreatureAbilities {
                                    static_abilities: [ability.clone()].into(),
                                    ..Default::default()
                                })
                            } else {
                                Definition::Artifact {
                                    mana_ability: None,
                                    cost: ManaCost::default(),
                                    enter_triggers: vec![],
                                    static_abilities: [ability.clone()].into(),
                                    ability: None,
                                }
                            };
                            let defs = Definitions::from([
                                ("entering".into(), entering),
                                ("suppressor".into(), suppressor),
                            ]);
                            let mut game = Game::with_turns(
                                &defs,
                                &Setup {
                                    active: A,
                                    life: [20, 20],
                                    objects: vec![
                                        SetupObject {
                                            card: "entering".into(),
                                            owner: A,
                                            zone: Zone::Hand,
                                        },
                                        SetupObject {
                                            card: "suppressor".into(),
                                            owner: controller,
                                            zone: source_zone,
                                        },
                                    ],
                                },
                            )
                            .unwrap();
                            enter_battlefield(&defs, &mut game.snapshot, ObjectId(1)).unwrap();
                            let suppressed = source_zone == Zone::Battlefield && (kind == CardType::Creature || (kind == CardType::Artifact && ability == StaticAbility::SuppressArtifactAndCreatureEntryTriggers));
                            assert_eq!(
                                game.snapshot.waiting_triggers.len(),
                                usize::from(!suppressed),
                                "{ability:?} {source_zone:?} {controller:?} {source_is_creature} {kind:?}"
                            );
                            // Changing the suppressor's zone cannot retroactively
                            // create or remove the trigger for an earlier event.
                            game.snapshot
                                .state
                                .move_object(
                                    ObjectId(2),
                                    if source_zone == Zone::Battlefield {
                                        Zone::Graveyard
                                    } else {
                                        Zone::Battlefield
                                    },
                                )
                                .unwrap();
                            assert_eq!(
                                game.snapshot.waiting_triggers.len(),
                                usize::from(!suppressed)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn entering_suppressor_applies_to_its_own_trigger_including_tokens() {
        for token in [false, true] {
            let abilities = CreatureAbilities {
                static_abilities: [StaticAbility::SuppressArtifactAndCreatureEntryTriggers].into(),
                enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::Draw {
                    count: 1,
                }])],
                ..Default::default()
            };
            let definition = if token {
                Definition::TokenCreature {
                    additional_types: Default::default(),
                    stats: Stats::Fixed {
                        power: 1,
                        toughness: 2,
                    },
                    colors: BTreeSet::new(),
                    subtypes: BTreeSet::new(),
                    keywords: BTreeSet::new(),
                    abilities,
                }
            } else {
                creature(abilities)
            };
            let defs = Definitions::from([("newcomer".into(), definition)]);
            let mut game = Game::with_turns(
                &defs,
                &Setup {
                    active: A,
                    life: [20, 20],
                    objects: vec![],
                },
            )
            .unwrap();
            // This is the entry-event boundary also used after token creation.
            let id = game
                .snapshot
                .state
                .insert("newcomer".into(), A, Zone::Battlefield)
                .unwrap();
            game.snapshot.state.objects.get_mut(&id).unwrap().token = token;
            detect_entry(&defs, &mut game.snapshot, id).unwrap();
            assert!(game.snapshot.waiting_triggers.is_empty());
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StaticAbility {
    SkipUntapForLandSubtype(BasicLandType),
    SkipUntapForNonbasicLands,
    SkipOwnUntap,
    ManaAbilityRequiresArtifacts(usize),
    DamageCantBePrevented,
    /// Damage dealt by this permanent can't be prevented.
    ThisDamageCantBePrevented,
    /// Prevent damage to this permanent from sources of the specified colors.
    PreventDamageFromColor(Color),
    /// Prevent this much of each damage event dealt to this permanent.
    PreventDamageToThis {
        amount: u16,
    },
    DoubleDamage,
    ReplaceDraw {
        player: DrawPlayer,
        replacement: DrawReplacement,
    },
    /// The player who would draw may apply this replacement.
    MayReplaceDraw {
        player: DrawPlayer,
        replacement: DrawReplacement,
    },
    /// Match the moving object's owner for the player filter.
    ExileInsteadOfPuttingInHand {
        from: HandMoveOrigin,
        player: ReplacementPlayer,
    },
    Devour {
        multiplier: u16,
    },
    Convoke,
    Delve,
    EvokeExileColor(Color),
    CantSpendManaToCast,
    CastFromOwnGraveyard,
    /// Cast from your graveyard by paying mana and exiling other cards that
    /// together have at least this many different card types.
    Escape {
        cost: ManaCost,
        minimum_card_types: usize,
    },
    EnterWithCountersForDelvedSpells,
    CantBlock,
    BlocksOnlyFlying,
    PlayersCantGainLife,
    PlayersCantPayLife,
    CantSearchLibraries(SearchPlayer),
    OpponentsEffectsCantSearchOwnLibraries,
    LimitLibrarySearch {
        player: SearchPlayer,
        cards: u16,
    },
    ChooseOpponentLibrarySearch,
    ExileCardsFoundInOpponentsLibrarySearches,
    Flash,
    /// Choose a name as this permanent enters; restrictions apply while present.
    NamedCardRules {
        spell_tax: u16,
        disable_nonmana: bool,
    },
    /// While this permanent's printed abilities apply, adjust generic spell costs.
    ModifySpellCost {
        player: SpellCostPlayer,
        change: GenericCostChange,
    },
    CreatureCardsCantEnterFromGraveyardsOrLibraries,
    CantCastFromGraveyardsOrLibraries,
    CardsInGraveyardsCantBeTargeted,
    CantActivateArtifactAbilities,
    CantActivateCreatureAbilities,
    SuppressCreatureEntryTriggers,
    SuppressArtifactAndCreatureEntryTriggers,
    /// Players skip their upkeep steps while this battlefield ability applies.
    SkipUpkeeps,
    /// Matching creatures enter under this source's control.
    ControlOpponentCreatureEntry,
    /// This entrant may copy a matching permanent from the pre-entry battlefield.
    MayEnterAsCopy {
        template_type: CardType,
    },
    ChooseCreatureTypeOnEntry,
    MayCopyPermanentEntry {
        entrant_type: CardType,
        template_type: CardType,
        controller: EntryController,
    },
    /// Turn a supported physical front face up to its registered back face.
    PermanentsEnterBackFaceUp {
        controller: EntryController,
    },
    PermanentsEnterTapped {
        card_type: Option<CardType>,
        controller: EntryController,
    },
    ExileUncastCreatureEntry,
    /// Each matching entry causes a permanent's triggered ability to trigger
    /// one additional time. The controller filter applies to the permanent
    /// with the triggered ability, relative to this static ability's source.
    AdditionalEntryTrigger {
        entrant_type: Option<CardType>,
        controller: EntryController,
    },
    /// The controller filter compares the token creator to this source's controller.
    ReplaceTokenCreation {
        controller: EntryController,
        replacement: TokenCreationReplacement,
    },
    /// Prohibits a draw once the player has already drawn this many cards this turn.
    LimitDrawsPerTurn {
        player: DrawPlayer,
        max: u16,
    },
    IncreaseNoncreatureSpellCost(u16),
    /// Replace two or more mana from a land tapped for mana with one colorless mana.
    ReplaceMultipleLandManaWithColorless,
    /// This object's own spell is protected while its printed abilities apply.
    ThisSpellCantBeCountered,
    /// This permanent protects its current controller's spells on the stack.
    SpellsYouControlCantBeCountered,
    MayEnterAsCopyWithinManaSpent {
        template_type: CardType,
        additions: PermanentCopyAdditions,
    },
    Sunburst,
    EnterWithCountersEqualToX(crate::CounterKind),
    EnterWithCounters {
        kind: crate::CounterKind,
        count: u16,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryTrigger {
    Instructions(Vec<Instruction>),
    Targeted(Effect),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggeredAbility {
    pub instructions: Vec<Instruction>,
}

/// One trigger per event that puts any permanent card into your graveyard.
/// The source's counter is checked when the event happens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermanentGraveyardTrigger {
    pub while_has_counter: crate::CounterKind,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastFilter {
    ManaValueAtLeast { minimum: u32 },
    InstantOrSorcery,
    SecondSpell,
    AnySpell,
    NoncreatureSpell,
    OpponentSpell,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastAbility {
    MayRevealTopToCounterSpell,
    // Keep the serialized form of existing cast triggers.
    #[serde(untagged)]
    Instructions {
        instructions: Vec<Instruction>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastTrigger {
    pub filter: CastFilter,
    pub ability: CastAbility,
}

/// Public delayed effect created by a resolved spell or ability. Its controller
/// and source identity are captured even when the source is no longer present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelayedTrigger {
    pub source: ObjectId,
    pub source_card: String,
    pub controller: Player,
    pub created_turn: u32,
    pub instructions: Vec<Instruction>,
}
pub(super) fn delay(
    s: &mut Snapshot,
    spell: &Spell,
    instructions: Vec<Instruction>,
) -> Result<(), Error> {
    let created_turn = s.turn.as_ref().ok_or(Error::Timing)?.number;
    let (source, source_card) = origin(s, spell)?;
    s.delayed_triggers.push(DelayedTrigger {
        source,
        source_card,
        controller: spell.controller,
        created_turn,
        instructions,
    });
    Ok(())
}

pub(super) fn origin(s: &Snapshot, spell: &Spell) -> Result<(ObjectId, String), Error> {
    Ok(match &spell.kind {
        SpellKind::PendingTargetedTrigger {
            source,
            source_card,
            ..
        }
        | SpellKind::TargetedTrigger {
            source,
            source_card,
            ..
        }
        | SpellKind::Ability {
            source,
            source_card,
            ..
        }
        | SpellKind::TriggeredAbility {
            source,
            source_card,
            ..
        }
        | SpellKind::TargetedAbility {
            source,
            source_card,
            ..
        } => (*source, source_card.clone()),
        _ => (
            spell.object,
            s.state
                .objects
                .get(&spell.object)
                .ok_or(Error::Object)?
                .card
                .clone(),
        ),
    })
}
pub(super) fn upkeep(s: &mut Snapshot) -> Result<(), Error> {
    let number = s.turn.as_ref().ok_or(Error::Timing)?.number;
    for trigger in std::mem::take(&mut s.delayed_triggers) {
        if trigger.created_turn < number {
            queue(
                s,
                trigger.source,
                trigger.source_card,
                trigger.controller,
                trigger.instructions,
            )?;
        } else {
            s.delayed_triggers.push(trigger);
        }
    }
    Ok(())
}

/// The spell has finished casting and paying its costs. Capture sources and
/// controllers now, before SBAs can remove a source (CR 601.2i, 603.3a).
pub(super) fn spell_cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<(), Error> {
    let object = s.state.objects.get(&spell).ok_or(Error::Object)?;
    if object.zone != Zone::Stack || object.spell_copy {
        return Err(Error::IllegalObject);
    }
    // Record every cast path, before the object can resolve, be countered or leave.
    // Spell copies do not call this hook and are not casts.
    if let Some(cast) = &mut s.cast_spell_this_game {
        cast[actor.index()] = true;
    }
    s.cast_colors_this_turn[actor.index()].extend(continuous::colors(defs, &s.state, object.id));
    let types = continuous::types(defs, &s.state, object.id);
    let instant_or_sorcery =
        types.contains(&CardType::Instant) || types.contains(&CardType::Sorcery);
    let noncreature = !types.contains(&CardType::Creature);
    let mana_value = s.mana_value(defs, object);
    countering::spell_cast(s, actor, spell);
    let cast_count = if let Some(turn) = s.turn.as_mut() {
        let count = &mut turn.spells_cast[actor.index()];
        *count = count.checked_add(1).ok_or(Error::Capacity)?;
        *count
    } else {
        0
    };
    let mut detected = vec![];
    for emblem in &s.emblems {
        if emblem.player == actor && emblem.ability == EmblemAbility::DrawOnSpellCast {
            detected.push((
                emblem.object,
                "Draw-on-cast emblem".into(),
                emblem.player,
                vec![Instruction::Draw { count: 1 }],
            ));
        }
    }
    for source in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield)
    {
        let class_triggers;
        let triggers = match &defs[&source.card] {
            Definition::Class { levels, .. } => {
                class_triggers = levels
                    .iter()
                    .take(usize::from(source.class_level.saturating_sub(1)))
                    .flat_map(|l| l.cast_triggers.iter().cloned())
                    .collect::<Vec<_>>();
                &class_triggers[..]
            }
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => &abilities.cast_triggers[..],
            Definition::Equipment { cast_triggers, .. }
            | Definition::Enchantment { cast_triggers, .. } => &cast_triggers[..],
            _ => &[],
        };
        for trigger in triggers {
            let matches = match (trigger.filter, source.controller == actor) {
                (CastFilter::OpponentSpell, false) | (CastFilter::AnySpell, true) => true,
                (CastFilter::ManaValueAtLeast { minimum }, true) => mana_value >= minimum,
                (CastFilter::InstantOrSorcery, true) => instant_or_sorcery,
                (CastFilter::NoncreatureSpell, true) => noncreature,
                (CastFilter::SecondSpell, true) => cast_count == 2,
                _ => false,
            };
            if matches && continuous::printed_abilities(defs, &s.state, source.id) {
                let instructions = match &trigger.ability {
                    CastAbility::MayRevealTopToCounterSpell => {
                        vec![Instruction::MayRevealTopToCounterSpell { spell }]
                    }
                    CastAbility::Instructions { instructions } => instructions.clone(),
                };
                detected.push((
                    source.id,
                    source.card.clone(),
                    source.controller,
                    instructions,
                ));
            }
        }
    }
    for (source, source_card, controller, instructions) in detected {
        queue(s, source, source_card, controller, instructions)?;
    }
    let card = &s.state.objects[&spell].card;
    if matches!(
        defs[card],
        Definition::TargetedStormSpell { .. } | Definition::StormSpell { .. }
    ) && continuous::printed_abilities(defs, &s.state, spell)
    {
        let count = if let Some(turn) = &s.turn {
            // Use both seats' casts and exclude this cast. A response to the
            // trigger cannot change the count (CR 702.40a).
            (cast_count - 1)
                .checked_add(turn.spells_cast[actor.opponent().index()])
                .ok_or(Error::Capacity)?
        } else {
            0
        };
        let original = s
            .stack
            .iter()
            .find(|item| item.object == spell)
            .ok_or(Error::Object)?;
        queue(
            s,
            spell,
            card.clone(),
            actor,
            vec![Instruction::CopyStormSpell {
                original: Box::new(original.clone()),
                card: card.clone(),
                count,
            }],
        )?;
    }
    Ok(())
}

pub(super) fn land_played(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    played: ObjectId,
) -> Result<(), Error> {
    let state = &s.state;
    let detected: Vec<_> = state
        .objects
        .values()
        .filter(|source| {
            source.zone == Zone::Battlefield && source.controller == actor && source.id != played
        })
        .flat_map(|source| {
            let name = state.faces(source).effective;
            defs.other_land_played(name)
                .iter()
                .filter(move |_| continuous::printed_abilities(defs, state, source.id))
                .map(move |ability| (source.id, source.card.clone(), ability.instructions.clone()))
        })
        .collect();
    for (source, name, instructions) in detected {
        queue(s, source, name, actor, instructions)?;
    }
    Ok(())
}

pub(super) fn queue(
    s: &mut Snapshot,
    source: ObjectId,
    source_card: String,
    controller: Player,
    instructions: Vec<Instruction>,
) -> Result<(), Error> {
    let trigger = new_trigger(s, source, source_card, controller, instructions)?;
    s.waiting_triggers.push(trigger);
    Ok(())
}

pub(super) struct GraveyardDeparture<'a> {
    source: ObjectId,
    card: String,
    controller: Player,
    ability: &'a TriggeredAbility,
    count: usize,
}

impl GraveyardDeparture<'_> {
    pub(super) fn queue(self, s: &mut Snapshot) -> Result<(), Error> {
        for _ in 0..self.count {
            queue(
                s,
                self.source,
                self.card.clone(),
                self.controller,
                self.ability.instructions.clone(),
            )?;
        }
        Ok(())
    }
}

/// These abilities look back at each card leaving a graveyard (CR 603.10a).
pub(super) fn graveyard_departures<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    movers: &[ObjectId],
) -> Vec<GraveyardDeparture<'a>> {
    let mut counts = [0; 2];
    for &id in movers {
        let card = &s.state.objects[&id];
        if card.zone == Zone::Graveyard
            && card.is_card()
            && characteristics::is_instant_or_sorcery(defs, &s.state, id)
        {
            counts[card.owner.index()] += 1;
        }
    }
    if counts == [0; 2] {
        return vec![];
    }
    s.state
        .objects
        .values()
        .filter(|source| source.zone == Zone::Battlefield && counts[source.controller.index()] > 0)
        .filter_map(|source| {
            let (Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. }) = s.state.faces(source).definition(defs)
            else {
                return None;
            };
            let ability = abilities.your_graveyard_spell_departure.as_ref()?;
            continuous::printed_abilities(defs, &s.state, source.id).then(|| GraveyardDeparture {
                source: source.id,
                card: source.card.clone(),
                controller: source.controller,
                ability,
                count: counts[source.controller.index()],
            })
        })
        .collect()
}

/// An arrival "from anywhere" uses the actual destination, card face and
/// battlefield sources after the whole zone event (CR 603.6c, 603.10).
pub(super) fn graveyard_arrivals(
    defs: &Definitions,
    s: &mut Snapshot,
    moved: &[ObjectId],
) -> Result<(), Error> {
    let mut arrivals = [vec![], vec![]];
    for &id in moved {
        let card = &s.state.objects[&id];
        if card.zone == Zone::Graveyard && card.is_card() {
            arrivals[card.owner.index()].push(id);
        }
    }
    if arrivals.iter().all(Vec::is_empty) {
        return Ok(());
    }
    let mut permanent_arrivals = [None; 2];
    let triggers: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|source| {
            source.zone == Zone::Battlefield && !arrivals[source.controller.index()].is_empty()
        })
        .filter_map(|source| {
            let (Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. }) = s.state.faces(source).definition(defs)
            else {
                return None;
            };
            let ability = abilities.your_graveyard_permanent_batch.as_ref()?;
            (source.counter_count(ability.while_has_counter) > 0
                && *permanent_arrivals[source.controller.index()].get_or_insert_with(|| {
                    arrivals[source.controller.index()].iter().any(|&id| {
                        continuous::types(defs, &s.state, id)
                            .into_iter()
                            .any(CardType::is_permanent)
                    })
                })
                && continuous::printed_abilities(defs, &s.state, source.id))
            .then_some((source.id, source.card.clone(), source.controller, ability))
        })
        .collect();
    for (source, name, controller, ability) in triggers {
        queue(s, source, name, controller, ability.instructions.clone())?;
    }
    Ok(())
}

/// Once each turn, a post-event battlefield ability can watch a batch that
/// moved at least one actual card to exile, after any replacements applied.
pub(super) fn card_exiled(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    let detected = s
        .state
        .objects
        .values()
        .filter(|source| {
            source.zone == Zone::Battlefield
                && source.controller == s.active
                && !s.exile_triggers_used.contains(&source.id)
        })
        .filter_map(|source| {
            let (Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. }) = s.state.faces(source).definition(defs)
            else {
                return None;
            };
            let ability = abilities.your_turn_exile_trigger.as_ref()?;
            continuous::printed_abilities(defs, &s.state, source.id)
                .then(|| (source.id, source.card.clone(), ability.instructions.clone()))
        })
        .collect::<Vec<_>>();
    for (source, name, instructions) in detected {
        queue(s, source, name, s.active, instructions)?;
        s.exile_triggers_used.insert(source);
    }
    Ok(())
}

pub(super) fn new_trigger(
    s: &mut Snapshot,
    source: ObjectId,
    source_card: String,
    controller: Player,
    instructions: Vec<Instruction>,
) -> Result<Spell, Error> {
    let identity = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    Ok(Spell {
        cost_choice: None,
        object: identity,
        controller,
        kind: SpellKind::TriggeredAbility {
            source,
            source_card,
            instructions,
        },
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerPrompt {
    pub actor: Player,
    /// Order all these identities from bottom to top of the stack.
    pub abilities: Vec<Spell>,
}

impl Game<'_> {
    pub fn trigger_prompt(&self, actor: Player) -> Result<Option<TriggerPrompt>, Error> {
        if self.snapshot.replacement.is_some() || self.snapshot.devour.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        if self.snapshot.legends.is_some()
            || self.snapshot.resolving.is_some()
            || self.snapshot.opening.is_some()
            || !self.snapshot.ordered_triggers.is_empty()
        {
            return Ok(None);
        }
        let Some(expected) = ordering_actor(&self.snapshot) else {
            return Ok(None);
        };
        if actor != expected {
            return Err(Error::Priority);
        }
        Ok(Some(TriggerPrompt {
            actor,
            abilities: self
                .snapshot
                .waiting_triggers
                .iter()
                .filter(|t| t.controller == actor)
                .cloned()
                .collect(),
        }))
    }
}

#[cfg(test)]
pub(super) use super::entries::detect_entry;
pub(super) use super::entries::enter_battlefield;

pub(super) fn ordering_actor(s: &Snapshot) -> Option<Player> {
    if let Some(trigger) = s.ordered_triggers.front() {
        return Some(trigger.controller);
    }
    [s.active, s.active.opponent()]
        .into_iter()
        .find(|actor| s.waiting_triggers.iter().any(|t| t.controller == *actor))
}

/// Single abilities have no ordering choice; multiple abilities are an explicit
/// controller decision. Active player's group is stacked before nonactive's.
pub(super) fn prepare(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    if s.legends.is_some()
        || s.progress != Progress::Active
        || s.opening.is_some()
        || s.resolving.is_some()
        || s.turn.as_ref().is_some_and(|t| t.pending.is_some())
    {
        return Ok(());
    }
    state_based_actions(defs, s)?;
    if s.legends.is_some() || s.progress != Progress::Active {
        return Ok(());
    }
    loop {
        if !drain_ordered(defs, s) {
            break;
        }
        if s.waiting_triggers.is_empty() {
            s.waiting_triggers = std::mem::take(&mut s.next_trigger_batch);
        }
        let Some(actor) = ordering_actor(s) else {
            break;
        };
        let ids: Vec<_> = s
            .waiting_triggers
            .iter()
            .filter(|t| t.controller == actor)
            .map(|t| t.object)
            .collect();
        if ids.len() > 1 {
            break;
        }
        stack_order(s, actor, &ids)?;
    }
    Ok(())
}

pub(super) fn choose(s: &mut Snapshot, actor: Player, order: &[ObjectId]) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    if s.resolving.is_some() || s.opening.is_some() || !s.ordered_triggers.is_empty() {
        return Err(Error::PendingDecision);
    }
    if ordering_actor(s) != Some(actor) {
        return Err(Error::Priority);
    }
    stack_order(s, actor, order)
}

fn stack_order(s: &mut Snapshot, actor: Player, order: &[ObjectId]) -> Result<(), Error> {
    let expected: BTreeSet<_> = s
        .waiting_triggers
        .iter()
        .filter(|t| t.controller == actor)
        .map(|t| t.object)
        .collect();
    if order.len() != expected.len() || order.iter().copied().collect::<BTreeSet<_>>() != expected {
        return Err(Error::Choice);
    }
    for id in order {
        let index = s
            .waiting_triggers
            .iter()
            .position(|t| t.object == *id)
            .unwrap();
        s.ordered_triggers
            .push_back(s.waiting_triggers.remove(index));
    }
    s.passes = 0;
    Ok(())
}

/// Stage target selection before stacking. Required targets follow CR 603.3d;
/// an optional request may commit no target.
pub(super) fn queue_targeted(
    s: &mut Snapshot,
    source: ObjectId,
    source_card: String,
    controller: Player,
    effect: Effect,
) -> Result<(), Error> {
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.waiting_triggers.push(Spell {
        cost_choice: None,
        object,
        controller,
        kind: SpellKind::PendingTargetedTrigger {
            source,
            source_card,
            effect,
        },
    });
    Ok(())
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerTargetPrompt {
    pub actor: Player,
    pub ability: Spell,
    pub targets: Vec<Target>,
    pub minimum: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divided_damage: Option<u16>,
}
fn divided_damage(trigger: &Spell) -> Option<u16> {
    match trigger.kind {
        SpellKind::PendingTargetedTrigger {
            effect: Effect::DivideDamageAmongCreaturesAndPlaneswalkers { amount },
            ..
        } => Some(amount),
        _ => None,
    }
}
fn minimum(trigger: &Spell) -> usize {
    usize::from(
        divided_damage(trigger).is_none()
            && !matches!(
                &trigger.kind,
                SpellKind::PendingTargetedTrigger {
                    effect: Effect::ExchangeControlOrSacrificeSource,
                    ..
                }
            ),
    )
}
pub(super) fn permits_target(s: &Snapshot, actor: Player, effect: &Effect, target: Target) -> bool {
    match (effect, target) {
        (Effect::ReturnGraveyardSpell, Target::Object(id)) => {
            s.state.objects.get(&id).is_some_and(|o| o.owner == actor)
        }
        (Effect::ExchangeControlOrSacrificeSource, Target::Object(id)) => s
            .state
            .objects
            .get(&id)
            .is_some_and(|o| o.controller != actor),
        _ => true,
    }
}
fn targets(defs: &Definitions, s: &Snapshot, trigger: &Spell) -> Vec<Target> {
    let SpellKind::PendingTargetedTrigger { effect, .. } = &trigger.kind else {
        return vec![];
    };
    casting::legal_targets(defs, s, &targeting::Source::stack(defs, s, trigger), effect)
        .into_iter()
        .filter(|target| permits_target(s, trigger.controller, effect, *target))
        .collect()
}
fn drain_ordered(defs: &Definitions, s: &mut Snapshot) -> bool {
    while let Some(trigger) = s.ordered_triggers.front() {
        if matches!(trigger.kind, SpellKind::PendingTargetedTrigger { .. }) {
            if minimum(trigger) == 0 || !targets(defs, s, trigger).is_empty() {
                return false;
            }
            // No legal choices: remove the trigger, retaining the level gained.
            s.ordered_triggers.pop_front();
        } else {
            let trigger = s.ordered_triggers.pop_front().unwrap();
            // A preselected target (such as the sole random opponent) still
            // has to be legal when the trigger is put on the stack.
            if let SpellKind::TargetedTrigger {
                target: Some(target),
                effect,
                ..
            } = &trigger.kind
                && !spell_target(
                    defs,
                    s,
                    &targeting::Source::stack(defs, s, &trigger),
                    effect,
                    *target,
                )
            {
                continue;
            }
            s.stack.push(trigger);
        }
    }
    true
}
impl Game<'_> {
    pub fn trigger_target_prompt(
        &self,
        actor: Player,
    ) -> Result<Option<TriggerTargetPrompt>, Error> {
        if self.snapshot.replacement.is_some() || self.snapshot.devour.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        if self.snapshot.legends.is_some() {
            return Ok(None);
        }
        let Some(trigger) = self.snapshot.ordered_triggers.front() else {
            return Ok(None);
        };
        if actor != trigger.controller {
            return Err(Error::Priority);
        }
        Ok(Some(TriggerTargetPrompt {
            actor,
            ability: trigger.clone(),
            targets: targets(self.definitions, &self.snapshot, trigger),
            minimum: minimum(trigger),
            divided_damage: divided_damage(trigger),
        }))
    }
}
pub(super) fn choose_target(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    ability: ObjectId,
    target: Option<Target>,
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let trigger = s.ordered_triggers.front().ok_or(Error::PendingDecision)?;
    if trigger.controller != actor {
        return Err(Error::Priority);
    }
    if trigger.object != ability
        || divided_damage(trigger).is_some()
        || match target {
            Some(target) => !targets(defs, s, trigger).contains(&target),
            None => minimum(trigger) != 0,
        }
    {
        return Err(Error::Target);
    }
    let mut trigger = s.ordered_triggers.pop_front().unwrap();
    let SpellKind::PendingTargetedTrigger {
        source,
        source_card,
        effect,
    } = trigger.kind
    else {
        return Err(Error::Choice);
    };
    trigger.kind = SpellKind::TargetedTrigger {
        source,
        source_card,
        target,
        effect,
    };
    let wards = targeting::wards(defs, s, actor, target);
    targeting::stack(s, trigger, wards)?;
    s.passes = 0;
    Ok(())
}

pub(super) fn choose_damage(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    ability: ObjectId,
    assignments: &[DamageAllocation],
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let trigger = s.ordered_triggers.front().ok_or(Error::PendingDecision)?;
    if trigger.controller != actor {
        return Err(Error::Priority);
    }
    if trigger.object != ability {
        return Err(Error::Choice);
    }
    let amount = divided_damage(trigger).ok_or(Error::Choice)?;
    let candidates = targets(defs, s, trigger);
    divided::validate(assignments, amount, 0, |id| {
        candidates.contains(&Target::Object(id))
    })?;
    let mut trigger = s.ordered_triggers.pop_front().unwrap();
    let SpellKind::PendingTargetedTrigger {
        source,
        source_card,
        ..
    } = trigger.kind
    else {
        unreachable!();
    };
    trigger.kind = SpellKind::TriggeredAbility {
        source,
        source_card,
        instructions: vec![Instruction::DividedTriggerDamage {
            assignments: assignments.to_vec(),
        }],
    };
    let wards = targeting::wards(
        defs,
        s,
        actor,
        assignments.iter().map(|slot| Target::Object(slot.target)),
    );
    targeting::stack(s, trigger, wards)?;
    s.passes = 0;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn definitions(triggers: usize) -> Definitions {
        Definitions::from([
            (
                "land".into(),
                Definition::TriggeredLand {
                    types: [BasicLandType::Island].into(),
                    enters_tapped: true,
                    enter_triggers: vec![
                        TriggeredAbility {
                            instructions: vec![Instruction::Draw { count: 1 }]
                        };
                        triggers
                    ],
                    enters_tapped_unless: None,
                    untapped_triggers: vec![],
                },
            ),
            ("plain".into(), Definition::BasicLand { mana: Mana::White }),
        ])
    }
    fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
        SetupObject {
            card: card.into(),
            owner,
            zone,
        }
    }
    #[test]
    fn simultaneous_controller_groups_stack_in_apnap_order() {
        let defs = definitions(2);
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects: vec![object("land", B, Zone::Hand), object("land", A, Zone::Hand)],
            },
        )
        .unwrap();
        // Controlled simultaneous entry fixture, deliberately detected NAP first.
        enter_battlefield(&defs, &mut game.snapshot, ObjectId(1)).unwrap();
        enter_battlefield(&defs, &mut game.snapshot, ObjectId(2)).unwrap();
        prepare(&defs, &mut game.snapshot).unwrap();
        assert_eq!(game.decision_actor(), Some(A));
        let a = game.trigger_prompt(A).unwrap().unwrap();
        let order_a: Vec<_> = a.abilities.iter().rev().map(|t| t.object).collect();
        game.act(
            A,
            &Action::OrderTriggers {
                abilities: order_a.clone(),
            },
        )
        .unwrap();
        assert_eq!(game.decision_actor(), Some(B));
        assert!(game.priority_prompt(A).is_err());
        let b = game.trigger_prompt(B).unwrap().unwrap();
        let order_b: Vec<_> = b.abilities.iter().rev().map(|t| t.object).collect();
        game.act(
            B,
            &Action::OrderTriggers {
                abilities: order_b.clone(),
            },
        )
        .unwrap();
        assert_eq!(game.decision_actor(), Some(A));
        assert_eq!(
            game.observe(A)
                .stack
                .iter()
                .map(|t| t.object)
                .collect::<Vec<_>>(),
            order_a.into_iter().chain(order_b).collect::<Vec<_>>()
        );
        assert_eq!(
            game.observe(A)
                .stack
                .iter()
                .map(|t| t.controller)
                .collect::<Vec<_>>(),
            vec![A, A, B, B]
        );
    }
    #[test]
    fn entry_and_waiting_abilities_roll_back_if_identity_allocation_fails() {
        let defs = definitions(1);
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects: vec![object("land", A, Zone::Hand)],
            },
        )
        .unwrap();
        game.snapshot.state.next_id = u64::MAX - 1;
        let before = game.snapshot.clone();
        assert_eq!(
            game.act(A, &Action::PlayLand { land: ObjectId(1) }),
            Err(Error::Capacity)
        );
        assert_eq!(game.snapshot, before);
    }
    #[test]
    fn triggers_wait_through_resolution_and_cannot_prevent_sba_loss() {
        let defs = definitions(1);
        for lose in [false, true] {
            let mut game = Game::with_turns(
                &defs,
                &Setup {
                    active: A,
                    life: [20, 20],
                    objects: vec![
                        object("land", A, Zone::Library),
                        object("plain", A, Zone::Library),
                    ],
                },
            )
            .unwrap();
            let mut instructions = vec![
                Instruction::SearchLand {
                    types: [BasicLandType::Island].into(),
                },
                Instruction::Look {
                    count: 1,
                    choice: LookChoice::OrderTop,
                },
            ];
            if lose {
                instructions.push(Instruction::Draw { count: 2 });
            }
            let ability = Spell {
                cost_choice: None,
                object: ObjectId(99),
                controller: A,
                kind: SpellKind::Ability {
                    source: ObjectId(98),
                    source_card: "fixture".into(),
                    instructions: instructions.clone(),
                },
            };
            resolution::begin(&defs, &mut game.snapshot, ability, instructions).unwrap();
            game.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::SearchLand {
                        card: Some(ObjectId(1)),
                    },
                },
            )
            .unwrap();
            assert_eq!(game.observe(A).stack.len(), 1);
            assert_eq!(game.observe(A).stack[0].object, ObjectId(99));
            assert!(game.trigger_prompt(A).unwrap().is_none());
            assert_eq!(game.snapshot.waiting_triggers.len(), 1);
            assert!(game.act(A, &Action::Pass).is_err());
            game.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::Order {
                        cards: vec![ObjectId(2)],
                    },
                },
            )
            .unwrap();
            if lose {
                assert_eq!(game.observe(A).progress, Progress::Winner(B));
                assert!(game.observe(A).stack.is_empty());
            } else {
                assert_eq!(game.observe(A).stack.len(), 1);
                assert!(game.snapshot.waiting_triggers.is_empty());
            }
        }
    }
}

#[cfg(test)]
mod cast_tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn creature() -> Definition {
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: BTreeSet::new(),
            abilities: CreatureAbilities {
                attack_triggers: vec![],
                draw_watchers: vec![],
                your_turn_exile_trigger: None,
                entry_watchers: vec![],
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![CastTrigger {
                    filter: CastFilter::NoncreatureSpell,
                    ability: CastAbility::Instructions {
                        instructions: vec![Instruction::Draw { count: 0 }],
                    },
                }],
                conditional: None,
                ..Default::default()
            },
        }
    }
    fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
        SetupObject {
            card: card.into(),
            owner,
            zone,
        }
    }
    #[test]
    fn cast_costs_and_spell_entry_roll_back_when_trigger_identity_is_exhausted() {
        let defs = Definitions::from([
            ("creature".into(), creature()),
            ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
            (
                "spell".into(),
                Definition::Instant {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                        any_color: false,
                    },
                    effect: Effect::Damage { amount: 1 },
                },
            ),
        ]);
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects: vec![
                    object("creature", A, Zone::Battlefield),
                    object("Mountain", A, Zone::Battlefield),
                    object("spell", A, Zone::Hand),
                ],
            },
        )
        .unwrap();
        game.act(
            A,
            &Action::TapLand {
                source: ObjectId(2),
                mana: Mana::Red,
            },
        )
        .unwrap();
        game.snapshot.state.next_id = u64::MAX - 1;
        let before = game.snapshot.clone();
        assert_eq!(
            game.act(
                A,
                &Action::Cast {
                    spell: ObjectId(3),
                    target: Target::Player(B),
                    payment: [0, 0, 0, 1, 0, 0]
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(game.snapshot, before);
    }
    #[test]
    fn last_life_cast_detects_trigger_before_sbas_but_game_ends_before_stacking_it() {
        let defs = Definitions::from([
            ("creature".into(), creature()),
            (
                "target".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Damage { amount: 1 },
                },
            ),
            (
                "counter".into(),
                Definition::AlternativeInstant {
                    cost: ManaCost::default(),
                    effect: Effect::Counter,
                    alternative: AlternativeCost::PayLifeAndExile {
                        life: 1,
                        color: Color::Blue,
                    },
                },
            ),
            (
                "blue".into(),
                Definition::Spell {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0, 1, 0, 0, 0, 0],
                        generic: 0,
                        any_color: false,
                    },
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            ),
        ]);
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: B,
                life: [1, 20],
                objects: vec![
                    object("creature", A, Zone::Battlefield),
                    object("target", B, Zone::Hand),
                    object("counter", A, Zone::Hand),
                    object("blue", A, Zone::Hand),
                ],
            },
        )
        .unwrap();
        game.act(
            B,
            &Action::Cast {
                spell: ObjectId(2),
                target: Target::Player(A),
                payment: [0; 6],
            },
        )
        .unwrap();
        let target = game.observe(A).stack[0].object;
        game.act(B, &Action::Pass).unwrap();
        game.act(
            A,
            &Action::CastAlternative {
                spell: ObjectId(3),
                target: Target::Object(target),
                alternative: AlternativePayment::ExileCard { card: ObjectId(4) },
            },
        )
        .unwrap();
        assert_eq!(game.observe(A).progress, Progress::Winner(B));
        assert_eq!(game.observe(A).stack.len(), 2);
        assert_eq!(game.snapshot.waiting_triggers.len(), 1);
        assert!(game.decision_actor().is_none());
    }
}
