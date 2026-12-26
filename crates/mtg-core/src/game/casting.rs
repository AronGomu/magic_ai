//! Targeted spell casting, including timing and nonmana costs.
use super::*;
/// The five object colors. Colorless objects have an empty color set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}
impl Color {
    pub const ALL: [Self; 5] = [Self::White, Self::Blue, Self::Black, Self::Red, Self::Green];
}

impl From<Color> for Mana {
    fn from(color: Color) -> Self {
        match color {
            Color::White => Self::White,
            Color::Blue => Self::Blue,
            Color::Black => Self::Black,
            Color::Red => Self::Red,
            Color::Green => Self::Green,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlternativeCost {
    PayLifeAndExile {
        life: u16,
        color: Color,
    },
    ExileOnOpponentsTurn {
        color: Color,
    },
    ReturnLand {
        land_type: BasicLandType,
    },
    WithoutManaCostIfLandTypes {
        you_control: BasicLandType,
        opponent_controls: BasicLandType,
    },
    WithoutManaCostIfFirstSpell,
    PayLifeIfLandType {
        life: u16,
        land_type: BasicLandType,
    },
    SacrificeNontokenCreature {
        color: Color,
    },
    SacrificeLands {
        land_type: BasicLandType,
        count: usize,
    },
    FlashbackSacrificeCreature,
    FlashbackSacrificeLand {
        land_type: BasicLandType,
    },
    OpponentGainsLifeIfLandType {
        life: u16,
        land_type: BasicLandType,
    },
    Sneak {
        mana: ManaCost,
    },
}
impl AlternativeCost {
    pub(super) fn mana_cost(&self) -> ManaCost {
        match self {
            Self::Sneak { mana } => mana.clone(),
            _ => ManaCost::default(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlternativePayment {
    ExileCard { card: ObjectId },
    ReturnLand { land: ObjectId },
    WithoutManaCost,
    PayLife,
    SacrificeCreature { creature: ObjectId },
    SacrificeLands { lands: Vec<ObjectId> },
    FlashbackSacrificeCreature { creature: ObjectId },
    FlashbackSacrificeLand { land: ObjectId },
    OpponentGainsLife,
    Sneak { attacker: ObjectId },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdditionalPayment {
    Discard { card: ObjectId },
    PayLife,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastPayment {
    Mana([u16; 6]),
    /// Announced Phyrexian-symbol choices, not an alternative casting cost.
    Phyrexian {
        life_symbols: [u16; 5],
        payment: [u16; 6],
    },
    Alternative(AlternativePayment),
    AlternativeAndMana {
        alternative: AlternativePayment,
        payment: [u16; 6],
    },
    ManaAndAdditional {
        additional: AdditionalPayment,
        payment: [u16; 6],
    },
}
/// Cost choices and paid objects that can matter after payment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastCostChoice {
    WithoutManaCost,
    Kicked {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        without_mana_cost: bool,
    },
    DiscardOrLife {
        /// None records a discard without exposing the old hand identity.
        life_paid: Option<u16>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        without_mana_cost: bool,
    },
    Alternative {
        payment: AlternativePayment,
        life_paid: u32,
    },
    PhyrexianLife {
        symbols: [u16; 5],
    },
    Delve {
        /// The new public exile identities, in payment order.
        exiled: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        without_mana_cost: bool,
    },
    Escape {
        /// The fresh public identities of the cards exiled together for this cost.
        exiled: Vec<ObjectId>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlternativePrompt {
    ExileCard {
        life: u16,
        candidates: Vec<ObjectId>,
    },
    ReturnLand {
        candidates: Vec<ObjectId>,
    },
    WithoutManaCost,
    PayLife {
        life: u16,
    },
    SacrificeNontokenCreature {
        color: Color,
        candidates: Vec<ObjectId>,
    },
    SacrificeLands {
        land_type: BasicLandType,
        count: usize,
        candidates: Vec<ObjectId>,
    },
    FlashbackSacrificeCreature {
        candidates: Vec<ObjectId>,
        /// A separate permission may also offer a cast for the printed mana cost.
        required: bool,
    },
    FlashbackSacrificeLand {
        land_type: BasicLandType,
        candidates: Vec<ObjectId>,
        required: bool,
    },
    OpponentGainsLife {
        life: u16,
    },
    Sneak {
        candidates: Vec<ObjectId>,
        required: bool,
    },
}
impl AlternativePrompt {
    pub fn required(&self) -> bool {
        matches!(
            self,
            Self::FlashbackSacrificeCreature { required: true, .. }
                | Self::FlashbackSacrificeLand { required: true, .. }
                | Self::Sneak { required: true, .. }
        )
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KickerPrompt {
    pub additional_cost: ManaCost,
    pub total_cost: ManaCost,
    pub targets: Vec<Target>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscardOrLifePrompt {
    pub discard_candidates: Vec<ObjectId>,
    pub life: Option<u16>,
}

#[derive(Clone, Copy)]
enum TargetedAdditional {
    None,
    Gift(Player),
    Kicker,
}

struct TargetedCast<'a> {
    cost: &'a ManaCost,
    effect: &'a Effect,
    tapped_gift_token: Option<&'a str>,
    kicker: Option<(&'a ManaCost, &'a Effect)>,
    discard_or_life: Option<u16>,
    alternative: Option<&'a AlternativeCost>,
    adventure: Option<&'a str>,
    requires_alternative: bool,
}

impl TargetedCast<'_> {
    fn source(
        &self,
        defs: &Definitions,
        s: &Snapshot,
        actor: Player,
        spell: ObjectId,
    ) -> Result<targeting::Source, Error> {
        if let Some(name) = self.adventure {
            targeting::Source::alternate_spell(
                defs,
                s,
                actor,
                spell,
                spell_costs::AlternateCharacteristics::Adventure(name),
            )
        } else {
            Ok(targeting::Source::spell(defs, s, actor, spell))
        }
    }
}

fn definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<TargetedCast<'a>, Error> {
    let o = s.state.objects.get(&spell).ok_or(Error::Object)?;
    let adventure = defs.adventure(&o.card).filter(|name| {
        matches!(
            defs[*name],
            Definition::TargetedSpell { .. } | Definition::Instant { .. }
        )
    });
    let cast_origin = permissions::require_cast_origin(defs, s, actor, spell);
    let mana_flashback = permissions::mana_flashback(defs, s, actor, spell);
    let printed_flashback = match &defs[&o.card] {
        Definition::AlternativeInstant {
            alternative: cost @ AlternativeCost::FlashbackSacrificeLand { .. },
            ..
        } => Some(cost),
        _ if defs.has_flashback_sacrifice(&o.card) => {
            Some(&AlternativeCost::FlashbackSacrificeCreature)
        }
        _ => None,
    };
    let flashback = o.zone == Zone::Graveyard
        && o.owner == actor
        && o.is_card()
        && printed_flashback.is_some()
        && continuous::printed_abilities(defs, &s.state, spell);
    let mut requires_alternative = flashback && cast_origin.is_err();
    let name = if let Some(name) = adventure {
        permissions::require_adventure_origin(defs, s, actor, spell)?;
        name
    } else {
        if flashback {
            prohibitions::check_cast(defs, s, o.zone)?;
        } else {
            cast_origin?;
        }
        &o.card
    };
    let mut tapped_gift_token = None;
    let mut kicker = None;
    let mut discard_or_life = None;
    let (cost, effect, alternative) = match &defs[name] {
        Definition::ReplicateSpell {
            cost,
            timing,
            effect,
            ..
        }
        | Definition::TargetedSpell {
            cost,
            timing,
            effect,
        }
        | Definition::TargetedStormSpell {
            cost,
            timing,
            effect,
        } => {
            if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
                return Err(Error::Timing);
            }
            (cost, effect, None)
        }
        Definition::TargetedKickerSpell {
            cost,
            timing,
            effect,
            kicker: additional,
            kicked_effect,
        } => {
            if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
                return Err(Error::Timing);
            }
            kicker = Some((additional, kicked_effect));
            (cost, effect, None)
        }
        Definition::TargetedSpellWithDiscardOrLife {
            cost,
            timing,
            effect,
            life,
        } => {
            if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
                return Err(Error::Timing);
            }
            discard_or_life = Some(*life);
            (cost, effect, None)
        }
        Definition::GiftBounceSpell {
            cost,
            timing,
            tapped_token,
        } => {
            if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
                return Err(Error::Timing);
            }
            tapped_gift_token = Some(tapped_token.as_str());
            (cost, &Effect::ReturnOpponentCreature, None)
        }
        Definition::Aura { cost, .. } => {
            if !permissions::sorcery_timing(s, actor, spell) {
                return Err(Error::Timing);
            }
            (cost, &Effect::Enchant, None)
        }
        Definition::Instant { cost, effect } => (cost, effect, None),
        Definition::AlternativeInstant {
            cost,
            effect,
            alternative,
        } => (
            cost,
            effect,
            (!mana_flashback && !permissions::free(s, actor, spell)).then_some(alternative),
        ),
        Definition::TargetedSpellWithAlternative {
            cost,
            timing,
            effect,
            alternative,
        } => {
            let alternative = (!mana_flashback
                && !permissions::free(s, actor, spell)
                && (!matches!(alternative, AlternativeCost::Sneak { .. })
                    || sneak_combat(s, actor).is_some()))
            .then_some(alternative);
            if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
                if !matches!(alternative, Some(AlternativeCost::Sneak { .. })) {
                    return Err(Error::Timing);
                }
                requires_alternative = true;
            }
            (cost, effect, alternative)
        }
        _ => return Err(Error::IllegalObject),
    };
    Ok(TargetedCast {
        cost,
        effect,
        tapped_gift_token,
        kicker,
        discard_or_life,
        alternative: if flashback {
            printed_flashback
        } else {
            alternative
                .filter(|cost| !matches!(cost, AlternativeCost::FlashbackSacrificeLand { .. }))
        },
        adventure,
        requires_alternative,
    })
}

fn discard_candidate(object: &crate::Object, actor: Player, spell: ObjectId) -> bool {
    object.id != spell && object.zone == Zone::Hand && object.owner == actor && object.is_card()
}
fn controls_land_type(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    kind: BasicLandType,
) -> bool {
    let types = BTreeSet::from([kind]);
    s.state.objects.values().any(|o| {
        o.zone == Zone::Battlefield
            && o.controller == actor
            && lands::matches_current(defs, &s.state, o.id, &types)
    })
}

// CR 702.190a. In this step priority follows the turn-based declaration of blockers.
fn sneak_combat(s: &Snapshot, actor: Player) -> Option<&Combat> {
    s.turn
        .as_ref()
        .filter(|turn| {
            actor == s.active
                && actor == s.state.priority
                && s.resolving.is_none()
                && turn.step == Step::DeclareBlockers
                && turn.pending.is_none()
        })
        .map(|turn| &turn.combat)
}

pub(super) fn alternative_prompt(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    cost: &AlternativeCost,
) -> Option<AlternativePrompt> {
    if permissions::free(s, actor, spell)
        || (permissions::mana_flashback(defs, s, actor, spell)
            && !matches!(
                cost,
                AlternativeCost::FlashbackSacrificeCreature
                    | AlternativeCost::FlashbackSacrificeLand { .. }
            ))
    {
        return None;
    }
    match cost {
        AlternativeCost::ExileOnOpponentsTurn { color } => {
            if s.active == actor {
                None
            } else {
                alternative_prompt(
                    defs,
                    s,
                    actor,
                    spell,
                    &AlternativeCost::PayLifeAndExile {
                        life: 0,
                        color: *color,
                    },
                )
            }
        }
        AlternativeCost::PayLifeAndExile { life, color } => {
            if !life::can_pay(defs, s, actor, u32::from(*life)) {
                return None;
            }
            // The casting spell is already on its way to the stack and cannot
            // also be exiled to pay its own cost (CR 601.2a, 601.2h).
            let candidates: Vec<_> = s
                .state
                .objects
                .values()
                .filter(|o| {
                    o.id != spell
                        && o.zone == Zone::Hand
                        && o.owner == actor
                        && continuous::colors(defs, &s.state, o.id).contains(color)
                })
                .map(|o| o.id)
                .collect();
            (!candidates.is_empty()).then_some(AlternativePrompt::ExileCard {
                life: *life,
                candidates,
            })
        }
        AlternativeCost::ReturnLand { land_type }
        | AlternativeCost::FlashbackSacrificeLand { land_type }
        | AlternativeCost::SacrificeLands { land_type, .. } => {
            let types = BTreeSet::from([*land_type]);
            let candidates: Vec<_> = s
                .state
                .objects
                .values()
                .filter(|o| {
                    o.zone == Zone::Battlefield
                        && o.controller == actor
                        && lands::matches_current(defs, &s.state, o.id, &types)
                })
                .map(|o| o.id)
                .collect();
            match cost {
                AlternativeCost::SacrificeLands { count, .. }
                    if *count > 0 && candidates.len() >= *count =>
                {
                    Some(AlternativePrompt::SacrificeLands {
                        land_type: *land_type,
                        count: *count,
                        candidates,
                    })
                }
                AlternativeCost::ReturnLand { .. } if !candidates.is_empty() => {
                    Some(AlternativePrompt::ReturnLand { candidates })
                }
                AlternativeCost::FlashbackSacrificeLand { .. } if !candidates.is_empty() => {
                    Some(AlternativePrompt::FlashbackSacrificeLand {
                        land_type: *land_type,
                        candidates,
                        required: false,
                    })
                }
                _ => None,
            }
        }
        AlternativeCost::WithoutManaCostIfLandTypes {
            you_control,
            opponent_controls,
        } => (controls_land_type(defs, s, actor, *you_control)
            && controls_land_type(defs, s, actor.opponent(), *opponent_controls))
        .then_some(AlternativePrompt::WithoutManaCost),
        AlternativeCost::WithoutManaCostIfFirstSpell => s
            .cast_spell_this_game
            .is_some_and(|cast| !cast[actor.index()])
            .then_some(AlternativePrompt::WithoutManaCost),
        AlternativeCost::PayLifeIfLandType { life, land_type } => {
            (life::can_pay(defs, s, actor, u32::from(*life))
                && controls_land_type(defs, s, actor, *land_type))
            .then_some(AlternativePrompt::PayLife { life: *life })
        }
        AlternativeCost::SacrificeNontokenCreature { color } => {
            let candidates: Vec<_> = resolution::permanent_choice_candidates(
                defs,
                s,
                actor,
                SacrificeFilter::NontokenCreature,
            )
            .filter(|&id| continuous::colors(defs, &s.state, id).contains(color))
            .collect();
            (!candidates.is_empty()).then_some(AlternativePrompt::SacrificeNontokenCreature {
                color: *color,
                candidates,
            })
        }
        AlternativeCost::FlashbackSacrificeCreature => {
            let candidates: Vec<_> = resolution::controlled_creatures(defs, s, actor).collect();
            (!candidates.is_empty()).then_some(AlternativePrompt::FlashbackSacrificeCreature {
                candidates,
                required: false,
            })
        }
        AlternativeCost::OpponentGainsLifeIfLandType { life, land_type } => {
            (controls_land_type(defs, s, actor, *land_type) && life::can_gain(defs, s))
                .then_some(AlternativePrompt::OpponentGainsLife { life: *life })
        }
        AlternativeCost::Sneak { .. } => {
            let candidates: Vec<_> = sneak_combat(s, actor)?
                .attackers
                .iter()
                .filter(|&(id, attack)| {
                    !attack.blocked
                        && s.state
                            .objects
                            .get(id)
                            .is_some_and(|o| o.zone == Zone::Battlefield && o.controller == actor)
                        && continuous::types(defs, &s.state, *id).contains(&CardType::Creature)
                })
                .map(|(&id, _)| id)
                .collect();
            (!candidates.is_empty()).then_some(AlternativePrompt::Sneak {
                candidates,
                required: false,
            })
        }
    }
}
pub(super) fn legal_targets(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    effect: &Effect,
) -> Vec<Target> {
    [Target::Player(Player::One), Target::Player(Player::Two)]
        .into_iter()
        .chain(s.state.objects.keys().copied().map(Target::Object))
        .chain(
            s.stack
                .iter()
                .filter(|item| item.kind.is_ability())
                .map(|item| Target::Object(item.object)),
        )
        .filter(|target| spell_target(defs, s, source, effect, *target))
        .collect()
}
pub(super) fn has_legal_target(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    effect: &Effect,
) -> bool {
    if matches!(
        effect,
        Effect::Counter
            | Effect::CounterAbility
            | Effect::CounterTriggeredOrColorless
            | Effect::CounterUnlessPay { .. }
            | Effect::CounterUnlessPayWithTargetDiscount { .. }
            | Effect::CounterInstantOrSorceryUnlessPay { .. }
            | Effect::CounterNoncreatureAndExile
            | Effect::CounterNoncreatureUnlessPay { .. }
            | Effect::CounterIfColor { .. }
            | Effect::CounterSpellAndCreateToken { .. }
            | Effect::CounterSpellWithManaValue { .. }
            | Effect::CounterSpellWithManaValueAtMost { .. }
            | Effect::CounterCreatureSpellByStats { .. }
            | Effect::CounterSpellOfColor { .. }
    ) {
        return s
            .stack
            .iter()
            .any(|item| spell_target(defs, s, source, effect, Target::Object(item.object)));
    }
    [Target::Player(Player::One), Target::Player(Player::Two)]
        .into_iter()
        .chain(s.state.objects.keys().copied().map(Target::Object))
        .chain(
            s.stack
                .iter()
                .filter(|item| item.kind.is_ability())
                .map(|item| Target::Object(item.object)),
        )
        .any(|target| spell_target(defs, s, source, effect, target))
}
impl Game<'_> {
    pub fn modal_prompt(&self, actor: Player, spell: ObjectId) -> Result<ModalPrompt, Error> {
        self.modal_prompt_for_payment(actor, spell, false)
    }

    pub fn modal_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<ModalPrompt, Error> {
        self.require_priority(actor)?;
        self.modal_prompt_in_window(actor, spell, staged)
    }

    pub(super) fn modal_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<ModalPrompt, Error> {
        let (cost, effects, condition) =
            modal_definition(self.definitions, &self.snapshot, actor, spell)?;
        let cost = permissions::spell_cost(self.definitions, &self.snapshot, actor, spell, cost)?;
        let available = mana_payment::Scope::NoncreatureSpell.available(&self.snapshot, actor);
        if !staged && !can_pay(&cost, &available) {
            return Err(Error::Payment);
        }
        let source = targeting::Source::spell(self.definitions, &self.snapshot, actor, spell);
        let can_choose_more = condition
            .is_some_and(|condition| condition.met(self.definitions, &self.snapshot, actor));
        let mut targets = BTreeMap::new();
        let mut modes = Vec::new();
        for (index, effect) in effects.iter().enumerate() {
            let options = mode_targets(self.definitions, &self.snapshot, &source, effect);
            if options.count.minimum <= options.count.maximum
                && options.candidates.len() >= options.count.minimum
                && mode_targets_available(effect, &options.candidates)
            {
                if can_choose_more {
                    targets.insert(index, options);
                }
                modes.push(ModeOption {
                    index,
                    effect: effect.clone(),
                });
            }
        }
        let multiple = (modes.len() > 1 && can_choose_more).then_some(MultipleModes {
            maximum: modes.len(),
            cost,
            available,
            targets,
        });
        Ok(ModalPrompt {
            actor,
            spell,
            modes,
            multiple,
        })
    }
    pub fn mode_cast_prompt(
        &self,
        actor: Player,
        spell: ObjectId,
        mode: usize,
    ) -> Result<CastPrompt, Error> {
        self.mode_cast_prompt_for_payment(actor, spell, mode, false)
    }

    pub fn mode_cast_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        mode: usize,
        staged: bool,
    ) -> Result<CastPrompt, Error> {
        self.require_priority(actor)?;
        self.mode_cast_prompt_in_window(actor, spell, mode, staged)
    }

    pub(super) fn mode_cast_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        mode: usize,
        staged: bool,
    ) -> Result<CastPrompt, Error> {
        let (cost, modes, _) = modal_definition(self.definitions, &self.snapshot, actor, spell)?;
        let effect = modes.get(mode).ok_or(Error::Mode)?;
        let available = mana_payment::Scope::NoncreatureSpell.available(&self.snapshot, actor);
        let cost = permissions::spell_cost(self.definitions, &self.snapshot, actor, spell, cost)?;
        let mana_payable = can_pay(&cost, &available);
        if !staged && !mana_payable {
            return Err(Error::Payment);
        }
        let source = targeting::Source::spell(self.definitions, &self.snapshot, actor, spell);
        let ModeTargets { candidates, count } =
            mode_targets(self.definitions, &self.snapshot, &source, effect);
        Ok(CastPrompt {
            gift: None,
            kicker: None,
            discard_or_life: None,
            adventure: None,
            phyrexian: None,
            alternative_mana: ManaCost::default(),
            replicate: None,
            actor,
            spell,
            cost: cost.clone(),
            available,
            mana_payable,
            alternative: None,
            targets: candidates,
            target_count: count,
            target_costs: vec![],
        })
    }
    pub fn cast_prompt(&self, actor: Player, spell: ObjectId) -> Result<CastPrompt, Error> {
        self.cast_prompt_for_payment(actor, spell, false)
    }

    pub fn cast_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<CastPrompt, Error> {
        self.require_priority(actor)?;
        self.cast_prompt_in_window(actor, spell, staged)
    }

    pub(super) fn can_cast_targeted_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
        base_targets_only: bool,
    ) -> bool {
        let s = &self.snapshot;
        let defs = self.definitions;
        let Ok(cast) = definition(defs, s, actor, spell) else {
            return false;
        };
        if matches!(
            cast.effect,
            Effect::CounterUnlessPayWithTargetDiscount { .. }
        ) {
            return self
                .cast_prompt_in_window(actor, spell, staged)
                .is_ok_and(|p| {
                    if base_targets_only {
                        !p.targets.is_empty()
                    } else {
                        p.has_targets()
                    }
                });
        }
        let scope = if cast.adventure.is_some() {
            mana_payment::Scope::NoncreatureSpell
        } else {
            mana_payment::Scope::for_spell(defs, s, spell)
        };
        let available = scope.available(s, actor);
        let base = permissions::mana_cost(s, actor, spell, cast.cost);
        let modifiers = if let Some(name) = cast.adventure {
            match spell_costs::for_alternate_characteristics(
                defs,
                s,
                actor,
                spell,
                spell_costs::AlternateCharacteristics::Adventure(name),
            ) {
                Ok(m) => m,
                Err(_) => return false,
            }
        } else {
            match spell_costs::for_spell(defs, s, actor, spell) {
                Ok(m) => m,
                Err(_) => return false,
            }
        };
        let Ok(cost) = modifiers.apply(&base) else {
            return false;
        };
        let Ok(alternative_mana) = cast.alternative.map_or_else(
            || Ok(ManaCost::default()),
            |cost| modifiers.apply(&cost.mana_cost()),
        ) else {
            return false;
        };
        let mana_payable = !cast.requires_alternative && can_pay(&cost, &available);
        let has_phyrexian = !cast.requires_alternative
            && cast.discard_or_life.is_none()
            && !matches!(
                defs[&s.state.objects[&spell].card],
                Definition::ReplicateSpell { .. }
            )
            && phyrexian::prompt(
                &cost,
                (!staged).then_some(available),
                life::payable(defs, s, actor),
            )
            .is_some();
        let has_alternative = cast.alternative.is_some_and(|c| {
            (staged || can_pay(&alternative_mana, &available))
                && alternative_prompt(defs, s, actor, spell, c).is_some()
        });
        if cast.requires_alternative && !has_alternative {
            return false;
        }
        let kicker_effect = cast.kicker.and_then(|(additional, effect)| {
            let total_cost = modifiers
                .apply_with_additional_mana(&base, additional, 1)
                .ok()?;
            (staged || can_pay(&total_cost, &available)).then_some(effect)
        });
        if !staged
            && !mana_payable
            && !has_alternative
            && !has_phyrexian
            && kicker_effect.is_none()
        {
            return false;
        }
        if let Some(amount) = cast.discard_or_life
            && !life::can_pay(defs, s, actor, u32::from(amount))
            && !s
                .state
                .objects
                .values()
                .any(|object| discard_candidate(object, actor, spell))
        {
            return false;
        }
        let Ok(source) = cast.source(defs, s, actor, spell) else {
            return false;
        };
        if has_legal_target(defs, s, &source, cast.effect) {
            return true;
        }
        if base_targets_only {
            return false;
        }
        if cast.tapped_gift_token.is_some()
            && has_legal_target(defs, s, &source, &Effect::ReturnOpponentNonlandPermanent)
        {
            return true;
        }
        kicker_effect.is_some_and(|effect| has_legal_target(defs, s, &source, effect))
    }

    pub(super) fn cast_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<CastPrompt, Error> {
        let s = &self.snapshot;
        let defs = self.definitions;
        let cast = definition(defs, s, actor, spell)?;
        let scope = if cast.adventure.is_some() {
            mana_payment::Scope::NoncreatureSpell
        } else {
            mana_payment::Scope::for_spell(defs, s, spell)
        };
        let available = scope.available(s, actor);
        let base = permissions::mana_cost(s, actor, spell, cast.cost);
        let modifiers = if let Some(name) = cast.adventure {
            spell_costs::for_alternate_characteristics(
                defs,
                s,
                actor,
                spell,
                spell_costs::AlternateCharacteristics::Adventure(name),
            )?
        } else {
            spell_costs::for_spell(defs, s, actor, spell)?
        };
        let cost = modifiers.apply(&base)?;
        let alternative_mana = cast.alternative.map_or_else(
            || Ok(ManaCost::default()),
            |cost| modifiers.apply(&cost.mana_cost()),
        )?;
        let source = cast.source(defs, s, actor, spell)?;
        let mut targets = legal_targets(defs, s, &source, cast.effect);
        let mut target_costs = Vec::new();
        if matches!(
            cast.effect,
            Effect::CounterUnlessPayWithTargetDiscount { .. }
        ) {
            for &target in &targets {
                let total =
                    targeted_modifiers(defs, s, cast.effect, target, modifiers).apply(&base)?;
                if staged || can_pay(&total, &available) {
                    target_costs.push((target, total));
                }
            }
            targets = target_costs.iter().map(|(target, _)| *target).collect();
        }
        let mana_payable = !cast.requires_alternative
            && (can_pay(&cost, &available)
                || target_costs
                    .iter()
                    .any(|(_, total)| can_pay(total, &available)));
        // Replicate uses its dedicated action, whose supported payment is mana.
        let phyrexian = (!cast.requires_alternative
            && cast.discard_or_life.is_none()
            && !matches!(
                self.definitions[&s.state.objects[&spell].card],
                Definition::ReplicateSpell { .. }
            ))
        .then(|| {
            phyrexian::prompt(
                &cost,
                (!staged).then_some(available),
                life::payable(self.definitions, s, actor),
            )
        })
        .flatten();
        let mut alternative = cast
            .alternative
            .and_then(|c| alternative_prompt(self.definitions, s, actor, spell, c))
            .filter(|_| staged || can_pay(&alternative_mana, &available));
        if let Some(
            AlternativePrompt::FlashbackSacrificeCreature { required, .. }
            | AlternativePrompt::FlashbackSacrificeLand { required, .. }
            | AlternativePrompt::Sneak { required, .. },
        ) = &mut alternative
        {
            *required = cast.requires_alternative;
        }
        if cast.requires_alternative && alternative.is_none() {
            return Err(Error::Payment);
        }
        let discard_or_life = if let Some(amount) = cast.discard_or_life {
            let discard_candidates: Vec<_> = s
                .state
                .objects
                .values()
                .filter(|object| discard_candidate(object, actor, spell))
                .map(|object| object.id)
                .collect();
            let life = life::can_pay(defs, s, actor, u32::from(amount)).then_some(amount);
            if life.is_none() && discard_candidates.is_empty() {
                return Err(Error::Payment);
            }
            Some(DiscardOrLifePrompt {
                discard_candidates,
                life,
            })
        } else {
            None
        };
        let kicker = cast.kicker.and_then(|(additional, effect)| {
            let total_cost = modifiers
                .apply_with_additional_mana(&base, additional, 1)
                .ok()?;
            if !staged && !can_pay(&total_cost, &available) {
                return None;
            }
            Some(Box::new(KickerPrompt {
                additional_cost: additional.clone(),
                total_cost,
                targets: legal_targets(defs, s, &source, effect),
            }))
        });
        if !staged
            && !mana_payable
            && alternative.is_none()
            && phyrexian.is_none()
            && kicker.is_none()
        {
            return Err(Error::Payment);
        }
        let gift = cast.tapped_gift_token.map(|token| {
            Box::new(GiftPrompt {
                recipient: actor.opponent(),
                tapped_token: token.to_owned(),
                targets: legal_targets(defs, s, &source, &Effect::ReturnOpponentNonlandPermanent),
            })
        });
        Ok(CastPrompt {
            gift,
            kicker,
            discard_or_life,
            adventure: cast.adventure.map(str::to_owned),
            phyrexian,
            alternative_mana,
            replicate: match &self.definitions[&s.state.objects[&spell].card] {
                Definition::ReplicateSpell {
                    replicate: extra, ..
                } => Some(replicate::prompt(
                    &base,
                    extra,
                    modifiers,
                    (!staged).then_some(&available),
                )),
                _ => None,
            },
            actor,
            spell,
            targets,
            target_count: TargetCount::default(),
            target_costs,
            cost: cost.clone(),
            available,
            mana_payable,
            alternative,
        })
    }
}
fn modal_definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
) -> Result<(&'a ManaCost, &'a [Effect], Option<ModeCondition>), Error> {
    let object = s.state.objects.get(&spell).ok_or(Error::IllegalObject)?;
    permissions::require_cast_origin(defs, s, actor, spell)?;
    let (cost, timing, modes, condition) = match &defs[&object.card] {
        Definition::ModalSpell {
            cost,
            timing,
            modes,
        } => (cost, timing, modes, None),
        Definition::ModalSpellWithCondition {
            cost,
            timing,
            modes,
            condition,
        } => (cost, timing, modes, Some(*condition)),
        _ => return Err(Error::IllegalObject),
    };
    if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, spell) {
        return Err(Error::Timing);
    }
    Ok((cost, modes, condition))
}

