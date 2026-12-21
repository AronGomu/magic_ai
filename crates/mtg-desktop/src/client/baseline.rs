//! UI01 exercises the existing selector and play controls without starting a session.
use super::{ClientApp, Mode, Prepared};
use crate::{live, play::PlayApp, ui};
use eframe::egui::{self, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use mtg_core::Player;
use std::{path::PathBuf, sync::mpsc};

mod decision;
mod frames;
mod report;
mod settings;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    Home,
    Invalid,
    Checking,
    Prepared,
    Starter,
    Opening,
    Priority,
    Targets,
    Alternative,
    Funding,
    Combat,
    Resolution,
    Triggers,
    Sideboard,
    Terminal,
    Failure,
}

const CASES: &[(Case, &str)] = &[
    (Case::Home, "Magic AI — Choose a match"),
    (Case::Invalid, "Match not admitted"),
    (Case::Checking, "Loading and checking match inputs…"),
    (Case::Prepared, "Start development match"),
    (Case::Starter, "Play or draw?"),
    (Case::Opening, "Keep hand"),
    (Case::Priority, "Pass priority"),
    (Case::Targets, "Choose 2 targets"),
    (
        Case::Alternative,
        "Pay 1 life and exile a card from your hand",
    ),
    (Case::Funding, "Confirm payment"),
    (Case::Combat, "Confirm attackers"),
    (Case::Resolution, "Scry"),
    (Case::Triggers, "Confirm trigger order"),
    (Case::Sideboard, "Submit sideboard"),
    (Case::Terminal, "Save verified replay"),
    (Case::Failure, "Could not start this match."),
];

// build_ui puts an 8-point margin around widget tests. The native app gets
// the full viewport, including the space available for decision and phase rails.
fn viewport(ui: &mut egui::Ui) -> egui::Ui {
    let rect = ui.ctx().viewport_rect();
    let mut root = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    root.set_clip_rect(rect);
    root
}

fn screen(
    case: Case,
    actor: Player,
    size: [f32; 2],
    scale: f32,
) -> (Harness<'static>, mpsc::Receiver<live::Command>) {
    let (sent, received) = mpsc::channel();
    let builder = Harness::builder()
        .with_size(size)
        .with_context_setup(move |ctx| {
            ui::configure(ctx);
            ctx.global_style_mut(|style| {
                for font in style.text_styles.values_mut() {
                    font.size *= scale;
                }
            });
        });
    let mut app = ClientApp {
        human: actor,
        ..Default::default()
    };
    match case {
        Case::Home => (),
        Case::Invalid => {
            app.seed = "invalid".into();
            app.load(&egui::Context::default()); // synchronous seed rejection
            assert!(!app.is_loading());
        }
        // The selector paints the pending flag without ever polling the receiver.
        Case::Checking => app.pending = Some(mpsc::channel().1),
        Case::Prepared => {
            app.mode = Mode::Development;
            app.fixture = "fixtures/matches/forest-creatures.json".into();
            app.prepared = Some(Prepared::preview(actor));
        }
        _ => app.active = Some(PlayApp::baseline(frames::update(case, actor), actor, sent)),
    }
    let mut h = builder.build_ui(move |ui| {
        let mut root = viewport(ui);
        if app.active.is_some() {
            app.show(&mut root);
        } else {
            assert!(!app.selector(&mut root, false), "unexpected start request");
        }
    });
    h.run_steps(3);
    if case == Case::Alternative {
        h.get_by_label("Use alternative cost").click_accesskit();
        h.run_steps(2);
    }
    (h, received)
}

#[test]
fn presentation_matrix() {
    crate::print_version();
    let out = std::env::var_os("MAGIC_UI01_ARTIFACTS").map(PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir(dir).expect("choose a fresh capture directory");
    }
    for &(case, expected) in CASES {
        for [w, h] in [[1440, 950], [1100, 960], [800, 600]] {
            for percent in [100, 150] {
                let name = format!("{case:?}-{w}x{h}-{percent}");
                let size = [w as f32, h as f32];
                let (mut harness, received) =
                    screen(case, Player::One, size, percent as f32 / 100.);
                assert!(
                    harness.query_by_label(expected).is_some(),
                    "{name} lacks {expected}"
                );
                if case == Case::Priority {
                    let pass = harness.get_by_label("Pass priority").rect();
                    assert!(pass.right() < size[0] / 2., "decision rail moved: {name}");
                }
                if case == Case::Failure {
                    harness.get_by_label("Desktop worker stopped before startup");
                    assert!(harness.query_by_label("Save verified replay").is_none());
                }
                report::inspect(&mut harness, &name, size, out.as_deref());
                assert!(
                    received.try_recv().is_err(),
                    "unexpected command from {name}"
                );
            }
        }
    }
}

