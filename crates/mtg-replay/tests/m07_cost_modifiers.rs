use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const NONE: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn mana(generic: u16, blue: u16) -> ManaCost {
    ManaCost {
        generic,
        required: [0, blue, 0, 0, 0, 0],
        ..Default::default()
    }
}

fn modifier(player: SpellCostPlayer, change: GenericCostChange) -> StaticAbility {
    StaticAbility::ModifySpellCost { player, change }
}

fn artifact(rules: impl IntoIterator<Item = StaticAbility>, funding: bool) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: funding.then_some(ManaAbility {
            choices: vec![Mana::Colorless],
            amount: 1,
            cost: ManaActivationCost::TapSacrifice,
            damage_controller: 0,
        }),
        enter_triggers: vec![],
        ability: None,
        static_abilities: rules.into_iter().collect(),
    }
}

fn setup(objects: &[(&str, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20; 2],
        objects: objects
            .iter()
            .map(|&(card, zone)| SetupObject {
                card: card.into(),
                owner: A,
                zone,
            })
            .collect(),
    }
}

fn use_mana(source: u64, mana: Mana) -> ManaUse {
    ManaUse {
        source: Id(source),
        mana,
    }
}

fn staged(action: Action, abilities: &[ManaUse]) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: abilities.to_vec(),
    }
}

