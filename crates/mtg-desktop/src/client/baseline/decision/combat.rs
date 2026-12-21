use super::{board::pointer, *};
use egui::Modifiers;

fn combat(actor: Player, step: Step, prompt: TurnPrompt) -> Update {
    let mut update = frames::update(Case::Combat, actor);
    let frame = update.frame.as_mut().unwrap();
    frame.prompt = Some(Prompt::Turn(prompt));
    let view = frame.game.as_mut().unwrap();
    let turn = view.turn.as_mut().unwrap();
    turn.step = step;
    if step == Step::DeclareBlockers {
        turn.active = actor.opponent();
    }
    let mut permanent = view.state.public_objects[0].clone();
    for (id, card) in [(7, "Northgate Siege"), (8, "Wave Caller")] {
        permanent.id = ObjectId(id);
        permanent.card = card.into();
        view.state.public_objects.push(permanent.clone());
    }
    view.state.public_objects[2].card = "Briar Guard".into();
    let mut guard = view.creatures[1].clone();
    guard.object = ObjectId(6);
    view.creatures.push(guard);
    update
}

fn done(h: &mut Screen) {
    h.key_press_modifiers(Modifiers::CTRL, Key::Enter);
    h.run_steps(3);
}

fn enter(h: &mut Screen, label: &str) {
    // A defender also has a battlefield card. Use its left-rail option.
    h.query_all_by_label(label)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .focus();
    h.run_steps(3);
    h.key_press(Key::Enter);
    h.run_steps(3);
}

#[track_caller]
fn submit_once(rx: &mpsc::Receiver<Command>) -> Action {
    let Command::Submit {
        revision: frames::REVISION,
        response: Response::Game(action),
    } = rx.try_recv().unwrap()
    else {
        panic!("expected combat response")
    };
    assert!(rx.try_recv().is_err());
    action
}

fn attack(actor: Player) -> AttackPrompt {
    AttackPrompt {
        actor,
        candidates: vec![ObjectId(5)],
        destinations: vec![
            Target::Player(actor.opponent()),
            Target::Object(ObjectId(7)),
            Target::Object(ObjectId(8)),
        ],
        required: vec![],
    }
}

#[test]
fn attack_choices_are_explicit_and_board_and_keyboard_match() {
    for actor in [Player::One, Player::Two] {
        let start = combat(
            actor,
            Step::DeclareAttackers,
            TurnPrompt::Attackers(attack(actor)),
        );
        let (mut h, rx) = open(start.clone(), actor);
        assert!(h.get_by_label("Attack all").accesskit_node().is_disabled());
        pointer(&mut h, "River Scout\n2 / 2");
        done(&mut h);
        assert!(rx.try_recv().is_err());
        pointer(&mut h, "› Attack");
        assert!(
            h.get_by_label("Confirm attackers")
                .accesskit_node()
                .is_disabled()
        );
        done(&mut h);
        assert!(rx.try_recv().is_err());
        pointer(&mut h, "Northgate Siege");
        pointer(&mut h, "› River Scout attacks Northgate Siege");
        h.get_by_label("1 · Attack · River Scout (#5) › Northgate Siege (#7)");
        if actor == Player::One {
            capture(&mut h, "attack");
        }
        pointer(&mut h, "Confirm attackers");
        let board = submit_once(&rx);
        assert_eq!(
            board,
            Action::DeclareAttacks {
                attacks: vec![Attack {
                    attacker: ObjectId(5),
                    destination: Target::Object(ObjectId(7))
                }]
            }
        );
        let (mut h, rx) = open(start, actor);
        enter(&mut h, "River Scout");
        h.get_by_role_and_label(Role::ComboBox, "River Scout attacks")
            .focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
        enter(&mut h, "Northgate Siege");
        assert!(!egui::Popup::is_any_open(&h.ctx));
        done(&mut h);
        assert_eq!(submit_once(&rx), board);
    }
}