#[test]
fn staged_choices_keep_the_actor_and_revision() {
    use live::Command;
    use mtg_core::{
        ObjectId,
        game::{Action, Target},
    };
    use mtg_runner::session::{Query, Response};

    for actor in [Player::One, Player::Two] {
        let open = |case| screen(case, actor, [1440., 950.], 1.);
        let (mut h, sent) = open(Case::Starter);
        h.get_by_label("Draw first").click_accesskit();
        h.run_steps(2);
        assert!(matches!(sent.try_recv(), Ok(Command::Submit {
            revision: frames::REVISION,
            response: Response::Match(mtg_policy::match_play::Action::ChooseStarter { starter })
        }) if starter == actor.opponent()));
        assert!(sent.try_recv().is_err());

        let (mut h, sent) = open(Case::Targets);
        let enabled = |h: &Harness<'_>| {
            !h.get_by_label("Continue to payment")
                .accesskit_node()
                .is_disabled()
        };
        assert!(!enabled(&h));
        for (i, label) in ["Cliff Sentry (#4)", "River Scout (#5)"].iter().enumerate() {
            h.get_by_role_and_label(Role::CheckBox, label)
                .click_accesskit();
            h.run_steps(2);
            assert_eq!(enabled(&h), i == 1);
            assert!(sent.try_recv().is_err());
        }
        h.get_by_label("Continue to payment").click_accesskit();
        h.run_steps(2);
        let Command::Query {
            revision: frames::REVISION,
            query: Query::ManaPayment { action, abilities },
        } = sent.try_recv().unwrap()
        else {
            panic!("expected funding query")
        };
        assert!(abilities.is_empty());
        assert_eq!(
            *action,
            Action::CastModeWithTargets {
                spell: ObjectId(1),
                mode: 0,
                targets: vec![Target::Object(ObjectId(4)), Target::Object(ObjectId(5))],
                payment: [0; 6],
            }
        );
        assert!(sent.try_recv().is_err());

        let (mut h, sent) = open(Case::Funding);
        h.get_by_label("Back to actions").click_accesskit();
        h.run_steps(2);
        assert!(matches!(sent.try_recv(), Ok(Command::Back)));
        assert!(sent.try_recv().is_err());

        let (mut h, sent) = open(Case::Priority);
        h.get_by_label("Pass priority").click_accesskit();
        h.run_steps(2);
        assert!(matches!(
            sent.try_recv(),
            Ok(Command::Submit {
                revision: frames::REVISION,
                response: Response::Game(Action::Pass)
            })
        ));
        assert!(sent.try_recv().is_err());
    }
}

#[test]
fn stale_and_cancelled_checks_never_replace_the_current_review() {
    let mut app = ClientApp::default();
    let old = app.generation;
    app.invalidate();
    app.pending = Some(mpsc::channel().1);
    app.accept_validation((old, Ok(Prepared::preview(Player::One))));
    assert!(app.is_loading() && app.prepared.is_none());
    app.accept_validation((app.generation, Ok(Prepared::preview(Player::Two))));
    app.accept_validation((old, Err("outdated input".into())));
    assert!(app.error.is_none());
    assert_eq!(app.prepared.as_ref().unwrap().human(), Player::Two);
    let cancelled = app.generation;
    app.invalidate();
    app.accept_validation((cancelled, Ok(Prepared::preview(Player::Two))));
    assert!(!app.is_loading() && app.prepared.is_none());
}