impl ModeCondition {
    fn met(self, defs: &Definitions, s: &Snapshot, actor: Player) -> bool {
        match self {
            Self::PermanentCardsInGraveyard { minimum } => {
                characteristics::graveyard_cards(&s.state, Some(actor))
                    .filter(|card| {
                        continuous::types(defs, &s.state, card.id)
                            .into_iter()
                            .any(CardType::is_permanent)
                    })
                    .take(minimum)
                    .count()
                    == minimum
            }
        }
    }
}

fn mode_targets(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    effect: &Effect,
) -> ModeTargets {
    let count = modal_target_count(effect);
    let candidates = if count.maximum == 0 {
        vec![]
    } else {
        legal_targets(defs, s, source, effect)
    };
    ModeTargets { candidates, count }
}

fn modal_target_count(effect: &Effect) -> TargetCount {
    match effect {
        Effect::DrawThenDiscard { .. }
        | Effect::SurveilThenDraw { .. }
        | Effect::LookKeepOneAndGraveyard { .. }
        | Effect::DamageEachCreatureAndPlaneswalker { .. }
        | Effect::DestroyArtifactsWithManaValueAtMost { .. }
        | Effect::EachOpponentSacrifices { .. } => TargetCount {
            minimum: 0,
            maximum: 0,
        },
        Effect::ExileNonartifactCreaturesAndDamageCaster { .. }
        | Effect::GiveControlOfPermanent => TargetCount {
            minimum: 2,
            maximum: 2,
        },
        Effect::DamageEachTarget {
            maximum_targets, ..
        } => TargetCount {
            minimum: 1,
            maximum: *maximum_targets,
        },
        _ => TargetCount::default(),
    }
}

