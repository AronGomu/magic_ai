use super::super::*;

fn gust_cost() -> ManaCost {
    let mut cost = ManaCost {
        generic: 2,
        ..Default::default()
    };
    cost.hybrid[3] = 3;
    cost
}

#[test]
fn all_hybrid_splits_generic_colors_and_exact_payment_are_validated() {
    let cost = gust_cost();
    for white in 0..=3 {
        let payment = [white, 0, 0, 0, 3 - white, 2];
        assert_eq!(cost.validate_mana_payment(payment, [5; 6]), Ok(()));
        assert_eq!(cost.mana_payment(payment), Some(payment));
    }
    assert_eq!(
        cost.mana_payment([3, 2, 0, 0, 0, 0]),
        Some([3, 2, 0, 0, 0, 0])
    );
    for payment in [[2, 0, 0, 0, 0, 3], [0, 5, 0, 0, 0, 0], [5, 0, 0, 0, 0, 1]] {
        assert_eq!(
            cost.validate_mana_payment(payment, [6; 6]),
            Err(Error::Payment)
        );
    }
    assert_eq!(
        cost.validate_mana_payment([3, 0, 0, 0, 0, 2], [0; 6]),
        Err(Error::Payment)
    );
}

#[test]
fn matching_reroutes_earlier_hybrid_choices_and_reserves_required_mana() {
    let mut cost = ManaCost::default();
    cost.hybrid[0] = 1; // W/U first: initially chooses W.
    cost.hybrid[1] = 1; // W/B then needs that W when only W and U exist.
    let pool = [1, 1, 0, 0, 0, 0];
    assert_eq!(cost.mana_payment(pool), Some(pool));
    assert_eq!(cost.colored_shortfall([0, 1, 0, 0, 0, 0]), 1);
    cost.required[0] = 1;
    assert!(cost.mana_payment(pool).is_none());
    assert_eq!(
        cost.mana_payment([2, 1, 0, 0, 0, 0]),
        Some([2, 1, 0, 0, 0, 0])
    );
}

// Independent exhaustive symbol choices, deliberately unsuitable for runtime.
fn brute(cost: &ManaCost, pool: [u16; 6]) -> bool {
    let mut remaining = pool;
    for (left, required) in remaining.iter_mut().zip(cost.required) {
        let Some(n) = left.checked_sub(required) else {
            return false;
        };
        *left = n;
    }
    fn visit(symbols: &[(usize, usize)], pool: [u16; 6], generic: u16) -> bool {
        let Some((&(a, b), rest)) = symbols.split_first() else {
            return pool.into_iter().map(u32::from).sum::<u32>() >= u32::from(generic);
        };
        [a, b].into_iter().any(|i| {
            let mut left = pool;
            if left[i] == 0 {
                return false;
            }
            left[i] -= 1;
            visit(rest, left, generic)
        })
    }
    let symbols: Vec<_> = HYBRID_COLORS
        .into_iter()
        .zip(cost.hybrid)
        .flat_map(|(pair, n)| std::iter::repeat_n(pair, usize::from(n)))
        .collect();
    visit(&symbols, remaining, cost.generic)
}

#[test]
fn all_ten_pair_combinations_match_independent_exhaustive_choices() {
    for mask in 0..1024 {
        let mut cost = ManaCost::default();
        for i in 0..10 {
            cost.hybrid[i] = u16::from(mask & (1 << i) != 0);
        }
        for colors in 0..32 {
            let mut pool = [0; 6];
            for (i, n) in pool.iter_mut().take(5).enumerate() {
                *n = u16::from(colors & (1 << i) != 0);
            }
            assert_eq!(
                cost.mana_payment(pool).is_some(),
                brute(&cost, pool),
                "{cost:?} {pool:?}"
            );
        }
    }
}

