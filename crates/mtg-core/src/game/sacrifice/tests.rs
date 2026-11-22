use super::*;
use Player::{One as A, Two as B};

#[test]
fn counter_sweep_uses_current_types_and_the_source_count_at_departure() {
    use crate::CounterKind::{Charge, PlusOnePlusOne};
    let artifact = |generic| Definition::Artifact {
        cost: ManaCost {
            generic,
            ..Default::default()
        },
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities: BTreeSet::new(),
        ability: None,
    };
    let mut defs = Definitions::from([
        (
            "source".into(),
            Definition::VariableArtifact {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::Sunburst].into(),
            },
        ),
        ("ordinary".into(), artifact(2)),
        ("animated land".into(), artifact(2)),
        (
            "indestructible".into(),
            Definition::Creature {
                additional_types: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: [Keyword::Indestructible].into(),
            },
        ),
    ]);
    defs.set_sacrifice_ability(
        "source",
        SacrificeAbility {
            tap: false,
            sacrifice_source: true,
            cost: ManaCost {
                generic: 2,
                ..Default::default()
            },
            subtype: String::new(),
            instructions: vec![
                Instruction::DestroyNonlandsWithManaValueEqualToSourceCounters {
                    counter: Charge,
                    last_known: None,
                },
            ],
        },
    )
    .unwrap();
    defs.set_continuous_effects(
        "animated land",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Source,
            changes: vec![layers::Change::Types {
                add: [CardType::Land].into(),
                remove: BTreeSet::new(),
            }],
        }],
    )
    .unwrap();
    for actor in [A, B] {
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("source", actor, Zone::Graveyard),
                ("ordinary", actor.opponent(), Zone::Battlefield),
                ("animated land", actor, Zone::Battlefield),
                ("indestructible", actor.opponent(), Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        let before_entry = ObjectId(1);
        let source = entries::enter_battlefield(&defs, &mut g.snapshot, before_entry)
            .unwrap()
            .unwrap();
        assert_ne!(source, before_entry);
        assert!(g.snapshot.state.objects[&source].counters.is_empty());
        // A later counter change determines the sweep. Other counter kinds and
        // whether the source is tapped are immaterial to this activation.
        g.snapshot
            .state
            .add_permanent_counters(source, Charge, 2)
            .unwrap();
        g.snapshot
            .state
            .add_permanent_counters(source, PlusOnePlusOne, 1)
            .unwrap();
        g.snapshot.state.objects.get_mut(&source).unwrap().tapped = true;
        let payment = [0, 0, 0, 0, 0, 2];
        g.snapshot.mana[actor.index()] = payment;
        let action = Action::ActivateSacrifice {
            source,
            sacrifice: source,
            payment,
        };
        g.act(actor, &action).unwrap();
        assert!(!g.snapshot.state.objects.contains_key(&source));
        let dead = g
            .snapshot
            .state
            .objects
            .values()
            .find(|object| object.card == "source" && object.zone == Zone::Graveyard)
            .unwrap();
        assert!(dead.counters.is_empty());
        let dead = dead.id;
        let returned = entries::enter_battlefield(&defs, &mut g.snapshot, dead)
            .unwrap()
            .unwrap();
        assert!(g.snapshot.state.objects[&returned].counters.is_empty());
        g.act(actor, &Action::Pass).unwrap();
        g.act(actor.opponent(), &Action::Pass).unwrap();
        assert!(
            g.snapshot
                .state
                .objects
                .values()
                .any(|o| o.card == "ordinary" && o.zone == Zone::Graveyard)
        );
        for survivor in [ObjectId(3), ObjectId(4), returned] {
            assert_eq!(g.snapshot.state.objects[&survivor].zone, Zone::Battlefield);
        }
    }
}

fn defs() -> Definitions {
    let mut defs = Definitions::from([
        ("source".into(), Definition::BasicLand { mana: Mana::Red }),
        ("other".into(), Definition::BasicLand { mana: Mana::Green }),
    ]);
    defs.set_sacrifice_ability(
        "source",
        SacrificeAbility {
            tap: false,
            sacrifice_source: false,
            cost: ManaCost {
                hybrid: [0; 10],
                required: [0, 0, 0, 1, 0, 0],
                ..Default::default()
            },
            subtype: "Goblin".into(),
            instructions: vec![Instruction::GainLife { amount: 2 }],
        },
    )
    .unwrap();
    defs
}
fn game(defs: &Definitions) -> Game<'_> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "source".into(),
                    owner: A,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "other".into(),
                    owner: A,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "other".into(),
                    owner: B,
                    zone: Zone::Battlefield,
                },
            ],
        },
    )
    .unwrap()
}
fn action(sacrifice: u64) -> Action {
    Action::ActivateSacrifice {
        source: ObjectId(1),
        sacrifice: ObjectId(sacrifice),
        payment: [0, 0, 0, 1, 0, 0],
    }
}

#[test]
fn sacrifice_is_a_controlled_permanent_cost_not_a_target_or_tap_cost() {
    let defs = defs();
    let mut g = game(&defs);
    for id in [1, 2, 3] {
        let o = g.snapshot.state.objects.get_mut(&ObjectId(id)).unwrap();
        o.added_subtypes.insert("Goblin".into());
        o.tapped = true;
    }
    g.snapshot.mana[0][3] = 1;
    let p = g.sacrifice_activation_prompt(A, ObjectId(1)).unwrap();
    assert_eq!(p.candidates, vec![ObjectId(1), ObjectId(2)]);
    let before = g.snapshot.clone();
    assert_eq!(g.act(A, &action(3)), Err(Error::IllegalObject));
    assert_eq!(g.snapshot, before);
    // The Goblin subtype is enough, even for this noncreature fixture.
    g.act(A, &action(2)).unwrap();
    assert!(!g.snapshot.state.objects.contains_key(&ObjectId(2)));
    assert_eq!(g.snapshot.mana[0], [0; 6]);
    assert_eq!(g.snapshot.stack.len(), 1);
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
    assert_eq!(g.snapshot.state.life, [22, 20]);
}

#[test]
fn payment_and_allocation_failures_rollback_the_entire_activation() {
    let defs = defs();
    for next in [1, u64::MAX - 1, u64::MAX] {
        let mut g = game(&defs);
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .added_subtypes
            .insert("Goblin".into());
        if next != 1 {
            g.snapshot.state.next_id = next;
            g.snapshot.mana[0][3] = 1;
        }
        let before = g.snapshot.clone();
        assert_eq!(
            g.act(A, &action(1)),
            Err(if next == 1 {
                Error::Payment
            } else {
                Error::Capacity
            })
        );
        assert_eq!(g.snapshot, before);
    }
}

#[test]
fn metadata_round_trips_and_cleans_up_with_definitions() {
    for operation in 0..3 {
        let mut d = defs();
        assert_eq!(
            serde_json::from_slice::<Definitions>(&serde_json::to_vec(&d).unwrap()).unwrap(),
            d
        );
        match operation {
            0 => {
                d.insert("source".into(), Definition::BasicLand { mana: Mana::Red });
            }
            1 => {
                d.remove("source");
            }
            _ => d.retain(|name, _| name != "source"),
        }
        assert!(d.sacrifice_ability("source").is_none());
    }
    let mut d = defs();
    let mut a = d.sacrifice_ability("source").unwrap().clone();
    a.cost.phyrexian[0] = 1;
    let before = d.clone();
    assert!(d.set_sacrifice_ability("source", a.clone()).is_err());
    assert_eq!(d, before);
    assert!(d.set_sacrifice_ability("missing", a).is_err());
}
