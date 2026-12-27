//! Printed bases and supported live characteristic queries. Runtime effects are
//! evaluated by `continuous`; the bounded legacy path remains the fast fallback.
use super::*;

/// The represented card or token, its current physical face, and the definition
/// supplying its copiable values. Names identify entries in `Definitions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectFaces<'a> {
    pub original: &'a str,
    pub underlying: &'a str,
    pub effective: &'a str,
    pub copying: bool,
    pub copies_back_face: bool,
    pub permanent_copy: Option<PermanentCopyProvenance>,
}

impl ObjectFaces<'_> {
    pub fn definition(self, defs: &Definitions) -> &Definition {
        &defs[self.effective]
    }

    pub fn is_back_face_up(self) -> bool {
        self.underlying != self.original
    }

    pub(super) fn effective_back_face(self) -> bool {
        if self.copying {
            self.copies_back_face
        } else {
            self.is_back_face_up()
        }
    }

    pub fn mana_cost(self, defs: &Definitions) -> Option<&ManaCost> {
        if self.effective_back_face() {
            None
        } else {
            self.definition(defs).mana_cost()
        }
    }

    /// Mana value from the face and its copiable values, before a stack X choice.
    /// CR 202.3b and 712.6. A nonmodal back face borrows the front's value.
    /// A land face of a modal card uses its own value.
    pub fn mana_value(self, defs: &Definitions) -> u32 {
        if self.effective_back_face()
            && !matches!(self.definition(defs), Definition::ModalLandFace { .. })
        {
            if self.copies_back_face {
                0
            } else {
                defs[self.original].mana_value()
            }
        } else {
            self.definition(defs).mana_value()
        }
    }

    pub fn colors(self, defs: &Definitions) -> BTreeSet<Color> {
        if defs.has_devoid(self.effective) {
            return BTreeSet::new();
        }
        self.copiable_colors(defs)
    }

    pub(super) fn copiable_colors(self, defs: &Definitions) -> BTreeSet<Color> {
        if self.effective_back_face() {
            defs.color_indicator(self.effective)
                .cloned()
                .unwrap_or_default()
        } else {
            defs.copiable_colors(self.effective)
        }
    }
}

impl Snapshot {
    pub(super) fn mana_value(&self, defs: &Definitions, object: &crate::Object) -> u32 {
        let base = self.state.faces(object).mana_value(defs);
        if object.zone != Zone::Stack || !defs[&object.card].has_variable_mana_cost() {
            return base;
        }
        // CR 202.3e: X contributes only on the stack, including on a spell copy.
        base + u32::from(
            self.stack
                .iter()
                .find(|spell| spell.object == object.id)
                .and_then(Spell::announced_x)
                .unwrap_or(0),
        )
    }
}

impl State {
    pub fn object_faces(&self, id: ObjectId) -> Option<ObjectFaces<'_>> {
        self.objects.get(&id).map(|o| self.faces(o))
    }

    pub(super) fn faces<'a>(&'a self, object: &'a crate::Object) -> ObjectFaces<'a> {
        let uncopied = object.uncopied_face.as_deref().unwrap_or(&object.card);
        // These spells announce alternate characteristics without transforming
        // their underlying card.
        if let Some(card) = self
            .adventure_fronts
            .get(&object.id)
            .or(object.split_card.as_ref())
        {
            return ObjectFaces {
                original: card,
                underlying: card,
                effective: &object.card,
                copying: false,
                copies_back_face: false,
                permanent_copy: None,
            };
        }
        let original = self
            .transformed_fronts
            .get(&object.id)
            .map_or(uncopied, String::as_str);
        let face_up = matches!(object.zone, Zone::Stack | Zone::Battlefield);
        ObjectFaces {
            original,
            underlying: if face_up { uncopied } else { original },
            effective: if face_up { &object.card } else { original },
            copying: face_up && object.uncopied_face.is_some(),
            copies_back_face: face_up && object.copies_back_face,
            permanent_copy: object.permanent_copy.filter(|_| face_up),
        }
    }

    pub(super) fn set_back_face(&mut self, id: ObjectId, back: &str) {
        let object = self.objects.get_mut(&id).unwrap();
        debug_assert!(matches!(object.zone, Zone::Stack | Zone::Battlefield));
        debug_assert!(!self.transformed_fronts.contains_key(&id));
        // A copy effect continues to supply the same copiable values when
        // the underlying physical card changes faces (CR 701.27c–d).
        let face = object.uncopied_face.as_mut().unwrap_or(&mut object.card);
        let front = std::mem::replace(face, back.into());
        self.transformed_fronts.insert(id, front);
    }

    pub(super) fn back_face_for_transform<'a>(
        &self,
        defs: &'a Definitions,
        source: ObjectId,
    ) -> Option<&'a str> {
        let object = self.objects.get(&source)?;
        if object.zone != Zone::Battlefield || !object.is_card() {
            return None;
        }
        let faces = self.faces(object);
        // This instruction is for front-face triggers. If one copy already
        // changed the face, another copy of the ability cannot change it again.
        if faces.is_back_face_up() {
            return None;
        }
        let back = defs.transformed_back_face(faces.original)?;
        let types = defs[back].card_types();
        (!types.contains(&CardType::Instant) && !types.contains(&CardType::Sorcery)).then_some(back)
    }

    pub(super) fn set_adventure_spell(&mut self, id: ObjectId, spell: &str) {
        let object = self.objects.get_mut(&id).unwrap();
        debug_assert_eq!(object.zone, Zone::Stack);
        debug_assert!(!self.adventure_fronts.contains_key(&id));
        let front = std::mem::replace(&mut object.card, spell.into());
        self.adventure_fronts.insert(id, front);
    }

    pub(super) fn set_split_half(&mut self, id: ObjectId, half: &str) {
        let object = self.objects.get_mut(&id).unwrap();
        debug_assert_eq!(object.zone, Zone::Stack);
        debug_assert!(object.split_card.is_none());
        object.split_card = Some(std::mem::replace(&mut object.card, half.into()));
    }
}