fn mode_targets_available(effect: &Effect, candidates: &[Target]) -> bool {
    !matches!(effect, Effect::GiveControlOfPermanent)
        || (candidates
            .iter()
            .any(|target| matches!(target, Target::Player(_)))
            && candidates
                .iter()
                .any(|target| matches!(target, Target::Object(_))))
}

pub(super) fn mode_target_shape(effect: &Effect, targets: &[Target]) -> bool {
    !matches!(effect, Effect::GiveControlOfPermanent)
        || matches!(
            targets,
            [Target::Player(_), Target::Object(_)] | [Target::Object(_), Target::Player(_)]
        )
}

fn cast_modes<'a>(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    selections: impl IntoIterator<Item = (usize, &'a [Target])>,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let (cost, effects, condition) = modal_definition(defs, s, actor, spell)?;
    let mut selections: Vec<_> = selections.into_iter().collect();
    selections.sort_unstable_by_key(|(index, _)| *index);
    // Mode choices (including the threshold) are locked before staged mana abilities.
    if selections.is_empty()
        || selections.windows(2).any(|pair| pair[0].0 == pair[1].0)
        || (selections.len() > 1
            && !condition.is_some_and(|condition| condition.met(defs, s, actor)))
    {
        return Err(Error::Mode);
    }
    let source = targeting::Source::spell(defs, s, actor, spell);
    let mut modes = Vec::with_capacity(selections.len());
    for (index, targets) in selections {
        let effect = effects.get(index).ok_or(Error::Mode)?;
        let mut seen = BTreeSet::new();
        if !modal_target_count(effect).allows(targets.len())
            || !mode_target_shape(effect, targets)
            || targets.iter().any(|&target| {
                !seen.insert(target) || !spell_target(defs, s, &source, effect, target)
            })
        {
            return Err(Error::Target);
        }
        modes.push(AnnouncedMode {
            index,
            effect: effect.clone(),
            targets: targets.to_vec(),
        });
    }
    let wards = targeting::wards(
        defs,
        s,
        actor,
        modes.iter().flat_map(|mode| mode.targets.iter().copied()),
    );
    let kind = if modes.len() == 1 {
        let AnnouncedMode {
            index: mode,
            effect,
            targets,
        } = modes.pop().unwrap();
        match effect {
            Effect::ExileNonartifactCreaturesAndDamageCaster { .. }
            | Effect::GiveControlOfPermanent => SpellKind::Modes {
                modes: vec![AnnouncedMode {
                    index: mode,
                    effect,
                    targets,
                }],
            },
            Effect::DamageEachTarget { amount, .. } => SpellKind::ModalDamage {
                mode,
                targets,
                amount,
            },
            _ if targets.is_empty() => SpellKind::ModalInstructions {
                mode,
                instructions: mode_instructions(&effect, &targets).ok_or(Error::Mode)?,
            },
            _ => SpellKind::Modal {
                mode,
                target: targets[0],
                effect,
            },
        }
    } else {
        if modes
            .iter()
            .any(|mode| mode_instructions(&mode.effect, &mode.targets).is_none())
        {
            return Err(Error::Mode);
        }
        SpellKind::Modes { modes }
    };
    let cost_choice = pay_cost(
        defs,
        s,
        actor,
        spell,
        cost,
        None,
        &CastPayment::Mana(*payment),
    )?;
    let object = casting::move_to_stack(defs, s, actor, spell)?;
    targeting::stack(
        s,
        Spell {
            cost_choice,
            object,
            controller: actor,
            kind,
        },
        wards,
    )?;
    triggers::spell_cast(defs, s, actor, object)?;
    casting::finish_cast(defs, s)
}