#[test]
fn attack_all_clear_requirements_and_skip_never_commit_partially() {
    let actor = Player::One;
    let mut p = attack(actor);
    p.candidates.push(ObjectId(6));
    p.required = vec![ObjectId(5)];
    let start = combat(
        actor,
        Step::DeclareAttackers,
        TurnPrompt::Attackers(p.clone()),
    );
    let (mut h, rx) = open(start, actor);
    h.get_by_role_and_label(Role::ComboBox, "Defender for all")
        .click();
    h.run_steps(3);
    click(&mut h, "All at Wave Caller");
    click(&mut h, "Attack all");
    h.get_by_label("2 · Attack · Briar Guard (#6) › Wave Caller (#8)");
    click(&mut h, "Clear all");
    h.get_by_label("Must attack: River Scout");
    assert!(
        h.get_by_label("Confirm attackers")
            .accesskit_node()
            .is_disabled()
    );
    assert!(rx.try_recv().is_err());
    p.required.clear();
    p.destinations.truncate(1);
    let (mut h, rx) = open(
        combat(
            actor,
            Step::DeclareAttackers,
            TurnPrompt::Attackers(p.clone()),
        ),
        actor,
    );
    click(&mut h, "Attack all");
    click(&mut h, "Clear all");
    done(&mut h);
    assert!(rx.try_recv().is_err());
    click(&mut h, "Keep choosing");
    click(&mut h, "Confirm attackers");
    click(&mut h, "Skip attack");
    assert_eq!(
        submit_once(&rx),
        Action::DeclareAttackers { attackers: vec![] }
    );
    p.candidates.clear();
    let (mut h, rx) = open(
        combat(actor, Step::DeclareAttackers, TurnPrompt::Attackers(p)),
        actor,
    );
    h.get_by_label("No creatures can attack.");
    done(&mut h);
    assert_eq!(
        submit_once(&rx),
        Action::DeclareAttackers { attackers: vec![] }
    );
}

#[test]
fn menace_needs_two_blockers_and_preserves_a_stable_assignment_order() {
    for actor in [Player::One, Player::Two] {
        let pairs = [5, 6]
            .map(|blocker| Block {
                blocker: ObjectId(blocker),
                attacker: ObjectId(4),
            })
            .to_vec();
        let start = combat(
            actor,
            Step::DeclareBlockers,
            TurnPrompt::Blockers(BlockPrompt {
                actor,
                legal_pairs: pairs.clone(),
                menace_attackers: vec![ObjectId(4)],
            }),
        );
        let (mut h, rx) = open(start.clone(), actor);
        for (i, label) in ["Briar Guard\n2 / 2", "River Scout\n2 / 2"]
            .into_iter()
            .enumerate()
        {
            pointer(&mut h, label);
            pointer(&mut h, "› Block Cliff Sentry");
            if i == 0 {
                assert!(
                    h.get_by_label("Confirm blockers")
                        .accesskit_node()
                        .is_disabled()
                );
                done(&mut h);
                assert!(rx.try_recv().is_err());
            }
        }
        h.get_by_label("1 · Block · River Scout (#5) › Cliff Sentry (#4)");
        h.get_by_label("2 · Block · Briar Guard (#6) › Cliff Sentry (#4)");
        capture(&mut h, "menace");
        pointer(&mut h, "Confirm blockers");
        let board = submit_once(&rx);
        assert_eq!(board, Action::DeclareBlockers { blocks: pairs });
        let (mut h, rx) = open(start, actor);
        for label in ["River Scout blocks", "Briar Guard blocks"] {
            h.get_by_role_and_label(Role::ComboBox, label).focus();
            h.run_steps(3);
            h.key_press(Key::Enter);
            h.run_steps(3);
            enter(&mut h, "Cliff Sentry");
        }
        assert!(!egui::Popup::is_any_open(&h.ctx));
        done(&mut h);
        assert_eq!(submit_once(&rx), board);
    }
}

fn split(h: &mut Screen, a: u32, b: u32) {
    for (i, n) in [a, b].into_iter().enumerate() {
        h.query_all_by_role(Role::SpinButton)
            .nth(i)
            .unwrap()
            .set_value_accesskit(f64::from(n));
        h.run_steps(3);
    }
}

