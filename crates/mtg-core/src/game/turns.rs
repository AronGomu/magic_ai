use super::*;
use std::collections::VecDeque;

#[cfg(test)]
mod upkeep_tests;

#[cfg(test)]
mod flash_timing_tests {
    use super::*;
    use Player::{One as A, Two as B};

    #[test]
    fn veil_cast_history_survives_repeat_cleanup_but_grants_expire() {
        let mut defs = definitions();
        if let Definition::Creature { stats, .. } = defs.get_mut("ordinary").unwrap() {
            *stats = Stats::Fixed {
                power: 0,
                toughness: 0,
            };
        }
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects: vec![SetupObject {
                    card: "ordinary".into(),
                    owner: A,
                    zone: Zone::Hand,
                }],
            },
        )
        .unwrap();
        let entered = g
            .snapshot
            .state
            .move_object(ObjectId(1), Zone::Battlefield)
            .unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&entered)
            .unwrap()
            .temporary_stats = [1, 1];
        g.snapshot.cast_colors_this_turn[B.index()].insert(Color::Black);
        g.snapshot.uncounterable_players.insert(A);
        g.snapshot.turn.as_mut().unwrap().step = Step::Cleanup;
        finish_cleanup(&defs, &mut g.snapshot).unwrap(); // 0/0 dies, repeat-cleanup priority
        assert_eq!(g.snapshot.active, A);
        assert!(g.snapshot.cast_colors_this_turn[B.index()].contains(&Color::Black));
        assert!(g.snapshot.uncounterable_players.is_empty());
        finish_cleanup(&defs, &mut g.snapshot).unwrap();
        assert_eq!(g.snapshot.active, B);
        assert!(
            g.snapshot
                .cast_colors_this_turn
                .iter()
                .all(BTreeSet::is_empty)
        );
    }

    #[test]
    fn departure_history_expires_only_when_the_next_turn_begins() {
        let defs = Definitions::default();
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects: vec![],
            },
        )
        .unwrap();
        g.snapshot.state.permanent_left_battlefield_this_turn = [true, true];
        g.snapshot.turn.as_mut().unwrap().step = Step::End;
        assert_eq!(
            g.observe(A).permanent_left_battlefield_this_turn,
            [true, true]
        );
        assert_eq!(
            g.observe(B).permanent_left_battlefield_this_turn,
            [true, true]
        );
        finish_cleanup(&defs, &mut g.snapshot).unwrap();
        assert_eq!(
            g.observe(A).permanent_left_battlefield_this_turn,
            [false; 2]
        );
        assert_eq!(g.snapshot.active, B);
        assert_eq!(g.snapshot.turn.as_ref().unwrap().number, 2);
    }

    fn definitions() -> Definitions {
        [false, true]
            .into_iter()
            .map(|flash| {
                (
                    if flash { "flash" } else { "ordinary" }.into(),
                    Definition::Creature {
                        additional_types: Default::default(),
                        cost: ManaCost::default(),
                        stats: Stats::Fixed {
                            power: 1,
                            toughness: 1,
                        },
                        keywords: if flash {
                            [Keyword::Flash].into()
                        } else {
                            BTreeSet::new()
                        },
                        abilities: Default::default(),
                    },
                )
            })
            .collect()
    }

    #[test]
    fn flash_and_normal_casts_agree_between_prompts_and_actions_at_priority_steps() {
        let defs = definitions();
        for step in [
            Step::Upkeep,
            Step::Draw,
            Step::PrecombatMain,
            Step::BeginningCombat,
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::FirstStrikeDamage,
            Step::CombatDamage,
            Step::EndCombat,
            Step::PostcombatMain,
            Step::End,
        ] {
            for actor in [A, B] {
                for flash in [false, true] {
                    let setup = Setup {
                        active: A,
                        life: [20, 20],
                        objects: vec![SetupObject {
                            card: if flash { "flash" } else { "ordinary" }.into(),
                            owner: actor,
                            zone: Zone::Hand,
                        }],
                    };
                    let mut g = Game::with_turns(&defs, &setup).unwrap();
                    g.snapshot.turn.as_mut().unwrap().step = step;
                    g.snapshot.state.priority = actor;
                    let allowed = flash
                        || (actor == A
                            && matches!(step, Step::PrecombatMain | Step::PostcombatMain));
                    let before = g.snapshot.clone();
                    assert_eq!(g.creature_cast_prompt(actor, ObjectId(1)).is_ok(), allowed);
                    assert_eq!(
                        g.priority_prompt(actor)
                            .unwrap()
                            .creature_spells
                            .contains(&ObjectId(1)),
                        allowed
                    );
                    assert_eq!(
                        g.act(
                            actor,
                            &Action::CastCreature {
                                spell: ObjectId(1),
                                payment: [0; 6]
                            }
                        )
                        .is_ok(),
                        allowed
                    );
                    if !allowed {
                        assert_eq!(g.snapshot, before);
                    }
                }
            }
        }
    }

    #[test]
    fn flash_cannot_interrupt_a_turn_based_choice_or_skip_summoning_sickness() {
        let defs = definitions();
        let setup = Setup {
            active: A,
            life: [20, 20],
            objects: vec![SetupObject {
                card: "flash".into(),
                owner: A,
                zone: Zone::Hand,
            }],
        };
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        g.snapshot.turn.as_mut().unwrap().pending = Some(Pending::Attackers);
        let before = g.snapshot.clone();
        assert!(
            g.act(
                A,
                &Action::CastCreature {
                    spell: ObjectId(1),
                    payment: [0; 6]
                }
            )
            .is_err()
        );
        assert!(g.creature_cast_prompt(A, ObjectId(1)).is_err());
        assert_eq!(g.snapshot, before);
        g.snapshot.turn.as_mut().unwrap().pending = None;
        g.act(
            A,
            &Action::CastCreature {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::Pass).unwrap();
        let permanent = g
            .snapshot
            .state
            .objects
            .values()
            .find(|o| o.zone == Zone::Battlefield)
            .unwrap()
            .id;
        assert!(!g.snapshot.turn.as_ref().unwrap().ready.contains(&permanent));
        // Damage-boundary fixture mode has no normal turn/casting window.
        let mut g = Game::new(&defs, &setup).unwrap();
        assert!(
            g.act(
                A,
                &Action::CastCreature {
                    spell: ObjectId(1),
                    payment: [0; 6]
                }
            )
            .is_err()
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningCombat,
    DeclareAttackers,
    DeclareBlockers,
    FirstStrikeDamage,
    CombatDamage,
    EndCombat,
    PostcombatMain,
    End,
    Cleanup,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnView {
    #[serde(default, skip_serializing_if = "TurnSchedule::is_empty")]
    pub schedule: TurnSchedule,
    #[serde(default, skip_serializing_if = "no_draws")]
    pub draws_this_draw_step: [u32; 2],
    #[serde(default, skip_serializing_if = "no_life_loss")]
    pub life_lost_this_turn: [bool; 2],
    pub spells_cast: [u32; 2],
    pub number: u32,
    pub active: Player,
    pub step: Step,
    pub lands_played: u16,
    pub combat: Combat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnEffect {
    /// Insert a turn immediately after the current turn (CR 500.7).
    Extra,
    /// Skip the player's next regular or extra turn (CR 614.10).
    SkipNext,
}

/// Public turn and upkeep changes that have yet to be used.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnSchedule {
    /// Extra turns are taken from the end of this list (CR 500.7).
    pub extra_turns: Vec<Player>,
    /// The regular turn to resume with after the extra turns, if one is deferred.
    pub next_regular_turn: Option<Player>,
    /// One effect is consumed for each skipped occurrence (CR 614.10a).
    pub skip_turns: [u16; 2],
    pub skip_upkeeps: [u16; 2],
    /// Additional upkeep steps remaining before the current turn's draw step.
    pub extra_upkeeps: u16,
}

impl TurnSchedule {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    fn next_player(&mut self, active: Player) -> Player {
        let mut regular = self.next_regular_turn.take().unwrap_or(active.opponent());
        while let Some(extra) = self.extra_turns.pop() {
            if !consume_skip(&mut self.skip_turns[extra.index()]) {
                self.next_regular_turn = Some(regular);
                return extra;
            }
        }
        while consume_skip(&mut self.skip_turns[regular.index()]) {
            regular = regular.opponent();
        }
        regular
    }
}

pub(super) fn schedule_turn(
    s: &mut Snapshot,
    player: Player,
    effect: TurnEffect,
) -> Result<(), Error> {
    let schedule = &mut s.turn.as_mut().ok_or(Error::Timing)?.schedule;
    match effect {
        TurnEffect::Extra => schedule.extra_turns.push(player),
        TurnEffect::SkipNext => {
            let count = &mut schedule.skip_turns[player.index()];
            *count = count.checked_add(1).ok_or(Error::Capacity)?;
        }
    }
    Ok(())
}

fn consume_skip(count: &mut u16) -> bool {
    let skip = *count != 0;
    *count = count.saturating_sub(1);
    skip
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscardPrompt {
    pub actor: Player,
    pub candidates: Vec<ObjectId>,
    pub count: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnPrompt {
    Attackers(AttackPrompt),
    Blockers(BlockPrompt),
    CombatDamage(DamagePrompt),
    Discard(DiscardPrompt),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Pending {
    Attackers,
    Blockers,
    Damage(Player),
    Discard,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TurnState {
    #[serde(default, skip_serializing_if = "TurnSchedule::is_empty")]
    pub schedule: TurnSchedule,
    #[serde(default, skip_serializing_if = "no_draws")]
    pub draws_this_draw_step: [u32; 2],
    /// Successful draws from all steps, including before a limit enters.
    #[serde(default, skip_serializing_if = "no_draws")]
    pub draws_this_turn: [u32; 2],
    /// Enable event tracking for catalogues with a life-loss-history consumer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life_lost_this_turn: Option<[bool; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacked_this_turn: Option<bool>,
    pub spells_cast: [u32; 2],
    pub number: u32,
    pub step: Step,
    pub lands_played: u16,
    pub ready: BTreeSet<ObjectId>,
    pub libraries: [VecDeque<ObjectId>; 2],
    pub combat: Combat,
    pub pending: Option<Pending>,
}
impl TurnState {
    pub fn view(&self, active: Player) -> TurnView {
        TurnView {
            schedule: self.schedule.clone(),
            draws_this_draw_step: self.draws_this_draw_step,
            life_lost_this_turn: self.life_lost_this_turn.unwrap_or_default(),
            spells_cast: self.spells_cast,
            number: self.number,
            active,
            step: self.step,
            lands_played: self.lands_played,
            combat: self.combat.public_view(),
        }
    }
}
impl Game<'_> {
    /// Controlled setup at the first precombat main phase. Ordered library
    /// entries are top-first. Initial battlefield objects predate this turn.
    /// Use Game::start for opening-hand generation and mulligans.
    pub fn with_turns<'a>(definitions: &'a Definitions, setup: &Setup) -> Result<Game<'a>, Error> {
        for object in &setup.objects {
            if matches!(
                definitions.get(&object.card),
                Some(Definition::CreatureFixture { .. })
            ) && matches!(object.zone, Zone::Battlefield | Zone::Hand | Zone::Library)
            {
                return Err(Error::Unsupported(format!(
                    "{} is a damage-only fixture",
                    object.card
                )));
            }
        }
        let mut game = Game::new(definitions, setup)?;
        let mut libraries = [VecDeque::new(), VecDeque::new()];
        for object in game.snapshot.state.objects.values() {
            if object.zone == Zone::Library {
                libraries[object.owner.index()].push_back(object.id);
            }
        }
        let ready = game
            .snapshot
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Battlefield && o.controller == setup.active)
            .map(|o| o.id)
            .collect();
        game.snapshot.turn = Some(TurnState {
            schedule: TurnSchedule::default(),
            draws_this_draw_step: [0; 2],
            draws_this_turn: [0; 2],
            life_lost_this_turn: definitions.tracks_life_loss().then_some([false; 2]),
            attacked_this_turn: definitions.tracks_attacks().then_some(false),
            spells_cast: [0; 2],
            number: 1,
            step: Step::PrecombatMain,
            lands_played: 0,
            ready,
            libraries,
            combat: Combat::default(),
            pending: None,
        });
        game.snapshot.mark_settled_pass(definitions);
        Ok(game)
    }
    /// Controlled setup at the beginning of the first turn, before its upkeep.
    /// This is initial construction, never a midgame phase/turn transition.
    pub fn with_beginning_turns<'a>(
        definitions: &'a Definitions,
        setup: &Setup,
        outcomes: &[u64],
    ) -> Result<Game<'a>, Error> {
        let mut game = Self::with_turns(definitions, setup)?;
        game.snapshot.clear_settled_pass();
        game.snapshot.game_random = Some(crate::RandomTape::new(outcomes.to_vec()));
        start_upkeep_or_draw(definitions, &mut game.snapshot)?;
        Ok(game)
    }
    /// Turn-based decisions have their own actor and happen before priority.
    pub fn turn_prompt(&self, actor: Player) -> Result<Option<TurnPrompt>, Error> {
        if self.snapshot.replacement.is_some() || self.snapshot.devour.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        if self.snapshot.legends.is_some() {
            return Ok(None);
        }
        let Some(turn) = &self.snapshot.turn else {
            return Ok(None);
        };
        let Some(pending) = turn.pending else {
            return Ok(None);
        };
        let expected = pending_actor(&self.snapshot, pending);
        if actor != expected {
            return Err(Error::Priority);
        }
        Ok(Some(match pending {
            Pending::Attackers => {
                TurnPrompt::Attackers(combat::attack_prompt(self.definitions, &self.snapshot))
            }
            Pending::Blockers => {
                TurnPrompt::Blockers(combat::block_prompt(self.definitions, &self.snapshot))
            }
            Pending::Damage(_) => TurnPrompt::CombatDamage(combat::damage_prompt(
                self.definitions,
                &self.snapshot,
                actor,
            )),
            Pending::Discard => {
                let candidates: Vec<_> = self
                    .snapshot
                    .state
                    .objects
                    .values()
                    .filter(|o| o.zone == Zone::Hand && o.owner == actor)
                    .map(|o| o.id)
                    .collect();
                TurnPrompt::Discard(DiscardPrompt {
                    actor,
                    count: excess_hand_cards(&self.snapshot, actor, candidates.len()),
                    candidates,
                })
            }
        }))
    }
    pub fn decision_actor(&self) -> Option<Player> {
        if let Some(p) = &self.snapshot.replacement {
            return Some(p.prompt.actor);
        }
        if self.snapshot.progress != Progress::Active {
            return None;
        }
        if let Some(p) = &self.snapshot.devour {
            return Some(p.prompt.actor);
        }
        if let Some(pending) = &self.snapshot.legends {
            return Some(pending.prompt().actor);
        }
        if let Some(opening) = &self.snapshot.opening {
            return Some(opening.actor);
        }
        if let Some(resolving) = &self.snapshot.resolving {
            return Some(resolving.actor());
        }
        if let Some(actor) = triggers::ordering_actor(&self.snapshot) {
            return Some(actor);
        }
        Some(
            self.snapshot
                .turn
                .as_ref()
                .and_then(|t| t.pending)
                .map_or(self.snapshot.state.priority, |p| {
                    pending_actor(&self.snapshot, p)
                }),
        )
    }
    pub fn creature_cast_prompt(
        &self,
        actor: Player,
        spell: ObjectId,
    ) -> Result<CreatureCastPrompt, Error> {
        self.creature_cast_prompt_for_payment(actor, spell, false)
    }

    /// Describe the announcement before funding, even if the current pool is short.
    pub fn creature_cast_prompt_for_payment(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<CreatureCastPrompt, Error> {
        self.require_priority(actor)?;
        if let Some(object) = self.snapshot.state.objects.get(&spell)
            && object.zone == Zone::Graveyard
            && !permissions::from_own_graveyard(self.definitions, &self.snapshot, actor, object)
        {
            return escape::prompt(self.definitions, &self.snapshot, actor, spell, staged);
        }
        self.creature_cast_prompt_in_window(actor, spell, staged)
    }

    pub(super) fn creature_cast_prompt_in_window(
        &self,
        actor: Player,
        spell: ObjectId,
        staged: bool,
    ) -> Result<CreatureCastPrompt, Error> {
        let defs = self.definitions;
        let s = &self.snapshot;
        let definition = creature_definition(defs, s, actor, spell)?;
        let printed = definition.mana_cost().unwrap();
        let (cost, x) = if definition.has_variable_mana_cost() {
            let (cost, x) = spell_costs::for_variable_spell(defs, s, actor, spell, printed)?;
            (cost, Some(x))
        } else {
            (
                permissions::spell_cost(defs, s, actor, spell, printed)?,
                None,
            )
        };
        let mut prompt = CreatureCastPrompt {
            actor,
            spell,
            cost,
            available: s.mana[actor.index()],
            adventure: None,
            x,
            convoke: None,
            delve: None,
            escape: None,
            alternative: None,
        };
        creature_payment::offer(defs, s, definition, &mut prompt, staged)?;
        Ok(prompt)
    }
}
fn pending_actor(s: &Snapshot, pending: Pending) -> Player {
    match pending {
        Pending::Attackers | Pending::Discard => s.active,
        Pending::Blockers => s.active.opponent(),
        Pending::Damage(actor) => actor,
    }
}
pub(super) fn sorcery_timing(s: &Snapshot, actor: Player) -> bool {
    s.active == actor
        && s.stack.is_empty()
        && s.turn.as_ref().is_some_and(|t| {
            t.pending.is_none() && matches!(t.step, Step::PrecombatMain | Step::PostcombatMain)
        })
}
fn can_play_land(s: &Snapshot, actor: Player) -> bool {
    sorcery_timing(s, actor) && s.turn.as_ref().is_some_and(|t| t.lands_played == 0)
}

pub(super) fn land_face_for_play<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    object: &'a crate::Object,
) -> Result<&'a str, Error> {
    if !can_play_land(s, actor) {
        return Err(Error::Timing);
    }
    if !object.is_card() || !permissions::has_play_origin(s, actor, object) {
        return Err(Error::IllegalObject);
    }
    let def = &defs[&object.card];
    if matches!(def, Definition::ModalLandFace { .. }) {
        return Err(Error::IllegalObject);
    }
    if matches!(def, Definition::BasicLand { .. }) || def.is_nonbasic_land() {
        return Ok(&object.card);
    }
    defs.modal_land_face(&object.card)
        .ok_or(Error::IllegalObject)
}