#[test]
fn crowded_lanes_remain_private_and_drawers_never_send_commands() {
    for hand in [0, 7, 14] {
        for percent in [100, 150] {
            let actor = if hand == 7 { Player::Two } else { Player::One };
            let (tx, rx) = mpsc::channel();
            let mut app = ClientApp {
                human: actor,
                active: Some(PlayApp::baseline(frames::crowded(actor, hand), actor, tx)),
                ..Default::default()
            };
            let mut h = Harness::builder()
                .with_size([1440., 950.])
                .with_context_setup(move |ctx| {
                    ui::configure(ctx);
                    ctx.global_style_mut(|s| {
                        for font in s.text_styles.values_mut() {
                            font.size *= percent as f32 / 100.;
                        }
                    });
                })
                .build_ui(move |ui| app.show(&mut viewport(ui)));
            for [w, height] in [[1440, 950], [1100, 960], [800, 600]] {
                let size = [w as f32, height as f32];
                h.set_size(egui::Vec2::from(size));
                h.run_steps(3);
                let name = format!("crowded-{w}-{percent}-{hand}");
                h.get_by_label("Pass priority").focus();
                h.run_steps(3);
                let pass = h.get_by_label("Pass priority");
                assert!(pass.is_focused());
                assert!(
                    egui::Rect::from_min_size(egui::Pos2::ZERO, size.into())
                        .contains_rect(pass.rect()),
                    "{name} {:?}",
                    pass.rect()
                );
                h.get_by_label("YOUR HAND");
                h.get_by_label("OPPONENT HAND · HIDDEN");
                h.get_by_label_contains("Transformed from Watchtower");
                h.get_by_label_contains("Attached to #4");
                h.get_by_label_contains("1 damage");
                if hand > 0 {
                    assert_eq!(h.query_all_by_label("Grove Keeper").count(), hand - 3);
                } else {
                    h.get_by_label("Empty hand");
                }
                report::inspect(&mut h, &name, size, None);
                let capture = |h: &mut Harness<'_>, suffix: &str| {
                    if let Some(dir) = std::env::var_os("MAGIC_UI_TEST_OUTPUT") {
                        h.render()
                            .unwrap()
                            .save(PathBuf::from(dir).join(format!("{name}{suffix}.png")))
                            .unwrap();
                    }
                };
                capture(&mut h, "");
                if hand == 14 {
                    h.query_all_by_label("Grove Keeper").last().unwrap().focus();
                    h.run_steps(5);
                    let last = h.query_all_by_label("Grove Keeper").last().unwrap();
                    assert!(last.is_focused());
                    assert!(
                        last.rect().right() <= w as f32,
                        "{name} out of reach {:?}",
                        last.rect()
                    );
                    last.hover();
                    h.run_steps(5);
                    report::inspect(&mut h, &name, size, None);
                    h.key_press(egui::Key::Enter);
                    h.run_steps(3);
                    h.get_by_label("Owner: Player 1");
                    h.key_press(egui::Key::Escape);
                    h.run_steps(4);
                    assert!(
                        h.query_all_by_label("Grove Keeper")
                            .last()
                            .unwrap()
                            .is_focused()
                    );
                    assert!(rx.try_recv().is_err());
                }
                for drawer in ["Stack · 12", "Zones", "Log", "Phases"] {
                    if drawer == "Phases" && h.query_by_label(drawer).is_none() {
                        h.get_by_label("› Main phase");
                        continue;
                    }
                    h.get_by_label(drawer).click_accesskit();
                    h.run_steps(3);
                    h.get_by_label("Return to battlefield");
                    if drawer == "Stack · 12" {
                        assert_eq!(
                            h.query_all_by_label("River Scout — triggered ability")
                                .count(),
                            12
                        );
                        if hand == 14 {
                            capture(&mut h, "-stack");
                        }
                    }
                    report::inspect(&mut h, &name, size, None);
                    h.key_press(egui::Key::Escape);
                    h.run_steps(4);
                    assert!(h.query_by_label("Return to battlefield").is_none());
                    assert!(h.get_by_label(drawer).is_focused());
                    assert!(rx.try_recv().is_err(), "{name} sent a command");
                }
            }
        }
    }
}

