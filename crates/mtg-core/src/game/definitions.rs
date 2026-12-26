//! Printed characteristics shared by different mechanical definitions.
use super::*;

/// Printed battlefield event abilities that can be registered on any permanent.
/// Creature and token definitions may also carry their existing inline watchers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BattlefieldWatchers {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_entry: Vec<EntryTrigger>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entry: Vec<EntryWatcher>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub draw: Vec<DrawWatcher>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_land_played: Vec<TriggeredAbility>,
}

// Keep the serialized form of definitions with a single sacrifice ability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
enum SacrificeAbilities {
    Single(SacrificeAbility),
    Multiple(Vec<SacrificeAbility>),
}

static NEXT_DEFS_VERSION: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

#[derive(Debug)]
struct DefsVersion(u64);
impl DefsVersion {
    fn fresh() -> Self {
        Self(NEXT_DEFS_VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
    fn bump(&mut self) {
        self.0 = NEXT_DEFS_VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}
impl Default for DefsVersion {
    fn default() -> Self {
        Self::fresh()
    }
}
impl Clone for DefsVersion {
    fn clone(&self) -> Self {
        Self::fresh()
    }
}
impl PartialEq for DefsVersion {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for DefsVersion {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Definitions {
    #[serde(skip)]
    version: DefsVersion,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    continuous_effects: BTreeMap<String, Vec<continuous::StaticEffect>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    color_indicators: BTreeMap<String, BTreeSet<Color>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    devoid: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    split_second: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    uncounterable_spells: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    controller_anthems: BTreeMap<String, [i16; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    loyalty_abilities: BTreeMap<String, Vec<LoyaltyAbility>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    targeting_restrictions: BTreeMap<String, Vec<TargetingRestriction>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    combat_damage_player_abilities: BTreeMap<String, Vec<CombatDamagePlayerAbility>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    mill_watchers: BTreeMap<String, Vec<MillWatcher>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    phase_watchers: BTreeMap<String, Vec<PhaseWatcher>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    sacrifice_abilities: BTreeMap<String, SacrificeAbilities>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    channel_abilities: BTreeMap<String, ChannelAbility>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    ninjutsu_costs: BTreeMap<String, ManaCost>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    death_watchers: BTreeMap<String, Vec<DeathWatcher>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    opening_battlefield: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    graveyard_replacements: BTreeMap<String, Vec<GraveyardReplacement>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    creature_subtypes: BTreeMap<String, BTreeSet<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    battlefield_watchers: BTreeMap<String, BattlefieldWatchers>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    adventures: BTreeMap<String, String>,
    cards: BTreeMap<String, Definition>,
    legendary: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    snow: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    nameable_cards: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    land_only_names: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    flashback_sacrifice: BTreeSet<String>,
}
impl std::ops::Deref for Definitions {
    type Target = BTreeMap<String, Definition>;
    fn deref(&self) -> &Self::Target {
        &self.cards
    }
}
impl Definitions {
    #[inline(always)]
    pub(crate) fn cache_id(&self) -> u64 {
        self.version.0
    }

    pub(super) fn tracks_first_spell_of_game(&self) -> bool {
        self.cards.values().any(|definition| {
            matches!(
                definition,
                Definition::AlternativeSpell {
                    alternative: AlternativeCost::WithoutManaCostIfFirstSpell,
                    ..
                } | Definition::AlternativeInstant {
                    alternative: AlternativeCost::WithoutManaCostIfFirstSpell,
                    ..
                } | Definition::TargetedSpellWithAlternative {
                    alternative: AlternativeCost::WithoutManaCostIfFirstSpell,
                    ..
                }
            )
        })
    }

    pub(super) fn tracks_attacks(&self) -> bool {
        self.cards.values().any(|definition| {
            matches!(definition, Definition::Spell { instructions, .. }
                if instructions.contains(&Instruction::DiscardUnlessAttacked))
        })
    }

    pub(super) fn tracks_life_loss(&self) -> bool {
        self.loyalty_abilities.values().flatten().any(|ability| {
            ability
                .instructions
                .contains(&Instruction::DrawForOpponentsWhoLostLifeThisTurn)
        })
    }

    pub(super) fn invalid_linked_back_face(&self) -> Option<&str> {
        let mut fronts = BTreeSet::new();
        self.cards.iter().find_map(|(name, def)| {
            let front_face = def.linked_front_face()?;
            (!matches!(
                self.cards.get(front_face),
                Some(Definition::Creature { .. })
            ) || !fronts.insert(front_face))
            .then_some(name.as_str())
        })
    }

    pub(super) fn invalid_modal_land_face(&self) -> Option<&str> {
        let mut fronts = BTreeSet::new();
        self.cards.iter().find_map(|(name, def)| {
            let Definition::ModalLandFace { front_face, .. } = def else {
                return None;
            };
            (!matches!(
                self.cards.get(front_face),
                Some(
                    Definition::TargetedSpell { .. }
                        | Definition::Spell { .. }
                        | Definition::Creature { .. }
                )
            ) || self.is_adventure_spell(front_face)
                || !fronts.insert(front_face))
            .then_some(name.as_str())
        })
    }

    pub(super) fn modal_land_face(&self, front: &str) -> Option<&str> {
        if !matches!(
            self.cards.get(front),
            Some(
                Definition::TargetedSpell { .. }
                    | Definition::Spell { .. }
                    | Definition::Creature { .. }
            )
        ) {
            return None;
        }
        self.cards.iter().find_map(|(name, def)| {
            matches!(def, Definition::ModalLandFace { front_face, .. } if front_face == front)
                .then_some(name.as_str())
        })
    }

    /// Select the back face from the physical card, after copy values are gone.
    pub(super) fn transformed_back_face(&self, front: &str) -> Option<&str> {
        if let Definition::Siege { back_face, .. } = &self[front] {
            return Some(back_face);
        }
        self.cards.iter().find_map(|(name, def)| {
            (def.linked_front_face() == Some(front)).then_some(name.as_str())
        })
    }

    /// Pair a creature with its printed instant or sorcery Adventure.
    /// The spell name is reserved for the alternative characteristics.
    pub fn set_adventure(&mut self, card: &str, spell: &str) -> Result<(), Error> {
        if !self.supports_adventure_pair(card, spell)
            || self.adventure(card).is_some_and(|name| name != spell)
            || self
                .adventures
                .iter()
                .any(|(other, name)| other != card && name == spell)
        {
            return Err(Error::Unsupported(format!("Adventure: {card} / {spell}")));
        }
        self.version.bump();
        self.adventures.insert(card.into(), spell.into());
        Ok(())
    }

    pub fn adventure(&self, card: &str) -> Option<&str> {
        self.adventures.get(card).map(String::as_str)
    }

    pub(super) fn is_adventure_spell(&self, spell: &str) -> bool {
        self.adventures.values().any(|name| name == spell)
    }

    fn supports_adventure_pair(&self, card: &str, spell: &str) -> bool {
        matches!(self.cards.get(card), Some(Definition::Creature { .. }))
            && matches!(
                self.cards.get(spell),
                Some(
                    Definition::Spell { .. }
                        | Definition::Instant { .. }
                        | Definition::TargetedSpell { .. }
                )
            )
    }

    pub(super) fn invalid_adventure(&self) -> Option<&str> {
        let mut spell_names = BTreeSet::new();
        self.adventures.iter().find_map(|(card, spell)| {
            (!self.supports_adventure_pair(card, spell) || !spell_names.insert(spell))
                .then_some(card.as_str())
        })
    }

    pub fn set_continuous_effects(
        &mut self,
        name: &str,
        effects: Vec<continuous::StaticEffect>,
    ) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        for effect in &effects {
            continuous::validate(&effect.changes)?;
        }
        self.version.bump();
        self.continuous_effects.insert(name.into(), effects);
        Ok(())
    }
    pub(super) fn continuous_effects(&self, name: &str) -> &[continuous::StaticEffect] {
        self.continuous_effects
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub(super) fn has_continuous_effects(&self) -> bool {
        self.continuous_effects
            .values()
            .any(|effects| !effects.is_empty())
    }

    /// Printed color indicator, including an explicitly colorless indicator.
    pub fn set_color_indicator(
        &mut self,
        name: &str,
        colors: BTreeSet<Color>,
    ) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        self.version.bump();
        self.color_indicators.insert(name.into(), colors);
        Ok(())
    }
    pub(super) fn color_indicator(&self, name: &str) -> Option<&BTreeSet<Color>> {
        self.color_indicators.get(name)
    }
    pub fn mark_split_second(&mut self, name: &str) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        self.version.bump();
        self.split_second.insert(name.into());
        Ok(())
    }

    pub(super) fn has_split_second(&self, name: &str) -> bool {
        self.split_second.contains(name)
    }

    pub fn mark_spell_uncounterable(&mut self, name: &str) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        self.version.bump();
        self.uncounterable_spells.insert(name.into());
        Ok(())
    }

    pub(super) fn has_uncounterable_spell(&self, name: &str) -> bool {
        self.uncounterable_spells.contains(name)
    }

    /// Printed characteristic-defining ability (CR 702.114a).
    pub fn mark_devoid(&mut self, name: &str) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        self.version.bump();
        self.devoid.insert(name.into());
        Ok(())
    }
    pub(super) fn has_devoid(&self, name: &str) -> bool {
        self.devoid.contains(name)
    }
    /// Colors of this definition in isolation, including its printed CDA.
    pub fn colors(&self, name: &str) -> BTreeSet<Color> {
        if self.has_devoid(name) {
            return BTreeSet::new();
        }
        self.copiable_colors(name)
    }
    pub(super) fn copiable_colors(&self, name: &str) -> BTreeSet<Color> {
        self.color_indicator(name)
            .cloned()
            .unwrap_or_else(|| self[name].colors())
    }
    /// Bounded static ability: creatures you control get the given P/T bonus.
    /// The current controller, not owner, determines the affected set.
    pub(super) fn has_controller_anthems(&self) -> bool {
        !self.controller_anthems.is_empty()
    }
    pub(super) fn controller_anthem(&self, name: &str) -> Option<[i16; 2]> {
        self.controller_anthems.get(name).copied()
    }
    pub fn set_controller_anthem(&mut self, name: &str, bonus: [i16; 2]) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        self.version.bump();
        self.controller_anthems.insert(name.into(), bonus);
        Ok(())
    }

    pub fn set_loyalty_abilities(
        &mut self,
        name: &str,
        abilities: Vec<LoyaltyAbility>,
    ) -> Result<(), Error> {
        if !matches!(
            self.cards.get(name),
            Some(Definition::Planeswalker { .. } | Definition::PlaneswalkerBackFace { .. })
        ) {
            return Err(Error::IllegalObject);
        }
        if abilities
            .iter()
            .any(|a| a.effect.is_some() && !a.instructions.is_empty())
        {
            return Err(Error::Unsupported(
                "targeted loyalty instructions must use the targeted effect".into(),
            ));
        }
        if abilities.iter().any(|a| {
            a.variable.is_some()
                && (a.delta != 0 || a.effect.is_some() || !a.instructions.is_empty())
        }) {
            return Err(Error::Unsupported(
                "variable loyalty effects specify their own cost and effect".into(),
            ));
        }
        self.version.bump();
        self.loyalty_abilities.insert(name.into(), abilities);
        Ok(())
    }
    pub fn loyalty_abilities(&self, name: &str) -> &[LoyaltyAbility] {
        self.loyalty_abilities
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// Printed targeting abilities of a permanent, not a continuous aura to future objects.
    pub fn set_targeting_restrictions(
        &mut self,
        name: &str,
        restrictions: Vec<TargetingRestriction>,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Creature
                    | CardType::Land
                    | CardType::Artifact
                    | CardType::Enchantment
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::IllegalObject);
        }
        self.version.bump();
        if restrictions.is_empty() {
            self.targeting_restrictions.remove(name);
        } else {
            self.targeting_restrictions
                .insert(name.into(), restrictions);
        }
        Ok(())
    }
    pub fn targeting_restrictions(&self, name: &str) -> &[TargetingRestriction] {
        self.targeting_restrictions
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// Atomically merge a disjoint catalogue, preserving every metadata field.
    /// Naming catalogues are independent of implementation and combine by union.
    /// Returns the first colliding card or orphaned metadata owner without mutation.
    pub fn extend_disjoint(&mut self, source: &Self) -> Result<(), String> {
        if let Some(name) = source
            .cards
            .keys()
            .find(|name| self.cards.contains_key(*name))
        {
            return Err(name.clone());
        }
        // Exhaustive destructuring deliberately makes new metadata a compile-time
        // obligation here rather than silently dropping it during registration.
        let Self {
            version: _,
            continuous_effects,
            color_indicators,
            devoid,
            split_second,
            uncounterable_spells,
            controller_anthems,
            loyalty_abilities,
            targeting_restrictions,
            combat_damage_player_abilities,
            mill_watchers,
            phase_watchers,
            sacrifice_abilities,
            channel_abilities,
            ninjutsu_costs,
            death_watchers,
            opening_battlefield,
            graveyard_replacements,
            creature_subtypes,
            battlefield_watchers,
            adventures,
            cards,
            legendary,
            snow,
            nameable_cards,
            land_only_names,
            flashback_sacrifice,
        } = source;
        if let Some(card) = source.invalid_adventure() {
            return Err(card.into());
        }
        if let Some(card) = source.invalid_linked_back_face() {
            return Err(card.into());
        }
        if let Some(card) = split::invalid_definition(source) {
            return Err(card.into());
        }
        for name in continuous_effects
            .keys()
            .chain(color_indicators.keys())
            .chain(devoid)
            .chain(split_second)
            .chain(uncounterable_spells)
            .chain(controller_anthems.keys())
        {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in loyalty_abilities.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in targeting_restrictions.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in combat_damage_player_abilities.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in mill_watchers.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in phase_watchers.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in sacrifice_abilities
            .keys()
            .chain(channel_abilities.keys())
            .chain(ninjutsu_costs.keys())
        {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in death_watchers.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in opening_battlefield {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in graveyard_replacements.keys() {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in creature_subtypes.keys().chain(battlefield_watchers.keys()) {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in legendary.iter().chain(snow) {
            if !cards.contains_key(name) {
                return Err(name.clone());
            }
        }
        for name in flashback_sacrifice {
            if !matches!(cards.get(name), Some(Definition::TargetedSpell { .. })) {
                return Err(name.clone());
            }
        }
        self.version.bump();
        self.continuous_effects.extend(continuous_effects.clone());
        self.color_indicators.extend(color_indicators.clone());
        self.devoid.extend(devoid.clone());
        self.split_second.extend(split_second.clone());
        self.uncounterable_spells
            .extend(uncounterable_spells.clone());
        self.controller_anthems.extend(controller_anthems.clone());
        self.loyalty_abilities.extend(loyalty_abilities.clone());
        self.targeting_restrictions
            .extend(targeting_restrictions.clone());
        self.combat_damage_player_abilities
            .extend(combat_damage_player_abilities.clone());
        self.mill_watchers.extend(mill_watchers.clone());
        self.phase_watchers.extend(phase_watchers.clone());
        self.sacrifice_abilities.extend(sacrifice_abilities.clone());
        self.channel_abilities.extend(channel_abilities.clone());
        self.ninjutsu_costs.extend(ninjutsu_costs.clone());
        self.death_watchers.extend(death_watchers.clone());
        self.opening_battlefield.extend(opening_battlefield.clone());
        self.graveyard_replacements
            .extend(graveyard_replacements.clone());
        self.creature_subtypes.extend(creature_subtypes.clone());
        self.battlefield_watchers
            .extend(battlefield_watchers.clone());
        self.adventures.extend(adventures.clone());
        self.cards.extend(cards.clone());
        self.legendary.extend(legendary.clone());
        self.snow.extend(snow.clone());
        self.nameable_cards.extend(nameable_cards.clone());
        self.land_only_names.extend(land_only_names.clone());
        self.flashback_sacrifice.extend(flashback_sacrifice.clone());
        Ok(())
    }
    pub fn set_combat_damage_player_abilities(
        &mut self,
        name: &str,
        abilities: Vec<CombatDamagePlayerAbility>,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().contains(&CardType::Creature) {
            return Err(Error::Unsupported(
                "combat damage source requires a creature definition".into(),
            ));
        }
        self.version.bump();
        if abilities.is_empty() {
            self.combat_damage_player_abilities.remove(name);
        } else {
            self.combat_damage_player_abilities
                .insert(name.into(), abilities);
        }
        Ok(())
    }
    pub fn combat_damage_player_abilities(&self, name: &str) -> &[CombatDamagePlayerAbility] {
        self.combat_damage_player_abilities
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn set_mill_watchers(
        &mut self,
        name: &str,
        watchers: Vec<MillWatcher>,
    ) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        if watchers.iter().any(|w| {
            w.ability == MillAbility::MayReturnSourceToHand
                && w.source_zone != MillSourceZone::Graveyard
        }) {
            return Err(Error::Unsupported(
                "source return requires a graveyard mill watcher".into(),
            ));
        }
        self.version.bump();
        if watchers.is_empty() {
            self.mill_watchers.remove(name);
        } else {
            self.mill_watchers.insert(name.into(), watchers);
        }
        Ok(())
    }
    pub fn mill_watchers(&self, name: &str) -> &[MillWatcher] {
        self.mill_watchers
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn set_sacrifice_ability(
        &mut self,
        name: &str,
        ability: SacrificeAbility,
    ) -> Result<(), Error> {
        self.validate_sacrifice_ability(name, &ability)?;
        self.version.bump();
        self.sacrifice_abilities
            .insert(name.into(), SacrificeAbilities::Single(ability));
        Ok(())
    }

    pub fn set_sacrifice_abilities(
        &mut self,
        name: &str,
        abilities: Vec<SacrificeAbility>,
    ) -> Result<(), Error> {
        if abilities.len() < 2 {
            return Err(Error::Choice);
        }
        for ability in &abilities {
            self.validate_sacrifice_ability(name, ability)?;
        }
        self.version.bump();
        self.sacrifice_abilities
            .insert(name.into(), SacrificeAbilities::Multiple(abilities));
        Ok(())
    }

    fn validate_sacrifice_ability(
        &self,
        name: &str,
        ability: &SacrificeAbility,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Artifact
                    | CardType::Creature
                    | CardType::Enchantment
                    | CardType::Land
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::Unsupported(
                "sacrifice ability requires a permanent source".into(),
            ));
        }
        if (ability.subtype.is_empty() && !ability.sacrifice_source)
            || ability.cost.phyrexian != [0; 5]
        {
            return Err(Error::Unsupported(
                "sacrifice ability requires a subtype and an ordinary mana cost".into(),
            ));
        }
        if !ability.sacrifice_source
            && ability
                .instructions
                .iter()
                .any(|instruction| instruction.source_counter_sweep().is_some())
        {
            return Err(Error::Unsupported(
                "counter-based destruction requires self-sacrifice".into(),
            ));
        }
        Ok(())
    }

    pub fn sacrifice_ability(&self, name: &str) -> Option<&SacrificeAbility> {
        match self.sacrifice_abilities.get(name)? {
            SacrificeAbilities::Single(ability) => Some(ability),
            SacrificeAbilities::Multiple(_) => None,
        }
    }

    pub fn sacrifice_abilities(&self, name: &str) -> &[SacrificeAbility] {
        match self.sacrifice_abilities.get(name) {
            Some(SacrificeAbilities::Single(ability)) => std::slice::from_ref(ability),
            Some(SacrificeAbilities::Multiple(abilities)) => abilities,
            None => &[],
        }
    }
    pub fn set_channel_ability(
        &mut self,
        name: &str,
        ability: ChannelAbility,
    ) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        if ability.cost.has_phyrexian() {
            return Err(Error::Unsupported("Phyrexian Channel cost".into()));
        }
        self.version.bump();
        self.channel_abilities.insert(name.into(), ability);
        Ok(())
    }
    pub fn channel_ability(&self, name: &str) -> Option<&ChannelAbility> {
        self.channel_abilities.get(name)
    }

    pub fn set_ninjutsu_cost(&mut self, name: &str, cost: ManaCost) -> Result<(), Error> {
        if !matches!(
            self.cards.get(name),
            Some(Definition::Creature { .. } | Definition::Planeswalker { .. })
        ) || cost.has_phyrexian()
        {
            return Err(Error::Unsupported(format!(
                "ninjutsu definition for {name}"
            )));
        }
        self.version.bump();
        self.ninjutsu_costs.insert(name.into(), cost);
        Ok(())
    }

    pub(super) fn ninjutsu_cost(&self, name: &str) -> Option<&ManaCost> {
        self.ninjutsu_costs.get(name)
    }
    /// Printed abilities that trigger as a step of the controller's turn begins.
    pub fn set_phase_watchers(
        &mut self,
        name: &str,
        watchers: Vec<PhaseWatcher>,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Artifact
                    | CardType::Creature
                    | CardType::Enchantment
                    | CardType::Land
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::Unsupported(
                "phase watcher requires a permanent source".into(),
            ));
        }
        self.version.bump();
        if watchers.is_empty() {
            self.phase_watchers.remove(name);
        } else {
            self.phase_watchers.insert(name.into(), watchers);
        }
        Ok(())
    }
    pub fn phase_watchers(&self, name: &str) -> &[PhaseWatcher] {
        self.phase_watchers
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn set_death_watchers(
        &mut self,
        name: &str,
        watchers: Vec<DeathWatcher>,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Artifact
                    | CardType::Creature
                    | CardType::Enchantment
                    | CardType::Land
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::Unsupported(
                "death watcher requires a permanent source".into(),
            ));
        }
        self.version.bump();
        if watchers.is_empty() {
            self.death_watchers.remove(name);
        } else {
            self.death_watchers.insert(name.into(), watchers);
        }
        Ok(())
    }
    pub fn death_watchers(&self, name: &str) -> &[DeathWatcher] {
        self.death_watchers
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn set_battlefield_watchers(
        &mut self,
        name: &str,
        watchers: BattlefieldWatchers,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Artifact
                    | CardType::Creature
                    | CardType::Enchantment
                    | CardType::Land
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::Unsupported(
                "battlefield watcher requires a permanent source".into(),
            ));
        }
        self.version.bump();
        if watchers == BattlefieldWatchers::default() {
            self.battlefield_watchers.remove(name);
        } else {
            self.battlefield_watchers.insert(name.into(), watchers);
        }
        Ok(())
    }

