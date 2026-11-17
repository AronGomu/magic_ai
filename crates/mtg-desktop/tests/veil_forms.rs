#![cfg(feature = "gui-tests")]
//! Empty application-local egui surface; no native windows/global input.
use eframe::egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_desktop::{
    decisions::{Form, Intent},
    ui::configure,
};
use mtg_runner::session::{Control, Frame, Prompt, Response, Session, Status};
struct FormState {
    form: Form,
    frame: Frame,
    prompt: Prompt,
    output: Option<Intent>,
}
fn obj(card: &str, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner: A,
        zone,
    }
}
fn exercise(ability: usize, role: Role, label: &str) {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let d = mtg_cards::veil_original_definitions();
    let mut g = Game::with_turns_and_random(
        &d,
        &Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                obj("Liliana Vess", Zone::Battlefield),
                obj("Memnite", Zone::Hand),
                obj("Swamp", Zone::Library),
            ],
        },
        &[],
    )
    .unwrap();
    g.act(
        A,
        &Action::ActivateLoyalty {
            source: Id(1),
            ability,
            target: if ability == 0 {
                Some(Target::Player(A))
            } else {
                None
            },
        },
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::Pass).unwrap();
    let prompt = Prompt::Resolution(g.resolution_prompt(A).unwrap().unwrap());
    assert!(g.resolution_prompt(B).is_err());
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &d, [Control::Human; 2]).unwrap();
    let frame = Frame {
        revision: 0,
        status: Status::Decision {
            actor: A,
            control: Control::Human,
        },
        match_view: session.observe(A).unwrap().match_view,
        game: Some(g.observe(A)),
        prompt: Some(prompt.clone()),
    };
    let mut h = Harness::builder()
        .with_size([650.0, 900.0])
        .with_context_setup(configure)
        .build_ui_state(
            |ui, s: &mut FormState| {
                if let Some(i) = s.form.show(ui, &s.frame, &s.prompt) {
                    s.output = Some(i);
                }
            },
            FormState {
                form: Form::default(),
                frame,
                prompt,
                output: None,
            },
        );
    h.get_by_role_and_label(role, label).click_accesskit();
    h.run();
    h.get_by_role_and_label(Role::Button, "Confirm choice")
        .click_accesskit();
    h.run();
    let Some(Intent::Submit(Response::Game(action))) = &h.state().output else {
        panic!("missing actual choice")
    };
    g.act(A, action).unwrap();
    assert!(g.resolution_prompt(A).unwrap().is_none());
}
#[test]
fn unrestricted_discard_form_selects_real_memnite() {
    exercise(0, Role::CheckBox, "Memnite")
}
#[test]
fn private_search_form_selects_real_swamp() {
    exercise(1, Role::RadioButton, "Swamp")
}
