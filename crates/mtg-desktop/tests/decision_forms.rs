#![cfg(feature = "gui-tests")]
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
use mtg_replay::rules::{Case, Decision, Flow, Source};
use mtg_runner::session::{Control, Frame, Prompt, Response, Session, Status};

struct FormState {
    form: Form,
    frame: Frame,
    prompt: Prompt,
    output: Option<Intent>,
}
fn exercise(
    file: &str,
    index: usize,
    choose: impl Fn(&Game<'_>, Player) -> Prompt,
    interact: impl Fn(&mut Harness<'_, FormState>),
) {
    exercise_form(file, index, choose, interact, false);
}

fn exercise_form(
    file: &str,
    index: usize,
    choose: impl Fn(&Game<'_>, Player) -> Prompt,
    interact: impl Fn(&mut Harness<'_, FormState>),
    announce: bool,
) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(file);
    let case: Case = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    exercise_case(file, &case, &defs, index, choose, interact, announce);
}

fn exercise_case(
    label: &str,
    case: &Case,
    defs: &Definitions,
    index: usize,
    choose: impl Fn(&Game<'_>, Player) -> Prompt,
    interact: impl Fn(&mut Harness<'_, FormState>),
    announce: bool,
) {
    let mut game = match case.flow {
        Flow::Turns => {
            Game::with_turns_and_random(defs, case.setup.as_ref().unwrap(), &case.random_outcomes)
        }
        Flow::BeginningTurns => {
            Game::with_beginning_turns(defs, case.setup.as_ref().unwrap(), &case.random_outcomes)
        }
        Flow::Opening => Game::start(defs, case.opening.as_ref().unwrap()),
        _ => unreachable!(),
    }
    .unwrap();
    for decision in &case.decisions[..index] {
        game.act(decision.actor, &decision.action).unwrap();
    }
    let expected = &case.decisions[index];
    let actor = expected.actor;
    let prompt = choose(&game, actor);
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, defs, [Control::Human; 2]).unwrap();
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
    let mut h = Harness::builder()
        .with_size([600.0, 1100.0])
        .with_context_setup(configure)
        .build_ui_state(
            |ui, s: &mut FormState| {
                let intent = if announce {
                    s.form.show_staged(ui, &s.frame, &s.prompt)
                } else {
                    s.form.show(ui, &s.frame, &s.prompt)
                };
                if let Some(intent) = intent {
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
    interact(&mut h);
    match &h.state().output {
        Some(Intent::Query(mtg_runner::session::Query::ManaPayment { action, abilities }))
            if announce =>
        {
            assert!(abilities.is_empty());
            assert_eq!(
                Some(action.as_ref().clone()),
                expected.action.clone().with_mana_allocation([0; 6]),
            );
            game.mana_payment_prompt(actor, action, abilities).unwrap();
            game.act(actor, &expected.action).unwrap();
        }
        Some(Intent::Submit(Response::Game(action))) => {
            assert_eq!(action, &expected.action);
            game.act(actor, action).unwrap();
        }
        _ => panic!("form did not submit a game action: {label} at {index}"),
    }
}
fn click(h: &mut Harness<'_, FormState>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click_accesskit();
    h.run();
}

#[test]
fn flare_of_malice_forms_separate_the_cast_cost_from_the_opponents_choice() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let spell = ObjectId(1);
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("flare-of-malice-form-{caster:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Flare of Malice v1".into(),
                file: file!().into(),
                method: "flare_of_malice_forms".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: caster,
                life: [20; 2],
                objects: [
                    ("Flare of Malice", caster, Zone::Hand),
                    ("Orcish Bowmasters", caster, Zone::Battlefield),
                    ("Grizzly Bears", caster, Zone::Battlefield),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                    ("Brazen Borrower", opponent, Zone::Battlefield),
                    ("Chandra, Chill of Compliance", opponent, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: [
                (
                    caster,
                    Action::CastSpellPaid {
                        spell,
                        payment: CastPayment::Alternative(AlternativePayment::SacrificeCreature {
                            creature: ObjectId(2),
                        }),
                    },
                ),
                (caster, Action::Pass),
                (opponent, Action::Pass),
                (
                    opponent,
                    Action::Resolve {
                        choice: ResolutionChoice::SacrificePermanent {
                            permanent: ObjectId(5),
                        },
                    },
                ),
            ]
            .into_iter()
            .map(|(actor, action)| Decision { actor, action })
            .collect(),
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            |game, actor| {
                Prompt::SpellCast(
                    game.spell_cast_prompt_for_payment(actor, spell, true)
                        .unwrap(),
                )
            },
            |h| {
                click(h, Role::CheckBox, "Use alternative cost");
                h.get_by_label("Sacrifice a nontoken black creature you control");
                assert!(
                    h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                        .is_none()
                );
                click(h, Role::Button, "Continue to payment");
                assert!(h.state().output.is_none());
                click(h, Role::RadioButton, "Orcish Bowmasters");
                click(h, Role::Button, "Cast spell");
            },
            true,
        );
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap()),
            |h| {
                h.get_by_label(
                    "Choose a creature or planeswalker with the greatest mana value to sacrifice",
                );
                h.get_by_role_and_label(Role::RadioButton, "Chandra, Chill of Compliance (#6)");
                assert!(
                    h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears (#4)")
                        .is_none()
                );
                click(h, Role::Button, "Sacrifice");
                assert!(h.state().output.is_none());
                click(h, Role::RadioButton, "Brazen Borrower (#5)");
                click(h, Role::Button, "Sacrifice");
            },
            true,
        );
    }
}

#[test]
fn cabal_therapy_form_requires_target_sacrifice_and_later_nonland_name_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let target = if other == Player::One {
            "Player 1"
        } else {
            "Player 2"
        };
        let decisions = [
            (
                actor,
                Action::CastAlternative {
                    spell: ObjectId(1),
                    target: Target::Player(other),
                    alternative: AlternativePayment::FlashbackSacrificeCreature {
                        creature: ObjectId(2),
                    },
                },
            ),
            (actor, Action::Pass),
            (other, Action::Pass),
            (
                actor,
                Action::Resolve {
                    choice: ResolutionChoice::NameCard {
                        name: "Black Lotus".into(),
                    },
                },
            ),
        ];
        let case = Case {
            schema: 5,
            name: "cabal-therapy-offscreen".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Cabal Therapy v1".into(),
                file: file!().into(),
                method: "cabal_therapy_form".into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Cabal Therapy", actor, Zone::Graveyard),
                    ("Grizzly Bears", actor, Zone::Battlefield),
                    ("Brainstorm", other, Zone::Hand),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: decisions
                .into_iter()
                .map(|(actor, action)| Decision { actor, action })
                .collect(),
            assertions: vec![],
        };
        exercise_case(
            "Cabal Therapy flashback",
            &case,
            &defs,
            0,
            |game, actor| {
                Prompt::TargetedCast(
                    game.cast_prompt_for_payment(actor, ObjectId(1), true)
                        .unwrap(),
                )
            },
            |h| {
                h.get_by_label("Flashback — Sacrifice a creature you control");
                assert!(
                    h.query_by_role_and_label(Role::TextInput, "Card name")
                        .is_none()
                );
                click(h, Role::RadioButton, target);
                click(h, Role::Button, "Continue to payment");
                assert!(h.state().output.is_none());
                click(h, Role::RadioButton, "Grizzly Bears");
                click(h, Role::Button, "Cast spell");
            },
            true,
        );
        exercise_case(
            "Cabal Therapy naming",
            &case,
            &defs,
            3,
            |game, actor| {
                assert!(game.resolution_prompt(actor.opponent()).is_err());
                assert!(game.observe(actor).revealed_cards.is_empty());
                Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
            },
            |h| {
                h.get_by_label("Choose a nonland card name");
                let type_name = |h: &mut Harness<'_, FormState>, name| {
                    h.get_by_role_and_label(Role::TextInput, "Card name")
                        .focus();
                    h.run();
                    h.get_by_role_and_label(Role::TextInput, "Card name")
                        .type_text(name);
                    h.run();
                    click(h, Role::Button, "Confirm choice");
                };
                type_name(h, "Swamp");
                assert!(h.state().output.is_none());
                h.state_mut().form = Form::default();
                h.run();
                type_name(h, "Black Lotus");
            },
            false,
        );
    }
}

#[test]
fn borrower_form_labels_and_funds_the_targeted_adventure_in_both_seats() {
    use mtg_runner::session::Query;

    struct BorrowerForm {
        base: FormState,
        funding: Option<(Action, Vec<ManaUse>)>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/brazen-borrower/replay.json"
    ))
    .unwrap();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let mut setup = case.setup.clone().unwrap();
        if actor == Player::Two {
            setup.active = actor;
            for object in &mut setup.objects {
                object.owner = object.owner.opponent();
            }
        }
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let frame = Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(game.observe(actor)),
            prompt: None,
        };
        let mut harness = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, state: &mut BorrowerForm| {
                    let base = &mut state.base;
                    let intent = match (&base.prompt, &state.funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => base
                            .form
                            .show_payment(ui, &base.frame, prompt, action, uses),
                        _ => base.form.show_staged(ui, &base.frame, &base.prompt),
                    };
                    if intent.is_some() {
                        base.output = intent;
                    }
                },
                BorrowerForm {
                    base: FormState {
                        form: Form::default(),
                        frame,
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    funding: None,
                },
            );
        let before = game.snapshot().clone();
        harness.run();
        harness.get_by_role_and_label(Role::Button, "Cast creature: Brazen Borrower");
        harness
            .get_by_role_and_label(Role::Button, "Cast: Petty Theft")
            .click_accesskit();
        harness.run();
        let spell = ObjectId(1);
        assert!(matches!(
            harness.state_mut().base.output.take(),
            Some(Intent::Query(Query::TargetedCast(id))) if id == spell
        ));
        harness.state_mut().base.prompt =
            Prompt::TargetedCast(game.cast_prompt_for_payment(actor, spell, true).unwrap());
        harness.run();
        harness.get_by_label("Cast Petty Theft");
        for excluded in ["Grizzly Bears", "Forest", "Ponder"] {
            assert!(
                harness
                    .query_by_role_and_label(Role::RadioButton, excluded)
                    .is_none()
            );
        }
        harness
            .get_by_role_and_label(Role::RadioButton, "Goblin Piker")
            .click_accesskit();
        harness.run();
        for label in [
            "Continue to payment",
            "Island (#2): Add Blue",
            "Island (#3): Add Blue",
        ] {
            harness
                .get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            harness.run();
            let state = harness.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                state.base.output.take()
            else {
                panic!("expected payment query from {label}")
            };
            assert_eq!(
                *action,
                Action::Cast {
                    spell,
                    target: Target::Object(ObjectId(4)),
                    payment: [0; 6],
                }
            );
            state.base.prompt = Prompt::ManaPayment(
                game.mana_payment_prompt(actor, &action, &abilities)
                    .unwrap(),
            );
            state.funding = Some((*action, abilities));
            state.base.form.reset_payment();
            harness.run();
            harness.get_by_label("Fund the cast of Petty Theft");
        }
        assert_eq!(game.snapshot(), &before);
        harness
            .get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        harness.run();
        let Some(Intent::Submit(Response::Game(action))) = harness.state_mut().base.output.take()
        else {
            panic!("expected funded Adventure")
        };
        game.act(actor, &action).unwrap();
        let observer = game.observe(actor.opponent());
        let adventure = observer.stack.last().unwrap();
        assert_eq!(
            observer.characteristics[&adventure.object].name,
            "Petty Theft"
        );
        assert!(!observer.characteristics.contains_key(&spell));
    }
}

#[test]
fn pithing_needle_cast_and_name_forms_keep_the_named_mana_ability() {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Pithing Needle", actor, Zone::Hand),
                ("Forest", actor, Zone::Battlefield),
                ("Karakas", actor, Zone::Battlefield),
                ("Tamiyo, Inquisitive Student", opponent, Zone::Battlefield),
            ]
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .into(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let frame = Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(game.observe(actor)),
            prompt: None,
        };
        let mut h = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (s, funding): &mut (FormState, Option<(Action, Vec<ManaUse>)>)| {
                    let intent = match (&s.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => {
                            s.form.show_payment(ui, &s.frame, prompt, action, uses)
                        }
                        _ => s.form.show_staged(ui, &s.frame, &s.prompt),
                    };
                    if intent.is_some() {
                        s.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame,
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        h.run();
        h.get_by_role_and_label(Role::Button, "Activate: Karakas");
        h.get_by_role_and_label(Role::Button, "Cast: Pithing Needle")
            .click_accesskit();
        h.run();
        let Some(Intent::Query(Query::SpellCast(card))) = h.state_mut().0.output.take() else {
            panic!("expected Pithing Needle cast form");
        };
        h.state_mut().0.prompt = Prompt::SpellCast(
            game.spell_cast_prompt_for_payment(actor, card, true)
                .unwrap(),
        );
        h.run();
        let before = game.snapshot().clone();
        for label in ["Cast spell", "Forest (#2): Add Green"] {
            h.get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            h.run();
            let (s, funding) = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) = s.output.take()
            else {
                panic!("expected a funding query from {label}");
            };
            s.prompt = Prompt::ManaPayment(
                game.mana_payment_prompt(actor, &action, &abilities)
                    .unwrap(),
            );
            *funding = Some((*action, abilities));
            s.form.reset_payment();
            h.run();
        }
        assert_eq!(game.snapshot(), &before);
        h.get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected funded Pithing Needle");
        };
        game.act(actor, &action).unwrap();
        game.act(actor, &Action::Pass).unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        assert!(game.resolution_prompt(opponent).is_err());
        let s = &mut h.state_mut().0;
        s.frame.revision += 1;
        s.frame.game = Some(game.observe(actor));
        s.prompt = Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap());
        h.run();
        h.get_by_role_and_label(Role::TextInput, "Card name")
            .focus();
        h.run();
        h.get_by_role_and_label(Role::TextInput, "Card name")
            .type_text("Karakas");
        h.run();
        h.get_by_role_and_label(Role::Button, "Confirm choice")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected a submitted card name");
        };
        assert_eq!(
            action,
            Action::Resolve {
                choice: ResolutionChoice::NameCard {
                    name: "Karakas".into()
                }
            }
        );
        game.act(actor, &action).unwrap();
        let s = &mut h.state_mut().0;
        s.frame.revision += 1;
        s.frame.game = Some(game.observe(actor));
        s.prompt = Prompt::Priority(game.priority_prompt_for_payment(actor, true).unwrap());
        h.run();
        h.get_by_role_and_label(Role::Button, "Mana: Karakas");
        assert!(
            h.query_by_role_and_label(Role::Button, "Activate: Karakas")
                .is_none()
        );
    }
}

#[test]
fn chain_lightning_payment_and_optional_copy_forms_route_to_the_payer() {
    use mtg_runner::session::Query;

    struct ChainForm {
        base: FormState,
        funding: Option<(Action, Vec<ManaUse>)>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for caster in [Player::One, Player::Two] {
        let payer = caster.opponent();
        let objects = [
            ("Chain Lightning", caster, Zone::Hand),
            ("Mountain", caster, Zone::Battlefield),
            ("Mountain", payer, Zone::Battlefield),
            ("Mountain", payer, Zone::Battlefield),
        ]
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .into();
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: caster,
                life: [20; 2],
                objects,
            },
        )
        .unwrap();
        game.act(
            caster,
            &Action::TapLand {
                source: ObjectId(2),
                mana: Mana::Red,
            },
        )
        .unwrap();
        game.act(
            caster,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(payer),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        game.act(caster, &Action::Pass).unwrap();
        game.act(payer, &Action::Pass).unwrap();
        let resolution =
            |game: &Game<'_>| Prompt::Resolution(game.resolution_prompt(payer).unwrap().unwrap());
        let mut h = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, state: &mut ChainForm| {
                    let base = &mut state.base;
                    let intent = match (&base.prompt, &state.funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => base
                            .form
                            .show_payment(ui, &base.frame, prompt, action, uses),
                        _ => base.form.show_staged(ui, &base.frame, &base.prompt),
                    };
                    if intent.is_some() {
                        base.output = intent;
                    }
                },
                ChainForm {
                    base: FormState {
                        form: Form::default(),
                        frame: Frame {
                            revision: 0,
                            status: Status::Decision {
                                actor: payer,
                                control: Control::Human,
                            },
                            match_view: session.observe(payer).unwrap().match_view,
                            game: Some(game.observe(payer)),
                            prompt: None,
                        },
                        prompt: resolution(&game),
                        output: None,
                    },
                    funding: None,
                },
            );
        h.run();
        h.get_by_label("Pay mana for the option to copy");
        h.get_by_role_and_label(Role::Button, "Decline payment")
            .click_accesskit();
        h.run();
        assert!(matches!(
            h.state_mut().base.output.take(),
            Some(Intent::Submit(Response::Game(Action::Resolve {
                choice: ResolutionChoice::PayMana { payment: None },
            })))
        ));

        let before = game.snapshot().clone();
        for label in [
            "Pay mana",
            "Mountain (#3): Add Red",
            "Mountain (#4): Add Red",
        ] {
            h.get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            h.run();
            let state = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                state.base.output.take()
            else {
                panic!("expected a payment query from {label}");
            };
            assert_eq!(
                *action,
                Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some([0; 6])
                    },
                }
            );
            state.base.prompt = Prompt::ManaPayment(
                game.mana_payment_prompt(payer, &action, &abilities)
                    .unwrap(),
            );
            state.funding = Some((*action, abilities));
            state.base.form.reset_payment();
            h.run();
        }
        assert_eq!(game.snapshot(), &before);
        h.get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().base.output.take() else {
            panic!("expected confirmed resolution payment");
        };
        game.act(payer, &action).unwrap();
        assert_eq!(game.observe(payer).mana[payer.index()], [0; 6]);

        let state = h.state_mut();
        state.base.frame.revision += 1;
        state.base.frame.game = Some(game.observe(payer));
        state.base.prompt = resolution(&game);
        h.run();
        h.get_by_role_and_label(Role::RadioButton, "Keep the original target");
        h.get_by_role_and_label(Role::Button, "Decline copy")
            .click_accesskit();
        h.run();
        assert!(matches!(
            h.state_mut().base.output.take(),
            Some(Intent::Submit(Response::Game(Action::Resolve {
                choice: ResolutionChoice::DeclineCopy
            })))
        ));

        let caster_label = if caster == Player::One {
            "Player 1"
        } else {
            "Player 2"
        };
        h.get_by_role_and_label(Role::RadioButton, caster_label)
            .click_accesskit();
        h.run();
        h.get_by_role_and_label(Role::Button, "Confirm copy target")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().base.output.take() else {
            panic!("expected independently targeted copy");
        };
        assert_eq!(
            action,
            Action::Resolve {
                choice: ResolutionChoice::CopyTarget {
                    target: Some(Target::Player(caster))
                },
            }
        );
        game.act(payer, &action).unwrap();
        let view = game.observe(caster);
        assert!(view.resolving.is_none());
        assert_eq!(view.stack.len(), 1);
        assert_eq!(view.stack[0].controller, payer);
    }
}

#[test]
fn delver_form_submits_reveal_or_decline_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let base: Case =
        serde_json::from_str(include_str!("../../../fixtures/delver/replay.json")).unwrap();
    for seat in [Player::One, Player::Two] {
        for (card, reveal, label) in [
            ("Preordain", true, "Reveal and transform"),
            ("Preordain", false, "Keep private"),
            ("Island", true, "Reveal card"),
            ("Island", false, "Keep private"),
        ] {
            let mut case = base.clone();
            let setup = case.setup.as_mut().unwrap();
            setup.active = seat;
            for object in &mut setup.objects {
                object.owner = seat;
            }
            setup.objects[1].card = card.into();
            if seat == Player::Two {
                for decision in &mut case.decisions {
                    decision.actor = decision.actor.opponent();
                }
            }
            case.decisions[3].action = Action::Resolve {
                choice: ResolutionChoice::RevealTop { reveal },
            };
            exercise_case(
                "Delver upkeep",
                &case,
                &defs,
                3,
                |game, actor| {
                    assert_eq!(
                        game.resolution_prompt(actor.opponent()),
                        Err(Error::Priority)
                    );
                    Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
                },
                |h| {
                    h.get_by_label(card);
                    assert!(h.query_by_label("Forest").is_none());
                    click(h, Role::Button, label);
                },
                true,
            );
        }
    }
}

#[test]
fn powder_keg_forms_choose_fuse_and_pay_the_tap_sacrifice_cost_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let source = ObjectId(1);
        for (put, button) in [(true, "Add counters"), (false, "Decline counters")] {
            let case = Case {
                schema: 5,
                flow: Flow::BeginningTurns,
                name: "Powder Keg upkeep and activation".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "C03 Powder Keg v1".into(),
                    file: file!().into(),
                    method:
                        "powder_keg_forms_choose_fuse_and_pay_the_tap_sacrifice_cost_in_both_seats"
                            .into(),
                    license: "project".into(),
                },
                setup: Some(Setup {
                    active: actor,
                    life: [20; 2],
                    objects: [
                        ("Powder Keg", actor, Zone::Battlefield),
                        ("Forest", opponent, Zone::Library),
                        ("Stifle", opponent, Zone::Hand),
                    ]
                    .into_iter()
                    .map(|(card, owner, zone)| SetupObject {
                        card: card.into(),
                        owner,
                        zone,
                    })
                    .collect(),
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: [
                    (
                        actor,
                        Action::OrderTriggers {
                            abilities: vec![ObjectId(4)],
                        },
                    ),
                    (actor, Action::Pass),
                    (opponent, Action::Pass),
                    (
                        actor,
                        Action::Resolve {
                            choice: ResolutionChoice::PutCountersOnSource { put },
                        },
                    ),
                    (
                        actor,
                        Action::ActivateSacrifice {
                            source,
                            sacrifice: source,
                            payment: [0; 6],
                        },
                    ),
                ]
                .into_iter()
                .map(|(actor, action)| Decision { actor, action })
                .collect(),
                assertions: vec![],
            };
            exercise_case(
                "Powder Keg upkeep choice",
                &case,
                &defs,
                3,
                |game, actor| {
                    assert_eq!(
                        game.resolution_prompt(actor.opponent()),
                        Err(Error::Priority)
                    );
                    Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
                },
                |h| {
                    h.get_by_label("1 × Fuse");
                    assert!(h.query_by_label("Stifle").is_none());
                    click(h, Role::Button, button);
                },
                true,
            );
            exercise_case(
                "Powder Keg activation",
                &case,
                &defs,
                4,
                |game, actor| {
                    Prompt::SacrificeActivation(
                        game.sacrifice_activation_prompt(actor, source).unwrap(),
                    )
                },
                |h| click(h, Role::Button, "Tap and sacrifice"),
                true,
            );
        }
    }
}

#[test]
fn counterbalance_form_keeps_the_top_card_hidden_until_revealed() {
    let defs = mtg_cards::turn_scenario_definitions();
    for owner in [Player::One, Player::Two] {
        let caster = owner.opponent();
        for (reveal, button) in [(true, "Reveal top card"), (false, "Decline reveal")] {
            let case = Case {
                schema: 5,
                flow: Flow::Turns,
                name: "Counterbalance reveal".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "C03 Counterbalance windows v1".into(),
                    file: file!().into(),
                    method: "counterbalance_form_keeps_the_top_card_hidden_until_revealed".into(),
                    license: "project".into(),
                },
                setup: Some(Setup {
                    active: caster,
                    life: [20; 2],
                    objects: [
                        ("Mountain", caster, Zone::Battlefield),
                        ("Lightning Bolt", caster, Zone::Hand),
                        ("Counterbalance", owner, Zone::Battlefield),
                        ("Preordain", owner, Zone::Library),
                    ]
                    .into_iter()
                    .map(|(card, owner, zone)| SetupObject {
                        card: card.into(),
                        owner,
                        zone,
                    })
                    .collect(),
                }),
                opening: None,
                random_outcomes: vec![],
                assertions: vec![],
                decisions: [
                    (
                        caster,
                        Action::TapLand {
                            source: ObjectId(1),
                            mana: Mana::Red,
                        },
                    ),
                    (
                        caster,
                        Action::Cast {
                            spell: ObjectId(2),
                            target: Target::Player(owner),
                            payment: [0, 0, 0, 1, 0, 0],
                        },
                    ),
                    (caster, Action::Pass),
                    (owner, Action::Pass),
                    (
                        owner,
                        Action::Resolve {
                            choice: ResolutionChoice::RevealTop { reveal },
                        },
                    ),
                ]
                .into_iter()
                .map(|(actor, action)| Decision { actor, action })
                .collect(),
            };
            exercise_case(
                "Counterbalance reveal",
                &case,
                &defs,
                4,
                |game, actor| {
                    assert_eq!(game.resolution_prompt(caster), Err(Error::Priority));
                    Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
                },
                |h| {
                    h.get_by_label("Spell · Lightning Bolt");
                    assert!(h.query_by_label("Preordain").is_none());
                    click(h, Role::Button, button);
                },
                false,
            );
        }
    }
}

