//! Exercise the real decision host with an in-memory worker mailbox.
use super::*;
use egui::Key;
use live::{Command, State, Update};
use mtg_core::{ObjectId, game::*};
use mtg_runner::session::{Prompt, Query, Response, Status};

mod board;
mod combat;
mod passing;
mod result;
mod sideboard;
mod zones;

type Screen = Harness<'static, ClientApp>;

fn open(update: Update, actor: Player) -> (Screen, mpsc::Receiver<Command>) {
    let (tx, rx) = mpsc::channel();
    let mut h = Harness::builder()
        .with_size([1100., 960.])
        .with_context_setup(ui::configure)
        .build_ui_state(
            |ui, app: &mut ClientApp| app.show(&mut viewport(ui)),
            ClientApp {
                human: actor,
                active: Some(PlayApp::baseline(update, actor, tx)),
                ..Default::default()
            },
        );
    h.run_steps(3);
    (h, rx)
}

fn deliver(h: &mut Screen, mut update: Update, sequence: u64, acknowledged: u64) {
    update.sequence = sequence;
    update.acknowledged = acknowledged;
    h.state_mut().active.as_mut().unwrap().apply_update(update);
    h.run_steps(3);
}

fn click(h: &mut Screen, label: &str) {
    h.get_by_label(label).click_accesskit();
    h.run_steps(2);
}

fn capture(h: &mut Screen, name: &str) {
    if let Some(dir) = std::env::var_os("MAGIC_UI_TEST_OUTPUT") {
        h.render()
            .unwrap()
            .save(PathBuf::from(dir).join(format!("decision-{name}.png")))
            .unwrap();
    }
}

fn modal(actor: Player) -> Prompt {
    Prompt::Modal(ModalPrompt {
        actor,
        spell: ObjectId(1),
        modes: vec![
            ModeOption {
                index: 0,
                effect: Effect::DamageEachTarget {
                    amount: 1,
                    maximum_targets: 2,
                },
            },
            ModeOption {
                index: 1,
                effect: Effect::DestroyArtifact,
            },
        ],
        multiple: None,
    })
}