fn replay(
    method: &str,
    defs: &Definitions,
    setup: Setup,
    decisions: Vec<Decision>,
    stack_size: usize,
) -> rules::Recording {
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: method.into(),
        source: Source {
            engine: "project-original".into(),
            revision: "M07 fixed generic cost modifiers v1".into(),
            file: "crates/mtg-replay/tests/m07_cost_modifiers.rs".into(),
            method: method.into(),
            license: "project".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life: [20; 2],
            stack_size,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
        decisions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    let bytes = serde_json::to_vec_pretty(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    if let Some(root) = std::env::var_os("M07_EVIDENCE_DIR") {
        let root = std::path::PathBuf::from(root);
        std::fs::write(root.join(format!("{method}.json")), bytes).unwrap();
        std::fs::write(
            root.join(format!("{method}-definitions.json")),
            serde_json::to_vec_pretty(defs).unwrap(),
        )
        .unwrap();
    }
    recording
}

#[test]
fn alternative_and_name_tax_lock_before_sacrificing_the_discount_source() {
    use GenericCostChange::{Increase, IncreaseRequired, Reduce};
    use SpellCostPlayer::{Any, Controller, Opponent};

    let mut defs = Definitions::from([
        (
            "Calibration Key".into(),
            artifact(
                [
                    modifier(Any, Increase(2)),
                    modifier(Opponent, Increase(1)),
                    StaticAbility::NamedCardRules {
                        spell_tax: 2,
                        disable_nonmana: false,
                    },
                ],
                false,
            ),
        ),
        (
            "Slipstream Dial".into(),
            artifact(
                [
                    modifier(Controller, Reduce(2)),
                    modifier(
                        Controller,
                        IncreaseRequired {
                            mana: Mana::Blue,
                            amount: 1,
                        },
                    ),
                    modifier(
                        Controller,
                        IncreaseRequired {
                            mana: Mana::Colorless,
                            amount: 1,
                        },
                    ),
                ],
                true,
            ),
        ),
        (
            "Derelict Gauge".into(),
            artifact([modifier(Any, Increase(99))], false),
        ),
        (
            "Silt Terrace".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        (
            "Copper Seam".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Red],
                    amount: 4,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        ),
        (
            "Anchor Well".into(),
            Definition::BasicLand {
                mana: Mana::Colorless,
            },
        ),
        (
            "Surge Vent".into(),
            Definition::AlternativeInstant {
                cost: mana(1, 3),
                effect: Effect::Damage { amount: 1 },
                alternative: AlternativeCost::ReturnLand {
                    land_type: BasicLandType::Island,
                },
            },
        ),
    ]);
    defs.set_nameable_cards(["Surge Vent".to_owned()]);
    let setup = setup(&[
        ("Calibration Key", Zone::Hand),
        ("Slipstream Dial", Zone::Battlefield),
        ("Silt Terrace", Zone::Battlefield),
        ("Surge Vent", Zone::Hand),
        ("Derelict Gauge", Zone::Graveyard),
        ("Copper Seam", Zone::Battlefield),
        ("Silt Terrace", Zone::Battlefield),
        ("Anchor Well", Zone::Battlefield),
    ]);
    let mut decisions = vec![
        Decision {
            actor: A,
            action: staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 1, 0, 0, 0, 1],
                },
                &[use_mana(7, Mana::Blue), use_mana(8, Mana::Colorless)],
            ),
        },
        Decision {
            actor: A,
            action: Action::Pass,
        },
        Decision {
            actor: B,
            action: Action::Pass,
        },
        Decision {
            actor: A,
            action: Action::Resolve {
                choice: ResolutionChoice::NameCard {
                    name: "Surge Vent".into(),
                },
            },
        },
    ];
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    for decision in &decisions {
        game.act(decision.actor, &decision.action).unwrap();
    }
    let taxed = |generic, base_blue: u16| {
        let mut cost = mana(generic, base_blue + 1);
        cost.required[Mana::Colorless.index()] = 1;
        cost
    };
    for (viewer, expected) in [(A, taxed(3, 3)), (B, mana(6, 3))] {
        let view = game.observe(viewer);
        assert_eq!(
            view.spell_cost_modifiers.spell_cost(
                "Surge Vent",
                &mana(1, 3),
                &view.named_card_restrictions,
            ),
            Ok(expected),
        );
    }
    let alternate = Action::CastAlternative {
        spell: Id(4),
        target: Target::Player(B),
        alternative: AlternativePayment::ReturnLand { land: Id(3) },
    };
    let cast = |payment| alternate.clone().with_mana_allocation(payment).unwrap();
    let before = game.snapshot().clone();
    let abilities = [
        use_mana(2, Mana::Colorless),
        use_mana(3, Mana::Blue),
        use_mana(6, Mana::Red),
    ];
    let draft = game.mana_payment_prompt(A, &alternate, &abilities).unwrap();
    assert_eq!(draft.cost, taxed(2, 0));
    assert_eq!(draft.available, [0, 1, 0, 4, 0, 1]);
    assert_eq!(
        game.mana_payment_prompt(A, &cast(BLUE), &abilities),
        Ok(draft.clone())
    );
    assert_eq!(game.snapshot(), &before);

    assert_eq!(
        game.act(A, &staged(cast([0, 0, 0, 4, 0, 0]), &abilities)),
        Err(Error::Payment)
    );
    assert_eq!(game.snapshot(), &before);
    let reused = [abilities[0], abilities[0]];
    assert_eq!(
        game.mana_payment_prompt(A, &cast(NONE), &reused),
        Err(Error::IllegalObject)
    );
    assert_eq!(
        game.act(A, &staged(cast(draft.available), &reused)),
        Err(Error::IllegalObject)
    );
    assert_eq!(game.snapshot(), &before);

    let action = staged(cast([0, 1, 0, 2, 0, 1]), &abilities);
    game.act(A, &action).unwrap();
    let view = game.observe(A);
    assert_eq!(view.mana[A.index()], [0, 0, 0, 2, 0, 0]);
    assert_eq!(view.state.own_hand[0].card, "Silt Terrace");
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.zone == Zone::Graveyard && o.card == "Slipstream Dial")
    );
    assert_eq!(
        view.spell_cost_modifiers.spell_cost(
            "Surge Vent",
            &ManaCost::default(),
            &view.named_card_restrictions,
        ),
        Ok(mana(4, 0))
    );

    decisions.push(Decision {
        actor: A,
        action: action.clone(),
    });
    let recording = replay(
        "alternative_and_name_tax_lock_before_sacrificing_the_discount_source",
        &defs,
        setup,
        decisions,
        1,
    );
    assert_eq!(recording.case.decisions.last().unwrap().action, action);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations[A.index()],
        view
    );
    let mut stale = recording.clone();
    stale.engine_source_hash.clear();
    assert!(
        rules::verify(&stale, &defs)
            .unwrap_err()
            .contains("engine source")
    );
    let mut invalid = recording;
    let Action::PayWithManaAbilities { abilities, .. } =
        &mut invalid.case.decisions.last_mut().unwrap().action
    else {
        panic!("missing recorded funding choices");
    };
    abilities[1].source = abilities[0].source;
    assert!(rules::verify(&invalid, &defs).is_err());
}

