use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn object(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            object("Pyrokinesis", A, Zone::Hand),
            object("Lightning Bolt", A, Zone::Hand),
            object("Grizzly Bears", B, Zone::Battlefield),
            object("Craw Wurm", B, Zone::Battlefield),
        ],
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn alloc(values: &[(u64, u16)]) -> Vec<DamageAllocation> {
    values
        .iter()
        .map(|(id, amount)| DamageAllocation {
            target: Id(*id),
            amount: *amount,
        })
        .collect()
}
fn alternate(values: &[(u64, u16)], card: u64) -> Action {
    Action::CastDividedDamage {
        spell: Id(1),
        assignments: alloc(values),
        payment: CastPayment::Alternative(AlternativePayment::ExileCard { card: Id(card) }),
    }
}
#[test]
fn alternate_cost_is_red_other_hand_card_on_either_turn_without_life_payment() {
    let defs = mtg_cards::turn_scenario_definitions();
    for red in [
        "Lightning Bolt",
        "Pyrokinesis",
        "Abrade",
        "Pyroblast",
        "Price of Progress",
        "Dragon's Rage Channeler",
    ] {
        for active in [A, B] {
            let mut input = setup();
            input.objects[1].card = red.into();
            input.active = active;
            input.life[0] = 1;
            let mut g = Game::with_turns(&defs, &input).unwrap();
            if active == B {
                g.act(B, &Action::Pass).unwrap();
            }
            let p = g.divided_damage_prompt(A, Id(1)).unwrap();
            assert!(!p.mana_payable);
            assert_eq!(p.total_damage, 4);
            assert_eq!(p.minimum_targets, 0);
            assert_eq!(p.maximum_targets, 2);
            assert_eq!(p.candidates, vec![Id(3), Id(4)]);
            assert_eq!(
                p.alternative,
                Some(AlternativePrompt::ExileCard {
                    life: 0,
                    candidates: vec![Id(2)]
                })
            );
            g.act(A, &alternate(&[(3, 1), (4, 3)], 2)).unwrap();
            pair(&mut g);
            let v = g.observe(A);
            assert_eq!(v.state.life, [1, 20]);
            assert_eq!(
                v.creatures.iter().map(|c| c.damage).collect::<Vec<_>>(),
                vec![1, 3]
            );
            assert!(
                v.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == red && o.zone == Zone::Exile)
            );
        }
    }
}
#[test]
fn normal_cost_is_four_generic_and_two_red_without_exiling_another_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input
        .objects
        .extend((0..6).map(|_| object("Mountain", A, Zone::Battlefield)));
    let mut g = Game::with_turns(&defs, &input).unwrap();
    for source in 5..=10 {
        g.act(A, &Action::TapForMana { source: Id(source) })
            .unwrap();
    }
    let p = g.divided_damage_prompt(A, Id(1)).unwrap();
    assert!(p.mana_payable);
    assert_eq!(p.cost.generic, 4);
    assert_eq!(p.cost.required, [0, 0, 0, 2, 0, 0]);
    g.act(
        A,
        &Action::CastDividedDamage {
            spell: Id(1),
            assignments: alloc(&[(4, 4)]),
            payment: CastPayment::Mana([0, 0, 0, 6, 0, 0]),
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).mana[0], [0; 6]);
    assert!(
        g.observe(A)
            .state
            .own_hand
            .iter()
            .any(|o| o.card == "Lightning Bolt")
    );
    assert!(!g.observe(A).creatures.iter().any(|c| c.object == Id(4)));
}
#[test]
fn divisions_and_costs_are_validated_before_any_mutation() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Island", A, Zone::Battlefield),
        object("Hydroblast", A, Zone::Hand),
        object("Lightning Bolt", B, Zone::Hand),
        object("Lightning Bolt", A, Zone::Graveyard),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let before = g.snapshot().clone();
    let invalid = [
        alternate(&[(3, 0), (4, 4)], 2),
        alternate(&[(3, 2), (4, 1)], 2),
        alternate(&[(3, 2), (4, 3)], 2),
        alternate(&[(3, 2), (3, 2)], 2),
        alternate(&[(5, 4)], 2),
        alternate(&[(999, 4)], 2),
        alternate(&[(3, 4)], 1),
        alternate(&[(3, 4)], 6),
        alternate(&[(3, 4)], 7),
        alternate(&[(3, 4)], 8),
        Action::CastDividedDamage {
            spell: Id(1),
            assignments: alloc(&[(3, 4)]),
            payment: CastPayment::Mana([0; 6]),
        },
        Action::CastAlternative {
            spell: Id(1),
            target: Target::Object(Id(3)),
            alternative: AlternativePayment::ExileCard { card: Id(2) },
        },
    ];
    for action in invalid {
        assert!(g.act(A, &action).is_err(), "{action:?}");
        assert_eq!(g.snapshot(), &before);
    }
}
#[test]
fn zero_targets_is_legal_even_when_creatures_are_available() {
    let defs = mtg_cards::turn_scenario_definitions();
    for creatures in [false, true] {
        let mut input = setup();
        if !creatures {
            input.objects.truncate(2);
        }
        let mut g = Game::with_turns(&defs, &input).unwrap();
        assert!(
            g.priority_prompt(A)
                .unwrap()
                .divided_damage_spells
                .contains(&Id(1))
        );
        g.act(A, &alternate(&[], 2)).unwrap();
        pair(&mut g);
        let v = g.observe(A);
        assert!(v.stack.is_empty());
        assert_eq!(v.state.life, [20, 20]);
        assert!(v.creatures.iter().all(|c| c.damage == 0));
    }
}
#[test]
fn four_targets_get_positive_assignments_and_five_is_rejected() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.truncate(2);
    input
        .objects
        .extend((0..5).map(|_| object("Grizzly Bears", B, Zone::Battlefield)));
    let mut g = Game::with_turns(&defs, &input).unwrap();
    assert_eq!(
        g.divided_damage_prompt(A, Id(1)).unwrap().maximum_targets,
        4
    );
    let before = g.snapshot().clone();
    assert!(
        g.act(A, &alternate(&[(3, 1), (4, 1), (5, 1), (6, 1), (7, 1)], 2))
            .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    g.act(A, &alternate(&[(3, 1), (4, 1), (5, 1), (6, 1)], 2))
        .unwrap();
    pair(&mut g);
    assert_eq!(
        g.observe(A)
            .creatures
            .iter()
            .map(|c| c.damage)
            .collect::<Vec<_>>(),
        vec![1, 1, 1, 1, 0]
    );
}
#[test]
fn losing_one_target_does_not_reassign_its_damage_and_losing_all_has_no_effect() {
    let defs = mtg_cards::turn_scenario_definitions();
    for all in [false, true] {
        let mut input = setup();
        input.objects.extend([
            object("Lightning Bolt", B, Zone::Hand),
            object("Mountain", B, Zone::Battlefield),
        ]);
        let mut g = Game::with_turns(&defs, &input).unwrap();
        g.act(
            A,
            &alternate(if all { &[(3, 4)] } else { &[(3, 1), (4, 3)] }, 2),
        )
        .unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::TapForMana { source: Id(6) }).unwrap();
        g.act(
            B,
            &Action::Cast {
                spell: Id(5),
                target: Target::Object(Id(3)),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        pair(&mut g);
        pair(&mut g);
        let v = g.observe(A);
        assert_eq!(v.creatures.len(), 1);
        assert_eq!(v.creatures[0].object, Id(4));
        assert_eq!(v.creatures[0].damage, if all { 0 } else { 3 });
        assert!(v.stack.is_empty());
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Pyrokinesis" && o.zone == Zone::Graveyard)
        );
    }
}
#[test]
fn friendly_targets_and_indestructible_do_not_change_other_allocations() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let Definition::Creature { keywords, .. } = defs.get_mut("Grizzly Bears").unwrap() else {
        panic!()
    };
    keywords.insert(Keyword::Indestructible);
    let mut input = setup();
    input.objects[2].owner = A;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(A, &alternate(&[(3, 3), (4, 1)], 2)).unwrap();
    pair(&mut g);
    assert_eq!(
        g.observe(A)
            .creatures
            .iter()
            .map(|c| c.damage)
            .collect::<Vec<_>>(),
        vec![3, 1]
    );
}
#[test]
fn counter_to_exile_keeps_the_alternate_cost_paid_and_prevents_all_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Force of Negation", B, Zone::Hand),
        object("Hydroblast", B, Zone::Hand),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(A, &alternate(&[(4, 4)], 2)).unwrap();
    let target = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::CastAlternative {
            spell: Id(5),
            target: Target::Object(target),
            alternative: AlternativePayment::ExileCard { card: Id(6) },
        },
    )
    .unwrap();
    pair(&mut g);
    let v = g.observe(A);
    assert!(v.stack.is_empty());
    assert!(v.creatures.iter().all(|c| c.damage == 0));
    for card in ["Lightning Bolt", "Pyrokinesis", "Hydroblast"] {
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == card && o.zone == Zone::Exile)
        );
    }
}
#[test]
fn zero_target_cast_still_triggers_channeler_and_opponent_cannot_observe_pitch_options() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Dragon's Rage Channeler", A, Zone::Battlefield),
        object("Island", A, Zone::Library),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    assert!(g.divided_damage_prompt(B, Id(1)).is_err());
    let before = g.observe(B);
    assert_eq!(before.state.hand_sizes[0], 2);
    assert!(before.state.own_hand.is_empty());
    g.act(A, &alternate(&[], 2)).unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![],
                top: vec![Id(6)],
            },
        },
    )
    .unwrap();
    pair(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(g.observe(A).state.library_sizes, [1, 0]);
}
