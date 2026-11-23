use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{Action, Game, Mana, Setup, SetupObject, SpellKind, Target},
};

#[test]
fn cast_trigger_deals_nontargeted_damage_after_its_source_leaves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let setup = Setup {
            active: actor,
            life: [20, 20],
            objects: [
                ("Guttersnipe", actor, Zone::Battlefield),
                ("Mountain", actor, Zone::Battlefield),
                ("Lightning Bolt", actor, Zone::Hand),
                ("Mountain", opponent, Zone::Battlefield),
                ("Lightning Bolt", opponent, Zone::Hand),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let tap = |source| Action::TapLand {
            source: Id(source),
            mana: Mana::Red,
        };
        let bolt = |spell, target| Action::Cast {
            spell: Id(spell),
            target,
            payment: [0, 0, 0, 1, 0, 0],
        };
        game.act(actor, &tap(2)).unwrap();
        game.act(actor, &bolt(3, Target::Player(opponent))).unwrap();
        let view = game.observe(actor);
        assert_eq!(view.stack.len(), 2);
        assert!(matches!(
            view.stack[1].kind,
            SpellKind::TriggeredAbility { source: Id(1), .. }
        ));
        game.act(actor, &Action::Pass).unwrap();

        game.act(opponent, &tap(4)).unwrap();
        game.act(opponent, &bolt(5, Target::Object(Id(1)))).unwrap();
        assert_eq!(game.observe(actor).stack.len(), 3);
        for expected_stack in [2, 1, 0] {
            let priority = game.observe(actor).state.priority;
            game.act(priority, &Action::Pass).unwrap();
            game.act(priority.opponent(), &Action::Pass).unwrap();
            let view = game.observe(actor);
            assert_eq!(view.stack.len(), expected_stack);
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Guttersnipe" && o.zone == Zone::Graveyard)
            );
            assert_eq!(view.state.life[actor.index()], 20);
            assert_eq!(
                view.state.life[opponent.index()],
                match expected_stack {
                    2 => 20,
                    1 => 18,
                    _ => 15,
                }
            );
        }
    }
}
