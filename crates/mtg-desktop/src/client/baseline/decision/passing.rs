use super::*;
use crate::ui::{board::STEPS, preferences::Preferences};

const ARM: &str = "Pass in 3 s";
const CANCEL: &str = "Cancel pass";
const MANUAL: &str = "Pass priority";

fn sample(case: Case, actor: Player) -> Update {
    let mut update = frames::update(case, actor);
    update.inspection = None;
    update
}

fn assert_pass(rx: &mpsc::Receiver<Command>, revision: u64) {
    assert!(matches!(rx.try_recv(), Ok(Command::Submit {
        revision: r, response: Response::Game(Action::Pass)
    }) if r == revision));
    assert!(rx.try_recv().is_err());
}

#[test]
fn each_actual_step_uses_the_active_seats_stops_and_one_human_priority() {
    for actor in [Player::One, Player::Two] {
        let base = sample(Case::Priority, actor);
        let (mut h, rx) = open(base.clone(), actor);
        let mut seq = 1;
        let spell = frames::crowded(actor, 3)
            .frame
            .unwrap()
            .game
            .unwrap()
            .stack
            .remove(0);
        for active in [actor, actor.opponent()] {
            for (index, step) in STEPS.into_iter().enumerate() {
                let mut prefs = Preferences::default();
                let mut update = base.clone();
                let view = update.frame.as_mut().unwrap().game.as_mut().unwrap();
                let turn = view.turn.as_mut().unwrap();
                turn.step = step;
                turn.active = active;
                // The same step can occur again. Only the current engine
                // question controls priority, independent of the rail order.
                for (occupied, stop) in [(true, false), (true, true), (false, true), (false, false)]
                {
                    seq += 1;
                    prefs.stops.own[index] = (actor == active) == stop;
                    prefs.stops.opponent[index] = !prefs.stops.own[index];
                    prefs.install(&h.ctx);
                    let frame = update.frame.as_mut().unwrap();
                    let revision = frames::REVISION + seq;
                    frame.revision = revision;
                    frame.game.as_mut().unwrap().stack = if occupied {
                        vec![spell.clone()]
                    } else {
                        vec![]
                    };
                    deliver(&mut h, update.clone(), seq, seq - 1);
                    assert!(rx.try_recv().is_err());
                    h.get_by_label(MANUAL);
                    if occupied || stop {
                        assert!(h.query_by_label(ARM).is_none());
                        if !occupied {
                            h.get_by_label("Manual · phase stop");
                            if actor == Player::One && step == Step::End && active != actor {
                                capture(&mut h, "phase-stop");
                            }
                            click(&mut h, MANUAL);
                            assert_pass(&rx, revision);
                        }
                    } else {
                        click(&mut h, ARM);
                        h.get_by_label(CANCEL);
                        if actor == Player::Two && step == Step::Draw && active != actor {
                            capture(&mut h, "pass-armed");
                        }
                        assert!(rx.try_recv().is_err());
                        h.run_steps(16);
                        assert_pass(&rx, revision);
                        assert!(h.query_by_label(ARM).is_none());
                    }
                }
            }
        }
    }
}

