//! Artifact tap abilities, including paired abilities that use linked exile.
use super::*;
use crate::CounterKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactAbility {
    Tap(TapAbility),
    Pay(TapAbility),
    LookAndDelayedDraw {
        look: usize,
        draw: usize,
    },
    LookAtRandomHandCardAndDelayedDraw {
        draw: usize,
    },
    ExileTargetGraveyard,
    ExileLinkedGraveyardCards {
        maximum: usize,
    },
    LinkedExile {
        return_cost: ManaCost,
        add_subtype: String,
        base_stats: [i16; 2],
        counter: CounterKind,
    },
}

impl ArtifactAbility {
    fn player_effect(&self) -> Option<Effect> {
        Some(match *self {
            Self::LookAndDelayedDraw { look, draw } => Effect::LookAndDelayedDraw { look, draw },
            Self::LookAtRandomHandCardAndDelayedDraw { draw } => {
                Effect::LookAtRandomHandCardAndDelayedDraw { draw }
            }
            Self::ExileTargetGraveyard => Effect::ExileTargetGraveyard,
            Self::Tap(_)
            | Self::Pay(_)
            | Self::LinkedExile { .. }
            | Self::ExileLinkedGraveyardCards { .. } => {
                return None;
            }
        })
    }
}

/// The battlefield identity and, for acquired abilities, the copy effect
/// that supplied the pair (CR 607.2a, 607.2q, 607.5). Stack copies keep this link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExileLink {
    pub source: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<PermanentCopyProvenance>,
}