#[test]
fn blue_elemental_blast_form_announces_and_funds_both_modes_in_both_seats() {
    use mtg_runner::session::Query;

    struct BlastFormState {
        form: Form,
        frame: Frame,
        prompt: Prompt,
        output: Option<Intent>,
        funding: Option<(Action, Vec<ManaUse>)>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        for (mode, label, card) in [
            (0, "Counter target Red spell", "Dragon's Rage Channeler"),
            (1, "Destroy target Red permanent", "Goblin Piker"),
        ] {
            let opponent = actor.opponent();
            let objects = [
                ("Blue Elemental Blast", actor, Zone::Hand),
                ("Island", actor, Zone::Battlefield),
                ("Mountain", actor, Zone::Battlefield),
                ("Goblin Piker", opponent, Zone::Battlefield),
                ("Grizzly Bears", opponent, Zone::Battlefield),
                ("Mountain", opponent, Zone::Battlefield),
                ("Dragon's Rage Channeler", opponent, Zone::Hand),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect();
            let setup = Setup {
                active: opponent,
                life: [20; 2],
                objects,
            };
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            game.act(
                opponent,
                &Action::PayWithManaAbilities {
                    action: Box::new(Action::CastCreature {
                        spell: ObjectId(7),
                        payment: [0, 0, 0, 1, 0, 0],
                    }),
                    abilities: vec![ManaUse {
                        source: ObjectId(6),
                        mana: Mana::Red,
                    }],
                },
            )
            .unwrap();
            game.act(opponent, &Action::Pass).unwrap();
            let before = game.snapshot().clone();
            let spell = ObjectId(1);
            let target = Target::Object(if mode == 0 {
                game.observe(actor).stack[0].object
            } else {
                ObjectId(4)
            });
            let frame = Frame {
                revision: 0,
                status: Status::Decision {
                    actor,
                    control: Control::Human,
                },
                match_view: session.observe(actor).unwrap().match_view,
                game: Some(game.observe(actor)),
                prompt: None,
            };
            let mut h = Harness::builder()
                .with_size([600.0, 900.0])
                .with_context_setup(configure)
                .build_ui_state(
                    |ui, state: &mut BlastFormState| {
                        let intent = match (&state.prompt, &state.funding) {
                            (Prompt::ManaPayment(prompt), Some((action, abilities))) => state
                                .form
                                .show_payment(ui, &state.frame, prompt, action, abilities),
                            _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                        };
                        if intent.is_some() {
                            state.output = intent;
                        }
                    },
                    BlastFormState {
                        form: Form::default(),
                        frame,
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                        funding: None,
                    },
                );
            h.run();
            let announcement = Action::CastMode {
                spell,
                mode,
                target,
                payment: [0; 6],
            };
            let staged = vec![ManaUse {
                source: ObjectId(2),
                mana: Mana::Blue,
            }];
            for (role, label, expected_query) in [
                (
                    Role::Button,
                    "Choose mode: Blue Elemental Blast",
                    Query::Modal(spell),
                ),
                (Role::Button, label, Query::ModeCast { spell, mode }),
                (
                    Role::Button,
                    "Continue to payment",
                    Query::ManaPayment {
                        action: Box::new(announcement.clone()),
                        abilities: vec![],
                    },
                ),
                (
                    Role::Button,
                    "Mountain (#3): Add Red",
                    Query::ManaPayment {
                        action: Box::new(announcement.clone()),
                        abilities: vec![ManaUse {
                            source: ObjectId(3),
                            mana: Mana::Red,
                        }],
                    },
                ),
                (
                    Role::Button,
                    "Undo last mana ability",
                    Query::ManaPayment {
                        action: Box::new(announcement.clone()),
                        abilities: vec![],
                    },
                ),
                (
                    Role::Button,
                    "Island (#2): Add Blue",
                    Query::ManaPayment {
                        action: Box::new(announcement.clone()),
                        abilities: staged.clone(),
                    },
                ),
            ] {
                h.get_by_role_and_label(role, label).click_accesskit();
                h.run();
                let state = h.state_mut();
                let Some(Intent::Query(query)) = state.output.take() else {
                    panic!("expected query from {label}");
                };
                assert_eq!(query, expected_query);
                state.prompt = match query {
                    Query::Modal(spell) => {
                        Prompt::Modal(game.modal_prompt_for_payment(actor, spell, true).unwrap())
                    }
                    Query::ModeCast { spell, mode } => Prompt::ModeCast {
                        mode,
                        cast: game
                            .mode_cast_prompt_for_payment(actor, spell, mode, true)
                            .unwrap(),
                    },
                    Query::ManaPayment { action, abilities } => {
                        let prompt = game
                            .mana_payment_prompt(actor, &action, &abilities)
                            .unwrap();
                        state.funding = Some((*action, abilities));
                        Prompt::ManaPayment(prompt)
                    }
                    _ => unreachable!(),
                };
                state.form = Form::default();
                h.run();
                if matches!(h.state().prompt, Prompt::ModeCast { .. }) {
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                            .is_none()
                    );
                    h.get_by_role_and_label(Role::RadioButton, card)
                        .click_accesskit();
                    h.run();
                }
                if matches!(label, "Continue to payment" | "Mountain (#3): Add Red") {
                    h.get_by_role_and_label(Role::Button, "Confirm payment")
                        .click_accesskit();
                    h.run();
                    assert!(h.state().output.is_none());
                }
            }
            assert_eq!(game.snapshot(), &before);
            h.get_by_role_and_label(Role::Button, "Confirm payment")
                .click_accesskit();
            h.run();
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().output.take() else {
                panic!("expected funded modal cast");
            };
            assert_eq!(
                action,
                Action::PayWithManaAbilities {
                    action: Box::new(
                        announcement
                            .with_mana_allocation([0, 1, 0, 0, 0, 0])
                            .unwrap()
                    ),
                    abilities: staged,
                }
            );
            game.act(actor, &action).unwrap();
            assert!(matches!(
                game.observe(actor).stack.last().unwrap().kind,
                SpellKind::Modal { mode: chosen, target: selected, .. }
                    if (chosen, selected) == (mode, target)
            ));
        }
    }
}

#[test]
fn brotherhoods_end_forms_offer_both_modes_without_target_inputs() {
    untargeted_modal_form(
        "Brotherhood's End",
        &[
            "Deal 3 damage to each creature and each planeswalker",
            "Destroy all artifacts with mana value 3 or less",
        ],
    );
}

#[test]
fn edict_forms_offer_all_three_modes_without_target_inputs() {
    untargeted_modal_form(
        "Sheoldred's Edict",
        &[
            "Each opponent sacrifices a nontoken creature of their choice",
            "Each opponent sacrifices a creature token of their choice",
            "Each opponent sacrifices a planeswalker of their choice",
        ],
    );
}

#[test]
fn drown_in_the_loch_offers_the_two_modes_and_only_their_eligible_targets() {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let objects = [
            ("Drown in the Loch", caster, Zone::Hand),
            ("Island", caster, Zone::Battlefield),
            ("Swamp", caster, Zone::Battlefield),
            ("Lightning Bolt", opponent, Zone::Hand),
            ("Mountain", opponent, Zone::Battlefield),
            ("Delver of Secrets", opponent, Zone::Battlefield),
            ("Grizzly Bears", opponent, Zone::Battlefield),
            ("Forest", opponent, Zone::Graveyard),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect();
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: opponent,
                life: [20; 2],
                objects,
            },
        )
        .unwrap();
        game.act(
            opponent,
            &Action::PayWithManaAbilities {
                action: Box::new(Action::Cast {
                    spell: ObjectId(4),
                    target: Target::Player(caster),
                    payment: [0, 0, 0, 1, 0, 0],
                }),
                abilities: vec![ManaUse {
                    source: ObjectId(5),
                    mana: Mana::Red,
                }],
            },
        )
        .unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        let spell = ObjectId(1);
        let bolt = game.observe(caster).stack[0].object;
        for (mode, verb, kind, card, target) in [
            (0, "Counter", "spell", "Lightning Bolt", bolt),
            (1, "Destroy", "creature", "Delver of Secrets", ObjectId(6)),
        ] {
            let mut menu = staged_modal_panel(
                &game,
                &session,
                caster,
                Prompt::Modal(game.modal_prompt_for_payment(caster, spell, true).unwrap()),
            );
            let label = format!(
                "{verb} target {kind} with mana value up to the number of cards in its controller's graveyard"
            );
            click(&mut menu, Role::Button, &label);
            assert!(matches!(menu.state().output,
                Some(Intent::Query(Query::ModeCast { spell: selected, mode: chosen }))
                    if selected == spell && chosen == mode));
            let cast = game
                .mode_cast_prompt_for_payment(caster, spell, mode, true)
                .unwrap();
            let mut targets =
                staged_modal_panel(&game, &session, caster, Prompt::ModeCast { mode, cast });
            targets.run();
            assert!(
                targets
                    .query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                    .is_none()
            );
            click(&mut targets, Role::RadioButton, card);
            click(&mut targets, Role::Button, "Continue to payment");
            assert!(matches!(&targets.state().output,
            Some(Intent::Query(Query::ManaPayment { action, abilities }))
                if abilities.is_empty() && **action == Action::CastMode {
                    spell, mode, target: Target::Object(target), payment: [0; 6],
                }));
        }
    }
}

fn staged_modal_panel(
    game: &Game<'_>,
    session: &Session<'_>,
    actor: Player,
    prompt: Prompt,
) -> Harness<'static, FormState> {
    Harness::builder()
        .with_size([600.0, 850.0])
        .with_context_setup(configure)
        .build_ui_state(
            |ui, state: &mut FormState| {
                if let Some(intent) = state.form.show_staged(ui, &state.frame, &state.prompt) {
                    state.output = Some(intent);
                }
            },
            FormState {
                form: Form::default(),
                frame: Frame {
                    revision: 0,
                    status: Status::Decision {
                        actor,
                        control: Control::Human,
                    },
                    match_view: session.observe(actor).unwrap().match_view,
                    game: Some(game.observe(actor)),
                    prompt: Some(prompt.clone()),
                },
                prompt,
                output: None,
            },
        )
}

fn untargeted_modal_form(card: &str, labels: &[&str]) {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20; 2],
                objects: vec![SetupObject {
                    card: card.into(),
                    owner: actor,
                    zone: Zone::Hand,
                }],
            },
        )
        .unwrap();
        let spell = ObjectId(1);
        let panel = |prompt| staged_modal_panel(&game, &session, actor, prompt);
        for (mode, label) in labels.iter().enumerate() {
            let mut menu = panel(Prompt::Modal(
                game.modal_prompt_for_payment(actor, spell, true).unwrap(),
            ));
            click(&mut menu, Role::Button, label);
            assert!(matches!(menu.state().output,
                Some(Intent::Query(Query::ModeCast { spell: selected, mode: chosen }))
                    if selected == spell && chosen == mode));
            let cast = game
                .mode_cast_prompt_for_payment(actor, spell, mode, true)
                .unwrap();
            let mut form = panel(Prompt::ModeCast { mode, cast });
            form.run();
            assert!(form.query_by_label("Choose a target").is_none());
            click(&mut form, Role::Button, "Continue to payment");
            assert!(matches!(&form.state().output,
            Some(Intent::Query(Query::ManaPayment { action, abilities }))
                if abilities.is_empty() && **action == Action::CastModeWithTargets {
                    spell, mode, targets: vec![], payment: [0; 6],
                }));
        }
    }
}

#[test]
fn edict_form_requires_one_eligible_permanent_from_the_affected_seat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let chooser = caster.opponent();
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Sheoldred's Edict sacrifice form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Sheoldred's Edict form v1".into(),
                file: file!().into(),
                method: format!("{caster:?}"),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: caster,
                life: [20; 2],
                objects: [
                    ("Sheoldred's Edict", caster, Zone::Hand),
                    ("Swamp", caster, Zone::Battlefield),
                    ("Island", caster, Zone::Battlefield),
                    ("Fish Token", caster, Zone::Battlefield),
                    ("Soldier Token", chooser, Zone::Battlefield),
                    ("Soldier Token", chooser, Zone::Battlefield),
                    ("Delver of Secrets", chooser, Zone::Battlefield),
                ]
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .into(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor: caster,
                    action: Action::PayWithManaAbilities {
                        action: Box::new(Action::CastModeWithTargets {
                            spell: ObjectId(1),
                            mode: 1,
                            targets: vec![],
                            payment: [0, 1, 1, 0, 0, 0],
                        }),
                        abilities: vec![
                            ManaUse {
                                source: ObjectId(2),
                                mana: Mana::Black,
                            },
                            ManaUse {
                                source: ObjectId(3),
                                mana: Mana::Blue,
                            },
                        ],
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::Pass,
                },
                Decision {
                    actor: chooser,
                    action: Action::Pass,
                },
                Decision {
                    actor: chooser,
                    action: Action::Resolve {
                        choice: ResolutionChoice::SacrificePermanent {
                            permanent: ObjectId(6),
                        },
                    },
                },
            ],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| {
                assert_eq!(actor, chooser);
                assert!(game.resolution_prompt(caster).is_err());
                Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
            },
            |h| {
                h.get_by_label("Choose a creature token to sacrifice");
                assert!(
                    h.get_by_role_and_label(Role::Button, "Sacrifice")
                        .accesskit_node()
                        .is_disabled()
                );
                assert!(h.query_by_label("Choose a target").is_none());
                assert!(h.query_by_label("Fish Token (#4)").is_none());
                assert!(h.query_by_label("Delver of Secrets (#7)").is_none());
                click(h, Role::RadioButton, "Soldier Token (#5)");
                click(h, Role::RadioButton, "Soldier Token (#6)");
                click(h, Role::Button, "Sacrifice");
            },
            true,
        );
    }
}

#[test]
fn betrayal_form_requires_one_creature_from_the_targeted_opponent() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let creature = ObjectId(6);
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Strategic Betrayal exile form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Strategic Betrayal form v1".into(),
                file: file!().into(),
                method: format!("{caster:?}"),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: caster,
                life: [20; 2],
                objects: [
                    ("Strategic Betrayal", caster, Zone::Hand),
                    ("Swamp", caster, Zone::Battlefield),
                    ("Island", caster, Zone::Battlefield),
                    ("Fish Token", caster, Zone::Battlefield),
                    ("Fish Token", opponent, Zone::Battlefield),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                    ("Forest", opponent, Zone::Battlefield),
                    ("Ponder", opponent, Zone::Graveyard),
                ]
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .into(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor: caster,
                    action: Action::PayWithManaAbilities {
                        action: Box::new(Action::Cast {
                            spell: ObjectId(1),
                            target: Target::Player(opponent),
                            payment: [0, 1, 1, 0, 0, 0],
                        }),
                        abilities: vec![
                            ManaUse {
                                source: ObjectId(2),
                                mana: Mana::Black,
                            },
                            ManaUse {
                                source: ObjectId(3),
                                mana: Mana::Blue,
                            },
                        ],
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Resolve {
                        choice: ResolutionChoice::ExileCreature { creature },
                    },
                },
            ],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| {
                assert_eq!(actor, opponent);
                assert!(game.resolution_prompt(caster).is_err());
                Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
            },
            |h| {
                h.get_by_label("Choose a creature to exile");
                assert!(
                    h.get_by_role_and_label(Role::Button, "Exile")
                        .accesskit_node()
                        .is_disabled()
                );
                assert!(h.query_by_label("Choose a target").is_none());
                assert!(h.query_by_label("Fish Token (#4)").is_none());
                assert!(h.query_by_label("Forest (#7)").is_none());
                assert!(h.query_by_label("Ponder (#8)").is_none());
                click(h, Role::RadioButton, "Fish Token (#5)");
                click(h, Role::RadioButton, "Grizzly Bears (#6)");
                click(h, Role::Button, "Exile");
            },
            true,
        );
    }
}

#[test]
fn hunt_form_accepts_only_one_of_the_tied_highest_value_permanents() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "End of the Hunt exile form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "End of the Hunt form v1".into(),
                file: file!().into(),
                method: format!("{caster:?}"),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: caster,
                life: [20; 2],
                objects: [
                    ("End of the Hunt", caster, Zone::Hand),
                    ("Swamp", caster, Zone::Battlefield),
                    ("Island", caster, Zone::Battlefield),
                    ("Murktide Regent", caster, Zone::Battlefield),
                    ("Glowing One", opponent, Zone::Battlefield),
                    ("Chandra, Chill of Compliance", opponent, Zone::Battlefield),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                    ("Preordain", opponent, Zone::Graveyard),
                ]
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .into(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor: caster,
                    action: Action::PayWithManaAbilities {
                        action: Box::new(Action::Cast {
                            spell: ObjectId(1),
                            target: Target::Player(opponent),
                            payment: [0, 1, 1, 0, 0, 0],
                        }),
                        abilities: vec![
                            ManaUse {
                                source: ObjectId(2),
                                mana: Mana::Black,
                            },
                            ManaUse {
                                source: ObjectId(3),
                                mana: Mana::Blue,
                            },
                        ],
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Resolve {
                        choice: ResolutionChoice::ExilePermanent {
                            permanent: ObjectId(6),
                        },
                    },
                },
            ],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| {
                assert_eq!(actor, opponent);
                assert!(game.resolution_prompt(caster).is_err());
                Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
            },
            |h| {
                h.get_by_label(
                    "Choose a creature or planeswalker with the greatest mana value to exile",
                );
                assert!(
                    h.get_by_role_and_label(Role::Button, "Exile")
                        .accesskit_node()
                        .is_disabled()
                );
                for excluded in [
                    "Murktide Regent (#4)",
                    "Grizzly Bears (#7)",
                    "Preordain (#8)",
                ] {
                    assert!(h.query_by_label(excluded).is_none());
                }
                click(h, Role::RadioButton, "Glowing One (#5)");
                click(h, Role::RadioButton, "Chandra, Chill of Compliance (#6)");
                click(h, Role::Button, "Exile");
            },
            true,
        );
    }
}

#[test]
fn mystic_sanctuary_forms_announce_a_target_then_offer_both_resolution_choices() {
    let defs = mtg_cards::turn_scenario_definitions();
    for owner in [Player::One, Player::Two] {
        let opponent = owner.opponent();
        let setup = Setup {
            active: owner,
            life: [20; 2],
            objects: [
                ("Mystic Sanctuary", owner, Zone::Hand),
                ("Island", owner, Zone::Battlefield),
                ("Snow-Covered Island", owner, Zone::Battlefield),
                ("Volcanic Island", owner, Zone::Battlefield),
                ("Ponder", owner, Zone::Graveyard),
                ("Lightning Bolt", opponent, Zone::Graveyard),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let land = ObjectId(1);
        let target = ObjectId(5);
        let play = Action::PlayLand { land };
        let mut game = Game::with_turns_and_random(&defs, &setup, &[]).unwrap();
        game.act(owner, &play).unwrap();
        let prompt = game.trigger_target_prompt(owner).unwrap().unwrap();
        let mut case = Case {
            schema: 5,
            name: "mystic-sanctuary-form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Mystic Sanctuary forms v1".into(),
                file: file!().into(),
                method: format!("{owner:?}"),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor: owner,
                    action: play,
                },
                Decision {
                    actor: owner,
                    action: Action::ChooseTriggerTarget {
                        ability: prompt.ability.object,
                        target: Some(Target::Object(target)),
                    },
                },
                Decision {
                    actor: owner,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Pass,
                },
            ],
            assertions: vec![],
        };
        exercise_case(
            "Mystic Sanctuary trigger",
            &case,
            &defs,
            1,
            |game, actor| {
                Prompt::TriggerTarget(game.trigger_target_prompt(actor).unwrap().unwrap())
            },
            |h| {
                assert!(h.query_by_label("Choose no target").is_none());
                assert!(h.query_by_label("Lightning Bolt").is_none());
                click(h, Role::RadioButton, "Ponder");
                click(h, Role::Button, "Confirm trigger target");
            },
            false,
        );
        for (put_card, label) in [
            (true, "Put on top of library"),
            (false, "Leave in graveyard"),
        ] {
            case.decisions.push(Decision {
                actor: owner,
                action: Action::Resolve {
                    choice: ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card },
                },
            });
            exercise_case(
                "Mystic Sanctuary resolution",
                &case,
                &defs,
                4,
                |game, actor| Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap()),
                |h| {
                    assert!(h.query_by_label("Ponder is in your graveyard.").is_some());
                    click(h, Role::Button, label);
                },
                false,
            );
            case.decisions.pop();
        }
    }
}

#[test]
fn stormdrake_energy_form_submits_payment_or_sacrifice() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let setup = Setup {
            active: caster,
            life: [20; 2],
            objects: [
                ("Volatile Stormdrake", caster, Zone::Hand),
                ("Island", caster, Zone::Battlefield),
                ("Island", caster, Zone::Battlefield),
                ("Grizzly Bears", opponent, Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns_and_random(&defs, &setup, &[]).unwrap();
        let announce = Action::PayWithManaAbilities {
            action: Box::new(Action::CastCreature {
                spell: ObjectId(1),
                payment: [0, 2, 0, 0, 0, 0],
            }),
            abilities: [ObjectId(2), ObjectId(3)]
                .into_iter()
                .map(|source| ManaUse {
                    source,
                    mana: Mana::Blue,
                })
                .collect(),
        };
        let mut decisions = Vec::new();
        for (actor, action) in [
            (caster, announce),
            (caster, Action::Pass),
            (opponent, Action::Pass),
        ] {
            game.act(actor, &action).unwrap();
            decisions.push(Decision { actor, action });
        }
        let trigger = game.trigger_target_prompt(caster).unwrap().unwrap();
        decisions.extend([
            Decision {
                actor: caster,
                action: Action::ChooseTriggerTarget {
                    ability: trigger.ability.object,
                    target: Some(Target::Object(ObjectId(4))),
                },
            },
            Decision {
                actor: caster,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
        ]);
        for (pay, button) in [(true, "Pay 2 energy"), (false, "Sacrifice Grizzly Bears")] {
            let mut decisions = decisions.clone();
            let index = decisions.len();
            decisions.push(Decision {
                actor: caster,
                action: Action::Resolve {
                    choice: ResolutionChoice::PayEnergy { pay },
                },
            });
            let case = Case {
                schema: 5,
                flow: Flow::Turns,
                name: "Stormdrake payment form".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "1".into(),
                    file: file!().into(),
                    method: "stormdrake_energy_form_submits_payment_or_sacrifice".into(),
                    license: "project".into(),
                },
                setup: Some(setup.clone()),
                opening: None,
                random_outcomes: vec![],
                decisions,
                assertions: vec![],
            };
            exercise_case(
                "Volatile Stormdrake",
                &case,
                &defs,
                index,
                |game, actor| Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap()),
                |h| {
                    h.get_by_label("4 energy available");
                    click(h, Role::Button, button);
                },
                true,
            );
        }
    }
}

#[test]
fn overlapping_replacements_require_a_choice_and_submit_the_selected_source() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    use egui_kittest::kittest::NodeT;
    exercise(
        "graveyard-replacements/replacementManaCost.json",
        1,
        |g, p| Prompt::Replacement(g.replacement_prompt(p).unwrap().unwrap()),
        |h| {
            assert!(
                h.get_by_role_and_label(Role::Button, "Apply replacement")
                    .accesskit_node()
                    .is_disabled()
            );
            click(h, Role::RadioButton, "Rest in Peace (#1): Exile instead");
            click(h, Role::RadioButton, "Rest in Peace (#2): Exile instead");
            click(h, Role::Button, "Apply replacement");
        },
    );
}