impl Definition {
    pub(super) fn linked_front_face(&self) -> Option<&str> {
        match self {
            Self::CreatureBackFace { front_face, .. }
            | Self::PlaneswalkerBackFace { front_face, .. } => Some(front_face),
            _ => None,
        }
    }

    pub(super) fn printed_creature_keywords(&self) -> Option<&BTreeSet<Keyword>> {
        match self {
            Self::Creature { keywords, .. }
            | Self::CreatureBackFace { keywords, .. }
            | Self::TokenCreature { keywords, .. } => Some(keywords),
            _ => None,
        }
    }

    pub(super) fn printed_stats(&self) -> Option<&Stats> {
        match self {
            Self::Creature { stats, .. }
            | Self::CreatureBackFace { stats, .. }
            | Self::CreatureFixture { stats }
            | Self::CreatureLand { stats, .. }
            | Self::Vehicle { stats, .. }
            | Self::TokenCreature { stats, .. } => Some(stats),
            _ => None,
        }
    }

    /// Fixed printed mana symbols. An announced X belongs to the stack spell.
    /// Alternative and additional payments do not change the printed cost (CR 202.3, 118.9c).
    pub fn mana_cost(&self) -> Option<&ManaCost> {
        match self {
            Self::Planeswalker { cost, .. }
            | Self::NonSiegeBattle { cost, .. }
            | Self::Siege { cost, .. }
            | Self::ReplicateSpell { cost, .. }
            | Self::DividedCreatureDamage { cost, .. }
            | Self::ModalSpell { cost, .. }
            | Self::ModalSpellWithCondition { cost, .. }
            | Self::TieredSpell { cost, .. }
            | Self::SplitSpell { cost, .. }
            | Self::SplitSpellHalf { cost, .. }
            | Self::TargetedSpell { cost, .. }
            | Self::TargetedSpellWithDiscardOrLife { cost, .. }
            | Self::TargetedKickerSpell { cost, .. }
            | Self::GiftBounceSpell { cost, .. }
            | Self::TargetedStormSpell { cost, .. }
            | Self::Enchantment { cost, .. }
            | Self::Class { cost, .. }
            | Self::Equipment { cost, .. }
            | Self::Aura { cost, .. }
            | Self::Fortification { cost, .. }
            | Self::Artifact { cost, .. }
            | Self::VariableArtifact { cost, .. }
            | Self::Vehicle { cost, .. }
            | Self::Instant { cost, .. }
            | Self::AlternativeInstant { cost, .. }
            | Self::TargetedSpellWithAlternative { cost, .. }
            | Self::Spell { cost, .. }
            | Self::StormSpell { cost, .. }
            | Self::AlternativeSpell { cost, .. }
            | Self::VariableSpell { cost, .. }
            | Self::SpellWithLifeCostX { cost, .. }
            | Self::Creature { cost, .. } => Some(cost),
            _ => None,
        }
    }
    pub fn mana_value(&self) -> u32 {
        self.mana_cost().map_or(0, |cost| {
            u32::from(cost.generic)
                + cost
                    .required
                    .iter()
                    .chain(&cost.phyrexian)
                    .chain(&cost.hybrid)
                    .copied()
                    .map(u32::from)
                    .sum::<u32>()
        })
    }
    pub(super) fn has_variable_mana_cost(&self) -> bool {
        match self {
            Self::VariableSpell { .. } | Self::VariableArtifact { .. } => true,
            Self::Creature { abilities, .. } => abilities.variable_mana_cost,
            _ => false,
        }
    }
    /// Printed flash, including while the permanent card is in hand.
    /// Equipment keywords describe the equipped creature, not the Equipment.
    pub fn has_flash(&self) -> bool {
        matches!(self, Self::Creature { keywords, .. } if keywords.contains(&Keyword::Flash))
            || self
                .static_abilities()
                .is_some_and(|a| a.contains(&StaticAbility::Flash))
    }
    /// Colors from the mana cost or token definition. Live consumers query
    /// `continuous` to include indicators and color-changing effects.
    pub fn colors(&self) -> BTreeSet<Color> {
        if let Self::TokenCreature { colors, .. } = self {
            return colors.clone();
        }
        let Some(cost) = self.mana_cost() else {
            return BTreeSet::new();
        };
        [
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ]
        .into_iter()
        .enumerate()
        .filter_map(|(i, color)| {
            (cost.required[i] > 0
                || cost.phyrexian[i] > 0
                || HYBRID_COLORS
                    .into_iter()
                    .zip(cost.hybrid)
                    .any(|((a, b), count)| count > 0 && (i == a || i == b)))
            .then_some(color)
        })
        .collect()
    }
    /// Printed nonbasic-land status for the supported definition model.
    /// Basic land subtypes do not grant the Basic supertype (CR 205.4c).
    /// Live consumers query `continuous` for current type/supertype status.
    pub fn is_nonbasic_land(&self) -> bool {
        matches!(
            self,
            Self::ManaLand { .. }
                | Self::ArtifactLand { .. }
                | Self::TappedManaLand { .. }
                | Self::ModalLandFace { .. }
                | Self::UtilityLand { .. }
                | Self::TypedLand { .. }
                | Self::CreatureLand { .. }
                | Self::TriggeredLand { .. }
                | Self::FetchLand { .. }
                | Self::BasicFetchLand
                | Self::ActivatedLand { .. }
        )
    }
    pub fn card_types(&self) -> BTreeSet<CardType> {
        card_types(self)
    }
    pub(super) fn has_card_type(&self, kind: CardType) -> bool {
        self.has_any_card_type(|t| t == kind)
    }
    pub(super) fn has_any_card_type(&self, predicate: impl Fn(CardType) -> bool) -> bool {
        match self {
            Self::Planeswalker { .. } | Self::PlaneswalkerBackFace { .. } => {
                predicate(CardType::Planeswalker)
            }
            Self::NonSiegeBattle { .. } | Self::Siege { .. } => predicate(CardType::Battle),
            Self::Class { .. } | Self::Aura { .. } | Self::Enchantment { .. } => {
                predicate(CardType::Enchantment)
            }
            Self::Equipment { .. }
            | Self::Fortification { .. }
            | Self::TokenArtifact { .. }
            | Self::Artifact { .. }
            | Self::VariableArtifact { .. }
            | Self::Vehicle { .. } => predicate(CardType::Artifact),
            Self::BasicLand { .. }
            | Self::ManaLand { .. }
            | Self::TappedManaLand { .. }
            | Self::ModalLandFace { .. }
            | Self::UtilityLand { .. }
            | Self::TypedLand { .. }
            | Self::TriggeredLand { .. }
            | Self::FetchLand { .. }
            | Self::BasicFetchLand
            | Self::ActivatedLand { .. } => predicate(CardType::Land),
            Self::ArtifactLand { .. } => {
                predicate(CardType::Artifact) || predicate(CardType::Land)
            }
            Self::CreatureLand { .. } => {
                predicate(CardType::Creature) || predicate(CardType::Land)
            }
            Self::Instant { .. } | Self::AlternativeInstant { .. } => {
                predicate(CardType::Instant)
            }
            Self::ReplicateSpell { timing, .. }
            | Self::DividedCreatureDamage { timing, .. }
            | Self::Spell { timing, .. }
            | Self::StormSpell { timing, .. }
            | Self::AlternativeSpell { timing, .. }
            | Self::VariableSpell { timing, .. }
            | Self::SpellWithLifeCostX { timing, .. }
            | Self::TieredSpell { timing, .. }
            | Self::SplitSpellHalf { timing, .. }
            | Self::TargetedSpell { timing, .. }
            | Self::TargetedSpellWithAlternative { timing, .. }
            | Self::TargetedSpellWithDiscardOrLife { timing, .. }
            | Self::TargetedKickerSpell { timing, .. }
            | Self::GiftBounceSpell { timing, .. }
            | Self::TargetedStormSpell { timing, .. }
            | Self::ModalSpell { timing, .. }
            | Self::ModalSpellWithCondition { timing, .. } => predicate(timing.card_type()),
            Self::SplitSpell { types, .. } => types.iter().copied().any(predicate),
            Self::TokenCreature {
                additional_types, ..
            }
            | Self::Creature {
                additional_types, ..
            } => {
                predicate(CardType::Creature) || additional_types.iter().copied().any(predicate)
            }
            Self::CreatureBackFace { .. } | Self::CreatureFixture { .. } => {
                predicate(CardType::Creature)
            }
            Self::GraveyardFixture { types } | Self::CardFixture { types } => {
                types.iter().copied().any(predicate)
            }
        }
    }
    pub fn is_token(&self) -> bool {
        matches!(
            self,
            Self::TokenCreature { .. } | Self::TokenArtifact { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    ControllerGraveyardContains { types: BTreeSet<CardType> },
    ControllerGraveyardCardTypes { minimum: usize },
    ControllerGraveyardCards { minimum: usize },
}
/// A damage amount evaluated from the resolving spell/ability controller's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageAmount {
    Fixed(u16),
    Conditional {
        condition: Condition,
        satisfied: u16,
        otherwise: u16,
    },
}
impl DamageAmount {
    pub(super) fn evaluate(&self, defs: &Definitions, state: &State, controller: Player) -> u16 {
        match self {
            Self::Fixed(amount) => *amount,
            Self::Conditional {
                condition,
                satisfied,
                otherwise,
            } => {
                if condition.evaluate(defs, state, controller) {
                    *satisfied
                } else {
                    *otherwise
                }
            }
        }
    }
}
impl Condition {
    pub(super) fn evaluate(&self, defs: &Definitions, state: &State, controller: Player) -> bool {
        match self {
            Self::ControllerGraveyardContains { types } => {
                types.is_subset(&graveyard_types(defs, state, Some(controller)))
            }
            Self::ControllerGraveyardCards { minimum } => {
                graveyard_cards(state, Some(controller))
                    .take(*minimum)
                    .count()
                    == *minimum
            }
            Self::ControllerGraveyardCardTypes { minimum } => {
                graveyard_types(defs, state, Some(controller)).len() >= *minimum
            }
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionalCreatureEffect {
    pub condition: Condition,
    pub power: i16,
    pub toughness: i16,
    pub keywords: BTreeSet<Keyword>,
    pub attacks_if_able: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CreatureAbilities {
    /// The mana cost includes one {X} in addition to the fixed symbols.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub variable_mana_cost: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attack_triggers: Vec<TriggeredAbility>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub draw_watchers: Vec<DrawWatcher>,
    #[serde(default)]
    pub entry_watchers: Vec<EntryWatcher>,
    #[serde(default)]
    pub static_abilities: BTreeSet<StaticAbility>,
    #[serde(default)]
    pub enter_triggers: Vec<EntryTrigger>,
    pub cast_triggers: Vec<CastTrigger>,
    pub conditional: Option<ConditionalCreatureEffect>,
    /// Triggers the first time one or more cards move to exile on your turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub your_turn_exile_trigger: Option<TriggeredAbility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub your_graveyard_spell_departure: Option<TriggeredAbility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub your_graveyard_permanent_batch: Option<PermanentGraveyardTrigger>,
}

pub(super) fn card_types(def: &Definition) -> BTreeSet<CardType> {
    match def {
        Definition::Planeswalker { .. } | Definition::PlaneswalkerBackFace { .. } => {
            [CardType::Planeswalker].into()
        }
        Definition::NonSiegeBattle { .. } | Definition::Siege { .. } => [CardType::Battle].into(),
        Definition::Class { .. } | Definition::Aura { .. } | Definition::Enchantment { .. } => {
            [CardType::Enchantment].into()
        }
        Definition::Equipment { .. }
        | Definition::Fortification { .. }
        | Definition::TokenArtifact { .. }
        | Definition::Artifact { .. }
        | Definition::VariableArtifact { .. }
        | Definition::Vehicle { .. } => [CardType::Artifact].into(),
        Definition::BasicLand { .. }
        | Definition::ManaLand { .. }
        | Definition::TappedManaLand { .. }
        | Definition::ModalLandFace { .. }
        | Definition::UtilityLand { .. }
        | Definition::TypedLand { .. }
        | Definition::TriggeredLand { .. }
        | Definition::FetchLand { .. }
        | Definition::BasicFetchLand
        | Definition::ActivatedLand { .. } => [CardType::Land].into(),
        Definition::ArtifactLand { .. } => [CardType::Artifact, CardType::Land].into(),
        Definition::CreatureLand { .. } => [CardType::Creature, CardType::Land].into(),
        Definition::Instant { .. } | Definition::AlternativeInstant { .. } => {
            [CardType::Instant].into()
        }
        Definition::ReplicateSpell { timing, .. }
        | Definition::DividedCreatureDamage { timing, .. }
        | Definition::Spell { timing, .. }
        | Definition::StormSpell { timing, .. }
        | Definition::AlternativeSpell { timing, .. }
        | Definition::VariableSpell { timing, .. }
        | Definition::SpellWithLifeCostX { timing, .. }
        | Definition::TieredSpell { timing, .. }
        | Definition::SplitSpellHalf { timing, .. }
        | Definition::TargetedSpell { timing, .. }
        | Definition::TargetedSpellWithAlternative { timing, .. }
        | Definition::TargetedSpellWithDiscardOrLife { timing, .. }
        | Definition::TargetedKickerSpell { timing, .. }
        | Definition::GiftBounceSpell { timing, .. }
        | Definition::TargetedStormSpell { timing, .. }
        | Definition::ModalSpell { timing, .. }
        | Definition::ModalSpellWithCondition { timing, .. } => [timing.card_type()].into(),
        Definition::SplitSpell { types, .. } => types.clone(),
        Definition::TokenCreature {
            additional_types, ..
        }
        | Definition::Creature {
            additional_types, ..
        } => {
            let mut types = additional_types.clone();
            types.insert(CardType::Creature);
            types
        }
        Definition::CreatureBackFace { .. } | Definition::CreatureFixture { .. } => {
            [CardType::Creature].into()
        }
        Definition::GraveyardFixture { types } | Definition::CardFixture { types } => {
            types.iter().copied().collect()
        }
    }
}
pub(super) fn graveyard_cards(
    state: &State,
    owner: Option<Player>,
) -> impl Iterator<Item = &crate::Object> {
    state.objects.values().filter(move |o| {
        o.zone == Zone::Graveyard && o.is_card() && owner.is_none_or(|p| p == o.owner)
    })
}
pub(super) fn graveyard_types(
    defs: &Definitions,
    state: &State,
    owner: Option<Player>,
) -> BTreeSet<CardType> {
    if let Some(values) = continuous::evaluated_arc(defs, state)
        .expect("validated persisted continuous effects")
    {
        return graveyard_cards(state, owner)
            .flat_map(|o| values[&o.id].types.iter().copied())
            .collect();
    }
    graveyard_cards(state, owner)
        .flat_map(|o| state.faces(o).definition(defs).card_types())
        .collect()
}
pub(super) fn is_instant_or_sorcery(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    continuous::has_any_type(defs, state, id, |kind| {
        matches!(kind, CardType::Instant | CardType::Sorcery)
    })
}
fn modifier<'a>(
    defs: &'a Definitions,
    state: &State,
    id: ObjectId,
) -> Option<&'a ConditionalCreatureEffect> {
    let object = state.objects.get(&id)?;
    if object.zone != Zone::Battlefield {
        return None;
    }
    let (Definition::Creature { abilities, .. } | Definition::TokenCreature { abilities, .. }) =
        state.faces(object).definition(defs)
    else {
        return None;
    };
    let effect = abilities.conditional.as_ref()?;
    let enabled = effect.condition.evaluate(defs, state, object.controller);
    enabled.then_some(effect)
}
pub(super) fn creature_stats(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
) -> Option<(i32, i32)> {
    let object = state.objects.get(&id)?;
    if object.zone != Zone::Battlefield {
        return None;
    }
    let summary = continuous::summary(defs, state);
    if summary.active {
        return continuous::with_current(defs, state, id, |value| {
            (value.zone == Zone::Battlefield && value.types.contains(&CardType::Creature))
                .then_some(value.stats)
                .flatten()
        })
        .flatten();
    }

    let def = state.faces(object).definition(defs);
    if matches!(def, Definition::Vehicle { .. }) {
        return None;
    }
    let (mut power, mut toughness) = printed_stats(defs, state, object, def)?;
    if let Some(effect) = modifier(defs, state, id) {
        power += i32::from(effect.power);
        toughness += i32::from(effect.toughness);
    }
    power += i32::from(object.temporary_stats[0]);
    toughness += i32::from(object.temporary_stats[1]);
    let counter_modifier = object.stat_counter_modifier();
    power += counter_modifier;
    toughness += counter_modifier;
    if summary.any_attached_equipment {
        for equipment in state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Battlefield && o.attached_to == Some(id))
        {
            if let Definition::Equipment {
                power: p,
                toughness: t,
                ..
            } = *state.faces(equipment).definition(defs)
            {
                power += i32::from(p);
                toughness += i32::from(t);
            }
        }
    }
    if summary.any_controller_anthem {
        for source in state.objects.values().filter(|source| {
            source.zone == Zone::Battlefield && source.controller == object.controller
        }) {
            if let Some([p, t]) = defs.controller_anthem(state.faces(source).effective) {
                power += i32::from(p);
                toughness += i32::from(t);
            }
        }
    }
    Some((power, toughness))
}

pub(super) fn printed_stats(
    defs: &Definitions,
    state: &State,
    object: &crate::Object,
    def: &Definition,
) -> Option<(i32, i32)> {
    let stats = def.printed_stats()?;
    Some(match stats {
        Stats::Fixed { power, toughness } => (i32::from(*power), i32::from(*toughness)),
        Stats::GraveyardCardTypes {
            power_offset,
            toughness_offset,
            controller_only,
        } => {
            let owner = controller_only.then_some(object.controller);
            let count = graveyard_types(defs, state, owner).len() as i32;
            (
                count + i32::from(*power_offset),
                count + i32::from(*toughness_offset),
            )
        }
        Stats::ExiledWithSource => linked_exile_stats(state, object),
    })
}

pub(super) fn creature_spell_stats(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
) -> Option<(i32, i32)> {
    let object = state
        .objects
        .get(&id)
        .filter(|object| object.zone == Zone::Stack)?;
    if let Some(stats) = continuous::with_current(defs, state, id, |value| {
        value
            .stats
            .filter(|_| value.types.contains(&CardType::Creature))
    }) {
        return stats;
    }
    let def = state.faces(object).definition(defs);
    if !def.has_card_type(CardType::Creature) {
        return None;
    }
    printed_stats(defs, state, object, def)
}

pub(super) fn linked_exile_stats(state: &State, object: &crate::Object) -> (i32, i32) {
    let count = zones::linked_cards(state, ExileLink::of(object)).count();
    let count = i32::try_from(count).unwrap_or(i32::MAX);
    (count, count)
}
pub(super) fn creature_subtypes(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
) -> Option<BTreeSet<String>> {
    let object = state.objects.get(&id)?;
    if object.zone != Zone::Battlefield {
        return None;
    }
    if let Some(subtypes) = continuous::with_current(defs, state, id, |value| {
        value
            .types
            .contains(&CardType::Creature)
            .then(|| value.subtypes.clone())
    }) {
        return subtypes;
    }
    let face = state.faces(object);
    if !face.definition(defs).has_card_type(CardType::Creature) {
        return None;
    }
    let mut types = defs.creature_subtypes(face.effective);
    types.extend(object.copy_additions.creature_subtypes.iter().cloned());
    types.extend(object.added_subtypes.iter().cloned());
    Some(types)
}
pub(super) fn has_keyword(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    keyword: Keyword,
) -> bool {
    let summary = continuous::summary(defs, state);
    if summary.active {
        return continuous::with_current(defs, state, id, |value| {
            value.zone == Zone::Battlefield
                && (matches!(keyword, Keyword::Indestructible | Keyword::Hexproof)
                    || value.types.contains(&CardType::Creature))
                && value.abilities.contains(keyword.as_str())
        })
        .unwrap_or(false);
    }
    let Some(object) = state
        .objects
        .get(&id)
        .filter(|o| o.zone == Zone::Battlefield)
    else {
        return false;
    };
    if object.copy_additions.keywords.contains(&keyword) {
        return true;
    }
    let Some(keywords) = state
        .faces(object)
        .definition(defs)
        .printed_creature_keywords()
    else {
        return false;
    };
    keywords.contains(&keyword)
        || modifier(defs, state, id).is_some_and(|effect| effect.keywords.contains(&keyword))
        || (summary.any_attached_equipment
            && state.objects.values().any(|equipment| {
                equipment.zone == Zone::Battlefield
                    && equipment.attached_to == Some(id)
                    && matches!(
                        state.faces(equipment).definition(defs),
                        Definition::Equipment { keywords, .. } if keywords.contains(&keyword)
                    )
            }))
}
pub(super) fn must_attack(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    continuous::printed_abilities(defs, state, id)
        && modifier(defs, state, id).is_some_and(|effect| effect.attacks_if_able)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters_affect_lethal_damage_checks_and_do_not_grant_stats_to_lands() {
        let defs = Definitions::from([
            (
                "Army".into(),
                Definition::CreatureFixture {
                    stats: Stats::Fixed {
                        power: 0,
                        toughness: 0,
                    },
                },
            ),
            ("Swamp".into(), Definition::BasicLand { mana: Mana::Black }),
        ]);
        let mut game = Game::new(
            &defs,
            &Setup {
                active: Player::One,
                life: [20; 2],
                objects: vec![],
            },
        )
        .unwrap();
        let id = game
            .snapshot
            .state
            .insert("Army".into(), Player::One, Zone::Battlefield)
            .unwrap();
        game.snapshot
            .state
            .add_permanent_counters(id, crate::CounterKind::PlusOnePlusOne, 1)
            .unwrap();
        game.snapshot.damage.insert(id, 1);
        // A resolving effect may grow the damaged creature before the next SBA.
        game.snapshot
            .state
            .add_permanent_counters(id, crate::CounterKind::PlusOnePlusOne, 1)
            .unwrap();
        assert!(!state_based_actions(&defs, &mut game.snapshot).unwrap());
        assert_eq!(
            game.observe(Player::One).creatures,
            vec![CreatureState {
                object: id,
                power: 2,
                toughness: 2,
                damage: 1,
            }]
        );
        game.snapshot.damage.insert(id, 2);
        assert!(state_based_actions(&defs, &mut game.snapshot).unwrap());
        assert!(game.observe(Player::One).creatures.is_empty());
        let departed = game.snapshot.state.objects.values().next().unwrap();
        assert_eq!(departed.zone, Zone::Graveyard);
        assert!(departed.counters.is_empty());
        let land = game
            .snapshot
            .state
            .insert("Swamp".into(), Player::One, Zone::Battlefield)
            .unwrap();
        game.snapshot
            .state
            .add_permanent_counters(land, crate::CounterKind::PlusOnePlusOne, u16::MAX)
            .unwrap();
        assert_eq!(creature_stats(&defs, &game.snapshot.state, land), None);
        let large = game
            .snapshot
            .state
            .insert("Army".into(), Player::One, Zone::Battlefield)
            .unwrap();
        game.snapshot
            .state
            .add_permanent_counters(large, crate::CounterKind::PlusOnePlusOne, u16::MAX)
            .unwrap();
        assert_eq!(
            creature_stats(&defs, &game.snapshot.state, large),
            Some((65535, 65535))
        );
    }

    #[test]
    fn counters_modify_derived_stats_in_addition_to_temporary_bonuses() {
        let defs = Definitions::from([(
            "Army".into(),
            Definition::CreatureFixture {
                stats: Stats::Fixed {
                    power: 0,
                    toughness: 0,
                },
            },
        )]);
        let mut state = State::default();
        let id = state
            .insert("Army".into(), Player::One, Zone::Battlefield)
            .unwrap();
        state.objects.get_mut(&id).unwrap().temporary_stats = [1, 2];
        let mut saved = serde_json::to_value(&state).unwrap();
        saved["objects"]["1"]["counters"] = serde_json::json!({"PlusOnePlusOne": 3});
        let restored: State = serde_json::from_value(saved).unwrap();
        assert_eq!(creature_stats(&defs, &restored, id), Some((4, 5)));
    }

    #[test]
    fn conditions_follow_controller_and_revert_before_sbas_when_graveyard_changes() {
        use Player::{One as A, Two as B};
        let defs = Definitions::from([
            (
                "creature".into(),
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
                        cast_triggers: vec![],
                        conditional: Some(ConditionalCreatureEffect {
                            condition: Condition::ControllerGraveyardCardTypes { minimum: 4 },
                            power: 2,
                            toughness: 2,
                            keywords: [Keyword::Flying].into(),
                            attacks_if_able: true,
                        }),
                        ..Default::default()
                    },
                },
            ),
            (
                "types".into(),
                Definition::GraveyardFixture {
                    types: vec![
                        CardType::Artifact,
                        CardType::Battle,
                        CardType::Kindred,
                        CardType::Planeswalker,
                    ],
                },
            ),
        ]);
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects: vec![
                    SetupObject {
                        card: "creature".into(),
                        owner: A,
                        zone: Zone::Battlefield,
                    },
                    SetupObject {
                        card: "types".into(),
                        owner: A,
                        zone: Zone::Graveyard,
                    },
                ],
            },
        )
        .unwrap();
        let id = ObjectId(1);
        assert_eq!(
            creature_stats(&defs, &game.snapshot.state, id),
            Some((3, 3))
        );
        assert_eq!(
            combat::attack_prompt(&defs, &game.snapshot).required,
            vec![id]
        );
        game.snapshot.state.objects.get_mut(&id).unwrap().tapped = true;
        assert!(
            combat::attack_prompt(&defs, &game.snapshot)
                .required
                .is_empty()
        );
        game.snapshot.state.objects.get_mut(&id).unwrap().tapped = false;
        // Controlled control-change fixture: no control-changing card is implied.
        game.snapshot.state.objects.get_mut(&id).unwrap().controller = B;
        assert_eq!(
            creature_stats(&defs, &game.snapshot.state, id),
            Some((1, 1))
        );
        let grave = game
            .snapshot
            .state
            .insert("types".into(), B, Zone::Graveyard)
            .unwrap();
        assert_eq!(
            creature_stats(&defs, &game.snapshot.state, id),
            Some((3, 3))
        );
        assert!(has_keyword(
            &defs,
            &game.snapshot.state,
            id,
            Keyword::Flying
        ));
        game.snapshot.damage.insert(id, 2);
        state_based_actions(&defs, &mut game.snapshot).unwrap();
        assert!(game.snapshot.state.objects.contains_key(&id));
        game.snapshot.state.move_object(grave, Zone::Exile).unwrap();
        assert!(!has_keyword(
            &defs,
            &game.snapshot.state,
            id,
            Keyword::Flying
        ));
        assert!(!must_attack(&defs, &game.snapshot.state, id));
        state_based_actions(&defs, &mut game.snapshot).unwrap();
        assert!(!game.snapshot.state.objects.contains_key(&id));
        assert!(
            game.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "creature" && o.owner == A && o.zone == Zone::Graveyard)
        );
    }
    #[test]
    fn resolving_damage_rechecks_current_graveyard_and_stack_controller() {
        use Player::{One as A, Two as B};
        let defs = Definitions::from([
            (
                "heat".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::DamageToCreatureOrPlaneswalker {
                        amount: DamageAmount::Conditional {
                            condition: Condition::ControllerGraveyardCardTypes { minimum: 4 },
                            satisfied: 6,
                            otherwise: 2,
                        },
                    },
                },
            ),
            (
                "target".into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    cost: ManaCost::default(),
                    abilities: CreatureAbilities::default(),
                    keywords: [Keyword::Indestructible].into(),
                    stats: Stats::Fixed {
                        power: 0,
                        toughness: 8,
                    },
                },
            ),
            (
                "types".into(),
                Definition::GraveyardFixture {
                    types: vec![
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Land,
                        CardType::Sorcery,
                    ],
                },
            ),
        ]);
        for mode in 0..4 {
            let mut g = Game::new(
                &defs,
                &Setup {
                    active: A,
                    life: [20, 20],
                    objects: vec![
                        SetupObject {
                            card: "heat".into(),
                            owner: A,
                            zone: Zone::Hand,
                        },
                        SetupObject {
                            card: "target".into(),
                            owner: B,
                            zone: Zone::Battlefield,
                        },
                        SetupObject {
                            card: "types".into(),
                            owner: A,
                            zone: Zone::Graveyard,
                        },
                    ],
                },
            )
            .unwrap();
            g.act(
                A,
                &Action::Cast {
                    spell: ObjectId(1),
                    target: Target::Object(ObjectId(2)),
                    payment: [0; 6],
                },
            )
            .unwrap();
            // Controlled state changes: no graveyard-exile or spell-control card is implied.
            if mode == 1 {
                g.snapshot
                    .state
                    .move_object(ObjectId(3), Zone::Exile)
                    .unwrap();
            }
            if mode == 2 {
                g.snapshot.stack[0].controller = B;
            }
            if mode == 3 {
                g.snapshot.damage.insert(ObjectId(2), u32::MAX);
            }
            g.act(A, &Action::Pass).unwrap();
            let before = g.snapshot().clone();
            if mode == 3 {
                assert_eq!(g.act(B, &Action::Pass), Err(Error::Capacity));
                assert_eq!(g.snapshot(), &before);
            } else {
                g.act(B, &Action::Pass).unwrap();
                assert_eq!(
                    g.observe(A).creatures[0].damage,
                    if mode == 0 { 6 } else { 2 }
                );
            }
        }
    }
}

