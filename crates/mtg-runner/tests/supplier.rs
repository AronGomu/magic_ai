//! Real-card acceptance for death events and bounded, replacement-aware milling.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
const SUPPLIER: &str = "Stitcher's Supplier";
#[path = "common/supplier.rs"]
mod scenarios;

#[test]
fn supplier_catalogue_delta_preserves_all_prior_definitions() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.remove("Boseiju, Who Endures").unwrap();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    for name in [
        "Glowing One",
        "Infesting Radroach",
        "Goblin Piker",
        "Dauthi Voidwalker",
        "Balduvian Bears",
        "Cancel",
        "Fracturing Gust",
        "Witch Hunt",
        "Guardian Automaton",
        "Darksteel Gargoyle",
        "Ornithopter",
    ] {
        defs.remove(name).unwrap();
    }
    assert_eq!(defs.creature_subtypes(SUPPLIER), ["Zombie".into()].into());
    assert_eq!(defs.death_watchers(SUPPLIER).len(), 1);
    defs.remove(SUPPLIER).unwrap();
    defs.remove("Pashalik Mons").unwrap();
    defs.remove("Goblin Token").unwrap();
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "3321b4df669b816bec440d25ed1fde0257b8740523ab68cf3545049aba50a214"
    );
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn find(g: &Game<'_>, actor: Player, name: &str, zone: Zone) -> ObjectId {
    let v = g.observe(actor);
    v.state
        .public_objects
        .iter()
        .chain(&v.state.own_hand)
        .find(|o| o.card == name && o.zone == zone)
        .unwrap()
        .id
}
fn pass(g: &mut Game<'_>) {
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
}
fn resolve(g: &mut Game<'_>) {
    pass(g);
    pass(g);
}
fn setup(count: usize, supplier_zone: Zone, replacement: Option<(&str, Player)>) -> Setup {
    let mut objects = vec![
        object("Swamp", A, Zone::Battlefield),
        object(SUPPLIER, A, supplier_zone),
        object("Mountain", B, Zone::Battlefield),
        object("Lightning Bolt", B, Zone::Hand),
    ];
    objects.extend((0..count).map(|_| object("Forest", A, Zone::Library)));
    if let Some((name, owner)) = replacement {
        objects.push(object(name, owner, Zone::Battlefield));
    }
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn enter(g: &mut Game<'_>) {
    g.act(
        A,
        &Action::TapLand {
            source: find(g, A, "Swamp", Zone::Battlefield),
            mana: Mana::Black,
        },
    )
    .unwrap();
    g.act(
        A,
        &Action::CastCreature {
            spell: find(g, A, SUPPLIER, Zone::Hand),
            payment: [0, 0, 1, 0, 0, 0],
        },
    )
    .unwrap();
    resolve(g);
}
fn kill(g: &mut Game<'_>) {
    pass(g);
    g.act(
        B,
        &Action::TapLand {
            source: find(g, B, "Mountain", Zone::Battlefield),
            mana: Mana::Red,
        },
    )
    .unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: find(g, B, "Lightning Bolt", Zone::Hand),
            target: Target::Object(find(g, B, SUPPLIER, Zone::Battlefield)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    resolve(g);
}
fn count(g: &Game<'_>, name: &str, zone: Zone) -> usize {
    g.observe(A)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == name && o.zone == zone)
        .count()
}

#[test]
fn supplier_entry_and_death_each_wait_for_resolution_before_milling() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(6, Zone::Hand, None)).unwrap();
    enter(&mut g);
    assert_eq!(g.observe(A).state.library_sizes, [6, 0]);
    assert_eq!(g.observe(A).stack.len(), 1);
    resolve(&mut g);
    assert_eq!(count(&g, "Forest", Zone::Graveyard), 3);
    kill(&mut g);
    assert_eq!(count(&g, SUPPLIER, Zone::Graveyard), 1);
    assert_eq!(g.observe(A).state.library_sizes, [3, 0]);
    assert_eq!(g.observe(A).stack.len(), 1);
    resolve(&mut g);
    assert_eq!(count(&g, "Forest", Zone::Graveyard), 6);
    assert_eq!(g.observe(A).progress, Progress::Active);
}