#[test]
fn opening_permanent_controls_allow_placement_or_declining() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    for (index, label) in [
        (2, "Begin with Leyline of the Void on the battlefield"),
        (3, "Keep remaining cards in hand"),
    ] {
        exercise(
            "graveyard-replacements/leylineOpening.json",
            index,
            |g, p| Prompt::Opening(g.opening_prompt(p).unwrap().unwrap()),
            |h| click(h, Role::Button, label),
        );
    }
}

#[test]
fn revealed_hand_discard_and_lands_only_acknowledgment_submit_engine_choices() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    exercise(
        "thoughtseize/seizeChoosePonder.json",
        4,
        |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
        |h| {
            click(h, Role::RadioButton, "Ponder");
            click(h, Role::Button, "Confirm choice");
        },
    );
    exercise(
        "thoughtseize/seizeLands.json",
        4,
        |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
        |h| {
            click(h, Role::Button, "Confirm choice");
        },
    );
}

#[test]
fn duress_form_reveals_ineligible_cards_without_offering_them_in_either_seat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let (own_label, opponent_label) = if caster == Player::One {
            ("Player 1", "Player 2")
        } else {
            ("Player 2", "Player 1")
        };
        for eligible in [true, false] {
            let mut objects = vec![
                ("Duress", caster, Zone::Hand),
                ("Swamp", caster, Zone::Battlefield),
                ("Ornithopter", opponent, Zone::Hand),
                ("Dryad Arbor", opponent, Zone::Hand),
            ];
            if eligible {
                objects.push(("Brainstorm", opponent, Zone::Hand));
            }
            let case = Case {
                schema: 5,
                name: "duress-form".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "C03 Duress v1".into(),
                    file: file!().into(),
                    method: "duress_form".into(),
                    license: "project".into(),
                },
                flow: Flow::Turns,
                setup: Some(Setup {
                    active: caster,
                    life: [20; 2],
                    objects: objects
                        .into_iter()
                        .map(|(card, owner, zone)| SetupObject {
                            card: card.into(),
                            owner,
                            zone,
                        })
                        .collect(),
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: [
                    (
                        caster,
                        Action::TapLand {
                            source: ObjectId(2),
                            mana: Mana::Black,
                        },
                    ),
                    (
                        caster,
                        Action::Cast {
                            spell: ObjectId(1),
                            target: Target::Player(opponent),
                            payment: [0, 0, 1, 0, 0, 0],
                        },
                    ),
                    (caster, Action::Pass),
                    (opponent, Action::Pass),
                    (
                        caster,
                        Action::Resolve {
                            choice: ResolutionChoice::Discard {
                                card: eligible.then_some(ObjectId(5)),
                            },
                        },
                    ),
                ]
                .into_iter()
                .map(|(actor, action)| Decision { actor, action })
                .collect(),
                assertions: vec![],
            };
            exercise_case(
                "Duress target",
                &case,
                &defs,
                1,
                |game, actor| {
                    Prompt::TargetedCast(
                        game.cast_prompt_for_payment(actor, ObjectId(1), true)
                            .unwrap(),
                    )
                },
                |h| {
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, own_label)
                            .is_none()
                    );
                    click(h, Role::RadioButton, opponent_label);
                    click(h, Role::Button, "Continue to payment");
                },
                true,
            );
            exercise_case(
                "Duress revealed hand",
                &case,
                &defs,
                4,
                |game, actor| Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap()),
                |h| {
                    for card in ["Ornithopter", "Dryad Arbor"] {
                        h.get_by_label(card);
                        assert!(h.query_by_role_and_label(Role::RadioButton, card).is_none());
                    }
                    if eligible {
                        h.get_by_label("Choose one noncreature, nonland card to discard.");
                        assert!(
                            h.get_by_label("Confirm choice")
                                .accesskit_node()
                                .is_disabled()
                        );
                        click(h, Role::RadioButton, "Brainstorm");
                    } else {
                        h.get_by_label("No noncreature, nonland card can be discarded.");
                    }
                    click(h, Role::Button, "Confirm choice");
                },
                false,
            );
        }
    }
}

#[test]
fn alternative_cost_and_divided_damage_controls_submit_the_engine_actions() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    exercise(
        "force/forceCountersBolt.json",
        3,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, mtg_core::ObjectId(3)).unwrap()),
        |h| {
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::RadioButton, "Brainstorm");
            click(h, Role::Button, "Cast spell");
        },
    );
    exercise(
        "divided/pyroSplit.json",
        0,
        |g, p| Prompt::DividedDamage(g.divided_damage_prompt(p, mtg_core::ObjectId(1)).unwrap()),
        |h| {
            h.get_by_role_and_label(Role::SpinButton, "Grizzly Bears")
                .set_value_accesskit(1.0);
            h.get_by_role_and_label(Role::SpinButton, "Craw Wurm")
                .set_value_accesskit(3.0);
            h.run();
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::Button, "Cast divided damage");
        },
    );
}
#[test]
fn private_surveil_and_ordered_library_choices_submit_the_selected_cards() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    exercise(
        "surveil/surveilToGraveyard.json",
        3,
        |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
        |h| {
            click(h, Role::CheckBox, "Lightning Bolt");
            click(h, Role::Button, "Confirm choice");
        },
    );
    exercise(
        "cantrips/ponderReorder.json",
        4,
        |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
        |h| {
            h.query_all_by_role_and_label(Role::Button, "Up")
                .nth(2)
                .unwrap()
                .click_accesskit();
            h.run();
            h.query_all_by_role_and_label(Role::Button, "Up")
                .nth(1)
                .unwrap()
                .click_accesskit();
            h.run();
            click(h, Role::Button, "Confirm choice");
        },
    );
}

#[test]
fn preordain_form_submits_every_scry_partition_and_order() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    let ponder = ObjectId(3);
    let mountain = ObjectId(4);
    for actor in [Player::One, Player::Two] {
        for (selected, reverse, top, bottom) in [
            (&[][..], false, vec![ponder, mountain], vec![]),
            (&[], true, vec![mountain, ponder], vec![]),
            (&["Ponder"], false, vec![mountain], vec![ponder]),
            (&["Mountain"], false, vec![ponder], vec![mountain]),
            (
                &["Ponder", "Mountain"],
                false,
                vec![],
                vec![ponder, mountain],
            ),
            (
                &["Ponder", "Mountain"],
                true,
                vec![],
                vec![mountain, ponder],
            ),
        ] {
            let case = Case {
                schema: 5,
                flow: Flow::Turns,
                name: "Preordain scry form".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "C03 Preordain form v1".into(),
                    file: file!().into(),
                    method: "preordain_form_submits_every_scry_partition_and_order".into(),
                    license: "project".into(),
                },
                setup: Some(Setup {
                    active: actor,
                    life: [20; 2],
                    objects: [
                        ("Preordain", Zone::Hand),
                        ("Island", Zone::Battlefield),
                        ("Ponder", Zone::Library),
                        ("Mountain", Zone::Library),
                        ("Forest", Zone::Library),
                    ]
                    .map(|(card, zone)| SetupObject {
                        card: card.into(),
                        owner: actor,
                        zone,
                    })
                    .into(),
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: [
                    (
                        actor,
                        Action::TapForMana {
                            source: ObjectId(2),
                        },
                    ),
                    (
                        actor,
                        Action::CastSpell {
                            spell,
                            payment: [0, 1, 0, 0, 0, 0],
                        },
                    ),
                    (actor, Action::Pass),
                    (actor.opponent(), Action::Pass),
                    (
                        actor,
                        Action::Resolve {
                            choice: ResolutionChoice::Scry { top, bottom },
                        },
                    ),
                ]
                .into_iter()
                .map(|(actor, action)| Decision { actor, action })
                .collect(),
                assertions: vec![],
            };
            if selected.is_empty() && !reverse {
                exercise_case(
                    &case.name,
                    &case,
                    &defs,
                    1,
                    |g, p| {
                        Prompt::SpellCast(g.spell_cast_prompt_for_payment(p, spell, true).unwrap())
                    },
                    |h| click(h, Role::Button, "Cast spell"),
                    true,
                );
            }
            exercise_case(
                &case.name,
                &case,
                &defs,
                4,
                |g, p| {
                    assert_eq!(g.resolution_prompt(p.opponent()), Err(Error::Priority));
                    Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap())
                },
                |h| {
                    assert!(h.query_by_label("Forest").is_none());
                    for name in selected {
                        click(h, Role::CheckBox, name);
                    }
                    if reverse {
                        h.query_all_by_role_and_label(Role::Button, "Up")
                            .nth(1)
                            .unwrap()
                            .click_accesskit();
                        h.run();
                    }
                    click(h, Role::Button, "Confirm choice");
                },
                true,
            );
        }
    }
}

#[test]
fn private_cantrip_forms_submit_top_first_order_and_explicit_shuffle_choice() {
    use egui_kittest::kittest::NodeT;
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let resolution = |g: &Game<'_>, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap());
    exercise("cantrips/brainstormReturn.json", 4, resolution, |h| {
        click(h, Role::CheckBox, "Mountain");
        assert!(
            h.get_by_role_and_label(Role::Button, "Confirm choice")
                .accesskit_node()
                .is_disabled()
        );
        click(h, Role::CheckBox, "Craw Wurm");
        h.query_all_by_role_and_label(Role::Button, "Up")
            .nth(1)
            .unwrap()
            .click_accesskit();
        h.run();
        click(h, Role::Button, "Confirm choice");
    });
    for (file, label) in [
        ("cantrips/ponderReorder.json", "Keep library order"),
        ("cantrips/ponderExplicitShuffle.json", "Shuffle"),
    ] {
        exercise(file, 5, resolution, |h| click(h, Role::Button, label));
    }
}

#[test]
fn bounce_and_flow_forms_submit_nonland_target_and_ordered_partition() {
    use egui_kittest::kittest::NodeT;
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    exercise(
        "lessons/bounceOwn.json",
        1,
        |game, actor| Prompt::TargetedCast(game.cast_prompt(actor, mtg_core::ObjectId(2)).unwrap()),
        |h| {
            click(h, Role::RadioButton, "Grizzly Bears");
            click(h, Role::Button, "Cast spell");
        },
    );
    let resolution = |game: &Game<'_>, actor| {
        Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
    };
    exercise("lessons/flowOne.json", 5, resolution, |h| {
        assert!(
            h.get_by_role_and_label(Role::Button, "Confirm choice")
                .accesskit_node()
                .is_disabled()
        );
        click(h, Role::CheckBox, "Forest");
        h.query_all_by_role_and_label(Role::Button, "Up")
            .nth(1)
            .unwrap()
            .click_accesskit();
        h.run();
        click(h, Role::Button, "Confirm choice");
    });
    exercise("lessons/flowTwo.json", 5, resolution, |h| {
        click(h, Role::CheckBox, "Forest");
        assert!(
            h.get_by_role_and_label(Role::Button, "Confirm choice")
                .accesskit_node()
                .is_disabled()
        );
        click(h, Role::CheckBox, "Mountain");
        click(h, Role::Button, "Confirm choice");
    });
}

#[test]
fn replicate_count_updates_the_payment_before_committing_a_cast() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    exercise(
        "replicate/consignTwoCopies.json",
        5,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, mtg_core::ObjectId(3)).unwrap()),
        |h| {
            h.query_all_by_role(Role::RadioButton)
                .next()
                .unwrap()
                .click_accesskit();
            h.run();
            h.get_by_role_and_label(Role::SpinButton, "Additional copies (replicate)")
                .set_value_accesskit(2.0);
            h.run();
            click(h, Role::Button, "Cast spell");
        },
    );
}

#[test]
fn q02_replicate_and_divided_forms_preserve_announcements_and_copy_choices() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    use mtg_core::ObjectId;
    let resolution = |g: &Game<'_>, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap());
    let replicate = "replicate/consignTwoCopies.json";
    exercise_form(
        replicate,
        5,
        |g, p| Prompt::TargetedCast(g.cast_prompt_for_payment(p, ObjectId(3), true).unwrap()),
        |h| {
            click(h, Role::RadioButton, "Mishra's Bauble");
            h.get_by_role_and_label(Role::SpinButton, "Additional copies (replicate)")
                .set_value_accesskit(2.0);
            h.run();
            click(h, Role::Button, "Continue to payment");
        },
        true,
    );
    exercise(replicate, 8, resolution, |h| {
        click(
            h,
            Role::RadioButton,
            "Dragon's Rage Channeler — ability (#8)",
        );
        click(h, Role::Button, "Confirm copy target");
    });
    exercise(replicate, 9, resolution, |h| {
        click(h, Role::RadioButton, "Keep the original target");
        click(h, Role::Button, "Confirm copy target");
    });
    let divided = |g: &Game<'_>, p| {
        Prompt::DividedDamage(
            g.divided_damage_prompt_for_payment(p, ObjectId(1), true)
                .unwrap(),
        )
    };
    exercise_form(
        "divided/pyroMana.json",
        6,
        divided,
        |h| {
            h.get_by_role_and_label(Role::SpinButton, "Craw Wurm")
                .set_value_accesskit(4.0);
            h.run();
            click(h, Role::Button, "Continue to payment");
        },
        true,
    );
    exercise_form(
        "divided/pyroZeroTargets.json",
        0,
        divided,
        |h| {
            click(h, Role::CheckBox, "Use alternative cost");
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::Button, "Cast divided damage");
        },
        true,
    );
}

#[test]
fn flute_name_and_taxed_alternative_controls_submit_engine_validated_choices() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    exercise(
        "flute/fluteNamesUnsupported.json",
        4,
        |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
        |h| {
            h.get_by_role_and_label(Role::TextInput, "Card name")
                .focus();
            h.run();
            h.get_by_role_and_label(Role::TextInput, "Card name")
                .type_text("Black Lotus");
            h.run();
            click(h, Role::Button, "Confirm choice");
        },
    );
    exercise(
        "flute/fluteAlternativeForce.json",
        12,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, mtg_core::ObjectId(3)).unwrap()),
        |h| {
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::RadioButton, "Ponder");
            h.get_by_label("Additional mana required");
            click(h, Role::Button, "Cast spell");
        },
    );
}

#[test]
fn q02_counter_forms_submit_registered_costs_and_daze_decline() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    use mtg_core::ObjectId;
    exercise(
        "daze/dazeDeclined.json",
        3,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, ObjectId(4)).unwrap()),
        |h| {
            h.get_by_label("Return a land you control to its owner's hand");
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::RadioButton, "Island");
            click(h, Role::Button, "Cast spell");
        },
    );
    exercise(
        "daze/dazeDeclined.json",
        6,
        |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
        |h| click(h, Role::Button, "Decline payment"),
    );
    exercise(
        "negation/negationPitchBolt.json",
        3,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, ObjectId(3)).unwrap()),
        |h| {
            h.get_by_label("Exile a card from your hand");
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::RadioButton, "Brainstorm");
            click(h, Role::Button, "Cast spell");
        },
    );
    exercise(
        "negation/negationManaOwnTurn.json",
        7,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, ObjectId(3)).unwrap()),
        |h| {
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::Button, "Cast spell");
        },
    );
    exercise(
        "force/forceCountersBolt.json",
        3,
        |g, p| Prompt::TargetedCast(g.cast_prompt(p, ObjectId(3)).unwrap()),
        |h| {
            h.get_by_label("Pay 1 life and exile a card from your hand");
            click(h, Role::RadioButton, "Lightning Bolt");
            click(h, Role::RadioButton, "Brainstorm");
            click(h, Role::Button, "Cast spell");
        },
    );
}

#[test]
fn limited_fetch_form_exposes_only_the_engine_search_window() {
    for transferred in [false, true] {
        exercise_limited_fetch_form(transferred);
    }
}

#[test]
fn lantern_form_distinguishes_graveyards_and_sacrifice_abilities_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let blue = [0, 1, 0, 0, 0, 0];
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Soul-Guide Lantern decision forms".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Soul-Guide Lantern forms v1".into(),
                file: file!().into(),
                method:
                    "lantern_form_distinguishes_graveyards_and_sacrifice_abilities_in_both_seats"
                        .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Soul-Guide Lantern", actor, Zone::Hand),
                    ("Island", actor, Zone::Battlefield),
                    ("Island", actor, Zone::Battlefield),
                    ("Ponder", actor, Zone::Graveyard),
                    ("Ponder", other, Zone::Graveyard),
                    ("Lightning Bolt", other, Zone::Hand),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        let cast = Decision {
            actor,
            action: Action::PayWithManaAbilities {
                action: Box::new(Action::CastSpell {
                    spell: ObjectId(1),
                    payment: blue,
                }),
                abilities: vec![ManaUse {
                    source: ObjectId(2),
                    mana: Mana::Blue,
                }],
            },
        };
        let pass = |actor| Decision {
            actor,
            action: Action::Pass,
        };
        case.decisions.extend([cast, pass(actor), pass(other)]);
        let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
        for d in &case.decisions {
            game.act(d.actor, &d.action).unwrap();
        }
        let trigger = game.trigger_target_prompt(actor).unwrap().unwrap();
        case.decisions.push(Decision {
            actor,
            action: Action::ChooseTriggerTarget {
                ability: trigger.ability.object,
                target: Some(Target::Object(ObjectId(5))),
            },
        });
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| {
                Prompt::TriggerTarget(game.trigger_target_prompt(actor).unwrap().unwrap())
            },
            |h| {
                let number = actor.index() + 1;
                let other_number = other.index() + 1;
                h.get_by_role_and_label(
                    Role::RadioButton,
                    &format!("Ponder (#4) — Player {number}'s graveyard"),
                );
                assert!(h.query_by_label("Lightning Bolt").is_none());
                click(
                    h,
                    Role::RadioButton,
                    &format!("Ponder (#5) — Player {other_number}'s graveyard"),
                );
                click(h, Role::Button, "Confirm trigger target");
            },
            true,
        );
        case.decisions.extend([pass(actor), pass(other)]);
        let SpellKind::PendingTargetedTrigger { source, .. } = trigger.ability.kind else {
            panic!("expected a targeted entry trigger");
        };
        for (ability, label, button) in [
            (0, "Exile each opponent's graveyard", "Tap and sacrifice"),
            (1, "Draw a card", "Pay, tap and sacrifice"),
        ] {
            let mut path = case.clone();
            if ability == 1 {
                path.decisions.push(Decision {
                    actor,
                    action: Action::TapLand {
                        source: ObjectId(3),
                        mana: Mana::Blue,
                    },
                });
            }
            let choice = path.decisions.len();
            path.decisions.push(Decision {
                actor,
                action: Action::ActivateSacrificeOption {
                    source,
                    ability,
                    sacrifice: source,
                    payment: if ability == 1 { blue } else { [0; 6] },
                },
            });
            exercise_case(
                &path.name,
                &path,
                &defs,
                choice,
                |game, actor| {
                    Prompt::SacrificeActivation(
                        game.sacrifice_activation_prompt_for_payment(actor, source, true)
                            .unwrap(),
                    )
                },
                |h| {
                    assert!(h.query_by_label("Choose a target").is_none());
                    assert!(h.query_by_label("Lightning Bolt").is_none());
                    click(h, Role::RadioButton, label);
                    click(h, Role::Button, button);
                },
                true,
            );
        }
    }
}

#[test]
fn artifact_form_submits_a_player_target_for_tormods_crypt() {
    let defs = mtg_cards::turn_scenario_definitions();
    let source = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Tormod's Crypt activation form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Tormod's Crypt form v1".into(),
                file: file!().into(),
                method: "artifact_form_submits_a_player_target_for_tormods_crypt".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: vec![SetupObject {
                    card: "Tormod's Crypt".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                }],
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::ActivateArtifact {
                    source,
                    target: actor.opponent(),
                },
            }],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            |game, actor| {
                Prompt::ArtifactActivation(game.artifact_activation_prompt(actor, source).unwrap())
            },
            |h| {
                h.get_by_label("Choose target player");
                h.get_by_role_and_label(Role::RadioButton, "Player 1");
                h.get_by_role_and_label(Role::RadioButton, "Player 2");
                let opponent = if actor == Player::One {
                    "Player 2"
                } else {
                    "Player 1"
                };
                click(h, Role::RadioButton, opponent);
                click(h, Role::Button, "Activate ability");
            },
            true,
        );
    }
}

#[test]
fn spellbomb_form_offers_optional_black_payment_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let source = ObjectId(1);
    let swamp = ObjectId(2);
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        for pay in [true, false] {
            let case = Case {
                schema: 5,
                flow: Flow::Turns,
                name: "Nihil Spellbomb payment form".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "Nihil Spellbomb form v1".into(),
                    file: file!().into(),
                    method: "spellbomb_form_offers_optional_black_payment_in_both_seats".into(),
                    license: "project".into(),
                },
                setup: Some(Setup {
                    active: actor,
                    life: [20; 2],
                    objects: [
                        ("Nihil Spellbomb", Zone::Battlefield),
                        ("Swamp", Zone::Battlefield),
                        ("Forest", Zone::Library),
                    ]
                    .map(|(card, zone)| SetupObject {
                        card: card.into(),
                        owner: actor,
                        zone,
                    })
                    .into(),
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![
                    Decision {
                        actor,
                        action: Action::TapLand {
                            source: swamp,
                            mana: Mana::Black,
                        },
                    },
                    Decision {
                        actor,
                        action: Action::ActivateArtifact {
                            source,
                            target: other,
                        },
                    },
                    Decision {
                        actor,
                        action: Action::Pass,
                    },
                    Decision {
                        actor: other,
                        action: Action::Pass,
                    },
                    Decision {
                        actor,
                        action: Action::Resolve {
                            choice: ResolutionChoice::PayMana {
                                payment: pay.then_some([0, 0, 1, 0, 0, 0]),
                            },
                        },
                    },
                ],
                assertions: vec![],
            };
            exercise_case(
                &case.name,
                &case,
                &defs,
                4,
                |game, actor| Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap()),
                |h| {
                    h.get_by_label("Optional mana payment");
                    click(
                        h,
                        Role::Button,
                        if pay { "Pay mana" } else { "Decline payment" },
                    );
                },
                true,
            );
        }
    }
}

#[test]
fn ghost_vacuum_forms_distinguish_graveyards_and_announce_the_sacrifice_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    let source = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let make = |card: &str, owner, zone| SetupObject {
            card: card.into(),
            owner,
            zone,
        };
        let mut objects = vec![
            make("Ghost Vacuum", actor, Zone::Battlefield),
            make("Delver of Secrets", actor, Zone::Graveyard),
            make("Delver of Secrets", other, Zone::Graveyard),
            make("Delver of Secrets", other, Zone::Hand),
        ];
        objects.extend(std::iter::repeat_n(
            make("Island", actor, Zone::Battlefield),
            6,
        ));
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Ghost Vacuum activation forms".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Ghost Vacuum forms v1".into(),
                file: file!().into(),
                method: "ghost_vacuum_forms_distinguish_graveyards_and_announce_the_sacrifice_cost"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::ActivateArtifactExile {
                    source,
                    card: ObjectId(3),
                },
            }],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            |game, actor| {
                let prompt = game.artifact_activation_prompt(actor, source).unwrap();
                assert_eq!(
                    prompt.graveyard_targets.as_deref(),
                    Some(&[ObjectId(2), ObjectId(3)][..])
                );
                Prompt::ArtifactActivation(prompt)
            },
            |h| {
                h.get_by_label("Choose a card in a graveyard");
                let (mine, theirs) = if actor == Player::One { (1, 2) } else { (2, 1) };
                h.get_by_role_and_label(
                    Role::RadioButton,
                    &format!("Delver of Secrets (#2) — Player {mine}'s graveyard"),
                );
                click(
                    h,
                    Role::RadioButton,
                    &format!("Delver of Secrets (#3) — Player {theirs}'s graveyard"),
                );
                click(h, Role::Button, "Tap to exile the selected card");
            },
            true,
        );
        case.decisions = (5..=10)
            .map(|id| Decision {
                actor,
                action: Action::TapLand {
                    source: ObjectId(id),
                    mana: Mana::Blue,
                },
            })
            .collect();
        case.decisions.push(Decision {
            actor,
            action: Action::ActivateArtifactReturn {
                source,
                payment: [0, 6, 0, 0, 0, 0],
            },
        });
        exercise_case(
            &case.name,
            &case,
            &defs,
            6,
            |game, actor| {
                let prompt = game
                    .artifact_return_prompt_for_payment(actor, source, true)
                    .unwrap();
                assert_eq!(prompt.cost.generic, 6);
                Prompt::ArtifactReturn(prompt)
            },
            |h| {
                h.get_by_label("No linked creature cards in exile");
                click(h, Role::Button, "Tap and sacrifice");
            },
            true,
        );
    }
}