pub(super) fn play_land(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
) -> Result<(), Error> {
    let object = s.state.objects.get(&id).ok_or(Error::Object)?;
    let face = land_face_for_play(defs, s, actor, object)?;
    let played = if face == object.card {
        s.state.objects.get_mut(&id).unwrap().controller = actor;
        triggers::enter_battlefield(defs, s, id)?.ok_or(Error::IllegalObject)?
    } else {
        entries::enter_played_face(
            defs,
            s,
            entries::Entry::new(Some(id), face.into(), object.owner, actor),
        )?
    };
    s.turn.as_mut().unwrap().lands_played += 1;
    s.passes = 0;
    triggers::land_played(defs, s, actor, played)
}
pub(super) fn creature_definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    id: ObjectId,
) -> Result<&'a Definition, Error> {
    let object = s.state.objects.get(&id).ok_or(Error::Object)?;
    permissions::require_cast_origin(defs, s, actor, id)?;
    match &defs[&object.card] {
        definition @ Definition::Creature { .. } => {
            creature_timing(defs, s, actor, id, definition)?;
            Ok(definition)
        }
        _ => Err(Error::IllegalObject),
    }
}
pub(super) fn creature_timing(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    id: ObjectId,
    definition: &Definition,
) -> Result<(), Error> {
    if permissions::sorcery_timing(s, actor, id)
        || s.turn.is_some()
            && continuous::with_current(defs, &s.state, id, |v| v.abilities.contains("Flash"))
                .unwrap_or_else(|| definition.has_flash())
    {
        Ok(())
    } else {
        Err(Error::Timing)
    }
}

