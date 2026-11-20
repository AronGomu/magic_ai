use mtg_core::{PlayerCounterKind::Rad, game::*};
#[path = "common/radiation.rs"]
mod scenarios;

#[test]
fn radiation_cases_replay_and_reject_public_counter_and_source_less_trigger_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 8);
    let mut triggers = 0;
    for case in cases {
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        let i = record
            .checkpoints
            .iter()
            .position(|c| c.observations[0].state.player_counters[1].contains_key(&Rad))
            .unwrap();
        for seat in 0..2 {
            let mut corrupt = record.clone();
            *corrupt.checkpoints[i].observations[seat]
                .state
                .player_counters[1]
                .get_mut(&Rad)
                .unwrap() += 1;
            assert!(mtg_replay::rules::verify(&corrupt, &defs).is_err());
        }
        if let Some((i, j)) = record.checkpoints.iter().enumerate().find_map(|(i, c)| {
            c.observations[0]
                .stack
                .iter()
                .position(|t| matches!(t.kind, SpellKind::PlayerTrigger { .. }))
                .map(|j| (i, j))
        }) {
            triggers += 1;
            let mut corrupt = record.clone();
            let trigger = &mut corrupt.checkpoints[i].observations[0].stack[j];
            trigger.controller = trigger.controller.opponent();
            assert!(mtg_replay::rules::verify(&corrupt, &defs).is_err());
        }
    }
    assert_eq!(triggers, 7);
}

#[test]
fn radiation_metadata_is_the_only_catalogue_delta() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.remove("Boseiju, Who Endures").unwrap();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    for name in ["Glowing One", "Infesting Radroach"] {
        assert_eq!(defs.combat_damage_player_abilities(name).len(), 1);
        defs.set_combat_damage_player_abilities(name, vec![])
            .unwrap();
    }
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "317015d0ed33e13a10be1e02529c625b466c78c02cab4f1a6e3b830bbfdc99b8"
    );
}

#[test]
fn policy_targets_sourceless_radiation_using_public_observation() {
    use mtg_policy::{
        WorkBudget,
        controlled::{Choice, ControlledPolicy, Prompt},
    };
    let defs = mtg_cards::turn_scenario_definitions();
    let case = scenarios::cases(&defs)
        .into_iter()
        .find(|c| c.name == "radiationStifled")
        .unwrap();
    let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    for decision in case.decisions {
        if let Action::Cast { spell, .. } = decision.action {
            let prompt = game.cast_prompt(decision.actor, spell).unwrap();
            let chosen = policy
                .choose(
                    &game.observe(decision.actor),
                    Prompt::TargetedCast(&prompt),
                    &mut WorkBudget { remaining: 1000 },
                )
                .unwrap();
            assert_eq!(chosen, Choice::Action(decision.action));
            return;
        }
        game.act(decision.actor, &decision.action).unwrap();
    }
    panic!("no Stifle decision");
}
