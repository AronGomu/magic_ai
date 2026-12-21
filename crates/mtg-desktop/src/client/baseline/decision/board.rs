use super::*;

pub(super) fn pointer(h: &mut Screen, label: &str) {
    h.get_by_role_and_label(Role::Button, label).click();
    h.run_steps(4);
}

fn query(rx: &mpsc::Receiver<Command>) -> Query {
    let Command::Query {
        revision: frames::REVISION,
        query,
    } = rx.try_recv().unwrap()
    else {
        panic!("expected preview")
    };
    assert!(rx.try_recv().is_err());
    query
}

#[test]
fn card_menus_and_form_submit_the_same_ordered_targets() {
    for actor in [Player::One, Player::Two] {
        let mut priority = frames::update(Case::Priority, actor);
        let Some(Prompt::Priority(p)) = &mut priority.frame.as_mut().unwrap().prompt else {
            unreachable!()
        };
        p.tap_ability_sources = vec![ObjectId(5)];
        p.mana_sources.push(ObjectId(5));
        let (mut h, rx) = open(priority, actor);
        pointer(&mut h, "River Scout\n2 / 2");
        h.get_by_label("› Activate: River Scout · tap");
        if actor == Player::One {
            capture(&mut h, "card-menu");
        }
        pointer(&mut h, "› Mana: River Scout");
        assert_eq!(query(&rx), Query::Mana(ObjectId(5)));

        let targets = frames::update(Case::Targets, actor);
        let (mut h, rx) = open(targets.clone(), actor);
        for card in ["River Scout\n2 / 2", "Cliff Sentry\n3 / 3"] {
            pointer(&mut h, card);
            pointer(&mut h, "› Choose target");
        }
        h.get_by_label("1 · Target · Twin Currents (#1) › River Scout (#5)");
        h.get_by_label("2 · Target · Twin Currents (#1) › Cliff Sentry (#4)");
        if actor == Player::One {
            capture(&mut h, "overlay");
        }
        assert!(rx.try_recv().is_err());
        click(&mut h, "Continue to payment");
        let board = query(&rx);
        let (mut form, other) = open(targets, actor);
        for label in ["River Scout (#5)", "Cliff Sentry (#4)"] {
            click(&mut form, label);
        }
        form.get_by_label("Continue to payment").focus();
        form.run_steps(3);
        form.key_press(Key::Enter);
        form.run_steps(2);
        assert_eq!(query(&other), board);
    }
}

#[test]
fn accepted_funding_survives_rejection_and_submits_once() {
    let actor = Player::Two;
    let mut funding = frames::update(Case::Funding, actor);
    let view = funding.frame.as_mut().unwrap().game.as_mut().unwrap();
    view.state.own_hand[2].card = "Estuary".into();
    view.noncreature_spell_mana[actor.index()][0] = 2;
    let (mut h, rx) = open(funding.clone(), actor);
    h.get_by_label("1 mana outstanding");
    h.get_by_label("Only mana eligible for this action appears in the allocation below.");
    assert!(
        h.get_by_label("Confirm payment")
            .accesskit_node()
            .is_disabled()
    );
    pointer(&mut h, "Island");
    pointer(&mut h, "› Stage Island (#6): Add Blue");
    let board = query(&rx);
    let (mut form, other) = open(funding.clone(), actor);
    click(&mut form, "Island (#6): Add Blue");
    assert_eq!(board, query(&other));
    let Query::ManaPayment { action, abilities } = board else {
        unreachable!()
    };
    assert_eq!(
        abilities,
        [ManaUse {
            source: ObjectId(6),
            mana: Mana::Blue
        }]
    );
    funding.payment_draft.as_mut().unwrap().abilities = abilities.clone();
    let Some(Prompt::ManaPayment(p)) = &mut funding.query else {
        unreachable!()
    };
    p.mana_sources.clear();
    p.available[1] = 1;
    deliver(&mut h, funding.clone(), 2, 1);
    click(&mut h, "Undo last mana ability");
    assert!(matches!(query(&rx), Query::ManaPayment{abilities,..} if abilities.is_empty()));
    funding.error = Some("The edited preview was rejected.".into());
    deliver(&mut h, funding, 3, 2);
    h.get_by_label("Island (#6): Blue staged");
    h.get_by_label("Required 1 · Allocated 1");
    capture(&mut h, "funding-rejection");
    click(&mut h, "Confirm payment");
    click(&mut h, "Confirm payment");
    let Command::Submit {
        revision: frames::REVISION,
        response: Response::Game(actual),
    } = rx.try_recv().unwrap()
    else {
        panic!("expected payment")
    };
    assert_eq!(
        actual,
        Action::PayWithManaAbilities {
            action: Box::new(action.with_mana_allocation([0, 1, 0, 0, 0, 0]).unwrap()),
            abilities,
        }
    );
    assert!(rx.try_recv().is_err());
}

