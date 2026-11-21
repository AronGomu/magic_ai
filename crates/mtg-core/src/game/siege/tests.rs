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
            assert_eq!(g.snapshot.state.transformed_fronts[&id], "siege");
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
            assert!(g.snapshot.state.transformed_fronts.is_empty());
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
    let new = entries::enter_battlefield(&d, &mut g.snapshot, fresh)
        .unwrap()
        .unwrap();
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
    let fresh = entries::enter_battlefield(&d, &mut g.snapshot, hand)
        .unwrap()
        .unwrap();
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
fn taxed_siege_cast_can_fund_through_a_sacrifice_replacement() {
    let mut defs = defs();
    let mut changed = defs["tax"].clone();
    let Definition::Artifact {
        static_abilities, ..
    } = &mut changed
    else {
        unreachable!()
    };
    static_abilities.insert(StaticAbility::ModifySpellCost {
        player: SpellCostPlayer::Opponent,
        change: GenericCostChange::IncreaseRequired {
            mana: Mana::Red,
            amount: 1,
        },
    });
    defs.insert("tax".into(), changed);
    defs.insert(
        "Mountain".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Red],
                amount: 4,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 0,
            },
        },
    );
    let mut game = Game::with_turns(&defs, &setup()).unwrap();
    defeat(&mut game);
    resolve(&mut game);
    // Install the tax and the competing replacements after the initial damage
    // spell has resolved, so this fixture isolates the momentary cast window.
    let snapshot = game.snapshot;
    defs.set_graveyard_replacements(
        "tax",
        vec![GraveyardReplacement {
            counter: None,
            player: ReplacementPlayer::Any,
            include_tokens: false,
        }],
    )
    .unwrap();
    let mut game = Game {
        definitions: &defs,
        snapshot,
    };
    for name in [Some("back"), None] {
        let tax = game
            .snapshot
            .state
            .insert("tax".into(), B, Zone::Battlefield)
            .unwrap();
        game.snapshot
            .state
            .objects
            .get_mut(&tax)
            .unwrap()
            .chosen_name = name.map(str::to_owned);
    }
    let announcement = Action::ResolveSiege {
        cast: true,
        payment: [0, 0, 0, 3, 0, 0],
    };
    let abilities = vec![ManaUse {
        source: ObjectId(5),
        mana: Mana::Red,
    }];
    let projected = game
        .mana_payment_prompt(A, &announcement, &abilities)
        .unwrap();
    assert_eq!(projected.cost.generic, 1);
    assert_eq!(projected.cost.required, [0, 0, 0, 2, 0, 0]);
    assert_eq!(
        game.siege_cast_prompt(A).unwrap().unwrap().cost,
        projected.cost
    );
    let before = [game.observe(A), game.observe(B)];
    game.act(
        A,
        &Action::PayWithManaAbilities {
            action: Box::new(announcement),
            abilities,
        },
    )
    .unwrap();
    let sacrifice = game.replacement_prompt(A).unwrap().unwrap();
    assert_eq!(sacrifice.cost, Some(ZoneCost::Sacrifice));
    assert_eq!(game.siege_cast_prompt(A), Ok(None));
    assert_eq!([game.observe(A), game.observe(B)], before);
    game.act(
        A,
        &Action::ChooseReplacement {
            effect: sacrifice.effects[0].id,
        },
    )
    .unwrap();
    let view = game.observe(A);
    assert_eq!(view.mana[0], [0, 0, 0, 1, 0, 0]);
    assert_eq!(view.stack.len(), 1);
    assert_eq!(view.transformed_fronts[&view.stack[0].object], "siege");
    assert!(view.resolving.is_none());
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

#[test]
fn front_and_back_characteristics_follow_fresh_stack_and_zone_identities() {
    let mut d = defs();
    let Definition::Siege { cost, .. } = d.get_mut("siege").unwrap() else {
        unreachable!()
    };
    cost.required[3] = 1;
    cost.generic = 4;
    d.set_color_indicator("back", [Color::Blue].into()).unwrap();
    let mut game = Game::with_turns(&d, &setup()).unwrap();
    let front = game.object_faces(ObjectId(2)).unwrap();
    assert_eq!(
        (front.original, front.underlying, front.effective),
        ("siege", "siege", "siege")
    );
    assert_eq!(front.mana_value(&d), 5);
    assert_eq!(front.colors(&d), [Color::Red].into());

    defeat(&mut game);
    resolve(&mut game);
    let exiled = game.siege_cast_prompt(A).unwrap().unwrap().card;
    let front = game.object_faces(exiled).unwrap();
    assert_eq!(front.definition(&d).card_types(), [CardType::Battle].into());
    assert_eq!(front.mana_cost(&d).unwrap().generic, 4);
    game.act(
        A,
        &Action::ResolveSiege {
            cast: true,
            payment: [0; 6],
        },
    )
    .unwrap();
    let stack = game.snapshot.stack[0].object;
    assert_ne!(stack, exiled);
    let back = game.object_faces(stack).unwrap();
    assert!(back.is_back_face_up());
    assert_eq!(
        (back.original, back.underlying, back.effective),
        ("siege", "back", "back")
    );
    assert_eq!(
        back.definition(&d).card_types(),
        [CardType::Creature].into()
    );
    assert_eq!(back.mana_value(&d), 5);
    assert_eq!(back.mana_cost(&d), None);
    assert_eq!(back.colors(&d), [Color::Blue].into());

    for zone in [Zone::Exile, Zone::Graveyard, Zone::Hand, Zone::Library] {
        let mut snapshot = game.snapshot.clone();
        let fresh = zones::move_object(&d, &mut snapshot, stack, zone).unwrap();
        assert!(snapshot.state.object_faces(stack).is_none());
        let restored = snapshot.state.object_faces(fresh).unwrap();
        assert_eq!(
            (restored.original, restored.underlying, restored.effective),
            ("siege", "siege", "siege")
        );
        assert_eq!(restored.mana_value(&d), 5);
        assert_eq!(
            restored.definition(&d).card_types(),
            [CardType::Battle].into()
        );
        assert_eq!(restored.colors(&d), [Color::Red].into());
        let object = &snapshot.state.objects[&fresh];
        assert_eq!((object.zone, object.owner, object.controller), (zone, A, A));
    }
}
