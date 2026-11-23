use super::super::*;
use Player::{One as A, Two as B};

fn cost() -> ManaCost {
    serde_json::from_value(serde_json::json!({
        "generic": 0, "required": [0,0,0,0,0,0], "phyrexian": [0,0,1,0,0]
    }))
    .unwrap()
}
fn payment(symbols: [u16; 5], mana: [u16; 6]) -> CastPayment {
    serde_json::from_value(serde_json::json!({
        "Phyrexian": {"life_symbols": symbols, "payment": mana}
    }))
    .unwrap()
}
fn definitions() -> Definitions {
    Definitions::from([(
        "spell".into(),
        Definition::Instant {
            cost: cost(),
            effect: Effect::Damage { amount: 1 },
        },
    )])
}
fn setup(life: i32) -> Setup {
    Setup {
        active: A,
        life: [life, 20],
        objects: vec![SetupObject {
            card: "spell".into(),
            owner: A,
            zone: Zone::Hand,
        }],
    }
}
fn cast(g: &mut Game<'_>, payment: CastPayment) -> Result<(), Error> {
    g.act(
        A,
        &Action::CastPaid {
            spell: ObjectId(1),
            target: Target::Player(B),
            payment,
        },
    )
}

#[test]
fn printed_symbol_has_color_and_mana_value_but_is_distinct_from_black() {
    let defs = definitions();
    assert_eq!(defs["spell"].mana_value(), 1);
    assert_eq!(defs["spell"].colors(), [Color::Black].into());
    assert_ne!(
        cost(),
        ManaCost {
            hybrid: [0; 10],
            phyrexian: [0; 5],
            generic: 0,
            required: [0, 0, 1, 0, 0, 0],
            any_color: false,
        }
    );
    assert!(!cost().is_zero());
    assert_eq!(
        serde_json::to_value(cost()).unwrap()["phyrexian"],
        serde_json::json!([0, 0, 1, 0, 0])
    );
}

#[test]
fn black_mana_and_two_life_are_independent_casting_choices() {
    let defs = definitions();
    for life_payment in [false, true] {
        let mut g = Game::new(&defs, &setup(20)).unwrap();
        g.snapshot.mana[0][2] = 1;
        let p = g.cast_prompt(A, ObjectId(1)).unwrap();
        assert!(p.mana_payable);
        let paid = if life_payment {
            payment([0, 0, 1, 0, 0], [0; 6])
        } else {
            CastPayment::Mana([0, 0, 1, 0, 0, 0])
        };
        cast(&mut g, paid).unwrap();
        assert_eq!(g.snapshot.state.life[0], if life_payment { 18 } else { 20 });
        assert_eq!(g.snapshot.mana[0][2], u16::from(life_payment));
        assert_eq!(g.snapshot.stack.len(), 1);
    }
}

#[test]
fn insufficient_life_and_invalid_symbol_or_mana_choices_are_atomic() {
    let defs = definitions();
    for (life, symbols, mana) in [
        (1, [0, 0, 1, 0, 0], [0; 6]),
        (20, [0, 0, 2, 0, 0], [0; 6]),
        (20, [0, 1, 0, 0, 0], [0; 6]),
        (20, [0, 0, 1, 0, 0], [0, 0, 1, 0, 0, 0]),
    ] {
        let mut g = Game::new(&defs, &setup(life)).unwrap();
        g.snapshot.mana[0][2] = 1;
        let before = g.snapshot.clone();
        assert_eq!(cast(&mut g, payment(symbols, mana)), Err(Error::Payment));
        assert_eq!(g.snapshot, before);
    }
    let g = Game::new(&defs, &setup(1)).unwrap();
    assert_eq!(g.cast_prompt(A, ObjectId(1)), Err(Error::Payment));
}

#[test]
fn paying_last_two_life_loses_after_cast_and_capacity_failure_rolls_back() {
    let defs = definitions();
    let mut g = Game::new(&defs, &setup(2)).unwrap();
    assert!(!g.cast_prompt(A, ObjectId(1)).unwrap().mana_payable);
    cast(&mut g, payment([0, 0, 1, 0, 0], [0; 6])).unwrap();
    assert_eq!(g.snapshot.state.life[0], 0);
    assert_eq!(g.snapshot.progress, Progress::Winner(B));
    assert_eq!(g.snapshot.stack.len(), 1);
    let mut g = Game::new(&defs, &setup(20)).unwrap();
    g.snapshot.state.next_id = u64::MAX;
    let before = g.snapshot.clone();
    assert_eq!(
        cast(&mut g, payment([0, 0, 1, 0, 0], [0; 6])),
        Err(Error::Capacity)
    );
    assert_eq!(g.snapshot, before);
}

#[test]
fn life_payment_preserves_additional_spell_tax() {
    let mut defs = definitions();
    defs.insert(
        "tax".into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: [StaticAbility::NamedCardRules {
                spell_tax: 3,
                disable_nonmana: true,
            }]
            .into(),
            ability: None,
        },
    );
    let mut initial = setup(20);
    initial.objects.push(SetupObject {
        card: "tax".into(),
        owner: B,
        zone: Zone::Hand,
    });
    let mut g = Game::new(&defs, &initial).unwrap();
    let id = g
        .snapshot
        .state
        .move_object(ObjectId(2), Zone::Battlefield)
        .unwrap();
    g.snapshot.state.objects.get_mut(&id).unwrap().chosen_name = Some("spell".into());
    g.snapshot.mana[0][5] = 3;
    assert!(g.cast_prompt(A, ObjectId(1)).is_ok());
    let before = g.snapshot.clone();
    assert_eq!(
        cast(&mut g, payment([0, 0, 1, 0, 0], [0; 6])),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot, before);
    cast(&mut g, payment([0, 0, 1, 0, 0], [0, 0, 0, 0, 0, 3])).unwrap();
    assert_eq!(g.snapshot.state.life[0], 18);
    assert_eq!(g.snapshot.mana[0], [0; 6]);
}