#[test]
fn unlicensed_hearse_forms_limit_graveyard_targets_and_require_crew_power() {
    let defs = mtg_cards::turn_scenario_definitions();
    let source = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let make = |card: &str, owner, zone| SetupObject {
            card: card.into(),
            owner,
            zone,
        };
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Unlicensed Hearse forms".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Unlicensed Hearse forms v1".into(),
                file: file!().into(),
                method: "unlicensed_hearse_forms_limit_graveyard_targets_and_require_crew_power"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: vec![
                    make("Unlicensed Hearse", actor, Zone::Battlefield),
                    make("Ponder", actor, Zone::Graveyard),
                    make("Ponder", other, Zone::Graveyard),
                    make("Ornithopter", other, Zone::Graveyard),
                    make("Preordain", other, Zone::Graveyard),
                    make("Counterspell", other, Zone::Hand),
                    make("Orcish Bowmasters", actor, Zone::Battlefield),
                    make("Delver of Secrets", actor, Zone::Battlefield),
                ],
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::ActivateArtifactExileCards {
                    source,
                    cards: vec![ObjectId(3), ObjectId(4)],
                },
            }],
            assertions: vec![],
        };
        let activate = |game: &Game<'_>, actor| {
            Prompt::ArtifactActivation(game.artifact_activation_prompt(actor, source).unwrap())
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            activate,
            |h| {
                let (mine, theirs) = if actor == Player::One { (1, 2) } else { (2, 1) };
                assert!(h.query_by_label("Counterspell").is_none());
                click(
                    h,
                    Role::CheckBox,
                    &format!("Ponder (#3) — Player {theirs}'s graveyard"),
                );
                assert!(
                    h.get_by_role_and_label(
                        Role::CheckBox,
                        &format!("Ponder (#2) — Player {mine}'s graveyard")
                    )
                    .accesskit_node()
                    .is_disabled()
                );
                click(
                    h,
                    Role::CheckBox,
                    &format!("Ornithopter (#4) — Player {theirs}'s graveyard"),
                );
                assert!(
                    h.get_by_role_and_label(
                        Role::CheckBox,
                        &format!("Preordain (#5) — Player {theirs}'s graveyard")
                    )
                    .accesskit_node()
                    .is_disabled()
                );
                click(h, Role::Button, "Tap to exile selected cards");
            },
            true,
        );
        case.decisions[0].action = Action::ActivateArtifactExileCards {
            source,
            cards: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            activate,
            |h| click(h, Role::Button, "Tap without exiling"),
            true,
        );
        case.decisions[0].action = Action::Crew {
            source,
            creatures: vec![ObjectId(7), ObjectId(8)],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            |game, actor| Prompt::Crew(game.crew_prompt(actor, source).unwrap()),
            |h| {
                assert!(
                    h.get_by_role_and_label(Role::Button, "Activate Crew")
                        .accesskit_node()
                        .is_disabled()
                );
                click(h, Role::CheckBox, "Orcish Bowmasters (#7) — 1 power");
                assert!(
                    h.get_by_role_and_label(Role::Button, "Activate Crew")
                        .accesskit_node()
                        .is_disabled()
                );
                click(h, Role::CheckBox, "Delver of Secrets (#8) — 1 power");
                click(h, Role::Button, "Activate Crew");
            },
            true,
        );
    }
}

#[test]
fn urzas_bauble_form_and_replay_show_the_look_only_to_its_actor() {
    use mtg_desktop::replay::{Content, GamePrompt, Replay};
    use mtg_replay::rules::{Expected, execute};

    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let source = ObjectId(1);
        let mut hand_sizes = [0; 2];
        hand_sizes[other.index()] = 2;
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Urza's Bauble private form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Urza's Bauble form v1".into(),
                file: file!().into(),
                method: "urzas_bauble_form_and_replay_show_the_look_only_to_its_actor".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Urza's Bauble", actor, Zone::Battlefield),
                    ("Ponder", other, Zone::Hand),
                    ("Forest", other, Zone::Hand),
                ]
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .to_vec(),
            }),
            opening: None,
            random_outcomes: vec![1],
            decisions: [
                (
                    actor,
                    Action::ActivateArtifact {
                        source,
                        target: other,
                    },
                ),
                (actor, Action::Pass),
                (other, Action::Pass),
                (
                    actor,
                    Action::Resolve {
                        choice: ResolutionChoice::AcknowledgeLook,
                    },
                ),
            ]
            .map(|(actor, action)| Decision { actor, action })
            .to_vec(),
            assertions: vec![Expected {
                checkpoint: 4,
                life: [20; 2],
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: Some(hand_sizes),
                library_sizes: Some([0; 2]),
            }],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap()),
            |h| {
                h.get_by_label("Forest");
                assert!(h.query_by_label("Ponder").is_none());
                assert!(h.query_all_by_role(Role::RadioButton).next().is_none());
                click(h, Role::Button, "Confirm choice");
            },
            false,
        );
        let record = execute(&case, &defs).unwrap();
        let mut replay = Replay::game(record, &defs).unwrap();
        replay.seek_game(1, 3).unwrap();
        replay.set_perspective(actor);
        let Content::Game(frame) = replay.frame().content else {
            panic!("expected game frame")
        };
        assert!(matches!(frame.prompt, Some(GamePrompt::Resolution(
            ResolutionPrompt::LookAtRandomHandCard { card, .. }
        )) if card.card == "Forest"));
        replay.set_perspective(other);
        let Content::Game(frame) = replay.frame().content else {
            panic!("expected game frame")
        };
        assert_eq!(frame.decision_actor, Some(actor));
        assert!(frame.prompt.is_none());
        assert!(frame.next_decision.unwrap().action.is_none());
    }
}

#[test]
fn channel_forms_announce_payment_and_keep_search_opt_in_separate() {
    use Player::{One as A, Two as B};
    use Zone::{Battlefield, Hand, Library};
    use egui_kittest::kittest::NodeT;

    let defs = mtg_cards::turn_scenario_definitions();
    let green = [0, 0, 0, 0, 2, 0];
    let tap = |source| Action::TapLand {
        source: ObjectId(source),
        mana: Mana::Green,
    };
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: "Boseiju channel form".into(),
        source: Source {
            engine: "project-original".into(),
            revision: "Boseiju staged forms v1".into(),
            file: file!().into(),
            method: "channel_forms_announce_payment_and_keep_search_opt_in_separate".into(),
            license: "project".into(),
        },
        setup: Some(Setup {
            active: A,
            life: [20; 2],
            objects: [
                ("Boseiju, Who Endures", A, Hand),
                ("Forest", A, Battlefield),
                ("Forest", A, Battlefield),
                ("Torpor Orb", B, Battlefield),
                ("Ponder", B, Library),
                ("Volcanic Island", B, Library),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        }),
        opening: None,
        random_outcomes: vec![],
        decisions: [
            (A, tap(2)),
            (A, tap(3)),
            (
                A,
                Action::ActivateChannel {
                    source: ObjectId(1),
                    target: Some(Target::Object(ObjectId(4))),
                    payment: green,
                },
            ),
            (A, Action::Pass),
            (B, Action::Pass),
            (
                B,
                Action::Resolve {
                    choice: ResolutionChoice::MaySearchLand { search: true },
                },
            ),
            (
                B,
                Action::Resolve {
                    choice: ResolutionChoice::SearchLand {
                        card: Some(ObjectId(6)),
                    },
                },
            ),
        ]
        .into_iter()
        .map(|(actor, action)| Decision { actor, action })
        .collect(),
        assertions: vec![],
    };
    exercise_case(
        &case.name,
        &case,
        &defs,
        2,
        |g, p| {
            Prompt::ChannelActivation(g.channel_prompt_for_payment(p, ObjectId(1), true).unwrap())
        },
        |h| {
            assert!(
                h.get_by_role_and_label(Role::Button, "Activate Channel")
                    .accesskit_node()
                    .is_disabled()
            );
            click(h, Role::RadioButton, "Torpor Orb");
            click(h, Role::Button, "Activate Channel");
        },
        true,
    );
    let search = |g: &Game<'_>, p: Player| {
        assert_eq!(g.resolution_prompt(p.opponent()), Err(Error::Priority));
        Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap())
    };
    exercise_case(
        &case.name,
        &case,
        &defs,
        5,
        search,
        |h| {
            assert!(h.query_by_label("Ponder").is_none());
            assert!(h.query_by_label("Volcanic Island").is_none());
            click(h, Role::Button, "Search library");
        },
        false,
    );
    exercise_case(
        &case.name,
        &case,
        &defs,
        6,
        search,
        |h| {
            assert!(
                h.query_by_role_and_label(Role::RadioButton, "Ponder")
                    .is_none()
            );
            click(h, Role::RadioButton, "Volcanic Island");
            click(h, Role::Button, "Confirm choice");
        },
        false,
    );
}

fn exercise_limited_fetch_form(transferred: bool) {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut static_abilities =
        std::collections::BTreeSet::from([StaticAbility::LimitLibrarySearch {
            player: SearchPlayer::Opponent,
            cards: 1,
        }]);
    if transferred {
        static_abilities.insert(StaticAbility::ChooseOpponentLibrarySearch);
    }
    defs.insert(
        "Archive Seal".into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities,
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    let actor = Player::One;
    let opponent = actor.opponent();
    let chooser = if transferred { opponent } else { actor };
    for selection in [Some(ObjectId(3)), None] {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "limited fetch form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "finite search window form".into(),
                file: file!().into(),
                method: "limited_fetch_form_exposes_only_the_engine_search_window".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Flooded Strand", actor, Zone::Battlefield),
                    ("Archive Seal", opponent, Zone::Battlefield),
                    ("Island", actor, Zone::Library),
                    ("Volcanic Island", actor, Zone::Library),
                    ("Ponder", actor, Zone::Library),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![0; if selection.is_some() { 1 } else { 2 }],
            decisions: [
                (
                    actor,
                    Action::ActivateFetch {
                        source: ObjectId(1),
                    },
                ),
                (actor, Action::Pass),
                (opponent, Action::Pass),
                (
                    chooser,
                    Action::Resolve {
                        choice: ResolutionChoice::SearchLand { card: selection },
                    },
                ),
            ]
            .into_iter()
            .map(|(actor, action)| Decision { actor, action })
            .collect(),
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |g, p| {
                assert_eq!(g.resolution_prompt(p.opponent()), Err(Error::Priority));
                Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap())
            },
            |h| {
                assert!(
                    h.query_by_role_and_label(Role::RadioButton, "Volcanic Island")
                        .is_none()
                );
                assert!(
                    h.query_by_role_and_label(Role::RadioButton, "Ponder")
                        .is_none()
                );
                if selection.is_none() {
                    use egui_kittest::kittest::NodeT;
                    click(h, Role::RadioButton, "Island");
                    let Prompt::Resolution(ResolutionPrompt::SearchLand { cards, .. }) =
                        &mut h.state_mut().prompt
                    else {
                        panic!("expected a fetch prompt");
                    };
                    cards.clear();
                    h.run();
                    assert!(
                        h.get_by_role_and_label(Role::Button, "Confirm choice")
                            .accesskit_node()
                            .is_disabled()
                    );
                }
                let label = if selection.is_some() {
                    "Island"
                } else {
                    "Find no card"
                };
                click(h, Role::RadioButton, label);
                click(h, Role::Button, "Confirm choice");
            },
            false,
        );
    }
}

#[test]
fn meltdown_form_announces_x_before_funding_in_both_seats() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let spell = ObjectId(1);
        let mut objects = vec![SetupObject {
            card: "Meltdown".into(),
            owner: actor,
            zone: Zone::Hand,
        }];
        objects.extend((0..3).map(|_| SetupObject {
            card: "Mountain".into(),
            owner: actor,
            zone: Zone::Battlefield,
        }));
        let mut decisions = (2..=4)
            .map(|source| Decision {
                actor,
                action: Action::TapLand {
                    source: ObjectId(source),
                    mana: Mana::Red,
                },
            })
            .collect::<Vec<_>>();
        decisions.push(Decision {
            actor,
            action: Action::CastSpellWithX {
                spell,
                x: 2,
                payment: [0, 0, 0, 3, 0, 0],
            },
        });
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("meltdown-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Meltdown form v1".into(),
                file: file!().into(),
                method: "meltdown_form_announces_x_before_funding_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |g, p| Prompt::SpellCast(g.spell_cast_prompt_for_payment(p, spell, true).unwrap()),
            |h| {
                h.get_by_role_and_label(Role::SpinButton, "Choose X")
                    .set_value_accesskit(2.0);
                h.run();
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn engineered_explosives_forms_fund_sunburst_and_self_sacrifice_in_both_seats() {
    use mtg_core::CounterKind;
    use mtg_runner::session::Query;

    type FundingForm = (FormState, Option<(Action, Vec<ManaUse>)>);
    fn click_button(h: &mut Harness<'_, FundingForm>, label: &str) {
        h.get_by_role_and_label(Role::Button, label)
            .click_accesskit();
        h.run();
    }
    fn payment(
        h: &mut Harness<'_, FundingForm>,
        game: &Game<'_>,
        actor: Player,
        labels: &[&str],
    ) -> Action {
        let before = game.snapshot().clone();
        for (index, label) in labels.iter().enumerate() {
            click_button(h, label);
            let (state, funding) = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
            else {
                panic!("expected a staged payment query")
            };
            let prompt = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            assert_eq!(prompt.cost.generic, 2);
            assert_eq!(abilities.len(), index);
            state.prompt = Prompt::ManaPayment(prompt);
            state.form.reset_payment();
            *funding = Some((*action, abilities));
            h.run();
            assert_eq!(
                h.get_by_role_and_label(Role::Button, "Confirm payment")
                    .accesskit_node()
                    .is_disabled(),
                index < labels.len() - 1
            );
        }
        assert_eq!(game.snapshot(), &before);
        click_button(h, "Confirm payment");
        let Some(Intent::Submit(Response::Game(funded))) = h.state_mut().0.output.take() else {
            panic!("expected a funded action")
        };
        funded
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Engineered Explosives", actor, Zone::Hand),
                ("Island", actor, Zone::Battlefield),
                ("Mountain", actor, Zone::Battlefield),
                ("Swamp", actor, Zone::Battlefield),
                ("Swamp", actor, Zone::Battlefield),
                ("Grizzly Bears", opponent, Zone::Battlefield),
                ("Lightning Bolt", opponent, Zone::Hand),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let frame = |game: &Game<'_>| Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(game.observe(actor)),
            prompt: None,
        };
        let mut h = Harness::builder()
            .with_size([650.0, 950.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (state, funding): &mut FundingForm| {
                    let intent = match (&state.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, uses),
                        _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                    };
                    if intent.is_some() {
                        state.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame: frame(&game),
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        h.run();
        click_button(&mut h, "Cast: Engineered Explosives");
        let Some(Intent::Query(Query::SpellCast(spell))) = h.state_mut().0.output.take() else {
            panic!("expected artifact cast")
        };
        h.state_mut().0.prompt = Prompt::SpellCast(
            game.spell_cast_prompt_for_payment(actor, spell, true)
                .unwrap(),
        );
        h.run();
        h.get_by_role_and_label(Role::SpinButton, "Choose X")
            .set_value_accesskit(2.0);
        h.run();
        let funded = payment(
            &mut h,
            &game,
            actor,
            &[
                "Continue to payment",
                "Island (#2): Add Blue",
                "Mountain (#3): Add Red",
            ],
        );
        h.get_by_label("X = 2");
        let Action::PayWithManaAbilities { ref action, .. } = funded else {
            unreachable!()
        };
        assert_eq!(
            **action,
            Action::CastSpellWithX {
                spell,
                x: 2,
                payment: [0, 1, 0, 1, 0, 0]
            }
        );
        game.act(actor, &funded).unwrap();
        game.act(actor, &Action::Pass).unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        let view = game.observe(actor);
        let source = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Engineered Explosives" && o.zone == Zone::Battlefield)
            .unwrap();
        assert_eq!(source.counters[&CounterKind::Charge], 2);
        let (state, funding) = h.state_mut();
        state.frame = frame(&game);
        state.prompt = Prompt::Priority(game.priority_prompt_for_payment(actor, true).unwrap());
        state.form = Form::default();
        *funding = None;
        h.run();
        click_button(&mut h, "Activate: Engineered Explosives");
        let Some(Intent::Query(Query::SacrificeActivation(id))) = h.state_mut().0.output.take()
        else {
            panic!("expected sacrifice activation")
        };
        assert_eq!(id, source.id);
        h.state_mut().0.prompt = Prompt::SacrificeActivation(
            game.sacrifice_activation_prompt_for_payment(actor, id, true)
                .unwrap(),
        );
        h.run();
        h.get_by_label("Sacrifice Engineered Explosives");
        assert!(h.query_by_label("Choose a target").is_none());
        assert!(h.query_by_label("Lightning Bolt").is_none());
        let funded = payment(
            &mut h,
            &game,
            actor,
            &[
                "Pay and sacrifice",
                "Swamp (#4): Add Black",
                "Swamp (#5): Add Black",
            ],
        );
        let Action::PayWithManaAbilities { ref action, .. } = funded else {
            unreachable!()
        };
        assert_eq!(
            **action,
            Action::ActivateSacrifice {
                source: id,
                sacrifice: id,
                payment: [0, 0, 2, 0, 0, 0]
            }
        );
        game.act(actor, &funded).unwrap();
        assert!(
            game.observe(actor)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Engineered Explosives" && o.zone == Zone::Graveyard)
        );
        game.act(actor, &Action::Pass).unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        assert!(
            game.observe(actor)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Grizzly Bears" && o.zone == Zone::Graveyard)
        );
    }
}

#[test]
fn fire_magic_form_announces_firaga_before_funding_in_both_seats() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let spell = ObjectId(1);
        let mut objects = vec![SetupObject {
            card: "Fire Magic".into(),
            owner: actor,
            zone: Zone::Hand,
        }];
        objects.extend((0..6).map(|_| SetupObject {
            card: "Mountain".into(),
            owner: actor,
            zone: Zone::Battlefield,
        }));
        let mut decisions: Vec<_> = (2..=7)
            .map(|id| Decision {
                actor,
                action: Action::TapLand {
                    source: ObjectId(id),
                    mana: Mana::Red,
                },
            })
            .collect();
        decisions.push(Decision {
            actor,
            action: Action::CastTiered {
                spell,
                mode: 2,
                payment: [0, 0, 0, 6, 0, 0],
            },
        });
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("fire-magic-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Fire Magic form v1".into(),
                file: file!().into(),
                method: "fire_magic_form_announces_firaga_before_funding_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            6,
            |g, p| Prompt::TieredCast(g.tiered_prompt_for_payment(p, spell, true).unwrap()),
            |h| {
                assert!(h.state().output.is_none());
                click(
                    h,
                    Role::RadioButton,
                    "Firaga · {5} additional · 3 damage to each creature",
                );
                click(
                    h,
                    Role::RadioButton,
                    "Fira · {2} additional · 2 damage to each creature",
                );
                click(
                    h,
                    Role::RadioButton,
                    "Firaga · {5} additional · 3 damage to each creature",
                );
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn submerge_form_casts_without_choosing_a_land_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    let target = ObjectId(4);
    for actor in [Player::One, Player::Two] {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("submerge-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Submerge form v1".into(),
                file: file!().into(),
                method: "submerge_form_casts_without_choosing_a_land_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Submerge", actor, Zone::Hand),
                    ("Island", actor, Zone::Battlefield),
                    ("Forest", actor.opponent(), Zone::Battlefield),
                    ("Grizzly Bears", actor.opponent(), Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::CastAlternative {
                    spell,
                    target: Target::Object(target),
                    alternative: AlternativePayment::WithoutManaCost,
                },
            }],
            assertions: vec![],
        };
        for staged in [false, true] {
            exercise_case(
                &case.name,
                &case,
                &defs,
                0,
                |g, p| Prompt::TargetedCast(g.cast_prompt_for_payment(p, spell, staged).unwrap()),
                |h| {
                    click(h, Role::RadioButton, "Grizzly Bears");
                    if staged {
                        click(h, Role::CheckBox, "Use alternative cost");
                    }
                    h.get_by_role_and_label(Role::Label, "Cast without paying the mana cost");
                    click(h, Role::Button, "Cast spell");
                },
                staged,
            );
        }
    }
}

#[test]
fn snuff_out_form_announces_four_life_and_a_nonblack_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("snuff-out-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Snuff Out form v1".into(),
                file: file!().into(),
                method: "snuff_out_form_announces_four_life_and_a_nonblack_target".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Snuff Out", actor, Zone::Hand),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Grizzly Bears", actor.opponent(), Zone::Battlefield),
                    ("Child of Night", actor.opponent(), Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::CastAlternative {
                    spell,
                    target: Target::Object(ObjectId(3)),
                    alternative: AlternativePayment::PayLife,
                },
            }],
            assertions: vec![],
        };
        for staged in [false, true] {
            exercise_case(
                &case.name,
                &case,
                &defs,
                0,
                |g, p| Prompt::TargetedCast(g.cast_prompt_for_payment(p, spell, staged).unwrap()),
                |h| {
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, "Child of Night")
                            .is_none()
                    );
                    click(h, Role::RadioButton, "Grizzly Bears");
                    if staged {
                        click(h, Role::CheckBox, "Use alternative cost");
                    }
                    h.get_by_role_and_label(Role::Label, "Pay 4 life");
                    click(h, Role::Button, "Cast spell");
                },
                staged,
            );
        }
    }
}

#[test]
fn massacre_form_offers_printed_and_alternative_payment_without_a_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("massacre-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Massacre form v1".into(),
                file: file!().into(),
                method: "massacre_form_offers_printed_and_alternative_payment_without_a_target"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Massacre", actor, Zone::Hand),
                    ("Underground Sea", actor, Zone::Battlefield),
                    ("Tundra", actor.opponent(), Zone::Battlefield),
                    ("Grizzly Bears", actor.opponent(), Zone::Battlefield),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Mountain", actor, Zone::Battlefield),
                    ("Mountain", actor, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::CastSpellPaid {
                    spell,
                    payment: CastPayment::Alternative(AlternativePayment::WithoutManaCost),
                },
            }],
            assertions: vec![],
        };
        for staged in [false, true] {
            exercise_case(
                &case.name,
                &case,
                &defs,
                0,
                |g, actor| {
                    Prompt::SpellCast(
                        g.spell_cast_prompt_for_payment(actor, spell, staged)
                            .unwrap(),
                    )
                },
                |h| {
                    if staged {
                        click(h, Role::CheckBox, "Use alternative cost");
                    }
                    h.get_by_role_and_label(Role::Label, "Cast without paying the mana cost");
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                            .is_none()
                    );
                    click(h, Role::Button, "Cast spell");
                },
                staged,
            );
        }
        case.decisions = [
            (2, Mana::Black),
            (5, Mana::Black),
            (6, Mana::Red),
            (7, Mana::Red),
        ]
        .into_iter()
        .map(|(source, mana)| Decision {
            actor,
            action: Action::TapLand {
                source: ObjectId(source),
                mana,
            },
        })
        .chain([Decision {
            actor,
            action: Action::CastSpell {
                spell,
                payment: [0, 0, 2, 2, 0, 0],
            },
        }])
        .collect();
        exercise_case(
            &case.name,
            &case,
            &defs,
            4,
            |g, actor| {
                Prompt::SpellCast(g.spell_cast_prompt_for_payment(actor, spell, true).unwrap())
            },
            |h| click(h, Role::Button, "Continue to payment"),
            true,
        );
    }
}

