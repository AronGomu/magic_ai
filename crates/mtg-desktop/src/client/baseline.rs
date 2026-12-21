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

mod frames;
mod report;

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
    (Case::Targets, "Choose 2–2 targets"),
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
// the full viewport, including the 1100-point breakpoint for the choices rail.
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
                    assert_eq!(pass.left() > size[0] / 2., w >= 1100, "{name}");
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
