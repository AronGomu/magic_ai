#![cfg(feature = "gui-tests")]
//! App-local AccessKit events in an empty, in-memory egui harness.
use eframe::egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_desktop::{
    decisions::{Form, Intent},
    ui::configure,
};
use mtg_runner::session::{Control, Frame, Prompt, Query, Response, Session, Status};

struct Panel {
    form: Form,
    frame: Frame,
    prompt: Prompt,
    output: Option<Intent>,
}

fn form(frame: Frame, prompt: Prompt) -> Harness<'static, Panel> {
    Harness::builder()
        .with_size([700.0, 850.0])
        .with_context_setup(configure)
        .build_ui_state(
            |ui, s: &mut Panel| {
                if let Some(intent) = s.form.show_staged(ui, &s.frame, &s.prompt) {
                    s.output = Some(intent);
                }
            },
            Panel {
                form: Form::default(),
                frame,
                prompt,
                output: None,
            },
        )
}

fn click(panel: &mut Harness<'_, Panel>, role: Role, label: &str) {
    panel.get_by_role_and_label(role, label).click_accesskit();
    panel.run();
}

#[test]
fn prismari_charm_desktop_announces_and_resolves_all_modes() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    let caster = Player::One;
    let opponent = caster.opponent();
    for (mode, label) in [
        "Surveil 2, then draw a card",
        "Deal 1 damage to each of one or two targets",
        "Return target nonland permanent to its owner's hand",
    ]
    .into_iter()
    .enumerate()
    {
        let setup = Setup {
            active: caster,
            life: [20; 2],
            objects: [
                ("Prismari Charm", caster, Zone::Hand),
                ("Island", caster, Zone::Battlefield),
                ("Mountain", caster, Zone::Battlefield),
                ("Gilded Drake", opponent, Zone::Battlefield),
                ("Ponder", caster, Zone::Library),
                ("Forest", caster, Zone::Library),
                ("Brainstorm", opponent, Zone::Hand),
            ]
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .into(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let frame = |game: &Game<'_>| Frame {
            revision: 0,
            status: Status::Decision {
                actor: caster,
                control: Control::Human,
            },
            match_view: session.observe(caster).unwrap().match_view,
            game: Some(game.observe(caster)),
            prompt: None,
        };
        let spell = ObjectId(1);
        let before = game.snapshot().clone();
        let mut menu = form(
            frame(&game),
            Prompt::Modal(game.modal_prompt_for_payment(caster, spell, true).unwrap()),
        );
        click(&mut menu, Role::Button, label);
        assert!(
            matches!(menu.state().output, Some(Intent::Query(Query::ModeCast { spell: chosen, mode: index })) if chosen == spell && index == mode)
        );
        let cast = game
            .mode_cast_prompt_for_payment(caster, spell, mode, true)
            .unwrap();
        let mut panel = form(frame(&game), Prompt::ModeCast { mode, cast });
        let payment_button = "Continue to payment";
        if mode != 0 {
            assert!(
                panel
                    .get_by_role_and_label(Role::Button, payment_button)
                    .accesskit_node()
                    .is_disabled()
            );
        }
        if mode == 1 {
            click(&mut panel, Role::CheckBox, "Player 2");
            assert!(
                !panel
                    .get_by_role_and_label(Role::Button, payment_button)
                    .accesskit_node()
                    .is_disabled()
            );
            click(&mut panel, Role::CheckBox, "Gilded Drake (#4)");
            assert!(
                panel
                    .get_by_role_and_label(Role::CheckBox, "Player 1")
                    .accesskit_node()
                    .is_disabled()
            );
        } else if mode == 2 {
            click(&mut panel, Role::RadioButton, "Gilded Drake");
        }
        click(&mut panel, Role::Button, payment_button);
        let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
            panel.state().output.as_ref()
        else {
            panic!("expected an ordinary staged mana query");
        };
        assert!(abilities.is_empty());
        let chosen = Target::Object(ObjectId(4));
        match mode {
            0 => assert_eq!(
                action.as_ref(),
                &Action::CastModeWithTargets {
                    spell,
                    mode,
                    targets: vec![],
                    payment: [0; 6]
                }
            ),
            1 => assert_eq!(
                action.as_ref(),
                &Action::CastModeWithTargets {
                    spell,
                    mode,
                    targets: vec![Target::Player(opponent), chosen],
                    payment: [0; 6]
                }
            ),
            2 => assert_eq!(
                action.as_ref(),
                &Action::CastMode {
                    spell,
                    mode,
                    target: chosen,
                    payment: [0; 6]
                }
            ),
            _ => unreachable!(),
        }
        let uses = vec![
            ManaUse {
                source: ObjectId(2),
                mana: Mana::Blue,
            },
            ManaUse {
                source: ObjectId(3),
                mana: Mana::Red,
            },
        ];
        let funding = game.mana_payment_prompt(caster, action, &uses).unwrap();
        assert_eq!(funding.available, [0, 1, 0, 1, 0, 0]);
        assert_eq!(game.snapshot(), &before);
        game.act(
            caster,
            &Action::PayWithManaAbilities {
                action: Box::new(
                    action
                        .as_ref()
                        .clone()
                        .with_mana_allocation(funding.available)
                        .unwrap(),
                ),
                abilities: uses,
            },
        )
        .unwrap();
        game.act(caster, &Action::Pass).unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        match mode {
            0 => {
                let prompt = Prompt::Resolution(game.resolution_prompt(caster).unwrap().unwrap());
                let mut panel = form(frame(&game), prompt);
                assert!(game.resolution_prompt(opponent).is_err());
                click(&mut panel, Role::CheckBox, "Ponder");
                click(&mut panel, Role::Button, "Confirm choice");
                let Some(Intent::Submit(Response::Game(action))) = &panel.state().output else {
                    panic!("expected a surveil decision");
                };
                game.act(caster, action).unwrap();
                assert_eq!(game.observe(caster).state.own_hand[0].card, "Forest");
            }
            1 => {
                let view = game.observe(opponent);
                assert_eq!(view.state.life[opponent.index()], 19);
                assert_eq!(view.creatures[0].damage, 1);
            }
            2 => assert!(
                game.observe(opponent)
                    .state
                    .own_hand
                    .iter()
                    .any(|o| o.card == "Gilded Drake")
            ),
            _ => unreachable!(),
        }
        assert!(game.observe(caster).stack.is_empty());
    }
}