#[test]
fn interruption_cancels_the_timer_instead_of_deferring_it() {
    let actor = Player::One;
    let base = sample(Case::Priority, actor);
    let (mut h, rx) = open(base.clone(), actor);
    h.run_steps(16);
    assert!(rx.try_recv().is_err(), "manual by default");
    h.get_by_label(ARM).click();
    h.run_steps(2);
    h.get_by_label(CANCEL).click();
    h.run_steps(14);
    assert!(rx.try_recv().is_err());
    click(&mut h, ARM);
    let expired = h.ctx.input(|i| i.time) + 10.;
    h.input_mut().time = Some(expired);
    h.run_steps(1);
    h.input_mut().time = None;
    h.run_steps(3);
    assert!(rx.try_recv().is_err(), "never catch up after a long stall");
    click(&mut h, ARM);
    click(&mut h, CANCEL);
    click(&mut h, ARM);
    h.key_press(Key::Escape);
    h.run_steps(3);
    click(&mut h, ARM);
    h.input_mut().focused = false;
    h.run_steps(2);
    h.input_mut().focused = true;
    h.run_steps(16);
    click(&mut h, ARM);
    click(&mut h, "Choose another match");
    h.run_steps(14);
    click(&mut h, "Stay");
    h.run_steps(16);
    click(&mut h, ARM);
    click(&mut h, "Zones");
    h.run_steps(14);
    h.key_press(Key::Escape);
    h.run_steps(4);
    click(&mut h, ARM);
    deliver(&mut h, base.clone(), 2, 0);
    h.run_steps(16);
    click(&mut h, ARM);
    let mut gap = base.clone();
    gap.frame.as_mut().unwrap().revision += 2;
    deliver(&mut h, gap.clone(), 5, 0);
    h.run_steps(16);
    assert!(rx.try_recv().is_err());
    click(&mut h, ARM);
    // The local inspection command wins even on the deadline frame.
    h.input_mut().time = Some(h.ctx.input(|i| i.time) + 2.75);
    click(&mut h, "Private inspection");
    h.input_mut().time = None;
    h.run_steps(16);
    assert!(matches!(rx.try_recv(), Ok(Command::Inspect(true))));
    assert!(h.query_by_label(ARM).is_none());
    gap.inspection = frames::update(Case::Priority, actor).inspection;
    deliver(&mut h, gap, 6, 1);
    assert!(h.query_by_label(ARM).is_none());
    assert!(rx.try_recv().is_err());
}

#[test]
fn queries_incomplete_turns_errors_and_required_choices_always_ask() {
    let actor = Player::Two;
    let base = sample(Case::Priority, actor);
    let (mut h, rx) = open(base.clone(), actor);
    let mut hidden = base.clone();
    hidden.frame.as_mut().unwrap().game.as_mut().unwrap().turn = None;
    let mut other = base.clone();
    other
        .frame
        .as_mut()
        .unwrap()
        .game
        .as_mut()
        .unwrap()
        .state
        .priority = actor.opponent();
    let mut discard = base.clone();
    discard.frame.as_mut().unwrap().prompt =
        Some(Prompt::Turn(TurnPrompt::Discard(DiscardPrompt {
            actor,
            count: 1,
            candidates: vec![ObjectId(1), ObjectId(2)],
        })));
    let mut error = base.clone();
    error.error = Some("Rejected input".into());
    for (n, next) in [
        hidden,
        other,
        error,
        discard,
        sample(Case::Targets, actor),
        sample(Case::Funding, actor),
        sample(Case::Triggers, actor),
        sample(Case::Resolution, actor),
        sample(Case::Combat, actor),
        sample(Case::Sideboard, actor),
    ]
    .into_iter()
    .enumerate()
    {
        let seq = 2 * n as u64 + 2;
        deliver(&mut h, base.clone(), seq, 0);
        click(&mut h, ARM);
        deliver(&mut h, next, seq + 1, 0);
        assert!(h.query_by_label(ARM).is_none() && h.query_by_label(CANCEL).is_none());
        h.run_steps(14);
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn a_held_key_cannot_rearm_or_commit_a_sideboard_or_the_next_game() {
    let actor = Player::One;
    let base = sample(Case::Priority, actor);
    let (mut h, rx) = open(base.clone(), actor);
    h.get_by_label(ARM).focus();
    h.run_steps(3);
    h.key_down(Key::Enter);
    h.run_steps(16);
    assert_pass(&rx, frames::REVISION);
    deliver(&mut h, base.clone(), 2, 1);
    assert!(h.query_by_label(ARM).is_none(), "already submitted here");
    let mut swap = sample(Case::Sideboard, actor);
    swap.frame.as_mut().unwrap().revision += 1;
    deliver(&mut h, swap, 3, 1);
    h.get_by_label("Submit sideboard").focus();
    h.run_steps(2);
    h.key_down(Key::Enter);
    h.run_steps(3);
    let mut next = base;
    let frame = next.frame.as_mut().unwrap();
    frame.revision += 2;
    frame.match_view.completed_games += 1;
    deliver(&mut h, next, 4, 1);
    h.get_by_label(ARM).focus();
    h.run_steps(2);
    h.key_down(Key::Enter);
    h.run_steps(16);
    h.key_up(Key::Enter);
    h.run_steps(2);
    assert!(rx.try_recv().is_err());
}