#[test]
fn stack_targets_use_the_stack_identity_without_naming_private_sources() {
    let actor = Player::One;
    let mut update = frames::update(Case::Targets, actor);
    let Some(Prompt::ModeCast { mut cast, .. }) = update.query.take() else {
        unreachable!()
    };
    let top = Target::Object(ObjectId(20));
    cast.targets = vec![top];
    cast.target_count = TargetCount::default();
    update.query = Some(Prompt::TargetedCast(cast));
    let view = update.frame.as_mut().unwrap().game.as_mut().unwrap();
    let ability = |id, source, name: &str| Spell {
        object: ObjectId(id),
        controller: actor,
        cost_choice: None,
        kind: SpellKind::TargetedAbility {
            source: ObjectId(source),
            source_card: name.into(),
            target: Target::Object(ObjectId(4)),
            effect: Effect::DamageCreature { amount: 2 },
        },
    };
    view.stack = vec![
        Spell {
            kind: SpellKind::TriggeredAbility {
                source: ObjectId(5),
                source_card: "River Scout".into(),
                instructions: vec![Instruction::DividedTriggerDamage {
                    assignments: vec![
                        DamageAllocation {
                            target: ObjectId(4),
                            amount: 3,
                        },
                        DamageAllocation {
                            target: ObjectId(5),
                            amount: 1,
                        },
                    ],
                }],
            },
            object: ObjectId(19),
            controller: actor,
            cost_choice: None,
        },
        ability(20, 99, frames::HIDDEN),
    ];
    let (mut h, rx) = open(update, actor);
    click(&mut h, "Stack · 2");
    let a = h.get_by_label("1 from top · Stack item #20").rect();
    let b = h.get_by_label("2 from top · Stack item #19").rect();
    assert!(a.bottom() < b.top());
    h.get_by_label("Ability from an unavailable source");
    h.get_by_label("Source · River Scout (#5)");
    h.get_by_label("Target 2 · River Scout (#5)");
    report::inspect(&mut h, "stack privacy", [1100., 960.], None);
    capture(&mut h, "stack-target");
    pointer(&mut h, "› Choose target");
    h.get_by_label("1 · Target · Twin Currents (#1) › Stack item #20");
    click(&mut h, "Continue to payment");
    assert_eq!(
        query(&rx),
        Query::ManaPayment {
            action: Box::new(Action::Cast {
                spell: ObjectId(1),
                target: top,
                payment: [0; 6]
            }),
            abilities: vec![]
        }
    );
}

#[test]
fn graveyard_offers_follow_priority_and_alternative_costs_require_explicit_selection() {
    let actor = Player::One;
    let mut update = frames::update(Case::Priority, actor);
    let view = update.frame.as_mut().unwrap().game.as_mut().unwrap();
    let mut card = view.state.own_hand.remove(1);
    card.zone = mtg_core::Zone::Graveyard;
    view.mana_flashback.insert(card.id);
    view.state.public_objects.push(card);
    let (mut h, rx) = open(update, actor);
    pointer(&mut h, "Player 1 graveyard (1)");
    pointer(&mut h, "› Flashback: River Ward");
    assert_eq!(query(&rx), Query::TargetedCast(ObjectId(2)));

    for exile in [true, false] {
        let mut update = frames::update(Case::Alternative, actor);
        if !exile {
            let Some(Prompt::TargetedCast(p)) = &mut update.query else {
                unreachable!()
            };
            p.alternative = Some(AlternativePrompt::ReturnLand {
                candidates: vec![ObjectId(6)],
            });
            update
                .frame
                .as_mut()
                .unwrap()
                .game
                .as_mut()
                .unwrap()
                .state
                .own_hand[2]
                .card = "Estuary".into();
        }
        let (mut h, rx) = open(update, actor);
        pointer(&mut h, "Cliff Sentry\n3 / 3");
        pointer(&mut h, "› Choose target");
        click(&mut h, "Use alternative cost");
        let alternative = if exile {
            h.get_by_label("Pay 1 life and exile a card from your hand");
            pointer(&mut h, "Twin Currents");
            pointer(&mut h, "› Exile for this cost");
            AlternativePayment::ExileCard { card: ObjectId(1) }
        } else {
            pointer(&mut h, "Island");
            pointer(&mut h, "› Return for this cost");
            AlternativePayment::ReturnLand { land: ObjectId(6) }
        };
        assert!(rx.try_recv().is_err());
        click(&mut h, "Cast spell");
        let Command::Submit {
            revision: frames::REVISION,
            response: Response::Game(actual),
        } = rx.try_recv().unwrap()
        else {
            panic!("expected cast")
        };
        assert_eq!(
            actual,
            Action::CastAlternative {
                spell: ObjectId(2),
                target: Target::Object(ObjectId(4)),
                alternative
            }
        );
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn pending_trigger_points_from_the_visible_source_before_it_joins_the_stack() {
    let actor = Player::One;
    let mut update = frames::update(Case::Priority, actor);
    update.frame.as_mut().unwrap().prompt = Some(Prompt::TriggerTarget(TriggerTargetPrompt {
        actor,
        ability: Spell {
            object: ObjectId(19),
            controller: actor,
            cost_choice: None,
            kind: SpellKind::PendingTargetedTrigger {
                source: ObjectId(5),
                source_card: "River Scout".into(),
                effect: Effect::DamageCreature { amount: 2 },
            },
        },
        targets: vec![Target::Object(ObjectId(4))],
        minimum: 1,
        divided_damage: None,
    }));
    let (mut h, rx) = open(update, actor);
    click(&mut h, "Cliff Sentry");
    h.get_by_label("1 · Target · River Scout (#5) › Cliff Sentry (#4)");
    capture(&mut h, "trigger");
    assert!(rx.try_recv().is_err());
}