#[test]
fn mixed_symbols_reserve_ordinary_mana_and_can_free_mana_for_generic_costs() {
    // Enumerate the small oracle independently of the greedy feasibility helper.
    for generic in 0..=3 {
        let cost = ManaCost {
            any_color: false,
            hybrid: [0; 10],
            generic,
            required: [0, 0, 1, 0, 0, 0],
            phyrexian: [1, 0, 2, 0, 0],
        };
        for white in 0..=2 {
            for black in 0..=4 {
                for colorless in 0..=3 {
                    let available = [white, 0, black, 0, 0, colorless];
                    for life in 0..=8 {
                        let mut minimum = None;
                        for w in 0..=1 {
                            for b in 0..=2 {
                                let symbols = [w, 0, b, 0, 0];
                                let count = u32::from(w + b);
                                if 2 * count <= life as u32
                                    && can_pay(
                                        &cost.mana_payment_cost(symbols).unwrap(),
                                        &available,
                                    )
                                {
                                    minimum = Some(minimum.map_or(count, |n: u32| n.min(count)));
                                }
                            }
                        }
                        let planned = cost.minimum_life_payment(available, life);
                        assert_eq!(
                            planned.as_ref().map(|p| p
                                .life_symbols
                                .into_iter()
                                .map(u32::from)
                                .sum::<u32>()),
                            minimum,
                            "cost {cost:?}, available {available:?}, life {life}"
                        );
                        if let Some(p) = planned {
                            validate_payment(
                                &cost.mana_payment_cost(p.life_symbols).unwrap(),
                                &p.payment,
                                &available,
                            )
                            .unwrap();
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn maximum_symbol_counts_do_not_overflow_or_enumerate_combinations() {
    let cost = ManaCost {
        hybrid: [0; 10],
        required: [u16::MAX; 6],
        generic: u16::MAX,
        phyrexian: [u16::MAX; 5],
        any_color: false,
    };
    assert!(cost.minimum_life_payment([u16::MAX; 6], i32::MAX).is_none()); // no mana for generic
    let cost = ManaCost { generic: 0, ..cost };
    let p = cost.minimum_life_payment([u16::MAX; 6], i32::MAX).unwrap();
    assert_eq!(p.life_symbols, [u16::MAX; 5]);
    assert_eq!(p.payment, [u16::MAX; 6]);
    assert_eq!(cost.mana_payment_cost([0; 5]), Err(Error::Capacity));
}

#[test]
fn ordinary_cost_serialization_is_unchanged_and_phyrexian_choice_roundtrips() {
    let old = r#"{"required":[0,0,1,0,0,0],"generic":3}"#;
    let ordinary: ManaCost = serde_json::from_str(old).unwrap();
    assert_eq!(serde_json::to_string(&ordinary).unwrap(), old);
    let action = Action::CastPaid {
        spell: ObjectId(1),
        target: Target::Player(B),
        payment: payment([0, 0, 1, 0, 0], [0; 6]),
    };
    let bytes = serde_json::to_vec(&action).unwrap();
    assert_eq!(serde_json::from_slice::<Action>(&bytes).unwrap(), action);
}

#[test]
fn alternative_cost_replaces_printed_phyrexian_cost_without_changing_characteristics() {
    let mut defs = definitions();
    defs.insert(
        "spell".into(),
        Definition::AlternativeInstant {
            cost: cost(),
            effect: Effect::Damage { amount: 1 },
            alternative: AlternativeCost::PayLifeAndExile {
                life: 1,
                color: Color::Blue,
            },
        },
    );
    defs.insert(
        "pitch".into(),
        Definition::Instant {
            cost: ManaCost {
                hybrid: [0; 10],
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::Counter,
        },
    );
    let mut initial = setup(20);
    initial.objects.push(SetupObject {
        card: "pitch".into(),
        owner: A,
        zone: Zone::Hand,
    });
    let mut g = Game::new(&defs, &initial).unwrap();
    cast(
        &mut g,
        CastPayment::Alternative(AlternativePayment::ExileCard { card: ObjectId(2) }),
    )
    .unwrap();
    assert_eq!(g.snapshot.state.life[0], 19);
    assert_eq!(defs["spell"].mana_value(), 1);
    assert_eq!(defs["spell"].colors(), [Color::Black].into());
    assert_eq!(
        g.snapshot
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Exile)
            .count(),
        1
    );
}

#[test]
fn any_color_spending_preserves_colorless_and_counts_hybrid_and_phyrexian() {
    let cost = ManaCost {
        required: [0, 1, 0, 0, 0, 1],
        hybrid: [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        phyrexian: [0, 0, 1, 0, 0],
        generic: 1,
        any_color: true,
    };
    assert_eq!(
        cost.mana_payment([0, 0, 0, 4, 0, 1]),
        Some([0, 0, 0, 4, 0, 1])
    );
    assert!(cost.mana_payment([0, 0, 0, 5, 0, 0]).is_none());
    let pool = [0, 0, 0, 3, 0, 1];
    let payment = cost.minimum_life_payment(pool, 2).unwrap();
    assert_eq!(payment.life_symbols, [0, 0, 1, 0, 0]);
    assert_eq!(payment.payment, pool);
    assert!(cost.minimum_life_payment(pool, 1).is_none());
    let exact = cost.mana_payment_cost(payment.life_symbols).unwrap();
    assert!(exact.validate_mana_payment(payment.payment, pool).is_ok());
}
