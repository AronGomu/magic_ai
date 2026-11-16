use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(owner: Player) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            object("Surgical Extraction", A, Zone::Hand),     // 1
            object("Lightning Bolt", owner, Zone::Graveyard), // 2
            object("Lightning Bolt", owner, Zone::Graveyard), // 3
            object("Lightning Bolt", owner, Zone::Hand),      // 4
            object("Lightning Bolt", owner, Zone::Library),   // 5
            object("Forest", owner, Zone::Hand),              // 6
            object("Forest", owner, Zone::Library),           // 7
            object("Lightning Bolt", owner.opponent(), Zone::Graveyard), // 8
            object("Island", owner, Zone::Library),           // 9
        ],
    }
}
fn cast(g: &mut Game<'_>, target: Id) {
    g.act(
        A,
        &Action::CastPaid {
            spell: Id(1),
            target: Target::Object(target),
            payment: CastPayment::Phyrexian {
                life_symbols: [0, 0, 1, 0, 0],
                payment: [0; 6],
            },
        },
    )
    .unwrap();
}
fn resolve(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn select(g: &mut Game<'_>, ids: &[u64]) -> Result<(), Error> {
    let choice = serde_json::from_value(serde_json::json!({"ExileNamed":{"cards":ids}})).unwrap();
    g.act(A, &Action::Resolve { choice })
}
fn prompt(g: &Game<'_>) -> serde_json::Value {
    let value = serde_json::to_value(g.resolution_prompt(A).unwrap().unwrap()).unwrap();
    value
        .get("SearchNameAndExile")
        .expect("private named-card search prompt")
        .clone()
}
fn count(g: &Game<'_>, owner: Player, zone: Zone, name: &str) -> usize {
    let view = g.observe(owner);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .filter(|o| o.owner == owner && o.zone == zone && o.card == name)
        .count()
}

#[test]
fn zero_partial_and_all_choices_do_not_force_target_or_graveyard_exile() {
    let defs = mtg_cards::turn_scenario_definitions();
    for chosen in [&[][..], &[4, 5][..], &[2, 3, 4, 5][..]] {
        let mut g = Game::with_turns_and_random(&defs, &setup(B), &[0, 0]).unwrap();
        cast(&mut g, Id(2));
        resolve(&mut g);
        assert_eq!(prompt(&g)["candidates"], serde_json::json!([2, 3, 4, 5]));
        assert_eq!(g.observe(A).stack.len(), 1);
        select(&mut g, chosen).unwrap();
        assert_eq!(count(&g, B, Zone::Exile, "Lightning Bolt"), chosen.len());
        assert_eq!(
            count(&g, B, Zone::Graveyard, "Lightning Bolt"),
            if chosen.len() == 4 { 0 } else { 2 }
        );
        assert_eq!(count(&g, A, Zone::Graveyard, "Lightning Bolt"), 1);
        assert_eq!(count(&g, B, Zone::Hand, "Forest"), 1);
        assert_eq!(count(&g, A, Zone::Graveyard, "Surgical Extraction"), 1);
        assert!(g.resolution_prompt(A).unwrap().is_none());
        assert!(g.observe(A).stack.is_empty());
    }
}

#[test]
fn searching_owner_zones_is_private_and_includes_nonmatching_cards() {
    let defs = mtg_cards::turn_scenario_definitions();
    for owner in [A, B] {
        let mut g = Game::with_turns_and_random(&defs, &setup(owner), &[0, 0]).unwrap();
        cast(&mut g, Id(2));
        resolve(&mut g);
        let p = prompt(&g);
        assert_eq!(p["player"], serde_json::to_value(owner).unwrap());
        assert_eq!(p["name"], "Lightning Bolt");
        assert_eq!(p["cards"].as_array().unwrap().len(), 7);
        assert!(
            p["cards"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["card"] == "Island")
        );
        assert_eq!(g.resolution_prompt(B), Err(Error::Priority));
        assert!(g.observe(A).revealed_hand.is_empty());
        assert!(g.observe(B).revealed_hand.is_empty());
        assert_eq!(g.act(B, &Action::Pass), Err(Error::PendingDecision));
        select(&mut g, &[2, 3, 4, 5]).unwrap();
        assert_eq!(count(&g, owner, Zone::Exile, "Lightning Bolt"), 4);
        assert_eq!(
            count(&g, owner.opponent(), Zone::Graveyard, "Lightning Bolt"),
            1
        );
    }
}

#[test]
fn basic_lands_are_illegal_but_nonbasic_lands_and_either_graveyard_are_legal() {
    let defs = mtg_cards::turn_scenario_definitions();
    let initial = Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            object("Surgical Extraction", A, Zone::Hand),
            object("Forest", B, Zone::Graveyard),
            object("Underground Sea", B, Zone::Graveyard),
            object("Lightning Bolt", A, Zone::Graveyard),
            object("Lightning Bolt", B, Zone::Exile),
            object("Lightning Bolt", B, Zone::Hand),
        ],
    };
    let mut g = Game::with_turns_and_random(&defs, &initial, &[]).unwrap();
    let p = g.cast_prompt(A, Id(1)).unwrap();
    assert_eq!(
        p.targets,
        vec![Target::Object(Id(3)), Target::Object(Id(4))]
    );
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::CastPaid {
                spell: Id(1),
                target: Target::Object(Id(2)),
                payment: CastPayment::Phyrexian {
                    life_symbols: [0, 0, 1, 0, 0],
                    payment: [0; 6]
                }
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot(), &before);
    cast(&mut g, Id(3));
    resolve(&mut g);
    select(&mut g, &[3]).unwrap();
    assert_eq!(count(&g, B, Zone::Exile, "Underground Sea"), 1);
}