pub(super) fn mode_instructions(effect: &Effect, targets: &[Target]) -> Option<Vec<Instruction>> {
    Some(match (effect, targets) {
        (
            Effect::GiveControlOfPermanent,
            [Target::Player(player), Target::Object(permanent)]
            | [Target::Object(permanent), Target::Player(player)],
        ) => {
            vec![Instruction::GiveControl {
                player: *player,
                permanent: *permanent,
            }]
        }
        (Effect::GiveControlOfPermanent, _) => vec![],
        (Effect::ExileNonartifactCreaturesAndDamageCaster { amount }, targets) => {
            let creatures = targets
                .iter()
                .map(|target| match target {
                    Target::Object(id) => *id,
                    Target::Player(_) => unreachable!("only creatures are legal targets"),
                })
                .collect();
            vec![
                Instruction::ExileObjects { objects: creatures },
                Instruction::DamageCaster { amount: *amount },
            ]
        }
        (Effect::ReturnNonlandPermanent, [Target::Object(target)]) => {
            vec![Instruction::ReturnPermanentToHand { target: *target }]
        }
        (Effect::TargetOpponentDiscard { count }, [Target::Player(player)]) => {
            vec![Instruction::DiscardHand {
                player: *player,
                count: *count,
            }]
        }
        (Effect::LookKeepOneAndGraveyard { count }, []) => vec![Instruction::Look {
            count: *count,
            choice: LookChoice::KeepOneAndGraveyard,
        }],
        (Effect::DrawThenDiscard { draw, discard }, []) => vec![
            Instruction::Draw { count: *draw },
            Instruction::DiscardFromOwnHand { count: *discard },
        ],
        (Effect::SurveilThenDraw { surveil, draw }, []) => vec![
            Instruction::Look {
                count: *surveil,
                choice: LookChoice::Surveil,
            },
            Instruction::Draw { count: *draw },
        ],
        (Effect::DamageEachCreatureAndPlaneswalker { amount }, []) => {
            vec![Instruction::DamageEachCreatureAndPlaneswalker { amount: *amount }]
        }
        (Effect::DestroyArtifactsWithManaValueAtMost { maximum }, []) => {
            vec![Instruction::DestroyArtifactsWithManaValueAtMost { maximum: *maximum }]
        }
        (Effect::EachOpponentSacrifices { filter }, []) => {
            vec![Instruction::EachOpponentSacrifices { filter: *filter }]
        }
        _ => return None,
    })
}
pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    target: Target,
    payment: Option<&[u16; 6]>,
    alternative: Option<&AlternativePayment>,
) -> Result<(), Error> {
    let payment = match (payment, alternative) {
        (Some(mana), None) => CastPayment::Mana(*mana),
        (None, Some(cost)) => CastPayment::Alternative(cost.clone()),
        _ => return Err(Error::Payment),
    };
    cast_paid(
        defs,
        s,
        actor,
        spell,
        target,
        &payment,
        TargetedAdditional::None,
    )
}

