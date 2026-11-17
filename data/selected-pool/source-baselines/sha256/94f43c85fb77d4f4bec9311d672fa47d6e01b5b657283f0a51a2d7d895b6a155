use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn setup(island: &str) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Mountain", A, Zone::Battlefield),
            ("Lightning Bolt", A, Zone::Hand),
            (island, B, Zone::Battlefield),
            ("Daze", B, Zone::Hand),
            ("Forest", A, Zone::Battlefield),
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
    let target = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    target
}
fn daze(g: &mut Game<'_>, target: Id) -> Result<(), Error> {
    g.act(
        B,
        &Action::CastAlternative {
            spell: Id(4),
            target: Target::Object(target),
            alternative: AlternativePayment::ReturnLand { land: Id(3) },
        },
    )
}
fn pay(g: &mut Game<'_>, payment: Option<[u16; 6]>) -> Result<(), Error> {
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana { payment },
        },
    )
}
#[test]
fn alternative_returns_basic_or_dual_island_even_tapped_and_keeps_floating_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    for name in [
        "Island",
        "Tundra",
        "Underground Sea",
        "Volcanic Island",
        "Tropical Island",
    ] {
        let mut g = Game::with_turns(&defs, &setup(name)).unwrap();
        let target = bolt(&mut g);
        g.act(
            B,
            &Action::TapLand {
                source: Id(3),
                mana: Mana::Blue,
            },
        )
        .unwrap();
        let p = g.cast_prompt(B, Id(4)).unwrap();
        assert!(!p.mana_payable);
        assert_eq!(
            p.alternative,
            Some(AlternativePrompt::ReturnLand {
                candidates: vec![Id(3)]
            })
        );
        daze(&mut g, target).unwrap();
        let view = g.observe(B);
        assert_eq!(view.mana[1], [0, 1, 0, 0, 0, 0]);
        assert_eq!(view.stack.len(), 2);
        assert!(
            view.state
                .own_hand
                .iter()
                .any(|o| o.card == name && o.id != Id(3))
        );
        passes(&mut g);
        pay(&mut g, None).unwrap();
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(g.observe(A).state.life, [20, 20]);
    }
}
#[test]
fn non_islands_and_stale_targets_cannot_pay_alternative_cost_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for name in ["Forest", "Flooded Strand", "Wasteland"] {
        let mut g = Game::with_turns(&defs, &setup(name)).unwrap();
        let target = bolt(&mut g);
        let before = g.snapshot().clone();
        assert_eq!(daze(&mut g, target), Err(Error::Payment));
        assert_eq!(g.snapshot(), &before);
        assert!(g.cast_prompt(B, Id(4)).is_err());
    }
    let mut g = Game::with_turns(&defs, &setup("Island")).unwrap();
    bolt(&mut g);
    let before = g.snapshot().clone();
    assert_eq!(daze(&mut g, Id(2)), Err(Error::Target));
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn spell_controller_can_activate_mana_during_resolution_without_priority_then_pay() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup("Island")).unwrap();
    let target = bolt(&mut g);
    daze(&mut g, target).unwrap();
    passes(&mut g);
    assert_eq!(g.decision_actor(), Some(A));
    assert!(g.resolution_prompt(B).is_err());
    let ResolutionPrompt::PayMana {
        actor,
        cost,
        mana_sources,
        ..
    } = g.resolution_prompt(A).unwrap().unwrap()
    else {
        panic!()
    };
    assert_eq!(actor, A);
    assert_eq!(cost.generic, 1);
    assert_eq!(
        mana_sources.iter().map(|p| p.source).collect::<Vec<_>>(),
        vec![Id(5)]
    );
    assert_eq!(g.observe(A).resolving.unwrap().controller, B);
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &Action::Pass), Err(Error::PendingDecision));
    assert_eq!(pay(&mut g, Some([0; 6])), Err(Error::Payment));
    assert_eq!(
        g.act(
            B,
            &Action::Resolve {
                choice: ResolutionChoice::PayMana { payment: None }
            }
        ),
        Err(Error::Priority)
    );
    assert_eq!(g.snapshot(), &before);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(5),
                mana: Mana::Green,
            },
        },
    )
    .unwrap();
    assert_eq!(g.decision_actor(), Some(A));
    assert!(g.observe(A).resolving.is_some());
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::TapMana {
                    source: Id(5),
                    mana: Mana::Green
                }
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    pay(&mut g, Some([0, 0, 0, 0, 1, 0])).unwrap();
    assert!(g.observe(A).resolving.is_none());
    assert_eq!(g.observe(A).stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 17]);
}
#[test]
fn ordinary_cost_can_be_paid_and_declining_tax_is_legal_even_with_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Island");
    input.objects.push(SetupObject {
        card: "Wasteland".into(),
        owner: B,
        zone: Zone::Battlefield,
    });
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let target = bolt(&mut g);
    g.act(
        B,
        &Action::TapLand {
            source: Id(3),
            mana: Mana::Blue,
        },
    )
    .unwrap();
    g.act(
        B,
        &Action::TapLand {
            source: Id(6),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    assert!(g.cast_prompt(B, Id(4)).unwrap().mana_payable);
    g.act(
        B,
        &Action::Cast {
            spell: Id(4),
            target: Target::Object(target),
            payment: [0, 1, 0, 0, 0, 1],
        },
    )
    .unwrap();
    passes(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(5),
                mana: Mana::Green,
            },
        },
    )
    .unwrap();
    pay(&mut g, None).unwrap();
    assert_eq!(g.observe(A).mana[0], [0, 0, 0, 0, 1, 0]);
    assert!(g.observe(A).stack.is_empty());
    assert!(
        g.observe(B)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(3) && o.zone == Zone::Battlefield)
    );
}
#[test]
fn countering_daze_or_its_target_keeps_cost_paid_and_does_not_request_a_tax() {
    for counter_original in [false, true] {
        let defs = mtg_cards::turn_scenario_definitions();
        let mut input = setup("Island");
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
        daze(&mut g, target).unwrap();
        let daze_id = g.observe(A).stack[1].object;
        g.act(B, &Action::Pass).unwrap();
        for source in [Id(7), Id(8)] {
            g.act(A, &Action::TapForMana { source }).unwrap();
        }
        g.act(
            A,
            &Action::Cast {
                spell: Id(6),
                target: Target::Object(if counter_original { target } else { daze_id }),
                payment: [0, 2, 0, 0, 0, 0],
            },
        )
        .unwrap();
        passes(&mut g);
        assert!(g.observe(A).resolving.is_none());
        assert!(
            g.observe(B)
                .state
                .own_hand
                .iter()
                .any(|o| o.card == "Island")
        );
        passes(&mut g);
        assert_eq!(
            g.observe(A).state.life,
            [20, if counter_original { 20 } else { 17 }]
        );
        assert!(g.observe(A).resolving.is_none());
        assert!(g.observe(A).stack.is_empty());
    }
}
