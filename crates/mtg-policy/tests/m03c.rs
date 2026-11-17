//! Shared observed attack destination and bounded bot damage choices.
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{WorkBudget, decisions::TurnPolicy};
#[test]
fn m03c_bot_uses_the_core_destination_and_damage_prompts() {
    let defs: Definitions =
        serde_json::from_str(include_str!("../../../fixtures/m03c/definitions.json")).unwrap();
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: Player::One,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "Grizzly Bears".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Invasion of Belenon".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
            ],
        },
    )
    .unwrap();
    for _ in 0..4 {
        let actor = g.decision_actor().unwrap();
        g.act(actor, &Action::Pass).unwrap();
    }
    let mut policy = TurnPolicy;
    let mut budget = WorkBudget { remaining: 1000 };
    for _ in 0..4 {
        let actor = g.decision_actor().unwrap();
        let prompt = g.turn_prompt(actor).unwrap().unwrap();
        let action = policy
            .turn(&g.observe(actor), &prompt, &mut budget)
            .unwrap();
        if let Action::DeclareAttacks { attacks } = &action {
            assert_eq!(attacks[0].destination, Target::Object(ObjectId(2)));
        }
        g.act(actor, &action).unwrap();
        // Attack/block choices return priority; damage goes directly to the other seat.
        if matches!(
            action,
            Action::DeclareAttacks { .. } | Action::DeclareBlockers { .. }
        ) {
            for _ in 0..2 {
                let actor = g.decision_actor().unwrap();
                g.act(actor, &Action::Pass).unwrap();
            }
        }
    }
    assert_eq!(g.observe(Player::One).battles[0].defense, 3);
    assert_eq!(g.observe(Player::One).state.life, [20; 2]);
}
