//! App-local AccessKit events against the production PlayApp and worker.
//! Only the definition catalogue is replaced, with original fixture cards.
#![cfg(feature = "gui-tests")]

extern crate mtg_cards as production_cards;
extern crate self as mtg_cards;
pub use mtg_desktop::decisions;
pub use production_cards::*;

#[allow(dead_code)]
#[path = "../src/live.rs"]
mod live;
#[allow(dead_code)]
#[path = "../src/play.rs"]
mod play;
#[allow(dead_code)]
#[path = "../src/replay.rs"]
mod replay;
#[allow(dead_code)]
#[path = "../src/selection.rs"]
mod selection;
#[allow(dead_code)]
#[path = "../src/ui.rs"]
mod ui;
#[allow(dead_code)]
#[path = "../src/worker_process.rs"]
mod worker_process;

use eframe::egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use live::{Command, State, Update, Worker};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::match_play;
use mtg_runner::{
    matches::Config,
    session::{Control, Frame, Prompt, Query, Response, Session, Status},
};
use play::PlayApp;
use std::{
    thread,
    time::{Duration, Instant},
};

const ACTOR: Player = Player::One;
const OPPONENT: Player = Player::Two;
const LAND: &str = "Cinder Reach";
const TOLL: &str = "Relay Toll";
const LEFT: &str = "Porcelain Sentry";
const RIGHT: &str = "Linen Sentry";
const TARGETED: &str = "Chromatic Gauge";
const MODAL: &str = "Beacon Relay";
const DIVIDED: &str = "Forking Flare";
const ZERO_DIVIDED: &str = "Falling Sparks";
const REPLICATE: &str = "Pulse Array";

fn red(n: u16) -> [u16; 6] {
    [0, 0, 0, n, 0, 0]
}

pub fn turn_scenario_definitions() -> Definitions {
    let red_cost = ManaCost {
        required: red(1),
        ..Default::default()
    };
    let creature = Definition::Creature {
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 0,
            toughness: 8,
        },
        additional_types: Default::default(),
        abilities: Default::default(),
        keywords: Default::default(),
    };
    Definitions::from([
        (LAND.into(), Definition::BasicLand { mana: Mana::Red }),
        // The included worker FIFO regression opens its ordinary Island replay.
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        (LEFT.into(), creature.clone()),
        (RIGHT.into(), creature),
        (
            TOLL.into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Controller,
                    change: GenericCostChange::Increase(1),
                }]
                .into(),
                ability: None,
            },
        ),
        (
            TARGETED.into(),
            Definition::Instant {
                cost: ManaCost {
                    generic: 1,
                    phyrexian: [0, 1, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            MODAL.into(),
            Definition::ModalSpell {
                cost: red_cost.clone(),
                timing: SpellTiming::Sorcery,
                modes: vec![Effect::DestroyArtifact, Effect::Damage { amount: 5 }],
            },
        ),
        (
            DIVIDED.into(),
            Definition::DividedCreatureDamage {
                cost: red_cost.clone(),
                timing: SpellTiming::Sorcery,
                amount: 3,
                minimum_targets: 2,
                alternative: Some(AlternativeCost::ReturnLand {
                    land_type: BasicLandType::Mountain,
                }),
            },
        ),
        (
            ZERO_DIVIDED.into(),
            Definition::DividedCreatureDamage {
                cost: red_cost.clone(),
                timing: SpellTiming::Sorcery,
                amount: 3,
                minimum_targets: 0,
                alternative: None,
            },
        ),
        (
            REPLICATE.into(),
            Definition::ReplicateSpell {
                cost: red_cost.clone(),
                timing: SpellTiming::Sorcery,
                effect: Effect::Damage { amount: 1 },
                replicate: red_cost,
            },
        ),
    ])
}

fn config(card: &str) -> Config {
    let mut main = serde_json::json!({(LAND): 56, (card): 4});
    if card == DIVIDED {
        main[LAND] = 44.into();
        for permanent in [TOLL, LEFT, RIGHT] {
            main[permanent] = 4.into();
        }
    }
    serde_json::from_value(serde_json::json!({
        "setup": {
            "decks": [
                {"main": main, "sideboard": {}},
                {"main": {(LAND): 60}, "sideboard": {}}
            ],
            "first_chooser": ACTOR, "seed": 7
        },
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 10000
    }))
    .unwrap()
}