pub(super) fn cast_creature(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    payment: creature_payment::Payment<'_>,
) -> Result<(), Error> {
    let definition = creature_definition(defs, s, actor, id)?;
    if definition.has_variable_mana_cost() {
        return Err(Error::Choice);
    }
    let (object, cost_choice) = if creature_payment::uses_special_payment(definition) {
        creature_payment::cast(defs, s, actor, id, definition, &payment)?
    } else {
        if !payment.exile.is_empty() || payment.convoke.is_some() {
            return Err(Error::Payment);
        }
        casting::pay_cost(
            defs,
            s,
            actor,
            id,
            definition.mana_cost().unwrap(),
            None,
            &CastPayment::Mana(payment.mana),
        )?;
        (casting::move_to_stack(defs, s, actor, id)?, None)
    };
    finish_creature_cast(defs, s, actor, object, cost_choice)
}

pub(super) fn finish_creature_cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    object: ObjectId,
    cost_choice: Option<CastCostChoice>,
) -> Result<(), Error> {
    s.stack.push(Spell {
        cost_choice,
        object,
        controller: actor,
        kind: SpellKind::Creature,
    });
    triggers::spell_cast(defs, s, actor, object)?;
    s.passes = 0;
    Ok(())
}
pub(super) fn apply_choice(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    action: &Action,
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let pending = s
        .turn
        .as_ref()
        .and_then(|t| t.pending)
        .ok_or(Error::Timing)?;
    if actor != pending_actor(s, pending) {
        return Err(Error::Priority);
    }
    match (pending, action) {
        (Pending::Attackers, Action::DeclareAttacks { attacks }) => {
            combat::declare_attacks(defs, s, attacks)
        }
        (Pending::Attackers, Action::DeclareAttackers { attackers }) => {
            combat::declare_attackers(defs, s, attackers)
        }
        (Pending::Blockers, Action::DeclareBlockers { blocks }) => {
            combat::declare_blockers(defs, s, blocks)
        }
        (Pending::Damage(_), Action::AssignCombatDamage { assignments }) => {
            combat::assign_damage(defs, s, actor, assignments)
        }
        (Pending::Discard, Action::Discard { cards }) => {
            let hand: BTreeSet<_> = s
                .state
                .objects
                .values()
                .filter(|o| o.owner == actor && o.zone == Zone::Hand)
                .map(|o| o.id)
                .collect();
            let selected: BTreeSet<_> = cards.iter().copied().collect();
            if selected.len() != cards.len()
                || selected.len() != excess_hand_cards(s, actor, hand.len())
                || !selected.is_subset(&hand)
            {
                return Err(Error::Choice);
            }
            zones::move_batch(
                defs,
                s,
                &selected.into_iter().collect::<Vec<_>>(),
                Zone::Graveyard,
            )?;
            s.turn.as_mut().unwrap().pending = None;
            finish_cleanup(defs, s)
        }
        _ => Err(Error::Choice),
    }
}
pub(super) fn advance(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    let step = s.turn.as_ref().unwrap().step;
    s.state.priority = s.active;
    match step {
        Step::Upkeep => next_upkeep_or_draw(defs, s)?,
        Step::Draw => {
            let turn = s.turn.as_mut().unwrap();
            turn.step = Step::PrecombatMain;
            turn.draws_this_draw_step = [0; 2];
            radiation::precombat_main(s)?;
        }
        Step::PrecombatMain => s.turn.as_mut().unwrap().step = Step::BeginningCombat,
        Step::BeginningCombat => {
            let turn = s.turn.as_mut().unwrap();
            turn.step = Step::DeclareAttackers;
            turn.pending = Some(Pending::Attackers);
            turn.combat = Combat::default();
        }
        Step::DeclareAttackers => {
            let turn = s.turn.as_mut().unwrap();
            if turn.combat.attackers_were_declared {
                turn.step = Step::DeclareBlockers;
                turn.pending = Some(Pending::Blockers);
            } else {
                turn.step = Step::EndCombat;
            }
        }
        Step::DeclareBlockers => combat::begin_damage(defs, s, true),
        Step::FirstStrikeDamage => combat::begin_damage(defs, s, false),
        Step::CombatDamage => s.turn.as_mut().unwrap().step = Step::EndCombat,
        Step::EndCombat => {
            let turn = s.turn.as_mut().unwrap();
            turn.combat = Combat::default();
            turn.step = Step::PostcombatMain;
            state_based_actions(defs, s)?;
        }
        Step::PostcombatMain => {
            s.turn.as_mut().unwrap().step = Step::End;
            phase_triggers::detect(defs, s, PhaseEvent::EndStep)?;
        }
        Step::End | Step::Cleanup => begin_cleanup(defs, s)?,
    }
    Ok(())
}