#[test]
fn inert_board_uses_only_the_supplied_public_view() {
    use crate::ui::board::{Board, BoardState, Regions};
    let actor = Player::Two;
    let view = frames::crowded(actor, 7).frame.unwrap().game.unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    let mut state = BoardState::default();
    let mut h = Harness::builder()
        .with_size([1440., 950.])
        .with_context_setup(ui::configure)
        .build_ui(move |ui| {
            let regions = Regions::measure(ui);
            Board::preview(&view, actor).show(ui, &regions, &mut state, &defs);
        });
    h.run_steps(3);
    h.get_by_label("Preview · Player 2");
    h.get_by_label("River Ward").click_accesskit();
    h.run_steps(3);
    h.get_by_label("Owner: Player 2");
    assert!(h.query_by_label("Pass priority").is_none());
    report::inspect(&mut h, "inert", [1440., 950.], None);
}

#[test]
fn compact_target_draft_survives_inspection_and_resize() {
    let (mut h, rx) = screen(Case::Targets, Player::Two, [1440., 950.], 1.5);
    h.get_by_label("Targets selected · 0 / 2");
    h.get_by_label("Cliff Sentry (#4)").click_accesskit();
    h.run_steps(3);
    h.get_by_label("Targets selected · 1 / 2");
    h.set_size(egui::vec2(800., 600.));
    h.run_steps(3);
    h.get_by_label("Stack · 0").click_accesskit();
    h.run_steps(3);
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    let count = "Targets selected · 1 / 2";
    h.get_by_label(count);
    let visible = h.output().shapes.iter().any(|s| {
        matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == count
            && s.clip_rect.contains_rect(t.visual_bounding_rect()))
    });
    assert!(
        visible,
        "Target count is clipped while Continue is disabled"
    );
    h.get_by_label("River Scout (#5)").click_accesskit();
    h.run_steps(3);
    h.get_by_label("Targets selected · 2 / 2");
    h.get_by_label("Continue to payment").focus();
    h.run_steps(4);
    let next = h.get_by_label("Continue to payment");
    assert!(
        next.is_focused() && next.rect().bottom() <= h.get_by_label("Player 2").rect().top(),
        "{:?}",
        next.rect()
    );
    assert!(rx.try_recv().is_err());
}

#[test]
fn compact_results_reveal_the_focused_sideboard() {
    let (mut h, rx) = screen(Case::Terminal, Player::One, [800., 600.], 1.5);
    h.get_by_label("Your main deck").focus();
    h.run_steps(3);
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    let side = h.get_by_label("Your sideboard");
    assert!(side.is_focused());
    assert!(
        h.ctx.viewport_rect().contains_rect(side.rect()),
        "sideboard is clipped at {:?}",
        side.rect()
    );
    h.key_press(egui::Key::Space);
    h.run_steps(15);
    h.key_press(egui::Key::PageDown);
    h.run_steps(5);
    let card = h.get_by_label("15 Forest").rect();
    assert!(h.ctx.viewport_rect().contains_rect(card), "{card:?}");
    assert!(rx.try_recv().is_err());
}

#[test]
fn trigger_order_buttons_stay_inside_the_decision_rail() {
    use mtg_core::{ObjectId, game::Action};
    use mtg_runner::session::Response;
    for (size, scale) in [([1440., 950.], 1.), ([800., 600.], 1.5)] {
        let (mut h, rx) = screen(Case::Triggers, Player::One, size, scale);
        h.query_all_by_label("Down").next().unwrap().focus();
        h.run_steps(5);
        let down = h.query_all_by_label("Down").next().unwrap();
        let limit = h.get_by_label("YOUR HAND").rect().left() - 8.;
        assert!(
            down.rect().right() <= limit
                && down.rect().bottom() <= h.get_by_label("Player 1").rect().top(),
            "{size:?} {:?} beyond {limit}",
            down.rect()
        );
        down.click();
        h.run_steps(3);
        assert!(rx.try_recv().is_err());
        h.get_by_label("Confirm trigger order").click_accesskit();
        h.run_steps(2);
        assert!(matches!(rx.try_recv(), Ok(live::Command::Submit{
            response: Response::Game(Action::OrderTriggers{abilities}),..
        }) if abilities == [ObjectId(8), ObjectId(7)]));
    }
}
