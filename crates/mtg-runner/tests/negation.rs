use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
use mtg_replay::rules::{self, Case};

#[test]
fn negation_reference_fixtures_replay_and_repeat_canonically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in [
        include_str!("../../../fixtures/negation/negationPitchBolt.json"),
        include_str!("../../../fixtures/negation/negationManaOwnTurn.json"),
        include_str!("../../../fixtures/negation/negationIsCountered.json"),
        include_str!("../../../fixtures/negation/negationLostTarget.json"),
        include_str!("../../../fixtures/negation/negationArtifact.json"),
    ] {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
    }
}
#[test]
fn policy_pitches_blue_to_negate_an_enemy_noncreature_spell() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/negation/negationPitchBolt.json"
    ))
    .unwrap();
    let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    for d in case.decisions.iter().take(3) {
        game.act(d.actor, &d.action).unwrap();
    }
    let mut policy = ControlledPolicy::new(&defs);
    let d = mtg_runner::policy_step(&mut game, &mut policy, &mut WorkBudget { remaining: 10000 })
        .unwrap();
    assert_eq!(d, case.decisions[3]);
    assert_eq!(game.observe(B).state.life, [20, 20]);
    for _ in 0..2 {
        game.act(game.decision_actor().unwrap(), &Action::Pass)
            .unwrap();
    }
    assert!(
        game.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Exile)
    );
}
#[test]
fn policy_does_not_fund_negation_when_only_a_creature_spell_is_available() {
    let defs = mtg_cards::turn_scenario_definitions();
    let objects = [
        ("Forest", A, Zone::Battlefield),
        ("Forest", A, Zone::Battlefield),
        ("Grizzly Bears", A, Zone::Hand),
        ("Force of Negation", B, Zone::Hand),
        ("Island", B, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
    ]
    .into_iter()
    .map(|(card, owner, zone)| SetupObject {
        card: card.into(),
        owner,
        zone,
    })
    .collect();
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects,
        },
    )
    .unwrap();
    for source in [Id(1), Id(2)] {
        game.act(A, &Action::TapForMana { source }).unwrap();
    }
    game.act(
        A,
        &Action::CastCreature {
            spell: Id(3),
            payment: [0, 0, 0, 0, 2, 0],
        },
    )
    .unwrap();
    game.act(A, &Action::Pass).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let d = mtg_runner::policy_step(&mut game, &mut policy, &mut WorkBudget { remaining: 10000 })
        .unwrap();
    assert_eq!(d.action, Action::Pass);
    assert_eq!(game.observe(B).mana[1], [0; 6]);
    assert!(
        game.observe(B)
            .state
            .public_objects
            .iter()
            .filter(|o| o.controller == B && o.zone == Zone::Battlefield)
            .all(|o| !o.tapped)
    );
}
