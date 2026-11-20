use mtg_core::game::*;
#[path = "common/devour.rs"]
mod scenarios;

#[test]
fn devour_cases_repeat_replay_and_reject_choice_counter_and_actor_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 8);
    for case in cases {
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        if let Some(i) = record
            .checkpoints
            .iter()
            .position(|c| matches!(c.resolution_prompt, Some(ResolutionPrompt::Devour(_))))
        {
            for change in 0..3 {
                let mut bad = record.clone();
                let Some(ResolutionPrompt::Devour(p)) = &mut bad.checkpoints[i].resolution_prompt
                else {
                    unreachable!()
                };
                match change {
                    0 => p.actor = p.actor.opponent(),
                    1 => p.multiplier += 1,
                    _ => {
                        p.candidates.pop();
                    }
                }
                assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
            }
            let mut bad = record.clone();
            let d = bad
                .case
                .decisions
                .iter_mut()
                .find(|d| {
                    matches!(
                        d.action,
                        Action::Resolve {
                            choice: ResolutionChoice::Devour { .. }
                        }
                    )
                })
                .unwrap();
            d.actor = d.actor.opponent();
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        for seat in 0..2 {
            let mut bad = record.clone();
            let cp = bad.checkpoints.last_mut().unwrap();
            cp.observations[seat].state.life[0] += 1;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
    }
}

#[test]
fn policy_declines_devour_with_public_prompt_and_bounded_work() {
    use mtg_policy::{
        WorkBudget,
        controlled::{Choice, ControlledPolicy, Prompt},
    };
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs)
        .into_iter()
        .filter(|c| matches!(c.name.as_str(), "zulaportDevoured" | "devourFlash"))
    {
        let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
        let mut found = false;
        for decision in case.decisions {
            if matches!(
                decision.action,
                Action::Resolve {
                    choice: ResolutionChoice::Devour { .. }
                }
            ) {
                let actor = decision.actor;
                let prompt = game.resolution_prompt(actor).unwrap().unwrap();
                let mut policy = ControlledPolicy::new(&defs);
                assert!(
                    policy
                        .choose(
                            &game.observe(actor.opponent()),
                            Prompt::Resolution(&prompt),
                            &mut WorkBudget { remaining: 100 }
                        )
                        .is_err()
                );
                assert!(
                    policy
                        .choose(
                            &game.observe(actor),
                            Prompt::Resolution(&prompt),
                            &mut WorkBudget { remaining: 0 }
                        )
                        .is_err()
                );
                let mut budget = WorkBudget { remaining: 10 };
                let choice = policy
                    .choose(
                        &game.observe(actor),
                        Prompt::Resolution(&prompt),
                        &mut budget,
                    )
                    .unwrap();
                assert_eq!(
                    choice,
                    Choice::Action(Action::Resolve {
                        choice: ResolutionChoice::Devour { creatures: vec![] }
                    })
                );
                assert!(budget.remaining < 10);
                let Choice::Action(action) = choice else {
                    panic!("not a game action")
                };
                game.act(actor, &action).unwrap();
                found = true;
                break;
            }
            game.act(decision.actor, &decision.action).unwrap();
        }
        assert!(found);
    }
}

#[test]
fn devour_catalogue_delta_preserves_all_previous_definitions() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.remove("Boseiju, Who Endures").unwrap();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    assert_eq!(defs.death_watchers("Zulaport Cutthroat").len(), 1);
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "6258df3d7ad4d1fa16ea5b25d6124007d3ceadc0875049a8ce211cd4b7673540"
    );
}