#[test]
fn duplicate_wrong_name_wrong_owner_and_unknown_choices_are_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns_and_random(&defs, &setup(B), &[0, 0]).unwrap();
    cast(&mut g, Id(2));
    resolve(&mut g);
    let before = g.snapshot().clone();
    for ids in [&[2, 2][..], &[2, 6][..], &[2, 8][..], &[999][..]] {
        assert!(select(&mut g, ids).is_err());
        assert_eq!(g.snapshot(), &before);
    }
    select(&mut g, &[2]).unwrap();
    assert_eq!(count(&g, B, Zone::Exile, "Lightning Bolt"), 1);
    assert_eq!(count(&g, B, Zone::Graveyard, "Lightning Bolt"), 1);
}

#[test]
fn a_failed_shuffle_rolls_back_exile_and_keeps_the_choice_pending() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns_and_random(&defs, &setup(B), &[]).unwrap();
    cast(&mut g, Id(2));
    resolve(&mut g);
    let before = g.snapshot().clone();
    assert!(matches!(select(&mut g, &[2, 4]), Err(Error::Random(_))));
    assert_eq!(g.snapshot(), &before);
    assert_eq!(prompt(&g)["candidates"], serde_json::json!([2, 3, 4, 5]));
}

#[test]
fn a_removed_target_does_not_search_shuffle_or_follow_another_same_name_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut initial = setup(B);
    initial
        .objects
        .push(object("Surgical Extraction", B, Zone::Hand));
    let mut g = Game::with_turns_and_random(&defs, &initial, &[0, 0]).unwrap();
    cast(&mut g, Id(2));
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::CastPaid {
            spell: Id(10),
            target: Target::Object(Id(2)),
            payment: CastPayment::Phyrexian {
                life_symbols: [0, 0, 1, 0, 0],
                payment: [0; 6],
            },
        },
    )
    .unwrap();
    resolve(&mut g);
    g.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::ExileNamed { cards: vec![Id(2)] },
        },
    )
    .unwrap();
    resolve(&mut g); // The original target is gone; no second search or shuffle.
    assert!(g.resolution_prompt(A).unwrap().is_none());
    assert_eq!(count(&g, B, Zone::Exile, "Lightning Bolt"), 1);
    assert_eq!(count(&g, B, Zone::Graveyard, "Lightning Bolt"), 1);
    assert_eq!(count(&g, A, Zone::Graveyard, "Surgical Extraction"), 1);
    assert_eq!(count(&g, B, Zone::Graveyard, "Surgical Extraction"), 1);
}