fn cast_paid(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    target: Target,
    payment: &CastPayment,
    additional: TargetedAdditional,
) -> Result<(), Error> {
    if matches!(additional, TargetedAdditional::None)
        && matches!(
            s.state.objects.get(&spell).map(|o| &defs[&o.card]),
            Some(Definition::ReplicateSpell { .. })
        )
    {
        let CastPayment::Mana(mana) = payment else {
            return Err(Error::Payment);
        };
        return replicate::cast(defs, s, actor, spell, target, 0, mana);
    }
    let cast = definition(defs, s, actor, spell)?;
    let alternative = match payment {
        CastPayment::Alternative(alternative)
        | CastPayment::AlternativeAndMana { alternative, .. } => Some(alternative),
        _ => None,
    };
    let flashback = matches!(
        alternative,
        Some(
            AlternativePayment::FlashbackSacrificeCreature { .. }
                | AlternativePayment::FlashbackSacrificeLand { .. }
        )
    );
    let sneak = matches!(alternative, Some(AlternativePayment::Sneak { .. }));
    if (cast.requires_alternative && !(flashback || sneak))
        || (flashback
            && !matches!(
                cast.alternative,
                Some(
                    AlternativeCost::FlashbackSacrificeCreature
                        | AlternativeCost::FlashbackSacrificeLand { .. }
                )
            ))
        || (sneak && !matches!(cast.alternative, Some(AlternativeCost::Sneak { .. })))
    {
        return Err(Error::Payment);
    }
    let (effect, kicker) = match additional {
        TargetedAdditional::Gift(recipient) => {
            let tapped_token = cast.tapped_gift_token.ok_or(Error::Choice)?;
            if recipient != actor.opponent() {
                return Err(Error::Choice);
            }
            (
                Effect::ReturnOpponentNonlandPermanentWithGift {
                    recipient,
                    tapped_token: tapped_token.to_owned(),
                },
                None,
            )
        }
        TargetedAdditional::Kicker => {
            let (cost, effect) = cast.kicker.ok_or(Error::Choice)?;
            (effect.clone(), Some(cost))
        }
        TargetedAdditional::None => (cast.effect.clone(), None),
    };
    if !spell_target(
        defs,
        s,
        &cast.source(defs, s, actor, spell)?,
        &effect,
        target,
    ) {
        return Err(Error::Target);
    }
    let wards = targeting::wards(defs, s, actor, [target]);
    let (object, cost_choice) = if flashback || sneak {
        // Announce the spell before determining its total and moving the cost object.
        let origin = s.state.objects[&spell].zone;
        let object = move_to_stack(defs, s, actor, spell)?;
        let choice = pay_cost_from(
            defs,
            s,
            actor,
            (object, origin),
            cast.cost,
            cast.alternative,
            payment,
        )?;
        if flashback {
            s.flashback_spells.insert(object);
        }
        (object, choice)
    } else if let Some(life) = cast.discard_or_life {
        let (object, choice) =
            pay_discard_or_life(defs, s, actor, spell, cast.cost, life, payment)?;
        (object, Some(choice))
    } else if let Some(name) = cast.adventure {
        cast_adventure(defs, s, actor, spell, name, cast.cost, payment)?
    } else {
        let choice = if let Some(kicker) = kicker {
            let CastPayment::Mana(mana) = payment else {
                return Err(Error::Payment);
            };
            let without_mana_cost = permissions::free(s, actor, spell);
            let base = permissions::mana_cost(s, actor, spell, cast.cost);
            let total = spell_costs::for_spell(defs, s, actor, spell)?
                .apply_with_additional_mana(&base, kicker, 1)?;
            mana_payment::Scope::for_spell(defs, s, spell).spend(defs, s, actor, &total, mana)?;
            Some(CastCostChoice::Kicked { without_mana_cost })
        } else if matches!(effect, Effect::CounterUnlessPayWithTargetDiscount { .. }) {
            let CastPayment::Mana(mana) = payment else {
                return Err(Error::Payment);
            };
            let base = permissions::mana_cost(s, actor, spell, cast.cost);
            let modifiers = spell_costs::for_spell(defs, s, actor, spell)?;
            let total = targeted_modifiers(defs, s, &effect, target, modifiers).apply(&base)?;
            mana_payment::Scope::for_spell(defs, s, spell).spend(defs, s, actor, &total, mana)?;
            None
        } else {
            pay_cost(defs, s, actor, spell, cast.cost, cast.alternative, payment)?
        };
        (move_to_stack(defs, s, actor, spell)?, choice)
    };
    targeting::stack(
        s,
        Spell {
            cost_choice,
            object,
            controller: actor,
            kind: SpellKind::Targeted { target, effect },
        },
        wards,
    )?;
    triggers::spell_cast(defs, s, actor, object)?;
    casting::finish_cast(defs, s)
}

