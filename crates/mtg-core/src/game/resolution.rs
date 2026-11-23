//! Resumable choices during spell resolution. No player has priority
//! between instructions; SBAs are checked after the entire spell finishes.
use super::*;
use crate::{PlayerCounterKind, PublicObject, RandomTape};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellTiming {
    Instant,
    Sorcery,
}
impl SpellTiming {
    pub(super) fn card_type(self) -> CardType {
        match self {
            Self::Instant => CardType::Instant,
            Self::Sorcery => CardType::Sorcery,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SacrificeFilter {
    Creature,
    NontokenCreature,
    CreatureToken,
    Planeswalker,
    GreatestManaValueCreatureOrPlaneswalker,
}

impl SacrificeFilter {
    /// Check type and token status before applying any mana value ranking.
    pub fn matches(self, types: &BTreeSet<CardType>, token: bool) -> bool {
        match self {
            Self::Creature => types.contains(&CardType::Creature),
            Self::NontokenCreature => !token && types.contains(&CardType::Creature),
            Self::CreatureToken => token && types.contains(&CardType::Creature),
            Self::Planeswalker => types.contains(&CardType::Planeswalker),
            Self::GreatestManaValueCreatureOrPlaneswalker => {
                types.contains(&CardType::Creature) || types.contains(&CardType::Planeswalker)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Instruction {
    Crew,
    /// Fixed source identity; prevention lasts through this turn's cleanup.
    PreventDamageToSourceUntilEndOfTurn,
    RegenerateSource,
    RemoveCountersFromSource {
        kind: crate::CounterKind,
        count: u16,
    },
    ReplaceDamageUntilEndOfTurn {
        target: Target,
        kind: DamageReplacementKind,
    },
    ContinuousEffect {
        selection: continuous::Selection,
        changes: Vec<layers::Change>,
        duration: continuous::Duration,
    },
    /// Give all current creatures -X/-X until cleanup.
    ReduceCreatureStatsByXUntilEndOfTurn,
    DiscardFromOwnHand {
        count: usize,
    },
    DiscardUnlessAttacked,
    DiscardHand {
        player: Player,
        count: usize,
    },
    SearchLibraryShuffleTop,
    SearchLibraryForTypesShuffleTop {
        types: BTreeSet<CardType>,
    },
    /// Check public cast history on resolution, not when this spell was cast.
    DrawIfOpponentCastColorsThisTurn {
        colors: BTreeSet<Color>,
        count: usize,
    },
    DrawForOpponentsWhoLostLifeThisTurn,
    SiegeDefeat {
        battle: ObjectId,
        back_face: String,
    },
    ExileSourceAndReturnTransformed,
    /// Privately look at the controller's top card. Optionally reveal it;
    /// an instant or sorcery turns the source's physical back face up.
    LookAtTopMayRevealAndTransformSource,
    /// Reveal without looking first, then compare to the linked stack spell.
    MayRevealTopToCounterSpell {
        spell: ObjectId,
    },
    /// Trigger for each creature that attacks the controller or their planeswalkers.
    DebuffAttacksUntilNextTurn {
        power: i16,
    },
    AddManaOfAnyColor,
    AddMana {
        mana: Mana,
        amount: u16,
    },
    AddNoncreatureSpellMana {
        mana: Mana,
        amount: u16,
    },
    DrawHalfLibraryRoundedUp,
    GetEmblem {
        ability: EmblemAbility,
    },
    /// A rules change for the resolving controller, including future spells/copies.
    SpellsCantBeCounteredUntilEndOfTurn,
    NextSpellCantBeCounteredThisTurn,
    /// Fixed current objects (CR 611.2c); later entrants are not included.
    GrantTargetingRestrictionUntilEndOfTurn {
        restriction: TargetingRestriction,
        player: bool,
        permanents: bool,
    },
    EachOpponentLosesLife {
        amount: u16,
    },
    AddControllerCounters {
        kind: crate::PlayerCounterKind,
        amount: u32,
    },
    AddPlayerCounters {
        player: Player,
        kind: crate::PlayerCounterKind,
        amount: u32,
    },
    /// The energy cost is the specified permanent's current mana value.
    SacrificeUnlessPayEnergy {
        target: ObjectId,
    },
    /// The opponent of the resolving object's controller chooses as this resolves.
    PlayerSacrifices {
        player: Player,
        filter: SacrificeFilter,
    },
    EachOpponentSacrifices {
        filter: SacrificeFilter,
    },
    Radiation,
    MayReturnSourceFromGraveyard,
    MayReturnLinkedInstantOrSorcery {
        /// Bound to the current source when the attack trigger is created.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        link: Option<ExileLink>,
    },
    MayPutGraveyardCardOnLibraryTop {
        target: ObjectId,
    },
    MayMillThenPutCardInHand {
        count: usize,
        card_type: CardType,
    },
    ChooseExiledForFreePlay {
        counter: crate::CounterKind,
    },
    DestroyNonbasicLands,
    DestroyNonlandsWithManaValueAtMost {
        maximum: u32,
    },
    DestroyPermanentsOfType {
        card_type: CardType,
    },
    DestroyArtifactsAndEnchantments {
        life_per_destroyed: u16,
    },
    DestroyArtifactsWithManaValueAtMostX,
    DestroyArtifactsWithManaValueAtMost {
        maximum: u32,
    },
    /// Bound to the source's counter total when it is sacrificed as a cost.
    DestroyNonlandsWithManaValueEqualToSourceCounters {
        counter: crate::CounterKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        last_known: Option<u16>,
    },
    /// Bound to the source's counter total when it is sacrificed as a cost.
    DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters {
        counter: crate::CounterKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        last_known: Option<u16>,
    },
    /// Mill as many as possible; an empty library does not cause a failed draw.
    Mill {
        count: usize,
    },
    MillPlayer {
        player: Player,
        count: usize,
    },
    GiveControl {
        player: Player,
        permanent: ObjectId,
    },
    SacrificeSource,
    ExileAllGraveyards,
    ReturnOwnedArtifacts {
        owner: Player,
    },
    /// Exile the original battlefield source and the current graveyard cards in one event.
    ExileSourceAndAllGraveyards,
    ExileSourceAndCreatureOrPlaneswalkerObjectsUpToCounters(crate::CounterKind),
    /// The affected player chooses one of their current creatures, if any,
    /// and exiles it together with the cards in their graveyard.
    ExileCreatureAndGraveyard {
        player: Player,
    },
    ExileGreatestManaValueCreatureOrPlaneswalker {
        player: Player,
    },
    /// In the two-seat game, the controller of the resolving object has one opponent.
    ExileOpponentsGraveyards,
    ReturnLinkedCreatures {
        link: ExileLink,
        add_subtype: String,
        base_stats: [i16; 2],
        counter: crate::CounterKind,
    },
    Amass {
        subtype: String,
        amount: u16,
        token: String,
    },
    Damage {
        target: Target,
        amount: u16,
    },
    /// Damage all current creatures in a single event, with no targets (CR 120.4).
    ExileObjects {
        objects: Vec<ObjectId>,
    },
    DamageCaster {
        amount: u16,
    },
    DividedTriggerDamage {
        assignments: Vec<DamageAllocation>,
    },
    DamageEachOpponent {
        amount: u16,
    },
    DamageEachCreature {
        amount: u16,
    },
    /// Damage all current creatures and planeswalkers in a single event.
    DamageEachCreatureAndPlaneswalker {
        amount: u16,
    },
    /// Include only creatures with the specified flying status at resolution.
    DamageEachCreatureByFlying {
        amount: u16,
        flying: bool,
    },
    SearchNameAndExile {
        player: Player,
        name: String,
    },
    EnterPermanent,
    UntapSource,
    /// The original ability keeps its source revealed while on the stack (CR 702.49b).
    Ninjutsu {
        destination: Option<Target>,
        original_ability: ObjectId,
    },
    RevealHandDiscardNonland {
        player: Player,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exclude_creatures: bool,
    },
    NameNonlandAndDiscard {
        player: Player,
    },
    LoseHalfLifeRoundedUp,
    LoseLife {
        amount: u16,
    },
    GainLife {
        amount: u16,
    },
    /// All tokens exist before any entry triggers are detected (CR 603.6a).
    CreateTokens {
        token: String,
        count: u16,
    },
    CreateTokenForPlayer {
        recipient: Player,
        token: String,
    },
    CreateTappedToken {
        recipient: Player,
        token: String,
    },
    ReturnPermanentToHand {
        target: ObjectId,
    },
    CopyReplicatedSpell {
        original: Box<Spell>,
        card: String,
        count: u32,
    },
    CopyStormSpell {
        original: Box<Spell>,
        card: String,
        count: u32,
    },
    CopyCardAndMayCast {
        target: ObjectId,
        zone: CardCopyZone,
        without_mana_cost: bool,
    },
    MayCastArtifactInstantOrSorceryFromGraveyard,
    CopyInstantOrSorcery {
        target: ObjectId,
        count: u16,
        may_choose_new_targets: bool,
    },
    CopyAbility {
        target: ObjectId,
        count: u16,
        may_choose_new_targets: bool,
    },
    /// The resolving spell's single target (or its controller) may pay to copy it.
    TargetMayPayToCopySpell {
        cost: ManaCost,
    },
    /// The resolving controller may pay mana to execute these instructions.
    MayPayMana {
        cost: ManaCost,
        if_paid: Vec<Instruction>,
    },
    /// Count on resolution, then damage both players before any SBA/priority.
    DamageEachPlayerForNonbasicLands {
        amount_per_land: u16,
    },
    SetClassLevel {
        level: u8,
    },
    BoostSourceUntilEndOfTurn {
        power: i16,
        toughness: i16,
    },
    PutCountersOnSource {
        kind: crate::CounterKind,
        amount: u16,
    },
    MayPutCountersOnSource {
        kind: crate::CounterKind,
        amount: u16,
    },
    CreateToken {
        token: String,
        may_attach_source: bool,
    },
    Conditional {
        condition: Condition,
        satisfied: Vec<Instruction>,
        otherwise: Vec<Instruction>,
    },
    LookAtLibrary {
        player: Player,
        count: usize,
    },
    LookAtRandomHandCard {
        player: Player,
    },
    /// One trigger at the first upkeep that actually begins in a later turn.
    NextTurnUpkeep {
        instructions: Vec<Instruction>,
    },
    /// Insert a turn immediately after the current turn (CR 500.7).
    ExtraTurn {
        player: Player,
    },
    SkipNextTurn {
        player: Player,
    },
    /// Change the turns of the resolving spell or ability's controller.
    ScheduleControllerTurn {
        effect: TurnEffect,
    },
    SkipNextUpkeep {
        player: Player,
    },
    /// During your upkeep, add another upkeep immediately after this one.
    ExtraUpkeep,
    CounterUnlessPay {
        target: ObjectId,
        amount: u16,
    },
    /// Generated by a ward trigger. The stack object may be a spell or ability.
    Ward {
        target: ObjectId,
        payer: Player,
        amount: u16,
    },
    WardWithCost {
        target: ObjectId,
        payer: Player,
        cost: WardCost,
    },
    SearchLand {
        types: BTreeSet<BasicLandType>,
    },
    SearchBasicLand,
    DestroyPermanent {
        target: ObjectId,
    },
    MaySearchBasicLand {
        player: Player,
        tapped: bool,
    },
    MaySearchLand {
        player: Player,
        types: BTreeSet<BasicLandType>,
    },
    Shuffle,
    Draw {
        count: usize,
    },
    HandToTop {
        count: usize,
    },
    Look {
        count: usize,
        choice: LookChoice,
    },
    MayShuffle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LookChoice {
    OrderTop,
    Keep {
        count: usize,
    },
    KeepOneAndGraveyard,
    /// Optionally reveal one qualifying card and bottom the others at random.
    RevealAndKeepOne {
        /// When nonempty, a qualifying card must have at least one of these types.
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        required_any_type: BTreeSet<CardType>,
        excluded_types: BTreeSet<CardType>,
    },
    Surveil,
    SurveilAndRecover {
        excluded_types: BTreeSet<CardType>,
    },
    Scry,
}
impl Instruction {
    pub fn source_counter_sweep(&self) -> Option<(crate::CounterKind, CounterSweepFilter)> {
        match self {
            Self::DestroyNonlandsWithManaValueEqualToSourceCounters { counter, .. } => {
                Some((*counter, CounterSweepFilter::Nonland))
            }
            Self::DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters {
                counter,
                ..
            } => Some((*counter, CounterSweepFilter::ArtifactOrCreature)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionChoice {
    ChooseManaColor {
        color: Color,
    },
    RevealAndKeep {
        card: Option<ObjectId>,
    },
    KeepOneAndGraveyard {
        card: ObjectId,
        /// Remaining cards in the order they are put into the graveyard.
        graveyard: Vec<ObjectId>,
    },
    DiscardCards {
        cards: Vec<ObjectId>,
    },
    SearchLibrary {
        card: Option<ObjectId>,
    },
    Devour {
        creatures: Vec<ObjectId>,
    },
    SacrificePermanent {
        permanent: ObjectId,
    },
    ExileCreature {
        creature: ObjectId,
    },
    ExilePermanent {
        permanent: ObjectId,
    },
    ReturnSourceToHand {
        return_card: bool,
    },
    ReturnLinkedCardToHand {
        card: Option<ObjectId>,
    },
    PutGraveyardCardOnLibraryTop {
        put_card: bool,
    },
    PutCountersOnSource {
        put: bool,
    },
    MayMill {
        mill: bool,
    },
    PutMilledCardInHand {
        card: Option<ObjectId>,
    },
    ExilePlayPermission {
        card: ObjectId,
    },
    Amass {
        army: ObjectId,
    },
    /// Any subset, including zero and excluding the original target if desired.
    ExileNamed {
        cards: Vec<ObjectId>,
    },
    NameCard {
        name: String,
    },
    /// None acknowledges a revealed hand only when no nonland can be chosen.
    Discard {
        card: Option<ObjectId>,
    },
    /// An ordinary spell announcement for the offered copy, or decline.
    CastCardCopy {
        cast: Option<Box<Action>>,
    },
    CastFromGraveyard {
        cast: Option<Box<Action>>,
    },
    /// None retains the original target even if it is no longer legal.
    CopyTarget {
        target: Option<Target>,
    },
    DeclineCopy,
    /// One entry per original allocation, in order. None keeps that target.
    CopyDividedTargets {
        targets: Vec<Option<ObjectId>>,
    },
    CopyModalTargets {
        targets: Vec<Option<Target>>,
    },
    CopyGraveyardTargets {
        cards: Vec<Option<ObjectId>>,
    },
    Attach {
        attach: bool,
    },
    AttachCreatedToken {
        creature: Option<ObjectId>,
    },
    AcknowledgeLook,
    RevealTop {
        reveal: bool,
    },
    Surveil {
        graveyard: Vec<ObjectId>,
        /// Remaining cards in top-first order.
        top: Vec<ObjectId>,
    },
    Scry {
        /// New top cards in draw order.
        top: Vec<ObjectId>,
        /// New bottom cards in draw order.
        bottom: Vec<ObjectId>,
    },
    PayMana {
        payment: Option<[u16; 6]>,
    },
    PayLife {
        pay: bool,
    },
    PayEnergy {
        pay: bool,
    },
    TapMana {
        source: ObjectId,
        mana: Mana,
    },
    MaySearchLand {
        search: bool,
    },
    SearchLand {
        card: Option<ObjectId>,
    },
    Order {
        cards: Vec<ObjectId>,
    },
    Keep {
        hand: Vec<ObjectId>,
        bottom: Vec<ObjectId>,
    },
    Shuffle {
        shuffle: bool,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionPrompt {
    ChooseManaColor {
        actor: Player,
    },
    DiscardHand {
        actor: Player,
        cards: Vec<PublicObject>,
        count: usize,
    },
    SearchLibrary {
        actor: Player,
        cards: Vec<PublicObject>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        seen: Vec<PublicObject>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        may_decline: bool,
    },
    Devour(DevourPrompt),
    SacrificePermanent {
        actor: Player,
        filter: SacrificeFilter,
        candidates: Vec<ObjectId>,
    },
    ExileCreature {
        actor: Player,
        candidates: Vec<ObjectId>,
    },
    ExileGreatestManaValuePermanent {
        actor: Player,
        candidates: Vec<ObjectId>,
    },
    ReturnSourceToHand {
        actor: Player,
        source: ObjectId,
    },
    ReturnLinkedCardToHand {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    MayPutGraveyardCardOnLibraryTop {
        actor: Player,
        target: ObjectId,
    },
    MayPutCountersOnSource {
        actor: Player,
        source: ObjectId,
        kind: crate::CounterKind,
        amount: u16,
    },
    MayMill {
        actor: Player,
        count: usize,
    },
    PutMilledCardInHand {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    ExilePlayPermission {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    Amass {
        actor: Player,
        subtype: String,
        amount: u16,
        armies: Vec<ObjectId>,
    },
    SearchNameAndExile {
        actor: Player,
        player: Player,
        name: String,
        #[serde(default, skip_serializing_if = "NamedSearchScope::is_all")]
        scope: NamedSearchScope,
        /// All searched cards, including nonmatching cards; current chooser only.
        cards: Vec<PublicObject>,
        candidates: Vec<ObjectId>,
    },
    /// The immutable Definitions naming catalogue validates the free-text name;
    /// it is not limited to implemented cards or copied into every checkpoint.
    NameCard {
        actor: Player,
        source: ObjectId,
    },
    NameNonlandCard {
        actor: Player,
        source: ObjectId,
    },
    RevealHandDiscardNonland {
        actor: Player,
        player: Player,
        cards: Vec<PublicObject>,
        candidates: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exclude_creatures: bool,
    },
    CopyTarget {
        actor: Player,
        original: Box<Spell>,
        remaining: u32,
        targets: Vec<Target>,
        /// The actor may decline to create the copy.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    CastCardCopy(Box<CardCopyCastPrompt>),
    CastFromGraveyard {
        actor: Player,
        spells: Vec<GraveyardCastOption>,
    },
    CopyDividedTargets {
        actor: Player,
        original: Box<Spell>,
        remaining: u32,
        candidates: Vec<ObjectId>,
    },
    CopyModalTargets {
        actor: Player,
        original: Box<Spell>,
        remaining: u32,
        candidates: Vec<Target>,
    },
    CopyModeTargets {
        actor: Player,
        original: Box<Spell>,
        remaining: u32,
        targets: Vec<ModeCopyTarget>,
    },
    CopyGraveyardTargets {
        actor: Player,
        original: Box<Spell>,
        remaining: u32,
        targets: SameGraveyardTargets,
    },
    Attach {
        actor: Player,
        equipment: ObjectId,
        creature: ObjectId,
    },
    AttachCreatedToken {
        actor: Player,
        equipment: ObjectId,
        creatures: Vec<ObjectId>,
    },
    LookAtLibrary {
        actor: Player,
        player: Player,
        cards: Vec<PublicObject>,
    },
    LookAtRandomHandCard {
        actor: Player,
        player: Player,
        card: PublicObject,
    },
    RevealTop {
        actor: Player,
        card: PublicObject,
        would_transform: bool,
    },
    MayRevealTopToCounterSpell {
        actor: Player,
        spell: ObjectId,
    },
    Surveil {
        actor: Player,
        cards: Vec<PublicObject>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        recoverable: Vec<ObjectId>,
    },
    KeepOneAndGraveyard {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    Scry {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    PayMana {
        actor: Player,
        target: ObjectId,
        cost: ManaCost,
        available: [u16; 6],
        mana_sources: Vec<ManaPrompt>,
        /// Whether payment opens the optional spell-copy choice.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        may_copy_spell: bool,
        /// Whether payment executes an optional effect of the resolving object.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        may_pay_for_effect: bool,
    },
    PayLife {
        actor: Player,
        target: ObjectId,
        amount: u16,
        can_pay: bool,
    },
    PayEnergy {
        actor: Player,
        target: ObjectId,
        amount: u32,
        available: u32,
    },
    MaySearchLand {
        actor: Player,
    },
    SearchLand {
        actor: Player,
        cards: Vec<PublicObject>,
        /// Present after accepting an optional search, including a transferred search.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        searcher: Option<Player>,
        /// The library window seen by the chooser, including noncandidates.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        seen: Vec<PublicObject>,
    },
    HandToTop {
        actor: Player,
        candidates: Vec<ObjectId>,
        count: usize,
    },
    OrderTop {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    Keep {
        actor: Player,
        cards: Vec<PublicObject>,
        count: usize,
    },
    RevealAndKeep {
        actor: Player,
        cards: Vec<PublicObject>,
        candidates: Vec<ObjectId>,
    },
    Shuffle {
        actor: Player,
    },
}
impl ResolutionPrompt {
    pub fn actor(&self) -> Player {
        match self {
            Self::DiscardHand { actor, .. }
            | Self::SearchLibrary { actor, .. }
            | Self::ChooseManaColor { actor } => *actor,
            Self::Devour(prompt) => prompt.actor,
            Self::CastCardCopy(prompt) => prompt.actor,
            Self::CastFromGraveyard { actor, .. } => *actor,
            Self::ReturnSourceToHand { actor, .. }
            | Self::ReturnLinkedCardToHand { actor, .. }
            | Self::MayPutGraveyardCardOnLibraryTop { actor, .. }
            | Self::MayPutCountersOnSource { actor, .. }
            | Self::MayMill { actor, .. }
            | Self::PutMilledCardInHand { actor, .. } => *actor,
            Self::ExilePlayPermission { actor, .. } => *actor,
            Self::Amass { actor, .. } | Self::SearchNameAndExile { actor, .. } => *actor,
            Self::NameCard { actor, .. } | Self::NameNonlandCard { actor, .. } => *actor,
            Self::RevealHandDiscardNonland { actor, .. } => *actor,
            Self::CopyTarget { actor, .. }
            | Self::CopyDividedTargets { actor, .. }
            | Self::CopyModalTargets { actor, .. }
            | Self::CopyModeTargets { actor, .. }
            | Self::CopyGraveyardTargets { actor, .. }
            | Self::Attach { actor, .. }
            | Self::AttachCreatedToken { actor, .. } => *actor,
            Self::LookAtLibrary { actor, .. }
            | Self::LookAtRandomHandCard { actor, .. }
            | Self::RevealTop { actor, .. }
            | Self::MayRevealTopToCounterSpell { actor, .. }
            | Self::Surveil { actor, .. }
            | Self::KeepOneAndGraveyard { actor, .. }
            | Self::Scry { actor, .. }
            | Self::PayMana { actor, .. }
            | Self::PayLife { actor, .. }
            | Self::PayEnergy { actor, .. }
            | Self::SacrificePermanent { actor, .. }
            | Self::ExileCreature { actor, .. }
            | Self::ExileGreatestManaValuePermanent { actor, .. }
            | Self::MaySearchLand { actor }
            | Self::SearchLand { actor, .. }
            | Self::HandToTop { actor, .. }
            | Self::OrderTop { actor, .. }
            | Self::Keep { actor, .. }
            | Self::RevealAndKeep { actor, .. }
            | Self::Shuffle { actor } => *actor,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionView {
    pub object: ObjectId,
    pub controller: Player,
    pub decision_actor: Player,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Pending {
    ChooseManaColor,
    DiscardHand {
        player: Player,
        count: usize,
    },
    SearchLibrary,
    SearchLibraryForTypes {
        types: BTreeSet<CardType>,
    },
    SiegeCast {
        card: ObjectId,
        back_face: String,
    },
    ReturnSourceToHand {
        source: ObjectId,
    },
    ReturnLinkedInstantOrSorcery {
        link: ExileLink,
    },
    MayPutGraveyardCardOnLibraryTop {
        target: ObjectId,
    },
    MayPutCountersOnSource {
        source: ObjectId,
        kind: crate::CounterKind,
        amount: u16,
    },
    MayMillThenPutCardInHand {
        count: usize,
        card_type: CardType,
    },
    PutMilledCardInHand {
        cards: Vec<ObjectId>,
    },
    ExilePlayPermission {
        counter: crate::CounterKind,
    },
    Amass {
        subtype: String,
        amount: u16,
        armies: Vec<ObjectId>,
    },
    SearchNameAndExile {
        player: Player,
        name: String,
        #[serde(default, skip_serializing_if = "NamedSearchScope::is_all")]
        scope: NamedSearchScope,
    },
    NameCard {
        source: ObjectId,
    },
    NameNonlandAndDiscard {
        player: Player,
    },
    RevealHandDiscardNonland {
        player: Player,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exclude_creatures: bool,
    },
    CastCardCopy {
        original: ObjectId,
        copy: ObjectId,
        without_mana_cost: bool,
    },
    CastFromGraveyard,
    CopyTarget {
        original: Box<Spell>,
        card: String,
        remaining: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        optional_chooser: Option<Player>,
    },
    Attach {
        equipment: ObjectId,
        creature: ObjectId,
    },
    AttachCreatedToken {
        equipment: ObjectId,
        creatures: Vec<ObjectId>,
    },
    LookAtLibrary {
        player: Player,
        cards: Vec<ObjectId>,
    },
    LookAtRandomHandCard {
        player: Player,
        card: ObjectId,
    },
    RevealTop {
        card: ObjectId,
    },
    MayRevealTopToCounterSpell {
        spell: ObjectId,
    },
    PayMana {
        actor: Player,
        target: ObjectId,
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        may_copy_spell: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        if_paid: Option<Vec<Instruction>>,
    },
    PayLife {
        actor: Player,
        target: ObjectId,
        amount: u16,
    },
    PayEnergy {
        target: ObjectId,
        amount: u32,
    },
    SacrificePermanent {
        actor: Player,
        filter: SacrificeFilter,
    },
    ExileCreature {
        actor: Player,
    },
    ExileGreatestManaValuePermanent {
        actor: Player,
    },
    MaySearchLand {
        player: Player,
        types: BTreeSet<BasicLandType>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        basic_only: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    SearchLand {
        types: BTreeSet<BasicLandType>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        basic_only: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
        // An explicit searcher also means this search owns its subsequent
        // shuffle. Older fetch abilities carry a separate Shuffle instruction.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        searcher: Option<Player>,
    },
    HandToTop {
        count: usize,
    },
    Look {
        cards: Vec<ObjectId>,
        choice: LookChoice,
    },
    Shuffle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Resolution {
    pub(super) spell: Spell,
    instructions: VecDeque<Instruction>,
    pending: Option<Pending>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    search_chooser: Option<Player>,
}
impl Resolution {
    fn prepend(&mut self, instructions: Vec<Instruction>) {
        for instruction in instructions.into_iter().rev() {
            self.instructions.push_front(instruction);
        }
    }

    pub(super) fn actor(&self) -> Player {
        match &self.pending {
            Some(Pending::DiscardHand { player, .. }) => *player,
            Some(
                Pending::PayMana { actor, .. }
                | Pending::PayLife { actor, .. }
                | Pending::SacrificePermanent { actor, .. }
                | Pending::ExileCreature { actor }
                | Pending::ExileGreatestManaValuePermanent { actor },
            ) => *actor,
            Some(Pending::CopyTarget {
                optional_chooser: Some(actor),
                ..
            }) => *actor,
            Some(Pending::MaySearchLand { player, .. }) => *player,
            Some(Pending::SearchLand { searcher, .. }) => self
                .search_chooser
                .or(*searcher)
                .unwrap_or(self.spell.controller),
            Some(
                Pending::SearchLibrary
                | Pending::SearchLibraryForTypes { .. }
                | Pending::SearchNameAndExile { .. },
            ) => self.search_chooser.unwrap_or(self.spell.controller),
            _ => self.spell.controller,
        }
    }
    pub fn view(&self) -> ResolutionView {
        ResolutionView {
            object: self.spell.object,
            controller: self.spell.controller,
            decision_actor: self.actor(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeCopyTarget {
    pub original: Target,
    pub candidates: Vec<Target>,
}

pub(super) fn legal_mode_instructions(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    modes: &[AnnouncedMode],
) -> Result<Option<Vec<Instruction>>, Error> {
    let mut targeted = false;
    let mut legal_target = false;
    let mut instructions = Vec::new();
    // Check all selected modes against the same state before performing any effect.
    for mode in modes {
        targeted |= !mode.targets.is_empty();
        let targets: Vec<_> = mode
            .targets
            .iter()
            .copied()
            .filter(|&target| spell_target(defs, s, source, &mode.effect, target))
            .collect();
        legal_target |= !targets.is_empty();
        if mode.targets.is_empty() || !targets.is_empty() {
            instructions
                .extend(casting::mode_instructions(&mode.effect, &targets).ok_or(Error::Mode)?);
        }
    }
    Ok((!targeted || legal_target).then_some(instructions))
}

pub(super) fn copy_cast_permission(s: &Snapshot, actor: Player, copy: ObjectId) -> Option<bool> {
    let r = s.resolving.as_ref()?;
    match r.pending.as_ref()? {
        Pending::CastCardCopy {
            copy: offered,
            without_mana_cost,
            ..
        } if r.actor() == actor && *offered == copy => Some(*without_mana_cost),
        _ => None,
    }
}

pub(super) fn permits_graveyard_cast(s: &Snapshot, actor: Player) -> bool {
    s.resolving.as_ref().is_some_and(|r| {
        r.actor() == actor && matches!(r.pending, Some(Pending::CastFromGraveyard))
    })
}

fn ward_payment(s: &Snapshot, target: ObjectId, actor: Player, cost: WardCost) -> Option<Pending> {
    s.stack
        .iter()
        .any(|item| item.object == target)
        .then(|| match cost {
            WardCost::Mana { required, generic } => Pending::PayMana {
                actor,
                target,
                cost: ManaCost {
                    required,
                    generic,
                    ..Default::default()
                },
                may_copy_spell: false,
                if_paid: None,
            },
            WardCost::Life(amount) => Pending::PayLife {
                actor,
                target,
                amount,
            },
        })
}
impl<'a> Game<'a> {
    pub fn with_turns_and_random(
        defs: &'a Definitions,
        setup: &Setup,
        outcomes: &[u64],
    ) -> Result<Self, Error> {
        let mut game = Self::with_turns(defs, setup)?;
        game.snapshot.game_random = Some(RandomTape::new(outcomes.to_vec()));
        Ok(game)
    }
    pub fn spell_cast_prompt(&self, actor: Player, spell: ObjectId) -> Result<CostPrompt, Error> {
        self.spell_cast_prompt_for_payment(actor, spell, false)
    }

    /// Describe the announcement before funding, even if the current pool is short.
    pub fn spell_cast_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<CostPrompt, Error> {
        self.require_priority(actor)?;
        self.spell_cast_prompt_for_payment_in_window(actor, spell, staged)
    }

    pub(super) fn spell_cast_prompt_for_payment_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<CostPrompt, Error> {
        let defs = self.definitions;
        let s = &self.snapshot;
        let (def, adventure) = spell_definition(defs, s, actor, spell)?;
        let printed = def.mana_cost().expect("castable spell has a cost");
        let scope = if adventure.is_some() {
            mana_payment::Scope::NoncreatureSpell
        } else {
            mana_payment::Scope::for_spell(defs, s, spell)
        };
        let available = scope.available(s, actor);
        let (cost, x) = if def.has_variable_mana_cost() {
            let (cost, x) = spell_costs::for_variable_spell(defs, s, actor, spell, printed)?;
            (cost, Some(x))
        } else if let Some(name) = adventure {
            let cost = spell_costs::for_alternate_characteristics(
                defs,
                s,
                actor,
                spell,
                spell_costs::AlternateCharacteristics::Adventure(name),
            )?
            .apply(&permissions::mana_cost(s, actor, spell, printed))?;
            (cost, None)
        } else {
            let cost = permissions::spell_cost(defs, s, actor, spell, printed)?;
            let x = matches!(def, Definition::SpellWithLifeCostX { .. })
                .then(|| XCost::life(life::payable(defs, s, actor)));
            (cost, x)
        };
        let alternative = if let Definition::AlternativeSpell { alternative, .. } = def
            && !permissions::free(s, actor, spell)
            && let Some(choice) = casting::alternative_prompt(defs, s, actor, spell, alternative)
        {
            let cost = permissions::spell_cost(defs, s, actor, spell, &alternative.mana_cost())?;
            (staged || can_pay(&cost, &available)).then_some(AlternativeCastOption { choice, cost })
        } else {
            None
        };
        if !staged && !can_pay(&cost, &available) && alternative.is_none() {
            return Err(Error::Payment);
        }
        Ok(CostPrompt {
            actor,
            spell,
            cost,
            available,
            adventure: adventure.map(str::to_owned),
            x,
            convoke: None,
            delve: None,
            escape: None,
            alternative,
        })
    }
    pub fn resolution_prompt(&self, actor: Player) -> Result<Option<ResolutionPrompt>, Error> {
        self.resolution_prompt_for_payment(actor, true)
    }

    /// With staged funding, include announcements whose costs can be paid
    /// by activating mana abilities during the cast.
    pub fn resolution_prompt_for_payment(
        &self,
        actor: Player,
        staged: bool,
    ) -> Result<Option<ResolutionPrompt>, Error> {
        if self.snapshot.replacement.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        if let Some(p) = &self.snapshot.devour {
            if actor != p.prompt.actor {
                return Err(Error::Priority);
            }
            return Ok(Some(ResolutionPrompt::Devour(p.prompt.clone())));
        }
        let Some(r) = &self.snapshot.resolving else {
            return Ok(None);
        };
        if r.actor() != actor {
            return Err(Error::Priority);
        }
        let public = |id: &ObjectId| PublicObject::from(&self.snapshot.state.objects[id]);
        Ok(Some(match r.pending.as_ref().ok_or(Error::Choice)? {
            Pending::ChooseManaColor => ResolutionPrompt::ChooseManaColor { actor },
            Pending::SiegeCast { .. } => return Ok(None),
            Pending::CastCardCopy {
                original,
                copy,
                without_mana_cost,
            } => ResolutionPrompt::CastCardCopy(Box::new(card_copy::prompt(
                self,
                actor,
                *original,
                *copy,
                *without_mana_cost,
            ))),
            Pending::CastFromGraveyard => ResolutionPrompt::CastFromGraveyard {
                actor,
                spells: graveyard_cast::options(self, actor, staged),
            },
            Pending::ReturnSourceToHand { source } => ResolutionPrompt::ReturnSourceToHand {
                actor,
                source: *source,
            },
            Pending::ReturnLinkedInstantOrSorcery { link } => {
                ResolutionPrompt::ReturnLinkedCardToHand {
                    actor,
                    cards: linked_instants_or_sorceries(
                        self.definitions,
                        &self.snapshot.state,
                        *link,
                    )
                    .map(|id| public(&id))
                    .collect(),
                }
            }
            Pending::MayPutGraveyardCardOnLibraryTop { target } => {
                ResolutionPrompt::MayPutGraveyardCardOnLibraryTop {
                    actor,
                    target: *target,
                }
            }
            Pending::MayPutCountersOnSource {
                source,
                kind,
                amount,
            } => ResolutionPrompt::MayPutCountersOnSource {
                actor,
                source: *source,
                kind: *kind,
                amount: *amount,
            },
            Pending::MayMillThenPutCardInHand { count, .. } => ResolutionPrompt::MayMill {
                actor,
                count: *count,
            },
            Pending::PutMilledCardInHand { cards } => ResolutionPrompt::PutMilledCardInHand {
                actor,
                cards: cards.iter().map(public).collect(),
            },
            Pending::ExilePlayPermission { counter } => ResolutionPrompt::ExilePlayPermission {
                actor,
                cards: permissions::candidates(&self.snapshot, actor, *counter)
                    .iter()
                    .map(public)
                    .collect(),
            },
            Pending::Amass {
                subtype,
                amount,
                armies,
            } => ResolutionPrompt::Amass {
                actor,
                subtype: subtype.clone(),
                amount: *amount,
                armies: armies.clone(),
            },
            Pending::SearchNameAndExile {
                player,
                name,
                scope,
            } => {
                let limit = library_search::limit_for_library(
                    self.definitions,
                    &self.snapshot,
                    r.spell.controller,
                    *player,
                );
                let cards = named_search::cards(&self.snapshot, *player, limit, *scope);
                ResolutionPrompt::SearchNameAndExile {
                    actor,
                    player: *player,
                    name: name.clone(),
                    scope: *scope,
                    candidates: named_search::matching(
                        self.definitions,
                        &self.snapshot,
                        name,
                        &cards,
                    )
                    .collect(),
                    cards: cards.iter().map(public).collect(),
                }
            }
            Pending::NameCard { source } => ResolutionPrompt::NameCard {
                actor,
                source: *source,
            },
            Pending::NameNonlandAndDiscard { .. } => ResolutionPrompt::NameNonlandCard {
                actor,
                source: r.spell.object,
            },
            Pending::DiscardHand { count, .. } => ResolutionPrompt::DiscardHand {
                actor,
                count: *count,
                cards: hand(&self.snapshot, actor).iter().map(public).collect(),
            },
            pending @ (Pending::SearchLibrary | Pending::SearchLibraryForTypes { .. }) => {
                let searcher = r.spell.controller;
                let types = top_search_types(pending);
                let limit = library_search::limit(self.definitions, &self.snapshot, searcher);
                let window = self.snapshot.turn.as_ref().ok_or(Error::Timing)?.libraries
                    [searcher.index()]
                .iter()
                .copied()
                .take(limit);
                let cards = window
                    .clone()
                    .filter(|&id| {
                        matches_top_search(self.definitions, &self.snapshot.state, id, types)
                    })
                    .map(|id| public(&id))
                    .collect();
                ResolutionPrompt::SearchLibrary {
                    actor,
                    cards,
                    seen: if types.is_some() {
                        window.map(|id| public(&id)).collect()
                    } else {
                        vec![]
                    },
                    may_decline: types.is_some(),
                }
            }
            Pending::RevealHandDiscardNonland {
                player,
                exclude_creatures,
            } => ResolutionPrompt::RevealHandDiscardNonland {
                actor,
                player: *player,
                cards: revealed_hand(self.definitions, &self.snapshot, actor)
                    .into_iter()
                    .filter(|card| card.owner == *player)
                    .collect(),
                candidates: discard_candidates(
                    self.definitions,
                    &self.snapshot,
                    *player,
                    *exclude_creatures,
                ),
                exclude_creatures: *exclude_creatures,
            },
            Pending::Attach {
                equipment,
                creature,
            } => ResolutionPrompt::Attach {
                actor,
                equipment: *equipment,
                creature: *creature,
            },
            Pending::AttachCreatedToken {
                equipment,
                creatures,
            } => ResolutionPrompt::AttachCreatedToken {
                actor,
                equipment: *equipment,
                creatures: creatures.clone(),
            },
            Pending::LookAtLibrary { player, cards } => ResolutionPrompt::LookAtLibrary {
                actor,
                player: *player,
                cards: cards.iter().map(public).collect(),
            },
            Pending::LookAtRandomHandCard { player, card } => {
                ResolutionPrompt::LookAtRandomHandCard {
                    actor,
                    player: *player,
                    card: public(card),
                }
            }
            Pending::RevealTop { card } => ResolutionPrompt::RevealTop {
                actor,
                card: public(card),
                would_transform: reveal_transform(
                    self.definitions,
                    &self.snapshot,
                    &r.spell,
                    *card,
                )
                .is_some(),
            },
            Pending::MayRevealTopToCounterSpell { spell } => {
                ResolutionPrompt::MayRevealTopToCounterSpell {
                    actor,
                    spell: *spell,
                }
            }
            Pending::PayMana {
                target,
                cost,
                may_copy_spell,
                if_paid,
                ..
            } => ResolutionPrompt::PayMana {
                actor,
                target: *target,
                cost: cost.clone(),
                available: self.snapshot.mana[actor.index()],
                mana_sources: mana_payment::sources(self.definitions, &self.snapshot, actor),
                may_copy_spell: *may_copy_spell,
                may_pay_for_effect: if_paid.is_some(),
            },
            Pending::PayLife { target, amount, .. } => ResolutionPrompt::PayLife {
                actor,
                target: *target,
                amount: *amount,
                can_pay: life::can_pay(self.definitions, &self.snapshot, actor, u32::from(*amount)),
            },
            Pending::PayEnergy { target, amount } => ResolutionPrompt::PayEnergy {
                actor,
                target: *target,
                amount: *amount,
                available: self
                    .snapshot
                    .state
                    .player_counter(actor, PlayerCounterKind::Energy),
            },
            Pending::SacrificePermanent { filter, .. } => ResolutionPrompt::SacrificePermanent {
                actor,
                filter: *filter,
                candidates: permanent_choice_candidates(
                    self.definitions,
                    &self.snapshot,
                    actor,
                    *filter,
                )
                .collect(),
            },
            Pending::ExileCreature { .. } => ResolutionPrompt::ExileCreature {
                actor,
                candidates: controlled_creatures(self.definitions, &self.snapshot, actor).collect(),
            },
            Pending::ExileGreatestManaValuePermanent { .. } => {
                ResolutionPrompt::ExileGreatestManaValuePermanent {
                    actor,
                    candidates: greatest_creature_or_planeswalker_candidates(
                        self.definitions,
                        &self.snapshot,
                        actor,
                    )
                    .collect(),
                }
            }
            Pending::MaySearchLand { .. } => ResolutionPrompt::MaySearchLand { actor },
            Pending::SearchLand {
                types,
                basic_only,
                searcher,
                ..
            } => {
                let player = searcher.unwrap_or(r.spell.controller);
                let window = self.snapshot.turn.as_ref().ok_or(Error::Timing)?.libraries
                    [player.index()]
                .iter()
                .take(library_search::limit(
                    self.definitions,
                    &self.snapshot,
                    player,
                ));
                ResolutionPrompt::SearchLand {
                    actor,
                    cards: window
                        .clone()
                        .filter(|id| {
                            lands::matches_search(
                                self.definitions,
                                &self.snapshot.state,
                                **id,
                                types,
                                *basic_only,
                            )
                        })
                        .map(public)
                        .collect(),
                    searcher: *searcher,
                    seen: if searcher.is_some()
                        || library_search::exile_beneficiary(
                            self.definitions,
                            &self.snapshot,
                            player,
                        )
                        .is_some()
                    {
                        window.map(public).collect()
                    } else {
                        vec![]
                    },
                }
            }
            Pending::HandToTop { count } => ResolutionPrompt::HandToTop {
                actor,
                candidates: hand(&self.snapshot, actor),
                count: *count,
            },
            Pending::Look {
                cards,
                choice: LookChoice::OrderTop,
            } => ResolutionPrompt::OrderTop {
                actor,
                cards: cards.iter().map(public).collect(),
            },
            Pending::Look {
                cards,
                choice: LookChoice::Keep { count },
            } => ResolutionPrompt::Keep {
                actor,
                cards: cards.iter().map(public).collect(),
                count: (*count).min(cards.len()),
            },
            Pending::Look {
                cards,
                choice: LookChoice::KeepOneAndGraveyard,
            } => ResolutionPrompt::KeepOneAndGraveyard {
                actor,
                cards: cards.iter().map(public).collect(),
            },
            Pending::Look {
                cards,
                choice:
                    LookChoice::RevealAndKeepOne {
                        required_any_type,
                        excluded_types,
                    },
            } => ResolutionPrompt::RevealAndKeep {
                actor,
                cards: cards.iter().map(public).collect(),
                candidates: cards
                    .iter()
                    .copied()
                    .filter(|id| {
                        can_reveal_and_keep(
                            self.definitions,
                            &self.snapshot,
                            *id,
                            required_any_type,
                            excluded_types,
                        )
                    })
                    .collect(),
            },
            Pending::Look {
                cards,
                choice: choice @ (LookChoice::Surveil | LookChoice::SurveilAndRecover { .. }),
            } => ResolutionPrompt::Surveil {
                actor,
                cards: cards.iter().map(public).collect(),
                recoverable: match choice {
                    LookChoice::SurveilAndRecover { excluded_types } => cards
                        .iter()
                        .copied()
                        .filter(|id| {
                            can_keep(self.definitions, &self.snapshot, *id, excluded_types)
                        })
                        .collect(),
                    _ => vec![],
                },
            },
            Pending::Look {
                cards,
                choice: LookChoice::Scry,
            } => ResolutionPrompt::Scry {
                actor,
                cards: cards.iter().map(public).collect(),
            },
            Pending::Shuffle => ResolutionPrompt::Shuffle { actor },
            Pending::CopyTarget {
                original,
                remaining,
                card,
                optional_chooser,
            } => {
                let source =
                    stack_copy::source(self.definitions, &self.snapshot, actor, original, card);
                if matches!(original.kind, SpellKind::DividedCreatureDamage { .. }) {
                    ResolutionPrompt::CopyDividedTargets {
                        actor,
                        original: original.clone(),
                        remaining: *remaining,
                        candidates: stack_copy::divided_candidates(
                            self.definitions,
                            &self.snapshot,
                            &source,
                        ),
                    }
                } else if let SpellKind::ModalDamage { amount, .. } = original.kind {
                    ResolutionPrompt::CopyModalTargets {
                        actor,
                        original: original.clone(),
                        remaining: *remaining,
                        candidates: casting::legal_targets(
                            self.definitions,
                            &self.snapshot,
                            &source,
                            &Effect::Damage { amount },
                        ),
                    }
                } else if let SpellKind::Modes { modes } = &original.kind {
                    ResolutionPrompt::CopyModeTargets {
                        actor,
                        original: original.clone(),
                        remaining: *remaining,
                        targets: modes
                            .iter()
                            .flat_map(|mode| {
                                let candidates = casting::legal_targets(
                                    self.definitions,
                                    &self.snapshot,
                                    &source,
                                    &mode.effect,
                                );
                                mode.targets.iter().map(move |&original| ModeCopyTarget {
                                    original,
                                    candidates: candidates
                                        .iter()
                                        .copied()
                                        .filter(|candidate| {
                                            !matches!(mode.effect, Effect::GiveControlOfPermanent)
                                                || std::mem::discriminant(candidate)
                                                    == std::mem::discriminant(&original)
                                        })
                                        .collect(),
                                })
                            })
                            .collect(),
                    }
                } else if let SpellKind::LinkedGraveyardExile { link, cards, .. } = &original.kind {
                    ResolutionPrompt::CopyGraveyardTargets {
                        actor,
                        original: original.clone(),
                        remaining: *remaining,
                        targets: artifacts::same_graveyard_targets(
                            self.definitions,
                            &self.snapshot,
                            &source,
                            *link,
                            cards.len(),
                        ),
                    }
                } else {
                    let (effect, _) =
                        stack_copy::single_target(&original.kind).ok_or(Error::Choice)?;
                    ResolutionPrompt::CopyTarget {
                        actor,
                        original: original.clone(),
                        remaining: *remaining,
                        targets: casting::legal_targets(
                            self.definitions,
                            &self.snapshot,
                            &source,
                            effect,
                        )
                        .into_iter()
                        .filter(|target| {
                            stack_copy::permits_retarget(
                                &self.snapshot,
                                original,
                                actor,
                                effect,
                                *target,
                            )
                        })
                        .collect(),
                        optional: optional_chooser.is_some(),
                    }
                }
            }
        }))
    }
}
fn spell_definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    id: ObjectId,
) -> Result<(&'a Definition, Option<&'a str>), Error> {
    if s.turn.is_none() {
        return Err(Error::Unsupported(
            "library effects require turn flow".into(),
        ));
    }
    // An absent identity and an opponent's hidden card cannot be distinguished
    // by querying or attempting this announcement.
    let o = s.state.objects.get(&id).ok_or(Error::IllegalObject)?;
    let adventure = defs.adventure(&o.card);
    let definition = if let Some(name) = adventure {
        permissions::require_adventure_origin(defs, s, actor, id)?;
        &defs[name]
    } else {
        permissions::require_cast_origin(defs, s, actor, id)?;
        &defs[&o.card]
    };
    match definition {
        Definition::Creature { .. } if definition.has_variable_mana_cost() => {
            Ok((turns::creature_definition(defs, s, actor, id)?, None))
        }
        Definition::Spell { timing, .. }
        | Definition::StormSpell { timing, .. }
        | Definition::AlternativeSpell { timing, .. }
        | Definition::VariableSpell { timing, .. }
        | Definition::SpellWithLifeCostX { timing, .. } => {
            if *timing == SpellTiming::Sorcery && !permissions::sorcery_timing(s, actor, id) {
                return Err(Error::Timing);
            }
            Ok((definition, adventure))
        }
        Definition::Planeswalker { .. }
        | Definition::NonSiegeBattle { .. }
        | Definition::Siege { .. }
        | Definition::Enchantment { .. }
        | Definition::Class { .. }
        | Definition::Equipment { .. }
        | Definition::Fortification { .. }
        | Definition::Artifact { .. }
        | Definition::VariableArtifact { .. }
        | Definition::Vehicle { .. } => {
            if !permissions::sorcery_timing(s, actor, id) && !definition.has_flash() {
                return Err(Error::Timing);
            }
            Ok((definition, None))
        }
        _ => Err(Error::IllegalObject),
    }
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    x: Option<u16>,
    payment: &CastPayment,
) -> Result<(), Error> {
    let (definition, adventure) = spell_definition(defs, s, actor, id)?;
    let printed = definition.mana_cost().expect("castable spell has a cost");
    let life_cost = matches!(definition, Definition::SpellWithLifeCostX { .. });
    if x.is_some() != (definition.has_variable_mana_cost() || life_cost) {
        return Err(Error::Choice);
    }
    let variable_payment = match (x, payment) {
        (Some(x), CastPayment::Mana(mana)) => Some((x, mana)),
        (Some(_), _) => return Err(Error::Payment),
        (None, _) => None,
    };
    let (object, cost_choice) = if let Some((x, mana)) = variable_payment {
        let free = permissions::free(s, actor, id);
        let scope = mana_payment::Scope::for_spell(defs, s, id);
        if life_cost {
            let total = permissions::spell_cost(defs, s, actor, id, printed)?;
            scope
                .prepare(defs, s, actor, &total, mana, |s| {
                    life::can_pay(defs, s, actor, u32::from(x))
                        .then_some(())
                        .ok_or(Error::Payment)
                })
                .map_err(|mut error| {
                    if let Error::ManaPaymentPreview(prompt) = &mut error {
                        prompt.life = Some(x);
                    }
                    error
                })?;
            life::pay(defs, s, actor, u32::from(x))?;
            scope.deduct(s, actor, mana);
        } else {
            let (cost, variable) = spell_costs::for_variable_spell(defs, s, actor, id, printed)?;
            let total = variable.total(&cost, x)?;
            scope.spend(defs, s, actor, &total, mana)?;
        }
        (
            casting::move_to_stack(defs, s, actor, id)?,
            free.then_some(CastCostChoice::WithoutManaCost),
        )
    } else if let Some(name) = adventure {
        casting::cast_adventure(defs, s, actor, id, name, printed, payment)?
    } else {
        let alternative = match definition {
            Definition::AlternativeSpell { alternative, .. } => Some(alternative),
            _ => None,
        };
        let cost_choice = casting::pay_cost(defs, s, actor, id, printed, alternative, payment)?;
        (casting::move_to_stack(defs, s, actor, id)?, cost_choice)
    };
    s.stack.push(Spell {
        cost_choice,
        object,
        controller: actor,
        kind: match definition {
            Definition::Spell { instructions, .. }
            | Definition::StormSpell { instructions, .. }
            | Definition::AlternativeSpell { instructions, .. }
            | Definition::VariableSpell { instructions, .. }
            | Definition::SpellWithLifeCostX { instructions, .. } => SpellKind::Instructions {
                instructions: instructions.clone(),
                x,
            },
            Definition::Creature { .. } => {
                let (x, mana) = variable_payment.expect("variable creature requires X");
                SpellKind::VariableCreature {
                    x,
                    mana_spent: mana.iter().copied().map(u32::from).sum(),
                }
            }
            Definition::VariableArtifact { .. } => {
                let (x, mana) = variable_payment.expect("variable artifact requires X");
                SpellKind::VariableArtifact {
                    x,
                    colors_spent: Color::ALL
                        .into_iter()
                        .filter(|&color| mana[Mana::from(color).index()] != 0)
                        .collect(),
                }
            }
            _ => SpellKind::Permanent,
        },
    });
    triggers::spell_cast(defs, s, actor, object)?;
    s.passes = 0;
    Ok(())
}
pub(super) fn draw_cards(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    count: usize,
) -> Result<(), Error> {
    for _ in 0..count {
        let Some(drawer) = draws::route(defs, s, actor)? else {
            continue;
        };
        if let Some(id) = draws::pop_library_top(s, drawer)? {
            zones::move_drawn_card(defs, s, id)?;
            draws::card_drawn(defs, s, drawer)?;
        } else {
            s.failed_draw[drawer.index()] = true;
        }
    }
    Ok(())
}
pub(super) fn begin(
    defs: &Definitions,
    s: &mut Snapshot,
    spell: Spell,
    instructions: Vec<Instruction>,
) -> Result<(), Error> {
    // The dispatcher removes the top entry to start execution. Restore it for
    // the duration of resolution: CR 608.2n removes it only as the final step.
    // Copies placed during resolution go above it and may target this ability.
    s.stack.push(spell.clone());
    s.resolving = Some(Resolution {
        spell,
        instructions: instructions.into(),
        pending: None,
        search_chooser: None,
    });
    advance(defs, s)
}
fn linked_instants_or_sorceries(
    defs: &Definitions,
    state: &State,
    link: ExileLink,
) -> impl Iterator<Item = ObjectId> {
    zones::linked_cards(state, link)
        .map(|card| card.id)
        .filter(|&id| characteristics::is_instant_or_sorcery(defs, state, id))
}

fn hand(s: &Snapshot, actor: Player) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| o.owner == actor && o.zone == Zone::Hand)
        .map(|o| o.id)
        .collect()
}
pub(super) fn revealed_hand(
    defs: &Definitions,
    s: &Snapshot,
    observer: Player,
) -> Vec<PublicObject> {
    let controlled_player = s.resolving.as_ref().and_then(|resolution| {
        if resolution.search_chooser != Some(observer) {
            return None;
        }
        let searcher = match resolution.pending.as_ref()? {
            Pending::SearchLand { searcher, .. } => searcher.unwrap_or(resolution.spell.controller),
            Pending::SearchLibrary | Pending::SearchLibraryForTypes { .. } => {
                resolution.spell.controller
            }
            Pending::SearchNameAndExile {
                player,
                scope: NamedSearchScope::Library,
                ..
            } if *player == resolution.spell.controller => *player,
            _ => return None,
        };
        (library_search::exile_beneficiary(defs, s, searcher) == Some(observer)).then_some(searcher)
    });
    let revealed_player = match s.resolving.as_ref().and_then(|r| r.pending.as_ref()) {
        Some(Pending::RevealHandDiscardNonland { player, .. }) => Some(*player),
        _ => None,
    };
    let revealed = ninjutsu::revealed_sources(s);
    s.state
        .objects
        .values()
        .filter(|object| {
            object.zone == Zone::Hand
                && (revealed_player == Some(object.owner)
                    || controlled_player == Some(object.owner)
                    || revealed.contains(&object.id))
        })
        .map(PublicObject::from)
        .collect()
}
fn discard_candidates(
    defs: &Definitions,
    s: &Snapshot,
    player: Player,
    exclude_creatures: bool,
) -> Vec<ObjectId> {
    hand(s, player)
        .into_iter()
        .filter(|id| {
            let types = continuous::types(defs, &s.state, *id);
            !(types.contains(&CardType::Land)
                || exclude_creatures && types.contains(&CardType::Creature))
        })
        .collect()
}

fn reveal_transform<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    spell: &Spell,
    card: ObjectId,
) -> Option<(ObjectId, &'a str)> {
    let source = spell.kind.source()?;
    if !characteristics::is_instant_or_sorcery(defs, &s.state, card) {
        return None;
    }
    s.state
        .back_face_for_transform(defs, source)
        .map(|back| (source, back))
}

fn advance(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    loop {
        continuous::refresh(defs, s)?;
        let actor = s.resolving.as_ref().unwrap().spell.controller;
        s.resolving.as_mut().unwrap().search_chooser = None;
        let pending = match s.resolving.as_mut().unwrap().instructions.pop_front() {
            Some(Instruction::PreventDamageToSourceUntilEndOfTurn) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().unwrap_or(spell.object);
                s.damage_prevention.push(DamagePrevention {
                    target: Target::Object(source),
                    from_colors: None,
                });
                None
            }
            Some(Instruction::ReplaceDamageUntilEndOfTurn { target, kind }) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                if let Some(effect) = prevention::prepare(defs, s, spell, target, kind) {
                    s.damage_replacements.push(effect);
                }
                None
            }
            Some(Instruction::RegenerateSource) => {
                let spell = s.resolving.as_ref().unwrap().spell.clone();
                let source = spell.kind.source().unwrap_or(spell.object);
                destruction::shield(s, &spell, source);
                None
            }
            Some(Instruction::RemoveCountersFromSource { kind, count }) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().unwrap_or(spell.object);
                if s.state
                    .objects
                    .get(&source)
                    .is_some_and(|object| object.zone == Zone::Battlefield)
                {
                    s.state
                        .remove_counters(source, kind, u32::from(count))
                        .map_err(|_| Error::Object)?;
                }
                None
            }
            Some(Instruction::ContinuousEffect {
                selection,
                changes,
                duration,
            }) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().unwrap_or(spell.object);
                continuous::install(defs, s, source, actor, selection, changes, duration)?;
                None
            }
            Some(Instruction::ReduceCreatureStatsByXUntilEndOfTurn) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let x = spell.announced_x().ok_or(Error::Choice)?;
                if x > 0 {
                    // Two i16 modifiers can express the full u16 announcement range.
                    let amount = -i32::from(x);
                    let first = amount.max(i32::from(i16::MIN)) as i16;
                    let rest = (amount - i32::from(first)) as i16;
                    let mut changes = vec![layers::Change::ModifyStats(first, first)];
                    if rest != 0 {
                        changes.push(layers::Change::ModifyStats(rest, rest));
                    }
                    continuous::install(
                        defs,
                        s,
                        spell.object,
                        actor,
                        continuous::Selection::Matching {
                            zone: Zone::Battlefield,
                            card_type: Some(CardType::Creature),
                            color: None,
                            controller: None,
                        },
                        changes,
                        continuous::Duration::UntilCleanup,
                    )?;
                }
                None
            }
            Some(Instruction::Crew) => {
                let source = s
                    .resolving
                    .as_ref()
                    .unwrap()
                    .spell
                    .kind
                    .source()
                    .ok_or(Error::Object)?;
                crew::resolve(defs, s, source, actor)?;
                None
            }
            Some(Instruction::Ninjutsu { destination, .. }) => {
                let source = s
                    .resolving
                    .as_ref()
                    .unwrap()
                    .spell
                    .kind
                    .source()
                    .ok_or(Error::Object)?;
                ninjutsu::resolve(defs, s, actor, source, destination)?;
                None
            }

            Some(Instruction::DrawIfOpponentCastColorsThisTurn { colors, count }) => {
                if !s.cast_colors_this_turn[actor.opponent().index()].is_disjoint(&colors) {
                    draw_cards(defs, s, actor, count)?;
                }
                None
            }
            Some(Instruction::DrawForOpponentsWhoLostLifeThisTurn) => {
                let turn = s.turn.as_ref().ok_or(Error::Timing)?;
                if turn.life_lost_this_turn.unwrap_or_default()[actor.opponent().index()] {
                    draw_cards(defs, s, actor, 1)?;
                }
                None
            }
            Some(Instruction::SiegeDefeat { battle, back_face }) => {
                siege::exile(defs, s, battle)?.map(|card| Pending::SiegeCast { card, back_face })
            }
            Some(Instruction::ExileSourceAndReturnTransformed) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().unwrap_or(spell.object);
                entries::exile_and_return_transformed(defs, s, source)?;
                None
            }
            Some(Instruction::DebuffAttacksUntilNextTurn { power }) => {
                let spell = s.resolving.as_ref().unwrap().spell.clone();
                combat_triggers::delay_debuff(s, &spell, power)?;
                None
            }
            Some(Instruction::AddManaOfAnyColor) => Some(Pending::ChooseManaColor),
            Some(Instruction::AddMana { mana, amount }) => {
                mana_payment::add_unrestricted(s, actor, mana, amount)?;
                None
            }
            Some(Instruction::AddNoncreatureSpellMana { mana, amount }) => {
                mana_payment::add_restricted(s, actor, mana, amount)?;
                None
            }
            Some(Instruction::DrawHalfLibraryRoundedUp) => {
                let turn = s.turn.as_ref().ok_or(Error::Timing)?;
                let count = turn.libraries[actor.index()].len().div_ceil(2);
                draw_cards(defs, s, actor, count)?;
                None
            }
            Some(Instruction::GetEmblem { ability }) => {
                let object = ObjectId(s.state.next_id);
                s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
                s.emblems.push(Emblem {
                    object,
                    player: actor,
                    ability,
                });
                if ability == EmblemAbility::NinjaAnthem {
                    continuous::add_emblem_anthem(&mut s.state, actor, "Ninja")?;
                }
                None
            }
            Some(Instruction::DiscardUnlessAttacked) => {
                let attacked = actor == s.active
                    && s.turn
                        .as_ref()
                        .is_some_and(|turn| turn.attacked_this_turn == Some(true));
                (!attacked && !hand(s, actor).is_empty()).then_some(Pending::DiscardHand {
                    player: actor,
                    count: 1,
                })
            }
            Some(Instruction::DiscardFromOwnHand { count }) => {
                let count = count.min(hand(s, actor).len());
                (count > 0).then_some(Pending::DiscardHand {
                    player: actor,
                    count,
                })
            }
            Some(Instruction::DiscardHand { player, count }) => {
                let count = count.min(hand(s, player).len());
                (count > 0).then_some(Pending::DiscardHand { player, count })
            }
            Some(
                instruction @ (Instruction::SearchLibraryShuffleTop
                | Instruction::SearchLibraryForTypesShuffleTop { .. }),
            ) => {
                if library_search::limit(defs, s, actor) == 0
                    || s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()].is_empty()
                {
                    shuffle_library(s, actor)?;
                    None
                } else {
                    s.resolving.as_mut().unwrap().search_chooser =
                        library_search::chooser(defs, s, actor);
                    Some(match instruction {
                        Instruction::SearchLibraryForTypesShuffleTop { types } => {
                            Pending::SearchLibraryForTypes { types }
                        }
                        _ => Pending::SearchLibrary,
                    })
                }
            }
            Some(Instruction::SpellsCantBeCounteredUntilEndOfTurn) => {
                countering::grant_until_cleanup(s, actor);
                None
            }
            Some(Instruction::NextSpellCantBeCounteredThisTurn) => {
                countering::grant_next_spell(s, actor);
                None
            }
            Some(Instruction::AddControllerCounters { kind, amount }) => {
                s.state
                    .add_player_counters(actor, kind, amount)
                    .map_err(|_| Error::Capacity)?;
                None
            }
            Some(Instruction::AddPlayerCounters {
                player,
                kind,
                amount,
            }) => {
                s.state
                    .add_player_counters(player, kind, amount)
                    .map_err(|_| Error::Capacity)?;
                None
            }
            Some(Instruction::SacrificeUnlessPayEnergy { target }) => {
                if let Some(object) = s.state.objects.get(&target)
                    && object.zone == Zone::Battlefield
                {
                    let amount = s.mana_value(defs, object);
                    if s.state.player_counter(actor, PlayerCounterKind::Energy) >= amount {
                        Some(Pending::PayEnergy { target, amount })
                    } else {
                        control::sacrifice(defs, s, actor, target)?;
                        None
                    }
                } else {
                    None
                }
            }
            Some(Instruction::PlayerSacrifices { player, filter }) => {
                permanent_choice_candidates(defs, s, player, filter)
                    .next()
                    .map(|_| Pending::SacrificePermanent {
                        actor: player,
                        filter,
                    })
            }
            Some(Instruction::EachOpponentSacrifices { filter }) => {
                let actor = actor.opponent();
                permanent_choice_candidates(defs, s, actor, filter)
                    .next()
                    .map(|_| Pending::SacrificePermanent { actor, filter })
            }
            Some(Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                restriction,
                player,
                permanents,
            }) => {
                targeting::grant(s, actor, restriction, player, permanents);
                None
            }
            Some(Instruction::Radiation) => {
                radiation::resolve(defs, s, actor)?;
                None
            }
            Some(Instruction::MayReturnSourceFromGraveyard) => s
                .resolving
                .as_ref()
                .unwrap()
                .spell
                .kind
                .source()
                .filter(|id| {
                    s.state
                        .objects
                        .get(id)
                        .is_some_and(|o| o.zone == Zone::Graveyard)
                })
                .map(|source| Pending::ReturnSourceToHand { source }),
            Some(Instruction::MayReturnLinkedInstantOrSorcery { link }) => link.and_then(|link| {
                linked_instants_or_sorceries(defs, &s.state, link)
                    .next()
                    .map(|_| Pending::ReturnLinkedInstantOrSorcery { link })
            }),
            Some(Instruction::MayPutGraveyardCardOnLibraryTop { target }) => {
                Some(Pending::MayPutGraveyardCardOnLibraryTop { target })
            }
            Some(Instruction::ChooseExiledForFreePlay { counter }) => {
                s.turn.as_ref().ok_or(Error::Timing)?;
                (!permissions::candidates(s, actor, counter).is_empty())
                    .then_some(Pending::ExilePlayPermission { counter })
            }
            Some(Instruction::Mill { count }) => {
                mills::mill(defs, s, actor, count)?;
                None
            }
            Some(Instruction::MillPlayer { player, count }) => {
                mills::mill(defs, s, player, count)?;
                None
            }
            Some(Instruction::MayMillThenPutCardInHand { count, card_type }) => {
                let library = &s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()];
                // Optional milling requires the full count (CR 118.12, 701.17b).
                (library.len() >= count)
                    .then_some(Pending::MayMillThenPutCardInHand { count, card_type })
            }
            Some(Instruction::ReturnOwnedArtifacts { owner }) => {
                let artifacts = s
                    .state
                    .objects
                    .values()
                    .filter(|object| {
                        object.owner == owner
                            && damageable::is_type(defs, &s.state, object.id, CardType::Artifact)
                    })
                    .map(|object| object.id)
                    .collect::<Vec<_>>();
                zones::move_batch(defs, s, &artifacts, Zone::Hand)?;
                None
            }
            Some(Instruction::GiveControl { player, permanent }) => {
                let source = s.resolving.as_ref().unwrap().spell.object;
                if !control::gain_from(s, permanent, player, source) {
                    return Err(Error::Capacity);
                }
                None
            }
            Some(Instruction::SacrificeSource) => {
                if let Some(source) = s.resolving.as_ref().unwrap().spell.kind.source() {
                    control::sacrifice(defs, s, actor, source)?;
                }
                None
            }
            Some(Instruction::ExileAllGraveyards) => {
                zones::exile_graveyard_cards(defs, s, None)?;
                None
            }
            Some(Instruction::ExileSourceAndAllGraveyards) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().filter(|id| {
                    s.state
                        .objects
                        .get(id)
                        .is_some_and(|o| o.zone == Zone::Battlefield)
                });
                let objects: Vec<_> = source
                    .into_iter()
                    .chain(
                        zones::graveyard_cards(s, None).filter(|id| s.state.objects[id].is_card()),
                    )
                    .collect();
                zones::move_batch(defs, s, &objects, Zone::Exile)?;
                None
            }
            Some(Instruction::ExileSourceAndCreatureOrPlaneswalkerObjectsUpToCounters(kind)) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source();
                let count =
                    u32::from(prevention::Source::spell(defs, s, spell).counter_count(kind));
                let objects = s
                    .state
                    .objects
                    .values()
                    .filter(|object| {
                        if object.zone == Zone::Battlefield && source == Some(object.id) {
                            return true;
                        }
                        if object.zone != Zone::Battlefield
                            && !(object.zone == Zone::Graveyard && object.is_card())
                        {
                            return false;
                        }
                        let types = continuous::types(defs, &s.state, object.id);
                        (types.contains(&CardType::Creature)
                            || types.contains(&CardType::Planeswalker))
                            && s.mana_value(defs, object) <= count
                    })
                    .map(|object| object.id)
                    .collect::<Vec<_>>();
                zones::move_batch(defs, s, &objects, Zone::Exile)?;
                None
            }
            Some(Instruction::ExileCreatureAndGraveyard { player }) => {
                if controlled_creatures(defs, s, player).next().is_some() {
                    Some(Pending::ExileCreature { actor: player })
                } else {
                    zones::exile_graveyard_cards(defs, s, Some(player))?;
                    None
                }
            }
            Some(Instruction::ExileGreatestManaValueCreatureOrPlaneswalker { player }) => {
                greatest_creature_or_planeswalker_candidates(defs, s, player)
                    .next()
                    .map(|_| Pending::ExileGreatestManaValuePermanent { actor: player })
            }
            Some(Instruction::ExileOpponentsGraveyards) => {
                zones::exile_graveyard_cards(defs, s, Some(actor.opponent()))?;
                None
            }
            Some(Instruction::ReturnLinkedCreatures {
                link,
                add_subtype,
                base_stats: [power, toughness],
                counter,
            }) => {
                let modification = entries::EntryModification {
                    source: link.source,
                    controller: actor,
                    counter,
                    changes: vec![
                        layers::Change::AddCreatureSubtype(add_subtype),
                        layers::Change::BaseStats(i32::from(power), i32::from(toughness)),
                    ],
                };
                artifacts::return_creatures(defs, s, link, &modification)?;
                None
            }
            Some(Instruction::ExileObjects { objects }) => {
                zones::move_batch(defs, s, &objects, Zone::Exile)?;
                None
            }
            Some(Instruction::DividedTriggerDamage { assignments }) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = targeting::Source::stack(defs, s, spell);
                let damage_source = prevention::Source::spell(defs, s, spell);
                divided::resolve(
                    defs,
                    s,
                    &source,
                    &damage_source,
                    &assignments,
                    &Effect::DivideDamageAmongCreaturesAndPlaneswalkers { amount: 0 },
                )?;
                None
            }
            Some(Instruction::DamageEachOpponent { amount }) => {
                let source =
                    prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
                deal_damage(
                    defs,
                    s,
                    &source,
                    Target::Player(actor.opponent()),
                    u32::from(amount),
                )?;
                None
            }
            Some(Instruction::DamageCaster { amount }) => {
                let source =
                    prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
                deal_damage(defs, s, &source, Target::Player(actor), u32::from(amount))?;
                None
            }
            Some(Instruction::Damage { target, amount }) => {
                if legal_target(defs, &s.state, target) {
                    let source =
                        prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
                    deal_damage(defs, s, &source, target, u32::from(amount))?;
                }
                None
            }
            Some(Instruction::Amass {
                subtype,
                amount,
                token,
            }) => {
                let armies = amass::prepare(defs, s, actor, &subtype, &token)?;
                match armies.as_slice() {
                    [] => None,
                    [army] => {
                        amass::apply(defs, s, actor, *army, &subtype, amount)?;
                        None
                    }
                    _ => Some(Pending::Amass {
                        subtype,
                        amount,
                        armies,
                    }),
                }
            }
            Some(Instruction::SearchNameAndExile { player, name }) => {
                s.turn.as_ref().ok_or(Error::Timing)?;
                let limit = library_search::limit_for_library(defs, s, actor, player);
                let mut scope = NamedSearchScope::All;
                if limit != 0 {
                    if player == actor
                        && library_search::exile_beneficiary(defs, s, player).is_some()
                    {
                        scope = NamedSearchScope::HandAndGraveyard;
                    } else {
                        s.resolving.as_mut().unwrap().search_chooser =
                            library_search::chooser_for_library(defs, s, actor, player);
                    }
                }
                Some(Pending::SearchNameAndExile {
                    player,
                    name,
                    scope,
                })
            }
            Some(Instruction::UntapSource) => {
                if let Some(source) = s.resolving.as_ref().and_then(|r| r.spell.kind.source())
                    && let Some(object) = s.state.objects.get_mut(&source)
                    && object.zone == Zone::Battlefield
                {
                    object.untap();
                }
                None
            }
            Some(Instruction::EnterPermanent) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                if !spell.kind.is_permanent_spell() {
                    return Err(Error::IllegalObject);
                }
                let entry = entries::Entry::from_object(&s.state.objects[&spell.object]);
                if entries::needs_name(defs, s, &entry)? {
                    Some(Pending::NameCard {
                        source: spell.object,
                    })
                } else {
                    entries::enter_battlefield(defs, s, spell.object)?;
                    None
                }
            }
            Some(Instruction::RevealHandDiscardNonland {
                player,
                exclude_creatures,
            }) => {
                // Reveal a nonempty hand even if no card can be discarded.
                (!hand(s, player).is_empty()).then_some(Pending::RevealHandDiscardNonland {
                    player,
                    exclude_creatures,
                })
            }
            Some(Instruction::NameNonlandAndDiscard { player }) => {
                Some(Pending::NameNonlandAndDiscard { player })
            }
            Some(Instruction::LoseHalfLifeRoundedUp) => {
                let amount = s.state.life[actor.index()].max(0) as u32;
                life::lose(s, actor, amount.div_ceil(2))?;
                None
            }
            Some(Instruction::LoseLife { amount }) => {
                life::lose(s, actor, u32::from(amount))?;
                None
            }
            Some(Instruction::EachOpponentLosesLife { amount }) => {
                life::lose(s, actor.opponent(), u32::from(amount))?;
                None
            }
            Some(
                Instruction::CopyReplicatedSpell {
                    original,
                    card,
                    count,
                }
                | Instruction::CopyStormSpell {
                    original,
                    card,
                    count,
                },
            ) => {
                if count == 0 {
                    None
                } else {
                    // The ability uses the live spell's decisions or its captured
                    // values if that stack identity has left (CR 608.2h).
                    let original = s
                        .stack
                        .iter()
                        .find(|item| item.object == original.object)
                        .cloned()
                        .map(Box::new)
                        .unwrap_or(original);
                    if matches!(original.kind, SpellKind::Instructions { .. }) {
                        for _ in 0..count {
                            stack_copy::place(
                                defs,
                                s,
                                actor,
                                &original,
                                &card,
                                stack_copy::NewTargets::Keep,
                            )?;
                        }
                        None
                    } else {
                        stack_copy::single_target(&original.kind).ok_or(Error::Choice)?;
                        Some(Pending::CopyTarget {
                            original,
                            card,
                            remaining: count,
                            optional_chooser: None,
                        })
                    }
                }
            }
            Some(Instruction::CopyCardAndMayCast {
                target,
                zone,
                without_mana_cost,
            }) => {
                card_copy::create(defs, s, actor, target, zone)?.map(|copy| Pending::CastCardCopy {
                    original: target,
                    copy,
                    without_mana_cost,
                })
            }
            Some(Instruction::MayCastArtifactInstantOrSorceryFromGraveyard) => {
                graveyard_cast::has_eligible_card(defs, s, actor)?
                    .then_some(Pending::CastFromGraveyard)
            }
            Some(
                instruction @ (Instruction::CopyInstantOrSorcery {
                    target,
                    count,
                    may_choose_new_targets,
                }
                | Instruction::CopyAbility {
                    target,
                    count,
                    may_choose_new_targets,
                }),
            ) => {
                let template = if matches!(instruction, Instruction::CopyAbility { .. }) {
                    stack_copy::ability(s, target)
                } else {
                    stack_copy::instant_or_sorcery(defs, s, target)
                };
                let Some((original, card)) = template else {
                    continue;
                };
                if count == 0 {
                    None
                } else if may_choose_new_targets && stack_copy::can_retarget(&original.kind) {
                    Some(Pending::CopyTarget {
                        original: Box::new(original.clone()),
                        card: card.into(),
                        remaining: u32::from(count),
                        optional_chooser: None,
                    })
                } else {
                    let (original, card) = (original.clone(), card.to_owned());
                    for _ in 0..count {
                        stack_copy::place(
                            defs,
                            s,
                            actor,
                            &original,
                            &card,
                            stack_copy::NewTargets::Keep,
                        )?;
                    }
                    None
                }
            }
            Some(Instruction::SetClassLevel { level }) => {
                if let Some(source) = s.resolving.as_ref().unwrap().spell.kind.source() {
                    classes::gain(defs, s, source, level)?;
                }
                None
            }
            Some(Instruction::BoostSourceUntilEndOfTurn { power, toughness }) => {
                if let Some(source) = s.resolving.as_ref().unwrap().spell.kind.source()
                    && creature_stats(defs, &s.state, source).is_some()
                {
                    let object = s.state.objects.get_mut(&source).unwrap();
                    object.temporary_stats[0] = object.temporary_stats[0]
                        .checked_add(power)
                        .ok_or(Error::Capacity)?;
                    object.temporary_stats[1] = object.temporary_stats[1]
                        .checked_add(toughness)
                        .ok_or(Error::Capacity)?;
                }
                None
            }
            Some(Instruction::PutCountersOnSource { kind, amount }) => {
                if let Some(source) = s.resolving.as_ref().unwrap().spell.kind.source()
                    && s.state
                        .objects
                        .get(&source)
                        .is_some_and(|o| o.zone == Zone::Battlefield)
                {
                    s.state
                        .add_permanent_counters(source, kind, amount)
                        .map_err(|_| Error::Capacity)?;
                }
                None
            }
            Some(Instruction::MayPutCountersOnSource { kind, amount }) => s
                .resolving
                .as_ref()
                .unwrap()
                .spell
                .kind
                .source()
                .filter(|source| {
                    s.state
                        .objects
                        .get(source)
                        .is_some_and(|object| object.zone == Zone::Battlefield)
                })
                .map(|source| Pending::MayPutCountersOnSource {
                    source,
                    kind,
                    amount,
                }),
            Some(Instruction::CreateToken {
                token,
                may_attach_source,
            }) => {
                let mut creatures = entries::create_tokens(defs, s, actor, token, 1)?;
                let equipment = s.resolving.as_ref().unwrap().spell.kind.source();
                if let Some(equipment) = equipment.filter(|_| may_attach_source) {
                    creatures.retain(|&creature| {
                        attachments::can_attach(
                            defs,
                            s,
                            equipment,
                            creature,
                            attachments::Kind::Equipment,
                        )
                    });
                    match creatures.as_slice() {
                        [] => None,
                        [creature] => Some(Pending::Attach {
                            equipment,
                            creature: *creature,
                        }),
                        _ => Some(Pending::AttachCreatedToken {
                            equipment,
                            creatures,
                        }),
                    }
                } else {
                    None
                }
            }
            Some(Instruction::Conditional {
                condition,
                satisfied,
                otherwise,
            }) => {
                let branch = if condition.evaluate(defs, &s.state, actor) {
                    satisfied
                } else {
                    otherwise
                };
                s.resolving.as_mut().unwrap().prepend(branch);
                None
            }
            Some(Instruction::LookAtLibrary { player, count }) => {
                let cards: Vec<_> = s.turn.as_ref().ok_or(Error::Timing)?.libraries[player.index()]
                    .iter()
                    .take(count)
                    .copied()
                    .collect();
                (!cards.is_empty()).then_some(Pending::LookAtLibrary { player, cards })
            }
            Some(Instruction::LookAtRandomHandCard { player }) => {
                // The hand is in object-ID order. Empty and singleton hands need no random outcome.
                let cards = hand(s, player);
                let index = if cards.len() > 1 {
                    choose_index(s.game_random.as_mut(), cards.len())?
                } else {
                    0
                };
                cards
                    .get(index)
                    .map(|&card| Pending::LookAtRandomHandCard { player, card })
            }
            Some(Instruction::NextTurnUpkeep { instructions }) => {
                let spell = s.resolving.as_ref().unwrap().spell.clone();
                triggers::delay(s, &spell, instructions)?;
                None
            }
            Some(Instruction::ExtraTurn { player }) => {
                turns::schedule_turn(s, player, TurnEffect::Extra)?;
                None
            }
            Some(Instruction::SkipNextTurn { player }) => {
                turns::schedule_turn(s, player, TurnEffect::SkipNext)?;
                None
            }
            Some(Instruction::ScheduleControllerTurn { effect }) => {
                turns::schedule_turn(s, actor, effect)?;
                None
            }
            Some(Instruction::SkipNextUpkeep { player }) => {
                let count = &mut s.turn.as_mut().ok_or(Error::Timing)?.schedule.skip_upkeeps
                    [player.index()];
                *count = count.checked_add(1).ok_or(Error::Capacity)?;
                None
            }
            Some(Instruction::ExtraUpkeep) => {
                let turn = s.turn.as_mut().ok_or(Error::Timing)?;
                if turn.step == Step::Upkeep && s.active == actor {
                    let count = &mut turn.schedule.extra_upkeeps;
                    *count = count.checked_add(1).ok_or(Error::Capacity)?;
                }
                None
            }
            Some(Instruction::CounterUnlessPay { target, amount }) => s
                .stack
                .iter()
                .find(|item| item.object == target && !item.kind.is_ability())
                .map(|item| Pending::PayMana {
                    actor: item.controller,
                    target,
                    cost: ManaCost {
                        generic: amount,
                        ..Default::default()
                    },
                    may_copy_spell: false,
                    if_paid: None,
                }),
            Some(Instruction::TargetMayPayToCopySpell { cost }) => {
                let object = s.resolving.as_ref().unwrap().spell.object;
                let (spell, _) =
                    stack_copy::instant_or_sorcery(defs, s, object).ok_or(Error::Choice)?;
                let (_, target) = stack_copy::single_target(&spell.kind).ok_or(Error::Choice)?;
                // Follow the original target even if the damage was prevented or redirected.
                let payer = match target {
                    Target::Player(player) => player,
                    Target::Object(id) => s.state.objects.get(&id).ok_or(Error::Target)?.controller,
                };
                Some(Pending::PayMana {
                    actor: payer,
                    target: object,
                    cost,
                    may_copy_spell: true,
                    if_paid: None,
                })
            }
            Some(Instruction::MayPayMana { cost, if_paid }) => Some(Pending::PayMana {
                actor,
                target: s.resolving.as_ref().unwrap().spell.object,
                cost,
                may_copy_spell: false,
                if_paid: Some(if_paid),
            }),
            Some(Instruction::Ward {
                target,
                payer,
                amount,
            }) => ward_payment(
                s,
                target,
                payer,
                WardCost::Mana {
                    required: [0; 6],
                    generic: amount,
                },
            ),
            Some(Instruction::WardWithCost {
                target,
                payer,
                cost,
            }) => ward_payment(s, target, payer, cost),
            Some(Instruction::DamageEachPlayerForNonbasicLands { amount_per_land }) => {
                let mut amounts = [0u32; 2];
                for object in s.state.objects.values() {
                    if object.zone == Zone::Battlefield
                        && continuous::nonbasic(defs, &s.state, object.id)
                    {
                        let amount = &mut amounts[object.controller.index()];
                        *amount = amount
                            .checked_add(u32::from(amount_per_land))
                            .ok_or(Error::Capacity)?;
                    }
                }
                // One instruction: no intermediate choice, trigger stacking or SBA.
                // All recipients share the resolving source and finish before SBAs.
                let source =
                    prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
                let events = [Player::One, Player::Two].map(|player| prevention::Damage {
                    source: &source,
                    target: Target::Player(player),
                    amount: amounts[player.index()],
                });
                deal_damage_batch(defs, s, &events)?;
                None
            }
            Some(Instruction::DamageEachCreature { amount }) => {
                damage_each_permanent(defs, s, amount, &[CardType::Creature], None)?;
                None
            }
            Some(Instruction::DamageEachCreatureAndPlaneswalker { amount }) => {
                damage_each_permanent(
                    defs,
                    s,
                    amount,
                    &[CardType::Creature, CardType::Planeswalker],
                    None,
                )?;
                None
            }
            Some(Instruction::DamageEachCreatureByFlying { amount, flying }) => {
                damage_each_permanent(defs, s, amount, &[CardType::Creature], Some(flying))?;
                None
            }
            Some(Instruction::CreateTokens { token, count }) => {
                entries::create_tokens(defs, s, actor, token, count)?;
                None
            }
            Some(Instruction::CreateTokenForPlayer { recipient, token }) => {
                entries::create_tokens(defs, s, recipient, token, 1)?;
                None
            }
            Some(Instruction::CreateTappedToken { recipient, token }) => {
                entries::create_tapped_token(defs, s, recipient, token)?;
                None
            }
            Some(Instruction::ReturnPermanentToHand { target }) => {
                // Target legality was checked before starting resolution. If an
                // earlier instruction moved it, its old identity is gone.
                if s.state
                    .objects
                    .get(&target)
                    .is_some_and(|o| o.zone == Zone::Battlefield)
                {
                    zones::return_to_hand(defs, s, target)?;
                }
                None
            }
            Some(Instruction::GainLife { amount }) => {
                life::gain(defs, s, actor, u32::from(amount))?;
                None
            }
            Some(Instruction::DestroyArtifactsAndEnchantments { life_per_destroyed }) => {
                destruction::artifacts_and_enchantments(defs, s, actor, life_per_destroyed)?;
                None
            }
            Some(Instruction::DestroyNonlandsWithManaValueAtMost { maximum }) => {
                let ids = s
                    .state
                    .objects
                    .values()
                    .filter(|object| {
                        object.zone == Zone::Battlefield
                            && !continuous::types(defs, &s.state, object.id)
                                .contains(&CardType::Land)
                            && s.mana_value(defs, object) <= maximum
                    })
                    .map(|object| object.id)
                    .collect::<Vec<_>>();
                destruction::destroy(defs, s, &ids)?;
                None
            }
            Some(Instruction::DestroyNonbasicLands) => {
                let lands = s
                    .state
                    .objects
                    .values()
                    .filter(|land| {
                        land.zone == Zone::Battlefield
                            && continuous::nonbasic(defs, &s.state, land.id)
                    })
                    .map(|land| land.id)
                    .collect::<Vec<_>>();
                destruction::destroy(defs, s, &lands)?;
                None
            }
            Some(Instruction::DestroyPermanentsOfType { card_type }) => {
                destruction::of_type(defs, s, card_type)?;
                None
            }
            Some(Instruction::DestroyArtifactsWithManaValueAtMostX) => {
                let x = s
                    .resolving
                    .as_ref()
                    .unwrap()
                    .spell
                    .announced_x()
                    .ok_or(Error::Choice)?;
                destruction::artifacts_up_to_mana_value(defs, s, u32::from(x))?;
                None
            }
            Some(Instruction::DestroyArtifactsWithManaValueAtMost { maximum }) => {
                destruction::artifacts_up_to_mana_value(defs, s, maximum)?;
                None
            }
            Some(Instruction::DestroyNonlandsWithManaValueEqualToSourceCounters {
                last_known,
                ..
            }) => {
                let value = u32::from(last_known.ok_or(Error::Choice)?);
                destruction::matching_mana_value(defs, s, value, CounterSweepFilter::Nonland)?;
                None
            }
            Some(Instruction::DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters {
                last_known,
                ..
            }) => {
                let value = u32::from(last_known.ok_or(Error::Choice)?);
                destruction::matching_mana_value(
                    defs,
                    s,
                    value,
                    CounterSweepFilter::ArtifactOrCreature,
                )?;
                None
            }
            Some(Instruction::Draw { count }) => {
                draw_cards(defs, s, actor, count)?;
                None
            }
            Some(Instruction::HandToTop { count }) => {
                let count = count.min(hand(s, actor).len());
                (count > 0).then_some(Pending::HandToTop { count })
            }
            Some(Instruction::Look { count, choice }) => {
                let cards: Vec<_> = s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()]
                    .iter()
                    .take(count)
                    .copied()
                    .collect();
                (!cards.is_empty()).then_some(Pending::Look { cards, choice })
            }
            Some(Instruction::LookAtTopMayRevealAndTransformSource) => {
                s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()]
                    .front()
                    .map(|&card| Pending::RevealTop { card })
            }
            Some(Instruction::MayRevealTopToCounterSpell { spell }) => {
                (!s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()].is_empty())
                    .then_some(Pending::MayRevealTopToCounterSpell { spell })
            }
            Some(instruction @ (Instruction::SearchLand { .. } | Instruction::SearchBasicLand)) => {
                let (types, basic_only) = match instruction {
                    Instruction::SearchLand { types } => (types, false),
                    Instruction::SearchBasicLand => (BTreeSet::new(), true),
                    _ => unreachable!(),
                };
                if library_search::limit(defs, s, actor) == 0 {
                    None
                } else {
                    s.resolving.as_mut().unwrap().search_chooser =
                        library_search::chooser(defs, s, actor);
                    Some(Pending::SearchLand {
                        types,
                        basic_only,
                        tapped: false,
                        searcher: None,
                    })
                }
            }
            Some(Instruction::DestroyPermanent { target }) => {
                destruction::destroy(defs, s, &[target])?;
                None
            }
            Some(Instruction::MaySearchLand { player, types }) => {
                (library_search::limit(defs, s, player) > 0).then_some(Pending::MaySearchLand {
                    player,
                    types,
                    basic_only: false,
                    tapped: false,
                })
            }
            Some(Instruction::MaySearchBasicLand { player, tapped }) => {
                (library_search::limit(defs, s, player) > 0).then_some(Pending::MaySearchLand {
                    player,
                    types: BTreeSet::new(),
                    basic_only: true,
                    tapped,
                })
            }
            Some(Instruction::Shuffle) => {
                shuffle_library(s, actor)?;
                None
            }
            Some(Instruction::MayShuffle) => Some(Pending::Shuffle),
            None => {
                let r = s.resolving.take().unwrap();
                s.stack.retain(|item| item.object != r.spell.object);
                if !r.spell.kind.is_ability() && !r.spell.kind.is_permanent_spell() {
                    move_resolved_spell(defs, s, &r.spell)?;
                }
                state_based_actions(defs, s)?;
                s.state.priority = s.active;
                s.passes = 0;
                return Ok(());
            }
        };
        if let Some(pending) = pending {
            s.resolving.as_mut().unwrap().pending = Some(pending);
            return Ok(());
        }
    }
}

pub(super) fn move_resolved_spell(
    defs: &Definitions,
    s: &mut Snapshot,
    spell: &Spell,
) -> Result<(), Error> {
    let id = spell.object;
    let object = &s.state.objects[&id];
    if s.state.adventure_fronts.contains_key(&id)
        || (object.spell_copy && defs.is_adventure_spell(&object.card))
    {
        zones::move_resolved_adventure(defs, s, id, spell.controller)?;
    } else {
        zones::move_object(defs, s, id, Zone::Graveyard)?;
    }
    Ok(())
}

fn unique(ids: &[ObjectId]) -> BTreeSet<ObjectId> {
    ids.iter().copied().collect()
}

fn damage_each_permanent(
    defs: &Definitions,
    s: &mut Snapshot,
    amount: u16,
    types: &[CardType],
    flying: Option<bool>,
) -> Result<(), Error> {
    let source = prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
    let events: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|o| {
            if o.zone != Zone::Battlefield {
                return false;
            }
            let current_types = continuous::types(defs, &s.state, o.id);
            types.iter().any(|t| current_types.contains(t))
                && flying.is_none_or(|required| {
                    characteristics::has_keyword(defs, &s.state, o.id, Keyword::Flying) == required
                })
        })
        .map(|o| prevention::Damage {
            source: &source,
            target: Target::Object(o.id),
            amount: u32::from(amount),
        })
        .collect();
    deal_damage_batch(defs, s, &events).map(|_| ())
}

fn can_keep(
    defs: &Definitions,
    s: &Snapshot,
    id: ObjectId,
    excluded_types: &BTreeSet<CardType>,
) -> bool {
    continuous::types(defs, &s.state, id).is_disjoint(excluded_types)
}

fn can_reveal_and_keep(
    defs: &Definitions,
    s: &Snapshot,
    id: ObjectId,
    required_any_type: &BTreeSet<CardType>,
    excluded_types: &BTreeSet<CardType>,
) -> bool {
    let types = continuous::types(defs, &s.state, id);
    types.is_disjoint(excluded_types)
        && (required_any_type.is_empty() || !types.is_disjoint(required_any_type))
}

pub(super) fn permanent_choice_candidates<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    actor: Player,
    filter: SacrificeFilter,
) -> impl Iterator<Item = ObjectId> + 'a {
    let eligible = controlled_permanents(s, actor).filter(move |object| {
        filter.matches(&continuous::types(defs, &s.state, object.id), object.token)
    });
    let greatest = if filter == SacrificeFilter::GreatestManaValueCreatureOrPlaneswalker {
        eligible
            .clone()
            .map(|object| s.mana_value(defs, object))
            .max()
    } else {
        None
    };
    eligible
        .filter(move |object| greatest.is_none_or(|value| s.mana_value(defs, object) == value))
        .map(|object| object.id)
}

fn greatest_creature_or_planeswalker_candidates<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    actor: Player,
) -> impl Iterator<Item = ObjectId> + 'a {
    permanent_choice_candidates(
        defs,
        s,
        actor,
        SacrificeFilter::GreatestManaValueCreatureOrPlaneswalker,
    )
}

pub(super) fn controlled_creatures<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    actor: Player,
) -> impl Iterator<Item = ObjectId> + 'a {
    controlled_permanents(s, actor)
        .map(|object| object.id)
        .filter(move |&id| continuous::types(defs, &s.state, id).contains(&CardType::Creature))
}

fn controlled_permanents(
    s: &Snapshot,
    actor: Player,
) -> impl Iterator<Item = &crate::Object> + Clone {
    s.state
        .objects
        .values()
        .filter(move |object| object.zone == Zone::Battlefield && object.controller == actor)
}

pub(super) fn choose(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    choice: &ResolutionChoice,
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let r = s.resolving.as_ref().ok_or(Error::Timing)?;
    if r.actor() != actor {
        return Err(Error::Priority);
    }
    let mut next_pending = None;
    match (r.pending.as_ref().ok_or(Error::Choice)?, choice) {
        (Pending::ChooseManaColor, ResolutionChoice::ChooseManaColor { color }) => {
            mana_payment::add_unrestricted(s, actor, Mana::from(*color), 1)?;
        }
        (Pending::DiscardHand { count, .. }, ResolutionChoice::DiscardCards { cards }) => {
            if cards.len() != *count
                || unique(cards).len() != cards.len()
                || !unique(cards).is_subset(&unique(&hand(s, actor)))
            {
                return Err(Error::Choice);
            }
            zones::move_batch(defs, s, cards, Zone::Graveyard)?;
        }
        (
            pending @ (Pending::SearchLibrary | Pending::SearchLibraryForTypes { .. }),
            ResolutionChoice::SearchLibrary { card },
        ) => {
            let searcher = r.spell.controller;
            let types = top_search_types(pending);
            if let Some(id) = *card {
                let limit = library_search::limit(defs, s, searcher);
                let library = &s.turn.as_ref().ok_or(Error::Timing)?.libraries[searcher.index()];
                let position = library
                    .iter()
                    .take(limit)
                    .position(|v| *v == id)
                    .ok_or(Error::Choice)?;
                if !matches_top_search(defs, &s.state, id, types) {
                    return Err(Error::Choice);
                }
                if let Some(beneficiary) = library_search::exile_beneficiary(defs, s, searcher) {
                    library_search::exile_found_card(defs, s, id, beneficiary)?;
                    shuffle_library(s, searcher)?;
                } else {
                    if types.is_some() {
                        s.revealed_cards.push(s.state.objects[&id].card.clone());
                    }
                    s.turn.as_mut().unwrap().libraries[searcher.index()].remove(position);
                    shuffle_library(s, searcher)?;
                    s.turn.as_mut().unwrap().libraries[searcher.index()].push_front(id);
                }
            } else if types.is_some() {
                shuffle_library(s, searcher)?;
            } else {
                return Err(Error::Choice);
            }
        }
        (
            Pending::ReturnSourceToHand { source },
            ResolutionChoice::ReturnSourceToHand { return_card },
        ) => {
            if !s
                .state
                .objects
                .get(source)
                .is_some_and(|o| o.zone == Zone::Graveyard)
            {
                return Err(Error::IllegalObject);
            }
            if *return_card {
                zones::move_object(defs, s, *source, Zone::Hand)?;
            }
        }
        (
            Pending::ReturnLinkedInstantOrSorcery { link },
            ResolutionChoice::ReturnLinkedCardToHand { card },
        ) => {
            if let Some(id) = card {
                if !linked_instants_or_sorceries(defs, &s.state, *link)
                    .any(|allowed| allowed == *id)
                {
                    return Err(Error::Choice);
                }
                zones::move_object(defs, s, *id, Zone::Hand)?;
            }
        }
        (
            Pending::MayPutGraveyardCardOnLibraryTop { target },
            ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card },
        ) => {
            if *put_card {
                zones::move_to_library_top(defs, s, *target)?;
            }
        }
        (
            Pending::MayPutCountersOnSource {
                source,
                kind,
                amount,
            },
            ResolutionChoice::PutCountersOnSource { put },
        ) => {
            if *put {
                s.state
                    .add_permanent_counters(*source, *kind, *amount)
                    .map_err(|_| Error::Capacity)?;
            }
        }
        (
            Pending::MayMillThenPutCardInHand { count, card_type },
            ResolutionChoice::MayMill { mill },
        ) => {
            if *mill {
                let count = *count;
                let card_type = *card_type;
                // Follow fresh identities into public destinations, including
                // cards exiled by replacement (CR 400.7j, 701.17c).
                let cards: Vec<_> = mills::mill(defs, s, actor, count)?
                    .into_iter()
                    .map(|milled| milled.object)
                    .filter(|&id| {
                        let object = &s.state.objects[&id];
                        object.is_card()
                            && matches!(object.zone, Zone::Graveyard | Zone::Exile)
                            && continuous::types(defs, &s.state, id).contains(&card_type)
                    })
                    .collect();
                if !cards.is_empty() {
                    next_pending = Some(Pending::PutMilledCardInHand { cards });
                }
            }
        }
        (
            Pending::PutMilledCardInHand { cards },
            ResolutionChoice::PutMilledCardInHand { card },
        ) => {
            if let Some(id) = card {
                if !cards.contains(id) {
                    return Err(Error::Choice);
                }
                // Both players saw which public card moved. Its hand identity
                // is private in the resulting observation.
                s.revealed_cards.push(s.state.objects[id].card.clone());
                zones::move_object(defs, s, *id, Zone::Hand)?;
            }
        }
        (
            Pending::ExilePlayPermission { counter },
            ResolutionChoice::ExilePlayPermission { card },
        ) => {
            permissions::grant(s, actor, *counter, *card)?;
        }
        (
            Pending::Amass {
                subtype,
                amount,
                armies,
            },
            ResolutionChoice::Amass { army },
        ) => {
            if !armies.contains(army) {
                return Err(Error::Choice);
            }
            let (subtype, amount) = (subtype.clone(), *amount);
            amass::apply(defs, s, actor, *army, &subtype, amount)?;
        }
        (
            Pending::SearchNameAndExile {
                player,
                name,
                scope,
            },
            ResolutionChoice::ExileNamed { cards },
        ) => {
            let (player, name, scope) = (*player, name.clone(), *scope);
            let searcher = r.spell.controller;
            let limit = library_search::limit_for_library(defs, s, searcher, player);
            let beneficiary = if scope == NamedSearchScope::Library {
                library_search::exile_beneficiary(defs, s, player)
            } else {
                None
            };
            named_search::choose(
                defs,
                s,
                named_search::NamedSearch {
                    player,
                    name: &name,
                    limit,
                    scope,
                },
                cards,
                beneficiary,
            )?;
            if scope == NamedSearchScope::HandAndGraveyard {
                if library_search::limit_for_library(defs, s, searcher, player) == 0 {
                    shuffle_library(s, player)?;
                } else {
                    let chooser = library_search::chooser(defs, s, searcher);
                    let r = s.resolving.as_mut().unwrap();
                    r.search_chooser = chooser;
                    r.pending = Some(Pending::SearchNameAndExile {
                        player,
                        name,
                        scope: NamedSearchScope::Library,
                    });
                    return Ok(());
                }
            }
        }
        (Pending::NameCard { source }, ResolutionChoice::NameCard { name }) => {
            if !defs.can_name_card(name) {
                return Err(Error::Choice);
            }
            entries::enter_named(defs, s, *source, name.clone())?;
        }
        (Pending::NameNonlandAndDiscard { player }, ResolutionChoice::NameCard { name }) => {
            if !defs.can_name_nonland_card(name) {
                return Err(Error::Choice);
            }
            let hand = hand(s, *player);
            s.named_card = Some(name.clone());
            s.revealed_cards
                .extend(hand.iter().map(|id| s.state.objects[id].card.clone()));
            let matches: Vec<_> = hand
                .into_iter()
                .filter(|id| {
                    let current = continuous::current(defs, &s.state, *id);
                    let key = current
                        .as_ref()
                        .map_or(s.state.objects[id].card.as_str(), |c| c.name.as_str());
                    defs.names(key).any(|candidate| candidate == name)
                })
                .collect();
            zones::move_batch(defs, s, &matches, Zone::Graveyard)?;
        }
        (
            Pending::RevealHandDiscardNonland {
                player,
                exclude_creatures,
            },
            ResolutionChoice::Discard { card },
        ) => {
            let candidates = discard_candidates(defs, s, *player, *exclude_creatures);
            match card {
                Some(id) if candidates.contains(id) => {
                    zones::move_object(defs, s, *id, Zone::Graveyard)?;
                }
                None if candidates.is_empty() => {}
                _ => return Err(Error::Choice),
            }
        }
        (
            Pending::Attach {
                equipment,
                creature,
            },
            ResolutionChoice::Attach { attach },
        ) => {
            if *attach
                && !attachments::attach(
                    defs,
                    s,
                    *equipment,
                    *creature,
                    attachments::Kind::Equipment,
                )
            {
                return Err(Error::Target);
            }
        }
        (
            Pending::AttachCreatedToken {
                equipment,
                creatures,
            },
            ResolutionChoice::AttachCreatedToken { creature },
        ) => {
            if let Some(creature) = creature {
                if !creatures.contains(creature) {
                    return Err(Error::Choice);
                }
                if !attachments::attach(
                    defs,
                    s,
                    *equipment,
                    *creature,
                    attachments::Kind::Equipment,
                ) {
                    return Err(Error::Target);
                }
            }
        }
        (
            Pending::CopyTarget {
                original,
                card,
                remaining,
                optional_chooser,
            },
            choice @ (ResolutionChoice::CopyTarget { .. }
            | ResolutionChoice::CopyDividedTargets { .. }
            | ResolutionChoice::CopyModalTargets { .. }
            | ResolutionChoice::CopyGraveyardTargets { .. }),
        ) => {
            let (original, card, remaining, optional_chooser) = (
                original.clone(),
                card.clone(),
                *remaining,
                *optional_chooser,
            );
            match choice {
                ResolutionChoice::CopyTarget { target } => {
                    stack_copy::copy_single(defs, s, actor, &original, &card, *target)?;
                }
                ResolutionChoice::CopyDividedTargets { targets } => {
                    stack_copy::place(
                        defs,
                        s,
                        actor,
                        &original,
                        &card,
                        stack_copy::NewTargets::Divided(targets),
                    )?;
                }
                ResolutionChoice::CopyModalTargets { targets } => {
                    stack_copy::place(
                        defs,
                        s,
                        actor,
                        &original,
                        &card,
                        stack_copy::NewTargets::Modal(targets),
                    )?;
                }
                ResolutionChoice::CopyGraveyardTargets { cards } => {
                    stack_copy::place(
                        defs,
                        s,
                        actor,
                        &original,
                        &card,
                        stack_copy::NewTargets::Graveyard(cards),
                    )?;
                }
                _ => unreachable!(),
            }
            if remaining > 1 {
                next_pending = Some(Pending::CopyTarget {
                    original,
                    card,
                    remaining: remaining - 1,
                    optional_chooser,
                });
            }
        }
        (
            Pending::CopyTarget {
                optional_chooser: Some(_),
                ..
            },
            ResolutionChoice::DeclineCopy,
        ) => {}
        (Pending::CastCardCopy { copy, .. }, ResolutionChoice::CastCardCopy { cast }) => {
            if let Some(cast) = cast {
                card_copy::cast(defs, s, actor, *copy, cast)?;
            }
        }
        (Pending::CastFromGraveyard, ResolutionChoice::CastFromGraveyard { cast }) => {
            if let Some(cast) = cast {
                graveyard_cast::cast(defs, s, actor, cast)?;
            }
        }
        (
            Pending::LookAtLibrary { .. } | Pending::LookAtRandomHandCard { .. },
            ResolutionChoice::AcknowledgeLook,
        ) => {}
        (Pending::RevealTop { card }, ResolutionChoice::RevealTop { reveal }) => {
            if *reveal {
                s.revealed_cards.push(s.state.objects[card].card.clone());
                if let Some((source, back)) = reveal_transform(defs, s, &r.spell, *card) {
                    s.state.set_back_face(source, back);
                }
            }
        }
        (Pending::MayRevealTopToCounterSpell { spell }, ResolutionChoice::RevealTop { reveal }) => {
            if *reveal {
                let card = s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()]
                    .front()
                    .and_then(|id| s.state.objects.get(id))
                    .ok_or(Error::Object)?;
                s.revealed_cards.push(card.card.clone());
                // The reveal is independent of whether the linked spell is still there.
                if s.stack
                    .iter()
                    .any(|item| item.object == *spell && !item.kind.is_ability())
                    && s.mana_value(defs, &s.state.objects[spell]) == s.mana_value(defs, card)
                {
                    counter_target(defs, s, Target::Object(*spell), &Effect::Counter)?;
                }
            }
        }
        (
            Pending::PayMana { .. } | Pending::SiegeCast { .. },
            ResolutionChoice::TapMana { source, mana },
        ) => {
            mana::activate(defs, s, actor, *source, *mana)?;
            // A mana ability during a requested payment does not grant priority
            // or finish the pending choice (CR 605.3a).
            return Ok(());
        }
        (
            Pending::PayMana {
                target,
                cost,
                may_copy_spell,
                if_paid,
                ..
            },
            ResolutionChoice::PayMana { payment },
        ) => {
            if let Some(payment) = payment {
                let (cost, target, may_copy_spell, if_paid) =
                    (cost.clone(), *target, *may_copy_spell, if_paid.clone());
                mana_payment::spend(defs, s, actor, &cost, payment)?;
                if may_copy_spell {
                    let (original, card) =
                        stack_copy::instant_or_sorcery(defs, s, target).ok_or(Error::Choice)?;
                    next_pending = Some(Pending::CopyTarget {
                        original: Box::new(original.clone()),
                        card: card.into(),
                        remaining: 1,
                        optional_chooser: Some(actor),
                    });
                } else if let Some(instructions) = if_paid {
                    s.resolving.as_mut().unwrap().prepend(instructions);
                }
            } else if !may_copy_spell && if_paid.is_none() {
                counter_target(defs, s, Target::Object(*target), &Effect::Counter)?;
            }
        }
        (Pending::PayLife { target, amount, .. }, ResolutionChoice::PayLife { pay }) => {
            if *pay {
                life::pay(defs, s, actor, u32::from(*amount))?;
            } else {
                counter_target(defs, s, Target::Object(*target), &Effect::Counter)?;
            }
        }
        (Pending::PayEnergy { target, amount }, ResolutionChoice::PayEnergy { pay }) => {
            if *pay {
                if s.state.player_counter(actor, PlayerCounterKind::Energy) < *amount {
                    return Err(Error::Choice);
                }
                s.state
                    .remove_player_counters(actor, PlayerCounterKind::Energy, *amount);
            } else {
                control::sacrifice(defs, s, actor, *target)?;
            }
        }
        (
            Pending::SacrificePermanent { filter, .. },
            ResolutionChoice::SacrificePermanent { permanent },
        ) => {
            if !permanent_choice_candidates(defs, s, actor, *filter).any(|id| id == *permanent) {
                return Err(Error::Choice);
            }
            control::sacrifice(defs, s, actor, *permanent)?;
        }
        (Pending::ExileCreature { .. }, ResolutionChoice::ExileCreature { creature }) => {
            if !controlled_creatures(defs, s, actor).any(|id| id == *creature) {
                return Err(Error::Choice);
            }
            // One exile event lets departure triggers see the pre-event battlefield.
            let exiled: Vec<_> = std::iter::once(*creature)
                .chain(zones::graveyard_cards(s, Some(actor)))
                .collect();
            zones::move_batch(defs, s, &exiled, Zone::Exile)?;
        }
        (
            Pending::ExileGreatestManaValuePermanent { .. },
            ResolutionChoice::ExilePermanent { permanent },
        ) => {
            if !greatest_creature_or_planeswalker_candidates(defs, s, actor)
                .any(|id| id == *permanent)
            {
                return Err(Error::Choice);
            }
            zones::move_object(defs, s, *permanent, Zone::Exile)?;
        }
        (
            Pending::MaySearchLand {
                player,
                types,
                basic_only,
                tapped,
            },
            ResolutionChoice::MaySearchLand { search: true },
        ) => {
            let player = *player;
            let types = types.clone();
            let (basic_only, tapped) = (*basic_only, *tapped);
            let chooser = library_search::chooser(defs, s, player);
            let r = s.resolving.as_mut().unwrap();
            r.search_chooser = chooser;
            r.pending = Some(Pending::SearchLand {
                types,
                basic_only,
                tapped,
                searcher: Some(player),
            });
            return Ok(());
        }
        (Pending::MaySearchLand { .. }, ResolutionChoice::MaySearchLand { search: false }) => {}
        (
            Pending::SearchLand {
                types,
                basic_only,
                tapped,
                searcher,
            },
            ResolutionChoice::SearchLand { card },
        ) => {
            let searcher = *searcher;
            if let Some(id) = card {
                let player = searcher.unwrap_or(r.spell.controller);
                let limit = library_search::limit(defs, s, player);
                let library = &s.turn.as_ref().ok_or(Error::Timing)?.libraries[player.index()];
                if !library.iter().take(limit).any(|candidate| candidate == id)
                    || !lands::matches_search(defs, &s.state, *id, types, *basic_only)
                {
                    return Err(Error::Choice);
                }
                if let Some(beneficiary) = library_search::exile_beneficiary(defs, s, player) {
                    library_search::exile_found_card(defs, s, *id, beneficiary)?;
                } else if *tapped {
                    entries::enter_tapped_and_attacking(defs, s, *id, None)?;
                } else {
                    triggers::enter_battlefield(defs, s, *id)?;
                }
            }
            if let Some(player) = searcher {
                shuffle_library(s, player)?;
            }
        }
        (Pending::HandToTop { count }, ResolutionChoice::Order { cards }) => {
            let selected = unique(cards);
            if cards.len() != *count
                || selected.len() != cards.len()
                || !selected.is_subset(&unique(&hand(s, actor)))
            {
                return Err(Error::Choice);
            }
            let mut moved = vec![];
            for id in cards {
                moved.push(zones::move_object(defs, s, *id, Zone::Library)?)
            }
            for id in moved.into_iter().rev() {
                s.turn.as_mut().unwrap().libraries[actor.index()].push_front(id)
            }
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::OrderTop,
            },
            ResolutionChoice::Order { cards: ordered },
        ) => {
            if ordered.len() != cards.len() || unique(ordered) != unique(cards) {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            for _ in 0..cards.len() {
                library.pop_front();
            }
            for id in ordered.iter().rev() {
                library.push_front(*id)
            }
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::Keep { count },
            },
            ResolutionChoice::Keep { hand, bottom },
        ) => {
            let all: Vec<_> = hand.iter().chain(bottom).copied().collect();
            if hand.len() != (*count).min(cards.len())
                || all.len() != cards.len()
                || unique(&all) != unique(cards)
            {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            for _ in 0..cards.len() {
                library.pop_front();
            }
            let hand: Vec<_> = unique(hand).into_iter().collect();
            zones::move_batch(defs, s, &hand, Zone::Hand)?;
            s.turn.as_mut().unwrap().libraries[actor.index()].extend(bottom);
        }
        (
            Pending::Look {
                cards,
                choice:
                    LookChoice::RevealAndKeepOne {
                        required_any_type,
                        excluded_types,
                    },
            },
            ResolutionChoice::RevealAndKeep { card },
        ) => {
            if let Some(id) = card
                && (!cards.contains(id)
                    || !can_reveal_and_keep(defs, s, *id, required_any_type, excluded_types))
            {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            let mut bottom: Vec<_> = library
                .drain(..cards.len())
                .filter(|id| Some(*id) != *card)
                .collect();
            if let Some(id) = card {
                s.revealed_cards.push(s.state.objects[id].card.clone());
                zones::move_object(defs, s, *id, Zone::Hand)?;
            }
            shuffle_cards(s.game_random.as_mut(), &mut bottom)?;
            s.turn.as_mut().unwrap().libraries[actor.index()].extend(bottom);
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::KeepOneAndGraveyard,
            },
            ResolutionChoice::KeepOneAndGraveyard { card, graveyard },
        ) => {
            let all: BTreeSet<_> = std::iter::once(*card)
                .chain(graveyard.iter().copied())
                .collect();
            if graveyard.len() + 1 != cards.len() || all != unique(cards) {
                return Err(Error::Choice);
            }
            s.turn.as_mut().ok_or(Error::Timing)?.libraries[actor.index()].drain(..cards.len());
            zones::move_to_hand_and_graveyard(defs, s, *card, graveyard)?;
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::Scry,
            },
            ResolutionChoice::Scry { top, bottom },
        ) => {
            let selected: BTreeSet<_> = top.iter().chain(bottom).copied().collect();
            if top.len() + bottom.len() != cards.len() || selected != unique(cards) {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            library.drain(..cards.len());
            for id in top.iter().rev() {
                library.push_front(*id);
            }
            library.extend(bottom);
        }
        (
            Pending::Look {
                cards,
                choice: look @ (LookChoice::Surveil | LookChoice::SurveilAndRecover { .. }),
            },
            ResolutionChoice::Surveil { graveyard, top },
        ) => {
            let all: Vec<_> = graveyard.iter().chain(top).copied().collect();
            if all.len() != cards.len() || unique(&all) != unique(cards) {
                return Err(Error::Choice);
            }
            let excluded_types = match look {
                LookChoice::SurveilAndRecover { excluded_types } => Some(excluded_types.clone()),
                _ => None,
            };
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            for _ in 0..cards.len() {
                library.pop_front();
            }
            let moved = zones::move_batch(defs, s, graveyard, Zone::Graveyard)?;
            for id in top.iter().rev() {
                s.turn.as_mut().unwrap().libraries[actor.index()].push_front(*id);
            }
            if let Some(excluded_types) = excluded_types {
                let recovered: Vec<_> = moved
                    .into_iter()
                    .filter(|id| {
                        let card = &s.state.objects[id];
                        card.zone == Zone::Graveyard
                            && card.owner == actor
                            && can_keep(defs, s, *id, &excluded_types)
                    })
                    .collect();
                // The destination is private, but the cards came from a public zone.
                s.revealed_cards
                    .extend(recovered.iter().map(|id| s.state.objects[id].card.clone()));
                zones::move_batch(defs, s, &recovered, Zone::Hand)?;
            }
        }
        (Pending::Shuffle, ResolutionChoice::Shuffle { shuffle }) => {
            if *shuffle {
                shuffle_library(s, actor)?;
            }
        }
        _ => return Err(Error::Choice),
    }
    if s.resolution_funding_probe {
        return Err(Error::FundingPaymentValidated);
    }
    let r = s.resolving.as_mut().unwrap();
    r.pending = next_pending;
    if r.pending.is_some() {
        Ok(())
    } else {
        advance(defs, s)
    }
}

fn top_search_types(pending: &Pending) -> Option<&BTreeSet<CardType>> {
    match pending {
        Pending::SearchLibraryForTypes { types } => Some(types),
        _ => None,
    }
}

fn matches_top_search(
    defs: &Definitions,
    state: &State,
    card: ObjectId,
    types: Option<&BTreeSet<CardType>>,
) -> bool {
    types.is_none_or(|types| !types.is_disjoint(&continuous::types(defs, state, card)))
}

pub(super) fn shuffle_library(s: &mut Snapshot, actor: Player) -> Result<(), Error> {
    let library = &mut s.turn.as_mut().ok_or(Error::Timing)?.libraries[actor.index()];
    shuffle_cards(s.game_random.as_mut(), library.make_contiguous())
}

fn shuffle_cards(mut random: Option<&mut RandomTape>, cards: &mut [ObjectId]) -> Result<(), Error> {
    for i in (1..cards.len()).rev() {
        let j = choose_index(random.as_deref_mut(), i + 1)?;
        cards.swap(i, j);
    }
    Ok(())
}

fn choose_index(random: Option<&mut RandomTape>, bound: usize) -> Result<usize, Error> {
    let random = random.ok_or_else(|| Error::Random("no tape supplied".into()))?;
    random
        .choose(bound as u64)
        .map(|index| index as usize)
        .map_err(|e| Error::Random(e.into()))
}

#[cfg(test)]
mod revealed_discard_tests {
    use super::*;

    #[test]
    fn discard_then_life_loss_is_atomic_for_either_controller() {
        let defs = Definitions::from([
            (
                "discard".into(),
                Definition::TargetedSpell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Sorcery,
                    effect: Effect::RevealHandDiscardNonland { life_loss: 2 },
                },
            ),
            (
                "nonland".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            ),
        ]);
        for actor in [Player::One, Player::Two] {
            for capacity in [false, true] {
                let mut g = Game::with_turns(
                    &defs,
                    &Setup {
                        active: actor,
                        life: [20, 20],
                        objects: vec![
                            SetupObject {
                                card: "discard".into(),
                                owner: actor,
                                zone: Zone::Hand,
                            },
                            SetupObject {
                                card: "nonland".into(),
                                owner: actor.opponent(),
                                zone: Zone::Hand,
                            },
                        ],
                    },
                )
                .unwrap();
                g.act(
                    actor,
                    &Action::Cast {
                        spell: ObjectId(1),
                        target: Target::Player(actor.opponent()),
                        payment: [0; 6],
                    },
                )
                .unwrap();
                g.act(actor, &Action::Pass).unwrap();
                g.act(actor.opponent(), &Action::Pass).unwrap();
                let pending = g.snapshot.clone();
                if capacity {
                    g.snapshot.state.next_id = u64::MAX;
                } else {
                    g.snapshot.state.life[actor.index()] = i32::MIN;
                }
                let before = g.snapshot.clone();
                let choice = Action::Resolve {
                    choice: ResolutionChoice::Discard {
                        card: Some(ObjectId(2)),
                    },
                };
                assert_eq!(g.act(actor, &choice), Err(Error::Capacity));
                assert_eq!(g.snapshot, before);
                g.snapshot = pending;
                g.act(actor, &choice).unwrap();
                assert_eq!(g.snapshot.state.life[actor.index()], 18);
                assert_eq!(g.snapshot.state.life[actor.opponent().index()], 20);
            }
        }
    }

    #[test]
    fn shared_discard_effect_preserves_ability_source_and_never_moves_it_to_graveyard() {
        let defs = Definitions::from([
            ("source".into(), Definition::BasicLand { mana: Mana::Black }),
            (
                "nonland".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![],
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
                        card: "source".into(),
                        owner: Player::One,
                        zone: Zone::Battlefield,
                    },
                    SetupObject {
                        card: "nonland".into(),
                        owner: Player::Two,
                        zone: Zone::Hand,
                    },
                ],
            },
        )
        .unwrap();
        g.snapshot.stack.push(Spell {
            cost_choice: None,
            object: ObjectId(1),
            controller: Player::One,
            kind: SpellKind::TargetedAbility {
                source: ObjectId(1),
                source_card: "source".into(),
                target: Target::Player(Player::Two),
                effect: Effect::RevealHandDiscardNonland { life_loss: 2 },
            },
        });
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        g.act(
            Player::One,
            &Action::Resolve {
                choice: ResolutionChoice::Discard {
                    card: Some(ObjectId(2)),
                },
            },
        )
        .unwrap();
        assert_eq!(
            g.snapshot.state.objects[&ObjectId(1)].zone,
            Zone::Battlefield
        );
        assert_eq!(g.snapshot.state.life, [18, 20]);
    }
}

