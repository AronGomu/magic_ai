use mtg_core::{
    ObjectId as Id, Player,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
const DOG: &str = "Isamaru, Hound of Konda";
fn setup(cards: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: cards
            .iter()
            .map(|(card, owner, zone)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: *zone,
            })
            .collect(),
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn bounce(g: &mut Game<'_>, source: u64, target: u64) {
    g.act(
        A,
        &Action::ActivateLand {
            source: Id(source),
            target: Target::Object(Id(target)),
        },
    )
    .unwrap();
}
#[test]
fn karakas_mana_and_legendary_metadata_are_distinct_from_basic_land_types() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs.is_legendary("Karakas"));
    assert!(defs["Karakas"].is_nonbasic_land());
    assert_eq!(defs["Karakas"].card_types(), [CardType::Land].into());
    assert!(defs["Karakas"].colors().is_empty());
    let mut g = Game::with_turns(&defs, &setup(&[("Karakas", A, Zone::Hand)])).unwrap();
    g.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
    let source = g.observe(A).state.public_objects[0].id;
    assert_eq!(g.mana_prompt(A, source).unwrap().choices, vec![Mana::White]);
    g.act(
        A,
        &Action::TapLand {
            source,
            mana: Mana::White,
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).mana[0], [1, 0, 0, 0, 0, 0]);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.mana_prompt(A, source).is_err());
}
#[test]
fn bounce_targets_either_controllers_legendary_creature_only_and_cost_is_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            (DOG, A, Zone::Battlefield),
            (DOG, B, Zone::Battlefield),
            ("Grizzly Bears", B, Zone::Battlefield),
            (DOG, B, Zone::Graveyard),
        ]),
    )
    .unwrap();
    assert_eq!(
        g.activation_prompt(A, Id(1)).unwrap().targets,
        vec![Target::Object(Id(2)), Target::Object(Id(3))]
    );
    let before = g.snapshot().clone();
    for target in [
        Target::Object(Id(1)),
        Target::Object(Id(4)),
        Target::Object(Id(5)),
        Target::Player(B),
    ] {
        assert_eq!(
            g.act(
                A,
                &Action::ActivateLand {
                    source: Id(1),
                    target
                }
            ),
            Err(Error::Target)
        );
        assert_eq!(g.snapshot(), &before);
    }
    bounce(&mut g, 1, 3);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(1) && o.tapped && o.zone == Zone::Battlefield)
    );
    assert_eq!(g.observe(A).stack.len(), 1);
    assert!(g.activation_prompt(A, Id(1)).is_err());
    assert_eq!(g.observe(A).state.hand_sizes, [0, 0]);
    pair(&mut g);
    assert_eq!(g.observe(B).state.own_hand[0].card, DOG);
    assert_ne!(g.observe(B).state.own_hand[0].id, Id(3));
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2))
    );
}
#[test]
fn bounce_of_own_creature_returns_to_hand_without_drawing() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            (DOG, A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    bounce(&mut g, 1, 2);
    pair(&mut g);
    assert_eq!(g.observe(A).state.own_hand.len(), 1);
    assert_eq!(g.observe(A).progress, Progress::Active);
}
#[test]
fn removing_karakas_does_not_remove_its_bounce_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            (DOG, B, Zone::Battlefield),
            ("Wasteland", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    bounce(&mut g, 1, 2);
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::ActivateLand {
            source: Id(3),
            target: Target::Object(Id(1)),
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).stack.len(), 1);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Karakas" && o.zone == Zone::Graveyard)
    );
    pair(&mut g);
    assert_eq!(g.observe(B).state.hand_sizes, [0, 1]);
}
#[test]
fn bounced_target_leaving_before_resolution_makes_ability_fail() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            (DOG, B, Zone::Battlefield),
            ("Swords to Plowshares", B, Zone::Hand),
            ("Plains", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    bounce(&mut g, 1, 2);
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(4) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(Id(2)),
            payment: [1, 0, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).state.hand_sizes, [0, 0]);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == DOG && o.zone == Zone::Exile)
    );
}
#[test]
fn stifle_counters_bounce_without_refunding_tap_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            (DOG, B, Zone::Battlefield),
            ("Stifle", B, Zone::Hand),
            ("Island", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    bounce(&mut g, 1, 2);
    let ability = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(4) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(ability),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(1) && o.tapped)
    );
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2) && o.zone == Zone::Battlefield)
    );
}
#[test]
fn second_karakas_requires_choice_before_any_priority_action() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            ("Karakas", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(
        A,
        &Action::TapLand {
            source: Id(1),
            mana: Mana::White,
        },
    )
    .unwrap();
    g.act(A, &Action::PlayLand { land: Id(2) }).unwrap();
    let p = g.legend_prompt(A).unwrap().unwrap();
    assert_eq!(p.candidates, vec![Id(1), Id(3)]);
    let before = g.snapshot().clone();
    for (actor, action) in [
        (B, Action::KeepLegend { object: Id(3) }),
        (A, Action::KeepLegend { object: Id(2) }),
        (A, Action::Pass),
        (
            A,
            Action::TapLand {
                source: Id(3),
                mana: Mana::White,
            },
        ),
    ] {
        assert!(g.act(actor, &action).is_err());
        assert_eq!(g.snapshot(), &before);
    }
    g.act(A, &Action::KeepLegend { object: Id(3) }).unwrap();
    assert!(g.legend_prompt(A).unwrap().is_none());
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Karakas" && o.id != Id(1) && o.zone == Zone::Graveyard)
    );
    g.act(
        A,
        &Action::TapLand {
            source: Id(3),
            mana: Mana::White,
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).mana[0][0], 2);
}

#[test]
fn bounce_returns_a_stolen_legend_to_its_owner() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", A, Zone::Battlefield),
            (DOG, B, Zone::Battlefield),
            ("Gilded Drake", A, Zone::Hand),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    for source in [Id(4), Id(5)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastCreature {
            spell: Id(3),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    let trigger = g.trigger_target_prompt(A).unwrap().unwrap().ability.object;
    g.act(
        A,
        &Action::ChooseTriggerTarget {
            ability: trigger,
            target: Some(Target::Object(Id(2))),
        },
    )
    .unwrap();
    pair(&mut g);
    let dog = g
        .observe(A)
        .state
        .public_objects
        .into_iter()
        .find(|o| o.id == Id(2))
        .unwrap();
    assert_eq!((dog.owner, dog.controller), (B, A));
    bounce(&mut g, 1, 2);
    pair(&mut g);
    assert_eq!(g.observe(A).state.hand_sizes, [0, 1]);
    assert_eq!(g.observe(B).state.own_hand[0].card, DOG);
}
