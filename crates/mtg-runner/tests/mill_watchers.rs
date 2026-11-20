use mtg_core::{Player, Zone, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
#[path = "common/mill_watchers.rs"]
mod scenarios;

#[test]
fn mill_cases_replay_exactly_and_reject_tampered_choices_and_prompts() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 8);
    let mut checked = 0;
    for case in cases {
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        if let Some(i) = record.checkpoints.iter().position(|c| {
            matches!(
                c.resolution_prompt,
                Some(ResolutionPrompt::ReturnSourceToHand { .. })
            )
        }) {
            checked += 1;
            let mut corrupt = record.clone();
            if let Some(ResolutionPrompt::ReturnSourceToHand { actor, .. }) =
                &mut corrupt.checkpoints[i].resolution_prompt
            {
                *actor = actor.opponent();
            }
            assert!(mtg_replay::rules::verify(&corrupt, &defs).is_err());
            let mut corrupt = record.clone();
            let Action::Resolve {
                choice: ResolutionChoice::ReturnSourceToHand { return_card },
            } = &mut corrupt.case.decisions[i].action
            else {
                panic!("missing choice")
            };
            *return_card = !*return_card;
            assert!(mtg_replay::rules::verify(&corrupt, &defs).is_err());
        }
    }
    assert_eq!(checked, 3);
}

#[test]
fn policy_can_accept_optional_return_using_only_its_own_observation() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case = scenarios::cases(&defs)
        .into_iter()
        .find(|c| c.name == "radroachMillOpponent")
        .unwrap();
    let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let mut checked = 0;
    for d in case.decisions {
        if matches!(
            d.action,
            Action::Resolve {
                choice: ResolutionChoice::ReturnSourceToHand { .. }
            }
        ) {
            let prompt = g.resolution_prompt(d.actor).unwrap().unwrap();
            assert!(
                policy
                    .choose(
                        &g.observe(d.actor),
                        Prompt::Resolution(&prompt),
                        &mut WorkBudget { remaining: 0 }
                    )
                    .is_err()
            );
            assert!(
                policy
                    .choose(
                        &g.observe(d.actor.opponent()),
                        Prompt::Resolution(&prompt),
                        &mut WorkBudget { remaining: 20 }
                    )
                    .is_err()
            );
            let Choice::Action(action) = policy
                .choose(
                    &g.observe(d.actor),
                    Prompt::Resolution(&prompt),
                    &mut WorkBudget { remaining: 20 },
                )
                .unwrap()
            else {
                panic!("not action")
            };
            assert_eq!(action, d.action);
            checked += 1;
        }
        g.act(d.actor, &d.action).unwrap();
    }
    assert_eq!(checked, 1);
}

#[test]
fn mill_catalogue_delta_preserves_every_old_definition() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.remove("Boseiju, Who Endures").unwrap();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    assert_eq!(defs["Glowing One"].mana_value(), 3);
    assert_eq!(defs["Infesting Radroach"].colors(), [Color::Black].into());
    assert_eq!(defs["Goblin Piker"].mana_value(), 2);
    assert_eq!(
        defs.creature_subtypes("Infesting Radroach"),
        ["Insect".into(), "Mutant".into()].into()
    );
    for name in ["Glowing One", "Infesting Radroach", "Goblin Piker"] {
        defs.remove(name).unwrap();
    }
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "1984989b9e8b0104138880e13cda400f13a74b5b10b97e5b6656d2efd6af7000"
    );
}

#[test]
fn infesting_radroach_cannot_block_even_with_flying() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: Player::One,
            life: [20; 2],
            objects: [
                ("Infesting Radroach", Player::One),
                ("Infesting Radroach", Player::Two),
                ("Balduvian Bears", Player::Two),
            ]
            .into_iter()
            .map(|(card, owner)| SetupObject {
                card: card.into(),
                owner,
                zone: Zone::Battlefield,
            })
            .collect(),
        },
    )
    .unwrap();
    for _ in 0..30 {
        let actor = g.decision_actor().unwrap();
        match g.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(p)) => g
                .act(
                    actor,
                    &Action::DeclareAttackers {
                        attackers: p.candidates,
                    },
                )
                .unwrap(),
            Some(TurnPrompt::Blockers(p)) => {
                assert!(p.legal_pairs.is_empty());
                return;
            }
            None => g.act(actor, &Action::Pass).unwrap(),
            _ => panic!("wrong step"),
        }
    }
    panic!("no blocking step");
}