fn wait(worker: &Worker, predicate: impl Fn(&Update) -> bool) -> Update {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let update = worker.snapshot();
        assert_ne!(update.state, State::Failed, "{update:?}");
        if predicate(&update) {
            return update;
        }
        assert!(Instant::now() < deadline, "worker timeout: {update:?}");
        thread::sleep(Duration::from_millis(1));
    }
}

fn command(worker: &Worker, input: Command) -> Update {
    let serial = worker.send(input).unwrap();
    wait(worker, |u| u.acknowledged >= serial)
}

fn advance(session: &mut Session<'_>) {
    while !matches!(
        session.status(),
        Status::Decision {
            actor: ACTOR,
            control: Control::Human
        }
    ) {
        assert!(!matches!(session.status(), Status::Finished(_)));
        session.advance().unwrap();
    }
}

fn land_ids(frame: &Frame) -> Vec<ObjectId> {
    frame
        .game
        .as_ref()
        .unwrap()
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield && o.controller == ACTOR && o.card == LAND && !o.tapped
        })
        .map(|o| o.id)
        .collect()
}

fn public_id(frame: &Frame, card: &str) -> Option<ObjectId> {
    frame
        .game
        .as_ref()
        .unwrap()
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Zone::Battlefield && o.controller == ACTOR && o.card == card)
        .map(|o| o.id)
}

fn setup_response(frame: &Frame) -> Response {
    let action = match frame.prompt.as_ref().unwrap() {
        Prompt::Match(match_play::Prompt::ChooseStarter { .. }) => {
            return Response::Match(match_play::Action::ChooseStarter { starter: ACTOR });
        }
        Prompt::Opening(OpeningPrompt::Mulligan { .. }) => Action::Mulligan { take: false },
        Prompt::Turn(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
        Prompt::Turn(TurnPrompt::Discard(p)) => {
            let hand = &frame.game.as_ref().unwrap().state.own_hand;
            let mut cards = p.candidates.clone();
            cards.sort_by_key(|id| hand.iter().find(|o| o.id == *id).unwrap().card != LAND);
            cards.truncate(p.count);
            Action::Discard { cards }
        }
        Prompt::Priority(p) => {
            let game = frame.game.as_ref().unwrap();
            if !game.stack.is_empty() {
                return Response::Game(Action::Pass);
            }
            if let Some(&land) = p.lands.first() {
                return Response::Game(Action::PlayLand { land });
            }
            let hand = &game.state.own_hand;
            for (card, candidates) in [
                (LEFT, &p.creature_spells),
                (RIGHT, &p.creature_spells),
                (TOLL, &p.untargeted_spells),
            ] {
                if card == TOLL && [LEFT, RIGHT].iter().any(|c| public_id(frame, c).is_none()) {
                    continue;
                }
                if public_id(frame, card).is_none()
                    && let Some(&spell) = candidates
                        .iter()
                        .find(|id| hand.iter().any(|o| o.id == **id && o.card == card))
                {
                    return Response::Game(if card == TOLL {
                        Action::CastSpell {
                            spell,
                            payment: [0; 6],
                        }
                    } else {
                        Action::CastCreature {
                            spell,
                            payment: [0; 6],
                        }
                    });
                }
            }
            Action::Pass
        }
        p => panic!("unexpected fixture setup prompt: {p:?}"),
    };
    Response::Game(action)
}

fn at_cast(worker: &Worker, session: &mut Session<'_>, card: &str) -> (Frame, ObjectId, Query) {
    for _ in 0..500 {
        advance(session);
        let frame = session.observe_for_payment(ACTOR, true).unwrap();
        let update = wait(worker, |u| {
            u.frame
                .as_ref()
                .is_some_and(|f| f.revision == frame.revision)
        });
        assert_eq!(update.frame.as_ref(), Some(&frame));
        if let Some(Prompt::Priority(p)) = &frame.prompt
            && frame.game.as_ref().unwrap().stack.is_empty()
            && land_ids(&frame).len() >= if card == REPLICATE { 3 } else { 1 }
            && (card != DIVIDED
                || [LEFT, RIGHT, TOLL]
                    .iter()
                    .all(|c| public_id(&frame, c).is_some()))
        {
            let Some(Prompt::Priority(pooled)) = session.observe(ACTOR).unwrap().prompt else {
                panic!("pooled priority");
            };
            let (staged, pooled, query): (_, _, fn(ObjectId) -> Query) = match card {
                MODAL => (&p.modal_spells, pooled.modal_spells, Query::Modal),
                DIVIDED | ZERO_DIVIDED => (
                    &p.divided_damage_spells,
                    pooled.divided_damage_spells,
                    Query::DividedDamage,
                ),
                _ => (&p.spells, pooled.spells, Query::TargetedCast),
            };
            if let Some(&spell) = staged.iter().find(|id| {
                frame
                    .game
                    .as_ref()
                    .unwrap()
                    .state
                    .own_hand
                    .iter()
                    .any(|o| o.id == **id && o.card == card)
            }) {
                assert!(!pooled.contains(&spell));
                assert!(session.query(frame.revision, ACTOR, query(spell)).is_err());
                return (frame, spell, query(spell));
            }
        }
        let response = setup_response(&frame);
        session
            .submit(frame.revision, ACTOR, response.clone())
            .unwrap();
        let update = command(
            worker,
            Command::Submit {
                revision: frame.revision,
                response,
            },
        );
        assert!(update.error.is_none(), "{update:?}");
    }
    panic!("fixture did not reach {card}");
}

fn click(h: &mut Harness<'_, PlayApp>, role: Role, label: &str) {
    let node = h
        .query_all_by_role_and_label(role, label)
        .next()
        .unwrap_or_else(|| panic!("missing {role:?} {label:?}"));
    assert!(!node.accesskit_node().is_disabled(), "disabled {label}");
    node.click_accesskit();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        h.run_steps(2);
        let u = h.state().update();
        assert_ne!(u.state, State::Failed, "{u:?}");
        assert!(u.error.is_none(), "{u:?}");
        if !h.state().is_busy() {
            return;
        }
        assert!(Instant::now() < deadline, "UI timed out on {label}");
        thread::sleep(Duration::from_millis(1));
    }
}