#[cfg(test)]
mod nonbasic_damage_tests {
    use super::*;
    #[test]
    fn counts_current_controller_and_rolls_back_a_damage_overflow() {
        let defs = Definitions::from([
            (
                "Dual Fixture".into(),
                Definition::TypedLand {
                    types: [BasicLandType::Island, BasicLandType::Mountain].into(),
                    life_for_untapped: None,
                },
            ),
            (
                "Damage Fixture".into(),
                Definition::Spell {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0; 6],
                        generic: 0,
                        any_color: false,
                    },
                    timing: SpellTiming::Instant,
                    instructions: vec![Instruction::DamageEachPlayerForNonbasicLands {
                        amount_per_land: 2,
                    }],
                },
            ),
        ]);
        let input = Setup {
            active: Player::One,
            life: [5, 5],
            objects: vec![
                SetupObject {
                    card: "Damage Fixture".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "Dual Fixture".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Dual Fixture".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
            ],
        };
        let mut g = Game::with_turns(&defs, &input).unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(2))
            .unwrap()
            .controller = Player::Two;
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(3))
            .unwrap()
            .controller = Player::Two;
        g.act(
            Player::One,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(g.observe(Player::One).state.life, [5, 1]);
        // Exercise numeric failure after the first player's damage was applied.
        // The outer action transaction must restore the stack, life and priority.
        let mut g = Game::with_turns(&defs, &input).unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(3))
            .unwrap()
            .controller = Player::Two;
        g.act(
            Player::One,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.snapshot.state.life[1] = i32::MIN;
        let before = g.snapshot.clone();
        assert_eq!(g.act(Player::Two, &Action::Pass), Err(Error::Capacity));
        assert_eq!(g.snapshot, before);
    }
}

