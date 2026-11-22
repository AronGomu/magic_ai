//! Legend-rule choices happen before priority, as part of a simultaneous SBA round.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegendPrompt {
    pub actor: Player,
    pub name: String,
    pub candidates: Vec<ObjectId>,
    pub previous_keeps: Vec<ObjectId>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Pending {
    groups: Vec<LegendPrompt>,
    kept: Vec<ObjectId>,
}
impl Pending {
    pub(super) fn prompt(&self) -> &LegendPrompt {
        &self.groups[self.kept.len()]
    }
}
impl Game<'_> {
    pub fn legend_prompt(&self, actor: Player) -> Result<Option<LegendPrompt>, Error> {
        if self.snapshot.replacement.is_some() || self.snapshot.devour.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        let Some(pending) = &self.snapshot.legends else {
            return Ok(None);
        };
        let prompt = pending.prompt();
        if actor != prompt.actor {
            return Err(Error::Priority);
        }
        Ok(Some(prompt.clone()))
    }
}
fn groups(defs: &Definitions, s: &Snapshot) -> Vec<LegendPrompt> {
    let mut result = vec![];
    for actor in [s.active, s.active.opponent()] {
        let mut names: BTreeMap<String, Vec<ObjectId>> = BTreeMap::new();
        for object in s.state.objects.values().filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == actor
                && continuous::current(defs, &s.state, o.id)
                    .map(|v| v.supertypes.contains("Legendary"))
                    .unwrap_or_else(|| defs.is_legendary(&o.card))
        }) {
            names
                .entry(
                    continuous::current(defs, &s.state, object.id)
                        .map(|v| v.name)
                        .unwrap_or_else(|| object.card.clone()),
                )
                .or_default()
                .push(object.id);
        }
        result.extend(names.into_iter().filter(|(_, ids)| ids.len() > 1).map(
            |(name, candidates)| LegendPrompt {
                actor,
                name,
                candidates,
                previous_keeps: vec![],
            },
        ));
    }
    result
}
pub(super) fn choose(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    keep: ObjectId,
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let pending = s.legends.as_mut().ok_or(Error::Choice)?;
    if pending.prompt().actor != actor {
        return Err(Error::Priority);
    }
    if !pending.prompt().candidates.contains(&keep) {
        return Err(Error::Choice);
    }
    pending.kept.push(keep);
    if let Some(next) = pending.groups.get_mut(pending.kept.len()) {
        next.previous_keeps = pending.kept.clone();
    }
    if pending.kept.len() == pending.groups.len() {
        let completed = s.legends.take().unwrap();
        state_based_actions(defs, s, Some(completed.kept))?;
    }
    Ok(())
}