fn targeted_modifiers(
    defs: &Definitions,
    s: &Snapshot,
    effect: &Effect,
    target: Target,
    modifiers: SpellCostModifiers,
) -> SpellCostModifiers {
    if let (
        Effect::CounterUnlessPayWithTargetDiscount {
            color, discount, ..
        },
        Target::Object(id),
    ) = (effect, target)
        && continuous::colors(defs, &s.state, id).contains(color)
    {
        return modifiers.with_generic_reduction(*discount);
    }
    modifiers
}

fn pay_discard_or_life(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    card: ObjectId,
    printed: &ManaCost,
    life: u16,
    payment: &CastPayment,
) -> Result<(ObjectId, CastCostChoice), Error> {
    let CastPayment::ManaAndAdditional {
        additional,
        payment,
    } = *payment
    else {
        return Err(Error::Payment);
    };
    let discard = match additional {
        AdditionalPayment::Discard { card: discard }
            if s.state
                .objects
                .get(&discard)
                .is_some_and(|o| discard_candidate(o, actor, card)) =>
        {
            Some(discard)
        }
        AdditionalPayment::PayLife if life::can_pay(defs, s, actor, u32::from(life)) => None,
        _ => return Err(Error::Payment),
    };
    let without_mana_cost = permissions::free(s, actor, card);
    let base = permissions::mana_cost(s, actor, card, printed);
    let any_color = permissions::can_spend_any_color(s, actor, card);
    let origin = s.state.objects[&card].zone;
    let spell = move_to_stack(defs, s, actor, card)?;
    let mut total =
        spell_costs::for_spell_from_zone(defs, s, actor, spell, origin)?.apply(&base)?;
    total.any_color |= any_color;
    let scope = mana_payment::Scope::for_spell(defs, s, spell);
    let life_paid = discard.is_none().then_some(life);
    scope
        .prepare(defs, s, actor, &total, &payment, |s| match discard {
            Some(id)
                if s.state
                    .objects
                    .get(&id)
                    .is_some_and(|o| discard_candidate(o, actor, spell)) =>
            {
                Ok(())
            }
            None if life::can_pay(defs, s, actor, u32::from(life)) => Ok(()),
            _ => Err(Error::Payment),
        })
        .map_err(|error| match error {
            Error::ManaPaymentPreview(mut prompt) => {
                prompt.life = life_paid;
                Error::ManaPaymentPreview(prompt)
            }
            error => error,
        })?;
    if let Some(id) = discard {
        zones::move_cost(defs, s, id, ZoneCost::Discard)?;
    } else {
        life::pay(defs, s, actor, u32::from(life))?;
    }
    scope.deduct(s, actor, &payment);
    Ok((
        spell,
        CastCostChoice::DiscardOrLife {
            life_paid,
            without_mana_cost,
        },
    ))
}

pub(super) fn cast_adventure(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    card: ObjectId,
    name: &str,
    printed: &ManaCost,
    payment: &CastPayment,
) -> Result<(ObjectId, Option<CastCostChoice>), Error> {
    let free = permissions::free(s, actor, card);
    let cost = permissions::mana_cost(s, actor, card, printed);
    let origin = s.state.objects[&card].zone;
    // Announce the alternative characteristics before locking the cost.
    let spell = move_to_stack(defs, s, actor, card)?;
    s.state.set_adventure_spell(spell, name);
    let choice =
        pay_cost_from(defs, s, actor, (spell, origin), &cost, None, payment).map_err(|error| {
            if let Error::ManaPaymentPreview(mut prompt) = error {
                prompt.adventure = Some(name.to_owned());
                Error::ManaPaymentPreview(prompt)
            } else {
                error
            }
        })?;
    Ok((
        spell,
        if free {
            Some(CastCostChoice::WithoutManaCost)
        } else {
            choice
        },
    ))
}

pub(super) fn pay_cost(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    spell: ObjectId,
    cost: &ManaCost,
    alternative_cost: Option<&AlternativeCost>,
    payment: &CastPayment,
) -> Result<Option<CastCostChoice>, Error> {
    let origin = s.state.objects.get(&spell).ok_or(Error::Object)?.zone;
    pay_cost_from(
        defs,
        s,
        actor,
        (spell, origin),
        cost,
        alternative_cost,
        payment,
    )
}