fn button(h: &mut Harness<'_, PlayApp>, label: &str) {
    click(h, Role::Button, label);
}

fn count(h: &mut Harness<'_, PlayApp>, label: &str, n: u16) {
    h.get_by_role_and_label(Role::SpinButton, label)
        .set_value_accesskit(f64::from(n));
    h.run_steps(2);
}

fn assert_button_disabled(h: &Harness<'_, PlayApp>, label: &str) {
    assert!(
        h.get_by_role_and_label(Role::Button, label)
            .accesskit_node()
            .is_disabled(),
        "expected disabled {label}"
    );
}

fn announce(h: &mut Harness<'_, PlayApp>, before: &Frame, card: &str, spell: ObjectId) -> Action {
    match card {
        MODAL => {
            button(h, &format!("Choose mode: {card}"));
            assert!(
                h.query_by_role_and_label(Role::Button, "Destroy an artifact")
                    .is_none()
            );
            button(h, "Damage { amount: 5 }");
            assert_button_disabled(h, "Continue to payment");
            click(h, Role::RadioButton, "Player 2");
            Action::CastMode {
                spell,
                mode: 1,
                target: Target::Player(OPPONENT),
                payment: [0; 6],
            }
        }
        DIVIDED => {
            button(h, &format!("Divide damage: {card}"));
            assert_button_disabled(h, "Continue to payment");
            count(h, LEFT, 1);
            count(h, RIGHT, 2);
            click(h, Role::CheckBox, "Use alternative cost");
            click(h, Role::RadioButton, LAND);
            let mut assignments = vec![
                DamageAllocation {
                    target: public_id(before, LEFT).unwrap(),
                    amount: 1,
                },
                DamageAllocation {
                    target: public_id(before, RIGHT).unwrap(),
                    amount: 2,
                },
            ];
            assignments.sort_by_key(|a| a.target);
            let Some(Prompt::DividedDamage(p)) = &h.state().update().query else {
                panic!("divided prompt")
            };
            let Some(AlternativePrompt::ReturnLand { candidates }) = &p.alternative else {
                panic!("return option")
            };
            Action::CastDividedDamage {
                spell,
                assignments,
                payment: CastPayment::AlternativeAndMana {
                    alternative: AlternativePayment::ReturnLand {
                        land: candidates[0],
                    },
                    payment: [0; 6],
                },
            }
        }
        ZERO_DIVIDED => {
            button(h, &format!("Divide damage: {card}"));
            let Some(Prompt::DividedDamage(p)) = &h.state().update().query else {
                panic!("divided prompt")
            };
            assert!(p.candidates.is_empty());
            assert_eq!((p.minimum_targets, p.maximum_targets), (0, 0));
            Action::CastDividedDamage {
                spell,
                assignments: vec![],
                payment: CastPayment::Mana([0; 6]),
            }
        }
        _ => {
            button(h, &format!("Cast: {card}"));
            assert_button_disabled(h, "Continue to payment");
            click(h, Role::RadioButton, "Player 2");
            if card == TARGETED {
                count(h, "Blue: 1 symbols", 1);
                Action::CastPaid {
                    spell,
                    target: Target::Player(OPPONENT),
                    payment: CastPayment::Phyrexian {
                        life_symbols: [0, 1, 0, 0, 0],
                        payment: [0; 6],
                    },
                }
            } else {
                count(h, "Additional copies (replicate)", 2);
                Action::CastReplicate {
                    spell,
                    target: Target::Player(OPPONENT),
                    times: 2,
                    payment: [0; 6],
                }
            }
        }
    }
}