    pub(super) fn other_land_played(&self, name: &str) -> &[TriggeredAbility] {
        self.battlefield_watchers
            .get(name)
            .map_or(&[], |watchers| &watchers.other_land_played)
    }

    pub(super) fn own_entry_triggers(&self, name: &str) -> &[EntryTrigger] {
        self.battlefield_watchers
            .get(name)
            .map_or(&[], |watchers| &watchers.own_entry)
    }

    pub(super) fn has_entry_watchers(&self, name: &str) -> bool {
        let has_inline = match &self[name] {
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => !abilities.entry_watchers.is_empty(),
            _ => false,
        };
        has_inline
            || self
                .battlefield_watchers
                .get(name)
                .is_some_and(|watchers| !watchers.entry.is_empty())
    }

    pub(super) fn entry_watchers(&self, name: &str) -> impl Iterator<Item = &EntryWatcher> {
        let inline = match &self[name] {
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => abilities.entry_watchers.as_slice(),
            _ => &[],
        };
        inline.iter().chain(
            self.battlefield_watchers
                .get(name)
                .into_iter()
                .flat_map(|watchers| &watchers.entry),
        )
    }

    pub(super) fn has_draw_watchers(&self, name: &str) -> bool {
        let has_inline = match &self[name] {
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => !abilities.draw_watchers.is_empty(),
            _ => false,
        };
        has_inline
            || self
                .battlefield_watchers
                .get(name)
                .is_some_and(|watchers| !watchers.draw.is_empty())
    }

