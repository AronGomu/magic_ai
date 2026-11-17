use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
const CUTTER: &str = "Cori-Steel Cutter";
const MONK: &str = "Monk Token";
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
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
fn cast(g: &mut Game<'_>, land: u64, spell: u64) {
    g.act(A, &Action::TapForMana { source: Id(land) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(spell),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
}
fn flurry_setup() -> Setup {
    setup(vec![
        object(CUTTER, A, Zone::Battlefield),
        object("Mountain", A, Zone::Battlefield),
        object("Mountain", A, Zone::Battlefield),
        object("Mountain", A, Zone::Battlefield),
        object("Lightning Bolt", A, Zone::Hand),
        object("Lightning Bolt", A, Zone::Hand),
        object("Lightning Bolt", A, Zone::Hand),
    ])
}
fn second_spell(g: &mut Game<'_>, attach: bool) -> Id {
    cast(g, 2, 5);
    pair(g);
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [1, 0]);
    assert!(g.observe(A).creatures.is_empty());
    cast(g, 3, 6);
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(g);
    let Some(ResolutionPrompt::Attach {
        actor,
        equipment,
        creature,
    }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!((actor, equipment), (A, Id(1)));
    assert!(g.resolution_prompt(B).is_err());
    let before = g.snapshot().clone();
    assert!(g.act(A, &Action::Pass).is_err());
    assert_eq!(g.snapshot(), &before);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Attach { attach },
        },
    )
    .unwrap();
    pair(g);
    creature
}
fn power(g: &Game<'_>, id: Id) -> i32 {
    g.observe(A)
        .creatures
        .iter()
        .find(|c| c.object == id)
        .unwrap()
        .power
}

#[test]
fn second_spell_creates_one_token_optional_attachment_then_later_casts_trigger_prowess() {
    let defs = mtg_cards::turn_scenario_definitions();
    for attach in [false, true] {
        let mut g = Game::with_turns(&defs, &flurry_setup()).unwrap();
        let token = second_spell(&mut g, attach);
        assert_eq!(power(&g, token), if attach { 2 } else { 1 }); // Not present for the creating spell's cast.
        let v = g.observe(A);
        let monk = v
            .state
            .public_objects
            .iter()
            .find(|o| o.id == token)
            .unwrap();
        assert!(monk.token);
        assert_eq!(monk.owner, A);
        assert_eq!(
            v.state
                .public_objects
                .iter()
                .find(|o| o.id == Id(1))
                .unwrap()
                .attached_to,
            attach.then_some(token)
        );
        cast(&mut g, 4, 7);
        assert_eq!(g.observe(A).stack.len(), 2);
        pair(&mut g);
        assert_eq!(power(&g, token), if attach { 3 } else { 2 });
        pair(&mut g);
        assert_eq!(g.observe(A).creatures.len(), 1);
        assert_eq!(g.observe(A).turn.unwrap().spells_cast, [3, 0]);
        pair(&mut g);
        pair(&mut g);
        let Some(TurnPrompt::Attackers(prompt)) = g.turn_prompt(A).unwrap() else {
            panic!()
        };
        assert_eq!(prompt.candidates.contains(&token), attach); // Attached Cutter grants haste.
    }
}

#[test]
fn casting_cutter_as_second_spell_does_not_trigger_itself_and_activations_do_not_count() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Mountain", A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Mishra's Bauble", A, Zone::Hand),
            object(CUTTER, A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    pair(&mut g);
    let bauble = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Mishra's Bauble")
        .unwrap()
        .id;
    g.act(
        A,
        &Action::ActivateArtifact {
            source: bauble,
            target: B,
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [1, 0]);
    for source in [Id(1), Id(2)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(4),
            payment: [0, 0, 0, 2, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [2, 0]);
    assert!(g.observe(A).creatures.is_empty());
}

#[test]
fn creature_spell_can_trigger_flurry_but_not_existing_tokens_prowess() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(CUTTER, A, Zone::Battlefield),
            object(MONK, A, Zone::Battlefield),
            object("Forest", A, Zone::Battlefield),
            object("Forest", A, Zone::Battlefield),
            object("Mishra's Bauble", A, Zone::Hand),
            object("Grizzly Bears", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(5),
            payment: [0; 6],
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert_eq!(power(&g, Id(2)), 2);
    for source in [Id(3), Id(4)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastCreature {
            spell: Id(6),
            payment: [0, 0, 0, 0, 2, 0],
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Attach { attach: false },
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(power(&g, Id(2)), 2);
    assert_eq!(g.observe(A).creatures.len(), 3);
}

#[test]
fn bouncing_a_token_still_draws_but_token_ceases_to_exist() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Island", A, Zone::Battlefield),
            object(MONK, A, Zone::Battlefield),
            object("Boomerang Basics", A, Zone::Hand),
            object("Ponder", A, Zone::Library),
        ]),
    )
    .unwrap();
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(Id(2)),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(power(&g, Id(2)), 2);
    pair(&mut g);
    let v = g.observe(A);
    assert_eq!(v.state.own_hand.len(), 1);
    assert_eq!(v.state.own_hand[0].card, "Ponder");
    assert!(!v.state.public_objects.iter().any(|o| o.token));
    assert!(v.creatures.is_empty());
}