/// Separate core prompt until P03 adds the shared host Siege choice contract.
pub(super) fn siege_prompt(defs: &Definitions, s: &Snapshot) -> Option<SiegeCastPrompt> {
    let r = s.resolving.as_ref()?;
    let Pending::SiegeCast { card, back_face } = r.pending.as_ref()? else {
        return None;
    };
    let o = s.state.objects.get(card)?;
    if o.zone != Zone::Exile {
        return None;
    }
    let actor = r.actor();
    let cost = spell_costs::for_alternate_characteristics(
        defs,
        s,
        actor,
        *card,
        spell_costs::AlternateCharacteristics::Back(back_face),
    )
    .ok()?
    .apply(&ManaCost::default())
    .ok()?;
    let mana_sources = mana_payment::sources(defs, s, actor);
    let scope = if defs[back_face].card_types().contains(&CardType::Creature) {
        mana_payment::Scope::Unrestricted
    } else {
        mana_payment::Scope::NoncreatureSpell
    };
    Some(SiegeCastPrompt {
        actor,
        card: *card,
        front_face: o.card.clone(),
        back_face: back_face.clone(),
        cost,
        available: scope.available(s, actor),
        mana_sources,
    })
}
pub(super) fn choose_siege(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    cast: bool,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let r = s.resolving.as_ref().ok_or(Error::Choice)?;
    if r.actor() != actor {
        return Err(Error::Priority);
    }
    let Some(Pending::SiegeCast { card, back_face }) = r.pending.as_ref() else {
        return Err(Error::Choice);
    };
    let (card, back_face) = (*card, back_face.clone());
    if cast {
        siege::cast(defs, s, actor, card, &back_face, payment)?;
    } else if *payment != [0; 6] {
        return Err(Error::Payment);
    }
    if s.resolution_funding_probe {
        return Err(Error::FundingPaymentValidated);
    }
    s.resolving.as_mut().unwrap().pending = None;
    advance(defs, s)
}
