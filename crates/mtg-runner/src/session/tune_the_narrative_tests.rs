use super::*;
use mtg_core::PlayerCounterKind::Energy;

#[test]
fn tune_the_narrative_draws_and_grants_energy_to_its_caster_off_turn() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("tune-the-narrative-{actor:?}"),
            opponent,
            [20; 2],
            vec![
                object("Tune the Narrative", actor, Hand),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Library),
                object("Forest", opponent, Library),
            ],
        );
        game.pass();
        game.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: [0, 1, 0, 0, 0, 0],
            },
            vec![use_mana(2, Mana::Blue)],
        ));
        assert!(game.view(actor).state.player_counters[actor.index()].is_empty());
        game.pair();
        let view = game.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(
            view.state.player_counters[actor.index()].get(&Energy),
            Some(&2)
        );
        assert!(!view.state.player_counters[opponent.index()].contains_key(&Energy));
        assert_eq!(view.state.library_sizes[actor.index()], 0);
        assert_eq!(view.state.library_sizes[opponent.index()], 1);
        assert!(
            view.state
                .own_hand
                .iter()
                .any(|card| card.card == "Mountain")
        );
        game.replay_to("TUNE_THE_NARRATIVE_EVIDENCE_DIR");
    }
}
