//! Authoritative rules state, transactional decisions, turns and combat.
//! Definitions represent supported mechanics, not a claim of full scoped decks.
mod amass;
mod zones;
pub use zones::{
    DamageEvent, DamageShieldAllocation, GraveyardReplacement, HandMoveOrigin, ReplacementEvent,
    ReplacementId, ReplacementOption, ReplacementPlayer, ReplacementPrompt, ZoneCost,
};
mod artifacts;
pub use artifacts::{
    ArtifactAbility, ArtifactActivationPrompt, ArtifactReturnPrompt, ArtifactReturnSource,
    ExileLink, GraveyardExileSource, SameGraveyardTargets,
};
mod channel;
pub use channel::{ChannelAbility, ChannelActivationPrompt, ChannelEffect};
mod ninjutsu;
pub use ninjutsu::NinjutsuPrompt;
mod sacrifice;
pub use sacrifice::{SacrificeAbility, SacrificeActivationOption, SacrificeActivationPrompt};
mod casting;
mod countering;
mod damageable;
#[cfg(feature = "qualification")]
mod qualification;
mod siege;
pub use damageable::pay_loyalty_cost;
pub use siege::{BattleState, SiegeCastPrompt};
mod targeting;
pub use targeting::{TargetingGrant, TargetingRestriction, WardCost};
mod tiered;
pub use tiered::{TieredCastPrompt, TieredMode, TieredOption};
mod split;
pub use split::{SplitCastOption, SplitCastPrompt};
mod definitions;
mod destruction;
mod prevention;
pub use destruction::{CounterSweepFilter, RegenerationShield};
pub use prevention::{DamagePrevention, DamageReplacement, DamageReplacementKind};
mod life;
mod permissions;
mod phase_triggers;
mod prohibitions;
pub use definitions::{BattlefieldWatchers, Definitions};
pub use permissions::ExilePlayPermission;
pub use phase_triggers::{PhaseAbility, PhaseEvent, PhaseWatcher};
mod legends;
pub use legends::LegendPrompt;
mod library_search;
pub use library_search::SearchPlayer;
mod mana;
mod mana_payment;
mod named;
mod named_search;
mod spell_costs;
pub use mana::{ManaAbility, ManaActivationCost, ManaPrompt};
pub use named::{
    NamedCardRestriction, nonmana_activation_restricted, spell_cost_with_restrictions,
};
pub use spell_costs::{GenericCostChange, SpellCostModifiers, SpellCostPlayer, XCost};
mod divided;
pub use divided::{DamageAllocation, DividedDamagePrompt};
mod characteristics;
pub mod continuous;
pub mod layers;
use characteristics::creature_stats;
pub use characteristics::{
    Condition, ConditionalCreatureEffect, CreatureAbilities, DamageAmount, ObjectFaces,
};
mod classes;
mod loyalty;
pub use loyalty::{LoyaltyAbility, VariableLoyaltyAction, VariableLoyaltyEffect};
mod combat;
mod combat_triggers;
mod radiation;
pub use combat_triggers::{AttackDebuff, CombatDamageAmount, CombatDamagePlayerAbility};
pub use radiation::PlayerTriggeredAbility;
mod control;
mod crew;
pub use crew::{CrewCandidate, CrewPrompt, CrewSource};
mod convoke;
mod creature_payment;
mod deaths;
mod delve;
mod devour;
mod draws;
mod escape;
mod mills;
pub use convoke::{ConvokeCandidate, ConvokePrompt};
pub use deaths::{DeathSubject, DeathWatcher};
pub use delve::{DelveCandidate, DelvePrompt};
pub use devour::DevourPrompt;
pub use escape::{EscapeCandidate, EscapePrompt};
pub use mills::{MillAbility, MillPlayer, MillSourceZone, MillWatcher};
mod entries;
pub use draws::{DrawPlayer, DrawReplacement, DrawWatcher};
mod attachments;
mod equipment;
mod graveyard_cast;
pub use attachments::Enchant;
pub use casting::{
    AdditionalPayment, AlternativeCost, AlternativePayment, AlternativePrompt, CastCostChoice,
    CastPayment, Color, DiscardOrLifePrompt, KickerPrompt,
};
pub use classes::{ClassLevel, ClassLevelPrompt};
pub use entries::{EntryController, EntryWatcher, TokenCreationReplacement};
mod creature_types;
pub use creature_types::CREATURE_TYPES;
pub use equipment::{EquipPrompt, FortifyPrompt};
pub use mana_payment::{ManaPaymentPrompt, ManaUse};
mod lands;
pub use lands::{
    ActivationPrompt, BasicLandType, LandActivationCost, LandTypeCount, TapAbility,
    TapAbilityPrompt,
};
mod opening;
mod payments;
pub use payments::HYBRID_COLORS;
mod phyrexian;
pub use phyrexian::{PhyrexianPayment, PhyrexianPrompt};
mod card_copy;
pub use card_copy::{CardCopyCastPrompt, CardCopyOptions, CardCopyZone, ResolutionCastOptions};
pub use graveyard_cast::{GraveyardCastOption, SpellGraveyardExile};
mod permanent_copy;
mod replicate;
mod resolution;
mod stack_copy;
pub use permanent_copy::{PermanentCopyAdditions, PermanentCopyEffect, PermanentCopyProvenance};
pub use replicate::{ReplicatePrompt, total_cost as replicate_total_cost};
mod triggers;
mod turns;
use crate::{ObjectId, Observation, Player, State, Zone};
pub use combat::{
    Attack, AttackPrompt, Block, BlockPrompt, Combat, DamageAssignment, DamagePortion,
    DamagePrompt, DamageSource, Keyword,
};
pub use named_search::NamedSearchScope;
pub use opening::{OpeningPrompt, OpeningSetup, OpeningStage, OpeningView};
pub use resolution::{
    Instruction, LookChoice, ModeCopyTarget, ResolutionChoice, ResolutionPrompt, ResolutionView,
    SacrificeFilter, SpellTiming,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub use triggers::{
    CastAbility, CastFilter, CastTrigger, DelayedTrigger, EntryTrigger, PermanentGraveyardTrigger,
    StaticAbility, TriggerPrompt, TriggerTargetPrompt, TriggeredAbility,
};
pub use turns::{DiscardPrompt, Step, TurnEffect, TurnPrompt, TurnSchedule, TurnView};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Mana {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
}
impl Mana {
    /// Index into a mana pool or the fixed symbols of a mana cost.
    pub fn index(self) -> usize {
        match self {
            Self::White => 0,
            Self::Blue => 1,
            Self::Black => 2,
            Self::Red => 3,
            Self::Green => 4,
            Self::Colorless => 5,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct ManaCost {
    /// Ordinary two-colored hybrid counts in HYBRID_COLORS order.
    #[serde(default, skip_serializing_if = "payments::no_hybrid")]
    pub hybrid: [u16; 10],
    pub required: [u16; 6],
    pub generic: u16,
    /// Ordinary colored Phyrexian symbols in W/U/B/R/G order, separate from
    /// non-Phyrexian required mana. Hybrid Phyrexian symbols are not modeled.
    #[serde(default, skip_serializing_if = "phyrexian::no_symbols")]
    pub phyrexian: [u16; 5],
    /// A spending permission for this total, separate from its printed symbols.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_color: bool,
}
impl ManaCost {
    pub fn is_zero(&self) -> bool {
        self.generic == 0 && self.required == [0; 6] && !self.has_phyrexian() && !self.has_hybrid()
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    /// Put copies of a target instant or sorcery spell directly onto the stack.
    CopyInstantOrSorcery {
        count: u16,
        may_choose_new_targets: bool,
    },
    /// Put copies of a supported activated or triggered ability onto the stack.
    CopyAbility {
        count: u16,
        may_choose_new_targets: bool,
    },
    /// Copy a supported instant or sorcery card and offer to cast it during resolution.
    CopyCardAndMayCast {
        zone: CardCopyZone,
        without_mana_cost: bool,
    },
    /// This ability's source becomes a copy of another supported permanent.
    CopyPermanentToSource {
        template_type: Option<CardType>,
    },
    ChangeCharacteristics {
        target_type: Option<CardType>,
        changes: Vec<layers::Change>,
        duration: continuous::Duration,
    },
    TargetPlayerSacrifices {
        filter: SacrificeFilter,
    },
    MillTargetThenDraw {
        mill: usize,
        draw: usize,
    },
    MillTargetAndExileOpponentsGraveyards {
        count: usize,
    },
    TargetPlayerDiscard {
        count: usize,
    },
    TargetOpponentDiscard {
        count: usize,
    },
    LookAndDelayedDraw {
        look: usize,
        draw: usize,
    },
    LookAtRandomHandCardAndDelayedDraw {
        draw: usize,
    },
    ExileTargetGraveyard,
    ReturnArtifactsOwnedByTarget,
    TargetOpponentExilesCreatureAndGraveyard,
    /// The targeted opponent chooses among their highest-mana-value creatures or planeswalkers.
    TargetOpponentExilesGreatestManaValuePermanent,
    ExileGraveyardCard,
    ExileLinkedGraveyardCard {
        link: ExileLink,
    },
    /// A targeted source ability; control changes preserve battlefield identity.
    GainControlOfSource,
    GiveControlOfPermanent,
    ExileNonartifactCreaturesAndDamageCaster {
        amount: u16,
    },
    /// Gain control of a battlefield permanent indefinitely. Any listed type qualifies.
    GainControlOfPermanent {
        types: BTreeSet<CardType>,
        untap: bool,
    },
    TapArtifactOrCreatureAndStun {
        counters: u16,
    },
    TapCreatureAndStun {
        counters: u16,
    },
    DamageThen {
        amount: u16,
        instructions: Vec<Instruction>,
    },
    /// Target a non-basic-land card in a graveyard; search its owner's zones.
    SearchGraveyardCardName,
    DestroyCreatureByManaValue {
        maximum: u32,
        revolt_maximum: u32,
    },
    /// The creature's mana value cannot exceed its controller's graveyard size.
    DestroyCreatureByControllerGraveyardSize,
    /// Destroy a permanent with any of these current types, optionally limited by mana value.
    DestroyNonlandPermanentWithManaValueAtMost {
        maximum: u32,
    },
    DestroyPermanentWithTypes {
        types: BTreeSet<CardType>,
        maximum_mana_value: Option<u32>,
    },
    /// Destroy an opposing permanent of any listed type, then lose life equal to its mana value.
    DestroyColoredCreatureOrPlaneswalker {
        color: Color,
        life_loss_for_planeswalker_subtype: String,
        life_loss: u32,
    },
    DestroyOpponentPermanentAndLoseLife {
        types: BTreeSet<CardType>,
    },
    DestroyNonOutlawCreature,
    RevealHandDiscardNonland {
        life_loss: u16,
    },
    RevealOpponentHandDiscardNoncreatureNonland,
    /// Choose a nonland Oracle name, then reveal the target player's hand and discard every match.
    NameNonlandAndDiscard,
    ExchangeControlOrSacrificeSource,
    /// Exchange the source with an opponent's creature. On success, gain energy
    /// and sacrifice that creature unless its mana value is paid in energy.
    ExchangeControlForEnergy {
        amount: u32,
    },
    ReanimateCreatureAndLoseLife,
    ReturnOwnGraveyardCreatureToBattlefield {
        maximum_mana_value: u32,
    },
    ReturnGraveyardSpell,
    GrantManaFlashback,
    ReturnOwnGraveyardSpellWithMana {
        color: Color,
    },
    /// Target an instant or sorcery card in the ability controller's graveyard.
    MayPutOwnGraveyardSpellOnLibraryTop,
    ReturnLegendaryCreature,
    PutCreatureOnLibraryTop,
    Equip,
    Fortify,
    Enchant,
    Damage {
        amount: u16,
    },
    /// A modal spell deals the same damage to each of its chosen targets.
    DrainPlayer {
        amount: u16,
    },
    DamagePlayerByHandSize,
    DamageEachTarget {
        amount: u16,
        maximum_targets: usize,
    },
    /// An untargeted modal effect.
    DrawThenDiscard {
        draw: usize,
        discard: usize,
    },
    SurveilThenDraw {
        surveil: usize,
        draw: usize,
    },
    LookKeepOneAndGraveyard {
        count: usize,
    },
    DamageEachCreatureAndPlaneswalker {
        amount: u16,
    },
    DestroyArtifactsWithManaValueAtMost {
        maximum: u32,
    },
    EachOpponentSacrifices {
        filter: SacrificeFilter,
    },
    /// Damage to a creature or planeswalker; players and battles are excluded.
    DamageToCreatureOrPlaneswalker {
        amount: DamageAmount,
    },
    Counter,
    CounterNoncreatureAndExile,
    /// The spell's mana value cannot exceed its controller's graveyard size.
    CounterSpellByControllerGraveyardSize,
    CounterSpellAndCreateToken {
        types: BTreeSet<CardType>,
        token: String,
    },
    CounterSpellWithManaValueAtMost {
        maximum: u32,
    },
    CounterSpellWithManaValue {
        value: u32,
    },
    CounterCreatureSpellByStats {
        maximum: i32,
    },
    /// Spell of this color required at announcement and again at resolution.
    CounterSpellOfColor {
        color: Color,
    },
    /// Colored permanent required at announcement and again at resolution.
    DestroyPermanentOfColor {
        color: Color,
    },
    CounterIfColor {
        color: Color,
    },
    DestroyIfColor {
        color: Color,
    },
    DestroyArtifact,
    DestroyArtifactOrEnchantmentAndGrantLife {
        amount: u16,
    },
    DestroyOpponentArtifactOrEnchantment,
    DestroyArtifactOrEnchantment,
    DestroyCreatureOrEnchantment {
        life_if_enchantment: u16,
    },
    /// Target an opposing artifact, enchantment, or nonbasic land.
    /// Its controller may search for a land with any basic land type.
    DestroyOpponentPermanentThenMaySearchBasicLand,
    DestroyCreatureOrPlaneswalkerThenMaySearchBasicLandTapped,
    DestroyOpponentArtifactOrLandThenMaySearchBasicLandTappedAndDraw,
    DestroyOpponentPermanentThenMaySearchLand,
    DivideDamageAmongCreaturesAndPlaneswalkers {
        amount: u16,
    },
    DamageCreature {
        amount: u16,
    },
    CounterAbility,
    CounterTriggeredOrColorless,
    DestroyNonbasicLand,
    DestroyPermanent {
        can_regenerate: bool,
    },
    DestroyCreatureNotOfColor {
        color: Color,
        can_regenerate: bool,
    },
    RegeneratePermanent,
    ReplaceDamageUntilEndOfTurn {
        kind: DamageReplacementKind,
    },
    ExilePermanentOfAnyColor {
        colors: BTreeSet<Color>,
    },
    ExileArtifactEnchantmentOrLargeCreature {
        minimum_power: i32,
    },
    ExileCreatureThenMaySearchBasicLand,
    ExileCreatureAndGainLife,
    ReturnPermanentWithTypes {
        types: BTreeSet<CardType>,
    },
    ReturnNonlandPermanent,
    ReturnOpponentNonlandPermanent,
    ReturnOpponentCreature,
    /// The recipient chosen as an additional cost is inherited by spell copies.
    ReturnOpponentNonlandPermanentWithGift {
        recipient: Player,
        tapped_token: String,
    },
    ReturnOpponentSpellOrNonlandPermanent,
    ReturnNonlandPermanentAndDrawIfControlled,
    CounterUnlessPay {
        amount: u16,
    },
    CounterUnlessPayWithTargetDiscount {
        amount: u16,
        color: Color,
        discount: u16,
    },
    CounterInstantOrSorceryUnlessPay {
        amount: u16,
    },
    CounterNoncreatureUnlessPay {
        amount: u16,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CardType {
    Artifact,
    Battle,
    Creature,
    Enchantment,
    Instant,
    Kindred,
    Land,
    Planeswalker,
    Sorcery,
}
impl CardType {
    fn is_permanent(self) -> bool {
        matches!(
            self,
            Self::Artifact
                | Self::Battle
                | Self::Creature
                | Self::Enchantment
                | Self::Land
                | Self::Planeswalker
        )
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stats {
    Fixed {
        power: i16,
        toughness: i16,
    },
    GraveyardCardTypes {
        power_offset: i16,
        toughness_offset: i16,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        controller_only: bool,
    },
    ExiledWithSource,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Target {
    Player(Player),
    Object(ObjectId),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatureState {
    pub object: ObjectId,
    pub power: i32,
    pub toughness: i32,
    pub damage: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Definition {
    Vehicle {
        cost: ManaCost,
        stats: Stats,
        crew: u16,
        ability: Option<ArtifactAbility>,
    },
    /// A real planeswalker permanent. Loyalty abilities are registered separately.
    Planeswalker {
        cost: ManaCost,
        loyalty: u16,
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        static_abilities: BTreeSet<StaticAbility>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subtype: Option<String>,
    },
    /// The noncastable back face of a physical transforming card.
    PlaneswalkerBackFace {
        front_face: String,
        loyalty: u16,
        subtype: String,
    },
    /// A noncastable creature face of a physical transforming card.
    CreatureBackFace {
        front_face: String,
        stats: Stats,
        keywords: BTreeSet<Keyword>,
    },
    /// An untyped battle (not a substitute for a Siege card).
    NonSiegeBattle {
        cost: ManaCost,
        defense: u16,
    },
    /// A Siege front face with an explicitly registered transformed back face.
    Siege {
        cost: ManaCost,
        defense: u16,
        back_face: String,
        enter_triggers: Vec<TriggeredAbility>,
    },
    ManaLand {
        ability: ManaAbility,
    },
    ArtifactLand {
        ability: ManaAbility,
    },
    TappedManaLand {
        ability: ManaAbility,
    },
    /// The playable land face of a modal double-faced card with a spell front.
    ModalLandFace {
        front_face: String,
        mana: Mana,
        life_for_untapped: u16,
    },
    /// A nonbasic land with a printed mana ability and a mana-paid tap ability.
    UtilityLand {
        mana: Mana,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        untapped_with: Option<BTreeSet<BasicLandType>>,
        tap_ability: TapAbility,
    },
    Enchantment {
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        static_abilities: BTreeSet<StaticAbility>,
        cost: ManaCost,
        enter_triggers: Vec<TriggeredAbility>,
        cast_triggers: Vec<CastTrigger>,
    },
    ReplicateSpell {
        cost: ManaCost,
        timing: SpellTiming,
        effect: Effect,
        replicate: ManaCost,
    },
    /// Damage divided among creature targets, chosen before costs are paid.
    DividedCreatureDamage {
        cost: ManaCost,
        timing: SpellTiming,
        amount: u16,
        minimum_targets: u16,
        alternative: Option<AlternativeCost>,
    },
    ModalSpell {
        cost: ManaCost,
        timing: SpellTiming,
        modes: Vec<Effect>,
    },
    /// Choose one mode, or any number of distinct modes if the condition holds.
    ModalSpellWithCondition {
        cost: ManaCost,
        timing: SpellTiming,
        modes: Vec<Effect>,
        condition: ModeCondition,
    },
    /// Choose one untargeted mode with a fixed additional generic mana cost.
    TieredSpell {
        cost: ManaCost,
        timing: SpellTiming,
        modes: Vec<TieredMode>,
    },
    /// One physical instant/sorcery split card (CR 709.2, 709.4).
    SplitSpell {
        halves: [String; 2],
        cost: ManaCost,
        types: BTreeSet<CardType>,
    },
    /// Stack characteristics only. This entry cannot be used as a physical card.
    SplitSpellHalf {
        card: String,
        cost: ManaCost,
        timing: SpellTiming,
        instructions: Vec<Instruction>,
    },
    Class {
        cost: ManaCost,
        enter_triggers: Vec<TriggeredAbility>,
        levels: Vec<ClassLevel>,
    },
    /// A targeted enchantment spell that enters attached to a permanent.
    Aura {
        cost: ManaCost,
        enchant: Enchant,
    },
    Fortification {
        cost: ManaCost,
        fortify_cost: ManaCost,
    },
    Equipment {
        cost: ManaCost,
        equip_cost: ManaCost,
        power: i16,
        toughness: i16,
        keywords: BTreeSet<Keyword>,
        cast_triggers: Vec<CastTrigger>,
    },
    TokenCreature {
        /// Additional printed types, such as Artifact or Enchantment.
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        additional_types: BTreeSet<CardType>,
        stats: Stats,
        colors: BTreeSet<Color>,
        subtypes: BTreeSet<String>,
        keywords: BTreeSet<Keyword>,
        abilities: CreatureAbilities,
    },
    TokenArtifact {
        subtypes: BTreeSet<String>,
    },
    TargetedSpell {
        cost: ManaCost,
        timing: SpellTiming,
        effect: Effect,
    },
    /// A targeted spell with a required choice between discarding a card and paying life.
    TargetedSpellWithDiscardOrLife {
        cost: ManaCost,
        timing: SpellTiming,
        effect: Effect,
        life: u16,
    },
    /// A single optional mana kicker cost selects the targeting and effect for this cast.
    TargetedKickerSpell {
        cost: ManaCost,
        timing: SpellTiming,
        effect: Effect,
        kicker: ManaCost,
        kicked_effect: Effect,
    },
    /// Bounce an opposing creature, or an opposing nonland permanent if a token was promised.
    GiftBounceSpell {
        cost: ManaCost,
        timing: SpellTiming,
        tapped_token: String,
    },
    /// A targeted instant or sorcery with one printed instance of storm.
    StormSpell {
        cost: ManaCost,
        timing: SpellTiming,
        instructions: Vec<Instruction>,
    },
    TargetedStormSpell {
        cost: ManaCost,
        timing: SpellTiming,
        effect: Effect,
    },
    Artifact {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana_ability: Option<ManaAbility>,
        #[serde(default)]
        enter_triggers: Vec<TriggeredAbility>,
        #[serde(default)]
        static_abilities: BTreeSet<StaticAbility>,
        ability: Option<ArtifactAbility>,
    },
    /// An artifact with one player-chosen {X} in addition to its fixed cost.
    VariableArtifact {
        cost: ManaCost,
        static_abilities: BTreeSet<StaticAbility>,
    },
    TriggeredLand {
        types: BTreeSet<BasicLandType>,
        enters_tapped: bool,
        enter_triggers: Vec<TriggeredAbility>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        enters_tapped_unless: Option<LandTypeCount>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        untapped_triggers: Vec<EntryTrigger>,
    },
    AlternativeInstant {
        cost: ManaCost,
        effect: Effect,
        alternative: AlternativeCost,
    },
    TargetedSpellWithAlternative {
        cost: ManaCost,
        timing: SpellTiming,
        effect: Effect,
        alternative: AlternativeCost,
    },
    /// A nonbasic land with a mana ability and a targeted activated ability.
    ActivatedLand {
        cost: LandActivationCost,
        mana: Mana,
        effect: Effect,
    },
    FetchLand {
        types: BTreeSet<BasicLandType>,
    },
    BasicFetchLand,
    /// A nonbasic land with intrinsic mana from its basic land types.
    TypedLand {
        types: BTreeSet<BasicLandType>,
        /// If present, the land enters tapped unless its controller pays this much life.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        life_for_untapped: Option<u16>,
    },
    /// A nonbasic land creature with no mana cost and mana from its basic land types.
    CreatureLand {
        types: BTreeSet<BasicLandType>,
        stats: Stats,
    },
    BasicLand {
        mana: Mana,
    },
    Instant {
        cost: ManaCost,
        effect: Effect,
    },
    Spell {
        cost: ManaCost,
        timing: SpellTiming,
        instructions: Vec<Instruction>,
    },
    AlternativeSpell {
        cost: ManaCost,
        timing: SpellTiming,
        instructions: Vec<Instruction>,
        alternative: AlternativeCost,
    },
    /// An untargeted spell with one player-chosen {X} in addition to its fixed cost.
    VariableSpell {
        cost: ManaCost,
        timing: SpellTiming,
        instructions: Vec<Instruction>,
    },
    /// An untargeted spell with a mandatory additional cost of X life.
    SpellWithLifeCostX {
        cost: ManaCost,
        timing: SpellTiming,
        instructions: Vec<Instruction>,
    },
    CreatureFixture {
        stats: Stats,
    },
    Creature {
        /// Additional printed types, such as Artifact or Enchantment.
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        additional_types: BTreeSet<CardType>,
        #[serde(default)]
        abilities: CreatureAbilities,
        cost: ManaCost,
        stats: Stats,
        keywords: BTreeSet<Keyword>,
    },
    /// Metadata only for out-of-pool reference fixtures; cannot be cast.
    GraveyardFixture {
        types: Vec<CardType>,
    },
    /// Characteristics only for a scenario card. It has no cast or play action.
    CardFixture {
        types: Vec<CardType>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupObject {
    pub card: String,
    pub owner: Player,
    pub zone: Zone,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeCondition {
    PermanentCardsInGraveyard { minimum: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeSelection {
    pub index: usize,
    pub targets: Vec<Target>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnouncedMode {
    pub index: usize,
    pub effect: Effect,
    pub targets: Vec<Target>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    pub active: Player,
    pub life: [i32; 2],
    pub objects: Vec<SetupObject>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spell {
    pub object: ObjectId,
    pub controller: Player,
    pub kind: SpellKind,
    /// An announced cost choice inherited by copies. Replicate count is in the kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_choice: Option<CastCostChoice>,
}
impl Spell {
    pub fn announced_x(&self) -> Option<u16> {
        match self.kind {
            SpellKind::Instructions { x, .. } => x,
            SpellKind::VariableCreature { x, .. } | SpellKind::VariableArtifact { x, .. } => {
                Some(x)
            }
            SpellKind::TargetedAbility {
                effect: Effect::TapArtifactOrCreatureAndStun { counters },
                ..
            } => Some(counters),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellKind {
    /// Inherent player abilities have a stack identity but no source object.
    PlayerTrigger {
        ability: PlayerTriggeredAbility,
    },
    ReplicatedTargeted {
        target: Target,
        effect: Effect,
        replicate_count: u16,
    },
    DividedCreatureDamage {
        assignments: Vec<DamageAllocation>,
    },
    Modal {
        mode: usize,
        target: Target,
        effect: Effect,
    },
    ModalInstructions {
        mode: usize,
        instructions: Vec<Instruction>,
    },
    ModalDamage {
        mode: usize,
        targets: Vec<Target>,
        amount: u16,
    },
    Modes {
        modes: Vec<AnnouncedMode>,
    },
    Tiered {
        mode: usize,
        name: String,
        instructions: Vec<Instruction>,
    },
    PendingTargetedTrigger {
        source: ObjectId,
        source_card: String,
        effect: Effect,
    },
    TargetedTrigger {
        source: ObjectId,
        source_card: String,
        target: Option<Target>,
        effect: Effect,
    },
    TriggeredAbility {
        source: ObjectId,
        source_card: String,
        instructions: Vec<Instruction>,
    },
    TargetedAbility {
        source: ObjectId,
        source_card: String,
        target: Target,
        effect: Effect,
    },
    LinkedGraveyardExile {
        source_card: String,
        link: ExileLink,
        cards: Vec<ObjectId>,
    },
    Ability {
        source: ObjectId,
        source_card: String,
        instructions: Vec<Instruction>,
    },
    Targeted {
        target: Target,
        effect: Effect,
    },
    Creature,
    VariableCreature {
        x: u16,
        /// Total units of mana consumed by the successful cast transaction.
        mana_spent: u32,
    },
    VariableArtifact {
        x: u16,
        /// Distinct colors consumed by the successful cast transaction.
        colors_spent: BTreeSet<Color>,
    },
    Permanent,
    Instructions {
        instructions: Vec<Instruction>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<u16>,
    },
}
impl SpellKind {
    fn is_permanent_spell(&self) -> bool {
        matches!(
            self,
            Self::Creature
                | Self::VariableCreature { .. }
                | Self::VariableArtifact { .. }
                | Self::Permanent
        )
    }

    fn source(&self) -> Option<ObjectId> {
        match self {
            Self::PendingTargetedTrigger { source, .. }
            | Self::TargetedTrigger { source, .. }
            | Self::Ability { source, .. }
            | Self::TriggeredAbility { source, .. }
            | Self::TargetedAbility { source, .. } => Some(*source),
            Self::LinkedGraveyardExile { link, .. } => Some(link.source),
            _ => None,
        }
    }
    pub fn is_triggered_ability(&self) -> bool {
        matches!(
            self,
            Self::PlayerTrigger { .. }
                | Self::PendingTargetedTrigger { .. }
                | Self::TargetedTrigger { .. }
                | Self::TriggeredAbility { .. }
        )
    }
    pub fn is_ability(&self) -> bool {
        matches!(
            self,
            Self::PlayerTrigger { .. }
                | Self::PendingTargetedTrigger { .. }
                | Self::TargetedTrigger { .. }
                | Self::Ability { .. }
                | Self::TargetedAbility { .. }
                | Self::LinkedGraveyardExile { .. }
                | Self::TriggeredAbility { .. }
        )
    }
}
/// A command-zone object with no card or permanent characteristics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emblem {
    pub object: ObjectId,
    /// The player who owns and controls this emblem.
    pub player: Player,
    pub ability: EmblemAbility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmblemAbility {
    NoMaximumHandSize,
    DrawOnSpellCast,
    NinjaAnthem,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Progress {
    Active,
    BeginningCombat,
    Winner(Player),
    Draw,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SettledPassKey {
    eval_stamp: continuous::EvalStamp,
    active: Player,
    life: [i32; 2],
    failed_draw: [bool; 2],
    has_turn: bool,
    damage_hash: u64,
    battle_protectors_hash: u64,
}
#[derive(Debug, Clone, Default)]
struct SettledPassCache(Option<SettledPassKey>);
impl PartialEq for SettledPassCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for SettledPassCache {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attack_debuffs: Vec<AttackDebuff>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    emblems: Vec<Emblem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    damage_prevention: Vec<DamagePrevention>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    damage_replacements: Vec<DamageReplacement>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    departed_damage_sources: BTreeMap<ObjectId, prevention::Source>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    regeneration_shields: Vec<RegenerationShield>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    loyalty_used: BTreeSet<ObjectId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    exile_triggers_used: BTreeSet<ObjectId>,
    /// Public cast-time colors per caster; independent of later object identity/control.
    #[serde(default)]
    cast_colors_this_turn: [BTreeSet<Color>; 2],
    /// Present when a definition checks whether a player has cast a spell this game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cast_spell_this_game: Option<[bool; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    battle_protectors: BTreeMap<ObjectId, Player>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    uncounterable_players: BTreeSet<Player>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    next_spell_uncounterable: BTreeSet<Player>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    revealed_cards: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    named_card: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    targeting_grants: Vec<TargetingGrant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    devour: Option<devour::Pending>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    exile_play_permissions: Vec<ExilePlayPermission>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    found_card_play_permissions: BTreeMap<ObjectId, Player>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    adventure_permissions: BTreeMap<ObjectId, Player>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    spell_graveyard_exile: BTreeMap<ObjectId, SpellGraveyardExile>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    mana_flashback: BTreeSet<ObjectId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    flashback_spells: BTreeSet<ObjectId>,
    /// Creatures that have not been controlled since their controller's most recent turn began.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    tap_unready: BTreeSet<ObjectId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replacement: Option<zones::Pending>,
    #[serde(skip)]
    zone_decisions: std::collections::VecDeque<zones::Decision>,
    #[serde(skip)]
    mana_payment: Option<mana_payment::Funding>,
    #[serde(skip)]
    resolution_funding_probe: bool,
    #[serde(skip)]
    settled_pass: SettledPassCache,
    state: State,
    active: Player,
    mana: [[u16; 6]; 2],
    #[serde(default, skip_serializing_if = "mana_payment::empty_pools")]
    noncreature_spell_mana: [[u16; 6]; 2],
    stack: Vec<Spell>,
    waiting_triggers: Vec<Spell>,
    ordered_triggers: std::collections::VecDeque<Spell>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    next_trigger_batch: Vec<Spell>,
    delayed_triggers: Vec<DelayedTrigger>,
    passes: u8,
    damage: BTreeMap<ObjectId, u32>,
    progress: Progress,
    turn: Option<turns::TurnState>,
    deathtouch_damage: BTreeSet<ObjectId>,
    opening: Option<opening::OpeningState>,
    game_random: Option<crate::RandomTape>,
    resolving: Option<resolution::Resolution>,
    failed_draw: [bool; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    legends: Option<legends::Pending>,
}
impl Snapshot {
    fn compute_settled_pass_key(&self, defs: &Definitions) -> SettledPassKey {
        const FNV_OFFSET: u64 = 0xcbf29ce484222325;
        const FNV_PRIME: u64 = 0x100000001b3;
        let mut damage_hash = FNV_OFFSET ^ (self.damage.len() as u64);
        for (&id, &amount) in &self.damage {
            damage_hash = (damage_hash ^ id.0).wrapping_mul(FNV_PRIME);
            damage_hash = (damage_hash ^ u64::from(amount)).wrapping_mul(FNV_PRIME);
        }
        let mut battle_protectors_hash = FNV_OFFSET ^ (self.battle_protectors.len() as u64);
        for (&id, &player) in &self.battle_protectors {
            battle_protectors_hash = (battle_protectors_hash ^ id.0).wrapping_mul(FNV_PRIME);
            battle_protectors_hash =
                (battle_protectors_hash ^ (player.index() as u64)).wrapping_mul(FNV_PRIME);
        }
        SettledPassKey {
            eval_stamp: self.state.eval_stamp(defs),
            active: self.active,
            life: self.state.life,
            failed_draw: self.failed_draw,
            has_turn: self.turn.is_some(),
            damage_hash,
            battle_protectors_hash,
        }
    }

    pub(super) fn mark_settled_pass(&mut self, defs: &Definitions) {
        self.settled_pass = SettledPassCache(Some(self.compute_settled_pass_key(defs)));
    }

    pub(super) fn clear_settled_pass(&mut self) {
        self.settled_pass = SettledPassCache(None);
    }

    pub(super) fn maybe_mark_settled_pass(&mut self, defs: &Definitions) {
        if self.progress == Progress::Active
            && self.replacement.is_none()
            && self.devour.is_none()
            && self.legends.is_none()
            && self.opening.is_none()
            && self.resolving.is_none()
            && self.waiting_triggers.is_empty()
            && self.ordered_triggers.is_empty()
            && self.next_trigger_batch.is_empty()
            && self.deathtouch_damage.is_empty()
            && self.departed_damage_sources.is_empty()
            && self
                .turn
                .as_ref()
                .is_none_or(|t| t.pending.is_none() && t.combat.attackers.is_empty() && t.combat.blockers.is_empty())
        {
            self.mark_settled_pass(defs);
        } else {
            self.clear_settled_pass();
        }
    }

    pub(super) fn is_settled_for_first_pass(&self, defs: &Definitions) -> bool {
        let Some(saved) = self.settled_pass.0 else {
            return false;
        };
        self.deathtouch_damage.is_empty()
            && self.departed_damage_sources.is_empty()
            && self.next_trigger_batch.is_empty()
            && self
                .turn
                .as_ref()
                .is_none_or(|t| t.combat.attackers.is_empty() && t.combat.blockers.is_empty())
            && saved == self.compute_settled_pass_key(defs)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    /// Public graveyard cards granted flashback equal to their mana cost this turn.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub mana_flashback: BTreeSet<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attack_debuffs: Vec<AttackDebuff>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emblems: Vec<Emblem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_prevention: Vec<DamagePrevention>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_replacements: Vec<DamageReplacement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regeneration_shields: Vec<RegenerationShield>,
    /// Current characteristics visible to this viewer, never opponent hidden zones.
    #[serde(default)]
    pub characteristics: BTreeMap<ObjectId, layers::Characteristics>,
    /// Mana values for the same objects as `characteristics`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mana_values: BTreeMap<ObjectId, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub loyalty_used: BTreeSet<ObjectId>,
    /// Union of public spell colors at cast time, indexed by casting player.
    #[serde(default)]
    pub cast_colors_this_turn: [BTreeSet<Color>; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub battles: Vec<BattleState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub siege_cast: Option<SiegeCastPrompt>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub transformed_fronts: BTreeMap<ObjectId, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub adventure_fronts: BTreeMap<ObjectId, String>,
    /// Players whose controlled spells currently cannot be countered.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub uncounterable_players: BTreeSet<Player>,
    /// Players whose next spell cast this turn cannot be countered.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub next_spell_uncounterable: BTreeSet<Player>,
    /// Stack identities protected individually, independent of their controllers.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub uncounterable_spells: BTreeSet<ObjectId>,
    /// Card names publicly revealed by the most recent decision.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revealed_cards: Vec<String>,
    /// Card name publicly chosen by the most recent decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named_card: Option<String>,
    /// Public active targeting restrictions, including printed permanent abilities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targeting_restrictions: Vec<TargetingGrant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exile_play_permissions: Vec<ExilePlayPermission>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub found_card_play_permissions: BTreeMap<ObjectId, Player>,
    /// Normal casts permitted from exile after the named card's Adventure resolved.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub adventure_permissions: BTreeMap<ObjectId, Player>,
    /// Stack identities marked for exile instead of going to their owners' graveyards.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub spell_graveyard_exile: BTreeMap<ObjectId, SpellGraveyardExile>,
    #[serde(default)]
    pub permanent_left_battlefield_this_turn: [bool; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_card_restrictions: Vec<NamedCardRestriction>,
    /// Fixed generic modifiers applicable to spells cast by this viewer.
    #[serde(default, skip_serializing_if = "SpellCostModifiers::is_empty")]
    pub spell_cost_modifiers: SpellCostModifiers,
    /// Public reveal during a resolving choice. Past knowledge belongs in the
    /// decision history; this does not expose future draws or private looks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revealed_hand: Vec<crate::PublicObject>,
    pub delayed_triggers: Vec<DelayedTrigger>,
    pub state: Observation,
    pub mana: [[u16; 6]; 2],
    #[serde(default, skip_serializing_if = "mana_payment::empty_pools")]
    pub noncreature_spell_mana: [[u16; 6]; 2],
    pub stack: Vec<Spell>,
    pub creatures: Vec<CreatureState>,
    pub progress: Progress,
    pub turn: Option<TurnView>,
    pub opening: Option<OpeningView>,
    pub resolving: Option<ResolutionView>,
}
impl View {
    pub fn spell_is_uncounterable(&self, id: ObjectId) -> bool {
        self.uncounterable_spells.contains(&id)
            || self.stack.iter().any(|item| {
                item.object == id
                    && !item.kind.is_ability()
                    && self.uncounterable_players.contains(&item.controller)
            })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Announce the enclosed action, lock its mana cost, then fund and pay it.
    PayWithManaAbilities {
        action: Box<Action>,
        abilities: Vec<ManaUse>,
    },
    ActivateLoyalty {
        source: ObjectId,
        ability: usize,
        target: Option<Target>,
    },
    ActivateLoyaltyWithX {
        source: ObjectId,
        ability: usize,
        target: Target,
        x: u16,
    },
    /// The momentary optional cast during a Siege defeat trigger's resolution.
    ResolveSiege {
        cast: bool,
        payment: [u16; 6],
    },
    BeginOnBattlefield {
        card: Option<ObjectId>,
    },
    ChooseReplacement {
        effect: ReplacementId,
    },
    ConfirmReplacement {
        effect: ReplacementId,
        accept: bool,
    },
    /// Choose a public battlefield template, or decline the selected copy effect.
    ChooseEntryCopy {
        template: Option<ObjectId>,
    },
    ChooseCreatureType {
        creature_type: String,
    },
    AllocateDamageShield {
        amounts: Vec<u32>,
    },
    /// Explicit alternative plus additional mana, through the shared casting path.
    CastPaid {
        spell: ObjectId,
        target: Target,
        payment: CastPayment,
    },
    CastWithGift {
        spell: ObjectId,
        recipient: Player,
        target: Target,
        payment: CastPayment,
    },
    CastKicked {
        spell: ObjectId,
        target: Target,
        payment: [u16; 6],
    },
    KeepLegend {
        object: ObjectId,
    },
    CastReplicate {
        spell: ObjectId,
        target: Target,
        times: u16,
        payment: [u16; 6],
    },
    CastDividedDamage {
        spell: ObjectId,
        assignments: Vec<DamageAllocation>,
        payment: CastPayment,
    },
    CastMode {
        spell: ObjectId,
        mode: usize,
        target: Target,
        payment: [u16; 6],
    },
    CastModeWithTargets {
        spell: ObjectId,
        mode: usize,
        targets: Vec<Target>,
        payment: [u16; 6],
    },
    CastModes {
        spell: ObjectId,
        modes: Vec<ModeSelection>,
        payment: [u16; 6],
    },
    CastTiered {
        spell: ObjectId,
        mode: usize,
        payment: [u16; 6],
    },
    CastSplit {
        spell: ObjectId,
        half: String,
        payment: [u16; 6],
    },
    GainClassLevel {
        source: ObjectId,
        payment: [u16; 6],
    },
    ChooseTriggerDamage {
        ability: ObjectId,
        assignments: Vec<DamageAllocation>,
    },
    ChooseTriggerTarget {
        ability: ObjectId,
        target: Option<Target>,
    },
    Equip {
        source: ObjectId,
        target: ObjectId,
        payment: [u16; 6],
    },
    Fortify {
        source: ObjectId,
        target: ObjectId,
        payment: [u16; 6],
    },
    ActivateArtifact {
        source: ObjectId,
        target: Player,
    },
    ActivateArtifactExile {
        source: ObjectId,
        card: ObjectId,
    },
    ActivateArtifactExileCards {
        source: ObjectId,
        cards: Vec<ObjectId>,
    },
    Crew {
        source: ObjectId,
        creatures: Vec<ObjectId>,
    },
    ActivateArtifactReturn {
        source: ObjectId,
        payment: [u16; 6],
    },
    ActivateSacrifice {
        source: ObjectId,
        sacrifice: ObjectId,
        payment: [u16; 6],
    },
    ActivateSacrificeOption {
        source: ObjectId,
        ability: usize,
        sacrifice: ObjectId,
        payment: [u16; 6],
    },
    ActivateChannel {
        source: ObjectId,
        target: Option<Target>,
        payment: [u16; 6],
    },
    ActivateNinjutsu {
        source: ObjectId,
        attacker: ObjectId,
        payment: [u16; 6],
    },
    OrderTriggers {
        abilities: Vec<ObjectId>,
    },
    CastAlternative {
        spell: ObjectId,
        target: Target,
        alternative: AlternativePayment,
    },
    ActivateLand {
        source: ObjectId,
        target: Target,
    },
    ActivateTapAbility {
        source: ObjectId,
        payment: [u16; 6],
    },
    ActivateFetch {
        source: ObjectId,
    },
    /// Legacy action name: activate a supported permanent's mana ability.
    TapLand {
        source: ObjectId,
        mana: Mana,
    },
    /// An untargeted spell, including an untargeted Adventure.
    CastSpell {
        spell: ObjectId,
        payment: [u16; 6],
    },
    /// An untargeted spell with an explicit cost choice.
    CastSpellPaid {
        spell: ObjectId,
        payment: CastPayment,
    },
    CastSpellWithX {
        spell: ObjectId,
        x: u16,
        payment: [u16; 6],
    },
    Resolve {
        choice: ResolutionChoice,
    },
    Mulligan {
        take: bool,
    },
    Bottom {
        cards: Vec<ObjectId>,
    },
    TapForMana {
        source: ObjectId,
    },
    Cast {
        spell: ObjectId,
        target: Target,
        payment: [u16; 6],
    },
    CastCreature {
        spell: ObjectId,
        payment: [u16; 6],
    },
    CastCreatureWithDelve {
        spell: ObjectId,
        exile: Vec<ObjectId>,
        payment: [u16; 6],
    },
    CastCreatureWithConvoke {
        spell: ObjectId,
        creatures: Vec<ObjectId>,
        exile: Vec<ObjectId>,
    },
    CastCreatureWithEscape {
        spell: ObjectId,
        exile: Vec<ObjectId>,
        payment: [u16; 6],
    },
    PlayLand {
        land: ObjectId,
    },
    DeclareAttacks {
        attacks: Vec<Attack>,
    },
    DeclareAttackers {
        attackers: Vec<ObjectId>,
    },
    DeclareBlockers {
        blocks: Vec<Block>,
    },
    AssignCombatDamage {
        assignments: Vec<DamageAssignment>,
    },
    Discard {
        cards: Vec<ObjectId>,
    },
    Pass,
}
/// First choose a source or spell. Targets and payment are requested separately;
/// the engine never builds a Cartesian product of complete casting actions.
/// This describes the implemented scenario slice, not all Magic actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorityPrompt {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loyalty_actions: Vec<Action>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variable_loyalty: Vec<VariableLoyaltyAction>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sacrifice_ability_sources: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_sources: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ninjutsu_sources: Vec<ObjectId>,
    pub class_sources: Vec<ObjectId>,
    pub equip_sources: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fortify_sources: Vec<ObjectId>,
    pub artifact_ability_sources: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub graveyard_exile_sources: Vec<GraveyardExileSource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crew_sources: Vec<CrewSource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifact_return_sources: Vec<ArtifactReturnSource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tap_ability_sources: Vec<ObjectId>,
    pub actor: Player,
    pub mana_sources: Vec<ObjectId>,
    #[serde(default)]
    pub fetch_sources: Vec<ObjectId>,
    #[serde(default)]
    pub targeted_ability_sources: Vec<ObjectId>,
    /// Casts payable from the current pool. Mana abilities may be used first.
    pub spells: Vec<ObjectId>,
    #[serde(default)]
    pub modal_spells: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tiered_spells: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub split_spells: Vec<ObjectId>,
    #[serde(default)]
    pub divided_damage_spells: Vec<ObjectId>,
    pub creature_spells: Vec<ObjectId>,
    /// Creature spells cast normally from the graveyard using an origin permission.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub graveyard_creature_casts: BTreeSet<ObjectId>,
    pub untargeted_spells: Vec<ObjectId>,
    /// Announced Adventure names for the corresponding targeted or untargeted spells.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub adventure_spells: BTreeMap<ObjectId, String>,
    pub lands: Vec<ObjectId>,
    /// Land plays that use a different face from the physical card's front.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub land_faces: BTreeMap<ObjectId, String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastPrompt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Box<GiftPrompt>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kicker: Option<Box<KickerPrompt>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discard_or_life: Option<DiscardOrLifePrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adventure: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phyrexian: Option<PhyrexianPrompt>,
    #[serde(default, skip_serializing_if = "ManaCost::is_zero")]
    pub alternative_mana: ManaCost,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replicate: Option<ReplicatePrompt>,
    pub mana_payable: bool,
    pub alternative: Option<AlternativePrompt>,
    pub actor: Player,
    pub spell: ObjectId,
    /// Targets for the cast without an optional additional cost.
    pub targets: Vec<Target>,
    #[serde(default, skip_serializing_if = "TargetCount::is_one")]
    pub target_count: TargetCount,
    pub cost: ManaCost,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_costs: Vec<(Target, ManaCost)>,
    pub available: [u16; 6],
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftPrompt {
    pub recipient: Player,
    pub tapped_token: String,
    pub targets: Vec<Target>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetCount {
    pub minimum: usize,
    pub maximum: usize,
}
impl Default for TargetCount {
    fn default() -> Self {
        Self {
            minimum: 1,
            maximum: 1,
        }
    }
}
impl TargetCount {
    fn is_one(&self) -> bool {
        *self == Self::default()
    }

    pub fn allows(self, count: usize) -> bool {
        (self.minimum..=self.maximum).contains(&count)
    }
}
impl CastPrompt {
    pub fn cost_for_target(&self, target: Target) -> &ManaCost {
        self.target_costs
            .iter()
            .find_map(|(candidate, cost)| (*candidate == target).then_some(cost))
            .unwrap_or(&self.cost)
    }

    pub fn has_targets(&self) -> bool {
        !self.targets.is_empty()
            || self.gift.as_ref().is_some_and(|p| !p.targets.is_empty())
            || self.kicker.as_ref().is_some_and(|p| !p.targets.is_empty())
    }

    pub fn targeted_action(
        &self,
        target: Target,
        recipient: Option<Player>,
        payment: CastPayment,
    ) -> Action {
        let spell = self.spell;
        if let Some(recipient) = recipient {
            return Action::CastWithGift {
                spell,
                recipient,
                target,
                payment,
            };
        }
        match payment {
            CastPayment::Mana(payment) => Action::Cast {
                spell,
                target,
                payment,
            },
            CastPayment::Alternative(alternative) => Action::CastAlternative {
                spell,
                target,
                alternative,
            },
            payment => Action::CastPaid {
                spell,
                target,
                payment,
            },
        }
    }

    pub fn mode_action(
        &self,
        mode: usize,
        targets: &[Target],
        payment: [u16; 6],
    ) -> Option<Action> {
        if !self.target_count.allows(targets.len()) {
            return None;
        }
        Some(if self.target_count.is_one() {
            Action::CastMode {
                spell: self.spell,
                mode,
                target: targets[0],
                payment,
            }
        } else {
            Action::CastModeWithTargets {
                spell: self.spell,
                mode,
                targets: targets.to_vec(),
                payment,
            }
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeOption {
    pub index: usize,
    pub effect: Effect,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModalPrompt {
    pub actor: Player,
    pub spell: ObjectId,
    pub modes: Vec<ModeOption>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiple: Option<MultipleModes>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultipleModes {
    pub maximum: usize,
    pub cost: ManaCost,
    pub available: [u16; 6],
    pub targets: BTreeMap<usize, ModeTargets>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeTargets {
    pub candidates: Vec<Target>,
    pub count: TargetCount,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostPrompt {
    pub actor: Player,
    pub spell: ObjectId,
    pub cost: ManaCost,
    pub available: [u16; 6],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adventure: Option<String>,
    /// If present, choose X before payment. `cost` is the mana total at X = 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<XCost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convoke: Option<ConvokePrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delve: Option<DelvePrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape: Option<EscapePrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<AlternativeCastOption>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlternativeCastOption {
    pub choice: AlternativePrompt,
    /// Total mana due with this alternative, including applicable modifiers.
    pub cost: ManaCost,
}
pub type CreatureCastPrompt = CostPrompt;
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[doc(hidden)]
    #[error("mana payment preview")]
    ManaPaymentPreview(Box<ManaPaymentPrompt>),
    #[doc(hidden)]
    #[error("staged resolution payment validated")]
    FundingPaymentValidated,
    #[doc(hidden)]
    #[error("funding replacement effect choice required")]
    FundingReplacementRequired(Box<ReplacementPrompt>),
    #[error("devour entry choice required")]
    DevourRequired(Box<DevourPrompt>),
    #[error("replacement effect choice required")]
    ReplacementRequired(Box<ReplacementPrompt>),
    #[error("unsupported scenario definition or setup: {0}")]
    Unsupported(String),
    #[error("actor does not have priority")]
    Priority,
    #[error("scenario has reached a boundary or game outcome")]
    Finished,
    #[error("unknown or stale object identity")]
    Object,
    #[error("object cannot be used for this action")]
    IllegalObject,
    #[error("invalid or insufficient mana payment")]
    Payment,
    #[error("illegal target")]
    Target,
    #[error("invalid spell mode")]
    Mode,
    #[error("state capacity exceeded")]
    Capacity,
    #[error("a turn-based decision is required before priority actions")]
    PendingDecision,
    #[error("action is not allowed at this time")]
    Timing,
    #[error("illegal turn-based decision")]
    Choice,
    #[error("invalid or exhausted game random-outcome tape: {0}")]
    Random(String),
}
/// Immutable definitions are supplied by mtg-cards; decisions stay in-process.
pub struct Game<'a> {
    definitions: &'a Definitions,
    snapshot: Snapshot,
}
impl<'a> Game<'a> {
    pub fn new(definitions: &'a Definitions, setup: &Setup) -> Result<Self, Error> {
        siege::validate_definitions(definitions)?;
        if let Some(card) = definitions.invalid_linked_back_face() {
            return Err(Error::Unsupported(format!(
                "invalid linked back face: {card}"
            )));
        }
        if let Some(card) = definitions.invalid_modal_land_face() {
            return Err(Error::Unsupported(format!(
                "invalid modal land face: {card}"
            )));
        }
        if let Some(card) = definitions.invalid_adventure() {
            return Err(Error::Unsupported(format!("invalid Adventure for {card}")));
        }
        if let Some(card) = split::invalid_definition(definitions) {
            return Err(Error::Unsupported(format!("invalid split spell: {card}")));
        }
        if setup.life.iter().any(|life| *life <= 0) {
            return Err(Error::Unsupported("initial life must be positive".into()));
        }
        let mut state = State {
            life: setup.life,
            priority: setup.active,
            ..State::default()
        };
        for entry in &setup.objects {
            if !definitions.contains_key(&entry.card) || definitions.is_adventure_spell(&entry.card)
            {
                return Err(Error::Unsupported(entry.card.clone()));
            }
            if matches!(
                definitions[&entry.card],
                Definition::PlaneswalkerBackFace { .. }
                    | Definition::CreatureBackFace { .. }
                    | Definition::ModalLandFace { .. }
            ) {
                return Err(Error::Unsupported(
                    "setup requires the physical front face".into(),
                ));
            }
            if matches!(definitions[&entry.card], Definition::SplitSpellHalf { .. }) {
                return Err(Error::Unsupported(
                    "setup requires the physical card".into(),
                ));
            }
            if entry.zone == Zone::Stack {
                return Err(Error::Unsupported(
                    "initial stack objects require spell context".into(),
                ));
            }
            if entry.zone == Zone::Battlefield
                && matches!(definitions[&entry.card], Definition::Aura { .. })
            {
                return Err(Error::Unsupported(
                    "initial Auras require an attachment; cast the Aura in the scenario".into(),
                ));
            }
            if entry.zone == Zone::Battlefield && definitions[&entry.card].chooses_card_name() {
                return Err(Error::Unsupported("initial named permanents require an entry choice; cast the card in the scenario".into()));
            }
            if entry.zone == Zone::Battlefield
                && !matches!(
                    definitions[&entry.card],
                    Definition::BasicLand { .. }
                        | Definition::Planeswalker { .. }
                        | Definition::NonSiegeBattle { .. }
                        | Definition::Siege { .. }
                        | Definition::TokenCreature { .. }
                        | Definition::TokenArtifact { .. }
                        | Definition::Enchantment { .. }
                        | Definition::Class { .. }
                        | Definition::Equipment { .. }
                        | Definition::Fortification { .. }
                        | Definition::Artifact { .. }
                        | Definition::VariableArtifact { .. }
                        | Definition::Vehicle { .. }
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
                        | Definition::CreatureFixture { .. }
                        | Definition::Creature { .. }
                )
            {
                return Err(Error::Unsupported("nonpermanent on battlefield".into()));
            }
            if matches!(
                definitions[&entry.card],
                Definition::GraveyardFixture { .. }
            ) && entry.zone != Zone::Graveyard
            {
                return Err(Error::Unsupported(
                    "fixture-only card must stay in graveyard".into(),
                ));
            }
            let token = definitions[&entry.card].is_token();
            if token && entry.zone != Zone::Battlefield {
                return Err(Error::Unsupported(
                    "token fixture must start on battlefield".into(),
                ));
            }
            let id = state
                .insert(entry.card.clone(), entry.owner, entry.zone)
                .map_err(|_| Error::Capacity)?;
            state.objects.get_mut(&id).unwrap().token = token;
            if entry.zone == Zone::Battlefield {
                damageable::initialize(definitions, &mut state, id)?;
            }
        }
        let mut game = Self {
            definitions,
            snapshot: Snapshot {
                attack_debuffs: vec![],
                emblems: vec![],
                damage_prevention: vec![],
                damage_replacements: vec![],
                departed_damage_sources: BTreeMap::new(),
                regeneration_shields: vec![],
                loyalty_used: BTreeSet::new(),
                exile_triggers_used: BTreeSet::new(),
                battle_protectors: BTreeMap::new(),
                targeting_grants: vec![],
                cast_colors_this_turn: Default::default(),
                cast_spell_this_game: definitions
                    .tracks_first_spell_of_game()
                    .then_some([false; 2]),
                uncounterable_players: BTreeSet::new(),
                next_spell_uncounterable: BTreeSet::new(),
                revealed_cards: vec![],
                devour: None,
                exile_play_permissions: vec![],
                found_card_play_permissions: BTreeMap::new(),
                adventure_permissions: Default::default(),
                spell_graveyard_exile: Default::default(),
                mana_flashback: Default::default(),
                flashback_spells: Default::default(),
                named_card: None,
                tap_unready: BTreeSet::new(),
                replacement: None,
                zone_decisions: Default::default(),
                mana_payment: None,
                resolution_funding_probe: false,
                settled_pass: SettledPassCache(None),
                state,
                active: setup.active,
                mana: [[0; 6]; 2],
                noncreature_spell_mana: [[0; 6]; 2],
                stack: vec![],
                waiting_triggers: vec![],
                ordered_triggers: Default::default(),
                next_trigger_batch: vec![],
                delayed_triggers: vec![],
                passes: 0,
                damage: BTreeMap::new(),
                progress: Progress::Active,
                turn: None,
                deathtouch_damage: BTreeSet::new(),
                opening: None,
                game_random: None,
                resolving: None,
                failed_draw: [false; 2],
                legends: None,
            },
        };
        siege::initialize_setup(game.definitions, &mut game.snapshot);
        state_based_actions(game.definitions, &mut game.snapshot)?;
        game.snapshot.maybe_mark_settled_pass(game.definitions);
        Ok(game)
    }
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }
    pub fn object_faces(&self, id: ObjectId) -> Option<ObjectFaces<'_>> {
        self.snapshot.state.object_faces(id)
    }
    pub fn observe(&self, actor: Player) -> View {
        let state = &self.snapshot.state;
        let characteristics = continuous::visible(self.definitions, state, actor);
        let targeting_restrictions =
            targeting::visible(self.definitions, &self.snapshot, &characteristics);
        let mana_values = characteristics
            .keys()
            .map(|&id| {
                (
                    id,
                    self.snapshot
                        .mana_value(self.definitions, &state.objects[&id]),
                )
            })
            .collect();
        let creatures = characteristics
            .iter()
            .filter_map(|(&id, value)| {
                (value.zone == Zone::Battlefield)
                    .then_some(value.stats)
                    .flatten()
                    .map(|(power, toughness)| CreatureState {
                        object: id,
                        power,
                        toughness,
                        damage: *self.snapshot.damage.get(&id).unwrap_or(&0),
                    })
            })
            .collect();
        View {
            mana_flashback: self.snapshot.mana_flashback.clone(),
            attack_debuffs: self.snapshot.attack_debuffs.clone(),
            emblems: self.snapshot.emblems.clone(),
            damage_prevention: self.snapshot.damage_prevention.clone(),
            damage_replacements: self.snapshot.damage_replacements.clone(),
            regeneration_shields: self.snapshot.regeneration_shields.clone(),
            characteristics,
            mana_values,
            loyalty_used: self.snapshot.loyalty_used.clone(),
            battles: siege::visible(self.definitions, &self.snapshot),
            siege_cast: resolution::siege_prompt(self.definitions, &self.snapshot),
            transformed_fronts: (*state.transformed_fronts).clone(),
            adventure_fronts: (*state.adventure_fronts).clone(),
            targeting_restrictions,
            cast_colors_this_turn: self.snapshot.cast_colors_this_turn.clone(),
            uncounterable_players: countering::protected_players(self.definitions, &self.snapshot),
            next_spell_uncounterable: self.snapshot.next_spell_uncounterable.clone(),
            uncounterable_spells: countering::protected_spells(self.definitions, &self.snapshot),
            revealed_cards: self.snapshot.revealed_cards.clone(),
            named_card: self.snapshot.named_card.clone(),
            exile_play_permissions: self.snapshot.exile_play_permissions.clone(),
            found_card_play_permissions: self.snapshot.found_card_play_permissions.clone(),
            adventure_permissions: self.snapshot.adventure_permissions.clone(),
            spell_graveyard_exile: self.snapshot.spell_graveyard_exile.clone(),
            permanent_left_battlefield_this_turn: self
                .snapshot
                .state
                .permanent_left_battlefield_this_turn,
            named_card_restrictions: named::restrictions(self.definitions, &self.snapshot),
            spell_cost_modifiers: spell_costs::modifiers(self.definitions, &self.snapshot, actor),
            revealed_hand: resolution::revealed_hand(self.definitions, &self.snapshot, actor),
            delayed_triggers: self.snapshot.delayed_triggers.clone(),
            state: self.snapshot.state.observe(actor),
            mana: self.snapshot.mana,
            noncreature_spell_mana: self.snapshot.noncreature_spell_mana,
            stack: self.snapshot.stack.clone(),
            creatures,
            progress: self.snapshot.progress.clone(),
            turn: self
                .snapshot
                .turn
                .as_ref()
                .filter(|_| self.snapshot.opening.is_none())
                .map(|turn| turn.view(self.snapshot.active)),
            opening: self.snapshot.opening.as_ref().map(|o| o.view()),
            resolving: self.snapshot.resolving.as_ref().map(|r| {
                let mut view = r.view();
                if let Some(p) = &self.snapshot.devour {
                    view.decision_actor = p.prompt.actor;
                }
                view
            }),
        }
    }
    /// Prompts reveal only the priority player's hand and public objects.
    /// A stale prompt is never authorization: `act` revalidates the entire action.
    pub fn priority_prompt(&self, actor: Player) -> Result<PriorityPrompt, Error> {
        self.priority_prompt_for_payment(actor, false)
    }

    /// Include supported announcements that still need funding.
    pub fn priority_prompt_for_payment(
        &self,
        actor: Player,
        staged: bool,
    ) -> Result<PriorityPrompt, Error> {
        self.require_priority(actor)?;
        let (loyalty_actions, variable_loyalty) =
            loyalty::actions(self.definitions, &self.snapshot, actor);
        let mut prompt = PriorityPrompt {
            loyalty_actions,
            variable_loyalty,
            sacrifice_ability_sources: vec![],
            channel_sources: vec![],
            ninjutsu_sources: vec![],
            class_sources: vec![],
            equip_sources: vec![],
            fortify_sources: vec![],
            artifact_ability_sources: vec![],
            graveyard_exile_sources: vec![],
            crew_sources: vec![],
            artifact_return_sources: vec![],
            tap_ability_sources: vec![],
            actor,
            mana_sources: vec![],
            fetch_sources: vec![],
            targeted_ability_sources: vec![],
            spells: vec![],
            modal_spells: vec![],
            tiered_spells: vec![],
            split_spells: vec![],
            divided_damage_spells: vec![],
            creature_spells: vec![],
            graveyard_creature_casts: BTreeSet::new(),
            untargeted_spells: vec![],
            adventure_spells: BTreeMap::new(),
            lands: vec![],
            land_faces: BTreeMap::new(),
        };
        let has_exile_permissions = !self.snapshot.exile_play_permissions.is_empty()
            || !self.snapshot.found_card_play_permissions.is_empty()
            || !self.snapshot.adventure_permissions.is_empty();
        for (&id, object) in self.snapshot.state.objects.iter() {
            match object.zone {
                Zone::Library | Zone::Stack => continue,
                Zone::Battlefield => {
                    if object.controller != actor {
                        continue;
                    }
                    let def = &self.definitions[&object.card];
                    if (self.definitions.sacrifice_ability(&object.card).is_some()
                        || !self.definitions.sacrifice_abilities(&object.card).is_empty())
                        && self
                            .sacrifice_activation_prompt_for_payment(actor, id, staged)
                            .is_ok()
                    {
                        prompt.sacrifice_ability_sources.push(id);
                    }
                    if matches!(def, Definition::Class { .. })
                        && self
                            .class_level_prompt_for_payment(actor, id, staged)
                            .is_ok()
                    {
                        prompt.class_sources.push(id);
                    }
                    if matches!(def, Definition::Equipment { .. })
                        && self.has_equip_target(actor, id, staged)
                    {
                        prompt.equip_sources.push(id);
                    }
                    if matches!(def, Definition::Fortification { .. })
                        && self.has_fortify_target(actor, id, staged)
                    {
                        prompt.fortify_sources.push(id);
                    }
                    if matches!(def, Definition::Vehicle { .. })
                        && let Ok(crew) = self.crew_prompt(actor, id)
                        && crew.can_pay()
                    {
                        prompt
                            .crew_sources
                            .push(crew.source_option(self.definitions, &self.snapshot));
                    }
                    if !object.tapped
                        && matches!(
                            def,
                            Definition::Artifact { .. }
                                | Definition::VariableArtifact { .. }
                                | Definition::Vehicle { .. }
                                | Definition::Planeswalker { .. }
                                | Definition::NonSiegeBattle { .. }
                                | Definition::Siege { .. }
                                | Definition::Enchantment { .. }
                                | Definition::Class { .. }
                                | Definition::Equipment { .. }
                                | Definition::Fortification { .. }
                        )
                    {
                        let face_def = self.snapshot.state.faces(object).definition(self.definitions);
                        if matches!(
                            face_def,
                            Definition::Artifact {
                                ability: Some(_),
                                ..
                            } | Definition::Vehicle {
                                ability: Some(_),
                                ..
                            }
                        ) && let Ok(activation) = self.artifact_activation_prompt(actor, id)
                        {
                            let has_targets = activation.has_targets();
                            if activation.same_graveyard.is_some() {
                                prompt.graveyard_exile_sources.push(GraveyardExileSource {
                                    source: id,
                                    has_targets,
                                });
                            } else if has_targets {
                                prompt.artifact_ability_sources.push(id);
                            }
                        }
                        if matches!(
                            def,
                            Definition::Artifact {
                                ability: Some(ArtifactAbility::LinkedExile { .. }),
                                ..
                            }
                        ) && let Ok(activation) =
                            self.artifact_return_prompt_for_payment(actor, id, staged)
                        {
                            prompt.artifact_return_sources.push(ArtifactReturnSource {
                                source: id,
                                creature_count: activation.creatures.len(),
                            });
                        }
                    }
                    if !object.tapped
                        && matches!(def, Definition::ActivatedLand { .. })
                        && self.has_activation_target(actor, id)
                    {
                        prompt.targeted_ability_sources.push(id);
                    }
                    if !object.tapped && self.mana_prompt(actor, id).is_ok() {
                        prompt.mana_sources.push(id);
                    }
                    if !object.tapped
                        && self
                            .snapshot
                            .state
                            .faces(object)
                            .definition(self.definitions)
                            .tap_ability()
                            .is_some()
                        && self
                            .tap_ability_prompt_for_payment(actor, id, staged)
                            .is_ok()
                    {
                        prompt.tap_ability_sources.push(id);
                    }
                    if matches!(def, Definition::FetchLand { .. } | Definition::BasicFetchLand)
                        && lands::fetch_definition(self.definitions, &self.snapshot, actor, id)
                            .is_ok()
                    {
                        prompt.fetch_sources.push(id);
                    }
                    continue;
                }
                Zone::Hand => {
                    if object.owner != actor {
                        continue;
                    }
                }
                Zone::Graveyard => {
                    if object.owner != actor || !object.is_card() {
                        continue;
                    }
                    let def = &self.definitions[&object.card];
                    let has_gy_cast = self.snapshot.mana_flashback.contains(&id)
                        || self.definitions.has_flashback_sacrifice(&object.card)
                        || matches!(
                            def,
                            Definition::AlternativeInstant {
                                alternative: AlternativeCost::FlashbackSacrificeLand { .. },
                                ..
                            }
                        )
                        || def.static_abilities().is_some_and(|abilities| {
                            abilities.contains(&StaticAbility::CastFromOwnGraveyard)
                                || abilities
                                    .iter()
                                    .any(|a| matches!(a, StaticAbility::Escape { .. }))
                        });
                    if !has_gy_cast {
                        continue;
                    }
                }
                Zone::Exile => {
                    if !has_exile_permissions
                        || !(permissions::has_play_origin(&self.snapshot, actor, object)
                            || self.snapshot.adventure_permissions.get(&id) == Some(&actor))
                    {
                        continue;
                    }
                }
            }
            if object.zone != Zone::Graveyard
                && let Ok(face) =
                    turns::land_face_for_play(self.definitions, &self.snapshot, actor, object)
            {
                prompt.lands.push(id);
                if face != object.card {
                    prompt.land_faces.insert(id, face.into());
                }
            }
            if object.zone == Zone::Hand {
                if self.definitions.channel_ability(&object.card).is_some()
                    && self.channel_prompt_for_payment(actor, id, staged).is_ok()
                {
                    prompt.channel_sources.push(id);
                }
                if self.definitions.ninjutsu_cost(&object.card).is_some()
                    && self.ninjutsu_prompt_for_payment(actor, id, staged).is_ok()
                {
                    prompt.ninjutsu_sources.push(id);
                }
            }
            match &self.definitions[&object.card] {
                Definition::Artifact { .. }
                | Definition::VariableArtifact { .. }
                | Definition::Vehicle { .. }
                | Definition::Planeswalker { .. }
                | Definition::NonSiegeBattle { .. }
                | Definition::Siege { .. }
                | Definition::Enchantment { .. }
                | Definition::Class { .. }
                | Definition::Equipment { .. }
                | Definition::Fortification { .. } => {
                    if self
                        .spell_cast_prompt_for_payment(actor, id, staged)
                        .is_ok()
                    {
                        prompt.untargeted_spells.push(id);
                    }
                }
                Definition::ReplicateSpell { .. }
                | Definition::TargetedStormSpell { .. }
                | Definition::Instant { .. }
                | Definition::AlternativeInstant { .. }
                | Definition::TargetedSpellWithAlternative { .. }
                | Definition::TargetedSpell { .. }
                | Definition::TargetedSpellWithDiscardOrLife { .. }
                | Definition::TargetedKickerSpell { .. }
                | Definition::GiftBounceSpell { .. }
                | Definition::Aura { .. }
                    if self.can_cast_targeted_in_window(actor, id, staged, false) =>
                {
                    prompt.spells.push(id);
                }
                Definition::DividedCreatureDamage { .. }
                    if self
                        .divided_damage_prompt_in_window(actor, id, staged)
                        .is_ok() =>
                {
                    prompt.divided_damage_spells.push(id);
                }
                Definition::ModalSpell { .. } | Definition::ModalSpellWithCondition { .. }
                    if self
                        .modal_prompt_in_window(actor, id, staged)
                        .is_ok_and(|p| !p.modes.is_empty()) =>
                {
                    prompt.modal_spells.push(id);
                }
                Definition::TieredSpell { .. }
                    if self.tiered_prompt_in_window(actor, id, staged).is_ok() =>
                {
                    prompt.tiered_spells.push(id);
                }
                Definition::SplitSpell { .. }
                    if self.split_prompt_in_window(actor, id, staged).is_ok() =>
                {
                    prompt.split_spells.push(id);
                }
                Definition::Creature { .. } => {
                    if let Ok(cast) = self.creature_cast_prompt_for_payment(actor, id, staged) {
                        prompt.creature_spells.push(id);
                        if object.zone == Zone::Graveyard && cast.escape.is_none() {
                            prompt.graveyard_creature_casts.insert(id);
                        }
                    }
                    if let Some(name) = self.definitions.adventure(&object.card) {
                        match self.definitions[name] {
                            Definition::Spell { .. }
                                if self
                                    .spell_cast_prompt_for_payment_in_window(actor, id, staged)
                                    .is_ok() =>
                            {
                                prompt.untargeted_spells.push(id);
                            }
                            Definition::Instant { .. } | Definition::TargetedSpell { .. }
                                if self.can_cast_targeted_in_window(actor, id, staged, true) =>
                            {
                                prompt.spells.push(id);
                            }
                            _ => continue,
                        }
                        prompt.adventure_spells.insert(id, name.to_owned());
                    }
                }
                Definition::Spell { .. }
                | Definition::StormSpell { .. }
                | Definition::AlternativeSpell { .. }
                | Definition::VariableSpell { .. }
                | Definition::SpellWithLifeCostX { .. }
                    if self
                        .spell_cast_prompt_for_payment(actor, id, staged)
                        .is_ok() =>
                {
                    prompt.untargeted_spells.push(id);
                }
                _ => {}
            }
        }
        Ok(prompt)
    }
    fn require_priority(&self, actor: Player) -> Result<(), Error> {
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        if self.snapshot.replacement.is_some()
            || self.snapshot.devour.is_some()
            || self.snapshot.legends.is_some()
            || self.snapshot.opening.is_some()
            || self.snapshot.resolving.is_some()
            || !self.snapshot.waiting_triggers.is_empty()
            || !self.snapshot.ordered_triggers.is_empty()
        {
            return Err(Error::PendingDecision);
        }
        if self.snapshot.state.priority != actor {
            return Err(Error::Priority);
        }
        if self
            .snapshot
            .turn
            .as_ref()
            .is_some_and(|turn| turn.pending.is_some())
        {
            return Err(Error::PendingDecision);
        }
        Ok(())
    }
    /// Validate and execute transactionally. Copying is intentional until profiling
    /// justifies a different rollback representation.
    pub fn act(&mut self, actor: Player, action: &Action) -> Result<(), Error> {
        zones::act(self, actor, action)
    }
    fn apply(&mut self, actor: Player, action: &Action) -> Result<(), Error> {
        if let Action::PayWithManaAbilities { action, abilities } = action {
            return mana_payment::commit(self, actor, action, abilities, false);
        }
        if let Action::ResolveSiege { cast, payment } = action {
            return resolution::choose_siege(
                self.definitions,
                &mut self.snapshot,
                actor,
                *cast,
                payment,
            );
        }
        if let Action::KeepLegend { object } = action {
            return legends::choose(self.definitions, &mut self.snapshot, actor, *object);
        }
        if self.snapshot.legends.is_some() {
            return Err(Error::PendingDecision);
        }
        if let Action::ChooseTriggerDamage {
            ability,
            assignments,
        } = action
        {
            return triggers::choose_damage(
                self.definitions,
                &mut self.snapshot,
                actor,
                *ability,
                assignments,
            );
        }
        if let Action::ChooseTriggerTarget { ability, target } = action {
            return triggers::choose_target(
                self.definitions,
                &mut self.snapshot,
                actor,
                *ability,
                *target,
            );
        }
        if let Action::OrderTriggers { abilities } = action {
            return triggers::choose(&mut self.snapshot, actor, abilities);
        }
        if let Action::Resolve { choice } = action {
            return resolution::choose(self.definitions, &mut self.snapshot, actor, choice);
        }
        if matches!(
            action,
            Action::Mulligan { .. } | Action::Bottom { .. } | Action::BeginOnBattlefield { .. }
        ) {
            return opening::apply_choice(self.definitions, &mut self.snapshot, actor, action);
        }
        if matches!(
            action,
            Action::DeclareAttacks { .. }
                | Action::DeclareAttackers { .. }
                | Action::DeclareBlockers { .. }
                | Action::AssignCombatDamage { .. }
                | Action::Discard { .. }
        ) {
            return turns::apply_choice(self.definitions, &mut self.snapshot, actor, action);
        }
        self.require_priority(actor)?;
        let s = &mut self.snapshot;
        match action {
            Action::ActivateLoyalty {
                source,
                ability,
                target,
            } => loyalty::activate(self.definitions, s, actor, *source, *ability, *target, None)?,
            Action::ActivateLoyaltyWithX {
                source,
                ability,
                target,
                x,
            } => loyalty::activate(
                self.definitions,
                s,
                actor,
                *source,
                *ability,
                Some(*target),
                Some(*x),
            )?,
            Action::ChooseReplacement { .. }
            | Action::ConfirmReplacement { .. }
            | Action::ChooseEntryCopy { .. }
            | Action::ChooseCreatureType { .. }
            | Action::AllocateDamageShield { .. }
            | Action::BeginOnBattlefield { .. } => {
                return Err(Error::Choice);
            }
            Action::GainClassLevel { source, payment } => {
                classes::activate(self.definitions, s, actor, *source, payment)?
            }
            Action::Equip {
                source,
                target,
                payment,
            } => equipment::activate(
                self.definitions,
                s,
                actor,
                *source,
                *target,
                payment,
                attachments::Kind::Equipment,
            )?,
            Action::Fortify {
                source,
                target,
                payment,
            } => equipment::activate(
                self.definitions,
                s,
                actor,
                *source,
                *target,
                payment,
                attachments::Kind::Fortification,
            )?,
            Action::ActivateArtifact { source, target } => {
                artifacts::activate(self.definitions, s, actor, *source, *target)?
            }
            Action::ActivateArtifactExile { source, card } => {
                artifacts::activate_exile(self.definitions, s, actor, *source, *card)?
            }
            Action::ActivateArtifactExileCards { source, cards } => {
                artifacts::activate_exile_cards(self.definitions, s, actor, *source, cards)?
            }
            Action::Crew { source, creatures } => {
                crew::activate(self.definitions, s, actor, *source, creatures)?
            }
            Action::ActivateArtifactReturn { source, payment } => {
                artifacts::activate_return(self.definitions, s, actor, *source, payment)?
            }
            Action::ActivateSacrifice {
                source,
                sacrifice,
                payment,
            } => sacrifice::activate(
                self.definitions,
                s,
                actor,
                *source,
                None,
                *sacrifice,
                payment,
            )?,
            Action::ActivateSacrificeOption {
                source,
                ability,
                sacrifice,
                payment,
            } => sacrifice::activate(
                self.definitions,
                s,
                actor,
                *source,
                Some(*ability),
                *sacrifice,
                payment,
            )?,
            Action::ActivateChannel {
                source,
                target,
                payment,
            } => channel::activate(self.definitions, s, actor, *source, *target, payment)?,
            Action::ActivateNinjutsu {
                source,
                attacker,
                payment,
            } => ninjutsu::activate(self.definitions, s, actor, *source, *attacker, payment)?,
            Action::ActivateLand { source, target } => {
                lands::activate(self.definitions, s, actor, *source, *target)?
            }
            Action::ActivateTapAbility { source, payment } => {
                lands::activate_tap_ability(self.definitions, s, actor, *source, payment)?
            }
            Action::ActivateFetch { source } => lands::fetch(self.definitions, s, actor, *source)?,
            Action::TapLand { source, mana } => {
                mana::activate(self.definitions, s, actor, *source, *mana)?;
                s.passes = 0;
            }
            Action::TapForMana { source } => {
                let object = s.state.objects.get(source).ok_or(Error::Object)?;
                if !matches!(self.definitions[&object.card], Definition::BasicLand { .. }) {
                    return Err(Error::IllegalObject);
                }
                let prompt = mana::prompt(self.definitions, s, actor, *source)?;
                if prompt.choices.len() != 1 {
                    return Err(Error::Choice);
                }
                mana::activate(self.definitions, s, actor, *source, prompt.choices[0])?;
                s.passes = 0;
            }
            Action::CastPaid { .. }
            | Action::Cast { .. }
            | Action::CastWithGift { .. }
            | Action::CastKicked { .. }
            | Action::CastReplicate { .. }
            | Action::CastDividedDamage { .. }
            | Action::CastMode { .. }
            | Action::CastModeWithTargets { .. }
            | Action::CastModes { .. }
            | Action::CastTiered { .. }
            | Action::CastSplit { .. }
            | Action::CastAlternative { .. }
            | Action::CastSpell { .. }
            | Action::CastSpellPaid { .. }
            | Action::CastSpellWithX { .. }
            | Action::CastCreature { .. }
            | Action::CastCreatureWithDelve { .. }
            | Action::CastCreatureWithConvoke { .. } => {
                casting::announce(self.definitions, s, actor, action)?
            }
            Action::PlayLand { land } => turns::play_land(self.definitions, s, actor, *land)?,
            Action::CastCreatureWithEscape {
                spell,
                exile,
                payment,
            } => escape::cast(self.definitions, s, actor, *spell, exile, payment)?,
            Action::Pass => {
                s.passes += 1;
                if s.passes == 1 {
                    s.state.priority = actor.opponent();
                    return Ok(());
                }
                s.passes = 0;
                if let Some(mut spell) = s.stack.pop() {
                    let targeting_source = targeting::Source::stack(self.definitions, s, &spell);
                    if let Some((
                        effect @ (Effect::CounterUnlessPay { amount }
                        | Effect::CounterUnlessPayWithTargetDiscount { amount, .. }
                        | Effect::CounterInstantOrSorceryUnlessPay { amount }
                        | Effect::CounterNoncreatureUnlessPay { amount }),
                        target @ Target::Object(id),
                    )) = stack_copy::single_target(&spell.kind)
                        && spell_target(self.definitions, s, &targeting_source, effect, target)
                    {
                        let instruction = Instruction::CounterUnlessPay {
                            target: id,
                            amount: *amount,
                        };
                        return resolution::begin(self.definitions, s, spell, vec![instruction]);
                    }
                    if let SpellKind::TargetedTrigger {
                        source,
                        target,
                        effect: Effect::ExchangeControlOrSacrificeSource,
                        ..
                    } = &spell.kind
                    {
                        let legal_target = target.filter(|t| {
                            targeting::permits(self.definitions, s, &targeting_source, *t)
                        });
                        control::exchange_or_sacrifice(
                            self.definitions,
                            s,
                            spell.controller,
                            *source,
                            legal_target,
                        )?;
                        state_based_actions(self.definitions, s)?;
                        s.state.priority = s.active;
                        return Ok(());
                    }
                    let is_ability = spell.kind.is_ability();
                    let ability_source = spell.kind.source();
                    let resolving_spell = spell.clone();
                    if let SpellKind::TargetedTrigger { target, effect, .. } = &spell.kind {
                        spell.kind = SpellKind::Targeted {
                            target: target.ok_or(Error::Target)?,
                            effect: effect.clone(),
                        };
                    }
                    match spell.kind {
                        SpellKind::LinkedGraveyardExile { link, cards, .. } => {
                            let effect = Effect::ExileLinkedGraveyardCard { link };
                            let legal: Vec<_> = cards
                                .into_iter()
                                .filter(|&id| {
                                    spell_target(
                                        self.definitions,
                                        s,
                                        &targeting_source,
                                        &effect,
                                        Target::Object(id),
                                    )
                                })
                                .collect();
                            if !legal.is_empty() {
                                zones::move_to_linked_exile(self.definitions, s, &legal, link)?;
                            }
                        }
                        SpellKind::PlayerTrigger {
                            ability: PlayerTriggeredAbility::Radiation,
                        } => {
                            return resolution::begin(
                                self.definitions,
                                s,
                                spell,
                                vec![Instruction::Radiation],
                            );
                        }
                        SpellKind::Targeted { target, effect }
                        | SpellKind::ReplicatedTargeted { target, effect, .. }
                        | SpellKind::Modal { target, effect, .. }
                        | SpellKind::TargetedAbility { target, effect, .. } => {
                            let legal = spell_target(
                                self.definitions,
                                s,
                                &targeting_source,
                                &effect,
                                target,
                            );
                            if legal {
                                match effect {
                                    Effect::CopyInstantOrSorcery {
                                        count,
                                        may_choose_new_targets,
                                    }
                                    | Effect::CopyAbility {
                                        count,
                                        may_choose_new_targets,
                                    } => {
                                        let Target::Object(target) = target else {
                                            unreachable!()
                                        };
                                        let instruction =
                                            if matches!(effect, Effect::CopyAbility { .. }) {
                                                Instruction::CopyAbility {
                                                    target,
                                                    count,
                                                    may_choose_new_targets,
                                                }
                                            } else {
                                                Instruction::CopyInstantOrSorcery {
                                                    target,
                                                    count,
                                                    may_choose_new_targets,
                                                }
                                            };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![instruction],
                                        );
                                    }
                                    Effect::CopyCardAndMayCast {
                                        zone,
                                        without_mana_cost,
                                    } => {
                                        let Target::Object(target) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::CopyCardAndMayCast {
                                                target,
                                                zone,
                                                without_mana_cost,
                                            }],
                                        );
                                    }
                                    Effect::CopyPermanentToSource { .. } => {
                                        let Target::Object(template) = target else {
                                            unreachable!()
                                        };
                                        let source = ability_source.ok_or_else(|| {
                                            Error::Unsupported(
                                                "permanent copy requires an ability source".into(),
                                            )
                                        })?;
                                        permanent_copy::resolve(
                                            self.definitions,
                                            s,
                                            source,
                                            template,
                                            spell.object,
                                        )?;
                                    }
                                    Effect::ChangeCharacteristics {
                                        changes, duration, ..
                                    } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        continuous::install(
                                            self.definitions,
                                            s,
                                            ability_source.unwrap_or(spell.object),
                                            spell.controller,
                                            continuous::Selection::Object(id),
                                            changes,
                                            duration,
                                        )?;
                                    }

                                    Effect::ReplaceDamageUntilEndOfTurn { kind } => {
                                        if let Some(effect) = prevention::prepare(
                                            self.definitions,
                                            s,
                                            &resolving_spell,
                                            target,
                                            kind,
                                        ) {
                                            s.damage_replacements.push(effect);
                                        }
                                    }
                                    Effect::DamageThen {
                                        amount,
                                        mut instructions,
                                    } => {
                                        instructions
                                            .insert(0, Instruction::Damage { target, amount });
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            instructions,
                                        );
                                    }
                                    Effect::SearchGraveyardCardName => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let object = &s.state.objects[&id];
                                        let instruction = Instruction::SearchNameAndExile {
                                            player: object.owner,
                                            name: object.card.clone(),
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![instruction],
                                        );
                                    }
                                    Effect::TargetPlayerSacrifices { filter } => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::PlayerSacrifices { player, filter }],
                                        );
                                    }
                                    Effect::MillTargetThenDraw { mill, draw } => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                Instruction::MillPlayer {
                                                    player,
                                                    count: mill,
                                                },
                                                Instruction::Draw { count: draw },
                                            ],
                                        );
                                    }
                                    Effect::MillTargetAndExileOpponentsGraveyards { count } => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                Instruction::MillPlayer { player, count },
                                                Instruction::ExileOpponentsGraveyards,
                                            ],
                                        );
                                    }
                                    Effect::TargetPlayerDiscard { count }
                                    | Effect::TargetOpponentDiscard { count } => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::DiscardHand { player, count }],
                                        );
                                    }
                                    Effect::RevealHandDiscardNonland { .. }
                                    | Effect::RevealOpponentHandDiscardNoncreatureNonland => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        let mut instructions =
                                            vec![Instruction::RevealHandDiscardNonland {
                                                player,
                                                exclude_creatures: effect
                                                    == Effect::RevealOpponentHandDiscardNoncreatureNonland,
                                            }];
                                        if let Effect::RevealHandDiscardNonland { life_loss } =
                                            effect
                                        {
                                            instructions
                                                .push(Instruction::LoseLife { amount: life_loss });
                                        }
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            instructions,
                                        );
                                    }
                                    Effect::NameNonlandAndDiscard => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::NameNonlandAndDiscard { player }],
                                        );
                                    }
                                    Effect::LookAndDelayedDraw { draw, .. }
                                    | Effect::LookAtRandomHandCardAndDelayedDraw { draw } => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        let look = match effect {
                                            Effect::LookAndDelayedDraw { look, .. } => {
                                                Instruction::LookAtLibrary {
                                                    player,
                                                    count: look,
                                                }
                                            }
                                            _ => Instruction::LookAtRandomHandCard { player },
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                look,
                                                Instruction::NextTurnUpkeep {
                                                    instructions: vec![Instruction::Draw {
                                                        count: draw,
                                                    }],
                                                },
                                            ],
                                        );
                                    }
                                    Effect::ReturnArtifactsOwnedByTarget => {
                                        let Target::Player(owner) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::ReturnOwnedArtifacts { owner }],
                                        );
                                    }
                                    Effect::ExileTargetGraveyard => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        zones::exile_graveyard_cards(
                                            self.definitions,
                                            s,
                                            Some(player),
                                        )?;
                                    }
                                    Effect::TargetOpponentExilesCreatureAndGraveyard => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::ExileCreatureAndGraveyard { player }],
                                        );
                                    }
                                    Effect::TargetOpponentExilesGreatestManaValuePermanent => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                Instruction::ExileGreatestManaValueCreatureOrPlaneswalker {
                                                    player,
                                                },
                                            ],
                                        );
                                    }
                                    Effect::ExileGraveyardCard => {
                                        let Target::Object(card) = target else {
                                            unreachable!()
                                        };
                                        zones::move_object(self.definitions, s, card, Zone::Exile)?;
                                    }
                                    Effect::ExileLinkedGraveyardCard { link } => {
                                        let Target::Object(card) = target else {
                                            unreachable!()
                                        };
                                        zones::move_to_linked_exile(
                                            self.definitions,
                                            s,
                                            &[card],
                                            link,
                                        )?;
                                    }
                                    Effect::ExileNonartifactCreaturesAndDamageCaster { .. }
                                    | Effect::GiveControlOfPermanent => {
                                        unreachable!("resolved through the paired targets")
                                    }
                                    Effect::GainControlOfSource => {
                                        let Target::Player(player) = target else {
                                            unreachable!()
                                        };
                                        let source = ability_source.ok_or_else(|| {
                                            Error::Unsupported(
                                                "control change requires an ability source".into(),
                                            )
                                        })?;
                                        if s.state
                                            .objects
                                            .get(&source)
                                            .is_some_and(|o| o.zone == Zone::Battlefield)
                                            && !control::gain(s, source, player)
                                        {
                                            return Err(Error::Capacity);
                                        }
                                    }
                                    Effect::GainControlOfPermanent { untap, .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        if !control::gain_from(
                                            s,
                                            id,
                                            spell.controller,
                                            ability_source.unwrap_or(spell.object),
                                        ) {
                                            return Err(Error::Capacity);
                                        }
                                        if untap {
                                            s.state.objects.get_mut(&id).unwrap().untap();
                                        }
                                    }
                                    Effect::TapArtifactOrCreatureAndStun { counters }
                                    | Effect::TapCreatureAndStun { counters } => {
                                        let Target::Object(id) = target else {
                                            return Err(Error::Target);
                                        };
                                        s.state.objects.get_mut(&id).unwrap().tapped = true;
                                        s.state
                                            .add_counters(id, crate::CounterKind::Stun, counters)
                                            .map_err(|_| Error::Capacity)?;
                                    }
                                    Effect::ExchangeControlOrSacrificeSource => {
                                        return Err(Error::Unsupported(
                                            "control exchange requires a source trigger".into(),
                                        ));
                                    }
                                    Effect::ExchangeControlForEnergy { amount } => {
                                        let (Some(source), Target::Object(target)) =
                                            (ability_source, target)
                                        else {
                                            return Err(Error::IllegalObject);
                                        };
                                        if control::exchange(s, source, target) {
                                            return resolution::begin(
                                                self.definitions,
                                                s,
                                                resolving_spell,
                                                vec![
                                                    Instruction::AddPlayerCounters {
                                                        player: spell.controller,
                                                        kind: crate::PlayerCounterKind::Energy,
                                                        amount,
                                                    },
                                                    Instruction::SacrificeUnlessPayEnergy {
                                                        target,
                                                    },
                                                ],
                                            );
                                        }
                                    }
                                    Effect::GrantManaFlashback => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        s.mana_flashback.insert(id);
                                    }
                                    Effect::ReanimateCreatureAndLoseLife => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let mana_value =
                                            s.mana_value(self.definitions, &s.state.objects[&id]);
                                        entries::enter_under_control(
                                            self.definitions,
                                            s,
                                            id,
                                            spell.controller,
                                        )?;
                                        life::lose(s, spell.controller, mana_value)?;
                                    }
                                    Effect::ReturnOwnGraveyardCreatureToBattlefield { .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        entries::enter_battlefield(self.definitions, s, id)?;
                                    }
                                    Effect::ReturnGraveyardSpell
                                    | Effect::ReturnOwnGraveyardSpellWithMana { .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        if s.state.objects[&id].owner == spell.controller {
                                            let add_mana = matches!(effect,
                                                Effect::ReturnOwnGraveyardSpellWithMana { color }
                                                    if continuous::colors(self.definitions, &s.state, id).contains(&color));
                                            zones::move_object(
                                                self.definitions,
                                                s,
                                                id,
                                                Zone::Hand,
                                            )?;
                                            if add_mana {
                                                return resolution::begin(
                                                    self.definitions,
                                                    s,
                                                    resolving_spell,
                                                    vec![Instruction::AddManaOfAnyColor],
                                                );
                                            }
                                        }
                                    }
                                    Effect::Enchant => {
                                        let Target::Object(target) = target else {
                                            unreachable!()
                                        };
                                        if is_ability {
                                            return Err(Error::IllegalObject);
                                        }
                                        entries::enter_attached(
                                            self.definitions,
                                            s,
                                            spell.object,
                                            target,
                                        )?;
                                        state_based_actions(self.definitions, s)?;
                                        s.state.priority = s.active;
                                        return Ok(());
                                    }
                                    Effect::Equip | Effect::Fortify => {
                                        if let (Some(source), Target::Object(target)) =
                                            (ability_source, target)
                                            && s.state.objects[&target].controller
                                                == spell.controller
                                        {
                                            let kind = if effect == Effect::Equip {
                                                attachments::Kind::Equipment
                                            } else {
                                                attachments::Kind::Fortification
                                            };
                                            attachments::attach(
                                                self.definitions,
                                                s,
                                                source,
                                                target,
                                                kind,
                                            );
                                        }
                                    }
                                    Effect::CounterUnlessPay { .. }
                                    | Effect::CounterUnlessPayWithTargetDiscount { .. }
                                    | Effect::CounterInstantOrSorceryUnlessPay { .. }
                                    | Effect::CounterNoncreatureUnlessPay { .. } => {
                                        unreachable!("handled by resumable resolution")
                                    }
                                    Effect::DrainPlayer { amount } => {
                                        let Target::Player(player) = target else { unreachable!() };
                                        life::lose(s, player, u32::from(amount))?;
                                        life::gain(self.definitions, s, spell.controller, u32::from(amount))?;
                                    }
                                    Effect::DamagePlayerByHandSize => {
                                        let Target::Player(player) = target else { unreachable!() };
                                        let amount = u32::try_from(s.state.objects.values()
                                            .filter(|object| object.zone == Zone::Hand && object.owner == player)
                                            .count()).map_err(|_| Error::Capacity)?;
                                        let source = prevention::Source::spell(self.definitions, s, &resolving_spell);
                                        deal_damage(self.definitions, s, &source, target, amount)?;
                                    }
                                    Effect::Damage { amount }
                                    | Effect::DamageEachTarget { amount, .. }
                                    | Effect::DamageCreature { amount } => {
                                        deal_damage(
                                            self.definitions,
                                            s,
                                            &prevention::Source::spell(
                                                self.definitions,
                                                s,
                                                &resolving_spell,
                                            ),
                                            target,
                                            u32::from(amount),
                                        )?;
                                    }
                                    Effect::DrawThenDiscard { .. }
                                    | Effect::SurveilThenDraw { .. }
                                    | Effect::LookKeepOneAndGraveyard { .. }
                                    | Effect::DamageEachCreatureAndPlaneswalker { .. }
                                    | Effect::DestroyArtifactsWithManaValueAtMost { .. }
                                    | Effect::EachOpponentSacrifices { .. } => {
                                        unreachable!("untargeted mode")
                                    }
                                    Effect::DivideDamageAmongCreaturesAndPlaneswalkers { .. } => {
                                        return Err(Error::Unsupported("divided damage requires trigger allocation".into()));
                                    }
                                    Effect::DestroyOpponentArtifactOrLandThenMaySearchBasicLandTappedAndDraw => {
                                        let Target::Object(id) = target else { unreachable!() };
                                        let player = s.state.objects[&id].controller;
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                Instruction::DestroyPermanent { target: id },
                                                Instruction::MaySearchBasicLand { player, tapped: true },
                                                Instruction::Draw { count: 1 },
                                            ],
                                        );
                                    }
                                    Effect::DestroyOpponentPermanentThenMaySearchBasicLand
                                    | Effect::DestroyCreatureOrPlaneswalkerThenMaySearchBasicLandTapped => {
                                        let Target::Object(id) = target else { unreachable!() };
                                        let player = s.state.objects[&id].controller;
                                        return resolution::begin(
                                            self.definitions, s, resolving_spell,
                                            vec![
                                                Instruction::DestroyPermanent { target: id },
                                                Instruction::MaySearchBasicLand {
                                                    player,
                                                    tapped: matches!(effect, Effect::DestroyCreatureOrPlaneswalkerThenMaySearchBasicLandTapped),
                                                },
                                            ],
                                        );
                                    }
                                    Effect::DestroyOpponentPermanentThenMaySearchLand => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let player = s.state.objects[&id].controller;
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                Instruction::DestroyPermanent { target: id },
                                                Instruction::MaySearchLand {
                                                    player,
                                                    types: BasicLandType::ALL.into(),
                                                },
                                            ],
                                        );
                                    }
                                    Effect::DestroyColoredCreatureOrPlaneswalker {
                                        life_loss_for_planeswalker_subtype,
                                        life_loss,
                                        ..
                                    } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let controller = s.state.objects[&id].controller;
                                        let loses_life = continuous::has_planeswalker_subtype(
                                            self.definitions,
                                            &s.state,
                                            id,
                                            &life_loss_for_planeswalker_subtype,
                                        );
                                        destruction::destroy(self.definitions, s, &[id])?;
                                        if loses_life {
                                            life::lose(s, controller, life_loss)?;
                                        }
                                    }
                                    Effect::DestroyOpponentPermanentAndLoseLife { .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        // CR 608.2h: use current information if it stayed on the
                                        // battlefield, or its last battlefield mana value if it left.
                                        let last_mana_value =
                                            s.mana_value(self.definitions, &s.state.objects[&id]);
                                        destruction::destroy(self.definitions, s, &[id])?;
                                        let amount = s
                                            .state
                                            .objects
                                            .get(&id)
                                            .filter(|object| object.zone == Zone::Battlefield)
                                            .map_or(last_mana_value, |object| {
                                                s.mana_value(self.definitions, object)
                                            });
                                        life::lose(s, spell.controller, amount)?;
                                    }
                                    Effect::DestroyCreatureOrEnchantment {
                                        life_if_enchantment,
                                    } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        // Check the battlefield type before destruction changes zones.
                                        let enchantment = damageable::is_type(
                                            self.definitions,
                                            &s.state,
                                            id,
                                            CardType::Enchantment,
                                        );
                                        let destroyed =
                                            destruction::destroy(self.definitions, s, &[id])?;
                                        if enchantment && destroyed != 0 {
                                            life::lose(
                                                s,
                                                spell.controller,
                                                u32::from(life_if_enchantment),
                                            )?;
                                        }
                                    }
                                    Effect::DestroyArtifactOrEnchantmentAndGrantLife { amount } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let controller = s.state.objects[&id].controller;
                                        destruction::destroy(self.definitions, s, &[id])?;
                                        life::gain(
                                            self.definitions,
                                            s,
                                            controller,
                                            u32::from(amount),
                                        )?;
                                    }
                                    Effect::DestroyArtifact
                                    | Effect::DestroyArtifactOrEnchantment
                                    | Effect::DestroyOpponentArtifactOrEnchantment
                                    | Effect::DestroyPermanentOfColor { .. }
                                    | Effect::DestroyIfColor { .. }
                                    | Effect::DestroyNonOutlawCreature
                                    | Effect::DestroyCreatureByControllerGraveyardSize
                                    | Effect::DestroyNonlandPermanentWithManaValueAtMost {
                                        ..
                                    }
                                    | Effect::DestroyPermanentWithTypes { .. }
                                    | Effect::DestroyCreatureByManaValue { .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let applies = match effect {
                                            Effect::DestroyCreatureByManaValue {
                                                maximum,
                                                revolt_maximum,
                                            } => {
                                                let limit =
                                                    if s.state.permanent_left_battlefield_this_turn
                                                        [spell.controller.index()]
                                                    {
                                                        revolt_maximum
                                                    } else {
                                                        maximum
                                                    };
                                                s.state
                                                    .faces(&s.state.objects[&id])
                                                    .mana_value(self.definitions)
                                                    <= limit
                                            }
                                            Effect::DestroyIfColor { color } => {
                                                continuous::colors(self.definitions, &s.state, id)
                                                    .contains(&color)
                                            }
                                            _ => true,
                                        };
                                        if applies {
                                            destruction::destroy(self.definitions, s, &[id])?;
                                        }
                                    }
                                    Effect::DamageToCreatureOrPlaneswalker { amount } => {
                                        // CR 608.2h: evaluate now, while the resolving spell is
                                        // still on the stack and before its own graveyard move.
                                        let damage = amount.evaluate(
                                            self.definitions,
                                            &s.state,
                                            spell.controller,
                                        );
                                        deal_damage(
                                            self.definitions,
                                            s,
                                            &prevention::Source::spell(
                                                self.definitions,
                                                s,
                                                &resolving_spell,
                                            ),
                                            target,
                                            u32::from(damage),
                                        )?;
                                    }
                                    Effect::ReturnOpponentNonlandPermanentWithGift {
                                        recipient,
                                        tapped_token,
                                    } => {
                                        let Target::Object(target) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![
                                                Instruction::CreateTappedToken {
                                                    recipient,
                                                    token: tapped_token,
                                                },
                                                Instruction::ReturnPermanentToHand { target },
                                            ],
                                        );
                                    }
                                    Effect::ReturnNonlandPermanent
                                    | Effect::ReturnPermanentWithTypes { .. }
                                    | Effect::ReturnOpponentNonlandPermanent
                                    | Effect::ReturnOpponentCreature
                                    | Effect::ReturnOpponentSpellOrNonlandPermanent
                                    | Effect::ReturnNonlandPermanentAndDrawIfControlled
                                    | Effect::ReturnLegendaryCreature => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        // The draw clause uses the permanent's controller before
                                        // the zone change resets it to its owner.
                                        let draw = effect
                                            == Effect::ReturnNonlandPermanentAndDrawIfControlled
                                            && s.state.objects[&id].controller == spell.controller;
                                        zones::return_to_hand(self.definitions, s, id)?;
                                        if draw {
                                            resolution::draw_cards(
                                                self.definitions,
                                                s,
                                                spell.controller,
                                                1,
                                            )?;
                                        }
                                    }
                                    Effect::PutCreatureOnLibraryTop => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        zones::move_to_library_top(self.definitions, s, id)?;
                                    }
                                    Effect::MayPutOwnGraveyardSpellOnLibraryTop => {
                                        let Target::Object(target) = target else {
                                            unreachable!()
                                        };
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::MayPutGraveyardCardOnLibraryTop {
                                                target,
                                            }],
                                        );
                                    }
                                    Effect::ExilePermanentOfAnyColor { .. }
                                    | Effect::ExileArtifactEnchantmentOrLargeCreature { .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        zones::move_object(self.definitions, s, id, Zone::Exile)?;
                                    }
                                    Effect::ExileCreatureThenMaySearchBasicLand => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let controller = s.state.objects[&id].controller;
                                        zones::move_object(self.definitions, s, id, Zone::Exile)?;
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::MaySearchBasicLand {
                                                player: controller, tapped: true,
                                            }],
                                        );
                                    }
                                    Effect::ExileCreatureAndGainLife => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        // Capture battlefield characteristics and controller before
                                        // zone change resets identity/controller (CR 608.2h).
                                        let (power, _) =
                                            creature_stats(self.definitions, &s.state, id)
                                                .ok_or(Error::Target)?;
                                        let controller = s.state.objects[&id].controller;
                                        zones::move_object(self.definitions, s, id, Zone::Exile)?;
                                        s.damage.remove(&id);
                                        life::gain(
                                            self.definitions,
                                            s,
                                            controller,
                                            power.max(0) as u32,
                                        )?;
                                    }
                                    Effect::DestroyPermanent { can_regenerate }
                                    | Effect::DestroyCreatureNotOfColor {
                                        can_regenerate, ..
                                    } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        destruction::destroy_with_regeneration(
                                            self.definitions,
                                            s,
                                            &[id],
                                            can_regenerate,
                                        )?;
                                    }
                                    Effect::RegeneratePermanent => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        destruction::shield(s, &resolving_spell, id);
                                    }
                                    Effect::DestroyNonbasicLand => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        destruction::destroy(self.definitions, s, &[id])?;
                                    }
                                    Effect::CounterSpellAndCreateToken { token, .. } => {
                                        let Target::Object(id) = target else {
                                            unreachable!()
                                        };
                                        let recipient = s
                                            .stack
                                            .iter()
                                            .find(|spell| spell.object == id)
                                            .ok_or(Error::Target)?
                                            .controller;
                                        counter_target(
                                            self.definitions,
                                            s,
                                            target,
                                            &Effect::Counter,
                                        )?;
                                        return resolution::begin(
                                            self.definitions,
                                            s,
                                            resolving_spell,
                                            vec![Instruction::CreateTokenForPlayer {
                                                recipient,
                                                token,
                                            }],
                                        );
                                    }
                                    Effect::Counter
                                    | Effect::CounterTriggeredOrColorless
                                    | Effect::CounterAbility
                                    | Effect::CounterNoncreatureAndExile
                                    | Effect::CounterSpellByControllerGraveyardSize
                                    | Effect::CounterSpellWithManaValue { .. }
                                    | Effect::CounterSpellWithManaValueAtMost { .. }
                                    | Effect::CounterCreatureSpellByStats { .. }
                                    | Effect::CounterSpellOfColor { .. }
                                    | Effect::CounterIfColor { .. } => {
                                        counter_target(self.definitions, s, target, &effect)?;
                                    }
                                }
                            }
                            if !is_ability && legal {
                                resolution::move_resolved_spell(
                                    self.definitions,
                                    s,
                                    &resolving_spell,
                                )?;
                            } else if !is_ability {
                                zones::move_object(
                                    self.definitions,
                                    s,
                                    spell.object,
                                    Zone::Graveyard,
                                )?;
                            }
                        }
                        SpellKind::TargetedTrigger { .. }
                        | SpellKind::PendingTargetedTrigger { .. } => {
                            return Err(Error::PendingDecision);
                        }
                        SpellKind::DividedCreatureDamage { assignments } => {
                            divided::resolve(
                                self.definitions,
                                s,
                                &targeting_source,
                                &prevention::Source::spell(self.definitions, s, &resolving_spell),
                                &assignments,
                                &Effect::DamageCreature { amount: 0 },
                            )?;
                            zones::move_object(self.definitions, s, spell.object, Zone::Graveyard)?;
                        }
                        SpellKind::ModalDamage {
                            targets, amount, ..
                        } => {
                            let source =
                                prevention::Source::spell(self.definitions, s, &resolving_spell);
                            let events: Vec<_> = targets
                                .into_iter()
                                .filter(|&target| {
                                    spell_target(
                                        self.definitions,
                                        s,
                                        &targeting_source,
                                        &Effect::Damage { amount },
                                        target,
                                    )
                                })
                                .map(|target| prevention::Damage {
                                    source: &source,
                                    target,
                                    amount: u32::from(amount),
                                })
                                .collect();
                            if !events.is_empty() {
                                deal_damage_batch(self.definitions, s, &events)?;
                            }
                            zones::move_object(self.definitions, s, spell.object, Zone::Graveyard)?;
                        }
                        SpellKind::Modes { ref modes } => {
                            if let Some(instructions) = resolution::legal_mode_instructions(
                                self.definitions,
                                s,
                                &targeting_source,
                                modes,
                            )? {
                                return resolution::begin(self.definitions, s, spell, instructions);
                            }
                            zones::move_object(self.definitions, s, spell.object, Zone::Graveyard)?;
                        }
                        SpellKind::Creature
                        | SpellKind::VariableCreature { .. }
                        | SpellKind::VariableArtifact { .. }
                        | SpellKind::Permanent => {
                            return resolution::begin(
                                self.definitions,
                                s,
                                spell,
                                vec![Instruction::EnterPermanent],
                            );
                        }
                        SpellKind::Instructions {
                            ref instructions, ..
                        }
                        | SpellKind::Tiered {
                            ref instructions, ..
                        }
                        | SpellKind::ModalInstructions {
                            ref instructions, ..
                        }
                        | SpellKind::TriggeredAbility {
                            ref instructions, ..
                        }
                        | SpellKind::Ability {
                            ref instructions, ..
                        } => {
                            let instructions = instructions.clone();
                            return resolution::begin(self.definitions, s, spell, instructions);
                        }
                    }
                    state_based_actions(self.definitions, s)?;
                    s.state.priority = s.active;
                } else {
                    mana_payment::empty(s);
                    if s.turn.is_some() {
                        turns::advance(self.definitions, s)?;
                    } else {
                        s.progress = Progress::BeginningCombat;
                    }
                }
            }
            Action::DeclareAttacks { .. }
            | Action::DeclareAttackers { .. }
            | Action::DeclareBlockers { .. }
            | Action::AssignCombatDamage { .. }
            | Action::Discard { .. }
            | Action::Mulligan { .. }
            | Action::Bottom { .. } => unreachable!("handled before priority"),
            Action::PayWithManaAbilities { .. }
            | Action::KeepLegend { .. }
            | Action::ChooseTriggerTarget { .. }
            | Action::ChooseTriggerDamage { .. }
            | Action::OrderTriggers { .. }
            | Action::Resolve { .. }
            | Action::ResolveSiege { .. } => {
                unreachable!("handled before priority")
            }
        }
        Ok(())
    }
}
fn can_pay(cost: &ManaCost, available: &[u16; 6]) -> bool {
    cost.mana_payment(*available).is_some()
}
fn legal_target(definitions: &Definitions, state: &State, target: Target) -> bool {
    match target {
        Target::Player(_) => true,
        Target::Object(id) => {
            creature_stats(definitions, state, id).is_some()
                || damageable::is_type(definitions, state, id, CardType::Planeswalker)
                || damageable::is_type(definitions, state, id, CardType::Battle)
        }
    }
}
fn counter_target(
    definitions: &Definitions,
    s: &mut Snapshot,
    target: Target,
    effect: &Effect,
) -> Result<(), Error> {
    let Target::Object(id) = target else {
        return Err(Error::Target);
    };
    if let Effect::CounterIfColor { color } = effect
        && !continuous::colors(definitions, &s.state, id).contains(color)
    {
        return Ok(());
    }
    let index = s
        .stack
        .iter()
        .position(|spell| spell.object == id)
        .ok_or(Error::Target)?;
    if !countering::permits(definitions, s, &s.stack[index]) {
        return Ok(());
    }
    let removed = s.stack.remove(index);
    if !removed.kind.is_ability() {
        zones::move_object(
            definitions,
            s,
            id,
            if *effect == Effect::CounterNoncreatureAndExile {
                Zone::Exile
            } else {
                Zone::Graveyard
            },
        )?;
    }
    Ok(())
}
fn spell_target(
    definitions: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    effect: &Effect,
    target: Target,
) -> bool {
    targeting::permits(definitions, s, source, target)
        && match (effect, target) {
            (
                Effect::TargetOpponentExilesCreatureAndGraveyard
                | Effect::TargetOpponentExilesGreatestManaValuePermanent
                | Effect::TargetOpponentDiscard { .. }
                | Effect::RevealOpponentHandDiscardNoncreatureNonland,
                Target::Player(player),
            ) => player != source.controller,
            (Effect::GiveControlOfPermanent, Target::Object(id)) => {
                s.state.objects.get(&id).is_some_and(|o| {
                    o.zone == Zone::Battlefield && o.controller == source.controller
                })
            }
            (Effect::CopyPermanentToSource { .. }, Target::Object(target)) => {
                source
                    .object
                    .is_none_or(|id| id != target && s.state.objects[&id].zone == Zone::Battlefield)
                    && effect_target(definitions, s, effect, Target::Object(target))
            }
            (Effect::Enchant, Target::Object(target)) => source.object.is_some_and(|id| {
                attachments::spell_recipient(definitions, s, id, source.controller, target)
            }),
            (
                Effect::DestroyOpponentPermanentThenMaySearchBasicLand
                | Effect::DestroyOpponentPermanentThenMaySearchLand,
                Target::Object(id),
            ) => s.state.objects.get(&id).is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && o.controller != source.controller
                    && (destruction::artifact_or_enchantment(definitions, &s.state, id)
                        || continuous::nonbasic(definitions, &s.state, id))
            }),
            (
                Effect::DestroyOpponentArtifactOrLandThenMaySearchBasicLandTappedAndDraw,
                Target::Object(id),
            ) => s.state.objects.get(&id).is_some_and(|object| {
                object.zone == Zone::Battlefield
                    && object.controller != source.controller
                    && continuous::types(definitions, &s.state, id)
                        .iter()
                        .any(|kind| matches!(kind, CardType::Artifact | CardType::Land))
            }),
            (Effect::DestroyOpponentPermanentAndLoseLife { types }, Target::Object(id)) => {
                s.state.objects.get(&id).is_some_and(|o| {
                    o.zone == Zone::Battlefield
                        && o.controller != source.controller
                        && !types.is_disjoint(&continuous::types(definitions, &s.state, id))
                })
            }
            (Effect::ExchangeControlForEnergy { .. }, Target::Object(id)) => {
                damageable::is_type(definitions, &s.state, id, CardType::Creature)
                    && s.state.objects[&id].controller != source.controller
            }
            (
                Effect::GrantManaFlashback
                | Effect::ReturnOwnGraveyardSpellWithMana { .. }
                | Effect::MayPutOwnGraveyardSpellOnLibraryTop,
                Target::Object(id),
            ) => {
                s.state
                    .objects
                    .get(&id)
                    .is_some_and(|o| o.owner == source.controller)
                    && effect_target(definitions, s, effect, target)
            }
            (Effect::ReturnOpponentCreature, Target::Object(id)) => {
                damageable::is_type(definitions, &s.state, id, CardType::Creature)
                    && s.state.objects[&id].controller != source.controller
            }
            (Effect::CounterSpellByControllerGraveyardSize, Target::Object(id)) => {
                source.spell_object() != Some(id)
                    && s.stack
                        .iter()
                        .find(|spell| spell.object == id && !spell.kind.is_ability())
                        .is_some_and(|spell| {
                            within_controller_graveyard_size(
                                definitions,
                                s,
                                source,
                                &s.state.objects[&id],
                                spell.controller,
                            )
                        })
            }
            (
                Effect::ReturnOwnGraveyardCreatureToBattlefield { maximum_mana_value },
                Target::Object(id),
            ) => s.state.objects.get(&id).is_some_and(|object| {
                object.zone == Zone::Graveyard
                    && object.owner == source.controller
                    && object.is_card()
                    && continuous::types(definitions, &s.state, id).contains(&CardType::Creature)
                    && s.mana_value(definitions, object) <= *maximum_mana_value
            }),
            (Effect::DestroyOpponentArtifactOrEnchantment, Target::Object(id)) => {
                destruction::artifact_or_enchantment(definitions, &s.state, id)
                    && s.state.objects[&id].controller != source.controller
            }
            (Effect::DestroyCreatureByControllerGraveyardSize, Target::Object(id)) => {
                s.state.objects.get(&id).is_some_and(|creature| {
                    creature.zone == Zone::Battlefield
                        && continuous::types(definitions, &s.state, id)
                            .contains(&CardType::Creature)
                        && within_controller_graveyard_size(
                            definitions,
                            s,
                            source,
                            creature,
                            creature.controller,
                        )
                })
            }
            (
                Effect::ReturnOpponentNonlandPermanent
                | Effect::ReturnOpponentNonlandPermanentWithGift { .. }
                | Effect::ReturnOpponentSpellOrNonlandPermanent,
                Target::Object(id),
            ) => {
                (nonland_permanent(definitions, s, id)
                    && s.state.objects[&id].controller != source.controller)
                    || (*effect == Effect::ReturnOpponentSpellOrNonlandPermanent
                        && source.object != Some(id)
                        && s.stack.iter().any(|spell| {
                            spell.object == id
                                && !spell.kind.is_ability()
                                && spell.controller != source.controller
                        }))
            }
            _ => effect_target(definitions, s, effect, target),
        }
}
fn within_controller_graveyard_size(
    definitions: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    target: &crate::Object,
    controller: Player,
) -> bool {
    let value = s.mana_value(definitions, target) as usize;
    // CR 601.2a: a card being cast has already left its graveyard by target selection.
    let announcing = source.spell_object();
    characteristics::graveyard_cards(&s.state, Some(controller))
        .filter(|card| announcing != Some(card.id))
        .take(value)
        .count()
        == value
}
fn nonland_permanent(defs: &Definitions, s: &Snapshot, id: ObjectId) -> bool {
    s.state.objects.get(&id).is_some_and(|o| {
        o.zone == Zone::Battlefield
            && !continuous::types(defs, &s.state, id).contains(&CardType::Land)
    })
}

