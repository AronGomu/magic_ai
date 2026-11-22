#[path = "../../mtg-replay/tests/common/m04.rs"]
mod fixture;

use fixture::{COLORLESS, LIFE, Toll};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy, match_play};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use mtg_runner::{
    choose_decision,
    matches::{Config, Match},
    session::{Control, Frame, Prompt, Query, Response, Session},
};

const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn config(toll: Toll) -> Config {
    let mut deck = serde_json::json!({
        "main": { (fixture::LAND): 48, (fixture::WARD): 4, (fixture::PROTECTED): 4, (fixture::SPELL): 4 },
        "sideboard": {}
    });
    if toll == Toll::Colorless {
        deck["main"][fixture::LAND] = 44.into();
        deck["main"][fixture::FORK] = 4.into();
    }
    serde_json::from_value(serde_json::json!({
        "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": 1},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 100000
    }))
    .unwrap()
}

fn cast(ordinary: &PriorityPrompt, view: &View, caster: Player, toll: Toll) -> Option<Action> {
    let target = view
        .state
        .public_objects
        .iter()
        .find(|o| {
            o.zone == Zone::Battlefield
                && o.controller == caster.opponent()
                && o.card == fixture::WARD
        })?
        .id;
    if let Some(spell) = ordinary.spells.first() {
        return Some(Action::Cast {
            spell: *spell,
            target: Target::Object(target),
            payment: BLUE,
        });
    }
    let have_spell = view.state.own_hand.iter().any(|o| o.card == fixture::SPELL);
    let sources = |card| {
        view.state
            .public_objects
            .iter()
            .filter(move |o| o.card == card && ordinary.mana_sources.contains(&o.id))
    };
    if !have_spell
        || sources(fixture::LAND).count() < 2
        || (toll == Toll::Colorless && sources(fixture::FORK).next().is_none())
    {
        return None;
    }
    Some(Action::TapLand {
        source: sources(fixture::LAND).next()?.id,
        mana: Mana::Blue,
    })
}

fn submit(
    session: &mut Session<'_>,
    engine: &mut Game<'_>,
    frame: &Frame,
    actor: Player,
    action: Action,
) -> Decision {
    session
        .submit(frame.revision, actor, Response::Game(action.clone()))
        .unwrap();
    engine.act(actor, &action).unwrap();
    for seat in [actor, actor.opponent()] {
        let after = session.observe(seat).unwrap();
        assert_eq!(after.revision, frame.revision + 1);
        assert_eq!(after.game, Some(engine.observe(seat)));
    }
    Decision { actor, action }
}

fn pay_mana(payment: Option<[u16; 6]>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayMana { payment },
    }
}

fn check_rejected(
    session: &mut Session<'_>,
    frame: &Frame,
    actor: Player,
    valid: &Action,
    invalid: &[Action],
) {
    let before = session.inspect().unwrap();
    assert!(before[actor.opponent().index()].prompt.is_none());
    for (revision, who, action) in [
        (frame.revision - 1, actor, valid),
        (frame.revision, actor.opponent(), valid),
    ]
    .into_iter()
    .chain(invalid.iter().map(|action| (frame.revision, actor, action)))
    {
        assert!(
            session
                .submit(revision, who, Response::Game(action.clone()))
                .is_err()
        );
        assert_eq!(session.inspect().unwrap(), before);
    }
    session.advance().unwrap();
    assert_eq!(session.inspect().unwrap(), before);
}

fn check_ward_resolution(view: &View, caster: Player, target: ObjectId) {
    let (ward, stack) = view.stack.split_last().unwrap();
    let spell = stack.last().unwrap();
    assert_eq!((spell.object, spell.controller), (target, caster));
    assert!(matches!(
        &ward.kind,
        SpellKind::TriggeredAbility { instructions, .. }
            if match instructions.as_slice() {
                [Instruction::Ward { target: ward_target, .. }]
                | [Instruction::WardWithCost { target: ward_target, .. }] => *ward_target == target,
                _ => false,
            }
    ));
    let resolving = view.resolving.as_ref().unwrap();
    assert_eq!(resolving.object, ward.object);
    assert_eq!(resolving.controller, caster.opponent());
    assert_eq!(resolving.decision_actor, caster);
}

fn check_paid(before: &View, after: &View, mana: [[u16; 6]; 2], life: [i32; 2]) {
    assert_eq!(after.stack, before.stack[..before.stack.len() - 1]);
    assert!(after.resolving.is_none());
    assert_eq!(after.mana, mana);
    assert_eq!(after.state.life, life);
}