#[test]
fn once_upon_a_time_form_submits_the_alternative_and_private_keep_choices() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("once-upon-a-time-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Once Upon a Time form v1".into(),
                file: file!().into(),
                method: "once_upon_a_time_form_submits_the_alternative_and_private_keep_choices"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Once Upon a Time", Zone::Hand),
                    ("Ponder", Zone::Library),
                    ("Grizzly Bears", Zone::Library),
                    ("Forest", Zone::Library),
                ]
                .map(|(card, zone)| SetupObject {
                    card: card.into(),
                    owner: actor,
                    zone,
                })
                .into(),
            }),
            opening: None,
            random_outcomes: vec![0, 0],
            decisions: vec![
                Decision {
                    actor,
                    action: Action::CastSpellPaid {
                        spell,
                        payment: CastPayment::Alternative(AlternativePayment::WithoutManaCost),
                    },
                },
                Decision {
                    actor,
                    action: Action::Pass,
                },
                Decision {
                    actor: actor.opponent(),
                    action: Action::Pass,
                },
            ],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            0,
            |g, p| Prompt::SpellCast(g.spell_cast_prompt_for_payment(p, spell, true).unwrap()),
            |h| {
                click(h, Role::CheckBox, "Use alternative cost");
                h.get_by_role_and_label(Role::Label, "Cast without paying the mana cost");
                click(h, Role::Button, "Cast spell");
            },
            true,
        );
        for (label, card) in [
            ("Keep no card", None),
            ("Grizzly Bears", Some(ObjectId(3))),
            ("Forest", Some(ObjectId(4))),
        ] {
            case.decisions.push(Decision {
                actor,
                action: Action::Resolve {
                    choice: ResolutionChoice::RevealAndKeep { card },
                },
            });
            exercise_case(
                &case.name,
                &case,
                &defs,
                3,
                |g, p| Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap()),
                |h| {
                    click(h, Role::RadioButton, label);
                    click(h, Role::Button, "Confirm choice");
                },
                true,
            );
            case.decisions.pop();
        }
    }
}

#[test]
fn silent_gravestone_form_announces_untargeted_payment_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let source = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("silent-gravestone-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Silent Gravestone form v1".into(),
                file: file!().into(),
                method: "silent_gravestone_form_announces_untargeted_payment_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: ["Silent Gravestone", "Island", "Island", "Island", "Island"]
                    .into_iter()
                    .map(|card| SetupObject {
                        card: card.into(),
                        owner: actor,
                        zone: Zone::Battlefield,
                    })
                    .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: (2..=5)
                .map(|id| Decision {
                    actor,
                    action: Action::TapLand {
                        source: ObjectId(id),
                        mana: Mana::Blue,
                    },
                })
                .chain([Decision {
                    actor,
                    action: Action::ActivateTapAbility {
                        source,
                        payment: [0, 4, 0, 0, 0, 0],
                    },
                }])
                .collect(),
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            4,
            |g, p| {
                assert_eq!(g.priority_prompt(p).unwrap().tap_ability_sources, [source]);
                Prompt::TapActivation(g.tap_ability_prompt_for_payment(p, source, true).unwrap())
            },
            |h| {
                h.get_by_label(
                    "Exile this permanent and all cards from all graveyards, then draw a card",
                );
                click(h, Role::Button, "Pay and tap");
            },
            true,
        );
    }
}

#[test]
fn reverent_silence_form_offers_opponent_life_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("reverent-silence-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Reverent Silence form v1".into(),
                file: file!().into(),
                method: "reverent_silence_form_offers_opponent_life_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Reverent Silence", actor, Zone::Hand),
                    ("Forest", actor, Zone::Battlefield),
                    ("Up the Beanstalk", actor.opponent(), Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![Decision {
                actor,
                action: Action::CastSpellPaid {
                    spell,
                    payment: CastPayment::Alternative(AlternativePayment::OpponentGainsLife),
                },
            }],
            assertions: vec![],
        };
        for staged in [false, true] {
            exercise_case(
                &case.name,
                &case,
                &defs,
                0,
                |g, actor| {
                    Prompt::SpellCast(
                        g.spell_cast_prompt_for_payment(actor, spell, staged)
                            .unwrap(),
                    )
                },
                |h| {
                    if staged {
                        click(h, Role::CheckBox, "Use alternative cost");
                    }
                    h.get_by_role_and_label(Role::Label, "Have your opponent gain 6 life");
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, "Up the Beanstalk")
                            .is_none()
                    );
                    click(h, Role::Button, "Cast spell");
                },
                staged,
            );
        }
        case.setup
            .as_mut()
            .unwrap()
            .objects
            .extend(std::iter::repeat_n(
                SetupObject {
                    card: "Plains".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                },
                3,
            ));
        case.decisions = [
            (2, Mana::Green),
            (4, Mana::White),
            (5, Mana::White),
            (6, Mana::White),
        ]
        .into_iter()
        .map(|(source, mana)| Decision {
            actor,
            action: Action::TapLand {
                source: ObjectId(source),
                mana,
            },
        })
        .chain([Decision {
            actor,
            action: Action::CastSpell {
                spell,
                payment: [3, 0, 0, 0, 1, 0],
            },
        }])
        .collect();
        exercise_case(
            &case.name,
            &case,
            &defs,
            4,
            |g, actor| {
                Prompt::SpellCast(g.spell_cast_prompt_for_payment(actor, spell, true).unwrap())
            },
            |h| click(h, Role::Button, "Continue to payment"),
            true,
        );
    }
}

#[test]
fn murktide_funding_form_selects_public_graveyard_cards_in_both_seats() {
    use mtg_runner::session::Query;

    struct PaymentState {
        form: Form,
        frame: Frame,
        prompt: ManaPaymentPrompt,
        announcement: Action,
        abilities: Vec<ManaUse>,
        output: Option<Intent>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let objects = [
            ("Murktide Regent", actor, Zone::Hand),
            ("Island", actor, Zone::Battlefield),
            ("Island", actor, Zone::Battlefield),
            ("Lightning Bolt", actor, Zone::Graveyard),
            ("Ponder", actor, Zone::Graveyard),
            ("Daze", actor, Zone::Graveyard),
            ("Forest", actor, Zone::Graveyard),
            ("Swamp", actor, Zone::Graveyard),
            ("Mountain", actor, Zone::Graveyard),
            ("Brainstorm", opponent, Zone::Graveyard),
            ("Pyroclasm", opponent, Zone::Hand),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect();
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects,
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let announcement = Action::CastCreature {
            spell: ObjectId(1),
            payment: [0; 6],
        };
        let before = game.snapshot().clone();
        let mut h = Harness::builder()
            .with_size([650.0, 950.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, s: &mut PaymentState| {
                    if let Some(intent) =
                        s.form
                            .show_payment(ui, &s.frame, &s.prompt, &s.announcement, &s.abilities)
                    {
                        s.output = Some(intent);
                    }
                },
                PaymentState {
                    form: Form::default(),
                    frame: Frame {
                        revision: 0,
                        status: Status::Decision {
                            actor,
                            control: Control::Human,
                        },
                        match_view: session.observe(actor).unwrap().match_view,
                        game: Some(game.observe(actor)),
                        prompt: None,
                    },
                    prompt: game.mana_payment_prompt(actor, &announcement, &[]).unwrap(),
                    announcement: announcement.clone(),
                    abilities: vec![],
                    output: None,
                },
            );
        h.run();
        for card in [
            "Lightning Bolt (#4) · instant or sorcery",
            "Ponder (#5) · instant or sorcery",
            "Daze (#6) · instant or sorcery",
            "Forest (#7)",
            "Swamp (#8)",
        ] {
            h.get_by_role_and_label(Role::CheckBox, card)
                .click_accesskit();
            h.run();
        }
        assert!(
            h.query_by_role_and_label(Role::CheckBox, "Brainstorm (#10) · instant or sorcery")
                .is_none()
        );
        assert!(
            h.query_by_role_and_label(Role::CheckBox, "Pyroclasm (#11) · instant or sorcery")
                .is_none()
        );
        h.get_by_role_and_label(Role::CheckBox, "Mountain (#9)")
            .click_accesskit();
        h.get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        h.run();
        assert!(h.state().output.is_none());
        for i in 2..=3 {
            let label = format!("Island (#{i}): Add Blue");
            h.get_by_role_and_label(Role::Button, &label)
                .click_accesskit();
            h.run();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                h.state_mut().output.take()
            else {
                panic!("expected mana ability preview");
            };
            assert_eq!(*action, announcement);
            let prompt = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            h.state_mut().prompt = prompt;
            h.state_mut().abilities = abilities;
            h.state_mut().form.reset_payment();
            h.run();
        }
        assert_eq!(game.snapshot(), &before);
        h.get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().output.take() else {
            panic!("expected paid Delve action");
        };
        assert_eq!(
            action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastCreatureWithDelve {
                    spell: ObjectId(1),
                    exile: (4..=8).map(ObjectId).collect(),
                    payment: [0, 2, 0, 0, 0, 0],
                }),
                abilities: (2..=3)
                    .map(|id| ManaUse {
                        source: ObjectId(id),
                        mana: Mana::Blue
                    })
                    .collect(),
            }
        );
        game.act(actor, &action).unwrap();
        assert!(matches!(
            game.observe(actor).stack[0].cost_choice,
            Some(CastCostChoice::Delve { .. })
        ));
    }
}

#[test]
fn hogaak_form_combines_convoke_and_delve_without_mana_in_both_seats() {
    use mtg_runner::session::Query;

    struct PaymentState {
        form: Form,
        frame: Frame,
        initial: Prompt,
        payment: Option<(Action, ManaPaymentPrompt)>,
        output: Option<Intent>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    let click = |h: &mut Harness<'_, PaymentState>, role: Role, label: &str| {
        h.get_by_role_and_label(role, label).click_accesskit();
        h.run();
    };
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Hogaak, Arisen Necropolis", actor, Zone::Graveyard),
                ("Grizzly Bears", actor, Zone::Battlefield),
                ("Stitcher's Supplier", actor, Zone::Battlefield),
                ("Ornithopter", actor, Zone::Battlefield),
                ("Forest", actor, Zone::Graveyard),
                ("Swamp", actor, Zone::Graveyard),
                ("Mountain", actor, Zone::Graveyard),
                ("Island", actor, Zone::Graveyard),
                ("Plains", actor, Zone::Graveyard),
                ("Grizzly Bears", other, Zone::Battlefield),
                ("Swamp", other, Zone::Graveyard),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let spell = ObjectId(1);
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let before = game.snapshot().clone();
        let mut h = Harness::builder()
            .with_size([650.0, 950.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, s: &mut PaymentState| {
                    let intent = if let Some((action, prompt)) = &s.payment {
                        s.form.show_payment(ui, &s.frame, prompt, action, &[])
                    } else {
                        s.form.show_staged(ui, &s.frame, &s.initial)
                    };
                    if intent.is_some() {
                        s.output = intent;
                    }
                },
                PaymentState {
                    form: Form::default(),
                    frame: Frame {
                        revision: 0,
                        status: Status::Decision {
                            actor,
                            control: Control::Human,
                        },
                        match_view: session.observe(actor).unwrap().match_view,
                        game: Some(game.observe(actor)),
                        prompt: None,
                    },
                    initial: Prompt::Priority(game.priority_prompt(actor).unwrap()),
                    payment: None,
                    output: None,
                },
            );
        h.run();
        click(
            &mut h,
            Role::Button,
            "Cast from graveyard: Hogaak, Arisen Necropolis",
        );
        assert!(matches!(
            h.state_mut().output.take(),
            Some(Intent::Query(Query::CreatureCast(id))) if id == spell
        ));
        h.state_mut().initial =
            Prompt::CreatureCast(game.creature_cast_prompt(actor, spell).unwrap());
        h.run();
        click(&mut h, Role::Button, "Choose convoke payment");
        let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
            h.state_mut().output.take()
        else {
            panic!("expected convoke payment query");
        };
        assert!(abilities.is_empty());
        let prompt = game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        h.state_mut().payment = Some((*action, prompt));
        h.run();
        h.get_by_role_and_label(Role::Label, "Mana cannot be spent on this spell.");
        assert!(
            h.query_by_role_and_label(Role::CheckBox, "Tap Grizzly Bears (#10) · Green")
                .is_none()
        );
        assert!(
            h.query_by_role_and_label(Role::CheckBox, "Swamp (#11)")
                .is_none()
        );
        assert!(
            h.query_by_role_and_label(Role::CheckBox, "Hogaak, Arisen Necropolis (#1)")
                .is_none()
        );
        for card in [
            "Forest (#5)",
            "Swamp (#6)",
            "Mountain (#7)",
            "Island (#8)",
            "Plains (#9)",
        ] {
            click(&mut h, Role::CheckBox, card);
        }
        click(&mut h, Role::CheckBox, "Tap Grizzly Bears (#2) · Green");
        click(&mut h, Role::CheckBox, "Tap Ornithopter (#4) · colorless");
        click(&mut h, Role::Button, "Confirm payment");
        assert!(h.state().output.is_none());
        click(&mut h, Role::CheckBox, "Tap Ornithopter (#4) · colorless");
        click(
            &mut h,
            Role::CheckBox,
            "Tap Stitcher's Supplier (#3) · Black",
        );
        assert_eq!(game.snapshot(), &before);
        click(&mut h, Role::Button, "Confirm payment");
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().output.take() else {
            panic!("expected exact convoke and delve payment");
        };
        assert_eq!(
            action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastCreatureWithConvoke {
                    spell,
                    creatures: vec![ObjectId(2), ObjectId(3)],
                    exile: (5..=9).map(ObjectId).collect(),
                }),
                abilities: vec![],
            }
        );
        game.act(actor, &action).unwrap();
        assert_eq!(game.observe(actor).stack[0].kind, SpellKind::Creature);
    }
}

#[test]
fn split_form_edits_the_half_before_funding_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (actor, half, amount, label) in [
        (
            Player::One,
            "Rough",
            2,
            "Rough · 2 damage to each creature without flying",
        ),
        (
            Player::Two,
            "Tumble",
            6,
            "Tumble · 6 damage to each creature with flying",
        ),
    ] {
        let spell = ObjectId(1);
        let mut objects = vec![SetupObject {
            card: "Rough // Tumble".into(),
            owner: actor,
            zone: Zone::Hand,
        }];
        objects.extend((0..amount).map(|_| SetupObject {
            card: "Mountain".into(),
            owner: actor,
            zone: Zone::Battlefield,
        }));
        let mut decisions: Vec<_> = (2..=u64::from(amount) + 1)
            .map(|id| Decision {
                actor,
                action: Action::TapForMana {
                    source: ObjectId(id),
                },
            })
            .collect();
        decisions.push(Decision {
            actor,
            action: Action::CastSplit {
                spell,
                half: half.into(),
                payment: [0, 0, 0, amount, 0, 0],
            },
        });
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("split-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Rough // Tumble form v1".into(),
                file: file!().into(),
                method: "split_form_edits_the_half_before_funding_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            usize::from(amount),
            |game, actor| {
                Prompt::SplitCast(game.split_prompt_for_payment(actor, spell, true).unwrap())
            },
            |h| {
                assert!(h.state().output.is_none());
                click(
                    h,
                    Role::RadioButton,
                    "Tumble · 6 damage to each creature with flying",
                );
                click(
                    h,
                    Role::RadioButton,
                    "Rough · 2 damage to each creature without flying",
                );
                click(h, Role::RadioButton, label);
                let cost = format!("Cost: {} generic · W 0 U 0 B 0 R 1 G 0 C 0", amount - 1);
                assert!(h.query_by_role_and_label(Role::Label, &cost).is_some());
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn sink_into_stupor_cast_funding_and_soporific_springs_entry_forms() {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: vec![
                ("Sink into Stupor", actor, Zone::Hand),
                ("Island", actor, Zone::Battlefield),
                ("Island", actor, Zone::Battlefield),
                ("Island", actor, Zone::Battlefield),
                ("Goblin Piker", actor.opponent(), Zone::Battlefield),
                ("Forest", actor.opponent(), Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let frame = Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(game.observe(actor)),
            prompt: None,
        };
        let mut h = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (s, funding): &mut (FormState, Option<(Action, Vec<ManaUse>)>)| {
                    let intent = match (&s.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => {
                            s.form.show_payment(ui, &s.frame, prompt, action, uses)
                        }
                        _ => s.form.show_staged(ui, &s.frame, &s.prompt),
                    };
                    if intent.is_some() {
                        s.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame,
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        h.run();
        h.get_by_role_and_label(Role::Button, "Play Soporific Springs");
        h.get_by_role_and_label(Role::Button, "Cast: Sink into Stupor")
            .click_accesskit();
        h.run();
        let Some(Intent::Query(Query::TargetedCast(card))) = h.state_mut().0.output.take() else {
            panic!("expected cast query");
        };
        h.state_mut().0.prompt =
            Prompt::TargetedCast(game.cast_prompt_for_payment(actor, card, true).unwrap());
        h.run();
        assert!(
            h.query_by_role_and_label(Role::RadioButton, "Forest")
                .is_none()
        );
        h.get_by_role_and_label(Role::RadioButton, "Goblin Piker")
            .click_accesskit();
        h.run();
        let before = game.snapshot().clone();
        for label in [
            "Continue to payment",
            "Island (#2): Add Blue",
            "Island (#3): Add Blue",
            "Island (#4): Add Blue",
        ] {
            h.get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            h.run();
            let (s, funding) = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) = s.output.take()
            else {
                panic!("expected payment query from {label}");
            };
            s.prompt = Prompt::ManaPayment(
                game.mana_payment_prompt(actor, &action, &abilities)
                    .unwrap(),
            );
            *funding = Some((*action, abilities));
            s.form.reset_payment();
            h.run();
        }
        assert_eq!(game.snapshot(), &before);
        h.get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected funded Sink into Stupor");
        };
        game.act(actor, &action).unwrap();
        let view = game.observe(actor.opponent());
        let spell = view.stack.last().unwrap().object;
        assert_eq!(view.characteristics[&spell].name, "Sink into Stupor");
        assert_eq!(view.mana_values[&spell], 3);

        // Restart the same prepared position and use the land face.
        game = Game::with_turns(&defs, &setup).unwrap();
        let (s, funding) = h.state_mut();
        s.form = Form::default();
        s.frame.revision += 1;
        s.frame.game = Some(game.observe(actor));
        s.prompt = Prompt::Priority(game.priority_prompt_for_payment(actor, true).unwrap());
        *funding = None;
        h.run();
        h.get_by_role_and_label(Role::Button, "Play Soporific Springs")
            .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected land play");
        };
        assert_eq!(action, Action::PlayLand { land: card });
        game.act(actor, &action).unwrap();
        assert!(game.replacement_prompt(actor.opponent()).is_err());
        let s = &mut h.state_mut().0;
        s.frame.revision += 1;
        s.frame.game = Some(game.observe(actor));
        s.prompt = Prompt::Replacement(game.replacement_prompt(actor).unwrap().unwrap());
        h.run();
        h.get_by_role_and_label(Role::Button, "Pay 3 life");
        h.get_by_role_and_label(Role::Button, "Enter tapped");
        let pay = actor == Player::One;
        h.get_by_role_and_label(
            Role::Button,
            if pay { "Pay 3 life" } else { "Enter tapped" },
        )
        .click_accesskit();
        h.run();
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected land entry choice");
        };
        assert!(matches!(action, Action::ConfirmReplacement { accept, .. } if accept == pay));
        game.act(actor, &action).unwrap();
        let view = game.observe(actor);
        let land = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Soporific Springs")
            .unwrap();
        assert_eq!(land.tapped, !pay);
        assert_eq!(view.state.life[actor.index()], if pay { 17 } else { 20 });
        assert_eq!(view.turn.unwrap().lands_played, 1);
        let s = &mut h.state_mut().0;
        s.frame.revision += 1;
        s.frame.game = Some(game.observe(actor));
        s.prompt = Prompt::Priority(game.priority_prompt_for_payment(actor, true).unwrap());
        h.run();
        assert_eq!(
            h.query_by_role_and_label(Role::Button, "Mana: Soporific Springs")
                .is_some(),
            pay,
        );
    }
}

#[test]
fn spell_pierce_forms_target_fund_and_resolve_the_two_mana_tax_in_both_seats() {
    use egui_kittest::kittest::NodeT;
    use mtg_runner::session::Query;

    type FundingForm = (FormState, Option<(Action, Vec<ManaUse>)>);
    fn click_form(h: &mut Harness<'_, FundingForm>, role: Role, label: &str) {
        h.get_by_role_and_label(role, label).click_accesskit();
        h.run();
    }
    fn preview(
        h: &mut Harness<'_, FundingForm>,
        game: &Game<'_>,
        actor: Player,
    ) -> ManaPaymentPrompt {
        let (state, funding) = h.state_mut();
        let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
        else {
            panic!("expected the form to query the funding plan");
        };
        let prompt = game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        state.prompt = Prompt::ManaPayment(prompt.clone());
        state.form.reset_payment();
        *funding = Some((*action, abilities));
        h.run();
        prompt
    }
    fn submitted(h: &mut Harness<'_, FundingForm>) -> Action {
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected the form to submit a game action");
        };
        action
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    let frame = |game: &Game<'_>, actor| Frame {
        revision: 0,
        status: Status::Decision {
            actor,
            control: Control::Human,
        },
        match_view: session.observe(actor).unwrap().match_view,
        game: Some(game.observe(actor)),
        prompt: None,
    };
    let fund = |action, sources: &[(u64, Mana)]| Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: sources
            .iter()
            .map(|&(id, mana)| ManaUse {
                source: ObjectId(id),
                mana,
            })
            .collect(),
    };
    for (caster, pay) in [Player::One, Player::Two]
        .into_iter()
        .flat_map(|caster| [(caster, false), (caster, true)])
    {
        let payer = caster.opponent();
        let setup = Setup {
            active: payer,
            life: [20; 2],
            objects: [
                ("Grizzly Bears", payer, Zone::Hand),
                ("Lightning Bolt", payer, Zone::Hand),
                ("Spell Pierce", caster, Zone::Hand),
                ("Mountain", payer, Zone::Battlefield),
                ("Forest", payer, Zone::Battlefield),
                ("Forest", payer, Zone::Battlefield),
                ("Island", payer, Zone::Battlefield),
                ("Island", payer, Zone::Battlefield),
                ("Island", caster, Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        game.act(
            payer,
            &fund(
                Action::CastCreature {
                    spell: ObjectId(1),
                    payment: [0, 0, 0, 0, 2, 0],
                },
                &[(5, Mana::Green), (6, Mana::Green)],
            ),
        )
        .unwrap();
        game.act(
            payer,
            &fund(
                Action::Cast {
                    spell: ObjectId(2),
                    target: Target::Player(caster),
                    payment: [0, 0, 0, 1, 0, 0],
                },
                &[(4, Mana::Red)],
            ),
        )
        .unwrap();
        let bolt = game.observe(caster).stack.last().unwrap().object;
        game.act(payer, &Action::Pass).unwrap();
        let mut h = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (state, funding): &mut FundingForm| {
                    let intent = match (&state.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, uses),
                        _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                    };
                    if intent.is_some() {
                        state.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame: frame(&game, caster),
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(caster, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        h.run();
        click_form(&mut h, Role::Button, "Cast: Spell Pierce");
        let Some(Intent::Query(Query::TargetedCast(card))) = h.state_mut().0.output.take() else {
            panic!("expected a Spell Pierce cast query");
        };
        assert_eq!(card, ObjectId(3));
        h.state_mut().0.prompt =
            Prompt::TargetedCast(game.cast_prompt_for_payment(caster, card, true).unwrap());
        h.run();
        assert!(
            h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                .is_none()
        );
        click_form(&mut h, Role::RadioButton, "Lightning Bolt");
        let before = game.snapshot().clone();
        click_form(&mut h, Role::Button, "Continue to payment");
        assert_eq!(
            preview(&mut h, &game, caster).cost.required,
            [0, 1, 0, 0, 0, 0]
        );
        click_form(&mut h, Role::Button, "Island (#9): Add Blue");
        preview(&mut h, &game, caster);
        assert_eq!(game.snapshot(), &before);
        click_form(&mut h, Role::Button, "Confirm payment");
        let action = submitted(&mut h);
        assert_eq!(
            action,
            fund(
                Action::Cast {
                    spell: card,
                    target: Target::Object(bolt),
                    payment: [0, 1, 0, 0, 0, 0]
                },
                &[(9, Mana::Blue)],
            )
        );
        game.act(caster, &action).unwrap();
        game.act(caster, &Action::Pass).unwrap();
        game.act(payer, &Action::Pass).unwrap();
        assert!(game.resolution_prompt(caster).is_err());
        let pending = game.resolution_prompt(payer).unwrap().unwrap();
        let tax_snapshot = game.snapshot().clone();

        let (state, funding) = h.state_mut();
        state.form = Form::default();
        state.frame = frame(&game, payer);
        state.prompt = Prompt::Resolution(pending);
        *funding = None;
        h.run();
        let payment = Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: pay.then_some([0, 2, 0, 0, 0, 0]),
            },
        };
        if pay {
            click_form(&mut h, Role::Button, "Pay mana");
            assert_eq!(preview(&mut h, &game, payer).cost.generic, 2);
            for (label, available) in [("Island (#7): Add Blue", 1), ("Island (#8): Add Blue", 2)] {
                click_form(&mut h, Role::Button, label);
                assert_eq!(preview(&mut h, &game, payer).available[1], available);
                assert_eq!(
                    h.get_by_role_and_label(Role::Button, "Confirm payment")
                        .accesskit_node()
                        .is_disabled(),
                    available < 2,
                );
            }
            click_form(&mut h, Role::Button, "Confirm payment");
        } else {
            click_form(&mut h, Role::Button, "Decline payment");
        }
        assert_eq!(game.snapshot(), &tax_snapshot);
        let action = submitted(&mut h);
        assert_eq!(
            action,
            if pay {
                fund(payment, &[(7, Mana::Blue), (8, Mana::Blue)])
            } else {
                payment
            }
        );
        game.act(payer, &action).unwrap();
        let view = game.observe(caster);
        assert_eq!(view.stack.iter().any(|spell| spell.object == bolt), pay);
        for id in [ObjectId(7), ObjectId(8)] {
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == id)
                    .unwrap()
                    .tapped,
                pay
            );
        }
    }
}