#[test]
fn swords_uses_boosted_token_power_before_token_disappears_from_exile() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Plains", A, Zone::Battlefield),
            object(MONK, A, Zone::Battlefield),
            object("Swords to Plowshares", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(Id(2)),
            payment: [1, 0, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [22, 20]);
    assert!(!g.observe(A).state.public_objects.iter().any(|o| o.token));
}

#[test]
fn prowess_trigger_cannot_boost_a_token_removed_in_response() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(MONK, A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Lightning Bolt", A, Zone::Hand),
            object("Mountain", B, Zone::Battlefield),
            object("Lightning Bolt", B, Zone::Hand),
        ]),
    )
    .unwrap();
    cast(&mut g, 2, 3);
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(4) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(Id(1)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert!(g.observe(A).creatures.is_empty());
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 17]);
    assert!(!g.observe(A).state.public_objects.iter().any(|o| o.token));
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [1, 1]);
}

#[test]
fn equip_pays_uses_stack_and_moves_bonuses_without_affecting_spell_count() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object(CUTTER, A, Zone::Battlefield),
        object("Grizzly Bears", A, Zone::Battlefield),
        object(MONK, A, Zone::Battlefield),
    ];
    for _ in 0..4 {
        objects.push(object("Mountain", A, Zone::Battlefield));
    }
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    for source in [Id(4), Id(5)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    assert_eq!(
        g.equip_prompt(A, Id(1)).unwrap().targets,
        vec![Id(2), Id(3)]
    );
    g.act(
        A,
        &Action::Equip {
            source: Id(1),
            target: Id(2),
            payment: [0, 0, 0, 2, 0, 0],
        },
    )
    .unwrap();
    assert_eq!(power(&g, Id(2)), 2);
    pair(&mut g);
    assert_eq!(power(&g, Id(2)), 3);
    for source in [Id(6), Id(7)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::Equip {
            source: Id(1),
            target: Id(3),
            payment: [0, 0, 0, 2, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!((power(&g, Id(2)), power(&g, Id(3))), (2, 2));
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [0, 0]);
}

#[test]
fn equip_rejects_wrong_targets_payment_and_instant_timing_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(CUTTER, A, Zone::Battlefield),
            object("Grizzly Bears", A, Zone::Battlefield),
            object("Grizzly Bears", B, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    let equip = |target, payment| Action::Equip {
        source: Id(1),
        target: Id(target),
        payment,
    };
    let before = g.snapshot().clone();
    assert!(g.act(A, &equip(2, [0; 6])).is_err());
    assert_eq!(g.snapshot(), &before);
    for source in [Id(4), Id(5)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    for target in [1, 3, 4, 99] {
        let before = g.snapshot().clone();
        assert!(g.act(A, &equip(target, [0, 0, 0, 2, 0, 0])).is_err());
        assert_eq!(g.snapshot(), &before);
    }
    g.act(A, &equip(2, [0, 0, 0, 2, 0, 0])).unwrap();
    let before = g.snapshot().clone();
    assert!(g.act(A, &equip(2, [0; 6])).is_err());
    assert_eq!(g.snapshot(), &before);
    pair(&mut g);
    pair(&mut g);
    assert!(g.equip_prompt(A, Id(1)).is_err());
}

#[test]
fn cleanup_removes_prowess_and_resets_both_spell_counts() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut s = setup(vec![
        object(MONK, A, Zone::Battlefield),
        object("Mountain", A, Zone::Battlefield),
        object("Lightning Bolt", A, Zone::Hand),
    ]);
    for _ in 0..4 {
        s.objects.push(object("Island", A, Zone::Library));
        s.objects.push(object("Forest", B, Zone::Library));
    }
    let mut g = Game::with_turns(&defs, &s).unwrap();
    cast(&mut g, 2, 3);
    pair(&mut g);
    pair(&mut g);
    assert_eq!(power(&g, Id(1)), 2);
    for _ in 0..40 {
        if g.observe(A).turn.as_ref().unwrap().number == 2 {
            break;
        }
        let actor = g.decision_actor().unwrap();
        let action = match g.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
            Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
            None => Action::Pass,
            other => panic!("{other:?}"),
        };
        g.act(actor, &action).unwrap();
    }
    assert_eq!(power(&g, Id(1)), 1);
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [0, 0]);
    assert_eq!(g.observe(A).turn.unwrap().number, 2);
}

#[test]
fn flurry_counts_its_controllers_spells_on_the_opponents_turn() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(CUTTER, B, Zone::Battlefield),
            object("Mountain", B, Zone::Battlefield),
            object("Mountain", B, Zone::Battlefield),
            object("Lightning Bolt", B, Zone::Hand),
            object("Lightning Bolt", B, Zone::Hand),
        ]),
    )
    .unwrap();
    for (land, spell) in [(2, 4), (3, 5)] {
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::TapForMana { source: Id(land) }).unwrap();
        g.act(
            B,
            &Action::Cast {
                spell: Id(spell),
                target: Target::Player(A),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        pair(&mut g);
    }
    let Some(ResolutionPrompt::Attach {
        actor, creature, ..
    }) = g.resolution_prompt(B).unwrap()
    else {
        panic!()
    };
    assert_eq!(actor, B);
    assert_eq!(
        g.observe(B)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == creature)
            .unwrap()
            .owner,
        B
    );
    g.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::Attach { attach: true },
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [0, 2]);
    assert_eq!(g.observe(A).state.life, [14, 20]);
    assert_eq!(power(&g, creature), 2);
}
