use mtg_core::{ObjectId, Player, Zone, game::*};
#[test]
fn every_original_dual_offers_exactly_its_intrinsic_colors_and_taps_once() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, colors) in [
        ("Volcanic Island", [Mana::Blue, Mana::Red]),
        ("Tundra", [Mana::White, Mana::Blue]),
        ("Underground Sea", [Mana::Blue, Mana::Black]),
        ("Tropical Island", [Mana::Blue, Mana::Green]),
        ("Badlands", [Mana::Black, Mana::Red]),
        ("Taiga", [Mana::Red, Mana::Green]),
        ("Plateau", [Mana::White, Mana::Red]),
        ("Savannah", [Mana::White, Mana::Green]),
        ("Scrubland", [Mana::White, Mana::Black]),
        ("Bayou", [Mana::Black, Mana::Green]),
    ] {
        for chosen in colors {
            let mut game = Game::with_turns(
                &defs,
                &Setup {
                    active: Player::One,
                    life: [20, 20],
                    objects: vec![SetupObject {
                        card: name.into(),
                        owner: Player::One,
                        zone: Zone::Hand,
                    }],
                },
            )
            .unwrap();
            assert_eq!(
                game.priority_prompt(Player::One).unwrap().lands,
                vec![ObjectId(1)]
            );
            game.act(Player::One, &Action::PlayLand { land: ObjectId(1) })
                .unwrap();
            let prompt = game.priority_prompt(Player::One).unwrap();
            assert_eq!(prompt.mana_sources, vec![ObjectId(2)]);
            assert_eq!(
                game.mana_prompt(Player::One, ObjectId(2)).unwrap().choices,
                colors
            );
            let before = game.snapshot().clone();
            assert!(
                game.act(
                    Player::One,
                    &Action::TapLand {
                        source: ObjectId(2),
                        mana: Mana::Colorless
                    }
                )
                .is_err()
            );
            assert_eq!(game.snapshot(), &before);
            game.act(
                Player::One,
                &Action::TapLand {
                    source: ObjectId(2),
                    mana: chosen,
                },
            )
            .unwrap();
            assert_eq!(game.observe(Player::One).mana[0].iter().sum::<u16>(), 1);
            assert!(
                game.priority_prompt(Player::One)
                    .unwrap()
                    .mana_sources
                    .is_empty()
            );
            let before = game.snapshot().clone();
            assert!(
                game.act(
                    Player::One,
                    &Action::TapLand {
                        source: ObjectId(2),
                        mana: chosen
                    }
                )
                .is_err()
            );
            assert_eq!(game.snapshot(), &before);
        }
    }
}
#[test]
fn dual_mana_pays_cantrip_and_does_not_use_the_stack() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: Player::One,
            life: [20, 20],
            objects: vec![
                SetupObject {
                    card: "Volcanic Island".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Brainstorm".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
            ],
        },
    )
    .unwrap();
    g.act(
        Player::One,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Blue,
        },
    )
    .unwrap();
    assert!(g.observe(Player::One).stack.is_empty());
    assert_eq!(g.decision_actor(), Some(Player::One));
    assert_eq!(
        g.priority_prompt(Player::One).unwrap().untargeted_spells,
        vec![ObjectId(2)]
    );
    g.act(
        Player::One,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    assert_eq!(g.observe(Player::One).stack.len(), 1);
}
