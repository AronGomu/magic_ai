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
            object("Price of Progress", A, Zone::Hand),
            object("Mountain", A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
        ],
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn cast(g: &mut Game<'_>) {
    for source in [Id(2), Id(3)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 0, 0, 2, 0, 0],
        },
    )
    .unwrap();
}
#[test]
fn price_counts_every_supported_nonbasic_land_but_not_basic_subtypes_or_other_zones() {
    let defs = mtg_cards::turn_scenario_definitions();
    for land in [
        "Volcanic Island",
        "Wasteland",
        "Flooded Strand",
        "Thundering Falls",
    ] {
        let mut input = setup();
        input.objects.extend([
            object(land, A, Zone::Battlefield),
            object(land, B, Zone::Battlefield),
            object(land, B, Zone::Battlefield),
            object(land, B, Zone::Hand),
            object(land, B, Zone::Graveyard),
            object("Island", B, Zone::Battlefield),
            object("Grizzly Bears", B, Zone::Battlefield),
        ]);
        let mut g = Game::with_turns(&defs, &input).unwrap();
        cast(&mut g);
        pair(&mut g);
        let view = g.observe(A);
        assert_eq!(view.state.life, [18, 16], "{land}");
        assert_eq!(view.creatures[0].damage, 0);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == "Price of Progress" && o.zone == Zone::Graveyard)
        );
    }
}
#[test]
fn price_is_untargeted_and_illegal_payment_is_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup()).unwrap();
    for source in [Id(2), Id(3)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    assert!(
        g.priority_prompt(A)
            .unwrap()
            .untargeted_spells
            .contains(&Id(1))
    );
    assert!(g.cast_prompt(A, Id(1)).is_err());
    let before = g.snapshot().clone();
    for action in [
        Action::CastSpell {
            spell: Id(1),
            payment: [0; 6],
        },
        Action::Cast {
            spell: Id(1),
            target: Target::Player(B),
            payment: [0, 0, 0, 2, 0, 0],
        },
    ] {
        assert!(g.act(A, &action).is_err());
        assert_eq!(g.snapshot(), &before);
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 0, 0, 2, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 20]);
}
#[test]
fn price_finishes_both_damage_assignments_before_checking_losses() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (life, expected) in [
        ([2, 2], Progress::Draw),
        ([2, 3], Progress::Winner(B)),
        ([3, 2], Progress::Winner(A)),
    ] {
        let mut input = setup();
        input.life = life;
        input.objects.extend([
            object("Volcanic Island", A, Zone::Battlefield),
            object("Tundra", B, Zone::Battlefield),
        ]);
        let mut g = Game::with_turns(&defs, &input).unwrap();
        cast(&mut g);
        pair(&mut g);
        let v = g.observe(A);
        assert_eq!(v.state.life, [life[0] - 2, life[1] - 2]);
        assert_eq!(v.progress, expected);
        assert!(v.stack.is_empty());
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Price of Progress" && o.zone == Zone::Graveyard)
        );
    }
}
#[test]
fn returning_an_island_to_daze_changes_prices_count_at_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Volcanic Island", B, Zone::Battlefield),
        object("Daze", B, Zone::Hand),
        object("Forest", A, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    cast(&mut g);
    let target = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::CastAlternative {
            spell: Id(5),
            target: Target::Object(target),
            alternative: AlternativePayment::ReturnLand { land: Id(4) },
        },
    )
    .unwrap();
    pair(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(6),
                mana: Mana::Green,
            },
        },
    )
    .unwrap();
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: Some([0, 0, 0, 0, 1, 0]),
            },
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 20]);
}
#[test]
fn wasteland_can_sacrifice_itself_to_reduce_price_before_it_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Wasteland", B, Zone::Battlefield),
        object("Volcanic Island", B, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    cast(&mut g);
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::ActivateLand {
            source: Id(4),
            target: Target::Object(Id(5)),
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 20]);
}
#[test]
fn fetching_a_basic_or_a_dual_changes_the_price_damage_after_announcement() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Scalding Tarn", B, Zone::Battlefield),
        object("Mountain", B, Zone::Library),
        object("Volcanic Island", B, Zone::Library),
    ]);

    for (choice, damage) in [(None, 0), (Some(Id(5)), 0), (Some(Id(6)), 2)] {
        let tape: &[u64] = if choice.is_none() { &[0] } else { &[] };
        let mut g = Game::with_turns_and_random(&defs, &input, tape).unwrap();
        cast(&mut g);
        let price = g.observe(A).stack[0].object;
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::ActivateFetch { source: Id(4) }).unwrap();
        assert_eq!(g.observe(A).state.life, [20, 19]);
        pair(&mut g);
        let Some(ResolutionPrompt::SearchLand { cards, .. }) = g.resolution_prompt(B).unwrap()
        else {
            panic!("fetch should resolve before Price of Progress");
        };
        assert_eq!(
            cards.iter().map(|card| card.id).collect::<Vec<_>>(),
            [Id(5), Id(6)]
        );
        assert!(g.resolution_prompt(A).is_err());
        g.act(
            B,
            &Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: choice },
            },
        )
        .unwrap();
        let view = g.observe(A);
        assert_eq!(view.stack.len(), 1);
        assert_eq!(view.stack[0].object, price);
        assert_eq!(view.state.life, [20, 19]);
        pair(&mut g);
        assert_eq!(g.observe(A).state.life, [20, 19 - damage]);
    }
}
#[test]
fn countering_price_prevents_all_its_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Counterspell", B, Zone::Hand),
        object("Tundra", B, Zone::Battlefield),
        object("Island", B, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    cast(&mut g);
    let target = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    for source in [Id(5), Id(6)] {
        g.act(
            B,
            &Action::TapLand {
                source,
                mana: Mana::Blue,
            },
        )
        .unwrap();
    }
    g.act(
        B,
        &Action::Cast {
            spell: Id(4),
            target: Target::Object(target),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 20]);
    assert!(g.observe(A).stack.is_empty());
}