#[test]
fn flood_maw_forms_choose_gift_before_target_and_fund_both_seats() {
    use egui_kittest::kittest::NodeT;
    use mtg_runner::session::Query;

    type FundingForm = (FormState, Option<(Action, Vec<ManaUse>)>);
    fn click(h: &mut Harness<'_, FundingForm>, role: Role, label: &str) {
        h.get_by_role_and_label(role, label).click_accesskit();
        h.run();
    }
    let preview = |h: &mut Harness<'_, FundingForm>, game: &Game<'_>, actor| {
        let (state, funding) = h.state_mut();
        let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
        else {
            panic!("expected the form to query funding");
        };
        let prompt = game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        state.prompt = Prompt::ManaPayment(prompt.clone());
        state.form.reset_payment();
        *funding = Some((*action, abilities));
        h.run();
        prompt
    };

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    let blue = [0, 1, 0, 0, 0, 0];
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let recipient_label = if opponent == Player::One {
            "Player 1"
        } else {
            "Player 2"
        };
        let promise_label = format!("Promise {recipient_label} a tapped Fish");
        for gift in [false, true] {
            let setup = Setup {
                active: caster,
                life: [20; 2],
                objects: [
                    ("Into the Flood Maw", caster, Zone::Hand),
                    ("Island", caster, Zone::Battlefield),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                    ("Tormod's Crypt", opponent, Zone::Battlefield),
                    ("Forest", opponent, Zone::Battlefield),
                    ("Craw Wurm", caster, Zone::Battlefield),
                    ("Ponder", opponent, Zone::Hand),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            let mut h = Harness::builder()
                .with_size([600.0, 850.0])
                .with_context_setup(configure)
                .build_ui_state(
                    |ui, (state, funding): &mut FundingForm| {
                        let intent = match (&state.prompt, funding) {
                            (Prompt::ManaPayment(prompt), Some((action, uses))) => state
                                .form
                                .show_payment(ui, &state.frame, prompt, action, uses),
                            _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                        };
                        if intent.is_some() {
                            state.output = intent;
                        }
                    },
                    (
                        FormState {
                            form: Form::default(),
                            frame: Frame {
                                revision: 0,
                                status: Status::Decision {
                                    actor: caster,
                                    control: Control::Human,
                                },
                                match_view: session.observe(caster).unwrap().match_view,
                                game: Some(game.observe(caster)),
                                prompt: None,
                            },
                            prompt: Prompt::Priority(
                                game.priority_prompt_for_payment(caster, true).unwrap(),
                            ),
                            output: None,
                        },
                        None,
                    ),
                );
            h.run();
            click(&mut h, Role::Button, "Cast: Into the Flood Maw");
            let Some(Intent::Query(Query::TargetedCast(card))) = h.state_mut().0.output.take()
            else {
                panic!("expected the targeted cast query");
            };
            assert_eq!(card, ObjectId(1));
            h.state_mut().0.prompt =
                Prompt::TargetedCast(game.cast_prompt_for_payment(caster, card, true).unwrap());
            h.run();
            assert!(
                h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                    .is_none()
            );
            assert!(h.query_by_label("Ponder").is_none());
            click(&mut h, Role::RadioButton, "Decline gift");
            assert!(
                h.query_by_role_and_label(Role::RadioButton, "Tormod's Crypt")
                    .is_none()
            );
            click(&mut h, Role::RadioButton, "Grizzly Bears");
            if gift {
                click(&mut h, Role::RadioButton, &promise_label);
                assert!(
                    h.get_by_role_and_label(Role::Button, "Continue to payment")
                        .accesskit_node()
                        .is_disabled()
                );
                for illegal in ["Craw Wurm", "Forest"] {
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, illegal)
                            .is_none()
                    );
                }
                click(&mut h, Role::RadioButton, "Tormod's Crypt");
            }
            let before = game.snapshot().clone();
            click(&mut h, Role::Button, "Continue to payment");
            assert_eq!(preview(&mut h, &game, caster).cost.required, blue);
            if gift {
                h.get_by_label(&format!("Gift promised to {recipient_label}"));
            }
            assert!(
                h.get_by_role_and_label(Role::Button, "Confirm payment")
                    .accesskit_node()
                    .is_disabled()
            );
            click(&mut h, Role::Button, "Island (#2): Add Blue");
            assert_eq!(preview(&mut h, &game, caster).available, blue);
            assert_eq!(game.snapshot(), &before);

            click(&mut h, Role::Button, "Confirm payment");
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
                panic!("expected the funded cast");
            };
            let expected = if gift {
                Action::CastWithGift {
                    spell: card,
                    recipient: opponent,
                    target: Target::Object(ObjectId(4)),
                    payment: CastPayment::Mana(blue),
                }
            } else {
                Action::Cast {
                    spell: card,
                    target: Target::Object(ObjectId(3)),
                    payment: blue,
                }
            };
            assert_eq!(
                action,
                Action::PayWithManaAbilities {
                    action: Box::new(expected),
                    abilities: vec![ManaUse {
                        source: ObjectId(2),
                        mana: Mana::Blue
                    }],
                }
            );
            game.act(caster, &action).unwrap();
            assert_eq!(game.observe(opponent).stack.len(), 1);
            game.act(caster, &Action::Pass).unwrap();
            game.act(opponent, &Action::Pass).unwrap();
            let view = game.observe(opponent);
            assert!(view.stack.is_empty());
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == "Fish Token" && o.tapped && o.controller == opponent)
                    .count(),
                usize::from(gift)
            );
            assert!(view.state.own_hand.iter().any(|o| o.card
                == if gift {
                    "Tormod's Crypt"
                } else {
                    "Grizzly Bears"
                }));
        }
    }
}

#[test]
fn hexing_squelcher_forms_announce_the_creature_and_offer_ward_life_choices() {
    use egui_kittest::kittest::NodeT;

    let squelcher = "Hexing Squelcher";
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let object = |card: &str, owner, zone| SetupObject {
            card: card.into(),
            owner,
            zone,
        };
        let decision = |actor, action| Decision { actor, action };
        let source = Source {
            engine: "project-original".into(),
            revision: "C03 Hexing Squelcher forms v1".into(),
            file: file!().into(),
            method: "hexing_squelcher_forms_announce_the_creature_and_offer_ward_life_choices"
                .into(),
            license: "project".into(),
        };
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: source.method.clone(),
            source,
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: vec![
                    object(squelcher, actor, Zone::Hand),
                    object("Mountain", actor, Zone::Battlefield),
                    object("Island", actor, Zone::Battlefield),
                ],
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                decision(
                    actor,
                    Action::TapLand {
                        source: ObjectId(2),
                        mana: Mana::Red,
                    },
                ),
                decision(
                    actor,
                    Action::TapLand {
                        source: ObjectId(3),
                        mana: Mana::Blue,
                    },
                ),
                decision(
                    actor,
                    Action::CastCreature {
                        spell: ObjectId(1),
                        payment: [0, 1, 0, 1, 0, 0],
                    },
                ),
            ],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            2,
            |game, payer| {
                Prompt::CreatureCast(
                    game.creature_cast_prompt_for_payment(payer, ObjectId(1), true)
                        .unwrap(),
                )
            },
            |h| {
                h.get_by_label("Cast Hexing Squelcher");
                click(h, Role::Button, "Cast spell");
            },
            true,
        );

        let other = actor.opponent();
        for (remaining, protected, pay) in [
            (20, false, true),
            (20, false, false),
            (20, true, false),
            (1, false, false),
        ] {
            let mut life = [20; 2];
            life[actor.index()] = remaining;
            let mut board = vec![
                object("Lightning Bolt", actor, Zone::Hand),
                object("Mountain", actor, Zone::Battlefield),
                object(squelcher, other, Zone::Battlefield),
            ];
            if protected {
                board.push(object(squelcher, actor, Zone::Battlefield));
            }
            case.setup = Some(Setup {
                active: actor,
                life,
                objects: board,
            });
            case.decisions = vec![
                decision(
                    actor,
                    Action::TapLand {
                        source: ObjectId(2),
                        mana: Mana::Red,
                    },
                ),
                decision(
                    actor,
                    Action::Cast {
                        spell: ObjectId(1),
                        target: Target::Object(ObjectId(3)),
                        payment: [0, 0, 0, 1, 0, 0],
                    },
                ),
                decision(actor, Action::Pass),
                decision(other, Action::Pass),
                decision(
                    actor,
                    Action::Resolve {
                        choice: ResolutionChoice::PayLife { pay },
                    },
                ),
            ];
            exercise_case(
                &case.name,
                &case,
                &defs,
                4,
                |game, payer| {
                    let prompt = game.resolution_prompt(payer).unwrap().unwrap();
                    assert!(matches!(prompt,
                        ResolutionPrompt::PayLife { actor: who, amount: 2, can_pay, .. }
                            if who == payer && can_pay == (remaining >= 2)
                    ));
                    Prompt::Resolution(prompt)
                },
                |h| {
                    h.get_by_label(if protected {
                        "This spell can't be countered"
                    } else {
                        "Pay to prevent the counter"
                    });
                    assert_eq!(
                        h.get_by_role_and_label(Role::Button, "Pay 2 life")
                            .accesskit_node()
                            .is_disabled(),
                        remaining < 2
                    );
                    click(
                        h,
                        Role::Button,
                        if pay { "Pay 2 life" } else { "Decline payment" },
                    );
                },
                false,
            );
        }
    }
}

#[test]
fn mockingbird_forms_announce_x_fund_and_choose_or_decline_in_both_seats() {
    use egui_kittest::kittest::NodeT;
    use mtg_runner::session::Query;

    type FundingForm = (FormState, Option<(Action, Vec<ManaUse>)>);
    fn click(h: &mut Harness<'_, FundingForm>, label: &str) {
        h.get_by_role_and_label(Role::Button, label)
            .click_accesskit();
        h.run();
    }
    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for template in [None, Some(ObjectId(4))] {
            let setup = Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Mockingbird", actor, Zone::Hand),
                    ("Island", actor, Zone::Battlefield),
                    ("Island", actor, Zone::Battlefield),
                    ("Dauthi Voidwalker", opponent, Zone::Battlefield),
                    ("Ornithopter", actor, Zone::Battlefield),
                    ("Brazen Borrower", opponent, Zone::Battlefield),
                    ("Delver of Secrets", opponent, Zone::Hand),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            let frame = |game: &Game<'_>| Frame {
                revision: 0,
                status: Status::Decision {
                    actor,
                    control: Control::Human,
                },
                match_view: session.observe(actor).unwrap().match_view,
                game: Some(game.observe(actor)),
                prompt: None,
            };
            let mut h = Harness::builder()
                .with_size([600.0, 900.0])
                .with_context_setup(configure)
                .build_ui_state(
                    |ui, (state, funding): &mut FundingForm| {
                        let intent = match (&state.prompt, funding) {
                            (Prompt::ManaPayment(prompt), Some((action, uses))) => state
                                .form
                                .show_payment(ui, &state.frame, prompt, action, uses),
                            _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                        };
                        if intent.is_some() {
                            state.output = intent;
                        }
                    },
                    (
                        FormState {
                            form: Form::default(),
                            frame: frame(&game),
                            prompt: Prompt::Priority(
                                game.priority_prompt_for_payment(actor, true).unwrap(),
                            ),
                            output: None,
                        },
                        None,
                    ),
                );
            h.run();
            click(&mut h, "Cast creature: Mockingbird");
            let Some(Intent::Query(Query::CreatureCast(spell))) = h.state_mut().0.output.take()
            else {
                panic!("expected creature announcement");
            };
            h.state_mut().0.prompt = Prompt::CreatureCast(
                game.creature_cast_prompt_for_payment(actor, spell, true)
                    .unwrap(),
            );
            h.run();
            h.get_by_role_and_label(Role::SpinButton, "Choose X")
                .set_value_accesskit(1.0);
            h.run();

            let initial = game.snapshot().clone();
            for (label, available) in [
                ("Continue to payment", 0),
                ("Island (#2): Add Blue", 1),
                ("Island (#3): Add Blue", 2),
            ] {
                click(&mut h, label);
                let (state, funding) = h.state_mut();
                let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                    state.output.take()
                else {
                    panic!("expected staged funding");
                };
                assert_eq!(
                    *action,
                    Action::CastSpellWithX {
                        spell,
                        x: 1,
                        payment: [0; 6]
                    }
                );
                let payment = game
                    .mana_payment_prompt(actor, &action, &abilities)
                    .unwrap();
                assert_eq!(payment.cost.generic, 1);
                assert_eq!(payment.available[1], available);
                state.prompt = Prompt::ManaPayment(payment);
                state.form.reset_payment();
                *funding = Some((*action, abilities));
                h.run();
                assert_eq!(
                    h.get_by_role_and_label(Role::Button, "Confirm payment")
                        .accesskit_node()
                        .is_disabled(),
                    available < 2
                );
            }
            assert_eq!(game.snapshot(), &initial);
            click(&mut h, "Confirm payment");
            let Some(Intent::Submit(Response::Game(funded))) = h.state_mut().0.output.take() else {
                panic!("expected funded creature cast");
            };
            game.act(actor, &funded).unwrap();
            game.act(actor, &Action::Pass).unwrap();
            game.act(opponent, &Action::Pass).unwrap();
            assert_eq!(game.replacement_prompt(opponent), Err(Error::Priority));
            let (state, funding) = h.state_mut();
            state.frame = frame(&game);
            state.prompt = Prompt::Replacement(game.replacement_prompt(actor).unwrap().unwrap());
            *funding = None;
            h.run();
            h.get_by_label("Mana value 2 or less");
            h.get_by_role_and_label(Role::Button, "Copy Ornithopter #5");
            assert!(
                h.query_by_role_and_label(Role::Button, "Copy Brazen Borrower #6")
                    .is_none()
            );
            assert!(
                h.query_by_role_and_label(Role::Button, "Copy Delver of Secrets #7")
                    .is_none()
            );
            click(
                &mut h,
                if template.is_some() {
                    "Copy Dauthi Voidwalker #4"
                } else {
                    "Enter without copying"
                },
            );
            let Some(Intent::Submit(Response::Game(choice))) = h.state_mut().0.output.take() else {
                panic!("expected copy choice");
            };
            assert_eq!(choice, Action::ChooseEntryCopy { template });
            game.act(actor, &choice).unwrap();
            let view = game.observe(actor);
            let entered = view
                .state
                .public_objects
                .iter()
                .find(|card| {
                    card.zone == Zone::Battlefield
                        && card.owner == actor
                        && card.card
                            == if template.is_some() {
                                "Dauthi Voidwalker"
                            } else {
                                "Mockingbird"
                            }
                })
                .unwrap();
            assert!(
                view.characteristics[&entered.id]
                    .abilities
                    .contains("Flying")
            );
            assert_eq!(entered.permanent_copy.map(|copy| copy.template), template);
        }
    }
}

#[test]
fn chandra_form_announces_zero_or_positive_loyalty_x_and_surveys_privately() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let object = |card: &str, owner, zone| SetupObject {
            card: card.into(),
            owner,
            zone,
        };
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Chandra loyalty and surveil forms".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "Chandra forms v1".into(),
                file: file!().into(),
                method: "chandra_form_announces_zero_or_positive_loyalty_x_and_surveys_privately"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20, 20],
                objects: vec![
                    object("Chandra, Chill of Compliance", actor, Zone::Battlefield),
                    object("Ornithopter", opponent, Zone::Battlefield),
                    object("Island", opponent, Zone::Battlefield),
                    object("Preordain", actor, Zone::Library),
                ],
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        for x in [0, 2] {
            case.decisions = vec![Decision {
                actor,
                action: Action::ActivateLoyaltyWithX {
                    source: ObjectId(1),
                    ability: 2,
                    target: Target::Object(ObjectId(2)),
                    x,
                },
            }];
            exercise_case(
                &case.name,
                &case,
                &defs,
                0,
                |g, p| Prompt::Priority(g.priority_prompt_for_payment(p, true).unwrap()),
                |h| {
                    h.get_by_role_and_label(Role::SpinButton, "Choose X")
                        .set_value_accesskit(f64::from(x));
                    h.run();
                    click(h, Role::RadioButton, "Ornithopter");
                    click(h, Role::Button, "Activate loyalty ability");
                },
                true,
            );
        }
        case.decisions = vec![
            Decision {
                actor,
                action: Action::ActivateLoyalty {
                    source: ObjectId(1),
                    ability: 0,
                    target: None,
                },
            },
            Decision {
                actor,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
            Decision {
                actor,
                action: Action::Resolve {
                    choice: ResolutionChoice::Surveil {
                        graveyard: vec![ObjectId(4)],
                        top: vec![],
                    },
                },
            },
        ];
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |g, p| {
                assert!(g.resolution_prompt(p.opponent()).is_err());
                Prompt::Resolution(g.resolution_prompt(p).unwrap().unwrap())
            },
            |h| {
                h.get_by_label("Preordain goes to your hand if put into your graveyard this way.");
                click(h, Role::CheckBox, "Preordain");
                click(h, Role::Button, "Confirm choice");
            },
            true,
        );
    }
}

#[test]
fn bilbo_form_funds_a_graveyard_adventure_in_both_seats() {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Bilbo, Thief in the Night", actor, Zone::Battlefield),
                    ("Brazen Borrower", actor, Zone::Graveyard),
                    ("Island", actor, Zone::Battlefield),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                ]
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .into(),
            },
        )
        .unwrap();
        let act = |game: &mut Game<'_>, action| {
            game.act(game.decision_actor().unwrap(), &action).unwrap();
        };
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        act(
            &mut game,
            Action::DeclareAttackers {
                attackers: vec![ObjectId(1)],
            },
        );
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let prompt = Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap());
        assert!(game.resolution_prompt(opponent).is_err());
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
        let mut harness = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (state, funding): &mut (FormState, Option<(Action, Vec<ManaUse>)>)| {
                    let intent = match (&state.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, abilities))) => state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, abilities),
                        _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                    };
                    if intent.is_some() {
                        state.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame,
                        prompt,
                        output: None,
                    },
                    None,
                ),
            );
        let before = game.snapshot().clone();
        harness.run();
        harness.get_by_label("Cast a spell from your graveyard?");
        harness.get_by_role_and_label(Role::Button, "Decline cast");
        harness.get_by_label("Petty Theft").click_accesskit();
        harness.run();
        harness
            .get_by_role_and_label(Role::RadioButton, "Grizzly Bears")
            .click_accesskit();
        harness.run();
        for label in ["Cast from graveyard", "Island (#3): Add Blue"] {
            harness
                .get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            harness.run();
            let (state, funding) = harness.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
            else {
                panic!("expected funding query from {label}");
            };
            assert_eq!(
                *action,
                Action::Resolve {
                    choice: ResolutionChoice::CastFromGraveyard {
                        cast: Some(Box::new(Action::Cast {
                            spell: ObjectId(2),
                            target: Target::Object(ObjectId(4)),
                            payment: [0; 6],
                        })),
                    },
                }
            );
            let prompt = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            assert_eq!(
                prompt.cost,
                ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                }
            );
            state.prompt = Prompt::ManaPayment(prompt);
            state.form.reset_payment();
            *funding = Some((*action, abilities));
            harness.run();
            harness.get_by_label("Fund the cast of Petty Theft");
        }
        assert_eq!(game.snapshot(), &before);
        harness
            .get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        harness.run();
        let Some(Intent::Submit(Response::Game(action))) = harness.state_mut().0.output.take()
        else {
            panic!("expected the funded cast");
        };
        game.act(actor, &action).unwrap();
        let view = game.observe(opponent);
        let spell = view.stack.last().unwrap().object;
        assert_eq!(view.characteristics[&spell].name, "Petty Theft");
        assert!(view.spell_graveyard_exile.contains_key(&spell));
        assert!(!view.characteristics.contains_key(&ObjectId(2)));

        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let replacement = game.replacement_prompt(actor).unwrap().unwrap();
        let label = format!(
            "Petty Theft (#{}): Exile as an Adventure with permission to play the card",
            spell.0
        );
        let (state, funding) = harness.state_mut();
        state.frame.game = Some(game.observe(actor));
        state.prompt = Prompt::Replacement(replacement);
        state.form = Form::default();
        *funding = None;
        harness.run();
        harness
            .get_by_role_and_label(Role::RadioButton, &label)
            .click_accesskit();
        harness.run();
        harness
            .get_by_role_and_label(Role::Button, "Apply replacement")
            .click_accesskit();
        harness.run();
        let Some(Intent::Submit(Response::Game(action))) = harness.state_mut().0.output.take()
        else {
            panic!("expected the Adventure replacement");
        };
        game.act(actor, &action).unwrap();
        assert_eq!(game.observe(actor).adventure_permissions.len(), 1);
    }
}

