//! Seeded admitted host coverage. No private Session checkpoint construction.
#[path = "common/m03b_host.rs"]
mod fixture;
use mtg_core::{Player, game::*};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
use mtg_runner::matches;

#[test]
fn seeded_siege_both_seats_reject_atomically_and_export_identical_complete_matches() {
    for human in [Player::One, Player::Two] {
        let ordinary = fixture::session_record(human, false);
        let perturbed = fixture::session_record(human, true);
        assert_eq!(
            serde_json::to_vec(&ordinary).unwrap(),
            serde_json::to_vec(&perturbed).unwrap()
        );
        assert_eq!(
            serde_json::to_vec(&ordinary).unwrap(),
            serde_json::to_vec(fixture::reference(human)).unwrap()
        );
        let coverage = fixture::coverage(&ordinary, human);
        assert!(
            coverage.cast > 0
                && coverage.paid_cast > 0
                && coverage.decline > 0
                && coverage.mana > 0
                && coverage.taxed > 0
        );
        // Reconstruct from the actual recorded seeded opening, then invoke the
        // normal bot host at each reached Siege boundary. No injected snapshot.
        let defs = fixture::definitions();
        let mut tested = 0;
        for event in &ordinary.events {
            let matches::Event::Game(record) = event else {
                continue;
            };
            let mut game = Game::start(&defs, record.case.opening.as_ref().unwrap()).unwrap();
            for (i, decision) in record.case.decisions.iter().enumerate() {
                if let Some(prompt) = &record.checkpoints[i].siege_cast_prompt {
                    tested += 1;
                    let before = game.snapshot().clone();
                    for remaining in [0, 1, 1024] {
                        let error = mtg_runner::policy_step(
                            &mut game,
                            &mut ControlledPolicy::new(&defs),
                            &mut WorkBudget { remaining },
                        )
                        .unwrap_err();
                        assert_eq!(
                            error, "policy work budget exhausted",
                            "exhaustion must error, not decline"
                        );
                        assert_eq!(game.snapshot(), &before);
                    }
                    let selected = mtg_runner::choose_decision(
                        &game,
                        &mut ControlledPolicy::new(&defs),
                        &mut WorkBudget { remaining: 100000 },
                    )
                    .unwrap();
                    assert_eq!(game.snapshot(), &before);
                    assert_eq!(selected.actor, prompt.actor);
                    assert!(matches!(
                        selected.action,
                        Action::ResolveSiege { .. }
                            | Action::Resolve {
                                choice: ResolutionChoice::TapMana { .. }
                            }
                    ));
                    // Independent same-prefix engine proves that the actual
                    // chosen bot action applies, without replacing human decline.
                    let mut bot =
                        Game::start(&defs, record.case.opening.as_ref().unwrap()).unwrap();
                    for prior in &record.case.decisions[..i] {
                        bot.act(prior.actor, &prior.action).unwrap();
                    }
                    let applied = mtg_runner::policy_step(
                        &mut bot,
                        &mut ControlledPolicy::new(&defs),
                        &mut WorkBudget { remaining: 100000 },
                    )
                    .unwrap();
                    assert_eq!(applied, selected);
                    assert_ne!(bot.snapshot(), &before);
                }
                game.act(decision.actor, &decision.action).unwrap();
                assert_eq!(
                    [game.observe(Player::One), game.observe(Player::Two)],
                    record.checkpoints[i + 1].observations
                );
            }
        }
        assert!(tested > 0);
    }
}
