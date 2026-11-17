use mtg_core::{
    Player::{self, One as A, Two as B},
    game::*,
};
fn defs() -> Definitions {
    (0..18)
        .map(|n| {
            (
                format!("card{n}"),
                Definition::BasicLand { mana: Mana::Red },
            )
        })
        .collect()
}
fn setup(starting_player: Player) -> OpeningSetup {
    OpeningSetup {
        starting_player,
        decks: [
            (0..9).map(|n| format!("card{n}")).collect(),
            (9..18).map(|n| format!("card{n}")).collect(),
        ],
        random_outcomes: (0..16).flat_map(|_| (1..9).rev()).collect(),
    }
}
fn act(g: &mut Game<'_>, p: Player, a: Action) {
    g.act(p, &a).unwrap()
}
fn keep(g: &mut Game<'_>, p: Player) {
    act(g, p, Action::Mulligan { take: false })
}
fn reject(g: &mut Game<'_>, p: Player, a: Action) {
    let before = g.snapshot().clone();
    assert!(g.act(p, &a).is_err());
    assert_eq!(&before, g.snapshot());
}
fn bottom(g: &mut Game<'_>, p: Player) {
    let Some(OpeningPrompt::Bottom {
        candidates, count, ..
    }) = g.opening_prompt(p).unwrap()
    else {
        panic!()
    };
    act(
        g,
        p,
        Action::Bottom {
            cards: candidates[..count].to_vec(),
        },
    );
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let p = g.decision_actor().unwrap();
        act(g, p, Action::Pass)
    }
}
#[test]
fn opening_is_private_and_keeps_enter_first_upkeep_then_skip_first_draw() {
    let d = defs();
    for starter in [A, B] {
        let mut g = Game::start(&d, &setup(starter)).unwrap();
        assert_eq!(g.decision_actor(), Some(starter));
        assert!(g.observe(A).turn.is_none());
        assert_eq!(g.observe(A).state.hand_sizes, [7, 7]);
        assert_eq!(g.observe(A).state.library_sizes, [2, 2]);
        assert_eq!(g.observe(A).state.own_hand[0].card, "card0");
        assert_eq!(g.observe(B).state.own_hand[0].card, "card9");
        reject(&mut g, starter, Action::Pass);
        reject(&mut g, starter.opponent(), Action::Mulligan { take: false });
        keep(&mut g, starter);
        keep(&mut g, starter.opponent());
        assert!(g.observe(A).opening.is_none());
        assert_eq!(g.observe(A).turn.unwrap().step, Step::Upkeep);
        passes(&mut g);
        assert_eq!(g.observe(A).turn.unwrap().step, Step::PrecombatMain);
        assert_eq!(g.observe(A).state.hand_sizes, [7, 7]);
    }
}
#[test]
fn declarations_precede_redraw_and_kept_player_cannot_mulligan_again() {
    let d = defs();
    let mut g = Game::start(&d, &setup(A)).unwrap();
    let a_hand = g.observe(A).state.own_hand;
    let b_hand = g.observe(B).state.own_hand;
    act(&mut g, A, Action::Mulligan { take: true });
    assert_eq!(g.observe(A).state.own_hand, a_hand);
    assert_eq!(g.observe(B).state.own_hand, b_hand);
    keep(&mut g, B);
    assert_eq!(g.observe(B).state.own_hand, b_hand);
    assert_ne!(g.observe(A).state.own_hand, a_hand);
    assert_eq!(g.observe(A).state.own_hand[0].card, "card7");
    reject(&mut g, A, Action::Mulligan { take: true });
    bottom(&mut g, A);
    assert_eq!(g.observe(A).state.hand_sizes, [6, 7]);
    assert_eq!(g.decision_actor(), Some(A));
    reject(&mut g, B, Action::Mulligan { take: true });
    keep(&mut g, A);
    assert!(g.opening_prompt(A).unwrap().is_none());
}
#[test]
fn failed_second_shuffle_rolls_back_both_redraws_and_randomness() {
    let d = defs();
    let mut s = setup(A);
    // Initial shuffles plus only one complete redraw shuffle.
    s.random_outcomes.truncate(24);
    let mut g = Game::start(&d, &s).unwrap();
    act(&mut g, A, Action::Mulligan { take: true });
    let before = g.snapshot().clone();
    assert!(matches!(
        g.act(B, &Action::Mulligan { take: true }),
        Err(Error::Random(_))
    ));
    assert_eq!(g.snapshot(), &before);
    // The rolled-back tape still suffices when only A takes a mulligan.
    keep(&mut g, B);
    bottom(&mut g, A);
    keep(&mut g, A);
    assert_eq!(g.observe(A).state.hand_sizes, [6, 7]);
}
#[test]
fn bottoming_rejects_duplicates_other_hands_and_wrong_counts() {
    let d = defs();
    let mut g = Game::start(&d, &setup(A)).unwrap();
    act(&mut g, A, Action::Mulligan { take: true });
    keep(&mut g, B);
    bottom(&mut g, A);
    act(&mut g, A, Action::Mulligan { take: true });
    let own = g.observe(A).state.own_hand;
    let other = g.observe(B).state.own_hand;
    for cards in [
        vec![],
        vec![own[0].id],
        vec![own[0].id, own[0].id],
        vec![own[0].id, other[0].id],
    ] {
        reject(&mut g, A, Action::Bottom { cards });
    }
    bottom(&mut g, A);
    keep(&mut g, A);
    assert_eq!(g.observe(A).state.hand_sizes, [5, 7]);
}
#[test]
fn seven_mulligans_force_a_zero_card_keep_and_no_free_first_mulligan() {
    let d = defs();
    let mut g = Game::start(&d, &setup(B)).unwrap();
    for round in 1..=7 {
        act(&mut g, B, Action::Mulligan { take: true });
        if round == 1 {
            keep(&mut g, A);
        }
        bottom(&mut g, B);
        assert_eq!(g.observe(B).state.hand_sizes[1], 7 - round);
    }
    assert!(matches!(
        g.opening_prompt(B).unwrap(),
        Some(OpeningPrompt::Mulligan {
            may_mulligan: false,
            ..
        })
    ));
    reject(&mut g, B, Action::Mulligan { take: true });
    keep(&mut g, B);
    assert_eq!(g.observe(B).turn.unwrap().step, Step::Upkeep);
}
#[test]
fn both_redraws_have_separate_bottom_choices_and_no_early_priority() {
    let d = defs();
    let mut g = Game::start(&d, &setup(B)).unwrap();
    act(&mut g, B, Action::Mulligan { take: true });
    act(&mut g, A, Action::Mulligan { take: true });
    assert_eq!(g.decision_actor(), Some(B));
    bottom(&mut g, B);
    assert_eq!(g.decision_actor(), Some(A));
    reject(&mut g, B, Action::Pass);
    bottom(&mut g, A);
    assert_eq!(g.decision_actor(), Some(B));
    keep(&mut g, B);
    keep(&mut g, A);
    assert_eq!(g.observe(A).state.hand_sizes, [6, 6]);
}
#[test]
fn initial_shuffle_rejects_bad_tape_and_hidden_outcomes_do_not_leak() {
    let d = defs();
    let s = setup(A);
    let first = Game::start(&d, &s).unwrap();
    let mut changed = s.clone();
    changed.random_outcomes.extend([0, 1, 2, 3]);
    changed.decks[1].reverse();
    let second = Game::start(&d, &changed).unwrap();
    assert_eq!(first.observe(A), second.observe(A));
    assert_eq!(
        first.opening_prompt(A).unwrap(),
        second.opening_prompt(A).unwrap()
    );
    assert_ne!(first.snapshot(), second.snapshot());
    let mut bad = s.clone();
    bad.random_outcomes[0] = 9;
    assert!(matches!(Game::start(&d, &bad), Err(Error::Random(_))));
    bad.random_outcomes.clear();
    assert!(matches!(Game::start(&d, &bad), Err(Error::Random(_))));
    bad.decks[0].truncate(6);
    assert!(matches!(Game::start(&d, &bad), Err(Error::Unsupported(_))));
}
