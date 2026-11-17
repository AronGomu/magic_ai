use mtg_core::{
    ObjectId, Player, Zone,
    game::{Action, Error, Game, Setup, SetupObject, Target},
};
fn entry(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn resolve(game: &mut Game<'_>, land: u64, spell: u64, target: Target) {
    game.act(
        Player::One,
        &Action::TapForMana {
            source: ObjectId(land),
        },
    )
    .unwrap();
    game.act(
        Player::One,
        &Action::Cast {
            spell: ObjectId(spell),
            target,
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    game.act(Player::One, &Action::Pass).unwrap();
    game.act(Player::Two, &Action::Pass).unwrap();
}
#[test]
fn damage_marks_persist_and_second_spell_kills_creature() {
    let defs = mtg_cards::damage_scenario_definitions();
    let setup = Setup {
        active: Player::One,
        life: [20, 20],
        objects: vec![
            entry("Mountain", Player::One, Zone::Battlefield),
            entry("Lightning Bolt", Player::One, Zone::Hand),
            entry("Mountain", Player::One, Zone::Battlefield),
            entry("Lightning Bolt", Player::One, Zone::Hand),
            entry("Craw Wurm", Player::Two, Zone::Battlefield),
        ],
    };
    let mut game = Game::new(&defs, &setup).unwrap();
    resolve(&mut game, 1, 2, Target::Object(ObjectId(5)));
    assert_eq!(game.observe(Player::One).creatures[0].damage, 3);
    resolve(&mut game, 3, 4, Target::Object(ObjectId(5)));
    assert!(game.observe(Player::One).creatures.is_empty());
    assert!(
        game.observe(Player::One)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Craw Wurm" && o.zone == Zone::Graveyard && o.id != ObjectId(5))
    );
}
#[test]
fn tarmogoyf_grows_before_state_based_actions() {
    let defs = mtg_cards::damage_scenario_definitions();
    let setup = Setup {
        active: Player::One,
        life: [20, 20],
        objects: vec![
            entry("Mountain", Player::One, Zone::Battlefield),
            entry("Lightning Bolt", Player::One, Zone::Hand),
            entry("Forest", Player::Two, Zone::Graveyard),
            entry("Clear a Path", Player::Two, Zone::Graveyard),
            entry("Tarmogoyf", Player::Two, Zone::Battlefield),
        ],
    };
    let mut game = Game::new(&defs, &setup).unwrap();
    assert_eq!(
        (
            game.observe(Player::One).creatures[0].power,
            game.observe(Player::One).creatures[0].toughness
        ),
        (2, 3)
    );
    resolve(&mut game, 1, 2, Target::Object(ObjectId(5)));
    let creature = &game.observe(Player::One).creatures[0];
    assert_eq!(
        (creature.power, creature.toughness, creature.damage),
        (3, 4, 3)
    );
}
#[test]
fn illegal_land_target_does_not_spend_mana() {
    let defs = mtg_cards::damage_scenario_definitions();
    let setup = Setup {
        active: Player::One,
        life: [20, 20],
        objects: vec![
            entry("Mountain", Player::One, Zone::Battlefield),
            entry("Lightning Bolt", Player::One, Zone::Hand),
        ],
    };
    let mut game = Game::new(&defs, &setup).unwrap();
    game.act(
        Player::One,
        &Action::TapForMana {
            source: ObjectId(1),
        },
    )
    .unwrap();
    let before = game.snapshot().clone();
    assert_eq!(
        game.act(
            Player::One,
            &Action::Cast {
                spell: ObjectId(2),
                target: Target::Object(ObjectId(1)),
                payment: [0, 0, 0, 1, 0, 0]
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(game.snapshot(), &before);
}
#[test]
fn dead_target_is_not_reacquired_in_graveyard() {
    let defs = mtg_cards::damage_scenario_definitions();
    let setup = Setup {
        active: Player::One,
        life: [20, 20],
        objects: vec![
            entry("Mountain", Player::One, Zone::Battlefield),
            entry("Lightning Bolt", Player::One, Zone::Hand),
            entry("Mountain", Player::Two, Zone::Battlefield),
            entry("Lightning Bolt", Player::Two, Zone::Hand),
            entry("Sejiri Merfolk", Player::Two, Zone::Battlefield),
        ],
    };
    let mut game = Game::new(&defs, &setup).unwrap();
    for (actor, land, spell) in [(Player::One, 1, 2), (Player::Two, 3, 4)] {
        game.act(
            actor,
            &Action::TapForMana {
                source: ObjectId(land),
            },
        )
        .unwrap();
        game.act(
            actor,
            &Action::Cast {
                spell: ObjectId(spell),
                target: Target::Object(ObjectId(5)),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        game.act(actor, &Action::Pass).unwrap();
    }
    game.act(Player::One, &Action::Pass).unwrap();
    assert!(game.observe(Player::One).creatures.is_empty());
    assert_eq!(game.observe(Player::One).stack.len(), 1);
    game.act(Player::One, &Action::Pass).unwrap();
    game.act(Player::Two, &Action::Pass).unwrap();
    assert!(game.observe(Player::One).stack.is_empty());
    assert_eq!(
        game.observe(Player::One)
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Graveyard)
            .count(),
        3
    );
}
#[test]
fn target_prompt_lists_both_players_and_only_live_battlefield_creatures() {
    let defs = mtg_cards::damage_scenario_definitions();
    let setup = Setup {
        active: Player::One,
        life: [20, 20],
        objects: vec![
            entry("Mountain", Player::One, Zone::Battlefield),
            entry("Lightning Bolt", Player::One, Zone::Hand),
            entry("Craw Wurm", Player::Two, Zone::Battlefield),
            entry("Sejiri Merfolk", Player::Two, Zone::Graveyard),
            entry("Tarmogoyf", Player::Two, Zone::Hand),
        ],
    };
    let mut game = Game::new(&defs, &setup).unwrap();
    game.act(
        Player::One,
        &Action::TapForMana {
            source: ObjectId(1),
        },
    )
    .unwrap();
    let prompt = game.cast_prompt(Player::One, ObjectId(2)).unwrap();
    assert_eq!(
        prompt.targets,
        vec![
            Target::Player(Player::One),
            Target::Player(Player::Two),
            Target::Object(ObjectId(3))
        ]
    );
    // Every advertised target must be accepted from the same decision state.
    for target in prompt.targets {
        let mut candidate = Game::new(&defs, &setup).unwrap();
        candidate
            .act(
                Player::One,
                &Action::TapForMana {
                    source: ObjectId(1),
                },
            )
            .unwrap();
        candidate
            .act(
                Player::One,
                &Action::Cast {
                    spell: ObjectId(2),
                    target,
                    payment: prompt.cost.required,
                },
            )
            .unwrap();
    }
}
