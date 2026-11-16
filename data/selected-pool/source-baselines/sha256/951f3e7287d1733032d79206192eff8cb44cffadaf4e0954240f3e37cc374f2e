use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
const HEAT: &str = "Unholy Heat";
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
fn base() -> Vec<SetupObject> {
    vec![
        object("Mountain", A, Zone::Battlefield),
        object(HEAT, A, Zone::Hand),
        object("Craw Wurm", B, Zone::Battlefield),
    ]
}
fn pass_pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn cast(g: &mut Game<'_>, actor: mtg_core::Player) {
    g.act(
        actor,
        &Action::TapLand {
            source: Id(1),
            mana: Mana::Red,
        },
    )
    .unwrap();
    g.act(
        actor,
        &Action::Cast {
            spell: Id(2),
            target: Target::Object(Id(3)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
}
fn damage(g: &Game<'_>) -> Option<u32> {
    g.observe(A)
        .creatures
        .iter()
        .find(|c| c.object == Id(3))
        .map(|c| c.damage)
}
fn grave(objects: &mut Vec<SetupObject>, owner: mtg_core::Player, instant: bool) {
    for card in ["Island", "Ponder", "Grizzly Bears"] {
        objects.push(object(card, owner, Zone::Graveyard));
    }
    if instant {
        objects.push(object("Lightning Bolt", owner, Zone::Graveyard));
    }
}
#[test]
fn damage_counts_distinct_types_in_the_spell_controllers_graveyard() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Keep the target alive to observe the exact damage amount, rather than just death.
    let Definition::Creature { keywords, .. } = defs.get_mut("Craw Wurm").unwrap() else {
        panic!()
    };
    keywords.insert(Keyword::Indestructible);
    for actor in [A, B] {
        for delirium in [false, true] {
            let mut objects = base();
            objects[0].owner = actor;
            objects[1].owner = actor;
            grave(&mut objects, actor, delirium);
            grave(&mut objects, actor.opponent(), true);
            objects.push(object("Ponder", actor, Zone::Graveyard)); // duplicate type
            let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
            if actor == B {
                g.act(A, &Action::Pass).unwrap();
            }
            cast(&mut g, actor);
            pass_pair(&mut g);
            assert_eq!(damage(&g), Some(if delirium { 6 } else { 2 }));
            assert!(g.observe(A).stack.is_empty());
            assert_eq!(g.observe(A).state.life, [20, 20]);
        }
    }
}
#[test]
fn the_resolving_heat_cannot_supply_its_own_fourth_type() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = base();
    grave(&mut objects, A, false);
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    cast(&mut g, A);
    pass_pair(&mut g);
    assert_eq!(damage(&g), Some(2));
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == HEAT && o.zone == Zone::Graveyard)
    );
}
#[test]
fn channeler_surveil_changes_damage_at_resolution_not_casting() {
    let defs = mtg_cards::turn_scenario_definitions();
    for mill in [false, true] {
        let mut objects = base();
        objects.push(object("Dragon's Rage Channeler", A, Zone::Battlefield));
        objects.push(object("Lightning Bolt", A, Zone::Library));
        grave(&mut objects, A, false);
        let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
        cast(&mut g, A);
        assert_eq!(g.observe(A).stack.len(), 2);
        pass_pair(&mut g);
        let ResolutionPrompt::Surveil { cards, .. } = g.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(cards[0].card, "Lightning Bolt");
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::Surveil {
                    graveyard: if mill { vec![Id(5)] } else { vec![] },
                    top: if mill { vec![] } else { vec![Id(5)] },
                },
            },
        )
        .unwrap();
        assert_eq!(damage(&g), Some(0));
        assert_eq!(g.observe(A).stack.len(), 1);
        pass_pair(&mut g);
        assert_eq!(damage(&g), if mill { None } else { Some(2) });
    }
}
#[test]
fn illegal_targets_and_payments_leave_the_cast_unchanged() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = base();
    objects.push(object("Craw Wurm", A, Zone::Hand));
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    g.act(
        A,
        &Action::TapLand {
            source: Id(1),
            mana: Mana::Red,
        },
    )
    .unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(2)).unwrap().targets,
        vec![Target::Object(Id(3))]
    );
    for target in [
        Target::Player(A),
        Target::Player(B),
        Target::Object(Id(1)),
        Target::Object(Id(2)),
        Target::Object(Id(4)),
        Target::Object(Id(999)),
    ] {
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                A,
                &Action::Cast {
                    spell: Id(2),
                    target,
                    payment: [0, 0, 0, 1, 0, 0]
                }
            ),
            Err(Error::Target)
        );
        assert_eq!(g.snapshot(), &before);
    }
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::Cast {
                spell: Id(2),
                target: Target::Object(Id(3)),
                payment: [0; 6]
            }
        ),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn losing_the_target_before_resolution_does_not_deal_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = base();
    objects.push(object("Plains", B, Zone::Battlefield));
    objects.push(object("Swords to Plowshares", B, Zone::Hand));
    grave(&mut objects, A, true);
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    cast(&mut g, A);
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::TapLand {
            source: Id(4),
            mana: Mana::White,
        },
    )
    .unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(Id(3)),
            payment: [1, 0, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pass_pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 26]);
    assert_eq!(g.observe(A).stack.len(), 1);
    pass_pair(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(g.observe(A).state.life, [20, 26]);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == HEAT && o.zone == Zone::Graveyard)
    );
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Craw Wurm" && o.zone == Zone::Exile && o.id != Id(3))
    );
}
#[test]
fn stifling_the_cast_trigger_keeps_heat_at_two_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = base();
    objects.push(object("Dragon's Rage Channeler", A, Zone::Battlefield));
    objects.push(object("Lightning Bolt", A, Zone::Library));
    objects.push(object("Island", B, Zone::Battlefield));
    objects.push(object("Stifle", B, Zone::Hand));
    grave(&mut objects, A, false);
    let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
    cast(&mut g, A);
    let trigger = g.observe(A).stack[1].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::TapLand {
            source: Id(6),
            mana: Mana::Blue,
        },
    )
    .unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(7),
            target: Target::Object(trigger),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pass_pair(&mut g);
    assert!(g.resolution_prompt(A).unwrap().is_none());
    pass_pair(&mut g);
    assert_eq!(damage(&g), Some(2));
    assert_eq!(g.observe(A).state.library_sizes, [1, 0]);
}