#[test]
fn ethereal_forager_attack_form_returns_or_declines_in_both_seats() {
    fn decide(game: &mut Game<'_>, decisions: &mut Vec<Decision>, action: Action) {
        let actor = game.decision_actor().unwrap();
        game.act(actor, &action).unwrap();
        decisions.push(Decision { actor, action });
    }

    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Ethereal Forager", actor, Zone::Hand),
                ("Lightning Bolt", actor, Zone::Graveyard),
                ("Ponder", actor, Zone::Graveyard),
                ("Forest", actor, Zone::Graveyard),
                ("Mountain", actor, Zone::Graveyard),
                ("Island", actor, Zone::Battlefield),
                ("Island", actor, Zone::Battlefield),
                ("Ponder", actor, Zone::Exile),
                ("Swamp", actor, Zone::Library),
                ("Swamp", actor.opponent(), Zone::Library),
                ("Brainstorm", actor.opponent(), Zone::Hand),
            ]
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .into(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut decisions = vec![];
        decide(
            &mut game,
            &mut decisions,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastCreatureWithDelve {
                    spell: ObjectId(1),
                    exile: (2..=5).map(ObjectId).collect(),
                    payment: [0, 2, 0, 0, 0, 0],
                }),
                abilities: (6..=7)
                    .map(|id| ManaUse {
                        source: ObjectId(id),
                        mana: Mana::Blue,
                    })
                    .collect(),
            },
        );
        let source = loop {
            let seat = game.decision_actor().unwrap();
            let turn = game.observe(seat).turn.unwrap();
            assert!(turn.number <= 3);
            let action = match game.turn_prompt(seat).unwrap() {
                Some(TurnPrompt::Attackers(prompt)) if turn.number == 3 => {
                    assert_eq!(seat, actor);
                    break prompt.candidates[0];
                }
                Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
                _ => Action::Pass,
            };
            decide(&mut game, &mut decisions, action);
        };
        decide(
            &mut game,
            &mut decisions,
            Action::DeclareAttackers {
                attackers: vec![source],
            },
        );
        for _ in 0..2 {
            decide(&mut game, &mut decisions, Action::Pass);
        }
        let Some(ResolutionPrompt::ReturnLinkedCardToHand { cards, .. }) =
            game.resolution_prompt(actor).unwrap()
        else {
            panic!("expected linked exile offer");
        };
        let labels: Vec<_> = cards
            .iter()
            .map(|card| format!("{} #{}", card.card, card.id.0))
            .collect();
        let excluded: Vec<_> = game
            .observe(actor)
            .state
            .public_objects
            .into_iter()
            .filter(|card| {
                card.zone == Zone::Exile && !cards.iter().any(|offer| offer.id == card.id)
            })
            .map(|card| format!("{} #{}", card.card, card.id.0))
            .chain(["Brainstorm #11".into()])
            .collect();
        for card in [None, Some(cards[1].id)] {
            let choice_index = decisions.len();
            let mut decisions = decisions.clone();
            decisions.push(Decision {
                actor,
                action: Action::Resolve {
                    choice: ResolutionChoice::ReturnLinkedCardToHand { card },
                },
            });
            let case = Case {
                schema: 5,
                name: "Ethereal Forager attack".into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "C03 v1".into(),
                    file: file!().into(),
                    method: "ethereal_forager_attack_form_returns_or_declines_in_both_seats".into(),
                    license: "project".into(),
                },
                flow: Flow::Turns,
                setup: Some(setup.clone()),
                opening: None,
                random_outcomes: vec![],
                decisions,
                assertions: vec![],
            };
            exercise_case(
                &case.name,
                &case,
                &defs,
                choice_index,
                |game, seat| Prompt::Resolution(game.resolution_prompt(seat).unwrap().unwrap()),
                |h| {
                    for label in &labels {
                        h.get_by_role_and_label(Role::RadioButton, label);
                    }
                    for absent in &excluded {
                        assert!(
                            h.query_by_role_and_label(Role::RadioButton, absent)
                                .is_none()
                        );
                    }
                    click(h, Role::Button, "Return to owner's hand");
                    assert!(h.state().output.is_none());
                    if card.is_some() {
                        click(h, Role::RadioButton, &labels[1]);
                        click(h, Role::Button, "Return to owner's hand");
                    } else {
                        click(h, Role::Button, "Leave all cards in exile");
                    }
                },
                true,
            );
        }
    }
}

#[test]
fn nethergoyf_escape_form_uses_current_types_and_staged_mana_in_both_seats() {
    use mtg_runner::session::Query;

    struct EscapeForm {
        base: FormState,
        funding: Option<(Action, Vec<ManaUse>)>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let objects = [
            ("Nethergoyf", actor, Zone::Graveyard),
            ("Swamp", actor, Zone::Battlefield),
            ("Swamp", actor, Zone::Battlefield),
            ("Lotus Petal", actor, Zone::Battlefield),
            ("Grizzly Bears", actor, Zone::Graveyard),
            ("Forest", actor, Zone::Graveyard),
            ("Brainstorm", actor, Zone::Graveyard),
            ("Ponder", actor.opponent(), Zone::Graveyard),
            ("Island", actor.opponent(), Zone::Hand),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect();
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects,
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let before = game.snapshot().clone();
        let priority = Prompt::Priority(game.priority_prompt_for_payment(actor, true).unwrap());
        let mut harness = Harness::builder()
            .with_size([640.0, 950.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, state: &mut EscapeForm| {
                    let base = &mut state.base;
                    let intent = match (&base.prompt, &state.funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => base
                            .form
                            .show_payment(ui, &base.frame, prompt, action, uses),
                        _ => base.form.show_staged(ui, &base.frame, &base.prompt),
                    };
                    if let Some(intent) = intent {
                        base.output = Some(intent);
                    }
                },
                EscapeForm {
                    base: FormState {
                        form: Form::default(),
                        frame: Frame {
                            revision: 0,
                            status: Status::Decision {
                                actor,
                                control: Control::Human,
                            },
                            match_view: session.observe(actor).unwrap().match_view,
                            game: Some(game.observe(actor)),
                            prompt: None,
                        },
                        prompt: priority,
                        output: None,
                    },
                    funding: None,
                },
            );
        let spell = ObjectId(1);
        harness.run();
        harness
            .get_by_role_and_label(Role::Button, "Escape: Nethergoyf")
            .click_accesskit();
        harness.run();
        assert!(matches!(
            harness.state_mut().base.output.take(),
            Some(Intent::Query(Query::CreatureCast(id))) if id == spell
        ));
        harness.state_mut().base.prompt = Prompt::CreatureCast(
            game.creature_cast_prompt_for_payment(actor, spell, true)
                .unwrap(),
        );
        harness.run();

        let announcement = Action::CastCreatureWithEscape {
            spell,
            exile: vec![],
            payment: [0; 6],
        };
        let update = |h: &mut Harness<'_, EscapeForm>, button| {
            h.get_by_role_and_label(Role::Button, button)
                .click_accesskit();
            h.run();
            let state = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                state.base.output.take()
            else {
                panic!("expected a payment query from {button}");
            };
            assert_eq!(*action, announcement);
            let prompt = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            let petal = prompt
                .escape
                .as_ref()
                .unwrap()
                .candidates
                .iter()
                .find(|card| card.card == "Lotus Petal")
                .map(|card| card.object);
            state.base.prompt = Prompt::ManaPayment(prompt);
            state.funding = Some((*action, abilities));
            state.base.form.reset_payment();
            h.run();
            petal
        };
        assert_eq!(update(&mut harness, "Choose escape payment"), None);
        for excluded in [
            "Nethergoyf (#1) · Creature",
            "Ponder (#8) · Sorcery",
            "Island (#9) · Land",
        ] {
            assert!(
                harness
                    .query_by_role_and_label(Role::CheckBox, excluded)
                    .is_none()
            );
        }
        for label in [
            "Grizzly Bears (#5) · Creature",
            "Forest (#6) · Land",
            "Brainstorm (#7) · Instant",
        ] {
            harness
                .get_by_role_and_label(Role::CheckBox, label)
                .click_accesskit();
            harness.run();
        }
        assert_eq!(update(&mut harness, "Swamp (#2): Add Black"), None);
        assert_eq!(update(&mut harness, "Swamp (#3): Add Black"), None);
        let petal = update(
            &mut harness,
            "Lotus Petal (#4): Add Black (tap and sacrifice)",
        )
        .unwrap();
        harness.get_by_label("3 different card types selected");
        harness
            .get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        harness.run();
        assert!(harness.state().base.output.is_none());
        harness
            .get_by_role_and_label(
                Role::CheckBox,
                &format!("Lotus Petal (#{}) · Artifact", petal.0),
            )
            .click_accesskit();
        harness.run();
        harness.get_by_label("4 different card types selected");
        assert_eq!(game.snapshot(), &before);
        harness
            .get_by_role_and_label(Role::Button, "Confirm payment")
            .click_accesskit();
        harness.run();
        let state = harness.state_mut();
        let Some(Intent::Submit(Response::Game(action))) = state.base.output.take() else {
            panic!("expected the completed escape payment");
        };
        assert_eq!(
            action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastCreatureWithEscape {
                    spell,
                    exile: vec![ObjectId(5), ObjectId(6), ObjectId(7), petal],
                    payment: [0, 0, 3, 0, 0, 0],
                }),
                abilities: state.funding.take().unwrap().1,
            }
        );
        game.act(actor, &action).unwrap();
        let other_view = game.observe(actor.opponent());
        assert!(matches!(
            other_view.stack[0].cost_choice,
            Some(CastCostChoice::Escape { .. })
        ));
        assert!(!other_view.characteristics.contains_key(&petal));
    }
}

#[test]
fn barrowgoyf_forms_offer_both_optional_choices_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Barrowgoyf", actor, Zone::Battlefield),
                ("Lotus Petal", actor, Zone::Graveyard),
                ("Ponder", actor.opponent(), Zone::Graveyard),
                ("Delver of Secrets", actor, Zone::Exile),
                ("Swamp", actor, Zone::Library),
                ("Delver of Secrets", actor, Zone::Library),
                ("Grizzly Bears", actor, Zone::Library),
                ("Lightning Bolt", actor.opponent(), Zone::Hand),
            ]
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .into(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut case = Case {
            schema: 5,
            name: "Barrowgoyf combat choices".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 v1".into(),
                file: file!().into(),
                method: "barrowgoyf_forms_offer_both_optional_choices_in_both_seats".into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        let mut actions = vec![Action::Pass; 4];
        actions.extend([
            Action::DeclareAttackers {
                attackers: vec![ObjectId(1)],
            },
            Action::Pass,
            Action::Pass,
            Action::DeclareBlockers { blocks: vec![] },
            Action::Pass,
            Action::Pass,
            Action::AssignCombatDamage {
                assignments: vec![DamageAssignment {
                    source: ObjectId(1),
                    damage: vec![DamagePortion {
                        recipient: Target::Player(actor.opponent()),
                        amount: 2,
                    }],
                }],
            },
            Action::AssignCombatDamage {
                assignments: vec![],
            },
            Action::Pass,
            Action::Pass,
        ]);
        for action in actions {
            let who = game.decision_actor().unwrap();
            game.act(who, &action).unwrap();
            case.decisions.push(Decision { actor: who, action });
        }
        let prompt = |game: &Game<'_>, seat| {
            Prompt::Resolution(game.resolution_prompt(seat).unwrap().unwrap())
        };
        assert_eq!(
            prompt(&game, actor),
            Prompt::Resolution(ResolutionPrompt::MayMill { actor, count: 2 })
        );
        let mill = |mill| Action::Resolve {
            choice: ResolutionChoice::MayMill { mill },
        };
        for (accept, label) in [(true, "Mill"), (false, "Decline milling")] {
            let index = case.decisions.len();
            case.decisions.push(Decision {
                actor,
                action: mill(accept),
            });
            exercise_case(
                &case.name,
                &case,
                &defs,
                index,
                prompt,
                |h| {
                    h.get_by_label("Mill 2 cards?");
                    assert!(
                        h.query_by_role_and_label(Role::RadioButton, "Delver of Secrets #6")
                            .is_none()
                    );
                    click(h, Role::Button, label);
                },
                false,
            );
            case.decisions.pop();
        }

        game.act(actor, &mill(true)).unwrap();
        case.decisions.push(Decision {
            actor,
            action: mill(true),
        });
        let Prompt::Resolution(ResolutionPrompt::PutMilledCardInHand { cards, .. }) =
            prompt(&game, actor)
        else {
            panic!("expected a freshly milled card");
        };
        assert_eq!(cards.len(), 1);
        let choice = &cards[0];
        let label = format!("{} #{}", choice.card, choice.id.0);
        for card in [Some(choice.id), None] {
            let index = case.decisions.len();
            case.decisions.push(Decision {
                actor,
                action: Action::Resolve {
                    choice: ResolutionChoice::PutMilledCardInHand { card },
                },
            });
            exercise_case(
                &case.name,
                &case,
                &defs,
                index,
                prompt,
                |h| {
                    h.get_by_label("Put a milled card into your hand?");
                    h.get_by_role_and_label(Role::RadioButton, &label);
                    for absent in [
                        "Delver of Secrets #4",
                        "Grizzly Bears #7",
                        "Lightning Bolt #8",
                    ] {
                        assert!(
                            h.query_by_role_and_label(Role::RadioButton, absent)
                                .is_none()
                        );
                    }
                    click(h, Role::Button, "Put into hand");
                    assert!(h.state().output.is_none());
                    if card.is_some() {
                        click(h, Role::RadioButton, &label);
                        click(h, Role::Button, "Put into hand");
                    } else {
                        click(h, Role::Button, "Decline putting a card into hand");
                    }
                },
                false,
            );
            case.decisions.pop();
        }
    }
}

#[test]
fn bloodchiefs_thirst_forms_choose_kicker_before_target_and_lock_payment() {
    use egui_kittest::kittest::NodeT;
    use mtg_runner::session::Query;

    type FundingForm = (FormState, Option<(Action, Vec<ManaUse>)>);
    fn click(h: &mut Harness<'_, FundingForm>, role: Role, label: &str) {
        h.get_by_role_and_label(role, label).click_accesskit();
        h.run();
    }
    fn preview(
        h: &mut Harness<'_, FundingForm>,
        game: &Game<'_>,
        actor: Player,
    ) -> ManaPaymentPrompt {
        let (state, funding) = h.state_mut();
        let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
        else {
            panic!("expected a funding query");
        };
        let prompt = game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        state.prompt = Prompt::ManaPayment(prompt.clone());
        state.form.reset_payment();
        *funding = Some((*action, abilities));
        h.run();
        prompt
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    let target = Target::Object(ObjectId(7));
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Bloodchief's Thirst", actor, Zone::Hand),
                ("Swamp", actor, Zone::Battlefield),
                ("Swamp", actor, Zone::Battlefield),
                ("Island", actor, Zone::Battlefield),
                ("Forest", actor, Zone::Battlefield),
                ("Grizzly Bears", opponent, Zone::Battlefield),
                ("Kaito, Bane of Nightmares", opponent, Zone::Battlefield),
                ("Ponder", opponent, Zone::Hand),
            ]
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .into(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let before = game.snapshot().clone();
        let mut h = Harness::builder()
            .with_size([620.0, 850.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (state, funding): &mut FundingForm| {
                    let intent = match (&state.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, uses),
                        _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                    };
                    if intent.is_some() {
                        state.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame: Frame {
                            revision: 0,
                            status: Status::Decision {
                                actor,
                                control: Control::Human,
                            },
                            match_view: session.observe(actor).unwrap().match_view,
                            game: Some(game.observe(actor)),
                            prompt: None,
                        },
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        h.run();
        click(&mut h, Role::Button, "Cast: Bloodchief's Thirst");
        let Some(Intent::Query(Query::TargetedCast(card))) = h.state_mut().0.output.take() else {
            panic!("expected targeted cast query")
        };
        h.state_mut().0.prompt =
            Prompt::TargetedCast(game.cast_prompt_for_payment(actor, card, true).unwrap());
        h.run();
        assert!(
            h.query_by_role_and_label(Role::RadioButton, "Grizzly Bears")
                .is_none()
        );
        assert!(h.query_by_label("Ponder").is_none());
        click(&mut h, Role::RadioButton, "Cast without kicker");
        assert!(
            h.query_by_role_and_label(Role::RadioButton, "Kaito, Bane of Nightmares")
                .is_none()
        );
        click(&mut h, Role::RadioButton, "Grizzly Bears");
        click(&mut h, Role::RadioButton, "Pay kicker");
        assert!(
            h.get_by_role_and_label(Role::Button, "Continue to payment")
                .accesskit_node()
                .is_disabled()
        );
        click(&mut h, Role::RadioButton, "Kaito, Bane of Nightmares");
        click(&mut h, Role::Button, "Continue to payment");
        let locked = preview(&mut h, &game, actor);
        assert_eq!(locked.cost.generic, 2);
        assert_eq!(locked.cost.required, [0, 0, 2, 0, 0, 0]);
        h.get_by_label("Fund the kicked cast of Bloodchief's Thirst");

        let mut uses = vec![];
        for (label, id, mana) in [
            ("Swamp (#2): Add Black", 2, Mana::Black),
            ("Island (#4): Add Blue", 4, Mana::Blue),
            ("Forest (#5): Add Green", 5, Mana::Green),
            ("Swamp (#3): Add Black", 3, Mana::Black),
        ] {
            assert!(
                h.get_by_role_and_label(Role::Button, "Confirm payment")
                    .accesskit_node()
                    .is_disabled()
            );
            click(&mut h, Role::Button, label);
            uses.push(ManaUse {
                source: ObjectId(id),
                mana,
            });
            assert_eq!(preview(&mut h, &game, actor).cost, locked.cost);
        }
        assert_eq!(game.snapshot(), &before);
        click(&mut h, Role::Button, "Confirm payment");
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected an atomic funded cast")
        };
        assert_eq!(
            action,
            Action::PayWithManaAbilities {
                action: Box::new(Action::CastKicked {
                    spell: card,
                    target,
                    payment: [0, 1, 2, 0, 1, 0]
                }),
                abilities: uses,
            }
        );
        game.act(actor, &action).unwrap();
        game.act(actor, &Action::Pass).unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        let view = game.observe(opponent);
        assert!(
            view.stack.is_empty()
                && view
                    .state
                    .public_objects
                    .iter()
                    .any(|object| object.card == "Kaito, Bane of Nightmares"
                        && object.zone == Zone::Graveyard)
        );
    }
}

#[test]
fn kaito_form_selects_an_attacker_and_announces_ninjutsu_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let objects = [
            ("Kaito, Bane of Nightmares", actor, Zone::Hand),
            ("Grizzly Bears", actor, Zone::Battlefield),
            ("Ornithopter", actor, Zone::Battlefield),
            ("Island", actor, Zone::Battlefield),
            ("Swamp", actor, Zone::Battlefield),
            ("Mountain", actor, Zone::Battlefield),
        ]
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        });
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Kaito ninjutsu form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Kaito v1".into(),
                file: file!().into(),
                method: "kaito_form_selects_an_attacker_and_announces_ninjutsu_in_both_seats"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: objects.into(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        for decision_actor in [actor, opponent, actor, opponent] {
            case.decisions.push(Decision {
                actor: decision_actor,
                action: Action::Pass,
            });
        }
        case.decisions.extend([
            Decision {
                actor,
                action: Action::DeclareAttackers {
                    attackers: vec![ObjectId(2), ObjectId(3)],
                },
            },
            Decision {
                actor,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::DeclareBlockers { blocks: vec![] },
            },
        ]);
        for (source, mana) in [(4, Mana::Blue), (5, Mana::Black), (6, Mana::Red)] {
            case.decisions.push(Decision {
                actor,
                action: Action::TapLand {
                    source: ObjectId(source),
                    mana,
                },
            });
        }
        case.decisions.push(Decision {
            actor,
            action: Action::ActivateNinjutsu {
                source: ObjectId(1),
                attacker: ObjectId(3),
                payment: [0, 1, 1, 1, 0, 0],
            },
        });
        exercise_case(
            "select the ninjutsu cost",
            &case,
            &defs,
            case.decisions.len() - 1,
            |game, actor| {
                Prompt::Ninjutsu(
                    game.ninjutsu_prompt_for_payment(actor, ObjectId(1), true)
                        .unwrap(),
                )
            },
            |h| {
                h.get_by_label("Activate Ninjutsu");
                assert!(h.state().output.is_none());
                click(h, Role::RadioButton, "Ornithopter");
                click(h, Role::Button, "Activate Ninjutsu");
            },
            true,
        );
    }
}

#[test]
fn toxic_deluge_form_keeps_life_x_fixed_through_mana_funding_in_both_seats() {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [6; 2],
            objects: [
                ("Toxic Deluge", actor, Zone::Hand),
                ("Swamp", actor, Zone::Battlefield),
                ("Swamp", actor, Zone::Battlefield),
                ("Swamp", actor, Zone::Battlefield),
                ("Grizzly Bears", actor.opponent(), Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let frame = Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(game.observe(actor)),
            prompt: None,
        };
        type GameForm = (FormState, Option<(Action, Vec<ManaUse>)>);
        let mut h = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (state, funding): &mut GameForm| {
                    let intent = match (&state.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, uses))) => state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, uses),
                        _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                    };
                    if intent.is_some() {
                        state.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame,
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        let click_button = |h: &mut Harness<'_, GameForm>, label| {
            h.get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            h.run();
        };
        h.run();
        click_button(&mut h, "Cast: Toxic Deluge");
        let Some(Intent::Query(Query::SpellCast(spell))) = h.state_mut().0.output.take() else {
            panic!("expected untargeted cast query");
        };
        h.state_mut().0.prompt = Prompt::SpellCast(
            game.spell_cast_prompt_for_payment(actor, spell, true)
                .unwrap(),
        );
        h.run();
        h.get_by_role_and_label(Role::SpinButton, "Choose X life to pay")
            .set_value_accesskit(3.0);
        h.run();

        let initial = game.snapshot().clone();
        for (index, label) in [
            "Continue to payment",
            "Swamp (#2): Add Black",
            "Swamp (#3): Add Black",
            "Swamp (#4): Add Black",
        ]
        .into_iter()
        .enumerate()
        {
            click_button(&mut h, label);
            let (state, funding) = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
            else {
                panic!("expected staged funding");
            };
            assert_eq!(
                *action,
                Action::CastSpellWithX {
                    spell,
                    x: 3,
                    payment: [0; 6],
                },
            );
            let payment = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            assert_eq!(payment.life, Some(3));
            assert_eq!(payment.cost.generic, 2);
            assert_eq!(payment.cost.required[2], 1);
            assert_eq!(usize::from(payment.available[2]), index);
            state.prompt = Prompt::ManaPayment(payment);
            state.form.reset_payment();
            *funding = Some((*action, abilities));
            h.run();
            h.get_by_role_and_label(Role::Label, "Pay 3 life (X = 3)");
        }
        assert_eq!(game.snapshot(), &initial);
        click_button(&mut h, "Confirm payment");
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected funded Toxic Deluge");
        };
        game.act(actor, &action).unwrap();
        for player in [actor, actor.opponent()] {
            let view = game.observe(player);
            assert_eq!(view.state.life[actor.index()], 3);
            assert_eq!(view.stack[0].announced_x(), Some(3));
            assert_eq!(view.mana_values[&view.stack[0].object], 3);
        }
    }
}

#[test]
fn glistening_deluge_form_announces_only_fixed_mana_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    for actor in [Player::One, Player::Two] {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("glistening-deluge-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "Glistening Deluge form v1".into(),
                file: file!().into(),
                method: "glistening_deluge_form_announces_only_fixed_mana_in_both_seats".into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Glistening Deluge", actor, Zone::Hand),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Mountain", actor, Zone::Battlefield),
                    ("Grizzly Bears", actor.opponent(), Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: [(2, Mana::Black), (3, Mana::Black), (4, Mana::Red)]
                .into_iter()
                .map(|(id, mana)| Decision {
                    actor,
                    action: Action::TapLand {
                        source: ObjectId(id),
                        mana,
                    },
                })
                .chain([Decision {
                    actor,
                    action: Action::CastSpell {
                        spell,
                        payment: [0, 0, 2, 1, 0, 0],
                    },
                }])
                .collect(),
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| {
                let prompt = game
                    .spell_cast_prompt_for_payment(actor, spell, true)
                    .unwrap();
                assert_eq!(prompt.cost.generic, 1);
                assert_eq!(prompt.cost.required, [0, 0, 2, 0, 0, 0]);
                Prompt::SpellCast(prompt)
            },
            |h| {
                assert!(h.query_by_label("Choose a target").is_none());
                assert!(h.query_by_label("Choose X").is_none());
                assert!(h.query_by_label("Choose X life to pay").is_none());
                assert!(h.query_by_label("Use alternative cost").is_none());
                click(h, Role::Button, "Cast spell");
            },
            true,
        );
    }
}

