#![cfg(feature = "gui-tests")]
//! Prepared focus-safe acceptance: in-memory Harness; no native window/global input.
use eframe::egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use mtg_core::{ObjectId, Player, Zone, game::*};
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
#[test]
fn m03c_human_selects_battle_destination_from_shared_prompt() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs: Definitions =
        serde_json::from_str(include_str!("../../../fixtures/m03c/definitions.json")).unwrap();
    let actor = Player::One;
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: actor,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "Grizzly Bears".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Invasion of Belenon".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                },
            ],
        },
    )
    .unwrap();
    for _ in 0..4 {
        let p = game.decision_actor().unwrap();
        game.act(p, &Action::Pass).unwrap();
    }
    let prompt = Prompt::Turn(game.turn_prompt(actor).unwrap().unwrap());
    let config=serde_json::from_value(serde_json::json!({
        "setup":{"decks":[{"main":{"Plains":56,"Grizzly Bears":4},"sideboard":{}},{"main":{"Plains":56,"Grizzly Bears":4},"sideboard":{}}],"first_chooser":"One","seed":1},
        "plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],"max_games":4,"max_decisions":20000,"work_per_decision":100000
    })).unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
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
        .with_size([800., 900.])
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
    h.get_by_role_and_label(Role::CheckBox, "Grizzly Bears")
        .click_accesskit();
    h.run();
    h.get_by_role_and_label(Role::ComboBox, "Grizzly Bears attacks")
        .click();
    h.run();
    h.get_by_label("Invasion of Belenon").click();
    h.run();
    assert!(h.state().output.is_none());
    assert_eq!(game.snapshot(), &before);
    h.get_by_role_and_label(Role::Button, "Confirm attackers")
        .click_accesskit();
    h.run();
    let Some(Intent::Submit(Response::Game(action))) = &h.state().output else {
        panic!("no combat form submission")
    };
    assert_eq!(
        action,
        &Action::DeclareAttacks {
            attacks: vec![Attack {
                attacker: ObjectId(1),
                destination: Target::Object(ObjectId(2))
            }]
        }
    );
    game.act(actor, action).unwrap();
}
