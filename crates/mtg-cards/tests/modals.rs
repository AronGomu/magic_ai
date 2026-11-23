use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};

fn setup(spell: &str, target: &str) -> Setup {
    let land = if spell == "Hydroblast" {
        "Island"
    } else {
        "Mountain"
    };
    Setup {
        active: A,
        life: [20, 20],
        objects: [
            (spell, A, Zone::Hand),
            (land, A, Zone::Battlefield),
            (land, A, Zone::Battlefield),
            (target, B, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}
fn pay(g: &mut Game<'_>, spell: &str) -> [u16; 6] {
    g.act(A, &Action::TapForMana { source: Id(2) }).unwrap();
    if spell == "Abrade" {
        g.act(A, &Action::TapForMana { source: Id(3) }).unwrap();
    }
    let mut payment = [0; 6];
    payment[if spell == "Hydroblast" { 1 } else { 3 }] = if spell == "Abrade" { 2 } else { 1 };
    payment
}
fn cast(payment: [u16; 6], mode: usize, target: Id) -> Action {
    Action::CastMode {
        spell: Id(1),
        mode,
        target: Target::Object(target),
        payment,
    }
}
fn resolve(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
#[test]
fn abrade_modes_have_separate_targets_and_invalid_casts_are_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Abrade", "Grizzly Bears");
    input.objects.push(SetupObject {
        card: "Mishra's Bauble".into(),
        owner: B,
        zone: Zone::Battlefield,
    });
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let payment = pay(&mut g, "Abrade");
    assert_eq!(
        g.modal_prompt(A, Id(1))
            .unwrap()
            .modes
            .iter()
            .map(|m| m.index)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
    assert_eq!(
        g.mode_cast_prompt(A, Id(1), 0).unwrap().targets,
        vec![Target::Object(Id(4))]
    );
    assert_eq!(
        g.mode_cast_prompt(A, Id(1), 1).unwrap().targets,
        vec![Target::Object(Id(5))]
    );
    let before = g.snapshot().clone();
    for (action, error) in [
        (cast(payment, 2, Id(4)), Error::Mode),
        (cast(payment, 1, Id(4)), Error::Target),
        (cast(payment, 0, Id(5)), Error::Target),
        (cast([0; 6], 0, Id(4)), Error::Payment),
        (
            Action::CastMode {
                spell: Id(1),
                mode: 0,
                target: Target::Player(B),
                payment,
            },
            Error::Target,
        ),
        (
            Action::Cast {
                spell: Id(1),
                target: Target::Object(Id(4)),
                payment,
            },
            Error::IllegalObject,
        ),
    ] {
        assert_eq!(g.act(A, &action), Err(error));
        assert_eq!(g.snapshot(), &before);
    }
    assert!(g.priority_prompt(A).unwrap().modal_spells.contains(&Id(1)));
    g.act(A, &cast(payment, 1, Id(5))).unwrap();
    assert!(matches!(
        g.observe(A).stack[0].kind,
        SpellKind::Modal {
            mode: 1,
            target: Target::Object(Id(5)),
            effect: Effect::DestroyArtifact
        }
    ));
    let committed = g.snapshot().clone();
    assert!(g.act(A, &cast(payment, 0, Id(4))).is_err());
    assert_eq!(g.snapshot(), &committed);
    resolve(&mut g);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Mishra's Bauble" && o.zone == Zone::Graveyard)
    );
    assert!(
        g.observe(A)
            .creatures
            .iter()
            .any(|c| c.object == Id(4) && c.damage == 0)
    );
}
#[test]
fn abrade_only_offers_modes_with_legal_targets() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (target, modes) in [
        ("Island", vec![]),
        ("Grizzly Bears", vec![0]),
        ("Mishra's Bauble", vec![1]),
    ] {
        let mut g = Game::with_turns(&defs, &setup("Abrade", target)).unwrap();
        pay(&mut g, "Abrade");
        assert_eq!(
            g.modal_prompt(A, Id(1))
                .unwrap()
                .modes
                .iter()
                .map(|m| m.index)
                .collect::<Vec<_>>(),
            modes
        );
        assert_eq!(
            g.priority_prompt(A).unwrap().modal_spells.is_empty(),
            modes.is_empty()
        );
    }
}
#[test]
fn blasts_target_wrong_color_permanents_but_do_not_destroy_them() {
    let defs = mtg_cards::turn_scenario_definitions();
    for spell in ["Pyroblast", "Hydroblast"] {
        for target in ["Island", "Mishra's Bauble", "Grizzly Bears"] {
            let mut g = Game::with_turns(&defs, &setup(spell, target)).unwrap();
            let payment = pay(&mut g, spell);
            assert!(
                g.mode_cast_prompt(A, Id(1), 1)
                    .unwrap()
                    .targets
                    .contains(&Target::Object(Id(4)))
            );
            g.act(A, &cast(payment, 1, Id(4))).unwrap();
            resolve(&mut g);
            assert!(
                g.observe(A)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == Id(4) && o.zone == Zone::Battlefield)
            );
            assert!(
                g.observe(A)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == spell && o.zone == Zone::Graveyard)
            );
        }
    }
}
#[test]
fn indestructible_prevents_destroy_and_lethal_damage_but_not_targeting() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // A mechanics-only blue indestructible creature; not added to the playable catalog.
    defs.insert(
        "Blue Iron Fixture".into(),
        Definition::Creature {
            additional_types: Default::default(),
            abilities: Default::default(),
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 1, 0, 0, 0, 0],
                generic: 0,
                any_color: false,
            },
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
            keywords: [Keyword::Indestructible].into(),
        },
    );
    for (spell, mode, damage) in [("Pyroblast", 1, 0), ("Abrade", 0, 3)] {
        let mut g = Game::with_turns(&defs, &setup(spell, "Blue Iron Fixture")).unwrap();
        let payment = pay(&mut g, spell);
        g.act(A, &cast(payment, mode, Id(4))).unwrap();
        resolve(&mut g);
        assert!(
            g.observe(A)
                .creatures
                .iter()
                .any(|c| c.object == Id(4) && c.damage == damage)
        );
    }
}
#[test]
fn blast_counter_mode_excludes_abilities() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Pyroblast", "Flooded Strand");
    input.active = B;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(B, &Action::ActivateFetch { source: Id(4) }).unwrap();
    g.act(B, &Action::Pass).unwrap();
    let payment = pay(&mut g, "Pyroblast");
    let ability = g.observe(A).stack[0].object;
    assert!(g.mode_cast_prompt(A, Id(1), 0).unwrap().targets.is_empty());
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &cast(payment, 0, ability)), Err(Error::Target));
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn modal_spells_are_instants_and_fire_noncreature_cast_triggers_on_no_effect_casts() {
    let defs = mtg_cards::turn_scenario_definitions();
    for spell in ["Abrade", "Pyroblast", "Hydroblast"] {
        assert_eq!(defs[spell].card_types(), [CardType::Instant].into());
    }
    let mut input = setup("Pyroblast", "Island");
    input.objects.push(SetupObject {
        card: "Dragon's Rage Channeler".into(),
        owner: A,
        zone: Zone::Battlefield,
    });
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let payment = pay(&mut g, "Pyroblast");
    g.act(A, &cast(payment, 1, Id(4))).unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    assert!(g.observe(A).stack[1].kind.is_ability());
    assert_eq!(defs["Hydroblast"].colors(), [Color::Blue].into());
    assert_eq!(defs["Pyroblast"].colors(), [Color::Red].into());
}

#[test]
fn both_blasts_destroy_a_blue_red_token_and_token_ceases_to_exist() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert_eq!(
        defs["Otter Token"].colors(),
        [Color::Blue, Color::Red].into()
    );
    for spell in ["Pyroblast", "Hydroblast"] {
        let mut g = Game::with_turns(&defs, &setup(spell, "Otter Token")).unwrap();
        let payment = pay(&mut g, spell);
        g.act(A, &cast(payment, 1, Id(4))).unwrap();
        resolve(&mut g);
        assert!(g.observe(A).creatures.is_empty());
        assert!(
            !g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Otter Token")
        );
    }
}