#[test]
fn hybrid_phyrexian_minimum_life_matches_exhaustive_announcements() {
    for mask in 1..8 {
        let mut cost = ManaCost::default();
        for (bit, i) in [0, 1, 4].into_iter().enumerate() {
            cost.hybrid[i] = u16::from(mask & (1 << bit) != 0);
        }
        cost.phyrexian = [1, 1, 1, 0, 0];
        for generic in 0..=2 {
            cost.generic = generic;
            for fixed in 0..=1 {
                cost.required[0] = fixed;
                for pool_code in 0..81 {
                    let mut code = pool_code;
                    let mut pool = [0; 6];
                    for i in [0, 1, 2, 5] {
                        pool[i] = code % 3;
                        code /= 3;
                    }
                    let mut minimum = None;
                    for choices in 0..8 {
                        let life_symbols =
                            std::array::from_fn(|i| u16::from(i < 3 && choices & (1 << i) != 0));
                        let adjusted = cost.mana_payment_cost(life_symbols).unwrap();
                        if brute(&adjusted, pool) {
                            let n = life_symbols.into_iter().sum::<u16>();
                            minimum = Some(minimum.map_or(n, |old: u16| old.min(n)));
                        }
                    }
                    let witness = cost.minimum_life_payment(pool, 6);
                    assert_eq!(
                        witness
                            .as_ref()
                            .map(|p| p.life_symbols.into_iter().sum::<u16>()),
                        minimum,
                        "{cost:?} {pool:?}"
                    );
                    if let Some(p) = witness {
                        let adjusted = cost.mana_payment_cost(p.life_symbols).unwrap();
                        assert_eq!(adjusted.validate_mana_payment(p.payment, pool), Ok(()));
                        let paid = i32::from(p.life_symbols.into_iter().sum::<u16>()) * 2;
                        if paid > 0 {
                            assert!(cost.minimum_life_payment(pool, paid - 1).is_none());
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn large_counts_and_replicate_use_checked_aggregated_capacities() {
    let mut cost = ManaCost::default();
    cost.hybrid[0] = u16::MAX;
    cost.hybrid[1] = u16::MAX;
    let pool = [u16::MAX, u16::MAX, 0, 0, 0, 0];
    assert_eq!(cost.mana_payment(pool), Some(pool));
    assert_eq!(replicate_total_cost(&cost, &cost, 1), Err(Error::Capacity));
    let mut small = ManaCost::default();
    small.hybrid[3] = 1;
    let total = replicate_total_cost(&small, &small, 3).unwrap();
    assert_eq!(total.hybrid[3], 4);
    assert_eq!(
        replicate::prompt(
            &small,
            &small,
            SpellCostModifiers::default(),
            Some(&[2, 0, 0, 0, 3, 0]),
        )
        .maximum,
        4
    );
}

#[test]
fn hybrid_characteristics_and_legacy_serialization_remain_distinct() {
    let definition = Definition::Instant {
        cost: gust_cost(),
        effect: Effect::Damage { amount: 1 },
    };
    assert_eq!(definition.mana_value(), 5);
    assert_eq!(definition.colors(), [Color::White, Color::Green].into());
    let old = serde_json::json!({"required": [0,0,0,0,0,0], "generic": 0});
    let cost: ManaCost = serde_json::from_value(old.clone()).unwrap();
    assert!(cost.is_zero());
    assert_eq!(serde_json::to_value(cost).unwrap(), old);
    assert!(!gust_cost().is_zero());
}

#[test]
fn hybrid_casts_reject_wrong_color_and_overpayment_without_state_changes() {
    use Player::{One as A, Two as B};
    let defs = Definitions::from([
        (
            "spell".into(),
            Definition::Instant {
                cost: gust_cost(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
        (
            "land".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::White, Mana::Green, Mana::Blue],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        ),
    ]);
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: std::iter::once(SetupObject {
            card: "spell".into(),
            owner: A,
            zone: Zone::Hand,
        })
        .chain((0..6).map(|_| SetupObject {
            card: "land".into(),
            owner: A,
            zone: Zone::Battlefield,
        }))
        .collect(),
    };
    for white in 0..=3 {
        let mut game = Game::new(&defs, &setup).unwrap();
        for i in 0..6 {
            let mana = if i < white {
                Mana::White
            } else if i < 3 {
                Mana::Green
            } else {
                Mana::Blue
            };
            game.act(
                A,
                &Action::TapLand {
                    source: ObjectId(i + 2),
                    mana,
                },
            )
            .unwrap();
        }
        assert!(game.cast_prompt(A, ObjectId(1)).unwrap().mana_payable);
        for payment in [
            [0, 3, 0, 0, 0, 2],
            [white as u16, 3, 0, 0, 3 - white as u16, 0],
        ] {
            let before = game.snapshot.clone();
            assert_eq!(
                game.act(
                    A,
                    &Action::Cast {
                        spell: ObjectId(1),
                        target: Target::Player(B),
                        payment
                    }
                ),
                Err(Error::Payment)
            );
            assert_eq!(game.snapshot, before);
        }
        game.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(B),
                payment: [white as u16, 2, 0, 0, 3 - white as u16, 0],
            },
        )
        .unwrap();
        assert_eq!(game.snapshot.mana[0], [0, 1, 0, 0, 0, 0]);
    }
}