pub(super) fn state_based_actions(
    defs: &Definitions,
    s: &mut Snapshot,
    mut kept: Option<Vec<ObjectId>>,
) -> Result<bool, Error> {
    if s.legends.is_some() {
        return Ok(true);
    }
    let mut changed = siege::repair_protectors(defs, s);
    loop {
        continuous::refresh(defs, s)?;
        let groups = groups(defs, s);
        if !groups.is_empty() && kept.is_none() {
            s.legends = Some(Pending {
                groups,
                kept: vec![],
            });
            return Ok(true);
        }
        // No mutation occurs between any player's choices. In particular, a
        // creature selected to survive the legend rule can still die to lethal
        // damage or zero toughness in this same state-based-action event.
        let keep = kept.take().unwrap_or_default();
        let mut dying: BTreeSet<ObjectId> = groups
            .iter()
            .flat_map(|g| g.candidates.iter())
            .filter(|id| !keep.contains(id))
            .copied()
            .collect();
        let expired: Vec<_> = s
            .state
            .objects
            .values()
            .filter(|o| {
                (o.token && o.zone != Zone::Battlefield)
                    || (o.spell_copy && o.zone != Zone::Stack)
                    || (o.card_copy
                        && !matches!(o.zone, Zone::Stack | Zone::Battlefield)
                        && s.resolving.is_none())
            })
            .map(|o| o.id)
            .collect();
        for id in expired {
            let object = s.state.objects.remove(&id).unwrap();
            if object.zone == Zone::Library
                && let Some(turn) = &mut s.turn
            {
                turn.libraries[object.owner.index()].retain(|card| *card != id);
            }
            changed = true;
        }
        let detach = attachments::state_based_changes(defs, s, &mut dying);
        let mut lethal = BTreeSet::new();
        let mut cancel_counters = vec![];
        for object in s
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Battlefield)
        {
            let id = object.id;
            let pairs = object
                .counter_count(crate::CounterKind::PlusOnePlusOne)
                .min(object.counter_count(crate::CounterKind::MinusOneMinusOne));
            if pairs != 0 {
                cancel_counters.push((id, pairs));
            }
            if damageable::zero_counter_sba(defs, s, id) {
                dying.insert(id);
            }
            if let Some((_, toughness)) = creature_stats(defs, &s.state, id) {
                if toughness <= 0 {
                    dying.insert(id);
                } else if !combat::has_keyword(defs, &s.state, id, Keyword::Indestructible)
                    && (s.damage.get(&id).copied().unwrap_or(0) >= toughness as u32
                        || s.deathtouch_damage.contains(&id))
                {
                    lethal.insert(id);
                }
            }
        }
        // An independent move (zero toughness, zero counters or legend rule)
        // still happens even when that permanent also has lethal damage.
        lethal.retain(|id| !dying.contains(id));
        dying.extend(&lethal);
        if dying.is_empty() && detach.is_empty() && cancel_counters.is_empty() {
            break;
        }
        // Sample lethal damage and attachment legality on the same battlefield.
        let dying: Vec<_> = dying.into_iter().collect();
        zones::apply_state_based_moves(defs, s, &dying, &lethal, &detach, &cancel_counters)?;
        changed = true;
    }
    s.deathtouch_damage.clear();
    combat::prune(defs, s);
    changed |= siege::repair_protectors(defs, s);
    match [
        s.state.life[0] <= 0 || s.failed_draw[0],
        s.state.life[1] <= 0 || s.failed_draw[1],
    ] {
        [true, true] => s.progress = Progress::Draw,
        [true, false] => s.progress = Progress::Winner(Player::Two),
        [false, true] => s.progress = Progress::Winner(Player::One),
        _ => {}
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn definitions() -> Definitions {
        let mut d = Definitions::from([
            (
                "legend".into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    cost: ManaCost::default(),
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 2,
                    },
                    keywords: [Keyword::Indestructible].into(),
                    abilities: Default::default(),
                },
            ),
            (
                "other name".into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    cost: ManaCost::default(),
                    stats: Stats::Fixed {
                        power: 2,
                        toughness: 2,
                    },
                    keywords: Default::default(),
                    abilities: Default::default(),
                },
            ),
        ]);
        d.mark_legendary("legend").unwrap();
        d.mark_legendary("other name").unwrap();
        d
    }
    fn setup() -> Setup {
        Setup {
            active: B,
            life: [20, 20],
            objects: vec![],
        }
    }
    #[test]
    fn simultaneous_groups_are_apnap_public_and_committed_together() {
        let d = definitions();
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        for actor in [A, A, B, B] {
            g.snapshot
                .state
                .insert("legend".into(), actor, Zone::Battlefield)
                .unwrap();
        }
        state_based_actions(&d, &mut g.snapshot, None).unwrap();
        assert_eq!(g.decision_actor(), Some(B));
        let prompt = g.legend_prompt(B).unwrap().unwrap();
        assert_eq!(prompt.candidates, vec![ObjectId(3), ObjectId(4)]);
        assert!(prompt.previous_keeps.is_empty());
        g.act(
            B,
            &Action::KeepLegend {
                object: ObjectId(4),
            },
        )
        .unwrap();
        assert_eq!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield)
                .count(),
            4
        );
        let prompt = g.legend_prompt(A).unwrap().unwrap();
        assert_eq!(prompt.previous_keeps, vec![ObjectId(4)]);
        g.act(
            A,
            &Action::KeepLegend {
                object: ObjectId(1),
            },
        )
        .unwrap();
        let v = g.observe(A);
        let ids: Vec<_> = v
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield)
            .map(|o| o.id)
            .collect();
        assert_eq!(ids, vec![ObjectId(1), ObjectId(4)]);
        assert_eq!(
            v.state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard)
                .count(),
            2
        );
    }
    #[test]
    fn selected_survivor_can_die_in_same_round_and_other_legend_also_dies() {
        let mut d = definitions();
        let Definition::Creature { keywords, .. } = d.get_mut("legend").unwrap() else {
            panic!()
        };
        keywords.clear();
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        for _ in 0..2 {
            g.snapshot
                .state
                .insert("legend".into(), A, Zone::Battlefield)
                .unwrap();
        }
        g.snapshot.damage.insert(ObjectId(1), 2);
        state_based_actions(&d, &mut g.snapshot, None).unwrap();
        // Even the lethal creature is present when the controller chooses.
        assert_eq!(
            g.legend_prompt(A).unwrap().unwrap().candidates,
            vec![ObjectId(1), ObjectId(2)]
        );
        g.act(
            A,
            &Action::KeepLegend {
                object: ObjectId(1),
            },
        )
        .unwrap();
        assert!(g.observe(A).creatures.is_empty());
        assert_eq!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard)
                .count(),
            2
        );
    }
    #[test]
    fn controller_groups_and_owner_graveyards_are_separate() {
        let d = definitions();
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        for actor in [A, B] {
            g.snapshot
                .state
                .insert("legend".into(), actor, Zone::Battlefield)
                .unwrap();
        }
        g.snapshot
            .state
            .insert("other name".into(), A, Zone::Battlefield)
            .unwrap();
        state_based_actions(&d, &mut g.snapshot, None).unwrap();
        assert!(g.legend_prompt(A).unwrap().is_none());
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(2))
            .unwrap()
            .controller = A;
        state_based_actions(&d, &mut g.snapshot, None).unwrap();
        g.act(
            A,
            &Action::KeepLegend {
                object: ObjectId(1),
            },
        )
        .unwrap();
        let dead = g
            .observe(A)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.zone == Zone::Graveyard)
            .unwrap();
        assert_eq!((dead.owner, dead.controller), (B, B));
        assert_ne!(dead.id, ObjectId(2));
        assert_eq!(g.observe(A).creatures.len(), 2);
    }
    #[test]
    fn legend_token_ceases_after_graveyard_move_and_not_during_choice() {
        let d = definitions();
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        for _ in 0..2 {
            g.snapshot
                .state
                .insert("legend".into(), A, Zone::Battlefield)
                .unwrap();
        }
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(2))
            .unwrap()
            .token = true;
        state_based_actions(&d, &mut g.snapshot, None).unwrap();
        assert_eq!(g.observe(A).creatures.len(), 2);
        g.act(
            A,
            &Action::KeepLegend {
                object: ObjectId(1),
            },
        )
        .unwrap();
        assert_eq!(g.observe(A).state.public_objects.len(), 1);
    }
    #[test]
    fn legend_choices_precede_waiting_entry_triggers() {
        let d = definitions();
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        for _ in 0..2 {
            g.snapshot
                .state
                .insert("legend".into(), A, Zone::Battlefield)
                .unwrap();
        }
        // A pending entry trigger must not reach the stack before SBAs finish.
        triggers::queue(&mut g.snapshot, ObjectId(2), "legend".into(), A, vec![]).unwrap();
        triggers::prepare(&d, &mut g.snapshot).unwrap();
        assert!(g.observe(A).stack.is_empty());
        assert!(g.trigger_prompt(A).unwrap().is_none());
        g.act(
            A,
            &Action::KeepLegend {
                object: ObjectId(1),
            },
        )
        .unwrap();
        assert_eq!(g.observe(A).stack.len(), 1);
    }
    #[test]
    fn legend_rule_does_not_interrupt_a_resolving_instruction_sequence() {
        let mut d = definitions();
        d.insert(
            "legend token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                colors: Default::default(),
                subtypes: Default::default(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        d.mark_legendary("legend token").unwrap();
        d.insert(
            "make two".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::CreateToken {
                        token: "legend token".into(),
                        may_attach_source: false,
                    },
                    Instruction::CreateToken {
                        token: "legend token".into(),
                        may_attach_source: false,
                    },
                    Instruction::MayShuffle,
                ],
            },
        );
        let mut setup = setup();
        setup.active = A;
        setup.objects.push(SetupObject {
            card: "make two".into(),
            owner: A,
            zone: Zone::Hand,
        });
        let mut g = Game::with_turns(&d, &setup).unwrap();
        g.act(
            A,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::Pass).unwrap();
        assert_eq!(g.observe(A).creatures.len(), 2);
        assert!(g.legend_prompt(A).unwrap().is_none());
        assert!(g.resolution_prompt(A).unwrap().is_some());
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::Shuffle { shuffle: false },
            },
        )
        .unwrap();
        assert!(g.resolution_prompt(A).unwrap().is_none());
        let p = g.legend_prompt(A).unwrap().unwrap();
        assert_eq!(p.candidates.len(), 2);
        g.act(
            A,
            &Action::KeepLegend {
                object: p.candidates[1],
            },
        )
        .unwrap();
        assert_eq!(g.observe(A).creatures.len(), 1);
    }
}
