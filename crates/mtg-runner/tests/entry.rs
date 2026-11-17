use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
use mtg_replay::rules::{self, Case};

const CASES: [&str; 11] = [
    include_str!("../../../fixtures/entry/wardenAPNAP.json"),
    include_str!("../../../fixtures/entry/wardenDiesAfter.json"),
    include_str!("../../../fixtures/entry/wardenDiesBefore.json"),
    include_str!("../../../fixtures/entry/wardenEnteringThrull.json"),
    include_str!("../../../fixtures/entry/wardenOpponent.json"),
    include_str!("../../../fixtures/entry/wardenOrb.json"),
    include_str!("../../../fixtures/entry/wardenOwn.json"),
    include_str!("../../../fixtures/entry/wardenSelf.json"),
    include_str!("../../../fixtures/entry/wardenThrull.json"),
    include_str!("../../../fixtures/entry/wardenTokens.json"),
    include_str!("../../../fixtures/entry/wardenTokensSuppressed.json"),
];

#[test]
fn entry_scenarios_replay_source_lifetimes_suppression_and_apnap_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let recording = rules::execute(&case, &defs).unwrap();
        assert_eq!(recording.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&recording, &defs).unwrap();
        assert_eq!(recording, rules::execute(&case, &defs).unwrap());
        if case.name == "wardenAPNAP" {
            assert_eq!(
                recording.checkpoints[5].observations[0]
                    .stack
                    .iter()
                    .map(|s| s.controller)
                    .collect::<Vec<_>>(),
                vec![A, B]
            );
            assert_eq!(
                recording.checkpoints[7].observations[0].state.life,
                [20, 21]
            );
        }
        let mut altered = recording.clone();
        altered.checkpoints.last_mut().unwrap().observations[0]
            .state
            .life[0] += 1;
        assert!(rules::verify(&altered, &defs).is_err());
        altered = recording;
        altered.schema = 23;
        assert!(rules::verify(&altered, &defs).is_err());
    }
}

#[test]
fn trigger_order_is_atomic_and_the_existing_policy_uses_the_same_prompt() {
    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(CASES[9]).unwrap();
    let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    for d in case.decisions.iter().take(5) {
        g.act(d.actor, &d.action).unwrap();
    }
    let prompt = g.trigger_prompt(A).unwrap().unwrap();
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::OrderTriggers {
                abilities: vec![prompt.abilities[0].object; 2]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    let selected = mtg_runner::policy_step(
        &mut g,
        &mut mtg_policy::controlled::ControlledPolicy::new(&defs),
        &mut mtg_policy::WorkBudget { remaining: 10000 },
    )
    .unwrap();
    assert_eq!(selected, case.decisions[5]);
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [22, 20]);
}

fn setup(objects: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: objects
            .iter()
            .map(|(card, owner, zone)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: *zone,
            })
            .collect(),
    }
}
fn act(g: &mut Game<'_>, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        act(g, g.decision_actor().unwrap(), Action::Pass);
    }
}

#[test]
fn opponent_warden_observes_entry_and_gains_life_only_when_trigger_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs.contains_key("Essence Warden"));
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Grizzly Bears", A, Zone::Hand),
            ("Forest", A, Zone::Battlefield),
            ("Forest", A, Zone::Battlefield),
            ("Essence Warden", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    for source in [Id(2), Id(3)] {
        act(&mut g, A, Action::TapForMana { source });
    }
    act(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(1),
            payment: [0, 0, 0, 0, 2, 0],
        },
    );
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 20]);
    assert_eq!(g.observe(A).stack.len(), 1);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 21]);
}

#[test]
fn simultaneous_tokens_create_two_orderable_triggers_and_thrull_suppresses_both() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs.contains_key("Essence Warden"));
    assert!(defs.contains_key("Raise the Alarm"));
    for suppress in [false, true] {
        let mut objects = vec![
            ("Raise the Alarm", A, Zone::Hand),
            ("Plains", A, Zone::Battlefield),
            ("Plains", A, Zone::Battlefield),
            ("Essence Warden", B, Zone::Battlefield),
        ];
        if suppress {
            objects.push(("Doorkeeper Thrull", A, Zone::Battlefield));
        }
        let mut g = Game::with_turns(&defs, &setup(&objects)).unwrap();
        for source in [Id(2), Id(3)] {
            act(&mut g, A, Action::TapForMana { source });
        }
        act(
            &mut g,
            A,
            Action::CastSpell {
                spell: Id(1),
                payment: [2, 0, 0, 0, 0, 0],
            },
        );
        pair(&mut g);
        assert_eq!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .filter(|o| o.token && o.zone == Zone::Battlefield)
                .count(),
            2
        );
        if !suppress {
            let prompt = g.trigger_prompt(B).unwrap().unwrap();
            assert_eq!(prompt.abilities.len(), 2);
            act(
                &mut g,
                B,
                Action::OrderTriggers {
                    abilities: prompt.abilities.iter().map(|s| s.object).collect(),
                },
            );
            pair(&mut g);
            pair(&mut g);
        }
        assert_eq!(
            g.observe(A).state.life,
            [20, if suppress { 20 } else { 22 }]
        );
    }
}