#[test]
fn rejection_refresh_and_escape_preserve_only_the_matching_stage() {
    for actor in [Player::One, Player::Two] {
        let targets = frames::update(Case::Targets, actor);
        let (mut h, rx) = open(targets.clone(), actor);
        let first = "Cliff Sentry (#4)";
        let second = "River Scout (#5)";
        let next = "Continue to payment";
        for (i, chosen) in [None, Some(first), Some(second), Some(first), Some(first)]
            .into_iter()
            .enumerate()
        {
            if let Some(label) = chosen {
                click(&mut h, label);
            }
            let n = [0, 1, 2, 1, 2][i];
            h.get_by_label(&format!("Targets selected · {n} / 2"));
            if n < 2 {
                h.get_by_label(&format!("Choose {} more to continue.", 2 - n));
            }
            assert_eq!(h.get_by_label(next).accesskit_node().is_disabled(), n != 2);
            if actor == Player::One && i < 3 {
                capture(&mut h, &format!("targets-{n}"));
            }
        }
        click(&mut h, next);
        assert!(matches!(
            rx.try_recv(),
            Ok(Command::Query {
                revision: frames::REVISION,
                query: Query::ManaPayment { .. }
            })
        ));
        let mut refresh = targets.clone();
        refresh.inspection = None;
        deliver(&mut h, refresh, 2, 0);
        h.get_by_label("Targets selected · 2 / 2");
        assert!(h.get_by_label(next).accesskit_node().is_disabled());
        click(&mut h, next);
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert!(rx.try_recv().is_err());

        let mut rejected = targets.clone();
        rejected.error = Some("Check the proposed payment.".into());
        deliver(&mut h, rejected, 3, 1);
        h.get_by_label("Check the proposed payment.");
        click(&mut h, second);
        h.get_by_label("Targets selected · 1 / 2");
        click(&mut h, second);
        click(&mut h, next);
        assert!(matches!(
            rx.try_recv(),
            Ok(Command::Query {
                query: Query::ManaPayment { .. },
                ..
            })
        ));
        deliver(&mut h, frames::update(Case::Funding, actor), 4, 2);
        h.get_by_label("Edit announcement");
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(matches!(
            rx.try_recv(),
            Ok(Command::EditPayment {
                revision: frames::REVISION
            })
        ));
        deliver(&mut h, targets.clone(), 5, 3);
        h.get_by_label("Targets selected · 2 / 2");
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert!(matches!(
            rx.try_recv(),
            Ok(Command::Query {
                revision: frames::REVISION,
                query: Query::Modal(ObjectId(1))
            })
        ));
        let mut menu = targets.clone();
        menu.query = Some(modal(actor));
        deliver(&mut h, menu, 6, 4);
        h.get_by_label("Mode 1");
        h.get_by_label("Mode 2");
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert!(matches!(rx.try_recv(), Ok(Command::Back)));
        deliver(&mut h, frames::update(Case::Priority, actor), 7, 5);
        h.get_by_label("Pass priority");
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn bottom_requires_exact_order_and_old_input_cannot_submit_on_a_new_question() {
    for actor in [Player::One, Player::Two] {
        let mut update = frames::update(Case::Opening, actor);
        update.frame.as_mut().unwrap().prompt = Some(Prompt::Opening(OpeningPrompt::Bottom {
            actor,
            candidates: vec![ObjectId(1), ObjectId(2), ObjectId(3)],
            count: 2,
        }));
        let (mut h, rx) = open(update.clone(), actor);
        for label in ["Twin Currents", "River Ward"] {
            h.get_by_role_and_label(Role::CheckBox, label)
                .click_accesskit();
            h.run_steps(2);
        }
        assert!(
            h.get_by_role_and_label(Role::CheckBox, "Island")
                .accesskit_node()
                .is_disabled()
        );
        h.query_all_by_label("Down")
            .next()
            .unwrap()
            .click_accesskit();
        h.run_steps(2);
        let confirm = "Confirm bottom cards";
        h.get_by_label(confirm).focus();
        h.run_steps(3);
        h.key_down(Key::Enter);
        h.run_steps(2);
        assert!(
            matches!(rx.try_recv(), Ok(Command::Submit{revision:frames::REVISION,
            response:Response::Game(Action::Bottom{cards})}) if cards==[ObjectId(2),ObjectId(1)])
        );
        let mut priority = frames::update(Case::Priority, actor);
        priority.frame.as_mut().unwrap().revision += 1;
        deliver(&mut h, priority, 4, 1);
        h.get_by_label("Pass priority").focus();
        h.run_steps(2);
        h.key_down(Key::Enter);
        h.run_steps(2);
        h.key_up(Key::Enter);
        deliver(&mut h, update.clone(), 3, 1);
        deliver(&mut h, update, 5, 1);
        h.get_by_label("Pass priority");
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn revising_changing_actor_and_stopping_clear_the_draft() {
    let actor = Player::Two;
    let mut targets = frames::update(Case::Targets, actor);
    let (mut h, rx) = open(targets.clone(), actor);
    click(&mut h, "River Scout (#5)");
    let mut switched = targets.clone();
    if let Status::Decision { actor, .. } = &mut switched.frame.as_mut().unwrap().status {
        *actor = Player::One;
    }
    deliver(&mut h, switched, 2, 0);
    assert!(h.query_by_label("Continue to payment").is_none());
    deliver(&mut h, targets.clone(), 3, 0);
    h.get_by_label("Targets selected · 0 / 2");
    click(&mut h, "River Scout (#5)");
    targets.frame.as_mut().unwrap().revision += 1;
    deliver(&mut h, targets.clone(), 4, 0);
    h.get_by_label("Targets selected · 0 / 2");
    click(&mut h, "Cliff Sentry (#4)");
    let mut cancelled = targets;
    cancelled.state = State::Cancelled;
    cancelled.frame = None;
    cancelled.query = None;
    cancelled.inspection = None;
    deliver(&mut h, cancelled, 5, 0);
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert!(h.query_by_label("Continue to payment").is_none());
    assert!(rx.try_recv().is_err());
}

#[test]
fn focused_mana_count_owns_enter_and_escape() {
    let mut funding = frames::update(Case::Funding, Player::Two);
    let Some(Prompt::ManaPayment(prompt)) = &mut funding.query else {
        unreachable!()
    };
    prompt.available[1] = 2;
    let (mut h, rx) = open(funding, Player::Two);
    for key in [Key::Enter, Key::Escape] {
        let field = h.get_by_role_and_label(Role::SpinButton, "Blue (2 available)");
        field.focus();
        h.run_steps(3);
        h.get_by_role_and_label(Role::SpinButton, "Blue (2 available)")
            .click();
        h.run_steps(3);
        assert!(h.ctx.text_edit_focused());
        h.key_press(key);
        h.run_steps(3);
        h.get_by_label("Confirm payment");
        assert!(rx.try_recv().is_err());
    }
    click(&mut h, "Confirm payment");
    assert!(matches!(
        rx.try_recv(),
        Ok(Command::Submit {
            revision: frames::REVISION,
            response: Response::Game(Action::PayWithManaAbilities { .. })
        })
    ));
    assert!(rx.try_recv().is_err());
}

// Synthetic worker payloads cover the remaining UI01 rows. They exercise
// routing, redaction and accessible labels, not engine legality.
#[test]
fn every_prompt_reaches_its_owner_in_both_seats() {
    use serde_json::{from_value, json};
    use std::{collections::HashSet, mem::discriminant};
    let expected = include_str!("../../../../../docs/UI01.md")
        .lines()
        .filter(|s| s.starts_with("| Prompt::"))
        .count();
    for actor in [Player::One, Player::Two] {
        let start = frames::update(Case::Starter, actor);
        let (mut h, rx) = open(start, actor);
        let mut seen = HashSet::new();
        let mut visit = |mut update: Update, label: &str| {
            let p = update
                .query
                .as_ref()
                .or(update.frame.as_ref().unwrap().prompt.as_ref())
                .unwrap();
            seen.insert(discriminant(p));
            let sequence = h.state().active.as_ref().unwrap().update().sequence + 1;
            update.frame.as_mut().unwrap().revision += sequence;
            deliver(&mut h, update, sequence, 0);
            assert!(
                h.query_all_by_label(label).next().is_some(),
                "missing {label} for {actor:?}"
            );
            assert!(h.query_by_label_contains(frames::HIDDEN).is_none());
            assert!(rx.try_recv().is_err());
        };
        for &(case, label) in CASES {
            if matches!(
                case,
                Case::Starter
                    | Case::Opening
                    | Case::Priority
                    | Case::Targets
                    | Case::Funding
                    | Case::Combat
                    | Case::Resolution
                    | Case::Triggers
            ) {
                visit(frames::update(case, actor), label);
            }
        }
        visit(
            frames::update(Case::Alternative, actor),
            "Use alternative cost",
        );
        let cost = ManaCost::default();
        let available = [0; 6];
        let ability = match frames::update(Case::Triggers, actor)
            .frame
            .unwrap()
            .prompt
            .unwrap()
        {
            Prompt::Triggers(mut p) => p.abilities.remove(0),
            _ => unreachable!(),
        };
        for (p, label) in [
            (
                json!({"Replacement":{"actor":actor,"draw":actor,"effects":[{"id":{"source":5,"ability":0},"source_card":"River Scout"}]}}),
                "Apply replacement",
            ),
            (
                json!({"Legend":{"actor":actor,"name":"Scout","candidates":[4,5],"previous_keeps":[]}}),
                "Keep one Scout",
            ),
            (
                json!({"TriggerTarget":{"actor":actor,"ability":ability,"targets":[{"Object":4}],"minimum":1}}),
                "Triggered ability target",
            ),
            (
                json!({"SiegeCast":{"actor":actor,"card":1,"front_face":"Hill","back_face":"Keep","cost":cost,"available":available,"mana_sources":[]}}),
                "Cast Hill transformed?",
            ),
        ] {
            let mut u = frames::update(Case::Priority, actor);
            u.frame.as_mut().unwrap().prompt = Some(from_value(p).unwrap());
            visit(u, label);
        }
        let mut menu = frames::update(Case::Priority, actor);
        menu.query = Some(modal(actor));
        visit(menu, "Choose a mode");
        for (variant, mut fields, label) in [
            (
                "TieredCast",
                json!({"spell":1,"modes":[{"index":0,"cost":cost,"mode":{"name":"Ice","additional_generic":0,"instructions":[]}}]}),
                "Ice · {0} additional",
            ),
            (
                "SplitCast",
                json!({"spell":1,"halves":[{"name":"Snow","cost":cost,"instructions":[]}]}),
                "Snow",
            ),
            (
                "DividedDamage",
                json!({"cost":cost,"spell":1,"candidates":[4,5],"total_damage":3,"minimum_targets":1,"maximum_targets":2,"mana_payable":true,"alternative":null}),
                "Divide 3 damage",
            ),
            (
                "ClassLevel",
                json!({"cost":cost,"source":5,"level":2}),
                "Gain level 2",
            ),
            (
                "Equip",
                json!({"cost":cost,"source":6,"targets":[5]}),
                "Equip a creature",
            ),
            (
                "Fortify",
                json!({"cost":cost,"source":5,"targets":[6]}),
                "Fortify a land",
            ),
            (
                "ArtifactActivation",
                json!({"source":5,"targets":[actor]}),
                "Choose target player",
            ),
            (
                "ArtifactReturn",
                json!({"cost":cost,"source":5,"creatures":[]}),
                "Return exiled creatures",
            ),
            (
                "Crew",
                json!({"source":6,"required_power":1,"candidates":[{"creature":5,"power":2}]}),
                "Selected power: 0",
            ),
            (
                "SacrificeActivation",
                json!({"cost":cost,"source":5,"candidates":[5]}),
                "Sacrifice River Scout",
            ),
            (
                "ChannelActivation",
                json!({"cost":cost,"source":2,"targets":null}),
                "Activate River Ward",
            ),
            (
                "Ninjutsu",
                json!({"cost":cost,"source":2,"attackers":[5]}),
                "Ninjutsu River Ward",
            ),
            (
                "TapActivation",
                json!({"cost":cost,"source":5}),
                "Activate River Scout",
            ),
            (
                "Activation",
                json!({"source":5,"targets":[{"Object":4}]}),
                "Choose ability target",
            ),
            (
                "Mana",
                json!({"source":6,"choices":["Blue"]}),
                "Mana from Island",
            ),
            (
                "CreatureCast",
                json!({"cost":cost,"spell":2}),
                "Cast River Ward",
            ),
            (
                "SpellCast",
                json!({"cost":cost,"spell":1}),
                "Cast Twin Currents",
            ),
        ] {
            fields["actor"] = json!(actor);
            fields["available"] = json!(available);
            let mut u = frames::update(Case::Priority, actor);
            u.query = Some(
                from_value(json!({(variant):fields})).unwrap_or_else(|e| panic!("{variant}: {e}")),
            );
            visit(u, label);
        }
        assert_eq!(seen.len(), expected);
    }
}
