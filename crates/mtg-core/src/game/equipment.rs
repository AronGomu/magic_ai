//! Equipment attachments and sorcery-speed equip abilities.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub cost: ManaCost,
    pub available: [u16; 6],
    pub targets: Vec<ObjectId>,
}
pub(super) fn can_attach(
    defs: &Definitions,
    state: &State,
    source: ObjectId,
    target: ObjectId,
) -> bool {
    source != target
        && state.objects.get(&source).is_some_and(|o| {
            o.zone == Zone::Battlefield
                && continuous::current(defs, state, source)
                    .map(|v| {
                        v.types.contains(&CardType::Artifact)
                            && !v.types.contains(&CardType::Creature)
                            && v.subtypes.contains("Equipment")
                    })
                    .unwrap_or_else(|| matches!(defs[&o.card], Definition::Equipment { .. }))
        })
        && creature_stats(defs, state, target).is_some()
}
pub(super) fn attach(defs: &Definitions, s: &mut Snapshot, source: ObjectId, target: ObjectId) {
    if can_attach(defs, &s.state, source, target) {
        continuous::attachment_timestamp(s, source);
        s.state.objects.get_mut(&source).unwrap().attached_to = Some(target);
    }
}
pub(super) fn prune(defs: &Definitions, s: &mut Snapshot) -> bool {
    let invalid: Vec<_> = s
        .state
        .objects
        .values()
        .filter_map(|o| {
            o.attached_to
                .filter(|target| !can_attach(defs, &s.state, o.id, *target))
                .map(|_| o.id)
        })
        .collect();
    for id in &invalid {
        s.state.objects.get_mut(id).unwrap().attached_to = None;
    }
    !invalid.is_empty()
}
impl Game<'_> {
    pub fn equip_prompt(&self, actor: Player, source: ObjectId) -> Result<EquipPrompt, Error> {
        self.require_priority(actor)?;
        let cost = equip_cost(self.definitions, &self.snapshot, actor, source)?;
        let available = self.snapshot.mana[actor.index()];
        if !can_pay(cost, &available) {
            return Err(Error::Payment);
        }
        Ok(EquipPrompt {
            actor,
            source,
            cost: cost.clone(),
            available,
            targets: self
                .snapshot
                .state
                .objects
                .values()
                .filter(|o| {
                    o.controller == actor
                        && targeting::permits(
                            self.definitions,
                            &self.snapshot,
                            &targeting::Source::object(
                                self.definitions,
                                &self.snapshot,
                                actor,
                                source,
                            ),
                            Target::Object(o.id),
                        )
                        && can_attach(self.definitions, &self.snapshot.state, source, o.id)
                })
                .map(|o| o.id)
                .collect(),
        })
    }
}
fn equip_cost<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a ManaCost, Error> {
    if !turns::sorcery_timing(s, actor) {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if object.zone != Zone::Battlefield || object.controller != actor {
        return Err(Error::IllegalObject);
    }
    match &defs[&object.card] {
        Definition::Equipment { equip_cost, .. } => {
            named::require_nonmana_activation(defs, s, source)?;
            Ok(equip_cost)
        }
        _ => Err(Error::IllegalObject),
    }
}
pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let cost = equip_cost(defs, s, actor, source)?;
    if !can_attach(defs, &s.state, source, target)
        || s.state.objects[&target].controller != actor
        || !targeting::permits(
            defs,
            s,
            &targeting::Source::object(defs, s, actor, source),
            Target::Object(target),
        )
    {
        return Err(Error::Target);
    }
    validate_payment(cost, payment, &s.mana[actor.index()])?;
    for (pool, spent) in s.mana[actor.index()].iter_mut().zip(payment) {
        *pool -= spent;
    }
    let identity = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.stack.push(Spell {
        object: identity,
        controller: actor,
        kind: SpellKind::TargetedAbility {
            source,
            source_card: s.state.objects[&source].card.clone(),
            target: Target::Object(target),
            effect: Effect::Equip,
        },
    });
    s.passes = 0;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn defs() -> Definitions {
        Definitions::from([
            (
                "equipment".into(),
                Definition::Equipment {
                    cost: ManaCost::default(),
                    equip_cost: ManaCost::default(),
                    power: 1,
                    toughness: 1,
                    keywords: [Keyword::Haste, Keyword::Trample].into(),
                    cast_triggers: vec![CastTrigger {
                        filter: CastFilter::SecondSpell,
                        ability: TriggeredAbility {
                            instructions: vec![Instruction::CreateToken {
                                token: "token".into(),
                                may_attach_source: true,
                            }],
                        },
                    }],
                },
            ),
            (
                "token".into(),
                Definition::TokenCreature {
                    additional_types: Default::default(),
                    stats: Stats::Fixed {
                        power: 1,
                        toughness: 1,
                    },
                    colors: [Color::White].into(),
                    subtypes: ["Monk".into()].into(),
                    keywords: BTreeSet::new(),
                    abilities: CreatureAbilities {
                        draw_watchers: vec![],
                        entry_watchers: vec![],
                        static_abilities: Default::default(),
                        enter_triggers: vec![],
                        cast_triggers: vec![CastTrigger {
                            filter: CastFilter::NoncreatureSpell,
                            ability: TriggeredAbility {
                                instructions: vec![Instruction::BoostSourceUntilEndOfTurn {
                                    power: 1,
                                    toughness: 1,
                                }],
                            },
                        }],
                        conditional: None,
                    },
                },
            ),
            (
                "spell".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            ),
        ])
    }
    fn setup(token: bool) -> Setup {
        Setup {
            active: A,
            life: [20, 20],
            objects: [
                (if token { "token" } else { "equipment" }, Zone::Battlefield),
                ("spell", Zone::Hand),
                ("spell", Zone::Hand),
            ]
            .into_iter()
            .map(|(card, zone)| SetupObject {
                card: card.into(),
                owner: A,
                zone,
            })
            .collect(),
        }
    }
    fn cast(g: &mut Game<'_>, id: u64) {
        g.act(
            A,
            &Action::CastSpell {
                spell: ObjectId(id),
                payment: [0; 6],
            },
        )
        .unwrap();
    }
    fn pair(g: &mut Game<'_>) {
        for _ in 0..2 {
            g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
        }
    }
    #[test]
    fn removed_equipment_still_creates_token_but_cannot_attach_and_allocation_failure_rolls_back() {
        let defs = defs();
        for allocation_failure in [false, true] {
            let mut g = Game::with_turns(&defs, &setup(false)).unwrap();
            cast(&mut g, 2);
            pair(&mut g);
            cast(&mut g, 3);
            // Fixture-only source movement, after the triggered ability exists.
            g.snapshot
                .state
                .move_object(ObjectId(1), Zone::Hand)
                .unwrap();
            g.act(A, &Action::Pass).unwrap();
            if allocation_failure {
                g.snapshot.state.next_id = u64::MAX;
            }
            let before = g.snapshot().clone();
            let result = g.act(B, &Action::Pass);
            if allocation_failure {
                assert_eq!(result, Err(Error::Capacity));
                assert_eq!(g.snapshot(), &before);
            } else {
                result.unwrap();
                assert!(g.resolution_prompt(A).unwrap().is_none());
                assert_eq!(g.observe(A).creatures.len(), 1);
                assert_eq!(g.observe(A).creatures[0].power, 1);
            }
        }
    }
    #[test]
    fn count_and_prowess_overflow_are_atomic() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup(false)).unwrap();
        g.snapshot.turn.as_mut().unwrap().spells_cast[0] = u32::MAX;
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                A,
                &Action::CastSpell {
                    spell: ObjectId(2),
                    payment: [0; 6]
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(g.snapshot(), &before);
        let mut g = Game::with_turns(&defs, &setup(true)).unwrap();
        cast(&mut g, 2);
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .temporary_stats = [i16::MAX, 0];
        g.act(A, &Action::Pass).unwrap();
        let before = g.snapshot().clone();
        assert_eq!(g.act(B, &Action::Pass), Err(Error::Capacity));
        assert_eq!(g.snapshot(), &before);
    }
    #[test]
    fn token_in_graveyard_is_not_a_card_and_cannot_change_zones_again() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup(true)).unwrap();
        let gone = g
            .snapshot
            .state
            .move_object(ObjectId(1), Zone::Graveyard)
            .unwrap();
        assert!(characteristics::graveyard_types(&defs, &g.snapshot.state, Some(A)).is_empty());
        let before = g.snapshot().clone();
        assert_eq!(
            g.snapshot.state.move_object(gone, Zone::Hand),
            Err(crate::RuleError::TokenCannotMove)
        );
        assert_eq!(g.snapshot(), &before);
        state_based_actions(&defs, &mut g.snapshot).unwrap();
        assert!(!g.snapshot.state.objects.contains_key(&gone));
    }
    #[test]
    fn equip_revalidates_controller_and_original_source_identity() {
        let defs = defs();
        for lose_source in [false, true] {
            let mut input = setup(false);
            input.objects.push(SetupObject {
                card: "token".into(),
                owner: A,
                zone: Zone::Battlefield,
            });
            let mut g = Game::with_turns(&defs, &input).unwrap();
            g.act(
                A,
                &Action::Equip {
                    source: ObjectId(1),
                    target: ObjectId(4),
                    payment: [0; 6],
                },
            )
            .unwrap();
            if lose_source {
                let hand = g
                    .snapshot
                    .state
                    .move_object(ObjectId(1), Zone::Hand)
                    .unwrap();
                g.snapshot
                    .state
                    .move_object(hand, Zone::Battlefield)
                    .unwrap();
            } else {
                g.snapshot
                    .state
                    .objects
                    .get_mut(&ObjectId(4))
                    .unwrap()
                    .controller = B;
            }
            pair(&mut g);
            assert_eq!(g.observe(A).creatures[0].power, 1);
            assert!(
                g.observe(A)
                    .state
                    .public_objects
                    .iter()
                    .all(|o| o.attached_to.is_none())
            );
        }
    }
    #[test]
    fn cleanup_expires_boost_and_removes_damage_simultaneously() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup(true)).unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .temporary_stats = [1, 1];
        g.snapshot.damage.insert(ObjectId(1), 1);
        g.snapshot.turn.as_mut().unwrap().step = Step::Cleanup;
        g.snapshot.passes = 1;
        g.snapshot.state.priority = B;
        g.act(B, &Action::Pass).unwrap();
        assert_eq!(g.observe(A).creatures[0].power, 1);
        assert_eq!(g.observe(A).creatures[0].damage, 0);
        assert_eq!(g.observe(A).turn.unwrap().number, 2);
    }
    #[test]
    fn counters_survive_cleanup_while_temporary_stats_and_damage_expire() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup(true)).unwrap();
        let id = ObjectId(1);
        g.snapshot
            .state
            .add_permanent_counters(id, crate::CounterKind::PlusOnePlusOne, 2)
            .unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&id)
            .unwrap()
            .temporary_stats = [1, 1];
        g.snapshot.damage.insert(id, 3);
        g.snapshot.turn.as_mut().unwrap().step = Step::Cleanup;
        g.snapshot.passes = 1;
        g.snapshot.state.priority = B;
        g.act(B, &Action::Pass).unwrap();
        for actor in [A, B] {
            let view = g.observe(actor);
            assert_eq!(
                view.creatures[0],
                CreatureState {
                    object: id,
                    power: 3,
                    toughness: 3,
                    damage: 0
                }
            );
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == id)
                    .unwrap()
                    .counters[&crate::CounterKind::PlusOnePlusOne],
                2
            );
            assert_eq!(view.turn.unwrap().number, 2);
        }
    }
}
