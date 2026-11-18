#![cfg(feature = "gui-tests")]

use eframe::egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use mtg_core::{ObjectId, Player, game::*};
use mtg_desktop::{
    decisions::{Form, Intent},
    ui::configure,
};
use mtg_runner::session::{Control, Frame, Prompt, Query, Response, Session, Status};
use serde::Deserialize;

struct Panel {
    form: Form,
    frame: Frame,
    cast: Prompt,
    payment: Option<(ManaPaymentPrompt, Box<Action>, Vec<ManaUse>)>,
    intent: Option<Intent>,
}

fn click(panel: &mut Harness<'_, Panel>, role: Role, label: &str) {
    panel.state_mut().intent = None;
    panel.get_by_role_and_label(role, label).click_accesskit();
    panel.run();
}

#[test]
fn red_damage_forms_keep_the_selected_domain_through_staged_payment() {
    #[derive(Deserialize)]
    struct Fixture {
        id: String,
        target: String,
        setup: Setup,
    }
    let fixtures: Vec<Fixture> = serde_json::from_str(include_str!(
        "../../../fixtures/card17-card30/resolution.json"
    ))
    .unwrap();
    let mut defs = mtg_cards::turn_scenario_definitions();
    let domains: Definitions = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/domains-definitions.json"
    ))
    .unwrap();
    for (name, definition) in domains.iter() {
        if !defs.contains_key(name) {
            defs.insert(name.clone(), definition.clone());
        }
    }
    for name in ["Ambush Viper", "Silver Knight"] {
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost::default(),
                abilities: Default::default(),
                additional_types: Default::default(),
                keywords: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
            },
        );
    }
    defs.set_targeting_restrictions(
        "Silver Knight",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Red].into(),
        )],
    )
    .unwrap();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for id in ["bolt-defense", "heat-three-types"] {
        let fixture = fixtures.iter().find(|f| f.id == id).unwrap();
        let actor = Player::One;
        let mut game = Game::with_turns(&defs, &fixture.setup).unwrap();
        let view = game.observe(actor);
        let target = Target::Object(
            view.state
                .public_objects
                .iter()
                .find(|object| object.card == fixture.target)
                .unwrap()
                .id,
        );
        let cast = Prompt::TargetedCast(
            game.cast_prompt_for_payment(actor, ObjectId(2), true)
                .unwrap(),
        );
        let frame = Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(view),
            prompt: Some(cast.clone()),
        };
        let mut panel = Harness::builder()
            .with_size([650.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, state: &mut Panel| {
                    let next = if let Some((prompt, action, abilities)) = &state.payment {
                        state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, abilities)
                    } else {
                        state.form.show_staged(ui, &state.frame, &state.cast)
                    };
                    if next.is_some() {
                        state.intent = next;
                    }
                },
                Panel {
                    form: Form::default(),
                    frame,
                    cast,
                    payment: None,
                    intent: None,
                },
            );
        panel.run();
        assert!(
            panel
                .get_by_role_and_label(Role::Button, "Continue to payment")
                .accesskit_node()
                .is_disabled()
        );
        assert!(
            panel
                .query_by_role_and_label(Role::RadioButton, "Silver Knight")
                .is_none()
        );
        if id == "heat-three-types" {
            assert!(
                panel
                    .query_by_role_and_label(Role::RadioButton, "Invasion of Belenon")
                    .is_none()
            );
        }
        for label in ["Player 1", "Player 2"] {
            assert_eq!(
                panel
                    .query_by_role_and_label(Role::RadioButton, label)
                    .is_some(),
                id == "bolt-defense"
            );
        }
        click(&mut panel, Role::RadioButton, &fixture.target);
        click(&mut panel, Role::Button, "Continue to payment");
        let before = game.snapshot().clone();
        for expected_count in [0, 1] {
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                panel.state_mut().intent.take()
            else {
                panic!("missing staged payment query")
            };
            assert_eq!(
                *action,
                Action::Cast {
                    spell: ObjectId(2),
                    target,
                    payment: [0; 6]
                }
            );
            assert_eq!(abilities.len(), expected_count);
            let prompt = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            assert_eq!(game.snapshot(), &before);
            assert_eq!(prompt.available[Mana::Red.index()], expected_count as u16);
            // The client creates a fresh payment form when its prompt changes.
            let state = panel.state_mut();
            state.form = Form::default();
            state.payment = Some((prompt, action, abilities));
            panel.run();
            if expected_count == 0 {
                assert!(
                    panel
                        .get_by_role_and_label(Role::Button, "Confirm payment")
                        .accesskit_node()
                        .is_disabled()
                );
                click(&mut panel, Role::Button, "Mountain (#1): Add Red");
            }
        }
        assert!(
            !panel
                .get_by_role_and_label(Role::Button, "Confirm payment")
                .accesskit_node()
                .is_disabled()
        );
        click(&mut panel, Role::Button, "Confirm payment");
        let Some(Intent::Submit(Response::Game(action))) = panel.state_mut().intent.take() else {
            panic!("missing funded submission")
        };
        assert_eq!(
            action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::Cast {
                    spell: ObjectId(2),
                    target,
                    payment: [0, 0, 0, 1, 0, 0],
                }),
                abilities: vec![ManaUse {
                    source: ObjectId(1),
                    mana: Mana::Red
                }],
            }
        );
        game.act(actor, &action).unwrap();
        assert_eq!(game.observe(actor).stack.len(), 1);
    }
}