#[test]
fn replaced_deaths_do_not_trigger_but_entry_mill_obeys_replacements() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, owner, replaced) in [
        ("Rest in Peace", A, true),
        ("Leyline of the Void", B, true),
        ("Leyline of the Void", A, false),
    ] {
        let mut g = Game::with_turns(&defs, &setup(6, Zone::Hand, Some((name, owner)))).unwrap();
        enter(&mut g);
        resolve(&mut g);
        let zone = if replaced {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        assert_eq!(count(&g, "Forest", zone), 3);
        kill(&mut g);
        assert_eq!(count(&g, SUPPLIER, zone), 1);
        assert_eq!(g.observe(A).stack.len(), usize::from(!replaced));
        if !replaced {
            resolve(&mut g);
        }
        assert_eq!(
            g.observe(A).state.library_sizes,
            [if replaced { 3 } else { 0 }, 0]
        );
    }
}

#[test]
fn milling_short_or_empty_library_does_not_count_as_failed_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for cards in 0..3 {
        let mut g = Game::with_turns(&defs, &setup(cards, Zone::Hand, None)).unwrap();
        enter(&mut g);
        resolve(&mut g);
        assert_eq!(count(&g, "Forest", Zone::Graveyard), cards);
        assert_eq!(g.observe(A).progress, Progress::Active);
        kill(&mut g);
        resolve(&mut g);
        assert_eq!(g.observe(A).progress, Progress::Active);
        assert_eq!(g.observe(A).state.library_sizes, [0, 0]);
    }
}

#[test]
fn mill_replacement_choices_suspend_without_moving_or_milling_cards_twice() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut config = setup(4, Zone::Hand, Some(("Rest in Peace", A)));
    config
        .objects
        .push(object("Leyline of the Void", B, Zone::Battlefield));
    let mut g = Game::with_turns(&defs, &config).unwrap();
    enter(&mut g);
    resolve(&mut g);
    let mut chosen = vec![];
    for _ in 0..3 {
        let prompt = g.replacement_prompt(A).unwrap().unwrap();
        assert!(matches!(
            prompt.event,
            mtg_core::game::ReplacementEvent::Zone {
                from: Zone::Library,
                ..
            }
        ));
        assert_eq!(prompt.effects.len(), 2);
        assert_eq!(g.observe(A).state.library_sizes, [4, 0]);
        assert_eq!(count(&g, "Forest", Zone::Exile), 0);
        let ReplacementEvent::Zone { object, .. } = prompt.event else {
            panic!()
        };
        assert!(!chosen.contains(&object));
        chosen.push(object);
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                B,
                &Action::ChooseReplacement {
                    effect: prompt.effects[0].id
                }
            ),
            Err(Error::Priority)
        );
        assert_eq!(g.snapshot(), &before);
        assert_eq!(g.act(A, &Action::Pass), Err(Error::PendingDecision));
        assert_eq!(g.snapshot(), &before);
        g.act(
            A,
            &Action::ChooseReplacement {
                effect: prompt.effects[0].id,
            },
        )
        .unwrap();
    }
    assert!(g.replacement_prompt(A).unwrap().is_none());
    assert_eq!(g.observe(A).state.library_sizes, [1, 0]);
    assert_eq!(count(&g, "Forest", Zone::Exile), 3);
    assert!(g.observe(A).stack.is_empty());
}

#[test]
fn entry_suppression_does_not_suppress_death_and_mill_uses_top_cards() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut config = setup(0, Zone::Hand, None);
    config
        .objects
        .push(object("Torpor Orb", A, Zone::Battlefield));
    for name in ["Island", "Swamp", "Mountain", "Forest"] {
        config.objects.push(object(name, A, Zone::Library));
    }
    let mut g = Game::with_turns(&defs, &config).unwrap();
    enter(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(g.observe(A).state.library_sizes, [4, 0]);
    kill(&mut g);
    assert_eq!(g.observe(A).stack.len(), 1);
    resolve(&mut g);
    for name in ["Island", "Swamp", "Mountain"] {
        assert_eq!(count(&g, name, Zone::Graveyard), 1);
    }
    assert_eq!(count(&g, "Forest", Zone::Graveyard), 0);
    assert_eq!(g.observe(A).state.library_sizes, [1, 0]);
}

#[test]
fn portable_supplier_fixtures_repeat_and_bind_trigger_and_replacement_state() {
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/supplier")
            .join(format!("{}.json", case.name));
        let frozen: mtg_replay::rules::Case =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, frozen);
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        if let Some(i) = record
            .checkpoints
            .iter()
            .position(|c| c.replacement_prompt.is_some())
        {
            let mut bad = record.clone();
            bad.checkpoints[i].replacement_prompt = None;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        if let Some(i) = record.checkpoints.iter().position(|c| {
            c.observations[0]
                .stack
                .iter()
                .any(|s| matches!(s.kind, SpellKind::TriggeredAbility { .. }))
        }) {
            let mut bad = record.clone();
            bad.checkpoints[i].observations[0].stack.clear();
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
    }
}
