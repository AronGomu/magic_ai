use super::*;
use mtg_policy::match_play::{Action as MatchAction, Counts};
use mtg_runner::session::Control;

fn adjust(h: &mut Screen, label: &str, key: Key) {
    h.get_by_role_and_label(Role::SpinButton, label).focus();
    h.run_steps(3);
    h.key_press(key);
    h.run_steps(3);
}

fn submitted(rx: &mpsc::Receiver<Command>) -> Counts {
    let Command::Submit {
        revision: frames::REVISION,
        response: Response::Match(MatchAction::Sideboard { main }),
    } = rx.try_recv().unwrap()
    else {
        panic!("expected only a sideboard response")
    };
    assert!(rx.try_recv().is_err());
    main
}

fn private(h: &mut Screen) {
    assert!(
        h.state()
            .active
            .as_ref()
            .unwrap()
            .update()
            .inspection
            .is_none()
    );
    h.get_by_label_contains("Private inspection is paused");
    assert!(h.query_by_label_contains("Opponent's deck").is_none());
    report::inspect(h, "between games", [1100., 960.], None);
}

#[test]
fn exchange_keeps_invalid_edits_local_and_restores_rejected_drafts() {
    for actor in [Player::One, Player::Two] {
        let mut update = frames::update(Case::Sideboard, actor);
        let source = update.frame.as_ref().unwrap().match_view.clone();
        let (mut h, rx) = open(update.clone(), actor);
        private(&mut h);
        assert!(
            h.get_by_label("Private inspection")
                .accesskit_node()
                .is_disabled()
        );
        adjust(&mut h, "Island", Key::ArrowDown);
        h.get_by_label("Main: 59 · Sideboard: 16");
        h.get_by_label_contains("at least 60");
        assert!(
            h.get_by_label("Submit sideboard")
                .accesskit_node()
                .is_disabled()
        );
        click(&mut h, "Submit sideboard");
        assert!(rx.try_recv().is_err());
        if actor == Player::One {
            capture(&mut h, "sideboard-invalid");
        }
        adjust(&mut h, "Forest", Key::ArrowUp);
        h.get_by_label("Main: 60 · Sideboard: 15");
        h.get_by_label("+1  Forest");
        h.get_by_label("-1  Island");
        if actor == Player::One {
            capture(&mut h, "sideboard-swap");
        }
        click(&mut h, "Submit sideboard");
        let mut expected = source.own_main.clone();
        expected.insert("Island".into(), 47);
        expected.insert("Forest".into(), 1);
        assert_eq!(submitted(&rx), expected);
        assert!(
            h.get_by_label("Submit sideboard")
                .accesskit_node()
                .is_disabled()
        );
        update.error = Some("Please check the partition.".into());
        deliver(&mut h, update, 2, 1);
        h.get_by_label("Please check the partition.");
        h.get_by_label("+1  Forest");
        private(&mut h);
        adjust(&mut h, "Island", Key::ArrowUp);
        h.get_by_label("Main: 61 · Sideboard: 14");
        click(&mut h, "Submit sideboard");
        expected.insert("Island".into(), 48);
        assert_eq!(submitted(&rx), expected);
        let current = &h
            .state()
            .active
            .as_ref()
            .unwrap()
            .update()
            .frame
            .as_ref()
            .unwrap()
            .match_view;
        assert_eq!(*current, source);
    }
}

#[test]
fn batch_undo_reset_and_keep_use_the_last_presented_short_sideboard() {
    let actor = Player::Two;
    let mut update = frames::update(Case::Sideboard, actor);
    let view = &mut update.frame.as_mut().unwrap().match_view;
    view.registered_sideboard.insert("Forest".into(), 4);
    view.own_main.insert("Forest".into(), 2);
    view.own_main.insert("Island".into(), 46);
    view.own_sideboard = Counts::from([("Forest".into(), 2), ("Island".into(), 2)]);
    view.sideboard_sizes[actor.index()] = 4;
    view.completed_games = 5;
    view.draws = 3;
    view.wins = [1, 1];
    let last = view.own_main.clone();
    let (mut h, rx) = open(update, actor);
    h.get_by_label("Games completed · 5    Draws · 3");
    h.get_by_label("Match score 1 – 1");
    h.get_by_label("Main: 60 · Sideboard: 4");
    adjust(&mut h, "Copies per move", Key::ArrowUp);
    click(&mut h, "Move 2 Forest to main");
    h.get_by_label("Main: 62 · Sideboard: 2");
    assert!(
        h.get_by_label("Move 2 Forest to main")
            .accesskit_node()
            .is_disabled()
    );
    click(&mut h, "Move 2 Island to sideboard");
    h.get_by_label("-2  Island");
    h.get_by_label("+2  Forest");
    click(&mut h, "Undo last change");
    h.get_by_label("Main: 62 · Sideboard: 2");
    click(&mut h, "Reset to current");
    h.get_by_label("No changes to the last presented deck.");
    click(&mut h, "Undo last change");
    h.get_by_label("+2  Forest");
    click(&mut h, "Keep current");
    click(&mut h, "Back to edits");
    h.get_by_label("+2  Forest");
    click(&mut h, "Keep current");
    h.get_by_label("Main: 60 · Sideboard: 4");
    h.get_by_label("2 in sideboard · 4 total");
    assert!(h.query_by_label("+2 main").is_none());
    capture(&mut h, "sideboard-keep");
    assert!(rx.try_recv().is_err());
    click(&mut h, "Confirm current deck");
    assert_eq!(submitted(&rx), last);
}

#[test]
fn pinned_inspection_does_not_cross_a_bot_or_human_partition() {
    let actor = Player::One;
    let board = frames::update(Case::Priority, actor);
    let (mut h, rx) = open(board.clone(), actor);
    click(&mut h, "Private inspection");
    assert!(matches!(rx.try_recv().unwrap(), Command::Inspect(true)));
    deliver(&mut h, board.clone(), 2, 1);
    click(&mut h, "Zones");
    click(&mut h, "Player 2 hand (3)");
    click(&mut h, "Pin zone");
    h.get_by_label("Visible by private inspection");
    let mut waiting = frames::update(Case::Sideboard, actor);
    let frame = waiting.frame.as_mut().unwrap();
    frame.revision += 1;
    frame.status = Status::Decision {
        actor: actor.opponent(),
        control: Control::Bot,
    };
    frame.prompt = None;
    deliver(&mut h, waiting, 3, 1);
    private(&mut h);
    assert!(h.query_by_label("Submit sideboard").is_none());
    let mut mine = frames::update(Case::Sideboard, actor);
    mine.frame.as_mut().unwrap().revision += 2;
    deliver(&mut h, mine, 4, 1);
    private(&mut h);
    h.get_by_label("Submit sideboard");
    // Previously enabled inspection may be switched off, never reopened here.
    click(&mut h, "Private inspection");
    assert!(matches!(rx.try_recv().unwrap(), Command::Inspect(false)));
    let mut starter = frames::update(Case::Starter, actor);
    starter.frame.as_mut().unwrap().revision += 3;
    starter.inspection = None;
    deliver(&mut h, starter, 5, 2);
    h.get_by_label("Play or draw?");
    assert!(h.query_by_label("Submit sideboard").is_none());
    let mut next = board;
    next.frame.as_mut().unwrap().revision += 4;
    next.inspection = None;
    deliver(&mut h, next, 6, 2);
    assert!(h.query_by_label("Close zone").is_none());
    click(&mut h, "Log");
    report::inspect(&mut h, "new game", [1100., 960.], None);
    assert!(rx.try_recv().is_err());
}