fn begin_upkeep(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    s.turn.as_mut().unwrap().step = Step::Upkeep;
    triggers::upkeep(s)?;
    phase_triggers::detect(defs, s, PhaseEvent::Upkeep)
}

pub(super) fn start_upkeep_or_draw(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    if skip_upkeep(defs, s)? {
        next_upkeep_or_draw(defs, s)
    } else {
        begin_upkeep(defs, s)
    }
}

fn skip_upkeep(defs: &Definitions, s: &mut Snapshot) -> Result<bool, Error> {
    let active = s.active;
    let count = s.turn.as_ref().unwrap().schedule.skip_upkeeps[active.index()];
    // All continuous skips have the same result. A one-shot skip differs
    // because it can be spent, so the active player chooses when both apply.
    let continuous = zones::static_replacements(defs, s)
        .find(|(_, _, rule)| *rule == StaticAbility::SkipUpkeeps)
        .map(|(source, id, _)| (id, source.card.as_str()));
    if let Some((id, card)) = continuous {
        if count == 0 {
            return Ok(true);
        }
        let scheduled = ReplacementId {
            source: ObjectId(0), // The schedule groups equivalent one-shot skips.
            ability: 0,
            temporary: true,
        };
        let choice = zones::choose(
            s,
            active,
            ReplacementEvent::Upkeep { upkeep: active },
            vec![
                zones::option(id, card, "Skip the upkeep"),
                zones::option(scheduled, "Scheduled effect", "Spend one upkeep skip"),
            ],
        )?;
        if choice != Some(scheduled) {
            return Ok(true);
        }
    }
    Ok(consume_skip(
        &mut s.turn.as_mut().unwrap().schedule.skip_upkeeps[active.index()],
    ))
}