fn effect_target(definitions: &Definitions, s: &Snapshot, effect: &Effect, target: Target) -> bool {
    match effect {
        Effect::CopyInstantOrSorcery { .. } => {
            matches!(target, Target::Object(id) if stack_copy::instant_or_sorcery(definitions, s, id).is_some())
        }
        Effect::CopyAbility { .. } => {
            matches!(target, Target::Object(id) if stack_copy::ability(s, id).is_some())
        }
        Effect::CopyCardAndMayCast { zone, .. } => {
            matches!(target, Target::Object(id) if card_copy::template(definitions, s, id, *zone).is_some())
        }
        Effect::CopyPermanentToSource { template_type } => {
            matches!(target, Target::Object(id)
                if permanent_copy::template(definitions, s, id, *template_type))
        }
        Effect::Enchant
        | Effect::DestroyOpponentPermanentThenMaySearchBasicLand
        | Effect::DestroyOpponentPermanentThenMaySearchLand
        | Effect::DestroyOpponentArtifactOrLandThenMaySearchBasicLandTappedAndDraw
        | Effect::DestroyOpponentPermanentAndLoseLife { .. }
        | Effect::ExchangeControlForEnergy { .. }
        | Effect::ReturnOpponentNonlandPermanent
        | Effect::ReturnOpponentNonlandPermanentWithGift { .. }
        | Effect::ReturnOpponentCreature
        | Effect::ReturnOpponentSpellOrNonlandPermanent
        | Effect::TargetOpponentExilesCreatureAndGraveyard
        | Effect::TargetOpponentExilesGreatestManaValuePermanent
        | Effect::CounterSpellByControllerGraveyardSize
        | Effect::DestroyCreatureByControllerGraveyardSize
        | Effect::TargetOpponentDiscard { .. }
        | Effect::RevealOpponentHandDiscardNoncreatureNonland
        | Effect::DrawThenDiscard { .. }
        | Effect::SurveilThenDraw { .. }
        | Effect::LookKeepOneAndGraveyard { .. }
        | Effect::DamageEachCreatureAndPlaneswalker { .. }
        | Effect::DestroyArtifactsWithManaValueAtMost { .. }
        | Effect::EachOpponentSacrifices { .. } => false,
        Effect::Fortify => matches!(target, Target::Object(id)
            if attachments::Kind::Fortification.recipient(definitions, s, id)),
        Effect::ChangeCharacteristics { target_type, .. } => {
            matches!(target,Target::Object(id) if s.state.objects.get(&id).is_some_and(|o|o.zone==Zone::Battlefield && target_type.is_none_or(|t|continuous::has_type(definitions,&s.state,id,t))))
        }
        Effect::GainControlOfPermanent { types, .. } => {
            matches!(target, Target::Object(id) if s.state.objects.get(&id)
                .is_some_and(|o| o.zone == Zone::Battlefield)
                && continuous::has_any_type(definitions, &s.state, id, |t| types.contains(&t)))
        }
        Effect::TapArtifactOrCreatureAndStun { .. } => matches!(target, Target::Object(id)
            if damageable::is_type(definitions, &s.state, id, CardType::Artifact)
                || damageable::is_type(definitions, &s.state, id, CardType::Creature)),
        Effect::TapCreatureAndStun { .. } => matches!(target, Target::Object(id)
            if damageable::is_type(definitions, &s.state, id, CardType::Creature)),
        Effect::SearchGraveyardCardName => named_search::legal_target(definitions, s, target),
        Effect::ReanimateCreatureAndLoseLife => matches!(target, Target::Object(id)
        if s.state.objects.get(&id).is_some_and(|object| {
            object.zone == Zone::Graveyard && object.is_card()
                && continuous::has_type(definitions, &s.state, id, CardType::Creature)
        })),
        Effect::ReturnOwnGraveyardCreatureToBattlefield { .. } => {
            matches!(target, Target::Object(_))
        }
        Effect::ExileGraveyardCard | Effect::ExileLinkedGraveyardCard { .. } => {
            matches!(target, Target::Object(id)
            if s.state.objects.get(&id).is_some_and(|o| o.zone == Zone::Graveyard && o.is_card()))
        }
        Effect::ExileNonartifactCreaturesAndDamageCaster { .. } => {
            matches!(target, Target::Object(id)
            if damageable::is_type(definitions, &s.state, id, CardType::Creature)
                && !damageable::is_type(definitions, &s.state, id, CardType::Artifact))
        }
        Effect::GiveControlOfPermanent
        | Effect::DrainPlayer { .. }
        | Effect::DamagePlayerByHandSize
        | Effect::MillTargetThenDraw { .. }
        | Effect::MillTargetAndExileOpponentsGraveyards { .. }
        | Effect::TargetPlayerDiscard { .. }
        | Effect::TargetPlayerSacrifices { .. }
        | Effect::LookAndDelayedDraw { .. }
        | Effect::LookAtRandomHandCardAndDelayedDraw { .. }
        | Effect::ExileTargetGraveyard
        | Effect::ReturnArtifactsOwnedByTarget
        | Effect::RevealHandDiscardNonland { .. }
        | Effect::NameNonlandAndDiscard
        | Effect::GainControlOfSource => {
            matches!(target, Target::Player(_))
        }
        Effect::ReturnLegendaryCreature => matches!(target, Target::Object(id)
            if creature_stats(definitions, &s.state, id).is_some()
            && s.state.objects.contains_key(&id)
            && continuous::is_legendary(definitions, &s.state, id)),
        Effect::GrantManaFlashback
        | Effect::ReturnGraveyardSpell
        | Effect::ReturnOwnGraveyardSpellWithMana { .. }
        | Effect::MayPutOwnGraveyardSpellOnLibraryTop => {
            matches!(target, Target::Object(id) if s.state.objects.get(&id).is_some_and(|o| {
                o.zone == Zone::Graveyard && o.is_card()
                    && characteristics::is_instant_or_sorcery(definitions, &s.state, id)
            }))
        }
        Effect::Damage { .. }
        | Effect::DamageEachTarget { .. }
        | Effect::DamageThen { .. }
        | Effect::ReplaceDamageUntilEndOfTurn { .. } => legal_target(definitions, &s.state, target),
        Effect::DamageToCreatureOrPlaneswalker { .. }
        | Effect::DivideDamageAmongCreaturesAndPlaneswalkers { .. } => {
            matches!(target, Target::Object(id)
            if creature_stats(definitions, &s.state, id).is_some()
                || damageable::is_type(definitions, &s.state, id, CardType::Planeswalker))
        }
        Effect::PutCreatureOnLibraryTop => matches!(target, Target::Object(id)
            if damageable::is_type(definitions, &s.state, id, CardType::Creature)),
        Effect::DestroyCreatureNotOfColor { color, .. } => matches!(target, Target::Object(id)
            if damageable::is_type(definitions, &s.state, id, CardType::Creature)
                && !continuous::has_color(definitions, &s.state, id, *color)),
        // CR 700.12: any one of these current creature subtypes makes an outlaw.
        Effect::DestroyNonOutlawCreature => matches!(target, Target::Object(id)
            if characteristics::creature_subtypes(definitions, &s.state, id).is_some_and(|types|
                !types.iter().any(|kind| matches!(kind.as_str(),
                    "Assassin" | "Mercenary" | "Pirate" | "Rogue" | "Warlock")))),
        Effect::DestroyColoredCreatureOrPlaneswalker { color, .. } => {
            matches!(target, Target::Object(id) if s.state.objects.get(&id).is_some_and(|object| {
                object.zone == Zone::Battlefield
                    && continuous::has_color(definitions, &s.state, id, *color)
                    && continuous::has_any_type(definitions, &s.state, id, |kind| {
                        matches!(kind, CardType::Creature | CardType::Planeswalker)
                    })
            }))
        }
        Effect::DestroyCreatureOrPlaneswalkerThenMaySearchBasicLandTapped => {
            matches!(target, Target::Object(id)
                if damageable::is_type(definitions, &s.state, id, CardType::Creature)
                    || damageable::is_type(definitions, &s.state, id, CardType::Planeswalker))
        }
        Effect::DestroyNonlandPermanentWithManaValueAtMost { maximum } => {
            matches!(target, Target::Object(id)
                if nonland_permanent(definitions, s, id)
                    && s.mana_value(definitions, &s.state.objects[&id]) <= *maximum)
        }
        Effect::DestroyPermanentWithTypes {
            types,
            maximum_mana_value,
        } => matches!(target, Target::Object(id) if s.state.objects.get(&id).is_some_and(|o| {
            o.zone == Zone::Battlefield
                && maximum_mana_value.is_none_or(|limit| s.mana_value(definitions, o) <= limit)
                && !types.is_disjoint(&continuous::types(definitions, &s.state, id))
        })),
        Effect::Equip
        | Effect::DestroyCreatureByManaValue { .. }
        | Effect::ExchangeControlOrSacrificeSource
        | Effect::DamageCreature { .. }
        | Effect::ExileCreatureThenMaySearchBasicLand
        | Effect::ExileCreatureAndGainLife => {
            matches!(target, Target::Object(id)
            if creature_stats(definitions, &s.state, id).is_some())
        }
        Effect::ReturnPermanentWithTypes { types } => {
            matches!(target, Target::Object(id) if s.state.objects.get(&id).is_some_and(|object| {
                object.zone == Zone::Battlefield
                    && !types.is_disjoint(&continuous::types(definitions, &s.state, id))
            }))
        }
        Effect::ReturnNonlandPermanent | Effect::ReturnNonlandPermanentAndDrawIfControlled => {
            matches!(target, Target::Object(id) if nonland_permanent(definitions, s, id))
        }
        Effect::DestroyPermanent { .. } | Effect::RegeneratePermanent => matches!(target,
            Target::Object(id) if s.state.objects.get(&id).is_some_and(|o| o.zone == Zone::Battlefield)),
        Effect::DestroyNonbasicLand => matches!(target, Target::Object(id)
            if s.state.objects.get(&id).is_some_and(|o| o.zone == Zone::Battlefield
                && continuous::nonbasic(definitions,&s.state,o.id))),
        Effect::ExilePermanentOfAnyColor { colors } => matches!(target, Target::Object(id)
            if s.state.objects.get(&id).is_some_and(|object| object.zone == Zone::Battlefield)
                && !colors.is_disjoint(&continuous::colors(definitions, &s.state, id))),
        Effect::ExileArtifactEnchantmentOrLargeCreature { minimum_power } => {
            matches!(target, Target::Object(id)
                if destruction::artifact_or_enchantment(definitions, &s.state, id)
                    || creature_stats(definitions, &s.state, id)
                        .is_some_and(|(power, _)| power >= *minimum_power))
        }
        Effect::DestroyArtifact => {
            matches!(target,Target::Object(id) if s.state.objects.get(&id).is_some_and(|o|o.zone==Zone::Battlefield && continuous::has_type(definitions,&s.state,o.id,CardType::Artifact)))
        }
        Effect::DestroyArtifactOrEnchantmentAndGrantLife { .. }
        | Effect::DestroyOpponentArtifactOrEnchantment
        | Effect::DestroyArtifactOrEnchantment => matches!(target, Target::Object(id)
            if destruction::artifact_or_enchantment(definitions, &s.state, id)),
        Effect::DestroyCreatureOrEnchantment { .. } => matches!(target, Target::Object(id)
            if s.state.objects.get(&id).is_some_and(|o| o.zone == Zone::Battlefield)
                && continuous::has_any_type(definitions, &s.state, id, |t| {
                    matches!(t, CardType::Creature | CardType::Enchantment)
                })),
        Effect::DestroyIfColor { .. } | Effect::DestroyPermanentOfColor { .. } => {
            matches!(target, Target::Object(id) if s.state.objects.get(&id).is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && match effect {
                        Effect::DestroyPermanentOfColor { color } => {
                            continuous::has_color(definitions, &s.state, id, *color)
                        }
                        _ => true,
                    }
            }))
        }
        Effect::CounterTriggeredOrColorless => {
            matches!(target, Target::Object(id) if s.stack.iter().any(|item| item.object == id && (item.kind.is_triggered_ability() || (!item.kind.is_ability() && s.state.objects.get(&id).is_some_and(|o| continuous::is_colorless(definitions,&s.state,o.id))))))
        }
        Effect::CounterAbility => {
            matches!(target,Target::Object(id) if s.stack.iter().any(|item|item.object==id && item.kind.is_ability()))
        }
        Effect::Counter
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
        | Effect::CounterSpellOfColor { .. } => {
            matches!(target, Target::Object(id)
            if s.stack.iter().any(|spell| spell.object == id && !spell.kind.is_ability())
                && match effect {
                    Effect::CounterSpellAndCreateToken { types, .. } => {
                        !types.is_disjoint(&continuous::types(definitions, &s.state, id))
                    }
                    Effect::CounterSpellWithManaValueAtMost { maximum } => {
                        s.state.objects.get(&id).is_some_and(|object|
                            s.mana_value(definitions, object) <= *maximum)
                    }
                    Effect::CounterSpellWithManaValue { value } => {
                        s.state.objects.get(&id).is_some_and(|object|
                            s.mana_value(definitions, object) == *value)
                    }
                    Effect::CounterCreatureSpellByStats { maximum } => {
                        characteristics::creature_spell_stats(definitions, &s.state, id)
                            .is_some_and(|(power, toughness)| power <= *maximum || toughness <= *maximum)
                    }
                    Effect::CounterSpellOfColor { color } => {
                        continuous::has_color(definitions, &s.state, id, *color)
                    }
                    Effect::CounterInstantOrSorceryUnlessPay { .. } => {
                        characteristics::is_instant_or_sorcery(definitions, &s.state, id)
                    }
                    Effect::CounterNoncreatureAndExile | Effect::CounterNoncreatureUnlessPay { .. } => {
                        s.state.objects.contains_key(&id)
                            && !continuous::has_type(definitions, &s.state, id, CardType::Creature)
                    }
                    _ => true,
                })
        }
    }
}
fn state_based_actions(definitions: &Definitions, s: &mut Snapshot) -> Result<bool, Error> {
    legends::state_based_actions(definitions, s, None)
}