#[cfg(test)]
mod m06_tests {
    use super::*;
    #[test]
    fn m06_belenon_companion_and_metadata_roundtrip() {
        let mut defs = Definitions::from([
            (
                "Belenon War Anthem".into(),
                Definition::Enchantment {
                    static_abilities: Default::default(),
                    cost: Default::default(),
                    enter_triggers: vec![],
                    cast_triggers: vec![],
                },
            ),
            (
                "Knight Token".into(),
                Definition::TokenCreature {
                    additional_types: Default::default(),
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 2,
                    },
                    colors: [Color::White, Color::Blue].into(),
                    subtypes: ["Knight".into()].into(),
                    keywords: [Keyword::Vigilance].into(),
                    abilities: Default::default(),
                },
            ),
        ]);
        defs.set_color_indicator("Belenon War Anthem", [Color::White].into())
            .unwrap();
        defs.set_controller_anthem("Belenon War Anthem", [1, 1])
            .unwrap();
        let mut merged = Definitions::default();
        merged.extend_disjoint(&defs).unwrap();
        let defs: Definitions =
            serde_json::from_str(&serde_json::to_string(&merged).unwrap()).unwrap();
        let mut state = State::default();
        let anthem = state
            .insert("Belenon War Anthem".into(), Player::One, Zone::Battlefield)
            .unwrap();
        let knight = state
            .insert("Knight Token".into(), Player::One, Zone::Battlefield)
            .unwrap();
        state.objects.get_mut(&knight).unwrap().token = true;
        let (power, toughness) = creature_stats(&defs, &state, knight).unwrap();
        let result = serde_json::json!({"anthem_white":defs.colors("Belenon War Anthem").contains(&Color::White),"anthem_enchantment":defs["Belenon War Anthem"].card_types().contains(&CardType::Enchantment),"power":power,"toughness":toughness});
        assert_eq!(
            result,
            serde_json::json!({"anthem_white":true,"anthem_enchantment":true,"power":3,"toughness":3})
        );
        if let Some(out) = std::env::var_os("MAGIC_M06_OUTPUT") {
            std::fs::write(out, serde_json::to_vec_pretty(&result).unwrap()).unwrap();
        }
        state.objects.get_mut(&anthem).unwrap().controller = Player::Two;
        assert_eq!(creature_stats(&defs, &state, knight), Some((2, 2)));
        state.objects.get_mut(&knight).unwrap().controller = Player::Two;
        assert_eq!(creature_stats(&defs, &state, knight), Some((3, 3)));
        state.move_object(anthem, Zone::Hand).unwrap();
        assert_eq!(creature_stats(&defs, &state, knight), Some((2, 2)));
    }
}
