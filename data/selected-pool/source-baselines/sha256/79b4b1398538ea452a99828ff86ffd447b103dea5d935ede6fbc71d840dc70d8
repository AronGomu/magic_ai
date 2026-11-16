//! Mechanics fixtures are deliberately synthetic: these tests do not certify cards.
use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

fn creature(power: i16, toughness: i16, keywords: &[Keyword]) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        abilities: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed { power, toughness },
        keywords: keywords.iter().copied().collect(),
    }
}
fn defs() -> Definitions {
    [
        ("bear", creature(2, 2, &[])),
        ("big", creature(5, 5, &[])),
        ("first", creature(2, 2, &[Keyword::FirstStrike])),
        ("zero-first", creature(0, 3, &[Keyword::FirstStrike])),
        ("double", creature(2, 2, &[Keyword::DoubleStrike])),
        ("trample", creature(5, 5, &[Keyword::Trample])),
        (
            "touch",
            creature(2, 2, &[Keyword::Trample, Keyword::Deathtouch]),
        ),
        ("link", creature(2, 2, &[Keyword::Lifelink])),
        ("iron", creature(2, 2, &[Keyword::Indestructible])),
        ("zero-iron", creature(0, 0, &[Keyword::Indestructible])),
        ("fly", creature(2, 2, &[Keyword::Flying])),
        ("reach", creature(2, 2, &[Keyword::Reach])),
        ("menace", creature(3, 3, &[Keyword::Menace])),
        ("defender", creature(1, 4, &[Keyword::Defender])),
        (
            "haste",
            creature(2, 2, &[Keyword::Haste, Keyword::Vigilance]),
        ),
        ("land", Definition::BasicLand { mana: Mana::Red }),
        (
            "bolt",
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
    ]
    .into_iter()
    .map(|(n, d)| (n.into(), d))
    .collect()
}
fn setup(objects: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: objects
            .iter()
            .map(|(n, p, z)| SetupObject {
                card: (*n).into(),
                owner: *p,
                zone: *z,
            })
            .collect(),
    }
}
fn act(g: &mut Game<'_>, p: Player, a: Action) {
    g.act(p, &a).unwrap();
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let p = g.decision_actor().unwrap();
        act(g, p, Action::Pass);
    }
}
fn step(g: &Game<'_>) -> Step {
    g.observe(A).turn.unwrap().step
}
fn attacks(g: &mut Game<'_>, ids: &[u64]) {
    assert_eq!(step(g), Step::PrecombatMain);
    passes(g);
    passes(g);
    act(
        g,
        A,
        Action::DeclareAttackers {
            attackers: ids.iter().map(|i| Id(*i)).collect(),
        },
    );
    passes(g);
}
fn blocks(g: &mut Game<'_>, pairs: &[(u64, u64)]) {
    act(
        g,
        B,
        Action::DeclareBlockers {
            blocks: pairs
                .iter()
                .map(|(b, a)| Block {
                    blocker: Id(*b),
                    attacker: Id(*a),
                })
                .collect(),
        },
    );
    passes(g);
}
fn assignment(id: u64, portions: &[(Target, u32)]) -> DamageAssignment {
    DamageAssignment {
        source: Id(id),
        damage: portions
            .iter()
            .map(|(recipient, amount)| DamagePortion {
                recipient: *recipient,
                amount: *amount,
            })
            .collect(),
    }
}
fn damage(g: &mut Game<'_>, a: Vec<DamageAssignment>, b: Vec<DamageAssignment>) {
    act(g, A, Action::AssignCombatDamage { assignments: a });
    act(g, B, Action::AssignCombatDamage { assignments: b });
}
fn creature_ids(g: &Game<'_>) -> Vec<u64> {
    g.observe(A).creatures.iter().map(|c| c.object.0).collect()
}
fn reject(g: &mut Game<'_>, p: Player, a: Action) {
    let before = g.snapshot().clone();
    assert!(g.act(p, &a).is_err());
    assert_eq!(&before, g.snapshot());
}
#[test]
fn land_timing_limit_identity_and_mana_expiration() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("land", A, Zone::Hand),
            ("land", A, Zone::Hand),
            ("land", B, Zone::Hand),
        ]),
    )
    .unwrap();
    act(&mut g, A, Action::PlayLand { land: Id(1) });
    assert_eq!(g.observe(A).state.public_objects[0].id, Id(4));
    reject(&mut g, A, Action::PlayLand { land: Id(2) });
    act(&mut g, A, Action::TapForMana { source: Id(4) });
    act(&mut g, A, Action::Pass);
    reject(&mut g, B, Action::PlayLand { land: Id(3) });
    act(&mut g, B, Action::Pass);
    assert_eq!(step(&g), Step::BeginningCombat);
    assert_eq!(g.observe(A).mana, [[0; 6]; 2]);
    reject(&mut g, A, Action::PlayLand { land: Id(2) });
}
#[test]
fn casting_resolution_sickness_haste_and_vigilance() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("bear", A, Zone::Hand),
            ("haste", A, Zone::Hand),
            ("defender", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    act(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        },
    );
    assert_eq!(g.observe(A).stack[0].object, Id(4));
    passes(&mut g);
    act(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(2),
            payment: [0; 6],
        },
    );
    passes(&mut g);
    passes(&mut g);
    passes(&mut g);
    let Some(TurnPrompt::Attackers(p)) = g.turn_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(p.candidates, vec![Id(7)]);
    reject(
        &mut g,
        A,
        Action::DeclareAttackers {
            attackers: vec![Id(5)],
        },
    );
    act(
        &mut g,
        A,
        Action::DeclareAttackers {
            attackers: vec![Id(7)],
        },
    );
    assert!(
        !g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == Id(7))
            .unwrap()
            .tapped
    );
}
#[test]
fn creature_cost_requires_exact_payment_and_main_phase() {
    let mut d = defs();
    if let Definition::Creature { cost, .. } = d.get_mut("bear").unwrap() {
        cost.required[3] = 1;
    }
    let mut g = Game::with_turns(
        &d,
        &setup(&[("bear", A, Zone::Hand), ("land", A, Zone::Battlefield)]),
    )
    .unwrap();
    reject(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        },
    );
    act(&mut g, A, Action::TapForMana { source: Id(2) });
    assert_eq!(g.priority_prompt(A).unwrap().creature_spells, vec![Id(1)]);
    act(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(1),
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    passes(&mut g);
    assert_eq!(creature_ids(&g), vec![4]);
}
#[test]
fn decisions_have_separate_actors_and_invalid_blocks_are_atomic() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("menace", A, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    attacks(&mut g, &[1]);
    assert_eq!(g.decision_actor(), Some(B));
    assert!(g.turn_prompt(A).is_err());
    reject(&mut g, A, Action::Pass);
    reject(
        &mut g,
        B,
        Action::DeclareBlockers {
            blocks: vec![Block {
                blocker: Id(2),
                attacker: Id(1),
            }],
        },
    );
    blocks(&mut g, &[(2, 1), (3, 1)]);
    assert_eq!(g.decision_actor(), Some(A));
    assert!(g.priority_prompt(A).is_err());
}
#[test]
fn flying_requires_flying_or_reach() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("fly", A, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
            ("reach", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    attacks(&mut g, &[1]);
    let Some(TurnPrompt::Blockers(p)) = g.turn_prompt(B).unwrap() else {
        panic!()
    };
    assert_eq!(
        p.legal_pairs,
        vec![Block {
            blocker: Id(3),
            attacker: Id(1)
        }]
    );
}
#[test]
fn lethal_damage_is_simultaneous_and_both_objects_leave() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("bear", A, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    attacks(&mut g, &[1]);
    blocks(&mut g, &[(2, 1)]);
    act(
        &mut g,
        A,
        Action::AssignCombatDamage {
            assignments: vec![assignment(1, &[(Target::Object(Id(2)), 2)])],
        },
    );
    assert_eq!(creature_ids(&g), vec![1, 2]);
    act(
        &mut g,
        B,
        Action::AssignCombatDamage {
            assignments: vec![assignment(2, &[(Target::Object(Id(1)), 2)])],
        },
    );
    assert!(creature_ids(&g).is_empty());
}
#[test]
fn first_strike_kills_before_regular_damage_and_zero_power_creates_extra_step() {
    for attacker in ["first", "zero-first"] {
        let d = defs();
        let mut g = Game::with_turns(
            &d,
            &setup(&[
                (attacker, A, Zone::Battlefield),
                ("bear", B, Zone::Battlefield),
            ]),
        )
        .unwrap();
        attacks(&mut g, &[1]);
        blocks(&mut g, &[(2, 1)]);
        assert_eq!(step(&g), Step::FirstStrikeDamage);
        let first = if attacker == "first" {
            vec![assignment(1, &[(Target::Object(Id(2)), 2)])]
        } else {
            vec![]
        };
        damage(&mut g, first, vec![]);
        passes(&mut g);
        assert_eq!(step(&g), Step::CombatDamage);
        let second = if attacker == "first" {
            vec![]
        } else {
            vec![assignment(2, &[(Target::Object(Id(1)), 2)])]
        };
        damage(&mut g, vec![], second);
        assert_eq!(
            g.observe(A).creatures[0].damage,
            if attacker == "first" { 0 } else { 2 }
        );
    }
}
#[test]
fn double_strike_hits_twice_and_lifelink_prevents_losing_at_zero() {
    let d = defs();
    let mut g = Game::with_turns(&d, &setup(&[("double", A, Zone::Battlefield)])).unwrap();
    attacks(&mut g, &[1]);
    blocks(&mut g, &[]);
    for expected in [18, 16] {
        damage(
            &mut g,
            vec![assignment(1, &[(Target::Player(B), 2)])],
            vec![],
        );
        assert_eq!(g.observe(A).state.life[1], expected);
        passes(&mut g);
    }
    let mut s = setup(&[
        ("bear", A, Zone::Battlefield),
        ("bear", A, Zone::Battlefield),
        ("link", B, Zone::Battlefield),
    ]);
    s.life[1] = 1;
    let mut g = Game::with_turns(&d, &s).unwrap();
    attacks(&mut g, &[1, 2]);
    blocks(&mut g, &[(3, 1)]);
    damage(
        &mut g,
        vec![
            assignment(1, &[(Target::Object(Id(3)), 2)]),
            assignment(2, &[(Target::Player(B), 2)]),
        ],
        vec![assignment(3, &[(Target::Object(Id(1)), 2)])],
    );
    assert_eq!(g.observe(A).state.life[1], 1);
    assert_eq!(g.observe(A).progress, Progress::Active);
}
#[test]
fn trample_requires_lethal_and_deathtouch_counts_one_even_against_indestructible() {
    for (attacker, blocker, lethal, remaining) in [
        ("trample", "bear", 2, 3),
        ("touch", "big", 1, 1),
        ("touch", "iron", 1, 1),
    ] {
        let d = defs();
        let mut g = Game::with_turns(
            &d,
            &setup(&[
                (attacker, A, Zone::Battlefield),
                (blocker, B, Zone::Battlefield),
            ]),
        )
        .unwrap();
        attacks(&mut g, &[1]);
        blocks(&mut g, &[(2, 1)]);
        reject(
            &mut g,
            A,
            Action::AssignCombatDamage {
                assignments: vec![assignment(1, &[(Target::Player(B), lethal + remaining)])],
            },
        );
        let bp = if blocker == "big" { 5 } else { 2 };
        damage(
            &mut g,
            vec![assignment(
                1,
                &[
                    (Target::Object(Id(2)), lethal),
                    (Target::Player(B), remaining),
                ],
            )],
            vec![assignment(2, &[(Target::Object(Id(1)), bp)])],
        );
        assert_eq!(g.observe(A).state.life[1], 20 - remaining as i32);
        assert_eq!(creature_ids(&g).contains(&2), blocker == "iron");
    }
}
#[test]
fn multiple_blocker_damage_has_no_ordering_requirement() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("bear", A, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    attacks(&mut g, &[1]);
    blocks(&mut g, &[(2, 1), (3, 1)]);
    damage(
        &mut g,
        vec![assignment(
            1,
            &[(Target::Object(Id(2)), 1), (Target::Object(Id(3)), 1)],
        )],
        vec![
            assignment(2, &[(Target::Object(Id(1)), 2)]),
            assignment(3, &[(Target::Object(Id(1)), 2)]),
        ],
    );
    assert_eq!(creature_ids(&g), vec![2, 3]);
    assert!(g.observe(A).creatures.iter().all(|c| c.damage == 1));
}
#[test]
fn removed_blocker_keeps_attacker_blocked_and_removed_attacker_keeps_blocker_in_combat() {
    for kill in [1, 2] {
        let d = defs();
        let mut g = Game::with_turns(
            &d,
            &setup(&[
                ("bear", A, Zone::Battlefield),
                ("first", B, Zone::Battlefield),
                ("bolt", A, Zone::Hand),
            ]),
        )
        .unwrap();
        attacks(&mut g, &[1]);
        act(
            &mut g,
            B,
            Action::DeclareBlockers {
                blocks: vec![Block {
                    blocker: Id(2),
                    attacker: Id(1),
                }],
            },
        );
        act(
            &mut g,
            A,
            Action::Cast {
                spell: Id(3),
                target: Target::Object(Id(kill)),
                payment: [0; 6],
            },
        );
        passes(&mut g);
        passes(&mut g);
        assert_eq!(
            step(&g),
            if kill == 1 {
                Step::FirstStrikeDamage
            } else {
                Step::CombatDamage
            }
        );
        damage(&mut g, vec![], vec![]);
        assert_eq!(g.observe(A).state.life, [20, 20]);
        if kill == 2 {
            assert!(g.observe(A).turn.unwrap().combat.attackers[&Id(1)].blocked);
        }
    }
}
fn empty_turn(g: &mut Game<'_>) {
    // Starts at main; no attacks skips blocker/damage steps, retains end combat.
    passes(g);
    passes(g);
    let p = g.decision_actor().unwrap();
    act(g, p, Action::DeclareAttackers { attackers: vec![] });
    passes(g);
    assert_eq!(step(g), Step::EndCombat);
    passes(g);
    passes(g);
    passes(g);
}
#[test]
fn cleanup_discards_exactly_untaps_and_draws_library_top_without_leaking_it() {
    let d = defs();
    let mut objects = vec![
        ("land", B, Zone::Battlefield),
        ("bear", B, Zone::Library),
        ("fly", B, Zone::Library),
    ];
    objects.extend(vec![("land", A, Zone::Hand); 9]);
    let mut g = Game::with_turns(&d, &setup(&objects)).unwrap();
    act(&mut g, A, Action::Pass);
    act(&mut g, B, Action::TapForMana { source: Id(1) });
    passes(&mut g);
    // Tapping resets consecutive passes, so the two passes above advance to combat.
    assert_eq!(step(&g), Step::BeginningCombat);
    passes(&mut g);
    act(&mut g, A, Action::DeclareAttackers { attackers: vec![] });
    passes(&mut g);
    passes(&mut g);
    passes(&mut g);
    passes(&mut g);
    let Some(TurnPrompt::Discard(p)) = g.turn_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(p.count, 2);
    reject(
        &mut g,
        A,
        Action::Discard {
            cards: vec![Id(4), Id(4)],
        },
    );
    act(
        &mut g,
        A,
        Action::Discard {
            cards: vec![Id(4), Id(5)],
        },
    );
    assert_eq!(step(&g), Step::Upkeep);
    assert_eq!(g.decision_actor(), Some(B));
    assert!(
        !g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == Id(1))
            .unwrap()
            .tapped
    );
    passes(&mut g);
    assert_eq!(step(&g), Step::Draw);
    assert_eq!(g.observe(B).state.own_hand[0].card, "bear");
    assert!(g.observe(A).state.own_hand.iter().all(|o| o.card == "land"));
}
#[test]
fn empty_library_loses_on_draw_and_new_creature_can_attack_next_own_turn() {
    let d = defs();
    let mut g = Game::with_turns(
        &d,
        &setup(&[
            ("bear", A, Zone::Hand),
            ("land", A, Zone::Library),
            ("land", B, Zone::Library),
        ]),
    )
    .unwrap();
    act(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        },
    );
    passes(&mut g);
    empty_turn(&mut g);
    passes(&mut g);
    passes(&mut g);
    empty_turn(&mut g);
    passes(&mut g);
    passes(&mut g);
    assert_eq!(g.observe(A).turn.unwrap().number, 3);
    passes(&mut g);
    passes(&mut g);
    let Some(TurnPrompt::Attackers(p)) = g.turn_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(p.candidates, vec![Id(5)]);
    let mut g = Game::with_turns(&d, &setup(&[])).unwrap();
    empty_turn(&mut g);
    passes(&mut g);
    assert_eq!(g.observe(A).progress, Progress::Winner(A));
    assert_eq!(g.decision_actor(), None);
}
#[test]
fn zero_toughness_ignores_indestructible_and_damage_fixtures_cannot_enter_turn_flow() {
    let mut d = defs();
    let g = Game::with_turns(&d, &setup(&[("zero-iron", A, Zone::Battlefield)])).unwrap();
    assert!(creature_ids(&g).is_empty());
    d.insert(
        "fake".into(),
        Definition::CreatureFixture {
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
        },
    );
    assert!(Game::with_turns(&d, &setup(&[("fake", A, Zone::Battlefield)])).is_err());
}