fn next_upkeep_or_draw(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    while consume_skip(&mut s.turn.as_mut().unwrap().schedule.extra_upkeeps) {
        if !skip_upkeep(defs, s)? {
            return begin_upkeep(defs, s);
        }
    }
    let turn = s.turn.as_mut().unwrap();
    if turn.number == 1 {
        turn.step = Step::PrecombatMain; // CR 103.8a
        radiation::precombat_main(s)?;
    } else {
        turn.step = Step::Draw;
        turn.draws_this_draw_step = [0; 2];
        resolution::draw_cards(defs, s, s.active, 1)?;
        state_based_actions(defs, s)?;
    }
    Ok(())
}
fn excess_hand_cards(s: &Snapshot, player: Player, hand_size: usize) -> usize {
    if s.emblems
        .iter()
        .any(|emblem| emblem.player == player && emblem.ability == EmblemAbility::NoMaximumHandSize)
    {
        0
    } else {
        hand_size.saturating_sub(7)
    }
}

fn begin_cleanup(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    s.turn.as_mut().unwrap().step = Step::Cleanup;
    let hand_size = s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Hand && o.owner == s.active)
        .count();
    if excess_hand_cards(s, s.active, hand_size) > 0 {
        s.turn.as_mut().unwrap().pending = Some(Pending::Discard);
        Ok(())
    } else {
        finish_cleanup(defs, s)
    }
}
fn finish_cleanup(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    continuous::cleanup(s);
    s.exile_play_permissions.clear();
    s.mana_flashback.clear();
    s.targeting_grants.clear();
    s.damage_prevention.clear();
    s.damage_replacements.clear();
    s.regeneration_shields.clear();
    s.uncounterable_players.clear();
    s.next_spell_uncounterable.clear();
    for object in s.state.objects.values_mut() {
        object.temporary_stats = [0; 2];
    }
    s.damage.clear();
    s.deathtouch_damage.clear();
    if state_based_actions(defs, s)? {
        // CR 514.3a: when cleanup causes SBAs, give priority and repeat cleanup.
        s.state.priority = s.active;
        return Ok(());
    }
    if s.progress != Progress::Active {
        return Ok(());
    }
    s.loyalty_used.clear();
    s.exile_triggers_used.clear();
    s.cast_colors_this_turn = Default::default();
    mana_payment::empty(s);
    let turn = s.turn.as_mut().unwrap();
    s.active = turn.schedule.next_player(s.active);
    s.attack_debuffs
        .retain(|effect| effect.controller != s.active);
    s.state.permanent_left_battlefield_this_turn = [false; 2];
    s.state.priority = s.active;
    s.passes = 0;
    turn.number = turn.number.checked_add(1).ok_or(Error::Capacity)?;
    turn.lands_played = 0;
    if let Some(attacked) = &mut turn.attacked_this_turn {
        *attacked = false;
    }
    turn.spells_cast = [0; 2];
    turn.draws_this_turn = [0; 2];
    if let Some(losses) = &mut turn.life_lost_this_turn {
        *losses = [false; 2];
    }
    turn.pending = None;
    turn.ready.clear();
    // Untap is automatic and grants no priority (CR 502.3–4).
    let changed_characteristics = continuous::update_active_turn(s);
    let mut locked_subtypes = BTreeSet::new();
    let mut lock_nonbasics = false;
    let mut locked = BTreeSet::new();
    for (source, _, ability) in continuous::battlefield_static_abilities(defs, &s.state) {
        match ability {
            StaticAbility::SkipUntapForLandSubtype(subtype) => {
                locked_subtypes.insert(subtype);
            }
            StaticAbility::SkipUntapForNonbasicLands => lock_nonbasics = true,
            StaticAbility::SkipOwnUntap => {
                locked.insert(source.id);
            }
            _ => {}
        }
    }
    if lock_nonbasics || !locked_subtypes.is_empty() {
        locked.extend(
            s.state
                .objects
                .values()
                .filter(|o| o.zone == Zone::Battlefield && o.controller == s.active && o.tapped)
                .filter(|o| {
                    (lock_nonbasics && continuous::nonbasic(defs, &s.state, o.id))
                        || lands::matches_current(defs, &s.state, o.id, &locked_subtypes)
                })
                .map(|o| o.id),
        );
    }
    let controlled: Vec<ObjectId> = s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == s.active)
        .map(|o| o.id)
        .collect();
    for id in controlled {
        if !locked.contains(&id) {
            s.state.untap_object(id);
        }
        s.turn.as_mut().unwrap().ready.insert(id);
        s.tap_unready.remove(&id);
    }
    start_upkeep_or_draw(defs, s)?;
    if changed_characteristics {
        state_based_actions(defs, s)?;
    }
    Ok(())
}

fn no_draws(counts: &[u32; 2]) -> bool {
    *counts == [0; 2]
}

fn no_life_loss(losses: &[bool; 2]) -> bool {
    *losses == [false; 2]
}
