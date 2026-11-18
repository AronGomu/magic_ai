use Player::{One as A, Two as B};
use mtg_core::{
    ObjectId, Player, Zone,
    game::{
        continuous::{Selection, StaticEffect},
        layers::Change,
        *,
    },
};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};
fn inputs() -> (Definitions, Setup) {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "world".into(),
        Definition::Enchantment {
            cost: Default::default(),
            static_abilities: Default::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    let matching = |zone, card_type, color| Selection::Matching {
        zone,
        card_type,
        color,
        controller: None,
    };
    defs.set_continuous_effects(
        "world",
        vec![
            StaticEffect {
                selection: matching(Zone::Battlefield, Some(CardType::Land), None),
                changes: vec![
                    Change::Subtypes {
                        add: ["Mountain".into()].into(),
                        remove: ["Island".into()].into(),
                    },
                    Change::Supertypes {
                        add: Default::default(),
                        remove: ["Basic".into()].into(),
                    },
                    Change::Name("Changed land".into()),
                ],
            },
            StaticEffect {
                selection: matching(Zone::Library, Some(CardType::Land), None),
                changes: vec![Change::Subtypes {
                    add: ["Island".into()].into(),
                    remove: ["Mountain".into()].into(),
                }],
            },
            StaticEffect {
                selection: matching(Zone::Hand, None, Some(Color::Blue)),
                changes: vec![Change::Colors([Color::Red].into())],
            },
            StaticEffect {
                selection: matching(Zone::Battlefield, Some(CardType::Creature), None),
                changes: vec![Change::Colors([Color::Blue].into())],
            },
        ],
    )
    .unwrap();
    let entries = [
        ("Island", A, Zone::Battlefield),
        ("Wasteland", A, Zone::Battlefield),
        ("Daze", A, Zone::Hand),
        ("Force of Will", A, Zone::Hand),
        ("Ponder", A, Zone::Hand),
        ("world", A, Zone::Hand),
        ("Bloodstained Mire", A, Zone::Battlefield),
        ("Mountain", A, Zone::Library),
        ("Island", A, Zone::Library),
        ("Mountain", B, Zone::Library),
        ("Price of Progress", A, Zone::Hand),
        ("Mountain", A, Zone::Battlefield),
        ("Dragon's Rage Channeler", A, Zone::Battlefield),
        ("Pyroblast", A, Zone::Hand),
    ];
    (
        defs,
        Setup {
            active: A,
            life: [20; 2],
            objects: entries
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        },
    )
}
fn act(g: &mut Game<'_>, ds: &mut Vec<Decision>, action: Action) {
    let actor = g.decision_actor().unwrap();
    g.act(actor, &action)
        .unwrap_or_else(|e| panic!("{action:?} by {actor:?}: {e:?}"));
    ds.push(Decision { actor, action });
}
fn pair(g: &mut Game<'_>, ds: &mut Vec<Decision>) {
    for _ in 0..2 {
        act(g, ds, Action::Pass);
    }
}
fn case(setup: Setup, decisions: Vec<Decision>, name: &str) -> Case {
    let expected = rules::Expected {
        checkpoint: decisions.len(),
        life: match name {
            "price" => [12, 20],
            "fetch" => [19, 20],
            _ => [20; 2],
        },
        stack_size: usize::from(name == "fetch"),
        progress: Progress::Active,
        step: Some(Step::PrecombatMain),
        creatures: None,
        hand_sizes: None,
        library_sizes: None,
    };
    Case {
        schema: 5,
        flow: Flow::Turns,
        name: name.into(),
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        source: Source {
            engine: "authored".into(),
            revision: "m06-consumers-v1".into(),
            file: "tests/m06_consumers.rs".into(),
            method: name.into(),
            license: "project".into(),
        },
        decisions,
        assertions: vec![expected],
    }
}
#[test]
fn actual_casts_change_daze_pitch_mana_fetch_price_wasteland_and_blast_consumers() {
    for path in ["price", "fetch", "blast"] {
        let (mut defs, mut setup) = inputs();
        // No surveil producer in this consumer test: retain a real green creature's
        // printed characteristics so later cast-trigger choices cannot mask layers.
        defs.insert(
            "body".into(),
            Definition::Creature {
                cost: ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
        setup.objects[12].card = "body".into();
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        let mut ds = vec![];
        assert!(g.cast_prompt(A, ObjectId(3)).unwrap().alternative.is_some());
        assert!(g.cast_prompt(A, ObjectId(4)).unwrap().alternative.is_some());
        assert!(
            !g.activation_prompt(A, ObjectId(2))
                .unwrap()
                .targets
                .contains(&Target::Object(ObjectId(1)))
        );
        act(
            &mut g,
            &mut ds,
            Action::CastSpell {
                spell: ObjectId(6),
                payment: [0; 6],
            },
        );
        pair(&mut g, &mut ds);
        assert_eq!(g.cast_prompt(A, ObjectId(3)), Err(Error::Payment));
        assert_eq!(g.cast_prompt(A, ObjectId(4)), Err(Error::Payment));
        assert!(
            g.activation_prompt(A, ObjectId(2))
                .unwrap()
                .targets
                .contains(&Target::Object(ObjectId(1)))
        );
        assert_eq!(
            g.mana_prompt(A, ObjectId(1)).unwrap().choices,
            vec![Mana::Red]
        );
        for actor in [A, B] {
            let view = g.observe(actor);
            assert_eq!(view.characteristics[&ObjectId(1)].name, "Changed land");
            assert!(
                !view.characteristics[&ObjectId(1)]
                    .supertypes
                    .contains("Basic")
            );
            assert!(
                view.characteristics[&ObjectId(13)]
                    .colors
                    .contains(&Color::Blue)
            );
        }
        match path {
            "price" => {
                act(
                    &mut g,
                    &mut ds,
                    Action::TapForMana {
                        source: ObjectId(1),
                    },
                );
                act(
                    &mut g,
                    &mut ds,
                    Action::TapLand {
                        source: ObjectId(2),
                        mana: Mana::Colorless,
                    },
                );
                act(
                    &mut g,
                    &mut ds,
                    Action::CastSpell {
                        spell: ObjectId(11),
                        payment: [0, 0, 0, 1, 0, 1],
                    },
                );
                pair(&mut g, &mut ds);
                assert_eq!(g.observe(A).state.life, [12, 20]);
            }
            "fetch" => {
                act(
                    &mut g,
                    &mut ds,
                    Action::ActivateFetch {
                        source: ObjectId(7),
                    },
                );
                pair(&mut g, &mut ds);
                match g.resolution_prompt(A).unwrap().unwrap() {
                    ResolutionPrompt::SearchLand { cards, .. } => assert!(cards.is_empty()),
                    other => panic!("wrong search {other:?}"),
                }
            }
            "blast" => {
                act(
                    &mut g,
                    &mut ds,
                    Action::TapForMana {
                        source: ObjectId(1),
                    },
                );
                act(
                    &mut g,
                    &mut ds,
                    Action::CastMode {
                        mode: 1,
                        spell: ObjectId(14),
                        target: Target::Object(ObjectId(13)),
                        payment: [0, 0, 0, 1, 0, 0],
                    },
                );
                pair(&mut g, &mut ds);
                assert!(
                    g.observe(A)
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "body" && o.zone == Zone::Graveyard)
                );
            }
            _ => unreachable!(),
        }
        let record = rules::execute(&case(setup, ds, path), &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(
            record.checkpoints.last().unwrap().observations,
            [g.observe(A), g.observe(B)]
        );
    }
}