#[test]
fn generated_vanilla_combats_apply_both_damage_packets_before_deaths() {
    for attack_power in 1..=4 {
        for attack_toughness in 1..=4 {
            for block_power in 1..=4 {
                for block_toughness in 1..=4 {
                    let mut d = defs();
                    d.insert(
                        "attacker".into(),
                        creature(attack_power, attack_toughness, &[]),
                    );
                    d.insert(
                        "blocker".into(),
                        creature(block_power, block_toughness, &[]),
                    );
                    let mut g = Game::with_turns(
                        &d,
                        &setup(&[
                            ("attacker", A, Zone::Battlefield),
                            ("blocker", B, Zone::Battlefield),
                        ]),
                    )
                    .unwrap();
                    attacks(&mut g, &[1]);
                    blocks(&mut g, &[(2, 1)]);
                    damage(
                        &mut g,
                        vec![assignment(
                            1,
                            &[(Target::Object(Id(2)), attack_power as u32)],
                        )],
                        vec![assignment(
                            2,
                            &[(Target::Object(Id(1)), block_power as u32)],
                        )],
                    );
                    let survivors = creature_ids(&g);
                    assert_eq!(survivors.contains(&1), block_power < attack_toughness);
                    assert_eq!(survivors.contains(&2), attack_power < block_toughness);
                    assert_eq!(g.observe(A).state.life, [20, 20]);
                }
            }
        }
    }
}
#[test]
fn cleanup_clears_surviving_damage_and_next_turn_prompts_ignore_hidden_names() {
    let d = defs();
    let s = setup(&[
        ("big", A, Zone::Battlefield),
        ("big", B, Zone::Battlefield),
        ("bolt", A, Zone::Hand),
        ("bear", B, Zone::Library),
    ]);
    let mut other = s.clone();
    other.objects[3].card = "fly".into();
    let g_other = Game::with_turns(&d, &other).unwrap();
    let mut g = Game::with_turns(&d, &s).unwrap();
    assert_eq!(g.observe(A), g_other.observe(A));
    assert_eq!(
        g.priority_prompt(A).unwrap(),
        g_other.priority_prompt(A).unwrap()
    );
    act(
        &mut g,
        A,
        Action::Cast {
            spell: Id(3),
            target: Target::Object(Id(2)),
            payment: [0; 6],
        },
    );
    passes(&mut g);
    assert_eq!(g.observe(A).creatures[1].damage, 3);
    empty_turn(&mut g);
    assert!(g.observe(A).creatures.iter().all(|c| c.damage == 0));
    assert_eq!(step(&g), Step::Upkeep);
}