#[test]
fn split_damage_rejection_keeps_the_draft_until_a_new_combat_step() {
    let actor = Player::Two;
    let defender = Target::Player(Player::One);
    let source = ObjectId(5);
    let mut start = combat(
        actor,
        Step::FirstStrikeDamage,
        TurnPrompt::CombatDamage(DamagePrompt {
            actor,
            sources: vec![DamageSource {
                source,
                power: 4,
                recipients: vec![Target::Object(ObjectId(4)), defender],
                trample_to: Some(defender),
                trample_thresholds: vec![(ObjectId(4), 3)],
            }],
        }),
    );
    start
        .frame
        .as_mut()
        .unwrap()
        .game
        .as_mut()
        .unwrap()
        .creatures[1]
        .power = 4;
    let (mut h, rx) = open(start.clone(), actor);
    h.get_by_label("Lethal for trample · 3");
    split(&mut h, 1, 1);
    h.get_by_label("2 damage remaining");
    done(&mut h);
    assert!(rx.try_recv().is_err());
    pointer(&mut h, "Cliff Sentry\n3 / 3");
    pointer(&mut h, "› +1 from River Scout to Cliff Sentry");
    h.get_by_label("1 damage remaining");
    for (serial, expected) in [(1, true), (2, false)] {
        click(&mut h, "Private inspection");
        assert!(matches!(rx.try_recv(),Ok(Command::Inspect(value)) if value==expected));
        let mut inspected = start.clone();
        if !expected {
            inspected.inspection = None;
        }
        deliver(&mut h, inspected, serial + 1, serial);
        h.get_by_label("1 damage remaining");
    }
    split(&mut h, 2, 2);
    done(&mut h);
    let action = |a, b| Action::AssignCombatDamage {
        assignments: vec![DamageAssignment {
            source,
            damage: vec![
                DamagePortion {
                    recipient: Target::Object(ObjectId(4)),
                    amount: a,
                },
                DamagePortion {
                    recipient: defender,
                    amount: b,
                },
            ],
        }],
    };
    assert_eq!(submit_once(&rx), action(2, 2));
    let mut rejected = start.clone();
    rejected.error = Some("Assign lethal damage to the blocker first.".into());
    deliver(&mut h, rejected, 4, 3);
    h.get_by_label("Assign lethal damage to the blocker first.");
    h.get_by_label("2 · 2 damage · River Scout (#5) › Player 1");
    capture(&mut h, "trample-rejection");
    split(&mut h, 3, 1);
    click(&mut h, "Confirm damage");
    assert_eq!(submit_once(&rx), action(3, 1));
    let mut next = start;
    let frame = next.frame.as_mut().unwrap();
    frame.revision += 1;
    frame.game.as_mut().unwrap().turn.as_mut().unwrap().step = Step::CombatDamage;
    deliver(&mut h, next, 5, 4);
    h.get_by_label("Assign combat damage");
    h.get_by_label("4 damage remaining");
    assert!(
        h.query_by_label("2 · 2 damage · River Scout (#5) › Player 1")
            .is_none()
    );
    assert!(rx.try_recv().is_err());
}

#[test]
fn compact_focus_reveals_a_card_below_another_battlefield_row() {
    let actor = Player::One;
    let (mut h, rx) = open(
        combat(
            actor,
            Step::DeclareAttackers,
            TurnPrompt::Attackers(attack(actor)),
        ),
        actor,
    );
    h.set_size(egui::vec2(800., 600.));
    h.ctx.global_style_mut(|s| {
        for font in s.text_styles.values_mut() {
            font.size *= 1.5;
        }
    });
    h.run_steps(4);
    let label = "Cliff Sentry\n3 / 3";
    h.get_by_label(label).focus();
    h.run_steps(4);
    pointer(&mut h, label);
    h.get_by_label("Object #4");
    assert!(rx.try_recv().is_err());
}
