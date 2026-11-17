use super::*;
use Player::{One as A, Two as B};

fn definitions(sacrifice: bool) -> Definitions {
    Definitions::from([(
        "source".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 2,
                cost: if sacrifice {
                    ManaActivationCost::TapSacrifice
                } else {
                    ManaActivationCost::Tap
                },
                damage_controller: 2,
            },
        },
    )])
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![SetupObject {
            card: "source".into(),
            owner: A,
            zone: Zone::Battlefield,
        }],
    }
}

#[test]
fn mana_activation_rolls_back_every_cost_on_capacity_and_choice_failures() {
    for fault in 0..5 {
        let defs = definitions(true);
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let mut color = Mana::Colorless;
        match fault {
            0 => g.snapshot.state.next_id = u64::MAX,
            1 => g.snapshot.mana[0][5] = u16::MAX - 1,
            2 => g.snapshot.state.life[0] = i32::MIN,
            3 => {
                g.snapshot
                    .state
                    .objects
                    .get_mut(&ObjectId(1))
                    .unwrap()
                    .tapped = true
            }
            _ => color = Mana::Blue,
        }
        let before = g.snapshot.clone();
        assert!(
            g.act(
                A,
                &Action::TapLand {
                    source: ObjectId(1),
                    mana: color
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot, before, "fault {fault}");
    }
}

#[test]
fn mana_and_damage_follow_current_controller_but_sacrifice_returns_to_owner() {
    let defs = definitions(true);
    let mut g = Game::with_turns(&defs, &setup()).unwrap();
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(1))
        .unwrap()
        .controller = B;
    g.snapshot.state.priority = B;
    g.act(
        B,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.mana, [[0; 6], [0, 0, 0, 0, 0, 2]]);
    assert_eq!(g.snapshot.state.life, [20, 18]);
    let source = g.snapshot.state.objects.values().next().unwrap();
    assert_eq!(
        (source.owner, source.controller, source.zone),
        (A, A, Zone::Graveyard)
    );
    assert!(g.snapshot.stack.is_empty());
}

#[test]
fn tomb_like_damage_causes_loss_at_the_next_priority_boundary() {
    let defs = definitions(false);
    let mut initial = setup();
    initial.life[0] = 2;
    let mut g = Game::with_turns(&defs, &initial).unwrap();
    g.act(
        A,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.state.life, [0, 20]);
    assert_eq!(g.snapshot.progress, Progress::Winner(B));
    assert_eq!(g.snapshot.mana[0][5], 2);
}
