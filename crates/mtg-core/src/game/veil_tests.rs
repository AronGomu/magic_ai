//! Cast-history boundary tests; full card lives in mtg-cards.
use super::*;
use Player::{One as A, Two as B};
fn definitions() -> Definitions {
    Definitions::from([
        (
            "blue".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![],
            },
        ),
        (
            "counter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Counter,
            },
        ),
    ])
}
fn game(defs: &Definitions) -> Game<'_> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                SetupObject {
                    card: "blue".into(),
                    owner: A,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "counter".into(),
                    owner: B,
                    zone: Zone::Hand,
                },
            ],
        },
    )
    .unwrap()
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let p = g.snapshot.state.priority;
        g.act(p, &Action::Pass).unwrap();
    }
}
#[test]
fn veil_history_retains_cast_caster_and_colors_after_control_and_counter_zone_changes() {
    let defs = definitions();
    let mut g = game(&defs);
    g.snapshot.mana[A.index()][1] = 1;
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    let spell = g.snapshot.stack[0].object;
    // Later control changes must not rewrite the cast event.
    g.snapshot.stack[0].controller = B;
    g.snapshot.state.objects.get_mut(&spell).unwrap().controller = B;
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: ObjectId(2),
            target: Target::Object(spell),
            payment: [0; 6],
        },
    )
    .unwrap();
    passes(&mut g);
    assert!(g.snapshot.stack.is_empty());
    assert!(!g.snapshot.state.objects.contains_key(&spell));
    assert_eq!(
        g.snapshot.cast_colors_this_turn,
        [BTreeSet::from([Color::Blue]), BTreeSet::new()]
    );
    assert_eq!(
        g.observe(A).cast_colors_this_turn,
        g.observe(B).cast_colors_this_turn
    );
    // Serialization/transaction snapshots retain history after the object is gone.
    let bytes = serde_json::to_vec(g.snapshot()).unwrap();
    let restored: Snapshot = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(restored, *g.snapshot());
    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    passes(&mut g);
    assert_eq!(g.snapshot.active, B);
    assert!(
        g.snapshot
            .cast_colors_this_turn
            .iter()
            .all(BTreeSet::is_empty)
    );
}
#[test]
fn veil_history_own_cast_does_not_satisfy_opponent_condition() {
    let mut defs = definitions();
    defs.insert(
        "conditional".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::DrawIfOpponentCastColorsThisTurn {
                colors: [Color::Blue, Color::Black].into(),
                count: 1,
            }],
        },
    );
    let mut g = game(&defs);
    g.snapshot.cast_colors_this_turn[A.index()].insert(Color::Blue);
    g.snapshot.state.objects.get_mut(&ObjectId(1)).unwrap().card = "conditional".into();
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    passes(&mut g);
    assert!(!g.snapshot.failed_draw[A.index()]);
    assert_eq!(g.snapshot.progress, Progress::Active);
}