fn deal_damage(
    defs: &Definitions,
    s: &mut Snapshot,
    source: &prevention::Source,
    target: Target,
    amount: u32,
) -> Result<u32, Error> {
    Ok(deal_damage_batch(
        defs,
        s,
        &[prevention::Damage {
            source,
            target,
            amount,
        }],
    )?[0]
        .amount)
}

fn deal_damage_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    events: &[prevention::Damage<'_>],
) -> Result<Vec<DamageEvent>, Error> {
    let results = prevention::plan(defs, s, events)?;
    for (result, event) in results.iter().zip(events) {
        prevention::apply_result(defs, s, event.source, *result)?;
    }
    Ok(results)
}

fn apply_damage(
    defs: &Definitions,
    s: &mut Snapshot,
    target: Target,
    amount: u32,
) -> Result<(), Error> {
    match target {
        Target::Player(player) => {
            life::lose(s, player, amount)?;
        }
        Target::Object(id) => {
            let object = s.state.objects.get(&id).ok_or(Error::Target)?;
            if object.zone != Zone::Battlefield {
                return Err(Error::Target);
            }
            let types = continuous::types(defs, &s.state, id);
            // A permanent with several of these types receives every applicable
            // result of damage (CR 120.3), rather than redirecting player damage.
            if types.contains(&CardType::Creature) {
                let damage = s.damage.entry(id).or_default();
                *damage = damage.checked_add(amount).ok_or(Error::Capacity)?;
            }
            for (kind, card_type) in [
                (crate::CounterKind::Loyalty, CardType::Planeswalker),
                (crate::CounterKind::Defense, CardType::Battle),
            ] {
                if types.contains(&card_type) {
                    if kind == crate::CounterKind::Defense {
                        siege::remove_defense(defs, s, id, amount)?;
                    } else {
                        s.state
                            .remove_counters(id, kind, amount)
                            .map_err(|_| Error::Object)?;
                    }
                }
            }
        }
    }
    Ok(())
}
fn validate_payment(
    cost: &ManaCost,
    payment: &[u16; 6],
    available: &[u16; 6],
) -> Result<(), Error> {
    cost.validate_mana_payment(*payment, *available)
}
#[cfg(test)]
mod tests {
    use super::*;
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
    fn setup() -> Setup {
        Setup {
            active: Player::One,
            life: [20, 20],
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
            ],
        }
    }
    fn cast(game: &mut Game<'_>, target: Player) {
        game.act(
            Player::One,
            &Action::TapForMana {
                source: ObjectId(1),
            },
        )
        .unwrap();
        game.act(
            Player::One,
            &Action::Cast {
                spell: ObjectId(2),
                target: Target::Player(target),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
    }
    #[test]
    fn spell_waits_for_both_passes_and_changes_identity() {
        let defs = definitions();
        let mut game = Game::new(&defs, &setup()).unwrap();
        cast(&mut game, Player::Two);
        assert_eq!(game.observe(Player::One).state.life, [20, 20]);
        assert_eq!(game.observe(Player::One).state.priority, Player::One);
        game.act(Player::One, &Action::Pass).unwrap();
        assert_eq!(game.observe(Player::Two).state.life, [20, 20]);
        game.act(Player::Two, &Action::Pass).unwrap();
        let view = game.observe(Player::One);
        assert_eq!(view.state.life, [20, 17]);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == ObjectId(4) && o.zone == Zone::Graveyard)
        );
    }
    #[test]
    fn unpaid_cast_and_out_of_priority_actions_are_atomic() {
        let defs = definitions();
        let mut game = Game::new(&defs, &setup()).unwrap();
        let before = game.snapshot().clone();
        assert_eq!(
            game.act(
                Player::One,
                &Action::Cast {
                    spell: ObjectId(2),
                    target: Target::Player(Player::Two),
                    payment: [0; 6]
                }
            ),
            Err(Error::Payment)
        );
        assert_eq!(game.snapshot(), &before);
        assert_eq!(game.act(Player::Two, &Action::Pass), Err(Error::Priority));
        assert_eq!(game.snapshot(), &before);
    }
    #[test]
    fn damage_can_target_self() {
        let defs = definitions();
        let mut game = Game::new(&defs, &setup()).unwrap();
        cast(&mut game, Player::One);
        game.act(Player::One, &Action::Pass).unwrap();
        game.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(game.observe(Player::One).state.life, [17, 20]);
    }
    #[test]
    fn phase_boundary_is_not_a_draw() {
        let defs = definitions();
        let mut game = Game::new(&defs, &setup()).unwrap();
        game.act(
            Player::One,
            &Action::TapForMana {
                source: ObjectId(1),
            },
        )
        .unwrap();
        game.act(Player::One, &Action::Pass).unwrap();
        game.act(Player::Two, &Action::Pass).unwrap();
        let view = game.observe(Player::One);
        assert_eq!(view.progress, Progress::BeginningCombat);
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert_eq!(game.act(Player::One, &Action::Pass), Err(Error::Finished));
    }
    #[test]
    fn lethal_damage_finishes_after_resolution() {
        let defs = definitions();
        let mut initial = setup();
        initial.life[1] = 3;
        let mut game = Game::new(&defs, &initial).unwrap();
        cast(&mut game, Player::Two);
        game.act(Player::One, &Action::Pass).unwrap();
        game.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(
            game.observe(Player::One).progress,
            Progress::Winner(Player::One)
        );
    }
    #[test]
    fn responding_spell_resolves_first_and_active_player_regains_priority() {
        let defs = definitions();
        let mut initial = setup();
        initial.objects.extend([
            SetupObject {
                card: "Mountain".into(),
                owner: Player::Two,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "Lightning Bolt".into(),
                owner: Player::Two,
                zone: Zone::Hand,
            },
        ]);
        let mut game = Game::new(&defs, &initial).unwrap();
        cast(&mut game, Player::Two);
        game.act(Player::One, &Action::Pass).unwrap();
        game.act(
            Player::Two,
            &Action::TapForMana {
                source: ObjectId(3),
            },
        )
        .unwrap();
        game.act(
            Player::Two,
            &Action::Cast {
                spell: ObjectId(4),
                target: Target::Player(Player::One),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        game.act(Player::Two, &Action::Pass).unwrap();
        game.act(Player::One, &Action::Pass).unwrap();
        let view = game.observe(Player::One);
        assert_eq!(view.state.life, [17, 20]);
        assert_eq!(view.state.priority, Player::One);
        assert_eq!(view.stack.len(), 1);
        game.act(Player::One, &Action::Pass).unwrap();
        game.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(game.observe(Player::One).state.life, [17, 17]);
    }
    #[test]
    fn explicit_generic_payment_cannot_overpay() {
        let cost = ManaCost {
            hybrid: [0; 10],
            phyrexian: [0; 5],
            generic: 2,
            required: [0, 1, 0, 0, 0, 0],
            any_color: false,
        };
        assert!(validate_payment(&cost, &[1, 1, 0, 1, 0, 0], &[1, 2, 0, 1, 0, 0]).is_ok());
        assert_eq!(
            validate_payment(&cost, &[1, 2, 0, 1, 0, 0], &[1, 2, 0, 1, 0, 0]),
            Err(Error::Payment)
        );
    }
    #[test]
    fn incremental_prompts_follow_priority_payment_and_object_identity() {
        let defs = definitions();
        let mut game = Game::new(&defs, &setup()).unwrap();
        assert_eq!(game.priority_prompt(Player::Two), Err(Error::Priority));
        assert_eq!(
            game.cast_prompt(Player::One, ObjectId(2)),
            Err(Error::Payment)
        );
        let initial = game.priority_prompt(Player::One).unwrap();
        assert_eq!(initial.mana_sources, vec![ObjectId(1)]);
        assert!(initial.spells.is_empty());
        game.act(
            Player::One,
            &Action::TapForMana {
                source: ObjectId(1),
            },
        )
        .unwrap();
        let ready = game.priority_prompt(Player::One).unwrap();
        assert!(ready.mana_sources.is_empty());
        assert_eq!(ready.spells, vec![ObjectId(2)]);
        let cast = game.cast_prompt(Player::One, ObjectId(2)).unwrap();
        assert_eq!(
            cast.targets,
            vec![Target::Player(Player::One), Target::Player(Player::Two)]
        );
        let action = Action::Cast {
            spell: cast.spell,
            target: cast.targets[1],
            payment: cast.cost.required,
        };
        game.act(Player::One, &action).unwrap();
        let before = game.snapshot().clone();
        assert_eq!(game.act(Player::One, &action), Err(Error::Object));
        assert_eq!(game.snapshot(), &before);
        assert_eq!(
            game.cast_prompt(Player::One, cast.spell),
            Err(Error::Object)
        );
        for _ in 0..2 {
            game.act(Player::One, &Action::Pass).unwrap();
            game.act(Player::Two, &Action::Pass).unwrap();
        }
        assert_eq!(game.priority_prompt(Player::One), Err(Error::Finished));
    }
    #[test]
    fn prompts_and_observations_do_not_depend_on_hidden_card_names() {
        let defs = definitions();
        let mut a = setup();
        a.objects.extend([
            SetupObject {
                card: "Mountain".into(),
                owner: Player::Two,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "Lightning Bolt".into(),
                owner: Player::One,
                zone: Zone::Library,
            },
        ]);
        let mut b = a.clone();
        b.objects[2].card = "Lightning Bolt".into();
        b.objects[3].card = "Mountain".into();
        let first = Game::new(&defs, &a).unwrap();
        let second = Game::new(&defs, &b).unwrap();
        assert_ne!(first.snapshot(), second.snapshot());
        assert_eq!(first.observe(Player::One), second.observe(Player::One));
        assert_eq!(
            first.priority_prompt(Player::One),
            second.priority_prompt(Player::One)
        );
        let before = first.snapshot().clone();
        assert_eq!(first.snapshot().state.inspect().len(), 4);
        assert_eq!(first.snapshot(), &before);
        assert_eq!(first.observe(Player::One), second.observe(Player::One));
    }
    #[test]
    fn affordable_prompt_matches_exhaustive_small_pool_payments() {
        // Independent bounded enumeration tests the cheap existence check without
        // putting this combinatorial work in the decision interface.
        for encoded in 0u32..729 {
            let mut available = [0; 6];
            let mut n = encoded;
            for slot in &mut available {
                *slot = (n % 3) as u16;
                n /= 3;
            }
            for generic in 0..5 {
                let cost = ManaCost {
                    any_color: false,
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0, 1, 0, 1, 0, 0],
                    generic,
                };
                let mut payment = [0; 6];
                let mut found = false;
                loop {
                    found |= validate_payment(&cost, &payment, &available).is_ok();
                    let mut index = 0;
                    while index < 6 && payment[index] == available[index] {
                        payment[index] = 0;
                        index += 1;
                    }
                    if index == 6 {
                        break;
                    }
                    payment[index] += 1;
                }
                assert_eq!(can_pay(&cost, &available), found, "{cost:?} {available:?}");
            }
        }
    }
}

