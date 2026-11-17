#![cfg(feature = "gui-tests")]
use eframe::egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_desktop::{
    decisions::{Form, Intent},
    ui::configure,
};
use mtg_runner::session::{Control, Frame, Prompt, Response, Session, Status};
#[allow(dead_code)]
#[path = "../../mtg-runner/tests/common/m01.rs"]
mod fixture;
struct FormState {
    form: Form,
    frame: Frame,
    prompt: Prompt,
    output: Option<Intent>,
}
#[test]
fn m01_form_omits_opposing_hexproof_target_and_submits_legal_player_target() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs = fixture::definitions();
    let actor = Player::One;
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: actor,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "M01 dart".into(),
                    owner: actor,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "Island".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "M01 ward".into(),
                    owner: Player::Two,
                    zone: Zone::Battlefield,
                },
            ],
        },
    )
    .unwrap();
    game.act(
        actor,
        &Action::TapForMana {
            source: ObjectId(2),
        },
    )
    .unwrap();
    let prompt = Prompt::TargetedCast(game.cast_prompt(actor, ObjectId(1)).unwrap());
    let session = Session::development(fixture::config(), &defs, [Control::Human; 2]).unwrap();
    let frame = Frame {
        revision: 0,
        status: Status::Decision {
            actor,
            control: Control::Human,
        },
        match_view: session.observe(actor).unwrap().match_view,
        game: Some(game.observe(actor)),
        prompt: Some(prompt.clone()),
    };
    let before = game.snapshot().clone();
    let mut h = Harness::builder()
        .with_size([600., 1100.])
        .with_context_setup(configure)
        .build_ui_state(
            |ui, s: &mut FormState| {
                if let Some(intent) = s.form.show(ui, &s.frame, &s.prompt) {
                    s.output = Some(intent);
                }
            },
            FormState {
                form: Form::default(),
                frame,
                prompt,
                output: None,
            },
        );
    h.run();
    assert!(
        h.query_by_role_and_label(Role::RadioButton, "M01 ward")
            .is_none()
    );
    assert!(h.state().output.is_none());
    assert_eq!(game.snapshot(), &before);
    h.get_by_role_and_label(Role::RadioButton, "Player 2")
        .click_accesskit();
    h.run();
    h.get_by_role_and_label(Role::Button, "Cast spell")
        .click_accesskit();
    h.run();
    let Some(Intent::Submit(Response::Game(action))) = &h.state().output else {
        panic!("no legal form submission")
    };
    assert_eq!(
        action,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Player(Player::Two),
            payment: [0, 1, 0, 0, 0, 0]
        }
    );
    game.act(actor, action).unwrap();
}