impl ExileLink {
    pub(super) fn of(source: &crate::Object) -> Self {
        Self {
            source: source.id,
            copy: source.permanent_copy,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactActivationPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub targets: Vec<Player>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graveyard_targets: Option<Vec<ObjectId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_graveyard: Option<SameGraveyardTargets>,
}

impl ArtifactActivationPrompt {
    pub(super) fn has_targets(&self) -> bool {
        !self.targets.is_empty()
            || self
                .graveyard_targets
                .as_ref()
                .is_some_and(|ids| !ids.is_empty())
            || self
                .same_graveyard
                .as_ref()
                .is_some_and(|group| group.cards.iter().any(|ids| !ids.is_empty()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SameGraveyardTargets {
    pub maximum: usize,
    /// Legal public targets, indexed by graveyard owner.
    pub cards: [Vec<ObjectId>; 2],
}

impl SameGraveyardTargets {
    pub fn accepts(&self, cards: &[ObjectId]) -> bool {
        cards.len() <= self.maximum
            && cards.iter().collect::<BTreeSet<_>>().len() == cards.len()
            && self
                .cards
                .iter()
                .any(|legal| cards.iter().all(|id| legal.contains(id)))
    }

    pub fn accepts_replacements(
        &self,
        original: &[ObjectId],
        replacements: &[Option<ObjectId>],
    ) -> bool {
        if original.len() != replacements.len() {
            return false;
        }
        let mut seen = BTreeSet::new();
        let mut legal = vec![];
        for (&old, &new) in original.iter().zip(replacements) {
            let target = new.unwrap_or(old);
            if !seen.insert(target) {
                return false;
            }
            if self.cards.iter().any(|ids| ids.contains(&target)) {
                legal.push(target);
            } else if new.is_some() {
                return false;
            }
        }
        // An already-illegal target may be kept under CR 115.7d.
        self.accepts(&legal)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactReturnSource {
    pub source: ObjectId,
    pub creature_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraveyardExileSource {
    pub source: ObjectId,
    pub has_targets: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactReturnPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub creatures: Vec<ObjectId>,
    pub cost: ManaCost,
}

fn can_tap(defs: &Definitions, s: &Snapshot, actor: Player, source: &crate::Object) -> bool {
    source.zone == Zone::Battlefield
        && source.controller == actor
        && !source.tapped
        && continuous::tap_ready(defs, s, source.id)
}

fn ability<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a ArtifactAbility, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if !can_tap(defs, s, actor, object) {
        return Err(Error::IllegalObject);
    }
    let (Definition::Artifact {
        ability: Some(ability),
        ..
    }
    | Definition::Vehicle {
        ability: Some(ability),
        ..
    }) = s.state.faces(object).definition(defs)
    else {
        return Err(Error::IllegalObject);
    };
    prohibitions::check_nonmana_activation(defs, s, source)?;
    Ok(ability)
}

fn linked_source_error(error: Error) -> Error {
    // The linked activation must not confirm a guessed hidden identity.
    match error {
        Error::Object => Error::IllegalObject,
        other => other,
    }
}

impl Game<'_> {
    pub fn artifact_activation_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<ArtifactActivationPrompt, Error> {
        self.require_priority(actor)?;
        let defs = self.definitions;
        let s = &self.snapshot;
        let ability = ability(defs, s, actor, source)?;
        if matches!(ability, ArtifactAbility::Tap(_) | ArtifactAbility::Pay(_)) {
            return Err(Error::IllegalObject);
        }
        let targeting_source = targeting::Source::ability(defs, s, actor, source);
        let mut prompt = ArtifactActivationPrompt {
            actor,
            source,
            targets: vec![],
            graveyard_targets: None,
            same_graveyard: None,
        };
        if let Some(effect) = ability.player_effect() {
            prompt.targets = [Player::One, Player::Two]
                .into_iter()
                .filter(|&p| spell_target(defs, s, &targeting_source, &effect, Target::Player(p)))
                .collect();
        } else {
            let link = ExileLink::of(&s.state.objects[&source]);
            if let ArtifactAbility::ExileLinkedGraveyardCards { maximum } = ability {
                prompt.same_graveyard = Some(same_graveyard_targets(
                    defs,
                    s,
                    &targeting_source,
                    link,
                    *maximum,
                ));
            } else {
                let effect = Effect::ExileLinkedGraveyardCard { link };
                prompt.graveyard_targets =
                    Some(graveyard_targets(defs, s, &targeting_source, &effect).collect());
            }
        }
        Ok(prompt)
    }

    pub fn artifact_return_prompt_for_payment(
        &self,
        actor: Player,
        source: ObjectId,
        staged: bool,
    ) -> Result<ArtifactReturnPrompt, Error> {
        self.require_priority(actor)?;
        let s = &self.snapshot;
        let ArtifactAbility::LinkedExile { return_cost, .. } =
            ability(self.definitions, s, actor, source).map_err(linked_source_error)?
        else {
            return Err(Error::IllegalObject);
        };
        if !turns::sorcery_timing(s, actor) {
            return Err(Error::Timing);
        }
        if !staged && !can_pay(return_cost, &s.mana[actor.index()]) {
            return Err(Error::Payment);
        }
        Ok(ArtifactReturnPrompt {
            actor,
            source,
            creatures: linked_creatures(
                self.definitions,
                s,
                ExileLink::of(&s.state.objects[&source]),
            ),
            cost: return_cost.clone(),
        })
    }
}

fn graveyard_targets<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    source: &'a targeting::Source,
    effect: &'a Effect,
) -> impl Iterator<Item = ObjectId> + 'a {
    s.state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Graveyard)
        .map(|o| o.id)
        .filter(|&id| spell_target(defs, s, source, effect, Target::Object(id)))
}

pub(super) fn same_graveyard_targets(
    defs: &Definitions,
    s: &Snapshot,
    source: &targeting::Source,
    link: ExileLink,
    maximum: usize,
) -> SameGraveyardTargets {
    let mut cards = [vec![], vec![]];
    let effect = Effect::ExileLinkedGraveyardCard { link };
    for card in graveyard_targets(defs, s, source, &effect) {
        cards[s.state.objects[&card].owner.index()].push(card);
    }
    SameGraveyardTargets { maximum, cards }
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: Player,
) -> Result<(), Error> {
    let effect = ability(defs, s, actor, source)?
        .player_effect()
        .ok_or(Error::IllegalObject)?;
    activate_targeted(defs, s, actor, source, Target::Player(target), effect, true)
}

pub(super) fn activate_exile(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    card: ObjectId,
) -> Result<(), Error> {
    if !matches!(
        ability(defs, s, actor, source).map_err(linked_source_error)?,
        ArtifactAbility::LinkedExile { .. }
    ) {
        return Err(Error::IllegalObject);
    }
    let effect = Effect::ExileLinkedGraveyardCard {
        link: ExileLink::of(&s.state.objects[&source]),
    };
    activate_targeted(defs, s, actor, source, Target::Object(card), effect, false)
}

pub(super) fn activate_exile_cards(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    cards: &[ObjectId],
) -> Result<(), Error> {
    let ArtifactAbility::ExileLinkedGraveyardCards { maximum } =
        ability(defs, s, actor, source).map_err(linked_source_error)?
    else {
        return Err(Error::IllegalObject);
    };
    let object = &s.state.objects[&source];
    let link = ExileLink::of(object);
    let targeting_source = targeting::Source::ability(defs, s, actor, source);
    let effect = Effect::ExileLinkedGraveyardCard { link };
    if cards.len() > *maximum
        || cards.iter().collect::<BTreeSet<_>>().len() != cards.len()
        || !cards
            .iter()
            .all(|&id| spell_target(defs, s, &targeting_source, &effect, Target::Object(id)))
    {
        return Err(Error::Target);
    }
    let graveyard = cards.first().map(|id| s.state.objects[id].owner);
    if cards
        .iter()
        .any(|id| Some(s.state.objects[id].owner) != graveyard)
    {
        return Err(Error::Target);
    }
    let kind = SpellKind::LinkedGraveyardExile {
        source_card: object.card.clone(),
        link,
        cards: cards.to_vec(),
    };
    tap(s, source);
    push(s, actor, kind)
}

fn activate_targeted(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: Target,
    effect: Effect,
    sacrifice: bool,
) -> Result<(), Error> {
    if !spell_target(
        defs,
        s,
        &targeting::Source::ability(defs, s, actor, source),
        &effect,
        target,
    ) {
        return Err(Error::Target);
    }
    let source_card = s.state.objects[&source].card.clone();
    tap(s, source);
    if sacrifice {
        zones::move_cost(defs, s, source, ZoneCost::Sacrifice)?;
    }
    push(
        s,
        actor,
        SpellKind::TargetedAbility {
            source,
            source_card,
            target,
            effect,
        },
    )
}

pub(super) fn activate_return(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let ArtifactAbility::LinkedExile {
        return_cost,
        add_subtype,
        base_stats,
        counter,
    } = ability(defs, s, actor, source).map_err(linked_source_error)?
    else {
        return Err(Error::IllegalObject);
    };
    if !turns::sorcery_timing(s, actor) {
        return Err(Error::Timing);
    }
    let object = &s.state.objects[&source];
    let kind = SpellKind::Ability {
        source,
        source_card: object.card.clone(),
        instructions: vec![Instruction::ReturnLinkedCreatures {
            link: ExileLink::of(object),
            add_subtype: add_subtype.clone(),
            base_stats: *base_stats,
            counter: *counter,
        }],
    };
    mana_payment::prepare(defs, s, actor, return_cost, payment, |s| {
        if s.state
            .objects
            .get(&source)
            .is_some_and(|object| can_tap(defs, s, actor, object))
        {
            Ok(())
        } else {
            Err(Error::IllegalObject)
        }
    })?;
    mana_payment::deduct(s, actor, payment);
    push(s, actor, kind)?;
    tap(s, source);
    zones::move_cost(defs, s, source, ZoneCost::Sacrifice)?;
    state_based_actions(defs, s)?;
    Ok(())
}

fn tap(s: &mut Snapshot, source: ObjectId) {
    s.state.objects.get_mut(&source).unwrap().tapped = true;
}

pub(super) fn push(s: &mut Snapshot, actor: Player, kind: SpellKind) -> Result<(), Error> {
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.stack.push(Spell {
        cost_choice: None,
        object,
        controller: actor,
        kind,
    });
    s.passes = 0;
    Ok(())
}

fn linked_creatures(defs: &Definitions, s: &Snapshot, link: ExileLink) -> Vec<ObjectId> {
    zones::linked_cards(&s.state, link)
        .filter(|o| continuous::types(defs, &s.state, o.id).contains(&CardType::Creature))
        .map(|o| o.id)
        .collect()
}

pub(super) fn return_creatures(
    defs: &Definitions,
    s: &mut Snapshot,
    link: ExileLink,
    modification: &entries::EntryModification,
) -> Result<(), Error> {
    let cards = linked_creatures(defs, s, link);
    entries::enter_modified_batch(defs, s, &cards, modification)
}

#[cfg(test)]
#[path = "artifacts/linked_exile_tests.rs"]
mod linked_exile_tests;

#[cfg(test)]
#[path = "artifacts/vehicle_tests.rs"]
mod vehicle_tests;

#[cfg(test)]
mod tests {
    use super::*;
    fn defs(ability: ArtifactAbility) -> Definitions {
        Definitions::from([(
            "bauble".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost::default(),
                ability: Some(ability),
            },
        )])
    }
    fn setup() -> Setup {
        Setup {
            active: Player::One,
            life: [20, 20],
            objects: vec![SetupObject {
                card: "bauble".into(),
                owner: Player::One,
                zone: Zone::Battlefield,
            }],
        }
    }
    #[test]
    fn sacrifice_and_ability_allocation_rollback_together_and_tapped_sources_fail() {
        let defs = defs(ArtifactAbility::ExileTargetGraveyard);
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let action = Action::ActivateArtifact {
            source: ObjectId(1),
            target: Player::Two,
        };
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .tapped = true;
        let before = g.snapshot().clone();
        assert_eq!(g.act(Player::One, &action), Err(Error::IllegalObject));
        assert_eq!(g.snapshot(), &before);
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .untap();
        for next in [u64::MAX - 1, u64::MAX] {
            g.snapshot.state.next_id = next;
            let before = g.snapshot().clone();
            assert_eq!(g.act(Player::One, &action), Err(Error::Capacity));
            assert_eq!(g.snapshot(), &before);
        }
    }
    #[test]
    fn failed_upkeep_trigger_allocation_restores_turn_and_delayed_effect() {
        let defs = defs(ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 });
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        g.act(
            Player::One,
            &Action::ActivateArtifact {
                source: ObjectId(1),
                target: Player::Two,
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(g.snapshot.delayed_triggers.len(), 1);
        // Controlled phase/allocator fixture: drive the real end-step transition transaction.
        g.snapshot.turn.as_mut().unwrap().step = Step::End;
        g.act(Player::One, &Action::Pass).unwrap();
        g.snapshot.state.next_id = u64::MAX;
        let before = g.snapshot().clone();
        assert_eq!(g.act(Player::Two, &Action::Pass), Err(Error::Capacity));
        assert_eq!(g.snapshot(), &before);
    }

    #[test]
    fn no_legal_player_omits_the_source_and_rejects_activation_atomically() {
        let defs = defs(ArtifactAbility::ExileTargetGraveyard);
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        for player in [Player::One, Player::Two] {
            targeting::grant(
                &mut g.snapshot,
                player,
                TargetingRestriction::Shroud,
                true,
                false,
            );
        }
        let actor = Player::One;
        let source = ObjectId(1);
        assert!(
            g.priority_prompt(actor)
                .unwrap()
                .artifact_ability_sources
                .is_empty()
        );
        assert!(
            g.artifact_activation_prompt(actor, source)
                .unwrap()
                .targets
                .is_empty()
        );
        let before = g.snapshot().clone();
        for target in [Player::One, Player::Two] {
            assert_eq!(
                g.act(actor, &Action::ActivateArtifact { source, target }),
                Err(Error::Target)
            );
            assert_eq!(g.snapshot(), &before);
        }
    }
}