#[cfg(test)]
mod removal_tests {
    use super::*;
    #[test]
    fn bounce_checks_current_controller_returns_to_owner_and_rolls_back_failed_draw_allocation() {
        let defs = Definitions::from([
            (
                "bounce".into(),
                Definition::TargetedSpell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Sorcery,
                    effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
                },
            ),
            (
                "creature".into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    abilities: Default::default(),
                    cost: ManaCost::default(),
                    stats: Stats::Fixed {
                        power: 3,
                        toughness: 4,
                    },
                    keywords: BTreeSet::new(),
                },
            ),
        ]);
        for controller in [Player::One, Player::Two] {
            for capacity_failure in [false, true] {
                let mut g = Game::with_turns(
                    &defs,
                    &Setup {
                        active: Player::One,
                        life: [20, 20],
                        objects: vec![
                            SetupObject {
                                card: "bounce".into(),
                                owner: Player::One,
                                zone: Zone::Hand,
                            },
                            SetupObject {
                                card: "creature".into(),
                                owner: Player::Two,
                                zone: Zone::Battlefield,
                            },
                            SetupObject {
                                card: "creature".into(),
                                owner: Player::One,
                                zone: Zone::Library,
                            },
                        ],
                    },
                )
                .unwrap();
                g.act(
                    Player::One,
                    &Action::Cast {
                        spell: ObjectId(1),
                        target: Target::Object(ObjectId(2)),
                        payment: [0; 6],
                    },
                )
                .unwrap();
                // Fixture-only changes in response: no control-changing card is certified.
                let target = g.snapshot.state.objects.get_mut(&ObjectId(2)).unwrap();
                target.controller = controller;
                target.tapped = true;
                g.snapshot.damage.insert(ObjectId(2), 2);
                g.act(Player::One, &Action::Pass).unwrap();
                if capacity_failure {
                    g.snapshot.state.next_id = u64::MAX - 1;
                }
                let before = g.snapshot().clone();
                let result = g.act(Player::Two, &Action::Pass);
                if capacity_failure {
                    // Bounce allocates successfully; draw (or spell graveyard move) fails.
                    assert_eq!(result, Err(Error::Capacity));
                    assert_eq!(g.snapshot(), &before);
                } else {
                    result.unwrap();
                    let owner_view = g.observe(Player::Two);
                    let returned = &owner_view.state.own_hand[0];
                    assert_eq!(returned.controller, Player::Two);
                    assert_ne!(returned.id, ObjectId(2));
                    assert!(!returned.tapped);
                    assert!(!g.snapshot.damage.contains_key(&ObjectId(2)));
                    assert_eq!(
                        g.observe(Player::One).state.hand_sizes,
                        [usize::from(controller == Player::One), 1]
                    );
                }
            }
        }
    }
    #[test]
    fn exile_uses_previous_controller_and_life_overflow_rolls_back_resolution() {
        let defs = Definitions::from([
            (
                "removal".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::ExileCreatureAndGainLife,
                },
            ),
            (
                "creature".into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    abilities: Default::default(),
                    cost: ManaCost::default(),
                    stats: Stats::Fixed {
                        power: 3,
                        toughness: 4,
                    },
                    keywords: BTreeSet::new(),
                },
            ),
        ]);
        for initial_life in [20, i32::MAX] {
            let mut g = Game::with_turns(
                &defs,
                &Setup {
                    active: Player::One,
                    life: [20, initial_life],
                    objects: vec![
                        SetupObject {
                            card: "removal".into(),
                            owner: Player::One,
                            zone: Zone::Hand,
                        },
                        SetupObject {
                            card: "creature".into(),
                            owner: Player::One,
                            zone: Zone::Battlefield,
                        },
                    ],
                },
            )
            .unwrap();
            // Fixture-only control change: no control-changing card is claimed supported.
            g.snapshot
                .state
                .objects
                .get_mut(&ObjectId(2))
                .unwrap()
                .controller = Player::Two;
            g.act(
                Player::One,
                &Action::Cast {
                    spell: ObjectId(1),
                    target: Target::Object(ObjectId(2)),
                    payment: [0; 6],
                },
            )
            .unwrap();
            g.act(Player::One, &Action::Pass).unwrap();
            let before = g.snapshot().clone();
            let result = g.act(Player::Two, &Action::Pass);
            if initial_life == i32::MAX {
                assert_eq!(result, Err(Error::Capacity));
                assert_eq!(g.snapshot(), &before);
            } else {
                result.unwrap();
                let view = g.observe(Player::One);
                assert_eq!(view.state.life, [20, 23]);
                let exiled = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.zone == Zone::Exile)
                    .unwrap();
                assert_eq!(exiled.owner, Player::One);
                assert_eq!(exiled.controller, Player::One);
            }
        }
    }
}

#[cfg(test)]
#[path = "game/veil_tests.rs"]
mod veil_tests;
