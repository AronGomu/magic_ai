//! Authored full-card tests, never original-method translations.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId as Id, Player, Zone, game::*};
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let actor = g.decision_actor().unwrap();
        g.act(actor, &Action::Pass).unwrap();
    }
}
#[test]
fn veil_resolution_color_matrix_and_unconditional_shared_effects() {
    for (cost, draw) in [
        ([0, 1, 0, 0, 0, 0], true),
        ([0, 0, 1, 0, 0, 0], true),
        ([0, 1, 1, 0, 0, 0], true),
        ([0, 0, 0, 1, 0, 0], false),
        ([0, 0, 0, 0, 1, 0], false),
        ([0; 6], false),
    ] {
        for after_veil in [false, true] {
            let mut defs = mtg_cards::turn_scenario_definitions();
            defs.insert(
                "probe".into(),
                Definition::Spell {
                    cost: ManaCost {
                        required: cost,
                        ..Default::default()
                    },
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            );
            let mut g = Game::with_turns(
                &defs,
                &Setup {
                    active: A,
                    life: [20, 20],
                    objects: vec![
                        object("Veil of Summer", A, Zone::Hand),
                        object("Forest", A, Zone::Battlefield),
                        object("probe", B, Zone::Hand),
                        object("Island", B, Zone::Battlefield),
                        object("Swamp", B, Zone::Battlefield),
                        object("Mountain", B, Zone::Battlefield),
                        object("Forest", B, Zone::Battlefield),
                        object("Forest", A, Zone::Library),
                    ],
                },
            )
            .unwrap();
            if after_veil {
                cast_veil(&mut g);
            }
            g.act(A, &Action::Pass).unwrap();
            for (i, id) in [(1, 4), (2, 5), (3, 6), (4, 7)] {
                if cost[i] > 0 {
                    g.act(B, &Action::TapForMana { source: Id(id) }).unwrap();
                }
            }
            g.act(
                B,
                &Action::CastSpell {
                    spell: Id(3),
                    payment: cost,
                },
            )
            .unwrap();
            if after_veil {
                passes(&mut g); // resolve probe above Veil
            } else {
                g.act(B, &Action::Pass).unwrap();
                cast_veil(&mut g); // probe still on stack
            }
            passes(&mut g);
            let v = g.observe(A);
            assert_eq!(v.uncounterable_players, [A].into());
            assert_eq!(v.targeting_restrictions.len(), 4); // player + Forest, two abilities
            assert_eq!(
                v.state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == Zone::Library)
                    .count(),
                0
            );
            // Library cards are private: inspect only own hand and public counts.
            assert_eq!(v.state.own_hand.len(), usize::from(draw));
            assert_eq!(v.cast_colors_this_turn, g.observe(B).cast_colors_this_turn);
            assert_eq!(v.cast_colors_this_turn[B.index()], defs["probe"].colors());
        }
    }
}
fn cast_veil(g: &mut Game<'_>) {
    g.act(A, &Action::TapForMana { source: Id(2) }).unwrap();
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::CastSpell {
                spell: Id(1),
                payment: [0; 6]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before); // failed payment preserves history and all state
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 0, 0, 0, 1, 0],
        },
    )
    .unwrap();
    assert!(g.observe(A).uncounterable_players.is_empty());
}

#[test]
fn veil_can_be_countered_before_any_of_its_effects_resolve() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                object("Veil of Summer", A, Zone::Hand),
                object("Forest", A, Zone::Battlefield),
                object("Counterspell", B, Zone::Hand),
                object("Island", B, Zone::Battlefield),
                object("Island", B, Zone::Battlefield),
                object("Forest", A, Zone::Library),
            ],
        },
    )
    .unwrap();
    cast_veil(&mut g);
    let veil = g.observe(A).stack.last().unwrap().object;
    g.act(A, &Action::Pass).unwrap();
    for id in [4, 5] {
        g.act(B, &Action::TapForMana { source: Id(id) }).unwrap();
    }
    g.act(
        B,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(veil),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let v = g.observe(A);
    assert!(v.stack.is_empty());
    assert!(v.uncounterable_players.is_empty());
    assert!(v.targeting_restrictions.is_empty());
    assert_eq!(v.state.library_sizes[0], 1);
    assert_eq!(v.cast_colors_this_turn[B.index()], [Color::Blue].into());
}
