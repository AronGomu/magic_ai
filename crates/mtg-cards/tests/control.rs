use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn object(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            object("Gilded Drake", A, Zone::Hand),
            object("Island", A, Zone::Battlefield),
            object("Island", A, Zone::Battlefield),
            object("Grizzly Bears", B, Zone::Battlefield),
        ],
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn cast_drake(g: &mut Game<'_>) {
    for source in [Id(2), Id(3)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastCreature {
            spell: Id(1),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
}
fn choose(g: &mut Game<'_>, target: Option<Id>) -> Id {
    let p = g.trigger_target_prompt(A).unwrap().unwrap();
    assert_eq!(p.minimum, 0);
    let SpellKind::PendingTargetedTrigger { source, .. } = p.ability.kind else {
        panic!()
    };
    g.act(
        A,
        &Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: target.map(Target::Object),
        },
    )
    .unwrap();
    source
}
#[test]
fn drake_exchanges_controllers_without_changing_owners_or_reentering() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup()).unwrap();
    cast_drake(&mut g);
    pair(&mut g);
    let p = g.trigger_target_prompt(A).unwrap().unwrap();
    assert_eq!(p.targets, vec![Target::Object(Id(4))]);
    let before = g.snapshot().clone();
    for target in [Some(Target::Player(B)), Some(Target::Object(Id(2)))] {
        assert!(
            g.act(
                A,
                &Action::ChooseTriggerTarget {
                    ability: p.ability.object,
                    target
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
    }
    let source = choose(&mut g, Some(Id(4)));
    pair(&mut g);
    let v = g.observe(A);
    assert!(v.stack.is_empty());
    assert!(g.trigger_target_prompt(A).unwrap().is_none());
    let drake = v
        .state
        .public_objects
        .iter()
        .find(|o| o.id == source)
        .unwrap();
    assert_eq!((drake.owner, drake.controller), (A, B));
    let bears = v
        .state
        .public_objects
        .iter()
        .find(|o| o.id == Id(4))
        .unwrap();
    assert_eq!((bears.owner, bears.controller), (B, A));
    pair(&mut g);
    pair(&mut g);
    let Some(TurnPrompt::Attackers(prompt)) = g.turn_prompt(A).unwrap() else {
        panic!()
    };
    assert!(!prompt.candidates.contains(&Id(4)));
}
#[test]
fn drake_can_choose_no_target_even_when_one_exists_and_sacrifice_ignores_indestructible() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let Definition::Creature { keywords, .. } = defs.get_mut("Gilded Drake").unwrap() else {
        panic!()
    };
    keywords.insert(Keyword::Indestructible);
    for no_creature in [false, true] {
        let mut input = setup();
        if no_creature {
            input.objects[3].card = "Island".into();
        }
        let mut g = Game::with_turns(&defs, &input).unwrap();
        cast_drake(&mut g);
        pair(&mut g);
        assert_eq!(
            g.trigger_target_prompt(A)
                .unwrap()
                .unwrap()
                .targets
                .is_empty(),
            no_creature
        );
        let source = choose(&mut g, None);
        pair(&mut g);
        let v = g.observe(A);
        assert!(!v.state.public_objects.iter().any(|o| o.id == source));
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Gilded Drake" && o.zone == Zone::Graveyard && o.owner == A)
        );
    }
}
#[test]
fn losing_target_still_sacrifices_drake_but_losing_drake_does_not_take_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    for kill_source in [false, true] {
        let mut input = setup();
        input.objects.extend([
            object("Lightning Bolt", A, Zone::Hand),
            object("Mountain", A, Zone::Battlefield),
        ]);
        let mut g = Game::with_turns(&defs, &input).unwrap();
        cast_drake(&mut g);
        pair(&mut g);
        let source = choose(&mut g, Some(Id(4)));
        g.act(A, &Action::TapForMana { source: Id(6) }).unwrap();
        g.act(
            A,
            &Action::Cast {
                spell: Id(5),
                target: Target::Object(if kill_source { source } else { Id(4) }),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        pair(&mut g);
        pair(&mut g);
        let v = g.observe(A);
        assert!(v.stack.is_empty());
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Gilded Drake" && o.zone == Zone::Graveyard)
        );
        assert_eq!(
            v.state
                .public_objects
                .iter()
                .find(|o| o.card == "Grizzly Bears")
                .unwrap()
                .zone,
            if kill_source {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if kill_source {
            assert_eq!(
                v.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == Id(4))
                    .unwrap()
                    .controller,
                B
            );
        }
    }
}
#[test]
fn stifling_the_trigger_leaves_drake_and_target_with_their_original_controllers() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        object("Stifle", B, Zone::Hand),
        object("Island", B, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    cast_drake(&mut g);
    pair(&mut g);
    let source = choose(&mut g, Some(Id(4)));
    let ability = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(6) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(ability),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    let v = g.observe(A);
    assert!(v.stack.is_empty());
    assert_eq!(
        v.state
            .public_objects
            .iter()
            .find(|o| o.id == source)
            .unwrap()
            .controller,
        A
    );
    assert_eq!(
        v.state
            .public_objects
            .iter()
            .find(|o| o.id == Id(4))
            .unwrap()
            .controller,
        B
    );
}
#[test]
fn orb_suppression_depends_on_entry_time_and_applies_to_both_controllers() {
    let defs = mtg_cards::turn_scenario_definitions();
    for owner in [A, B] {
        for remove_before_entry in [false, true] {
            let mut input = setup();
            input.objects.extend([
                object("Torpor Orb", owner, Zone::Battlefield),
                object("Abrade", A, Zone::Hand),
                object("Mountain", A, Zone::Battlefield),
                object("Mountain", A, Zone::Battlefield),
            ]);
            let mut g = Game::with_turns(&defs, &input).unwrap();
            cast_drake(&mut g);
            if !remove_before_entry {
                pair(&mut g);
                assert!(g.trigger_target_prompt(A).unwrap().is_none());
                assert!(g.observe(A).stack.is_empty());
            }
            for source in [Id(7), Id(8)] {
                g.act(A, &Action::TapForMana { source }).unwrap();
            }
            g.act(
                A,
                &Action::CastMode {
                    spell: Id(6),
                    mode: 1,
                    target: Target::Object(Id(5)),
                    payment: [0, 0, 0, 2, 0, 0],
                },
            )
            .unwrap();
            pair(&mut g);
            if remove_before_entry {
                pair(&mut g);
                choose(&mut g, Some(Id(4)));
                pair(&mut g);
            }
            let drake = g
                .observe(A)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.card == "Gilded Drake")
                .unwrap();
            assert_eq!(drake.controller, if remove_before_entry { B } else { A });
            assert_eq!(drake.zone, Zone::Battlefield);
        }
    }
}
#[test]
fn orb_does_not_suppress_noncreature_entry_or_cast_triggers() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            object("Torpor Orb", B, Zone::Battlefield),
            object("Stormchaser's Talent", A, Zone::Hand),
            object("Island", A, Zone::Battlefield),
        ],
    };
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(A, &Action::TapForMana { source: Id(3) }).unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(2),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).stack.len(), 1);
    pair(&mut g);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Otter Token")
    );
    let input = Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            object("Torpor Orb", A, Zone::Hand),
            object("Dragon's Rage Channeler", A, Zone::Battlefield),
            object("Island", A, Zone::Battlefield),
            object("Island", A, Zone::Battlefield),
        ],
    };
    let mut g = Game::with_turns(&defs, &input).unwrap();
    for source in [Id(3), Id(4)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(&mut g);
    pair(&mut g);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Torpor Orb" && o.zone == Zone::Battlefield)
    );
}
#[test]
fn stolen_channeler_uses_its_new_controllers_graveyard_and_casts() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects[3].card = "Dragon's Rage Channeler".into();
    input.objects.extend([
        object("Lightning Bolt", A, Zone::Hand),
        object("Mountain", A, Zone::Battlefield),
        object("Forest", A, Zone::Library),
    ]);
    input.objects.extend(
        ["Forest", "Ponder", "Mishra's Bauble", "Lightning Bolt"]
            .into_iter()
            .map(|card| object(card, A, Zone::Graveyard)),
    );
    let mut g = Game::with_turns(&defs, &input).unwrap();
    assert_eq!(
        g.observe(A)
            .creatures
            .iter()
            .find(|c| c.object == Id(4))
            .unwrap()
            .power,
        1
    );
    cast_drake(&mut g);
    pair(&mut g);
    choose(&mut g, Some(Id(4)));
    pair(&mut g);
    assert_eq!(
        g.observe(A)
            .creatures
            .iter()
            .find(|c| c.object == Id(4))
            .unwrap()
            .power,
        3
    );
    g.act(A, &Action::TapForMana { source: Id(6) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(5),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    let v = g.observe(A);
    assert_eq!(v.stack.len(), 2);
    assert_eq!(v.stack[1].controller, A);
    pair(&mut g);
    let Some(ResolutionPrompt::Surveil { actor, cards, .. }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(actor, A);
    assert_eq!(cards[0].card, "Forest");
}

#[test]
fn orb_suppresses_token_entry_triggers_without_preventing_token_creation() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Mechanics fixture: add a draw trigger to the existing token blueprint only
    // in this test, exercising the same entry detector as a creature spell.
    let Definition::TokenCreature { abilities, .. } = defs.get_mut("Otter Token").unwrap() else {
        panic!()
    };
    abilities.enter_triggers = vec![EntryTrigger::Instructions(vec![Instruction::Draw {
        count: 1,
    }])];
    for orb in [false, true] {
        let mut input = Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                object("Stormchaser's Talent", A, Zone::Hand),
                object("Island", A, Zone::Battlefield),
                object("Forest", A, Zone::Library),
            ],
        };
        if orb {
            input
                .objects
                .push(object("Torpor Orb", B, Zone::Battlefield));
        }
        let mut g = Game::with_turns(&defs, &input).unwrap();
        g.act(A, &Action::TapForMana { source: Id(2) }).unwrap();
        g.act(
            A,
            &Action::CastSpell {
                spell: Id(1),
                payment: [0, 1, 0, 0, 0, 0],
            },
        )
        .unwrap();
        pair(&mut g);
        pair(&mut g);
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Otter Token")
        );
        assert_eq!(g.observe(A).stack.len(), usize::from(!orb));
        if !orb {
            pair(&mut g);
        }
        assert_eq!(g.observe(A).state.library_sizes[0], usize::from(orb));
    }
}