fn check_replay(
    defs: &Definitions,
    opening: OpeningSetup,
    decisions: Vec<Decision>,
    paid_prompt: ResolutionPrompt,
    session: &Session<'_>,
) {
    // Replay through the payment checkpoint. The surrounding match is still active.
    let observations = session.inspect().unwrap().map(|frame| frame.game.unwrap());
    let end = &observations[0];
    let case = Case {
        schema: 5,
        flow: Flow::Opening,
        name: "m04-session-ward-payment".into(),
        source: Source {
            engine: "project-original".into(),
            revision: "development".into(),
            file: file!().into(),
            method: "accepted Session game decisions through Ward payment".into(),
            license: "project-authored".into(),
        },
        setup: None,
        opening: Some(opening),
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life: end.state.life,
            stack_size: end.stack.len(),
            progress: Progress::Active,
            step: None,
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
        decisions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    let recording = serde_json::from_slice(&serde_json::to_vec(&recording).unwrap()).unwrap();
    rules::verify(&recording, defs).unwrap();
    let paid_at = case.decisions.len();
    assert_eq!(
        recording.checkpoints[paid_at - 1].resolution_prompt,
        Some(paid_prompt)
    );
    assert!(recording.checkpoints[paid_at].resolution_prompt.is_none());
    assert_eq!(recording.checkpoints[paid_at].observations, observations);
}

#[test]
fn ward_payment_uses_the_same_session_and_policy_contract_for_both_seats() {
    for toll in [Toll::Generic, Toll::Colorless, Toll::Life] {
        verify_toll_sessions(toll);
    }
}

fn verify_toll_sessions(toll: Toll) {
    let defs = fixture::definitions(toll);
    for caster in [Player::One, Player::Two] {
        let config = config(toll);
        let mut host = Match::development(config.setup.clone(), &defs).unwrap();
        let start = match_play::Action::ChooseStarter {
            starter: caster.opponent(),
        };
        host.act(Player::One, &start).unwrap();
        let request = host.game_request().unwrap().unwrap();
        let mut engine = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
        let mut session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
        let mut policy = GeneralistPolicy::new(&defs);
        session
            .submit(0, Player::One, Response::Match(start))
            .unwrap();
        session.advance().unwrap();

        let mut decisions = Vec::new();
        let mut paid_prompt = None;
        for _ in 0..800 {
            let actor = engine.decision_actor().unwrap_or_else(|| {
                let view = engine.observe(caster);
                panic!(
                    "{toll:?} ward for {caster:?} never presented. Game ended {:?}, life {:?}",
                    view.progress, view.state.life
                )
            });
            let frame = session.observe(actor).unwrap();
            let view = frame.game.as_ref().unwrap();
            let action = match frame.prompt.as_ref().unwrap() {
                Prompt::Resolution(
                    prompt @ ResolutionPrompt::PayMana {
                        actor: payer,
                        target,
                        cost,
                        available,
                        mana_sources,
                        may_copy_spell: false,
                        may_pay_for_effect: false,
                    },
                ) => {
                    assert_eq!(actor, caster);
                    assert_eq!(*payer, caster);
                    assert_eq!(
                        *cost,
                        ManaCost {
                            generic: u16::from(toll == Toll::Generic),
                            required: if toll == Toll::Colorless {
                                COLORLESS
                            } else {
                                [0; 6]
                            },
                            ..Default::default()
                        }
                    );
                    assert_eq!(
                        engine.resolution_prompt(actor).unwrap().as_ref(),
                        Some(prompt)
                    );
                    check_ward_resolution(view, caster, *target);

                    if toll == Toll::Colorless && available[Mana::Blue.index()] == 0 {
                        // Give the policy enough total mana but none of the required kind.
                        decisions.push(submit(
                            &mut session,
                            &mut engine,
                            &frame,
                            actor,
                            Action::Resolve {
                                choice: ResolutionChoice::TapMana {
                                    source: mana_sources
                                        .iter()
                                        .find(|source| source.choices == [Mana::Blue])
                                        .unwrap()
                                        .source,
                                    mana: Mana::Blue,
                                },
                            },
                        ));
                        continue;
                    }

                    let (pool, payment, mana, land) = if toll == Toll::Colorless {
                        (BLUE, COLORLESS, Mana::Colorless, fixture::FORK)
                    } else {
                        assert_eq!(toll, Toll::Generic);
                        ([0; 6], BLUE, Mana::Blue, fixture::LAND)
                    };
                    assert_eq!(*available, pool);
                    let decision = choose_decision(
                        &engine,
                        &mut policy,
                        &mut WorkBudget { remaining: 100000 },
                    )
                    .unwrap();
                    assert_eq!(decision.actor, caster);
                    let Action::PayWithManaAbilities { action, abilities } = &decision.action
                    else {
                        panic!(
                            "expected staged {toll:?} Ward payment from {caster:?}, got {decision:?}"
                        );
                    };
                    assert_eq!(**action, pay_mana(Some(payment)));
                    let [ability] = abilities.as_slice() else {
                        panic!("expected exactly one Ward mana activation, got {abilities:?}");
                    };
                    let source = ability.source;
                    assert_eq!(ability.mana, mana);
                    assert!(mana_sources.iter().any(|s| s.source == source
                        && s.actor == caster
                        && s.choices.contains(&mana)
                        && s.amount == 1
                        && s.cost == ManaActivationCost::Tap
                        && s.damage_controller == 0));
                    let mut expected_land = view
                        .state
                        .public_objects
                        .iter()
                        .find(|o| o.id == source)
                        .unwrap()
                        .clone();
                    assert_eq!(expected_land.card, land);
                    assert_eq!(expected_land.zone, Zone::Battlefield);
                    assert_eq!(expected_land.controller, caster);
                    assert!(!expected_land.tapped);
                    expected_land.tapped = true;

                    check_rejected(
                        &mut session,
                        &frame,
                        caster,
                        &decision.action,
                        &[
                            pay_mana(Some(if toll == Toll::Colorless {
                                BLUE
                            } else {
                                [u16::MAX; 6]
                            })),
                            Action::PayWithManaAbilities {
                                action: Box::new(pay_mana(Some([0; 6]))),
                                abilities: abilities.clone(),
                            },
                        ],
                    );
                    decisions.push(submit(
                        &mut session,
                        &mut engine,
                        &frame,
                        decision.actor,
                        decision.action,
                    ));
                    let after = engine.observe(caster);
                    assert!(after.state.public_objects.contains(&expected_land));
                    let mut expected_mana = view.mana;
                    expected_mana[caster.index()] = pool;
                    check_paid(view, &after, expected_mana, view.state.life);
                    paid_prompt = Some(prompt.clone());
                    break;
                }
                Prompt::Resolution(
                    prompt @ ResolutionPrompt::PayLife {
                        actor: payer,
                        target,
                        amount,
                        can_pay,
                    },
                ) => {
                    assert_eq!(toll, Toll::Life);
                    assert_eq!(actor, caster);
                    assert_eq!(*payer, caster);
                    assert_eq!(*amount, LIFE);
                    assert!(*can_pay);
                    assert_eq!(
                        engine.resolution_prompt(actor).unwrap().as_ref(),
                        Some(prompt)
                    );
                    check_ward_resolution(view, caster, *target);
                    let decision = choose_decision(
                        &engine,
                        &mut policy,
                        &mut WorkBudget { remaining: 100000 },
                    )
                    .unwrap();
                    assert_eq!(decision.actor, caster);
                    assert_eq!(
                        decision.action,
                        Action::Resolve {
                            choice: ResolutionChoice::PayLife { pay: true }
                        }
                    );
                    check_rejected(
                        &mut session,
                        &frame,
                        actor,
                        &decision.action,
                        &[pay_mana(None)],
                    );
                    let mut expected_life = view.state.life;
                    expected_life[caster.index()] -= i32::from(LIFE);
                    decisions.push(submit(
                        &mut session,
                        &mut engine,
                        &frame,
                        decision.actor,
                        decision.action,
                    ));
                    let after = engine.observe(actor);
                    check_paid(view, &after, view.mana, expected_life);
                    paid_prompt = Some(prompt.clone());
                    break;
                }
                Prompt::Priority(prompt) => {
                    if let Some(land) = prompt.lands.first() {
                        Action::PlayLand { land: *land }
                    } else if let Some(spell) = prompt.creature_spells.first() {
                        Action::CastCreature {
                            spell: *spell,
                            payment: [0; 6],
                        }
                    } else if actor == caster && view.stack.is_empty() {
                        cast(prompt, view, caster, toll).unwrap_or(Action::Pass)
                    } else {
                        Action::Pass
                    }
                }
                Prompt::Turn(TurnPrompt::Attackers(_)) => {
                    Action::DeclareAttacks { attacks: vec![] }
                }
                _ => {
                    choose_decision(&engine, &mut policy, &mut WorkBudget { remaining: 100000 })
                        .unwrap()
                        .action
                }
            };
            if let Action::Cast { spell, target, .. } = action {
                let prompt = session
                    .query(frame.revision, actor, Query::TargetedCast(spell))
                    .unwrap();
                let Prompt::TargetedCast(prompt) = prompt else {
                    panic!("wrong cast prompt")
                };
                assert!(prompt.targets.contains(&target));
                for permanent in view
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == Zone::Battlefield && o.card == fixture::PROTECTED)
                {
                    assert!(!prompt.targets.contains(&Target::Object(permanent.id)));
                }
            }
            decisions.push(submit(&mut session, &mut engine, &frame, actor, action));
        }
        let paid_prompt =
            paid_prompt.unwrap_or_else(|| panic!("did not pay {toll:?} ward for {caster:?}"));
        let mut opening = request.opening;
        opening.random_outcomes = engine.recorded_random_outcomes().to_vec();
        check_replay(&defs, opening, decisions, paid_prompt, &session);
    }
}