#[test]
fn ordinary_targeted_forms_stage_edit_cancel_and_commit() {
    let _shutdown = worker_process::ShutdownGuard;
    let defs = turn_scenario_definitions();
    for card in [TARGETED, MODAL, DIVIDED, ZERO_DIVIDED, REPLICATE] {
        let config = config(card);
        let mut session =
            Session::development(config.clone(), &defs, [Control::Human, Control::Bot]).unwrap();
        let worker = Worker::development(config.clone(), ACTOR, || {});
        let (before, spell, typed) = at_cast(&worker, &mut session, card);
        let revision = before.revision;
        let opponent = session.observe(OPPONENT).unwrap();
        assert!(opponent.prompt.is_none());
        assert!(
            session
                .query_for_payment(revision, OPPONENT, typed.clone(), true)
                .is_err()
        );
        let stale = command(
            &worker,
            Command::Query {
                revision: revision - 1,
                query: typed.clone(),
            },
        );
        assert!(stale.error.as_deref().unwrap().contains("stale"));
        assert_eq!(stale.frame.as_ref(), Some(&before));
        assert!(stale.query.is_none());
        let hidden = opponent.game.as_ref().unwrap().state.own_hand[0].id;
        for identity in [hidden, ObjectId(u64::MAX)] {
            let query = match typed {
                Query::Modal(_) => Query::Modal(identity),
                Query::DividedDamage(_) => Query::DividedDamage(identity),
                _ => Query::TargetedCast(identity),
            };
            let rejected = command(&worker, Command::Query { revision, query });
            assert_eq!(
                rejected.error.as_deref(),
                Some(Error::IllegalObject.to_string().as_str())
            );
            assert_eq!(rejected.frame.as_ref(), Some(&before));
            assert!(rejected.query.is_none());
        }
        assert!(command(&worker, Command::Back).error.is_none());
        let app = PlayApp::siege_test_worker(worker, ACTOR);
        let mut h = Harness::builder()
            .with_size([1500.0, 1400.0])
            .with_context_setup(ui::configure)
            .build_ui_state(|ui, app: &mut PlayApp| app.show(ui), app);
        h.run();
        click(&mut h, Role::CheckBox, "Private inspection");
        assert_eq!(h.state().update().inspection.as_ref(), Some(&opponent));
        let action = announce(&mut h, &before, card, spell);
        let origin = h.state().update().query.clone();
        button(&mut h, "Continue to payment");
        let empty = h.state().update().clone();
        assert_eq!(empty.frame.as_ref(), Some(&before));
        assert_eq!(*empty.payment_draft.as_ref().unwrap().action, action);
        assert_button_disabled(&h, "Confirm payment");

        let n = if card == REPLICATE { 3 } else { 1 };
        let abilities: Vec<_> = land_ids(&before)
            .into_iter()
            .take(n)
            .map(|source| ManaUse {
                source,
                mana: Mana::Red,
            })
            .collect();
        let label = |source: ObjectId| format!("{LAND} (#{}): Add Red", source.0);
        button(&mut h, &label(abilities[0].source));
        button(&mut h, "Undo last mana ability");
        assert_eq!(h.state().update().query, empty.query);
        assert_eq!(h.state().update().payment_draft, empty.payment_draft);
        button(&mut h, &label(abilities[0].source));
        button(&mut h, "Edit announcement");
        assert_eq!(h.state().update().query, origin);
        assert!(h.state().update().payment_draft.is_none());
        button(&mut h, "Continue to payment");
        assert_eq!(h.state().update().payment_draft, empty.payment_draft);
        button(&mut h, "Back to actions");
        assert!(h.state().update().query.is_none());
        assert!(h.state().update().payment_draft.is_none());
        assert_eq!(h.state().update().frame.as_ref(), Some(&before));
        assert_eq!(h.state().update().inspection.as_ref(), Some(&opponent));

        assert_eq!(announce(&mut h, &before, card, spell), action);
        button(&mut h, "Continue to payment");
        for ability in &abilities {
            button(&mut h, &label(ability.source));
        }
        let funded = h.state().update().clone();
        assert_eq!(funded.frame.as_ref(), Some(&before));
        assert_eq!(funded.inspection.as_ref(), Some(&opponent));
        let draft = funded.payment_draft.as_ref().unwrap();
        assert_eq!(draft.abilities, abilities);
        assert_eq!(*draft.action, action);
        let Some(Prompt::ManaPayment(payment)) = funded.query.as_ref() else {
            panic!("funded prompt");
        };
        let expected_cost = if matches!(card, TARGETED | DIVIDED) {
            ManaCost {
                generic: 1,
                ..Default::default()
            }
        } else {
            ManaCost {
                required: red(n as u16),
                ..Default::default()
            }
        };
        assert_eq!(payment.cost, expected_cost);
        assert_eq!(payment.available, red(n as u16));
        let preview = Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: abilities.clone(),
        };
        assert_eq!(
            funded.query,
            Some(session.query(revision, ACTOR, preview.clone()).unwrap())
        );
        assert!(session.query(revision - 1, ACTOR, preview.clone()).is_err());
        assert!(session.query(revision, OPPONENT, preview).is_err());

        let expected_action = Action::PayWithManaAbilities {
            action: Box::new(action.with_mana_allocation(red(n as u16)).unwrap()),
            abilities,
        };
        if let Some(path) = std::env::var_os("M07_TARGETED_ARTIFACTS") {
            h.render()
                .unwrap()
                .save(std::path::Path::new(&path).join(format!("{card}.png")))
                .unwrap();
        }
        button(&mut h, "Confirm payment");
        session
            .submit(revision, ACTOR, Response::Game(expected_action.clone()))
            .unwrap();
        let after = h.state().update();
        assert_eq!(
            after.frame.as_ref(),
            Some(&session.observe_for_payment(ACTOR, true).unwrap())
        );
        assert_eq!(after.frame.as_ref().unwrap().revision, revision + 1);
        assert!(after.query.is_none() && after.payment_draft.is_none());
        assert_eq!(
            after.inspection.as_ref(),
            Some(&session.observe(OPPONENT).unwrap())
        );
        assert!(
            session
                .submit(revision, ACTOR, Response::Game(expected_action.clone()))
                .is_err()
        );
        assert_eq!(
            after.frame.as_ref(),
            Some(&session.observe_for_payment(ACTOR, true).unwrap())
        );

        if let Some(path) = std::env::var_os("M07_TARGETED_ARTIFACTS") {
            let evidence = serde_json::json!({
                "fixture": card, "config": config, "engine_source_hash": mtg_replay::rules::engine_source_hash(),
                "revision": revision, "before": before, "origin": origin,
                "empty": empty, "funded": funded, "expected_action": expected_action, "after": after
            });
            std::fs::write(
                std::path::Path::new(&path).join(format!("{card}.json")),
                serde_json::to_vec_pretty(&evidence).unwrap(),
            )
            .unwrap();
            std::fs::write(
                std::path::Path::new(&path).join("definitions.json"),
                serde_json::to_vec_pretty(&defs).unwrap(),
            )
            .unwrap();
        }
        button(&mut h, "Cancel session");
        assert_eq!(h.state().update().state, State::Cancelled);
        assert!(h.state().update().frame.is_none());
        assert!(h.state().update().query.is_none());
        assert!(h.state().update().payment_draft.is_none());
        assert!(h.state().update().inspection.is_none());
    }
}