#[test]
fn replicate_applies_the_reduction_to_the_announcement_once() {
    use GenericCostChange::{Increase, IncreaseRequired, Reduce};
    use SpellCostPlayer::{Any, Controller};

    let defs = Definitions::from([
        (
            "Echo Chamber".into(),
            artifact([modifier(Controller, Reduce(4))], false),
        ),
        (
            "Load Meter".into(),
            artifact(
                [
                    modifier(Any, Increase(1)),
                    modifier(
                        Any,
                        IncreaseRequired {
                            mana: Mana::Blue,
                            amount: 1,
                        },
                    ),
                    modifier(
                        Any,
                        IncreaseRequired {
                            mana: Mana::Colorless,
                            amount: 1,
                        },
                    ),
                ],
                false,
            ),
        ),
        (
            "Rainline".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        (
            "Colorless Array".into(),
            Definition::BasicLand {
                mana: Mana::Colorless,
            },
        ),
        (
            "Chorus Signal".into(),
            Definition::ReplicateSpell {
                cost: mana(1, 1),
                timing: SpellTiming::Instant,
                effect: Effect::Damage { amount: 1 },
                replicate: mana(2, 0),
            },
        ),
    ]);
    let setup = setup(&[
        ("Echo Chamber", Zone::Battlefield),
        ("Load Meter", Zone::Battlefield),
        ("Chorus Signal", Zone::Hand),
        ("Rainline", Zone::Battlefield),
        ("Rainline", Zone::Battlefield),
        ("Rainline", Zone::Battlefield),
        ("Rainline", Zone::Battlefield),
        ("Colorless Array", Zone::Battlefield),
    ]);
    let run = || Game::with_turns(&defs, &setup).unwrap();
    let mut engine = run();
    let mut pooled = run();
    let abilities = [
        use_mana(4, Mana::Blue),
        use_mana(5, Mana::Blue),
        use_mana(6, Mana::Blue),
        use_mana(7, Mana::Blue),
        use_mana(8, Mana::Colorless),
    ];
    for ability in abilities {
        pooled
            .act(
                A,
                &Action::TapLand {
                    source: ability.source,
                    mana: ability.mana,
                },
            )
            .unwrap();
    }
    let pooled_prompt = pooled.cast_prompt(A, Id(3)).unwrap();
    let replicate = pooled_prompt.replicate.unwrap();
    let taxed = |generic| {
        let mut cost = mana(generic, 2);
        cost.required[Mana::Colorless.index()] = 1;
        cost
    };
    assert_eq!(pooled_prompt.cost, taxed(0));
    assert_eq!(replicate.maximum, 2);
    for (times, generic) in [(0, 0), (1, 0), (2, 2), (3, 4)] {
        let announce = Action::CastReplicate {
            spell: Id(3),
            target: Target::Player(B),
            times,
            payment: NONE,
        };
        let staged_prompt = engine
            .mana_payment_prompt(A, &announce, &abilities)
            .unwrap();
        assert_eq!(staged_prompt.cost, taxed(generic));
        assert_eq!(
            replicate.total_cost(&pooled_prompt.cost, times),
            Ok(staged_prompt.cost)
        );
    }
    let cast = Action::CastReplicate {
        spell: Id(3),
        target: Target::Player(B),
        times: 2,
        payment: [0, 4, 0, 0, 0, 1],
    };
    pooled.act(A, &cast).unwrap();
    let action = staged(cast, &abilities);
    engine.act(A, &action).unwrap();
    assert_eq!(pooled.snapshot(), engine.snapshot());
    assert_eq!(engine.observe(A).stack.len(), 2);
    let recording = replay(
        "replicate_applies_the_reduction_to_the_announcement_once",
        &defs,
        setup,
        vec![Decision { actor: A, action }],
        2,
    );
    assert_eq!(
        recording.checkpoints[1].observations[B.index()],
        engine.observe(B)
    );
}
