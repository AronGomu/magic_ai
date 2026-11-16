use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt},
};
use mtg_replay::rules::{self, Case};
const CASES: [&str; 9] = [
    include_str!("../../../fixtures/price/priceBasics.json"),
    include_str!("../../../fixtures/price/priceMixed.json"),
    include_str!("../../../fixtures/price/priceDualTypes.json"),
    include_str!("../../../fixtures/price/priceDraw.json"),
    include_str!("../../../fixtures/price/priceCasterLoses.json"),
    include_str!("../../../fixtures/price/priceOpponentLoses.json"),
    include_str!("../../../fixtures/price/priceWastelandResponse.json"),
    include_str!("../../../fixtures/price/priceCountered.json"),
    include_str!("../../../fixtures/price/priceOpponentTurn.json"),
];
#[test]
fn price_cases_reexecute_with_identical_checkpoints_and_reject_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        assert_eq!(
            serde_json::to_vec(&record).unwrap(),
            serde_json::to_vec(&rules::execute(&case, &defs).unwrap()).unwrap()
        );
        let mut altered = record.clone();
        altered.checkpoints.last_mut().unwrap().observations[0]
            .state
            .life[0] += 1;
        assert!(rules::verify(&altered, &defs).is_err());
        let mut altered = record;
        altered.case.setup.as_mut().unwrap().life[0] += 1;
        assert!(rules::verify(&altered, &defs).is_err());
    }
}
#[test]
fn policy_uses_public_nonbasic_counts_and_avoids_zero_or_self_lethal_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (life, enemy, own, wanted) in [
        (20, "Tundra", "Island", true),
        (20, "Island", "Tundra", false),
        (2, "Tundra", "Tundra", false),
        (3, "Tundra", "Tundra", true),
    ] {
        for funded in [false, true] {
            let setup = Setup {
                active: A,
                life: [life, 20],
                objects: [
                    ("Price of Progress", A, Zone::Hand),
                    ("Mountain", A, Zone::Battlefield),
                    ("Mountain", A, Zone::Battlefield),
                    (enemy, B, Zone::Battlefield),
                    (own, A, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            let mut g = Game::with_turns(&defs, &setup).unwrap();
            if funded {
                for source in [Id(2), Id(3)] {
                    g.act(A, &Action::TapForMana { source }).unwrap();
                }
            }
            let mut policy = ControlledPolicy::new(&defs);
            let p = g.priority_prompt(A).unwrap();
            let before = g.snapshot().clone();
            assert!(
                policy
                    .choose(
                        &g.observe(A),
                        Prompt::Priority(&p),
                        &mut WorkBudget { remaining: 0 }
                    )
                    .is_err()
            );
            assert_eq!(g.snapshot(), &before);
            let choice = policy
                .choose(
                    &g.observe(A),
                    Prompt::Priority(&p),
                    &mut WorkBudget { remaining: 10000 },
                )
                .unwrap();
            if wanted {
                assert!(if funded {
                    matches!(choice, Choice::SpellCast(Id(1)))
                } else {
                    matches!(choice, Choice::ManaSource(_))
                });
            } else {
                assert_eq!(choice, Choice::Action(Action::Pass));
            }
            assert!(
                policy
                    .choose(
                        &g.observe(B),
                        Prompt::Priority(&p),
                        &mut WorkBudget { remaining: 10000 }
                    )
                    .is_err()
            );
        }
    }
}
