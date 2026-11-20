use mtg_core::{Player, Zone, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
#[path = "common/gust.rs"]
mod scenarios;

#[test]
fn gust_catalogue_delta_is_five_cards_with_complete_printed_mechanics() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.remove("Boseiju, Who Endures").unwrap();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    let gust = &defs["Fracturing Gust"];
    assert_eq!(gust.colors(), [Color::White, Color::Green].into());
    assert_eq!(gust.mana_value(), 5);
    for (name, value) in [
        ("Guardian Automaton", 4),
        ("Darksteel Gargoyle", 7),
        ("Ornithopter", 0),
    ] {
        assert_eq!(
            defs[name].card_types(),
            [CardType::Artifact, CardType::Creature].into()
        );
        assert_eq!(defs[name].mana_value(), value);
    }
    assert_eq!(defs.phase_watchers("Witch Hunt").len(), 2);
    assert!(
        defs["Witch Hunt"]
            .static_abilities()
            .unwrap()
            .contains(&StaticAbility::PlayersCantGainLife)
    );
    assert_eq!(
        serde_json::from_slice::<Definitions>(&serde_json::to_vec(&defs).unwrap()).unwrap(),
        defs
    );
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
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "8f8ce0331d7da9a8725ce81923ab9edd9d86d308051a21dd776a1a9bd2233a0b"
    );
}

#[test]
fn gust_and_witch_cases_replay_and_reject_tampered_life_choices_and_control() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 19);
    for case in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/gust")
            .join(format!("{}.json", case.name));
        let saved: mtg_replay::rules::Case =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, saved);
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        mtg_replay::rules::verify(&record, &defs).unwrap();
        let mut old = record.clone();
        old.schema = 36;
        assert!(mtg_replay::rules::verify(&old, &defs).is_err());
        let mut bad = record.clone();
        bad.checkpoints.last_mut().unwrap().observations[0]
            .state
            .life[0] += 1;
        assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        if let Some(i) = record
            .checkpoints
            .iter()
            .position(|c| c.replacement_prompt.is_some())
        {
            let mut bad = record.clone();
            let p = bad.checkpoints[i].replacement_prompt.as_mut().unwrap();
            p.actor = p.actor.opponent();
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        if case.name == "witchCycle" {
            let mut bad = record.clone();
            let cp = bad
                .checkpoints
                .iter_mut()
                .find(|c| {
                    c.observations[0]
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Witch Hunt" && o.controller == Player::Two)
                })
                .unwrap();
            cp.observations[0]
                .state
                .public_objects
                .iter_mut()
                .find(|o| o.card == "Witch Hunt")
                .unwrap()
                .controller = Player::One;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
    }
}

#[test]
fn artifact_creatures_cast_normally_and_shared_policy_pays_gust_hybrid_cost() {
    let a = Player::One;
    let b = Player::Two;
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects: Vec<_> = ["Guardian Automaton", "Ornithopter", "Fracturing Gust"]
        .into_iter()
        .map(|card| SetupObject {
            card: card.into(),
            owner: a,
            zone: Zone::Hand,
        })
        .collect();
    objects.extend((0..9).map(|_| SetupObject {
        card: "Forest".into(),
        owner: a,
        zone: Zone::Battlefield,
    }));
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: a,
            life: [20; 2],
            objects,
        },
    )
    .unwrap();
    let resolve = |g: &mut Game<'_>| {
        g.act(a, &Action::Pass).unwrap();
        g.act(b, &Action::Pass).unwrap();
    };
    for id in 4..8 {
        g.act(
            a,
            &Action::TapLand {
                source: mtg_core::ObjectId(id),
                mana: Mana::Green,
            },
        )
        .unwrap();
    }
    g.act(
        a,
        &Action::CastCreature {
            spell: mtg_core::ObjectId(1),
            payment: [0, 0, 0, 0, 4, 0],
        },
    )
    .unwrap();
    resolve(&mut g);
    g.act(
        a,
        &Action::CastCreature {
            spell: mtg_core::ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    resolve(&mut g);
    for id in 8..13 {
        g.act(
            a,
            &Action::TapLand {
                source: mtg_core::ObjectId(id),
                mana: Mana::Green,
            },
        )
        .unwrap();
    }
    let p = g.spell_cast_prompt(a, mtg_core::ObjectId(3)).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let choice = policy
        .choose(
            &g.observe(a),
            Prompt::SpellCast(&p),
            &mut WorkBudget { remaining: 100_000 },
        )
        .unwrap();
    let Choice::Action(action) = choice else {
        panic!()
    };
    g.act(a, &action).unwrap();
    resolve(&mut g);
    assert_eq!(g.observe(a).state.life, [24, 20]);
    resolve(&mut g);
    assert_eq!(g.observe(a).state.life, [27, 20]);
    assert!(g.observe(a).creatures.is_empty());
}