pub(super) fn pay_cost_from(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    (spell, origin): (ObjectId, Zone),
    cost: &ManaCost,
    alternative_cost: Option<&AlternativeCost>,
    payment: &CastPayment,
) -> Result<Option<CastCostChoice>, Error> {
    let (mana, alternative, life_symbols) = match payment {
        CastPayment::Mana(mana) => (mana, None, [0; 5]),
        CastPayment::Phyrexian {
            life_symbols,
            payment,
        } => (payment, None, *life_symbols),
        CastPayment::Alternative(alternative) => (&[0; 6], Some(alternative), [0; 5]),
        CastPayment::AlternativeAndMana {
            alternative,
            payment,
        } => (payment, Some(alternative), [0; 5]),
        CastPayment::ManaAndAdditional { .. } => return Err(Error::Payment),
    };
    // Determine the total before paying any costs; a paid cost cannot retroactively
    // remove an already locked increase (CR 601.2f-h).
    let free = permissions::free(s, actor, spell);
    let base = if free {
        if alternative.is_some() || life_symbols != [0; 5] {
            return Err(Error::Payment);
        }
        ManaCost::default()
    } else if alternative.is_some() {
        // Mana flashback itself is the alternative cost (CR 601.2b).
        if permissions::mana_flashback(defs, s, actor, spell) {
            return Err(Error::Payment);
        }
        alternative_cost.ok_or(Error::Payment)?.mana_cost()
    } else {
        cost.mana_payment_cost(life_symbols)?
    };
    let total = spell_costs::for_spell_from_zone(defs, s, actor, spell, origin)?.apply(&base)?;
    // Eligibility to choose the alternative is checked before funding. Costs
    // paid later (including mana abilities) can change which lands are controlled.
    let (fixed_life, opponent_life_gain) = match alternative {
        Some(AlternativePayment::PayLife) => {
            let Some(AlternativeCost::PayLifeIfLandType { life, land_type }) = alternative_cost
            else {
                return Err(Error::Payment);
            };
            if !controls_land_type(defs, s, actor, *land_type) {
                return Err(Error::Payment);
            }
            (u32::from(*life), None)
        }
        Some(AlternativePayment::WithoutManaCost) => {
            if alternative_cost.and_then(|cost| alternative_prompt(defs, s, actor, spell, cost))
                != Some(AlternativePrompt::WithoutManaCost)
            {
                return Err(Error::Payment);
            }
            (0, None)
        }
        Some(AlternativePayment::OpponentGainsLife) => {
            let Some(AlternativePrompt::OpponentGainsLife { life }) =
                alternative_cost.and_then(|cost| alternative_prompt(defs, s, actor, spell, cost))
            else {
                return Err(Error::Payment);
            };
            (0, Some(life))
        }
        Some(
            AlternativePayment::ExileCard { .. }
            | AlternativePayment::ReturnLand { .. }
            | AlternativePayment::SacrificeCreature { .. }
            | AlternativePayment::SacrificeLands { .. }
            | AlternativePayment::FlashbackSacrificeCreature { .. }
            | AlternativePayment::FlashbackSacrificeLand { .. }
            | AlternativePayment::Sneak { .. },
        )
        | None => (0, None),
    };
    let life_paid = fixed_life + life_symbols.into_iter().map(u32::from).sum::<u32>() * 2;
    let check = |s: &Snapshot| {
        if !life::can_pay(defs, s, actor, life_paid)
            || (opponent_life_gain.is_some() && !life::can_gain(defs, s))
        {
            return Err(Error::Payment);
        }
        match alternative {
            Some(
                payment @ (AlternativePayment::ExileCard { .. }
                | AlternativePayment::ReturnLand { .. }
                | AlternativePayment::SacrificeCreature { .. }
                | AlternativePayment::SacrificeLands { .. }
                | AlternativePayment::FlashbackSacrificeCreature { .. }
                | AlternativePayment::FlashbackSacrificeLand { .. }
                | AlternativePayment::Sneak { .. }),
            ) => alternative_move(defs, s, actor, spell, alternative_cost, payment).map(Some),
            Some(
                AlternativePayment::PayLife
                | AlternativePayment::WithoutManaCost
                | AlternativePayment::OpponentGainsLife,
            )
            | None => Ok(None),
        }
    };
    let scope = mana_payment::Scope::for_spell(defs, s, spell);
    let movement = scope.prepare(defs, s, actor, &total, mana, check)?;
    let life_paid = life_paid + movement.as_ref().map_or(0, |(_, _, life)| *life);
    life::pay(defs, s, actor, life_paid)?;
    if let Some(amount) = opponent_life_gain {
        life::gain(defs, s, actor.opponent(), u32::from(amount))?;
    }
    if let Some((objects, purpose, _)) = movement {
        zones::move_cost_batch(defs, s, &objects, purpose)?;
    }
    let cost_choice = if let Some(payment) = alternative {
        Some(CastCostChoice::Alternative {
            payment: payment.clone(),
            life_paid,
        })
    } else if free {
        Some(CastCostChoice::WithoutManaCost)
    } else {
        (life_symbols != [0; 5]).then_some(CastCostChoice::PhyrexianLife {
            symbols: life_symbols,
        })
    };
    scope.deduct(s, actor, mana);

    Ok(cost_choice)
}

fn alternative_move(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    spell: ObjectId,
    cost: Option<&AlternativeCost>,
    payment: &AlternativePayment,
) -> Result<(Vec<ObjectId>, ZoneCost, u32), Error> {
    let cost = cost.ok_or(Error::Payment)?;
    let prompt = alternative_prompt(defs, s, actor, spell, cost).ok_or(Error::Payment)?;
    match (payment, prompt) {
        (
            AlternativePayment::ExileCard { card },
            AlternativePrompt::ExileCard { life, candidates },
        ) if candidates.contains(card) => Ok((vec![*card], ZoneCost::Exile, u32::from(life))),
        (AlternativePayment::ReturnLand { land }, AlternativePrompt::ReturnLand { candidates })
            if candidates.contains(land) =>
        {
            Ok((vec![*land], ZoneCost::ReturnToHand, 0))
        }
        (AlternativePayment::Sneak { attacker }, AlternativePrompt::Sneak { candidates, .. })
            if candidates.contains(attacker) =>
        {
            Ok((vec![*attacker], ZoneCost::ReturnToHand, 0))
        }
        (
            AlternativePayment::SacrificeCreature { creature },
            AlternativePrompt::SacrificeNontokenCreature { candidates, .. },
        )
        | (
            AlternativePayment::FlashbackSacrificeCreature { creature },
            AlternativePrompt::FlashbackSacrificeCreature { candidates, .. },
        ) if candidates.contains(creature) => Ok((vec![*creature], ZoneCost::Sacrifice, 0)),
        (
            AlternativePayment::FlashbackSacrificeLand { land },
            AlternativePrompt::FlashbackSacrificeLand { candidates, .. },
        ) if candidates.contains(land) => Ok((vec![*land], ZoneCost::Sacrifice, 0)),
        (
            AlternativePayment::SacrificeLands { lands },
            AlternativePrompt::SacrificeLands {
                count, candidates, ..
            },
        ) if lands.len() == count
            && lands.iter().collect::<BTreeSet<_>>().len() == count
            && lands.iter().all(|land| candidates.contains(land)) =>
        {
            Ok((lands.clone(), ZoneCost::Sacrifice, 0))
        }
        _ => Err(Error::Payment),
    }
}

pub(super) fn announce(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    action: &Action,
) -> Result<(), Error> {
    match action {
        Action::CastPaid {
            spell,
            target,
            payment,
        } => cast_paid(
            defs,
            s,
            actor,
            *spell,
            *target,
            payment,
            TargetedAdditional::None,
        ),
        Action::CastWithGift {
            spell,
            recipient,
            target,
            payment,
        } => cast_paid(
            defs,
            s,
            actor,
            *spell,
            *target,
            payment,
            TargetedAdditional::Gift(*recipient),
        ),
        Action::CastKicked {
            spell,
            target,
            payment,
        } => cast_paid(
            defs,
            s,
            actor,
            *spell,
            *target,
            &CastPayment::Mana(*payment),
            TargetedAdditional::Kicker,
        ),
        Action::Cast {
            spell,
            target,
            payment,
        } => cast(defs, s, actor, *spell, *target, Some(payment), None),
        Action::CastReplicate {
            spell,
            target,
            times,
            payment,
        } => replicate::cast(defs, s, actor, *spell, *target, *times, payment),
        Action::CastDividedDamage {
            spell,
            assignments,
            payment,
        } => divided::cast(defs, s, actor, *spell, assignments, payment),
        Action::CastMode {
            spell,
            mode,
            target,
            payment,
        } => cast_modes(
            defs,
            s,
            actor,
            *spell,
            [(*mode, std::slice::from_ref(target))],
            payment,
        ),
        Action::CastModeWithTargets {
            spell,
            mode,
            targets,
            payment,
        } => cast_modes(
            defs,
            s,
            actor,
            *spell,
            [(*mode, targets.as_slice())],
            payment,
        ),
        Action::CastModes {
            spell,
            modes,
            payment,
        } => cast_modes(
            defs,
            s,
            actor,
            *spell,
            modes
                .iter()
                .map(|mode| (mode.index, mode.targets.as_slice())),
            payment,
        ),
        Action::CastTiered {
            spell,
            mode,
            payment,
        } => tiered::cast(defs, s, actor, *spell, *mode, payment),
        Action::CastSplit {
            spell,
            half,
            payment,
        } => split::cast(defs, s, actor, *spell, half, payment),
        Action::CastAlternative {
            spell,
            target,
            alternative,
        } => cast(defs, s, actor, *spell, *target, None, Some(alternative)),
        Action::CastSpell { spell, payment } => {
            resolution::cast(defs, s, actor, *spell, None, &CastPayment::Mana(*payment))
        }
        Action::CastSpellPaid { spell, payment }
            if s.state.objects.get(spell).is_some_and(|object| {
                matches!(
                    s.state.faces(object).definition(defs),
                    Definition::Creature { .. }
                )
            }) =>
        {
            creature_payment::cast_evoked(defs, s, actor, *spell, payment)
        }
        Action::CastSpellPaid { spell, payment } => {
            resolution::cast(defs, s, actor, *spell, None, payment)
        }
        Action::CastSpellWithX { spell, x, payment } => resolution::cast(
            defs,
            s,
            actor,
            *spell,
            Some(*x),
            &CastPayment::Mana(*payment),
        ),
        Action::CastCreature { spell, payment } => turns::cast_creature(
            defs,
            s,
            actor,
            *spell,
            creature_payment::Payment {
                mana: *payment,
                ..Default::default()
            },
        ),
        Action::CastCreatureWithDelve {
            spell,
            exile,
            payment,
        } => {
            if exile.is_empty() {
                return Err(if s.resolving.is_some() {
                    Error::Choice
                } else {
                    Error::Payment
                });
            }
            turns::cast_creature(
                defs,
                s,
                actor,
                *spell,
                creature_payment::Payment {
                    mana: *payment,
                    exile,
                    ..Default::default()
                },
            )
            .map_err(|error| match error {
                Error::Object => Error::IllegalObject,
                _ => error,
            })
        }
        Action::CastCreatureWithConvoke {
            spell,
            creatures,
            exile,
        } => turns::cast_creature(
            defs,
            s,
            actor,
            *spell,
            creature_payment::Payment {
                convoke: Some(creatures),
                exile,
                ..Default::default()
            },
        )
        .map_err(|error| match error {
            Error::Object => Error::IllegalObject,
            _ => error,
        }),
        _ => Err(Error::Choice),
    }
}

