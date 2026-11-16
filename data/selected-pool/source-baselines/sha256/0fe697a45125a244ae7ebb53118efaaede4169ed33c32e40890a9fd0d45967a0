use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn setup(objects: &[(&str, mtg_core::Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: objects
            .iter()
            .map(|(card, owner, zone)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: *zone,
            })
            .collect(),
    }
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn activate(g: &mut Game<'_>, target: u64) -> Result<(), Error> {
    g.act(
        A,
        &Action::ActivateLand {
            source: Id(1),
            target: Target::Object(Id(target)),
        },
    )
}
#[test]
fn nonbasic_targets_include_duals_fetches_and_self_but_exclude_basics_and_other_zones() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = setup(&[
        ("Wasteland", A, Zone::Battlefield),
        ("Tundra", B, Zone::Battlefield),
        ("Flooded Strand", B, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
        ("Tundra", B, Zone::Hand),
        ("Wasteland", B, Zone::Graveyard),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    assert_eq!(
        g.activation_prompt(A, Id(1)).unwrap().targets,
        vec![
            Target::Object(Id(1)),
            Target::Object(Id(2)),
            Target::Object(Id(3))
        ]
    );
    let before = g.snapshot().clone();
    for target in [4, 5, 6, 999] {
        assert_eq!(activate(&mut g, target), Err(Error::Target));
        assert_eq!(g.snapshot(), &before);
    }
    assert_eq!(
        g.act(
            B,
            &Action::ActivateLand {
                source: Id(1),
                target: Target::Object(Id(2))
            }
        ),
        Err(Error::Priority)
    );
    assert_eq!(g.snapshot(), &before);
    activate(&mut g, 2).unwrap();
    let view = g.observe(A);
    assert_eq!(view.state.priority, A);
    assert_eq!(view.stack.len(), 1);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Wasteland" && o.zone == Zone::Graveyard && o.id != Id(1))
    );
    assert!(view.state.public_objects.iter().any(|o| o.id == Id(2)));
    assert!(
        view.state
            .public_objects
            .iter()
            .all(|o| o.id != view.stack[0].object)
    );
    passes(&mut g);
    let view = g.observe(A);
    assert!(view.stack.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Tundra" && o.zone == Zone::Graveyard && o.id != Id(2))
    );
}
#[test]
fn land_play_allows_immediate_colorless_mana_but_tapping_prevents_sacrifice_activation() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = setup(&[
        ("Wasteland", A, Zone::Hand),
        ("Tundra", B, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    assert_eq!(g.priority_prompt(A).unwrap().lands, vec![Id(1)]);
    g.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
    let land = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Wasteland")
        .unwrap()
        .id;
    assert!(
        g.priority_prompt(A)
            .unwrap()
            .targeted_ability_sources
            .contains(&land)
    );
    assert_eq!(
        g.mana_prompt(A, land).unwrap().choices,
        vec![Mana::Colorless]
    );
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::TapLand {
                source: land,
                mana: Mana::Blue
            }
        ),
        Err(Error::Choice)
    );
    assert_eq!(g.snapshot(), &before);
    g.act(
        A,
        &Action::TapLand {
            source: land,
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).mana[0], [0, 0, 0, 0, 0, 1]);
    assert!(g.observe(A).stack.is_empty());
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::ActivateLand {
                source: land,
                target: Target::Object(Id(2))
            }
        ),
        Err(Error::IllegalObject)
    );
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn targeting_self_is_legal_before_sacrifice_and_leaves_no_phantom_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(&[("Wasteland", A, Zone::Battlefield)])).unwrap();
    activate(&mut g, 1).unwrap();
    passes(&mut g);
    let view = g.observe(A);
    assert!(view.stack.is_empty());
    assert_eq!(view.state.public_objects.len(), 1);
    assert_eq!(view.state.public_objects[0].zone, Zone::Graveyard);
}
#[test]
fn targeted_fetch_can_be_sacrificed_in_response_and_fetched_land_is_a_different_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns_and_random(
        &defs,
        &setup(&[
            ("Wasteland", A, Zone::Battlefield),
            ("Flooded Strand", B, Zone::Battlefield),
            ("Tundra", B, Zone::Library),
        ]),
        &[],
    )
    .unwrap();
    activate(&mut g, 2).unwrap();
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::ActivateFetch { source: Id(2) }).unwrap();
    passes(&mut g);
    g.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::SearchLand { card: Some(Id(3)) },
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 1);
    passes(&mut g);
    let view = g.observe(A);
    assert!(view.stack.is_empty());
    assert_eq!(view.state.life, [20, 19]);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Tundra" && o.zone == Zone::Battlefield)
    );
}
#[test]
fn stifle_counters_targeted_ability_counterspell_does_not_and_sacrifice_is_not_refunded() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Wasteland", A, Zone::Battlefield),
            ("Tundra", B, Zone::Battlefield),
            ("Island", B, Zone::Battlefield),
            ("Island", B, Zone::Battlefield),
            ("Stifle", B, Zone::Hand),
            ("Counterspell", B, Zone::Hand),
        ]),
    )
    .unwrap();
    activate(&mut g, 2).unwrap();
    let ability = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    for id in [3, 4] {
        g.act(B, &Action::TapForMana { source: Id(id) }).unwrap();
    }
    assert!(g.cast_prompt(B, Id(6)).unwrap().targets.is_empty());
    assert_eq!(
        g.cast_prompt(B, Id(5)).unwrap().targets,
        vec![Target::Object(ability)]
    );
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            B,
            &Action::Cast {
                spell: Id(6),
                target: Target::Object(ability),
                payment: [0, 2, 0, 0, 0, 0]
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot(), &before);
    g.act(
        B,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(ability),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let view = g.observe(A);
    assert!(view.stack.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2) && o.zone == Zone::Battlefield)
    );
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .filter(|o| o.card == "Wasteland" && o.zone == Zone::Graveyard)
            .count(),
        1
    );
}
