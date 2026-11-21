use super::*;
use Player::{One as A, Two as B};

fn mana_artifact(
    mana_ability: Option<ManaAbility>,
    static_abilities: BTreeSet<StaticAbility>,
) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability,
        enter_triggers: vec![],
        static_abilities,
        ability: None,
    }
}

#[test]
fn land_mana_replacement_uses_current_types_and_preserves_activation_costs() {
    let production = ManaAbility {
        choices: vec![Mana::Red, Mana::Green],
        amount: 3,
        cost: ManaActivationCost::TapSacrifice,
        damage_controller: 2,
    };
    let mut defs = definitions(false);
    defs.insert(
        "source".into(),
        Definition::ManaLand {
            ability: production.clone(),
        },
    );
    defs.insert(
        "rock".into(),
        mana_artifact(Some(production), BTreeSet::new()),
    );
    defs.insert(
        "replacement".into(),
        mana_artifact(
            None,
            [StaticAbility::ReplaceMultipleLandManaWithColorless].into(),
        ),
    );
    let source = ObjectId(1);
    let reducer = ObjectId(2);
    let land = BTreeSet::from([CardType::Land]);
    for (card, added, removed, replaced) in [
        ("source", BTreeSet::new(), BTreeSet::new(), true),
        ("source", BTreeSet::new(), land.clone(), false),
        ("rock", BTreeSet::new(), BTreeSet::new(), false),
        ("rock", land, BTreeSet::new(), true),
    ] {
        let mut setup = setup();
        setup.objects[0].card = card.into();
        setup.objects.push(SetupObject {
            card: "replacement".into(),
            owner: B,
            zone: Zone::Battlefield,
        });
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        game.snapshot
            .state
            .objects
            .get_mut(&reducer)
            .unwrap()
            .tapped = true;
        if !added.is_empty() || !removed.is_empty() {
            continuous::install(
                &defs,
                &mut game.snapshot,
                reducer,
                B,
                continuous::Selection::Object(source),
                vec![layers::Change::Types {
                    add: added,
                    remove: removed,
                }],
                continuous::Duration::Indefinite,
            )
            .unwrap();
        }

        let expected = if replaced {
            (vec![Mana::Colorless], 1)
        } else {
            (vec![Mana::Red, Mana::Green], 3)
        };
        let prompt = game.mana_prompt(A, source).unwrap();
        assert_eq!((prompt.choices, prompt.amount), expected);
        assert_eq!(prompt.cost, ManaActivationCost::TapSacrifice);
        assert_eq!(prompt.damage_controller, 2);
        game.act(
            A,
            &Action::TapLand {
                source,
                mana: expected.0[0],
            },
        )
        .unwrap();
        let view = game.observe(A);
        assert_eq!(view.mana[A.index()].iter().sum::<u16>(), expected.1);
        assert_eq!(view.mana[A.index()][expected.0[0].index()], expected.1);
        assert_eq!(view.state.life, [18, 20]);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| { o.id != source && o.card == card && o.zone == Zone::Graveyard })
        );
    }
}

#[test]
fn land_mana_replacement_checks_capacity_and_requires_an_active_ability() {
    let mut defs = definitions(false);
    defs.insert(
        "replacement".into(),
        mana_artifact(
            None,
            [
                StaticAbility::ReplaceMultipleLandManaWithColorless,
                StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Any,
                    change: GenericCostChange::IncreasePerPriorSpell(1),
                },
            ]
            .into(),
        ),
    );
    let mut setup = setup();
    setup.objects.push(SetupObject {
        card: "replacement".into(),
        owner: B,
        zone: Zone::Battlefield,
    });
    let source = ObjectId(1);
    let reducer = ObjectId(2);
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.snapshot.turn.as_mut().unwrap().spells_cast = [2, 0];
    let spell_cost = |game: &Game<'_>| {
        spell_costs::modifiers(&defs, game.snapshot(), A)
            .apply(&ManaCost::default())
            .unwrap()
            .generic
    };
    game.snapshot.mana[A.index()][Mana::Colorless.index()] = u16::MAX - 1;
    assert_eq!(game.mana_prompt(A, source).unwrap().amount, 1);
    assert_eq!(spell_cost(&game), 2);

    game.snapshot.mana[A.index()][Mana::Colorless.index()] = u16::MAX;
    let before = game.snapshot.clone();
    assert_eq!(
        game.act(
            A,
            &Action::TapLand {
                source,
                mana: Mana::Colorless,
            }
        ),
        Err(Error::Capacity)
    );
    assert_eq!(game.snapshot(), &before);

    game.snapshot.mana[A.index()][Mana::Colorless.index()] = 0;
    continuous::install(
        &defs,
        &mut game.snapshot,
        reducer,
        B,
        continuous::Selection::Object(reducer),
        vec![layers::Change::RemoveAbilities],
        continuous::Duration::Indefinite,
    )
    .unwrap();
    assert_eq!(game.mana_prompt(A, source).unwrap().amount, 2);
    assert_eq!(spell_cost(&game), 0);
}

fn definitions(sacrifice: bool) -> Definitions {
    Definitions::from([(
        "source".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 2,
                cost: if sacrifice {
                    ManaActivationCost::TapSacrifice
                } else {
                    ManaActivationCost::Tap
                },
                damage_controller: 2,
            },
        },
    )])
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![SetupObject {
            card: "source".into(),
            owner: A,
            zone: Zone::Battlefield,
        }],
    }
}

#[test]
fn mana_activation_rolls_back_every_cost_on_capacity_and_choice_failures() {
    for fault in 0..5 {
        let defs = definitions(true);
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let mut color = Mana::Colorless;
        match fault {
            0 => g.snapshot.state.next_id = u64::MAX,
            1 => g.snapshot.mana[0][5] = u16::MAX - 1,
            2 => g.snapshot.state.life[0] = i32::MIN,
            3 => {
                g.snapshot
                    .state
                    .objects
                    .get_mut(&ObjectId(1))
                    .unwrap()
                    .tapped = true
            }
            _ => color = Mana::Blue,
        }
        let before = g.snapshot.clone();
        assert!(
            g.act(
                A,
                &Action::TapLand {
                    source: ObjectId(1),
                    mana: color
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot, before, "fault {fault}");
    }
}

#[test]
fn mana_and_damage_follow_current_controller_but_sacrifice_returns_to_owner() {
    let defs = definitions(true);
    let mut g = Game::with_turns(&defs, &setup()).unwrap();
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(1))
        .unwrap()
        .controller = B;
    g.snapshot.state.priority = B;
    g.act(
        B,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.mana, [[0; 6], [0, 0, 0, 0, 0, 2]]);
    assert_eq!(g.snapshot.state.life, [20, 18]);
    let source = g.snapshot.state.objects.values().next().unwrap();
    assert_eq!(
        (source.owner, source.controller, source.zone),
        (A, A, Zone::Graveyard)
    );
    assert!(g.snapshot.stack.is_empty());
}

#[test]
fn tomb_like_damage_causes_loss_at_the_next_priority_boundary() {
    let defs = definitions(false);
    let mut initial = setup();
    initial.life[0] = 2;
    let mut g = Game::with_turns(&defs, &initial).unwrap();
    g.act(
        A,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.state.life, [0, 20]);
    assert_eq!(g.snapshot.progress, Progress::Winner(B));
    assert_eq!(g.snapshot.mana[0][5], 2);
}