pub(super) fn finish_cast(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    s.passes = 0;
    // CR 704.4: a cast during resolution does not open an SBA window.
    if s.resolving.is_none() {
        state_based_actions(defs, s)?;
    }
    Ok(())
}

pub(super) fn move_to_stack(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
) -> Result<ObjectId, Error> {
    let flashback = permissions::mana_flashback(defs, s, actor, id);
    let object = zones::move_object(defs, s, id, Zone::Stack)?;
    s.state.objects.get_mut(&object).unwrap().controller = actor;
    // CR 400.7g and 702.34a: only the resulting spell carries the replacement.
    if flashback {
        s.flashback_spells.insert(object);
    }
    Ok(object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sneak_pays_with_a_controlled_attacker_and_follows_its_owners_destination() {
        let actor = Player::One;
        let owner = actor.opponent();
        for redirect in [false, true] {
            let mut defs = Definitions::from([
                (
                    "spell".into(),
                    Definition::TargetedSpellWithAlternative {
                        cost: ManaCost {
                            generic: 1,
                            ..Default::default()
                        },
                        timing: SpellTiming::Sorcery,
                        effect: Effect::Damage { amount: 1 },
                        alternative: AlternativeCost::Sneak {
                            mana: ManaCost::default(),
                        },
                    },
                ),
                (
                    "attacker".into(),
                    Definition::Creature {
                        additional_types: BTreeSet::new(),
                        cost: ManaCost::default(),
                        stats: Stats::Fixed {
                            power: 2,
                            toughness: 2,
                        },
                        keywords: BTreeSet::new(),
                        abilities: CreatureAbilities::default(),
                    },
                ),
            ]);
            defs.insert(
                "replacement".into(),
                Definition::Enchantment {
                    cost: ManaCost::default(),
                    static_abilities: redirect
                        .then_some(StaticAbility::ExileInsteadOfPuttingInHand {
                            from: HandMoveOrigin::Battlefield,
                            player: ReplacementPlayer::Any,
                        })
                        .into_iter()
                        .collect(),
                    enter_triggers: vec![],
                    cast_triggers: vec![],
                },
            );
            let mut g = Game::with_turns(
                &defs,
                &Setup {
                    active: actor,
                    life: [20; 2],
                    objects: [
                        ("spell", actor, Zone::Hand),
                        ("attacker", owner, Zone::Battlefield),
                        ("replacement", owner, Zone::Battlefield),
                    ]
                    .map(|(card, owner, zone)| SetupObject {
                        card: card.into(),
                        owner,
                        zone,
                    })
                    .into(),
                },
            )
            .unwrap();
            let attacker = ObjectId(2);
            assert!(control::gain(&mut g.snapshot, attacker, actor));
            let turn = g.snapshot.turn.as_mut().unwrap();
            turn.step = Step::DeclareBlockers;
            turn.combat.attackers.insert(
                attacker,
                combat::AttackState {
                    destination: Some(Target::Player(owner)),
                    defending_player: Some(owner),
                    blocked: false,
                    blockers: BTreeSet::new(),
                },
            );
            g.act(
                actor,
                &Action::CastAlternative {
                    spell: ObjectId(1),
                    target: Target::Player(owner),
                    alternative: AlternativePayment::Sneak { attacker },
                },
            )
            .unwrap();
            let fresh = g
                .snapshot
                .state
                .objects
                .values()
                .find(|o| o.card == "attacker")
                .unwrap();
            assert_ne!(fresh.id, attacker);
            assert_eq!(fresh.owner, owner);
            assert_eq!(fresh.zone, if redirect { Zone::Exile } else { Zone::Hand });
            assert!(g.observe(actor).state.own_hand.is_empty());
            assert!(
                g.snapshot
                    .turn
                    .as_ref()
                    .unwrap()
                    .combat
                    .attackers
                    .is_empty()
            );
            assert_eq!(g.observe(actor).stack.len(), 1);
        }
    }

    #[test]
    fn alternative_return_uses_controller_for_payment_and_owner_for_destination() {
        let defs = Definitions::from([
            (
                "spell".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Damage { amount: 1 },
                },
            ),
            (
                "answer".into(),
                Definition::AlternativeInstant {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0, 1, 0, 0, 0, 0],
                        generic: 1,
                        any_color: false,
                    },
                    effect: Effect::CounterUnlessPay { amount: 1 },
                    alternative: AlternativeCost::ReturnLand {
                        land_type: BasicLandType::Island,
                    },
                },
            ),
            ("land".into(), Definition::BasicLand { mana: Mana::Blue }),
        ]);
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![
                    SetupObject {
                        card: "spell".into(),
                        owner: Player::One,
                        zone: Zone::Hand,
                    },
                    SetupObject {
                        card: "answer".into(),
                        owner: Player::Two,
                        zone: Zone::Hand,
                    },
                    SetupObject {
                        card: "land".into(),
                        owner: Player::One,
                        zone: Zone::Battlefield,
                    },
                ],
            },
        )
        .unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(3))
            .unwrap()
            .controller = Player::Two;
        g.act(
            Player::One,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(Player::Two),
                payment: [0; 6],
            },
        )
        .unwrap();
        let target = g.observe(Player::One).stack[0].object;
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(
            Player::Two,
            &Action::CastAlternative {
                spell: ObjectId(2),
                target: Target::Object(target),
                alternative: AlternativePayment::ReturnLand { land: ObjectId(3) },
            },
        )
        .unwrap();
        assert!(
            g.observe(Player::One)
                .state
                .own_hand
                .iter()
                .any(|o| o.card == "land" && o.controller == Player::One)
        );
        assert!(g.observe(Player::Two).state.own_hand.is_empty());
    }
}

#[cfg(test)]
mod compound_cost_tests {
    use super::*;
    #[test]
    fn identity_failure_after_exile_rolls_back_life_card_and_stack() {
        let blue = ManaCost {
            hybrid: [0; 10],
            phyrexian: [0; 5],
            required: [0, 1, 0, 0, 0, 0],
            generic: 0,
            any_color: false,
        };
        let defs = Definitions::from([
            (
                "spell".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Damage { amount: 1 },
                },
            ),
            (
                "answer".into(),
                Definition::AlternativeInstant {
                    cost: blue.clone(),
                    effect: Effect::Counter,
                    alternative: AlternativeCost::PayLifeAndExile {
                        life: 1,
                        color: Color::Blue,
                    },
                },
            ),
            (
                "pitch".into(),
                Definition::Instant {
                    cost: blue,
                    effect: Effect::Damage { amount: 1 },
                },
            ),
        ]);
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![
                    SetupObject {
                        card: "spell".into(),
                        owner: Player::One,
                        zone: Zone::Hand,
                    },
                    SetupObject {
                        card: "answer".into(),
                        owner: Player::Two,
                        zone: Zone::Hand,
                    },
                    SetupObject {
                        card: "pitch".into(),
                        owner: Player::Two,
                        zone: Zone::Hand,
                    },
                ],
            },
        )
        .unwrap();
        g.act(
            Player::One,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(Player::Two),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        let target = g.observe(Player::One).stack[0].object;
        // Exile can allocate one identity; the following stack move cannot.
        g.snapshot.state.next_id = u64::MAX - 1;
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                Player::Two,
                &Action::CastAlternative {
                    spell: ObjectId(2),
                    target: Target::Object(target),
                    alternative: AlternativePayment::ExileCard { card: ObjectId(3) }
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(g.snapshot(), &before);
    }
}
