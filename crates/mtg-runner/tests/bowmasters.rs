#[path = "common/bowmasters.rs"]
mod scenarios;
use mtg_core::{CounterKind, Player, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
use mtg_replay::rules::{self, Case};

#[test]
fn local_bowmasters_cases_replay_and_reject_counter_subtype_and_choice_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 10);
    for case in cases {
        let saved: Case = serde_json::from_slice(
            &std::fs::read(root.join(format!("fixtures/bowmasters/{}.json", case.name))).unwrap(),
        )
        .unwrap();
        assert_eq!(case, saved);
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        if let Some(index) = record.checkpoints.iter().position(|c| {
            c.observations[0]
                .state
                .public_objects
                .iter()
                .any(|o| !o.counters.is_empty())
        }) {
            for subtype in [false, true] {
                let mut corrupt = record.clone();
                let object = corrupt.checkpoints[index].observations[0]
                    .state
                    .public_objects
                    .iter_mut()
                    .find(|o| !o.counters.is_empty())
                    .unwrap();
                if subtype {
                    object.added_subtypes.insert("Dragon".into());
                } else {
                    object.counters.insert(CounterKind::PlusOnePlusOne, 99);
                }
                assert!(rules::verify(&corrupt, &defs).is_err());
            }
        }
        if let Some(index) = record
            .checkpoints
            .iter()
            .position(|c| matches!(c.resolution_prompt, Some(ResolutionPrompt::Amass { .. })))
        {
            let mut corrupt = record.clone();
            let Some(ResolutionPrompt::Amass { armies, .. }) =
                &mut corrupt.checkpoints[index].resolution_prompt
            else {
                unreachable!()
            };
            armies.pop();
            assert!(rules::verify(&corrupt, &defs).is_err());
            let mut corrupt = record.clone();
            let decision = corrupt
                .case
                .decisions
                .iter_mut()
                .find(|d| {
                    matches!(
                        d.action,
                        Action::Resolve {
                            choice: ResolutionChoice::Amass { .. }
                        }
                    )
                })
                .unwrap();
            decision.actor = decision.actor.opponent();
            assert!(rules::verify(&corrupt, &defs).is_err());
        }
    }
}

#[test]
fn bowmasters_policy_targets_opponent_in_both_seats_and_selects_a_legal_army() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    let entry = cases.iter().find(|c| c.name == "bowEntry").unwrap();
    for actor in [Player::One, Player::Two] {
        let mut setup = entry.setup.clone().unwrap();
        setup.active = actor;
        for o in &mut setup.objects {
            o.owner = actor;
        }
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        for d in &entry.decisions {
            if matches!(d.action, Action::ChooseTriggerTarget { .. }) {
                break;
            }
            let seat = if actor == Player::One {
                d.actor
            } else {
                d.actor.opponent()
            };
            game.act(seat, &d.action).unwrap();
        }
        let mut policy = ControlledPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 1000 };
        let decision = mtg_runner::policy_step(&mut game, &mut policy, &mut budget).unwrap();
        assert!(
            matches!(decision.action, Action::ChooseTriggerTarget { target: Some(Target::Player(p)), .. } if p == actor.opponent())
        );
    }
    let case = cases
        .iter()
        .find(|c| c.name == "bowMultipleArmies")
        .unwrap();
    let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    for d in &case.decisions {
        if matches!(
            d.action,
            Action::Resolve {
                choice: ResolutionChoice::Amass { .. }
            }
        ) {
            break;
        }
        game.act(d.actor, &d.action).unwrap();
    }
    let prompt = game.resolution_prompt(Player::One).unwrap().unwrap();
    let ResolutionPrompt::Amass { ref armies, .. } = prompt else {
        panic!()
    };
    assert_eq!(armies.len(), 2);
    let mut policy = ControlledPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 1000 };
    let Choice::Action(action) = policy
        .choose(
            &game.observe(Player::One),
            Prompt::Resolution(&prompt),
            &mut budget,
        )
        .unwrap()
    else {
        panic!()
    };
    let Action::Resolve {
        choice: ResolutionChoice::Amass { army },
    } = action
    else {
        panic!()
    };
    assert!(armies.contains(&army));
    let before = game.snapshot().clone();
    assert!(game.act(Player::Two, &action).is_err());
    assert_eq!(*game.snapshot(), before);
    game.act(Player::One, &action).unwrap();
    assert!(game.resolution_prompt(Player::One).unwrap().is_none());
}

#[test]
fn bowmasters_catalogue_delta_is_bounded_to_the_card_and_army_token() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Compare the frozen catalogue before subsequent registrations.
    for name in [
        "Clue Token",
        "Boseiju, Who Endures",
        "Tormod's Crypt",
        "Veil of Summer",
        "Disenchant",
        "Eon Hub",
        "Fire Magic",
        "Grafdigger's Cage",
        "Invoke the Winds",
        "Lazotep Plating",
        "Meltdown",
        "Meditate",
        "Murktide Regent",
        "Notion Thief",
        "Obstinate Familiar",
        "Prismari Charm",
        "Pyroclasm",
        "Red Elemental Blast",
        "Rough // Tumble",
        "Rough",
        "Snow-Covered Island",
        "Snow-Covered Mountain",
        "Spirit of the Labyrinth",
        "Submerge",
        "Tamiyo, Inquisitive Student",
        "Tamiyo, Seasoned Scholar",
        "Time Walk",
        "Tumble",
        "Unable to Scream",
        "Urza's Bauble",
        "Volatile Stormdrake",
    ] {
        defs.remove(name).unwrap();
    }
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    for name in [
        "Glowing One",
        "Infesting Radroach",
        "Goblin Piker",
        "Dauthi Voidwalker",
        "Balduvian Bears",
        "Cancel",
        "Fracturing Gust",
        "Witch Hunt",
        "Guardian Automaton",
        "Darksteel Gargoyle",
        "Ornithopter",
    ] {
        defs.remove(name).unwrap();
    }
    // Remove later definitions before checking this historical catalogue delta.
    defs.remove("Pashalik Mons").unwrap();
    defs.remove("Goblin Token").unwrap();
    defs.remove("Stitcher's Supplier").unwrap();
    defs.remove("Rest in Peace").unwrap();
    defs.remove("Leyline of the Void").unwrap();
    defs.remove("Lazotep Reaver").unwrap();
    defs.remove("Zombie Army Token").unwrap();
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "7e37a67fa9f412014b8f219b6103923ebd505f432e81f65f99bf298d1bf28101"
    );
    assert_eq!(
        defs.creature_subtypes("Orcish Bowmasters"),
        ["Orc".into(), "Archer".into()].into()
    );
    assert_eq!(
        defs.creature_subtypes("Orc Army Token"),
        ["Orc".into(), "Army".into()].into()
    );
    defs.remove("Orcish Bowmasters").unwrap();
    defs.remove("Orc Army Token").unwrap();
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "21833a9a0274d026ce0f19ef3032ed43c1bc4e7ba4b15d2689263b7f409bf82b"
    );
}