#[test]
fn bitter_triumph_funds_each_additional_cost_in_both_seats() {
    use mtg_runner::session::Query;

    struct StagedCast {
        base: FormState,
        payment: Option<(Action, Vec<ManaUse>)>,
    }

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();

    for actor in [Player::One, Player::Two] {
        for (label, summary, additional, life) in [
            (
                "Discard Ponder",
                "Additional cost: discard Ponder",
                AdditionalPayment::Discard { card: ObjectId(2) },
                20,
            ),
            (
                "Pay 3 life",
                "Additional cost: pay 3 life",
                AdditionalPayment::PayLife,
                17,
            ),
        ] {
            let spell = ObjectId(1);
            let opponent = actor.opponent();
            let setup = Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Bitter Triumph", actor, Zone::Hand),
                    ("Ponder", actor, Zone::Hand),
                    ("Brainstorm", opponent, Zone::Hand),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Forest", actor, Zone::Battlefield),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                    ("Chandra, Chill of Compliance", opponent, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            let before = game.snapshot().clone();
            let actor_frame = Frame {
                revision: 0,
                status: Status::Decision {
                    actor,
                    control: Control::Human,
                },
                match_view: session.observe(actor).unwrap().match_view,
                game: Some(game.observe(actor)),
                prompt: None,
            };
            let mut h = Harness::builder()
                .with_size([650.0, 900.0])
                .with_context_setup(configure)
                .build_ui_state(
                    |ui, s: &mut StagedCast| {
                        let base = &mut s.base;
                        let intent = match (&base.prompt, &s.payment) {
                            (Prompt::ManaPayment(prompt), Some((action, uses))) => base
                                .form
                                .show_payment(ui, &base.frame, prompt, action, uses),
                            _ => base.form.show_staged(ui, &base.frame, &base.prompt),
                        };
                        if intent.is_some() {
                            base.output = intent;
                        }
                    },
                    StagedCast {
                        base: FormState {
                            form: Form::default(),
                            frame: actor_frame,
                            prompt: Prompt::Priority(
                                game.priority_prompt_for_payment(actor, true).unwrap(),
                            ),
                            output: None,
                        },
                        payment: None,
                    },
                );
            h.run();
            h.get_by_role_and_label(Role::Button, "Cast: Bitter Triumph")
                .click_accesskit();
            h.run();
            assert!(matches!(
                h.state_mut().base.output.take(),
                Some(Intent::Query(Query::TargetedCast(id))) if id == spell
            ));
            h.state_mut().base.prompt =
                Prompt::TargetedCast(game.cast_prompt_for_payment(actor, spell, true).unwrap());
            h.run();
            assert!(
                h.query_by_role_and_label(Role::RadioButton, "Discard Bitter Triumph")
                    .is_none()
            );
            assert!(
                h.query_by_role_and_label(Role::RadioButton, "Discard Brainstorm")
                    .is_none()
            );
            h.get_by_role_and_label(Role::RadioButton, "Grizzly Bears");
            h.get_by_role_and_label(Role::RadioButton, "Chandra, Chill of Compliance")
                .click_accesskit();
            h.run();
            h.get_by_role_and_label(Role::RadioButton, label)
                .click_accesskit();
            h.run();
            let expected = Action::CastPaid {
                spell,
                target: Target::Object(ObjectId(7)),
                payment: CastPayment::ManaAndAdditional {
                    additional,
                    payment: [0; 6],
                },
            };
            for button in [
                "Continue to payment",
                "Swamp (#4): Add Black",
                "Forest (#5): Add Green",
            ] {
                h.get_by_role_and_label(Role::Button, button)
                    .click_accesskit();
                h.run();
                let s = h.state_mut();
                let Some(Intent::Query(Query::ManaPayment { action, abilities })) =
                    s.base.output.take()
                else {
                    panic!("expected the locked funding request from {button}")
                };
                assert_eq!(*action, expected);
                s.base.prompt = Prompt::ManaPayment(
                    game.mana_payment_prompt(actor, &action, &abilities)
                        .unwrap(),
                );
                s.payment = Some((*action, abilities));
                s.base.form.reset_payment();
                h.run();
                h.get_by_label(summary);
                h.get_by_label("Target: Chandra, Chill of Compliance");
            }
            assert_eq!(game.snapshot(), &before);
            h.get_by_role_and_label(Role::Button, "Confirm payment")
                .click_accesskit();
            h.run();
            let Some(Intent::Submit(Response::Game(action))) = h.state_mut().base.output.take()
            else {
                panic!("expected the funded cast")
            };
            game.act(actor, &action).unwrap();
            let view = game.observe(opponent);
            assert_eq!(view.state.life[actor.index()], life);
            assert_eq!(view.stack.len(), 1);
            assert!(!view.characteristics.contains_key(&ObjectId(2)));
        }
    }
}

#[test]
fn wail_forms_lock_modes_and_route_each_private_resolution_choice() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut objects: Vec<_> = [
            ("Wail of the Forgotten", caster, Zone::Hand),
            ("Island", caster, Zone::Battlefield),
            ("Swamp", caster, Zone::Battlefield),
            ("Grizzly Bears", opponent, Zone::Battlefield),
            ("Forest", opponent, Zone::Hand),
            ("Brainstorm", opponent, Zone::Hand),
            ("Ponder", caster, Zone::Library),
            ("Plains", caster, Zone::Library),
            ("Ornithopter", caster, Zone::Library),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect();
        objects.extend((0..8).map(|_| SetupObject {
            card: "Island".into(),
            owner: caster,
            zone: Zone::Graveyard,
        }));
        let spell = ObjectId(1);
        let case = Case {
            schema: 5,
            name: "wail-forms".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Wail forms v1".into(),
                file: file!().into(),
                method: "wail_forms_lock_modes_and_route_each_private_resolution_choice".into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(Setup {
                active: caster,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor: caster,
                    action: Action::TapLand {
                        source: ObjectId(2),
                        mana: Mana::Blue,
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::TapLand {
                        source: ObjectId(3),
                        mana: Mana::Black,
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::CastModes {
                        spell,
                        payment: [0, 1, 1, 0, 0, 0],
                        modes: vec![
                            ModeSelection {
                                index: 0,
                                targets: vec![Target::Object(ObjectId(4))],
                            },
                            ModeSelection {
                                index: 1,
                                targets: vec![Target::Player(opponent)],
                            },
                            ModeSelection {
                                index: 2,
                                targets: vec![],
                            },
                        ],
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Resolve {
                        choice: ResolutionChoice::DiscardCards {
                            cards: vec![ObjectId(5)],
                        },
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::Resolve {
                        choice: ResolutionChoice::KeepOneAndGraveyard {
                            card: ObjectId(8),
                            graveyard: vec![ObjectId(7), ObjectId(9)],
                        },
                    },
                },
            ],
            assertions: vec![],
        };
        let payment = "Continue to payment";
        let player = if opponent == Player::One {
            "Player 1"
        } else {
            "Player 2"
        };
        exercise_case(
            "announce Wail",
            &case,
            &defs,
            2,
            |game, actor| Prompt::Modal(game.modal_prompt_for_payment(actor, spell, true).unwrap()),
            |form| {
                click(
                    form,
                    Role::CheckBox,
                    "Look at your top 3 cards. Put one into your hand and the rest into your graveyard",
                );
                click(form, Role::CheckBox, "Target opponent discards a card");
                click(
                    form,
                    Role::CheckBox,
                    "Return target nonland permanent to its owner's hand",
                );
                assert!(
                    form.get_by_role_and_label(Role::Button, payment)
                        .accesskit_node()
                        .is_disabled()
                );
                click(form, Role::CheckBox, "Grizzly Bears (#4)");
                assert!(
                    form.get_by_role_and_label(Role::Button, payment)
                        .accesskit_node()
                        .is_disabled()
                );
                click(form, Role::CheckBox, player);
                click(form, Role::Button, payment);
            },
            true,
        );
        let resolution = |game: &Game<'_>, actor| {
            Prompt::Resolution(game.resolution_prompt(actor).unwrap().unwrap())
        };
        exercise_case(
            "opponent discards",
            &case,
            &defs,
            5,
            resolution,
            |form| {
                assert!(form.query_by_label("Ponder").is_none());
                click(form, Role::CheckBox, "Forest");
                click(form, Role::Button, "Confirm choice");
            },
            false,
        );
        exercise_case(
            "caster looks",
            &case,
            &defs,
            6,
            resolution,
            |form| {
                assert!(form.query_by_label("Brainstorm").is_none());
                assert!(
                    form.get_by_role_and_label(Role::Button, "Confirm choice")
                        .accesskit_node()
                        .is_disabled()
                );
                click(form, Role::RadioButton, "Plains");
                click(form, Role::Button, "Confirm choice");
            },
            false,
        );
    }
}

#[test]
fn plague_engineer_form_confirms_a_legal_multiword_creature_type() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut decisions: Vec<_> = (2..=4)
            .map(|id| Decision {
                actor,
                action: Action::TapLand {
                    source: ObjectId(id),
                    mana: Mana::Black,
                },
            })
            .collect();
        decisions.extend([
            Decision {
                actor,
                action: Action::CastCreature {
                    spell: ObjectId(1),
                    payment: [0, 0, 3, 0, 0, 0],
                },
            },
            Decision {
                actor,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
            Decision {
                actor,
                action: Action::ChooseCreatureType {
                    creature_type: "Time Lord".into(),
                },
            },
        ]);
        let case = Case {
            schema: 5,
            name: format!("plague-engineer-form-{actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Plague Engineer v1".into(),
                file: file!().into(),
                method: "plague_engineer_form_confirms_a_legal_multiword_creature_type".into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Plague Engineer", actor, Zone::Hand),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Swamp", actor, Zone::Battlefield),
                    ("Ponder", opponent, Zone::Hand),
                ]
                .into_iter()
                .map(|(name, owner, zone)| SetupObject {
                    card: name.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: vec![],
        };

        exercise_case(
            &case.name,
            &case,
            &defs,
            6,
            |game, player| {
                assert_eq!(game.replacement_prompt(opponent), Err(Error::Priority));
                Prompt::Replacement(game.replacement_prompt(player).unwrap().unwrap())
            },
            |h| {
                h.get_by_label("Choose a creature type");
                h.get_by_label("Plague Engineer is entering the battlefield");
                h.get_by_role_and_label(Role::TextInput, "Creature type")
                    .focus();
                h.run();
                h.get_by_role_and_label(Role::TextInput, "Creature type")
                    .type_text("time");
                h.run();
                assert!(
                    h.get_by_role_and_label(Role::Button, "Confirm creature type")
                        .accesskit_node()
                        .is_disabled()
                );
                assert!(h.state().output.is_none());
                h.get_by_role_and_label(Role::TextInput, "Creature type")
                    .type_text(" lord");
                h.run();
                click(h, Role::Button, "Confirm creature type");
            },
            false,
        );
    }
}

#[test]
fn shredders_technique_form_announces_target_and_sneak_cost_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spell = ObjectId(1);
    let attacker = ObjectId(2);
    let target = ObjectId(3);
    let swamp = ObjectId(4);
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "Shredder's Technique form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Shredder's Technique v1".into(),
                file: file!().into(),
                method: "shredders_technique_form_announces_target_and_sneak_cost_in_both_seats"
                    .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Shredder's Technique", actor, Zone::Hand),
                    ("Ornithopter", actor, Zone::Battlefield),
                    ("Dread of Night", opponent, Zone::Battlefield),
                    ("Swamp", actor, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: [actor, opponent, actor, opponent]
                .into_iter()
                .map(|actor| Decision {
                    actor,
                    action: Action::Pass,
                })
                .collect(),
            assertions: vec![],
        };
        let payment = [0, 0, 1, 0, 0, 0];
        case.decisions.extend([
            Decision {
                actor,
                action: Action::DeclareAttackers {
                    attackers: vec![attacker],
                },
            },
            Decision {
                actor,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::DeclareBlockers { blocks: vec![] },
            },
            Decision {
                actor,
                action: Action::TapLand {
                    source: swamp,
                    mana: Mana::Black,
                },
            },
            Decision {
                actor,
                action: Action::CastPaid {
                    spell,
                    target: Target::Object(target),
                    payment: CastPayment::AlternativeAndMana {
                        alternative: AlternativePayment::Sneak { attacker },
                        payment,
                    },
                },
            },
        ]);
        exercise_case(
            "announce Shredder's Technique with Sneak",
            &case,
            &defs,
            case.decisions.len() - 1,
            |game, actor| {
                let prompt = game.cast_prompt_for_payment(actor, spell, true).unwrap();
                assert!(!prompt.mana_payable);
                assert_eq!(prompt.alternative_mana.required, payment);
                Prompt::TargetedCast(prompt)
            },
            |h| {
                h.get_by_label("Sneak — Choose an unblocked attacker to return");
                assert!(h.state().output.is_none());
                click(h, Role::RadioButton, "Dread of Night");
                assert!(h.state().output.is_none());
                click(h, Role::RadioButton, "Return Ornithopter");
                h.get_by_label("Mana for Sneak");
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn snapcaster_mage_uses_public_graveyard_targets_and_staged_cast_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mage = ObjectId(1);
    let bolt = ObjectId(2);
    let red = [0, 0, 0, 1, 0, 0];
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("Snapcaster Mage form {actor:?}"),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Snapcaster Mage v1".into(),
                file: file!().into(),
                method:
                    "snapcaster_mage_uses_public_graveyard_targets_and_staged_cast_in_both_seats"
                        .into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects: [
                    ("Snapcaster Mage", actor, Zone::Hand),
                    ("Lightning Bolt", actor, Zone::Graveyard),
                    ("Ponder", actor, Zone::Graveyard),
                    ("Spell Pierce", opponent, Zone::Graveyard),
                    ("Island", actor, Zone::Battlefield),
                    ("Island", actor, Zone::Battlefield),
                    ("Mountain", actor, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor,
                    action: Action::PayWithManaAbilities {
                        action: Box::new(Action::CastCreature {
                            spell: mage,
                            payment: [0, 2, 0, 0, 0, 0],
                        }),
                        abilities: [ObjectId(5), ObjectId(6)]
                            .into_iter()
                            .map(|source| ManaUse {
                                source,
                                mana: Mana::Blue,
                            })
                            .collect(),
                    },
                },
                Decision {
                    actor,
                    action: Action::Pass,
                },
                Decision {
                    actor: opponent,
                    action: Action::Pass,
                },
            ],
            assertions: vec![],
        };
        let mut game = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
        for decision in &case.decisions {
            game.act(decision.actor, &decision.action).unwrap();
        }
        let trigger = game.trigger_target_prompt(actor).unwrap().unwrap();
        let open_graveyard = case.decisions.len();
        case.decisions.push(Decision {
            actor,
            action: Action::ChooseTriggerTarget {
                ability: trigger.ability.object,
                target: Some(Target::Object(bolt)),
            },
        });
        let seat = match actor {
            Player::One => "Player 1",
            Player::Two => "Player 2",
        };
        exercise_case(
            "Snapcaster Mage entry target",
            &case,
            &defs,
            open_graveyard,
            |game, actor| {
                Prompt::TriggerTarget(game.trigger_target_prompt(actor).unwrap().unwrap())
            },
            |h| {
                h.get_by_label("Choose a card to give flashback");
                let other = if actor == Player::One {
                    "Player 2"
                } else {
                    "Player 1"
                };
                assert!(
                    h.query_by_label(&format!("Spell Pierce (#4) — {other}'s graveyard"))
                        .is_none()
                );
                click(
                    h,
                    Role::RadioButton,
                    &format!("Lightning Bolt (#2) — {seat}'s graveyard"),
                );
                click(h, Role::Button, "Confirm trigger target");
            },
            false,
        );
        case.decisions.extend([
            Decision {
                actor,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
            Decision {
                actor,
                action: Action::TapLand {
                    source: ObjectId(7),
                    mana: Mana::Red,
                },
            },
            Decision {
                actor,
                action: Action::Cast {
                    spell: bolt,
                    target: Target::Player(opponent),
                    payment: red,
                },
            },
        ]);
        let other = match opponent {
            Player::One => "Player 1",
            Player::Two => "Player 2",
        };
        exercise_case(
            "Snapcaster Mage mana flashback",
            &case,
            &defs,
            case.decisions.len() - 1,
            |game, actor| {
                assert!(game.observe(actor).mana_flashback.contains(&bolt));
                Prompt::TargetedCast(game.cast_prompt_for_payment(actor, bolt, true).unwrap())
            },
            |h| {
                click(h, Role::RadioButton, other);
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn lilianas_defeat_form_shows_only_black_targets_and_opens_payment() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let case = Case {
            schema: 5,
            name: "lilianas-defeat-form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Liliana's Defeat forms v1".into(),
                file: file!().into(),
                method: "lilianas_defeat_form_shows_only_black_targets_and_opens_payment".into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(Setup {
                active: caster,
                life: [20; 2],
                objects: [
                    ("Liliana's Defeat", caster, Zone::Hand),
                    ("Swamp", caster, Zone::Battlefield),
                    ("Orcish Bowmasters", opponent, Zone::Battlefield),
                    ("Kaito, Bane of Nightmares", opponent, Zone::Battlefield),
                    ("Delver of Secrets", opponent, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![
                Decision {
                    actor: caster,
                    action: Action::TapLand {
                        source: ObjectId(2),
                        mana: Mana::Black,
                    },
                },
                Decision {
                    actor: caster,
                    action: Action::Cast {
                        spell: ObjectId(1),
                        target: Target::Object(ObjectId(4)),
                        payment: [0, 0, 1, 0, 0, 0],
                    },
                },
            ],
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            1,
            |game, actor| {
                Prompt::TargetedCast(
                    game.cast_prompt_for_payment(actor, ObjectId(1), true)
                        .unwrap(),
                )
            },
            |h| {
                h.get_by_role_and_label(Role::RadioButton, "Orcish Bowmasters");
                assert!(
                    h.query_by_role_and_label(Role::RadioButton, "Delver of Secrets")
                        .is_none()
                );
                click(h, Role::RadioButton, "Kaito, Bane of Nightmares");
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn stern_scolding_form_locks_the_creature_spell_target_in_both_seats() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let creature = "4/2 stack creature";
    defs.insert(
        creature.into(),
        Definition::Creature {
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 4,
                toughness: 2,
            },
            additional_types: Default::default(),
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let setup = Setup {
            active: opponent,
            life: [20; 2],
            objects: [
                ("Stern Scolding", caster, Zone::Hand),
                ("Island", caster, Zone::Battlefield),
                (creature, opponent, Zone::Hand),
                ("Delver of Secrets", opponent, Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut decisions = vec![
            Decision {
                actor: opponent,
                action: Action::CastCreature {
                    spell: ObjectId(3),
                    payment: [0; 6],
                },
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
            Decision {
                actor: caster,
                action: Action::TapLand {
                    source: ObjectId(2),
                    mana: Mana::Blue,
                },
            },
        ];
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        for decision in &decisions {
            game.act(decision.actor, &decision.action).unwrap();
        }
        let target = game.observe(caster).stack.last().unwrap().object;
        decisions.push(Decision {
            actor: caster,
            action: Action::Cast {
                spell: ObjectId(1),
                target: Target::Object(target),
                payment: [0, 1, 0, 0, 0, 0],
            },
        });
        let case = Case {
            schema: 5,
            name: "stern-scolding-form".into(),
            source: Source {
                engine: "project-original".into(),
                revision: "C03 Stern Scolding forms v1".into(),
                file: file!().into(),
                method: "stern_scolding_form_locks_the_creature_spell_target_in_both_seats".into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: vec![],
        };
        exercise_case(
            &case.name,
            &case,
            &defs,
            3,
            |game, actor| {
                Prompt::TargetedCast(
                    game.cast_prompt_for_payment(actor, ObjectId(1), true)
                        .unwrap(),
                )
            },
            |h| {
                assert!(
                    h.query_by_role_and_label(Role::RadioButton, "Delver of Secrets")
                        .is_none()
                );
                click(h, Role::RadioButton, creature);
                click(h, Role::Button, "Continue to payment");
            },
            true,
        );
    }
}

#[test]
fn dark_ritual_form_funds_the_cast_then_mana_appears_only_after_resolution() {
    exercise_ritual_form("Dark Ritual", 0, 0, 3);
}

#[test]
fn cabal_ritual_form_funds_both_symbols_and_resolves_threshold() {
    exercise_ritual_form("Cabal Ritual", 1, 6, 3);
    exercise_ritual_form("Cabal Ritual", 1, 7, 5);
}

fn exercise_ritual_form(ritual: &str, generic: u16, graveyard_count: usize, expected: u16) {
    use mtg_runner::session::Query;

    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();

    for actor in [Player::One, Player::Two] {
        let mut objects = vec![
            SetupObject {
                card: ritual.into(),
                owner: actor,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "Swamp".into(),
                owner: actor,
                zone: Zone::Battlefield,
            },
        ];
        if generic > 0 {
            objects.push(SetupObject {
                card: "Island".into(),
                owner: actor,
                zone: Zone::Battlefield,
            });
        }
        objects.extend((0..graveyard_count).map(|_| SetupObject {
            card: "Island".into(),
            owner: actor,
            zone: Zone::Graveyard,
        }));
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects,
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let before = game.snapshot().clone();
        let frame = Frame {
            revision: 0,
            status: Status::Decision {
                actor,
                control: Control::Human,
            },
            match_view: session.observe(actor).unwrap().match_view,
            game: Some(game.observe(actor)),
            prompt: None,
        };
        type CastForm = (FormState, Option<(Action, Vec<ManaUse>)>);
        let mut h = Harness::builder()
            .with_size([600.0, 900.0])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, (state, funding): &mut CastForm| {
                    let intent = match (&state.prompt, funding) {
                        (Prompt::ManaPayment(prompt), Some((action, abilities))) => state
                            .form
                            .show_payment(ui, &state.frame, prompt, action, abilities),
                        _ => state.form.show_staged(ui, &state.frame, &state.prompt),
                    };
                    if intent.is_some() {
                        state.output = intent;
                    }
                },
                (
                    FormState {
                        form: Form::default(),
                        frame,
                        prompt: Prompt::Priority(
                            game.priority_prompt_for_payment(actor, true).unwrap(),
                        ),
                        output: None,
                    },
                    None,
                ),
            );
        let press = |h: &mut Harness<'_, CastForm>, label: &str| {
            h.get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            h.run();
        };
        h.run();
        press(&mut h, &format!("Cast: {ritual}"));
        let Some(Intent::Query(Query::SpellCast(spell))) = h.state_mut().0.output.take() else {
            panic!("expected the untargeted cast query");
        };
        h.state_mut().0.prompt = Prompt::SpellCast(
            game.spell_cast_prompt_for_payment(actor, spell, true)
                .unwrap(),
        );
        h.run();

        let mut steps = vec![("Cast spell", 0, 0), ("Swamp (#2): Add Black", 1, 0)];
        if generic > 0 {
            steps.push(("Island (#3): Add Blue", 1, 1));
        }
        for (label, expected_black, expected_blue) in steps {
            press(&mut h, label);
            let (state, draft) = h.state_mut();
            let Some(Intent::Query(Query::ManaPayment { action, abilities })) = state.output.take()
            else {
                panic!("expected a staged payment query");
            };
            assert_eq!(
                *action,
                Action::CastSpell {
                    spell,
                    payment: [0; 6]
                }
            );
            let payment = game
                .mana_payment_prompt(actor, &action, &abilities)
                .unwrap();
            assert_eq!(payment.cost.required, [0, 0, 1, 0, 0, 0]);
            assert_eq!(payment.cost.generic, generic);
            assert_eq!(payment.available[2], expected_black);
            assert_eq!(payment.available[1], expected_blue);
            state.prompt = Prompt::ManaPayment(payment);
            state.form.reset_payment();
            *draft = Some((*action, abilities));
            h.run();
        }

        assert_eq!(game.snapshot(), &before);
        press(&mut h, "Confirm payment");
        let Some(Intent::Submit(Response::Game(action))) = h.state_mut().0.output.take() else {
            panic!("expected a funded cast");
        };
        game.act(actor, &action).unwrap();
        let on_stack = game.observe(actor);
        assert_eq!(on_stack.stack.len(), 1);
        assert_eq!(on_stack.mana[actor.index()], [0; 6]);
        game.act(actor, &Action::Pass).unwrap();
        game.act(actor.opponent(), &Action::Pass).unwrap();
        let resolved = game.observe(actor);
        assert!(resolved.stack.is_empty());
        assert_eq!(resolved.mana[actor.index()], [0, 0, expected, 0, 0, 0]);
    }
}
