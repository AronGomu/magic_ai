//! Authored Siege mechanics, not a substitute for pinned original card companions.
use super::*;
use Player::{One as A, Two as B};
fn defs() -> Definitions {
    Definitions::from([
        (
            "siege".into(),
            Definition::Siege {
                cost: ManaCost::default(),
                defense: 3,
                back_face: "back".into(),
                enter_triggers: vec![],
            },
        ),
        (
            "back".into(),
            Definition::Creature {
                cost: ManaCost {
                    generic: 9,
                    ..Default::default()
                },
                additional_types: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
                stats: Stats::Fixed {
                    power: 4,
                    toughness: 4,
                },
                keywords: BTreeSet::new(),
            },
        ),
        (
            "bolt".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "stifle".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CounterAbility,
            },
        ),
        (
            "bounce".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
            },
        ),
        (
            "tax".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: BTreeSet::from([StaticAbility::NamedCardRules {
                    spell_tax: 1,
                    disable_nonmana: false,
                }]),
            },
        ),
        ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
    ])
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("bolt", A, Zone::Hand),
            ("siege", A, Zone::Battlefield),
            ("stifle", B, Zone::Hand),
            ("bounce", B, Zone::Hand),
            ("Mountain", A, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}
fn resolve(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn defeat(g: &mut Game<'_>) {
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(2)),
            payment: [0; 6],
        },
    )
    .unwrap();
    resolve(g);
}
#[test]
fn zero_defense_siege_survives_trigger_then_optional_cast_is_momentary() {
    for cast in [false, true] {
        let d = defs();
        let mut g = Game::with_turns(&d, &setup()).unwrap();
        assert_eq!(g.observe(A).battles[0].protector, B);
        defeat(&mut g);
        assert_eq!(g.observe(A).battles[0].defense, 0);
        assert!(g.snapshot.state.objects.contains_key(&ObjectId(2)));
        assert!(g.snapshot.stack[0].kind.is_triggered_ability());
        resolve(&mut g);
        let p = g.siege_cast_prompt(A).unwrap().unwrap();
        assert_eq!(p.front_face, "siege");
        assert_eq!(p.back_face, "back");
        assert!(p.cost.is_zero());
        assert_eq!(g.snapshot.state.objects[&p.card].zone, Zone::Exile);
        assert!(g.siege_cast_prompt(B).is_err());
        let before = g.snapshot.clone();
        assert_eq!(g.act(A, &Action::Pass), Err(Error::PendingDecision));
        assert_eq!(before, g.snapshot);
        g.act(
            A,
            &Action::ResolveSiege {
                cast,
                payment: [0; 6],
            },
        )
        .unwrap();
        assert!(g.siege_cast_prompt(A).unwrap().is_none());
        if cast {
            assert_eq!(g.snapshot.stack.len(), 1);
            let id = g.snapshot.stack[0].object;
            assert_eq!(g.snapshot.state.objects[&id].card, "back");
            assert_eq!(g.snapshot.transformed_fronts[&id], "siege");
            resolve(&mut g);
            let back = g
                .snapshot
                .state
                .objects
                .values()
                .find(|o| o.card == "back")
                .unwrap();
            assert_eq!(back.zone, Zone::Battlefield);
            let id = back.id;
            let hand = zones::move_object(&d, &mut g.snapshot, id, Zone::Hand).unwrap();
            assert_eq!(g.snapshot.state.objects[&hand].card, "siege");
            assert!(g.snapshot.transformed_fronts.is_empty());
        } else {
            assert_eq!(g.snapshot.state.objects[&p.card].card, "siege");
            assert!(g.spell_cast_prompt(A, p.card).is_err());
            assert!(g.snapshot.exile_play_permissions.is_empty());
        }
        assert_eq!(g.observe(A).battles, g.observe(B).battles);
    }
}
#[test]
fn stifle_removes_defeat_trigger_then_fallback_sba_uses_owner_graveyard() {
    let d = defs();
    let mut g = Game::with_turns(&d, &setup()).unwrap();
    defeat(&mut g);
    let ability = g.snapshot.stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: ObjectId(3),
            target: Target::Object(ability),
            payment: [0; 6],
        },
    )
    .unwrap();
    resolve(&mut g);
    assert!(g.snapshot.stack.is_empty());
    assert!(g.observe(A).battles.is_empty());
    let o = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "siege")
        .unwrap();
    assert_eq!(o.zone, Zone::Graveyard);
    assert_eq!(o.owner, A);
    assert!(o.counters.is_empty());
}
#[test]
fn removing_zero_again_does_not_trigger_and_zone_change_is_not_removal() {
    let d = defs();
    let mut g = Game::with_turns(&d, &setup()).unwrap();
    remove_defense(&d, &mut g.snapshot, ObjectId(2), u32::MAX).unwrap();
    assert_eq!(g.snapshot.waiting_triggers.len(), 1);
    remove_defense(&d, &mut g.snapshot, ObjectId(2), 1).unwrap();
    assert_eq!(g.snapshot.waiting_triggers.len(), 1);
    state_based_actions(&d, &mut g.snapshot).unwrap();
    assert!(g.snapshot.state.objects.contains_key(&ObjectId(2)));
    let fresh = zones::move_object(&d, &mut g.snapshot, ObjectId(2), Zone::Hand).unwrap();
    assert_eq!(g.snapshot.waiting_triggers.len(), 1);
    let new = entries::enter_battlefield(&d, &mut g.snapshot, fresh).unwrap();
    assert_eq!(
        g.snapshot.state.objects[&new].counters[&CounterKind::Defense],
        3
    );
    triggers::prepare(&d, &mut g.snapshot).unwrap();
    resolve(&mut g);
    assert!(g.siege_cast_prompt(A).unwrap().is_none());
    assert_eq!(g.snapshot.state.objects[&new].zone, Zone::Battlefield);
}
#[test]
fn zero_defense_without_a_removal_trigger_goes_directly_to_graveyard() {
    let mut d = defs();
    let Definition::Siege { defense, .. } = d.get_mut("siege").unwrap() else {
        panic!()
    };
    *defense = 0;
    let g = Game::with_turns(&d, &setup()).unwrap();
    assert!(g.snapshot.stack.is_empty());
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .any(|o| o.card == "siege" && o.zone == Zone::Graveyard)
    );
}
#[test]
fn protector_repairs_after_control_change_and_reentry_resets() {
    let d = defs();
    let mut g = Game::with_turns(&d, &setup()).unwrap();
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(2))
        .unwrap()
        .controller = B;
    state_based_actions(&d, &mut g.snapshot).unwrap();
    assert_eq!(g.observe(A).battles[0].protector, A);
    let hand = zones::move_object(&d, &mut g.snapshot, ObjectId(2), Zone::Hand).unwrap();
    let fresh = entries::enter_battlefield(&d, &mut g.snapshot, hand).unwrap();
    assert_eq!(g.snapshot.battle_protectors[&fresh], B);
    assert!(!g.snapshot.battle_protectors.contains_key(&ObjectId(2)));
}
#[test]
fn transformed_permission_retains_additional_tax_and_failed_choice_is_atomic() {
    let d = defs();
    let mut g = Game::with_turns(&d, &setup()).unwrap();
    defeat(&mut g);
    resolve(&mut g);
    let tax = g
        .snapshot
        .state
        .insert("tax".into(), B, Zone::Battlefield)
        .unwrap();
    g.snapshot.state.objects.get_mut(&tax).unwrap().chosen_name = Some("back".into());
    let p = g.siege_cast_prompt(A).unwrap().unwrap();
    assert_eq!(p.cost.generic, 1);
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::ResolveSiege {
                cast: true,
                payment: [0; 6]
            }
        ),
        Err(Error::Payment)
    );
    assert_eq!(before, g.snapshot);
    // Mana abilities during the offered payment remain inside resolution.
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: ObjectId(5),
                mana: Mana::Red,
            },
        },
    )
    .unwrap();
    g.act(
        A,
        &Action::ResolveSiege {
            cast: true,
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.stack.len(), 1);
}
#[test]
fn unknown_or_spell_back_faces_fail_closed_before_play() {
    let mut d = defs();
    let Definition::Siege { back_face, .. } = d.get_mut("siege").unwrap() else {
        panic!()
    };
    *back_face = "bolt".into();
    assert!(matches!(
        Game::new(&d, &setup()),
        Err(Error::Unsupported(_))
    ));
}
