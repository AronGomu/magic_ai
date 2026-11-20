use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
const BAUBLE: &str = "Mishra's Bauble";
fn object(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(objects: Vec<SetupObject>) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn activate(g: &mut Game<'_>, actor: mtg_core::Player, source: Id, target: mtg_core::Player) {
    g.act(actor, &Action::ActivateArtifact { source, target })
        .unwrap();
}
fn acknowledge(g: &mut Game<'_>, actor: mtg_core::Player) {
    g.act(
        actor,
        &Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook,
        },
    )
    .unwrap();
}
fn next_upkeep(g: &mut Game<'_>) {
    let number = g.observe(A).turn.unwrap().number;
    for _ in 0..60 {
        let turn = g.observe(A).turn.unwrap();
        if turn.number > number && turn.step == Step::Upkeep {
            return;
        }
        let actor = g.decision_actor().unwrap();
        let action = match g.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(p)) => {
                assert!(p.required.is_empty());
                Action::DeclareAttackers { attackers: vec![] }
            }
            None => Action::Pass,
            _ => panic!("unexpected turn choice"),
        };
        g.act(actor, &action).unwrap();
    }
    panic!("did not reach upkeep");
}
#[test]
fn casting_is_sorcery_timed_triggers_channeler_and_can_activate_immediately() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(BAUBLE, A, Zone::Hand),
            object("Dragon's Rage Channeler", A, Zone::Battlefield),
            object("Island", A, Zone::Library),
            object("Island", A, Zone::Graveyard),
            object("Ponder", A, Zone::Graveyard),
            object("Lightning Bolt", A, Zone::Graveyard),
        ]),
    )
    .unwrap();
    assert_eq!(g.priority_prompt(A).unwrap().untargeted_spells, vec![Id(1)]);
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![],
                top: vec![Id(3)],
            },
        },
    )
    .unwrap();
    pair(&mut g);
    let entered = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == BAUBLE && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    assert_ne!(entered, Id(1));
    assert_eq!(
        g.priority_prompt(A).unwrap().artifact_ability_sources,
        vec![entered]
    );
    activate(&mut g, A, entered, B);
    assert_eq!(g.observe(A).stack.len(), 1); // activation is not a noncreature spell cast
    assert_eq!(g.observe(A).creatures[0].power, 3); // artifact type enters the graveyard as a cost
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == BAUBLE && o.zone == Zone::Graveyard && o.id != entered)
    );
}
#[test]
fn private_look_preserves_library_and_draws_for_controller_on_opponents_upkeep() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(BAUBLE, A, Zone::Battlefield),
            object("Lightning Bolt", B, Zone::Library),
            object("Ponder", A, Zone::Library),
            object("Island", B, Zone::Library),
        ]),
    )
    .unwrap();
    activate(&mut g, A, Id(1), B);
    assert!(g.observe(A).delayed_triggers.is_empty());
    pair(&mut g);
    let ResolutionPrompt::LookAtLibrary {
        actor,
        player,
        cards,
    } = g.resolution_prompt(A).unwrap().unwrap()
    else {
        panic!()
    };
    assert_eq!((actor, player), (A, B));
    assert_eq!(cards[0].card, "Lightning Bolt");
    assert_eq!(cards[0].id, Id(2));
    assert_eq!(g.resolution_prompt(B), Err(Error::Priority));
    assert!(g.priority_prompt(A).is_err());
    assert!(
        !g.observe(B)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2))
    );
    assert!(
        !serde_json::to_string(&g.observe(B))
            .unwrap()
            .contains("Lightning Bolt")
    );
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::Order { cards: vec![Id(2)] }
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    acknowledge(&mut g, A);
    assert_eq!(g.observe(A).state.library_sizes, [1, 2]);
    assert_eq!(g.observe(A).delayed_triggers.len(), 1);
    assert!(g.observe(A).state.own_hand.is_empty());
    next_upkeep(&mut g);
    let view = g.observe(A);
    assert_eq!(view.turn.unwrap().active, B);
    assert_eq!(view.stack.len(), 1);
    assert!(view.delayed_triggers.is_empty());
    assert_eq!(view.stack[0].controller, A);
    assert!(view.state.own_hand.is_empty());
    pair(&mut g);
    assert_eq!(g.observe(A).state.own_hand[0].card, "Ponder");
    assert_eq!(g.observe(A).state.library_sizes, [0, 2]);
    assert_eq!(g.observe(A).turn.unwrap().step, Step::Upkeep);
    pair(&mut g);
    assert_eq!(g.observe(B).state.own_hand[0].card, "Lightning Bolt");
}
#[test]
fn empty_target_library_still_schedules_draw_and_empty_draw_loses_only_at_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g =
        Game::with_turns(&defs, &setup(vec![object(BAUBLE, A, Zone::Battlefield)])).unwrap();
    activate(&mut g, A, Id(1), B);
    pair(&mut g);
    assert!(g.resolution_prompt(A).unwrap().is_none());
    assert_eq!(g.observe(A).progress, Progress::Active);
    assert_eq!(g.observe(A).delayed_triggers.len(), 1);
    next_upkeep(&mut g);
    assert_eq!(g.observe(A).progress, Progress::Active);
    pair(&mut g);
    assert_eq!(g.observe(A).progress, Progress::Winner(B));
}
#[test]
fn two_bauble_triggers_resolve_separately_before_empty_draw_loss() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(BAUBLE, A, Zone::Battlefield),
            object(BAUBLE, A, Zone::Battlefield),
            object("Island", A, Zone::Library),
        ]),
    )
    .unwrap();
    for source in [Id(1), Id(2)] {
        activate(&mut g, A, source, B);
        pair(&mut g);
    }
    assert_eq!(g.observe(A).delayed_triggers.len(), 2);
    next_upkeep(&mut g);
    let prompt = g.trigger_prompt(A).unwrap().unwrap();
    assert_eq!(prompt.abilities.len(), 2);
    g.act(
        A,
        &Action::OrderTriggers {
            abilities: prompt
                .abilities
                .iter()
                .map(|ability| ability.object)
                .collect(),
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(&mut g);
    let after_first = g.observe(A);
    assert_eq!(after_first.progress, Progress::Active);
    assert_eq!(after_first.turn.unwrap().step, Step::Upkeep);
    assert_eq!(after_first.stack.len(), 1);
    assert_eq!(after_first.state.own_hand[0].card, "Island");
    assert_eq!(after_first.state.library_sizes[A.index()], 0);
    pair(&mut g);
    assert_eq!(g.observe(A).progress, Progress::Winner(B));
}

#[test]
fn stifle_can_counter_activation_or_delayed_draw_without_refunding_costs() {
    let defs = mtg_cards::turn_scenario_definitions();
    for delayed in [false, true] {
        let mut g = Game::with_turns(
            &defs,
            &setup(vec![
                object(BAUBLE, A, Zone::Battlefield),
                object("Ponder", A, Zone::Library),
                object("Island", B, Zone::Battlefield),
                object("Stifle", B, Zone::Hand),
                object("Forest", B, Zone::Library),
            ]),
        )
        .unwrap();
        activate(&mut g, A, Id(1), A);
        if delayed {
            pair(&mut g);
            acknowledge(&mut g, A);
            next_upkeep(&mut g);
        } else {
            g.act(A, &Action::Pass).unwrap();
        }
        let target = g.observe(A).stack.last().unwrap().object;
        g.act(
            B,
            &Action::TapLand {
                source: Id(3),
                mana: Mana::Blue,
            },
        )
        .unwrap();
        g.act(
            B,
            &Action::Cast {
                spell: Id(4),
                target: Target::Object(target),
                payment: [0, 1, 0, 0, 0, 0],
            },
        )
        .unwrap();
        pair(&mut g);
        assert!(g.observe(A).stack.is_empty());
        assert!(g.observe(A).delayed_triggers.is_empty());
        assert!(g.observe(A).state.own_hand.is_empty());
        assert_eq!(g.observe(A).state.library_sizes, [1, 1]);
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == BAUBLE && o.zone == Zone::Graveyard)
        );
        if !delayed {
            next_upkeep(&mut g);
            assert!(g.observe(A).stack.is_empty());
        }
    }
}
#[test]
fn activation_during_upkeep_waits_until_following_turn_and_is_one_shot() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![object(BAUBLE, A, Zone::Battlefield)];
    for _ in 0..4 {
        objects.push(object("Island", A, Zone::Library));
        objects.push(object("Forest", B, Zone::Library));
    }
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    next_upkeep(&mut g);
    g.act(B, &Action::Pass).unwrap();
    activate(&mut g, A, Id(1), A);
    pair(&mut g);
    acknowledge(&mut g, A);
    assert_eq!(g.observe(A).delayed_triggers[0].created_turn, 2);
    assert!(g.observe(A).stack.is_empty());
    next_upkeep(&mut g);
    assert_eq!(g.observe(A).turn.unwrap().number, 3);
    assert_eq!(g.observe(A).stack.len(), 1);
    pair(&mut g);
    assert_eq!(g.observe(A).state.own_hand.len(), 1);
    next_upkeep(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.observe(A).delayed_triggers.is_empty());
}
#[test]
fn multiple_delayed_triggers_use_apnap_and_explicit_controller_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object(BAUBLE, A, Zone::Battlefield),
        object(BAUBLE, A, Zone::Battlefield),
        object(BAUBLE, B, Zone::Battlefield),
    ];
    for _ in 0..3 {
        objects.push(object("Island", A, Zone::Library));
        objects.push(object("Forest", B, Zone::Library));
    }
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    for (actor, id) in [(A, Id(1)), (A, Id(2)), (B, Id(3))] {
        if actor == B {
            g.act(A, &Action::Pass).unwrap();
        }
        activate(&mut g, actor, id, actor);
        pair(&mut g);
        acknowledge(&mut g, actor);
    }
    assert_eq!(g.observe(A).delayed_triggers.len(), 3);
    next_upkeep(&mut g);
    assert_eq!(g.observe(A).stack.len(), 1);
    assert_eq!(g.observe(A).stack[0].controller, B);
    let p = g.trigger_prompt(A).unwrap().unwrap();
    assert_eq!(p.abilities.len(), 2);
    let order = p
        .abilities
        .iter()
        .rev()
        .map(|a| a.object)
        .collect::<Vec<_>>();
    g.act(
        A,
        &Action::OrderTriggers {
            abilities: order.clone(),
        },
    )
    .unwrap();
    assert_eq!(
        g.observe(A)
            .stack
            .iter()
            .skip(1)
            .map(|a| a.object)
            .collect::<Vec<_>>(),
        order
    );
    for _ in 0..3 {
        pair(&mut g);
    }
    assert_eq!(g.observe(A).state.own_hand.len(), 2);
    assert_eq!(g.observe(B).state.own_hand.len(), 1);
}
#[test]
fn activation_and_cast_validation_are_transactional() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(BAUBLE, A, Zone::Battlefield),
            object(BAUBLE, B, Zone::Hand),
            object("Island", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    for (actor, source) in [(B, Id(1)), (A, Id(2)), (A, Id(3)), (A, Id(99))] {
        let before = g.snapshot().clone();
        assert!(
            g.act(actor, &Action::ActivateArtifact { source, target: B })
                .is_err()
        );
        assert_eq!(g.snapshot(), &before);
    }
    g.act(A, &Action::Pass).unwrap();
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            B,
            &Action::CastSpell {
                spell: Id(2),
                payment: [0; 6]
            }
        ),
        Err(Error::Timing)
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn artifact_spell_can_be_countered_but_stifle_requires_its_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(BAUBLE, A, Zone::Hand),
            object("Island", B, Zone::Battlefield),
            object("Island", B, Zone::Battlefield),
            object("Counterspell", B, Zone::Hand),
            object("Stifle", B, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    let spell = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    for source in [Id(2), Id(3)] {
        g.act(
            B,
            &Action::TapLand {
                source,
                mana: Mana::Blue,
            },
        )
        .unwrap();
    }
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            B,
            &Action::Cast {
                spell: Id(5),
                target: Target::Object(spell),
                payment: [0, 1, 0, 0, 0, 0]
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot(), &before);
    g.act(
        B,
        &Action::Cast {
            spell: Id(4),
            target: Target::Object(spell),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.observe(A).delayed_triggers.is_empty());
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == BAUBLE && o.zone == Zone::Graveyard)
    );
    assert!(
        g.priority_prompt(A)
            .unwrap()
            .artifact_ability_sources
            .is_empty()
    );
}
