use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(card: &str, owner: Player, library: bool) -> Setup {
    let mut objects = vec![
        object("Island", A, Zone::Battlefield),
        object("Boomerang Basics", A, Zone::Hand),
        object(card, owner, Zone::Battlefield),
    ];
    if library {
        objects.push(object("Ponder", A, Zone::Library));
    }
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn action(target: Target) -> Action {
    Action::Cast {
        spell: Id(2),
        target,
        payment: [0, 1, 0, 0, 0, 0],
    }
}
fn cast(g: &mut Game<'_>) {
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    g.act(A, &action(Target::Object(Id(3)))).unwrap();
}
fn reject(g: &mut Game<'_>, actor: Player, action: Action) {
    let before = g.snapshot().clone();
    assert!(g.act(actor, &action).is_err());
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn returns_creatures_and_artifacts_with_new_identity_and_draws_only_for_own_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in ["Grizzly Bears", "Mishra's Bauble"] {
        for owner in [A, B] {
            let mut g = Game::with_turns(&defs, &setup(card, owner, true)).unwrap();
            cast(&mut g);
            pair(&mut g);
            let owner_view = g.observe(owner);
            let returned = owner_view
                .state
                .own_hand
                .iter()
                .find(|o| o.card == card)
                .unwrap();
            assert_ne!(returned.id, Id(3));
            assert!(!returned.tapped);
            assert_eq!(returned.owner, owner);
            assert_eq!(returned.controller, owner);
            assert_eq!(g.observe(A).state.library_sizes[0], usize::from(owner == B));
            assert_eq!(
                g.observe(A).state.hand_sizes,
                if owner == A { [2, 0] } else { [0, 1] }
            );
            assert!(g.observe(A).creatures.is_empty());
            assert_eq!(g.observe(A).progress, Progress::Active);
        }
    }
}

#[test]
fn illegal_targets_payment_and_non_main_phase_casts_are_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut s = setup("Grizzly Bears", B, true);
    s.objects.push(object("Mishra's Bauble", A, Zone::Hand));
    let mut g = Game::with_turns(&defs, &s).unwrap();
    reject(&mut g, A, action(Target::Object(Id(3))));
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(2)).unwrap().targets,
        vec![Target::Object(Id(3))]
    );
    for target in [
        Target::Player(B),
        Target::Object(Id(1)),
        Target::Object(Id(4)),
        Target::Object(Id(5)),
    ] {
        reject(&mut g, A, action(target));
    }
    let mut g = Game::with_turns(&defs, &s).unwrap();
    pair(&mut g); // Beginning of combat.
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    reject(&mut g, A, action(Target::Object(Id(3))));
    assert!(g.cast_prompt(A, Id(2)).is_err());
    assert!(g.priority_prompt(A).unwrap().spells.is_empty());
}

#[test]
fn cannot_respond_with_a_targeted_sorcery_even_on_own_turn() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut s = setup("Grizzly Bears", B, true);
    s.objects.extend([
        object("Island", A, Zone::Battlefield),
        object("Brainstorm", A, Zone::Hand),
    ]);
    let mut g = Game::with_turns(&defs, &s).unwrap();
    for source in [Id(1), Id(5)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(6),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    reject(&mut g, A, action(Target::Object(Id(3))));
    assert!(g.cast_prompt(A, Id(2)).is_err());
}

#[test]
fn target_destroyed_in_response_prevents_the_conditional_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut s = setup("Grizzly Bears", A, true);
    s.objects.extend([
        object("Mountain", B, Zone::Battlefield),
        object("Lightning Bolt", B, Zone::Hand),
    ]);
    let mut g = Game::with_turns(&defs, &s).unwrap();
    cast(&mut g);
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(5) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(6),
            target: Target::Object(Id(3)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).state.hand_sizes, [0, 0]);
    assert_eq!(g.observe(A).state.library_sizes, [1, 0]);
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Graveyard)
            .count(),
        3
    );
}

#[test]
fn empty_library_loss_occurs_after_return_and_spell_completion() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup("Grizzly Bears", A, false)).unwrap();
    cast(&mut g);
    pair(&mut g);
    let v = g.observe(A);
    assert_eq!(v.progress, Progress::Winner(B));
    assert_eq!(v.state.own_hand[0].card, "Grizzly Bears");
    assert!(
        v.state
            .public_objects
            .iter()
            .any(|o| o.card == "Boomerang Basics" && o.zone == Zone::Graveyard)
    );
    assert!(v.stack.is_empty());
}
