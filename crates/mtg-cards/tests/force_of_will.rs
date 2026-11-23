use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn setup(pitch: &str, life: i32) -> Setup {
    Setup {
        active: A,
        life: [20, life],
        objects: [
            ("Mountain", A, Zone::Battlefield),
            ("Lightning Bolt", A, Zone::Hand),
            ("Force of Will", B, Zone::Hand),
            (pitch, B, Zone::Hand),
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
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn bolt(g: &mut Game<'_>) -> Id {
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(2),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    let id = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    id
}
fn force(g: &mut Game<'_>, target: Id, card: Id) -> Result<(), Error> {
    g.act(
        B,
        &Action::CastAlternative {
            spell: Id(3),
            target: Target::Object(target),
            alternative: AlternativePayment::ExileCard { card },
        },
    )
}
#[test]
fn blue_cards_including_a_second_force_can_pay_and_costs_are_immediate() {
    let defs = mtg_cards::turn_scenario_definitions();
    for pitch in [
        "Brainstorm",
        "Ponder",
        "Counterspell",
        "Stifle",
        "Daze",
        "Stock Up",
        "Force of Will",
    ] {
        let mut g = Game::with_turns(&defs, &setup(pitch, 20)).unwrap();
        let target = bolt(&mut g);
        let p = g.cast_prompt(B, Id(3)).unwrap();
        assert!(!p.mana_payable);
        assert_eq!(
            p.alternative,
            Some(AlternativePrompt::ExileCard {
                life: 1,
                candidates: vec![Id(4)]
            })
        );
        force(&mut g, target, Id(4)).unwrap();
        let view = g.observe(B);
        assert_eq!(view.state.life, [20, 19]);
        assert_eq!(view.stack.len(), 2);
        assert!(view.state.own_hand.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == pitch && o.zone == Zone::Exile && o.id != Id(4))
        );
        passes(&mut g);
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(g.observe(A).state.life, [20, 19]);
    }
}
#[test]
fn self_other_color_lands_and_opponent_hand_are_not_eligible_and_fail_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for pitch in [
        "Island",
        "Tundra",
        "Lightning Bolt",
        "Swords to Plowshares",
        "Forest",
        "Craw Wurm",
    ] {
        let mut input = setup(pitch, 20);
        input.objects.push(SetupObject {
            card: "Brainstorm".into(),
            owner: A,
            zone: Zone::Hand,
        });
        let mut g = Game::with_turns(&defs, &input).unwrap();
        let target = bolt(&mut g);
        assert_eq!(g.cast_prompt(B, Id(3)), Err(Error::Payment));
        for card in [Id(3), Id(4), Id(5), Id(999)] {
            let before = g.snapshot().clone();
            assert_eq!(force(&mut g, target, card), Err(Error::Payment));
            assert_eq!(g.snapshot(), &before);
        }
    }
}
#[test]
fn paying_last_life_loses_before_counter_resolution_and_insufficient_life_cannot_pay() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup("Brainstorm", 1)).unwrap();
    let target = bolt(&mut g);
    force(&mut g, target, Id(4)).unwrap();
    assert_eq!(g.observe(A).progress, Progress::Winner(A));
    assert_eq!(g.observe(A).stack.len(), 2);
    assert!(g.decision_actor().is_none());
    let Definition::AlternativeInstant { alternative, .. } = defs.get_mut("Force of Will").unwrap()
    else {
        panic!()
    };
    *alternative = AlternativeCost::PayLifeAndExile {
        life: 2,
        color: Color::Blue,
    };
    let mut g = Game::with_turns(&defs, &setup("Brainstorm", 1)).unwrap();
    let target = bolt(&mut g);
    let before = g.snapshot().clone();
    assert_eq!(force(&mut g, target, Id(4)), Err(Error::Payment));
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn normal_five_mana_cost_does_not_spend_life_or_exile_a_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Brainstorm", 20);
    for _ in 0..5 {
        input.objects.push(SetupObject {
            card: "Island".into(),
            owner: B,
            zone: Zone::Battlefield,
        });
    }
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let target = bolt(&mut g);
    for source in 5..=9 {
        g.act(B, &Action::TapForMana { source: Id(source) })
            .unwrap();
    }
    assert!(g.cast_prompt(B, Id(3)).unwrap().mana_payable);
    g.act(
        B,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(target),
            payment: [0, 5, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let view = g.observe(B);
    assert_eq!(view.state.life, [20, 20]);
    assert!(view.state.own_hand.iter().any(|o| o.id == Id(4)));
    assert!(
        view.state
            .public_objects
            .iter()
            .all(|o| o.zone != Zone::Exile)
    );
}
#[test]
fn countering_force_keeps_paid_life_and_exiled_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Brainstorm", 20);
    for (card, zone) in [
        ("Counterspell", Zone::Hand),
        ("Island", Zone::Battlefield),
        ("Island", Zone::Battlefield),
    ] {
        input.objects.push(SetupObject {
            card: card.into(),
            owner: A,
            zone,
        });
    }
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let target = bolt(&mut g);
    force(&mut g, target, Id(4)).unwrap();
    let countered = g.observe(A).stack[1].object;
    g.act(B, &Action::Pass).unwrap();
    for source in [Id(6), Id(7)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(countered),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    passes(&mut g);
    let view = g.observe(B);
    assert_eq!(view.state.life, [20, 16]);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Brainstorm" && o.zone == Zone::Exile)
    );
}
#[test]
fn abilities_are_not_spell_targets_and_multicolored_blue_cards_are_eligible() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "multicolor fixture".into(),
        Definition::Creature {
            additional_types: Default::default(),
            abilities: Default::default(),
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [1, 1, 0, 0, 0, 0],
                generic: 0,
                any_color: false,
            },
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
            keywords: Default::default(),
        },
    );
    let mut g = Game::with_turns(&defs, &setup("multicolor fixture", 20)).unwrap();
    let target = bolt(&mut g);
    force(&mut g, target, Id(4)).unwrap();
    let input = Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Flooded Strand", A, Zone::Battlefield),
            ("Mountain", A, Zone::Hand),
            ("Force of Will", B, Zone::Hand),
            ("Brainstorm", B, Zone::Hand),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    };
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(A, &Action::ActivateFetch { source: Id(1) }).unwrap();
    let target = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    let before = g.snapshot().clone();
    assert_eq!(force(&mut g, target, Id(4)), Err(Error::Target));
    assert_eq!(g.snapshot(), &before);
}