    pub(super) fn draw_watchers(&self, name: &str) -> impl Iterator<Item = &DrawWatcher> {
        let inline = match &self[name] {
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => abilities.draw_watchers.as_slice(),
            _ => &[],
        };
        inline.iter().chain(
            self.battlefield_watchers
                .get(name)
                .into_iter()
                .flat_map(|watchers| &watchers.draw),
        )
    }

    /// Supported noncreature permanents that may start on the battlefield from
    /// the kept opening hand (not reveal actions or mulligan-time abilities).
    pub fn mark_opening_battlefield(&mut self, name: &str) -> Result<(), Error> {
        if !matches!(
            self.cards.get(name),
            Some(Definition::Enchantment { .. } | Definition::Artifact { .. })
        ) {
            return Err(Error::Unsupported(
                "opening placement requires a supported noncreature permanent".into(),
            ));
        }
        if self.cards[name].chooses_card_name() {
            return Err(Error::Unsupported("opening name choices".into()));
        }
        self.version.bump();
        self.opening_battlefield.insert(name.into());
        Ok(())
    }
    pub fn may_begin_on_battlefield(&self, name: &str) -> bool {
        self.opening_battlefield.contains(name)
    }

    pub fn set_graveyard_replacements(
        &mut self,
        name: &str,
        rules: Vec<GraveyardReplacement>,
    ) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Artifact
                    | CardType::Creature
                    | CardType::Enchantment
                    | CardType::Land
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::Unsupported(
                "graveyard replacement requires a permanent source".into(),
            ));
        }
        self.version.bump();
        if rules.is_empty() {
            self.graveyard_replacements.remove(name);
        } else {
            self.graveyard_replacements.insert(name.into(), rules);
        }
        Ok(())
    }
    pub fn graveyard_replacements(&self, name: &str) -> &[GraveyardReplacement] {
        self.graveyard_replacements
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn set_creature_subtypes(
        &mut self,
        name: &str,
        types: impl IntoIterator<Item = String>,
    ) -> Result<(), Error> {
        self.version.bump();
        let types: BTreeSet<_> = types.into_iter().collect();
        match self.cards.get_mut(name).ok_or(Error::Object)? {
            Definition::TokenCreature { subtypes, .. } => *subtypes = types,
            Definition::Creature { .. }
            | Definition::CreatureLand { .. }
            | Definition::CreatureBackFace { .. }
            | Definition::CreatureFixture { .. } => {
                if types.is_empty() {
                    self.creature_subtypes.remove(name);
                } else {
                    self.creature_subtypes.insert(name.into(), types);
                }
            }
            _ => {
                return Err(Error::Unsupported(
                    "creature subtypes require a creature definition".into(),
                ));
            }
        }
        Ok(())
    }
    /// Printed subtypes only; battlefield additions are stored on object identities.
    pub fn creature_subtypes(&self, name: &str) -> BTreeSet<String> {
        match self.cards.get(name) {
            Some(Definition::TokenCreature { subtypes, .. }) => subtypes.clone(),
            Some(
                Definition::Creature { .. }
                | Definition::CreatureLand { .. }
                | Definition::CreatureBackFace { .. }
                | Definition::CreatureFixture { .. },
            ) => self
                .creature_subtypes
                .get(name)
                .cloned()
                .unwrap_or_default(),
            _ => BTreeSet::new(),
        }
    }
    /// Naming metadata is independent of implementation and format legality.
    pub fn set_nameable_cards(&mut self, names: impl IntoIterator<Item = String>) {
        self.version.bump();
        self.nameable_cards = names.into_iter().collect();
    }
    pub fn can_name_card(&self, name: &str) -> bool {
        self.nameable_cards.contains(name)
    }
    pub fn nameable_cards(&self) -> impl Iterator<Item = &str> {
        self.nameable_cards.iter().map(String::as_str)
    }
    /// Oracle face names for which there is no nonland card or face with that name.
    pub fn set_land_only_names(&mut self, names: impl IntoIterator<Item = String>) {
        self.version.bump();
        self.land_only_names = names.into_iter().collect();
    }
    pub fn can_name_nonland_card(&self, name: &str) -> bool {
        self.can_name_card(name) && !self.land_only_names.contains(name)
    }
    /// Grant a targeted instant or sorcery flashback for sacrificing one creature.
    pub fn set_flashback_sacrifice(&mut self, name: &str) -> Result<(), Error> {
        if !matches!(self.get(name), Some(Definition::TargetedSpell { .. })) {
            return Err(Error::IllegalObject);
        }
        self.version.bump();
        self.flashback_sacrifice.insert(name.into());
        Ok(())
    }
    pub(super) fn has_flashback_sacrifice(&self, name: &str) -> bool {
        self.flashback_sacrifice.contains(name)
    }
    /// The actual names of this characteristic definition (CR 709.4a).
    pub fn names<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        match self.get(key) {
            Some(Definition::SplitSpell {
                halves: [left, right],
                ..
            }) => [Some(left.as_str()), Some(right.as_str())],
            _ => [Some(key), None],
        }
        .into_iter()
        .flatten()
    }
    pub fn insert(&mut self, name: String, definition: Definition) -> Option<Definition> {
        self.version.bump();
        self.continuous_effects.remove(&name);
        self.color_indicators.remove(&name);
        self.devoid.remove(&name);
        self.split_second.remove(&name);
        self.uncounterable_spells.remove(&name);
        self.controller_anthems.remove(&name);
        self.loyalty_abilities.remove(&name);
        self.targeting_restrictions.remove(&name);
        self.combat_damage_player_abilities.remove(&name);
        self.mill_watchers.remove(&name);
        self.phase_watchers.remove(&name);
        self.sacrifice_abilities.remove(&name);
        self.channel_abilities.remove(&name);
        self.ninjutsu_costs.remove(&name);
        self.flashback_sacrifice.remove(&name);
        self.death_watchers.remove(&name);
        self.opening_battlefield.remove(&name);
        self.graveyard_replacements.remove(&name);
        self.creature_subtypes.remove(&name);
        self.battlefield_watchers.remove(&name);
        self.legendary.remove(&name);
        self.snow.remove(&name);
        self.cards.insert(name, definition)
    }
    pub fn remove(&mut self, name: &str) -> Option<Definition> {
        self.version.bump();
        self.continuous_effects.remove(name);
        self.color_indicators.remove(name);
        self.devoid.remove(name);
        self.split_second.remove(name);
        self.uncounterable_spells.remove(name);
        self.controller_anthems.remove(name);
        self.loyalty_abilities.remove(name);
        self.targeting_restrictions.remove(name);
        self.combat_damage_player_abilities.remove(name);
        self.mill_watchers.remove(name);
        self.phase_watchers.remove(name);
        self.sacrifice_abilities.remove(name);
        self.channel_abilities.remove(name);
        self.ninjutsu_costs.remove(name);
        self.flashback_sacrifice.remove(name);
        self.death_watchers.remove(name);
        self.opening_battlefield.remove(name);
        self.graveyard_replacements.remove(name);
        self.creature_subtypes.remove(name);
        self.battlefield_watchers.remove(name);
        self.legendary.remove(name);
        self.snow.remove(name);
        let removed = self.cards.remove(name);
        self.adventures
            .retain(|card, spell| self.cards.contains_key(card) || self.cards.contains_key(spell));
        removed
    }
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Definition> {
        self.version.bump();
        self.cards.get_mut(name)
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&String, &mut Definition) -> bool) {
        self.version.bump();
        self.cards.retain(|name, definition| keep(name, definition));
        self.adventures
            .retain(|card, spell| self.cards.contains_key(card) || self.cards.contains_key(spell));
        self.continuous_effects
            .retain(|name, _| self.cards.contains_key(name));
        self.color_indicators
            .retain(|name, _| self.cards.contains_key(name));
        self.devoid.retain(|name| self.cards.contains_key(name));
        self.split_second
            .retain(|name| self.cards.contains_key(name));
        self.uncounterable_spells
            .retain(|name| self.cards.contains_key(name));
        self.controller_anthems
            .retain(|name, _| self.cards.contains_key(name));
        self.loyalty_abilities
            .retain(|name, _| self.cards.contains_key(name));
        self.combat_damage_player_abilities
            .retain(|name, _| self.cards.contains_key(name));
        self.mill_watchers
            .retain(|name, _| self.cards.contains_key(name));
        self.phase_watchers
            .retain(|name, _| self.cards.contains_key(name));
        self.sacrifice_abilities
            .retain(|name, _| self.cards.contains_key(name));
        self.channel_abilities
            .retain(|name, _| self.cards.contains_key(name));
        self.ninjutsu_costs
            .retain(|name, _| self.cards.contains_key(name));
        self.flashback_sacrifice
            .retain(|name| self.cards.contains_key(name));
        self.death_watchers
            .retain(|name, _| self.cards.contains_key(name));
        self.opening_battlefield
            .retain(|name| self.cards.contains_key(name));
        self.graveyard_replacements
            .retain(|name, _| self.cards.contains_key(name));
        self.targeting_restrictions
            .retain(|name, _| self.cards.contains_key(name));
        self.legendary.retain(|name| self.cards.contains_key(name));
        self.snow.retain(|name| self.cards.contains_key(name));
        self.creature_subtypes
            .retain(|name, _| self.cards.contains_key(name));
        self.battlefield_watchers
            .retain(|name, _| self.cards.contains_key(name));
    }
    /// Printed legendary permanents only. Legendary instant/sorcery casting
    /// restrictions and continuous supertype/name changes are not supported.
    pub fn mark_legendary(&mut self, name: &str) -> Result<(), Error> {
        let definition = self.cards.get(name).ok_or(Error::Object)?;
        if !definition.card_types().iter().any(|t| {
            matches!(
                t,
                CardType::Artifact
                    | CardType::Creature
                    | CardType::Enchantment
                    | CardType::Land
                    | CardType::Planeswalker
                    | CardType::Battle
            )
        }) {
            return Err(Error::Unsupported("legendary nonpermanent".into()));
        }
        self.version.bump();
        self.legendary.insert(name.into());
        Ok(())
    }
    pub fn is_legendary(&self, name: &str) -> bool {
        self.legendary.contains(name)
    }

    /// Associate the printed Snow supertype with an existing definition.
    pub fn mark_snow(&mut self, name: &str) -> Result<(), Error> {
        self.cards.get(name).ok_or(Error::Object)?;
        self.version.bump();
        self.snow.insert(name.into());
        Ok(())
    }

    pub fn is_snow(&self, name: &str) -> bool {
        self.snow.contains(name)
    }
}
impl<const N: usize> From<[(String, Definition); N]> for Definitions {
    fn from(cards: [(String, Definition); N]) -> Self {
        cards.into_iter().collect()
    }
}
impl FromIterator<(String, Definition)> for Definitions {
    fn from_iter<T: IntoIterator<Item = (String, Definition)>>(cards: T) -> Self {
        Self {
            version: DefsVersion::fresh(),
            continuous_effects: Default::default(),
            color_indicators: Default::default(),
            devoid: Default::default(),
            split_second: Default::default(),
            uncounterable_spells: Default::default(),
            controller_anthems: Default::default(),
            loyalty_abilities: BTreeMap::new(),
            targeting_restrictions: BTreeMap::new(),
            combat_damage_player_abilities: BTreeMap::new(),
            mill_watchers: BTreeMap::new(),
            phase_watchers: BTreeMap::new(),
            sacrifice_abilities: BTreeMap::new(),
            channel_abilities: BTreeMap::new(),
            ninjutsu_costs: BTreeMap::new(),
            death_watchers: BTreeMap::new(),
            opening_battlefield: BTreeSet::new(),
            graveyard_replacements: BTreeMap::new(),
            creature_subtypes: BTreeMap::new(),
            battlefield_watchers: BTreeMap::new(),
            adventures: BTreeMap::new(),
            cards: cards.into_iter().collect(),
            legendary: BTreeSet::new(),
            snow: BTreeSet::new(),
            nameable_cards: BTreeSet::new(),
            land_only_names: BTreeSet::new(),
            flashback_sacrifice: BTreeSet::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battlefield_watcher_metadata_follows_the_permanent_definition() {
        let land = Definition::BasicLand { mana: Mana::Green };
        let mut defs = Definitions::from([("garden".into(), land.clone())]);
        let plain = serde_json::to_vec(&defs).unwrap();
        let watchers = BattlefieldWatchers {
            draw: vec![DrawWatcher {
                player: DrawPlayer::You,
                except_first_in_own_draw_step: true,
                draw_number: None,
                ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
            }],
            ..Default::default()
        };
        assert_eq!(
            defs.set_battlefield_watchers("missing", watchers.clone()),
            Err(Error::Object)
        );
        defs.set_battlefield_watchers("garden", watchers.clone())
            .unwrap();
        let mut merged = Definitions::default();
        merged.extend_disjoint(&defs).unwrap();
        assert_eq!(merged, defs);
        assert_ne!(serde_json::to_vec(&defs).unwrap(), plain);
        defs.set_battlefield_watchers("garden", Default::default())
            .unwrap();
        assert_eq!(serde_json::to_vec(&defs).unwrap(), plain);

        let mut retained = merged.clone();
        retained.retain(|_, _| false);
        retained.insert("garden".into(), land.clone());
        assert_eq!(retained, defs);
        let mut removed = merged.clone();
        removed.remove("garden");
        assert_eq!(removed, Definitions::default());
        merged.insert("garden".into(), land);
        assert_eq!(merged, defs);

        defs.insert(
            "insight".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![],
            },
        );
        assert!(matches!(
            defs.set_battlefield_watchers("insight", watchers),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn printed_subtypes_round_trip_and_do_not_survive_definition_replacement() {
        let creature = Definition::CreatureFixture {
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
        };
        let mut defs = Definitions::from([("army".into(), creature.clone())]);
        let plain = serde_json::to_vec(&defs).unwrap();
        defs.set_creature_subtypes("army", ["Army".into(), "Zombie".into()])
            .unwrap();
        assert_ne!(serde_json::to_vec(&defs).unwrap(), plain);
        assert_eq!(
            serde_json::from_slice::<Definitions>(&serde_json::to_vec(&defs).unwrap()).unwrap(),
            defs
        );
        defs.insert("army".into(), creature.clone());
        assert_eq!(serde_json::to_vec(&defs).unwrap(), plain);
        defs.set_creature_subtypes("army", ["Army".into()]).unwrap();
        defs.retain(|_, _| false);
        defs.insert("army".into(), creature);
        assert_eq!(serde_json::to_vec(&defs).unwrap(), plain);
        defs.set_creature_subtypes("army", ["Army".into()]).unwrap();
        defs.remove("army");
        assert!(defs.creature_subtypes("army").is_empty());
        assert!(
            defs.set_creature_subtypes("missing", ["Army".into()])
                .is_err()
        );
    }
    #[test]
    fn metadata_serializes_and_replacement_removal_clear_legendary_status() {
        let mut d =
            Definitions::from([("land".into(), Definition::BasicLand { mana: Mana::White })]);
        let plain = serde_json::to_vec(&d).unwrap();
        d.mark_legendary("land").unwrap();
        assert_ne!(serde_json::to_vec(&d).unwrap(), plain);
        let decoded: Definitions =
            serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(decoded, d);
        d.insert("land".into(), Definition::BasicLand { mana: Mana::Blue });
        assert!(!d.is_legendary("land"));
        d.mark_legendary("land").unwrap();
        d.remove("land");
        assert!(!d.is_legendary("land"));
        assert!(d.mark_legendary("missing").is_err());
        d.insert(
            "spell".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Counter,
            },
        );
        assert!(d.mark_legendary("spell").is_err());
    }
}

#[cfg(test)]
mod m06_metadata_tests {
    use super::*;
    #[test]
    fn indicators_and_anthems_clear_on_replacement_remove_and_retain() {
        let mut defs =
            Definitions::from([("face".into(), Definition::BasicLand { mana: Mana::Blue })]);
        defs.set_color_indicator("face", [Color::White].into())
            .unwrap();
        defs.set_controller_anthem("face", [1, 1]).unwrap();
        let saved = defs.clone();
        defs.insert("face".into(), Definition::BasicLand { mana: Mana::Red });
        assert!(defs.colors("face").is_empty());
        assert_eq!(defs.controller_anthem("face"), None);
        let mut removed = saved.clone();
        removed.remove("face");
        let mut retained = saved;
        retained.retain(|_, _| false);
        assert_eq!(removed, Definitions::default());
        assert_eq!(retained, Definitions::default());
        assert_eq!(
            defs.set_color_indicator("missing", Default::default()),
            Err(Error::Object)
        );
    }
}
