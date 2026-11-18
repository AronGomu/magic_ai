use super::*;
use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
};

const LAND: &str = "Furnace Conduit";
const TOLL: &str = "Dispatch Toll";
const ARTIFACT: &str = "Obsidian Relay";
const SMALL: &str = "Parchment Sentry";
const LARGE: &str = "Copper Sentry";
const DIRECT: &str = "Ember Signal";
const PHYREXIAN: &str = "Scarlet Gauge";
const ALTERNATIVE: &str = "Relay Recall";
const OWN_TARGET: &str = "Relay Fracture";
const MODAL: &str = "Relay Override";
const DIVIDED: &str = "Splayed Cinders";
const REPLICATE: &str = "Echoing Beacon";
const UNFUNDED: &str = "Azure Signal";

fn red(n: u16) -> [u16; 6] {
    [0, 0, 0, n, 0, 0]
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn definitions() -> Definitions {
    let red_cost = ManaCost {
        required: red(1),
        ..Default::default()
    };
    let damage = Effect::Damage { amount: 1 };
    let instant = |cost| Definition::Instant {
        cost,
        effect: damage.clone(),
    };
    let sentry = |toughness| Definition::Creature {
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 0,
            toughness,
        },
        additional_types: Default::default(),
        abilities: Default::default(),
        keywords: Default::default(),
    };
    let artifact = |static_abilities| Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities,
        ability: None,
    };
    Definitions::from([
        (LAND.into(), Definition::BasicLand { mana: Mana::Red }),
        (SMALL.into(), sentry(1)),
        (LARGE.into(), sentry(2)),
        (ARTIFACT.into(), artifact(Default::default())),
        (
            TOLL.into(),
            artifact(
                [StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Controller,
                    change: GenericCostChange::IncreaseRequired {
                        mana: Mana::Red,
                        amount: 1,
                    },
                }]
                .into(),
            ),
        ),
        (DIRECT.into(), instant(red_cost.clone())),
        (
            UNFUNDED.into(),
            instant(ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            }),
        ),
        (
            PHYREXIAN.into(),
            instant(ManaCost {
                required: red(1),
                phyrexian: [0, 1, 0, 0, 0],
                ..Default::default()
            }),
        ),
        (
            ALTERNATIVE.into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: damage.clone(),
                alternative: AlternativeCost::ReturnLand {
                    land_type: BasicLandType::Mountain,
                },
            },
        ),
        (
            OWN_TARGET.into(),
            Definition::Instant {
                cost: red_cost.clone(),
                effect: Effect::DestroyArtifact,
            },
        ),
        (
            MODAL.into(),
            Definition::ModalSpell {
                cost: red_cost.clone(),
                timing: SpellTiming::Sorcery,
                modes: vec![
                    Effect::CounterIfColor { color: Color::Red },
                    Effect::DestroyArtifact,
                ],
            },
        ),
        (
            DIVIDED.into(),
            Definition::DividedCreatureDamage {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                amount: 4,
                minimum_targets: 2,
                alternative: Some(AlternativeCost::ReturnLand {
                    land_type: BasicLandType::Mountain,
                }),
            },
        ),
        (
            REPLICATE.into(),
            Definition::ReplicateSpell {
                cost: red_cost.clone(),
                timing: SpellTiming::Sorcery,
                effect: damage.clone(),
                replicate: red_cost,
            },
        ),
    ])
}

fn case(card: &str, objects: Vec<SetupObject>) -> rules::Case {
    rules::Case {
        schema: 5,
        flow: rules::Flow::Turns,
        name: format!("m07-bot-{card}"),
        source: rules::Source {
            engine: "project-original".into(),
            revision: "M07 targeted bot".into(),
            file: file!().into(),
            method: "targeted_bot_announcements_through_session_and_replay".into(),
            license: "project".into(),
        },
        setup: Some(Setup {
            active: A,
            life: [20, 3],
            objects,
        }),
        opening: None,
        random_outcomes: vec![],
        decisions: vec![],
        assertions: vec![],
    }
}

fn select(game: &Game<'_>, defs: &Definitions, units: u64) -> (Decision, u64) {
    let mut budget = WorkBudget { remaining: units };
    let result =
        crate::choose_decision(game, &mut GeneralistPolicy::new(defs), &mut budget).unwrap();
    (result, budget.remaining)
}

#[test]
fn targeted_bot_announcements_through_session_and_replay() {
    let defs = definitions();
    for card in [DIRECT, PHYREXIAN, ALTERNATIVE, MODAL, DIVIDED, REPLICATE] {
        let mut objects = vec![
            object(LAND, A, Zone::Battlefield),
            object(SMALL, B, Zone::Battlefield),
            object(LARGE, B, Zone::Battlefield),
            object(card, A, Zone::Hand),
            object(UNFUNDED, B, Zone::Hand),
        ];
        let spell = Id(4);
        let opponent = Target::Player(B);
        let announcement = match card {
            DIRECT => Action::Cast {
                spell,
                target: opponent,
                payment: red(1),
            },
            PHYREXIAN => Action::CastPaid {
                spell,
                target: opponent,
                payment: CastPayment::Phyrexian {
                    life_symbols: [0, 1, 0, 0, 0],
                    payment: red(1),
                },
            },
            ALTERNATIVE => {
                objects.push(object(TOLL, A, Zone::Battlefield));
                Action::CastPaid {
                    spell,
                    target: opponent,
                    payment: CastPayment::AlternativeAndMana {
                        alternative: AlternativePayment::ReturnLand { land: Id(1) },
                        payment: red(1),
                    },
                }
            }
            MODAL => {
                objects.push(object(ARTIFACT, B, Zone::Battlefield));
                Action::CastMode {
                    spell,
                    target: Target::Object(Id(6)),
                    mode: 1,
                    payment: red(1),
                }
            }
            DIVIDED => {
                objects.push(object(TOLL, A, Zone::Battlefield));
                Action::CastDividedDamage {
                    spell,
                    assignments: vec![
                        DamageAllocation {
                            target: Id(2),
                            amount: 2,
                        },
                        DamageAllocation {
                            target: Id(3),
                            amount: 2,
                        },
                    ],
                    payment: CastPayment::AlternativeAndMana {
                        alternative: AlternativePayment::ReturnLand { land: Id(1) },
                        payment: red(1),
                    },
                }
            }
            REPLICATE => {
                objects.extend(std::iter::repeat_n(object(LAND, A, Zone::Battlefield), 2));
                Action::CastReplicate {
                    spell,
                    target: opponent,
                    times: 2,
                    payment: red(3),
                }
            }
            _ => unreachable!(),
        };
        let abilities: Vec<_> = if card == REPLICATE {
            vec![Id(1), Id(6), Id(7)]
        } else {
            vec![Id(1)]
        }
        .into_iter()
        .map(|source| ManaUse {
            source,
            mana: Mana::Red,
        })
        .collect();

        let case = case(card, objects);
        let setup = case.setup.as_ref().unwrap();
        let mut direct = Game::with_turns(&defs, setup).unwrap();
        let initial = direct.snapshot().clone();
        let pooled = direct.priority_prompt(A).unwrap();
        assert!(pooled.spells.is_empty());
        assert!(pooled.modal_spells.is_empty());
        assert!(pooled.divided_damage_spells.is_empty());
        assert_eq!(
            direct.priority_prompt_for_payment(B, true),
            Err(Error::Priority)
        );

        if matches!(card, ALTERNATIVE | DIVIDED) {
            let funding = direct
                .mana_payment_prompt(A, &announcement, &abilities)
                .unwrap();
            assert_eq!(funding.cost.required, red(1));
            assert_eq!(funding.cost.generic, 0);
        }

        let expected = Decision {
            actor: A,
            action: Action::PayWithManaAbilities {
                action: Box::new(announcement.clone()),
                abilities: abilities.clone(),
            },
        };
        let selected = select(&direct, &defs, 10000);
        assert_eq!(selected.0, expected, "{card}");
        assert_eq!(direct.snapshot(), &initial);

        // Change the opponent's hidden card at the same identity and zone.
        // Neither the selected announcement nor the charged work can change.
        let mut perturbed_setup = setup.clone();
        perturbed_setup.objects[4].card = LAND.into();
        let perturbed = Game::with_turns(&defs, &perturbed_setup).unwrap();
        assert_eq!(direct.observe(A), perturbed.observe(A));
        assert_eq!(select(&perturbed, &defs, 10000), selected);

        let forged = Action::PayWithManaAbilities {
            action: Box::new(announcement.with_mana_allocation(red(4)).unwrap()),
            abilities,
        };
        assert_eq!(direct.act(A, &forged), Err(Error::Payment));
        assert_eq!(direct.snapshot(), &initial);

        let config = serde_json::from_value(serde_json::json!({
            "setup": {
                "decks": [{"main": {(LAND): 60}, "sideboard": {}}, {"main": {(LAND): 60}, "sideboard": {}}],
                "first_chooser": A, "seed": 7
            },
            "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
            "max_games": 4, "max_decisions": 100, "work_per_decision": 10000
        }))
        .unwrap();
        let mut session = Session::development(config, &defs, [Control::Bot; 2]).unwrap();
        let game = Game::with_turns(&defs, setup).unwrap();
        session.game = Some(ActiveGame {
            log: GameLog::new(case.clone(), &game).unwrap(),
            game,
            policy: GeneralistPolicy::new(&defs),
        });
        assert!(session.observe(B).unwrap().prompt.is_none());

        direct.act(A, &expected.action).unwrap();
        session.advance().unwrap();
        let after = session.inspect().unwrap();
        for actor in [A, B] {
            assert_eq!(after[actor.index()].revision, 1);
            assert_eq!(
                after[actor.index()].game.as_ref(),
                Some(&direct.observe(actor))
            );
        }
        assert_eq!(direct.observe(A).mana[A.index()], [0; 6]);

        // Finish the prepared game through regular bot decisions. The empty
        // libraries provide a natural terminal result if damage is not lethal.
        let mut policy = GeneralistPolicy::new(&defs);
        while direct.decision_actor().is_some() {
            crate::policy_step(
                &mut direct,
                &mut policy,
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
            session.advance().unwrap();
            assert_eq!(
                session.game.as_ref().unwrap().game.snapshot(),
                direct.snapshot()
            );
        }
        let active = session.game.as_ref().unwrap();
        let recording = active
            .log
            .finish(&active.game, &defs, false, false)
            .unwrap();
        assert_eq!(recording.case.decisions[0], expected);
        assert_eq!(
            recording.checkpoints[1].observations,
            after.map(|frame| frame.game.unwrap())
        );
        let bytes = serde_json::to_vec(&recording).unwrap();
        rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
        let mut tampered = recording;
        tampered.case.decisions[0].action = forged;
        assert!(rules::verify(&tampered, &defs).is_err());
        if let Some(root) = std::env::var_os("M07_TARGETED_BOT_EVIDENCE_DIR") {
            let root = std::path::PathBuf::from(root);
            std::fs::write(root.join(format!("{}.json", case.name)), bytes).unwrap();
            std::fs::write(
                root.join("definitions.json"),
                serde_json::to_vec(&defs).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn targeted_search_retries_and_preserves_pooled_or_budget_fallback() {
    use mtg_policy::{
        controlled::{Choice, Prompt},
        generalist::DecisionPolicy,
    };

    let defs = definitions();
    let setup = case(
        DIRECT,
        vec![
            object(LAND, A, Zone::Battlefield),
            object(ARTIFACT, A, Zone::Battlefield),
            object(OWN_TARGET, A, Zone::Hand),
            object(UNFUNDED, A, Zone::Hand),
            object(DIRECT, A, Zone::Hand),
            object(LAND, A, Zone::Battlefield),
        ],
    )
    .setup
    .unwrap();
    let game = Game::with_turns(&defs, &setup).unwrap();
    let initial = game.snapshot().clone();
    let cast = Action::Cast {
        spell: Id(5),
        target: Target::Player(B),
        payment: red(1),
    };
    let float = Action::TapLand {
        source: Id(1),
        mana: Mana::Red,
    };
    let actor_view = game.observe(A);
    let mut bot = GeneralistPolicy::new(&defs);
    let mut baseline = WorkBudget { remaining: 10000 };
    assert_eq!(
        bot.choose(
            &actor_view,
            Prompt::Priority(&game.priority_prompt(A).unwrap()),
            &mut baseline
        )
        .unwrap(),
        Choice::ManaSource(Id(1))
    );
    assert_eq!(
        bot.choose(
            &actor_view,
            Prompt::Mana(&game.mana_prompt(A, Id(1)).unwrap()),
            &mut baseline
        )
        .unwrap(),
        Choice::Action(float.clone())
    );
    let exact_fallback_budget = 10000 - baseline.remaining;
    assert_eq!(select(&game, &defs, exact_fallback_budget).0.action, float);
    assert_eq!(game.snapshot(), &initial);
    assert_eq!(
        select(&game, &defs, 10000).0.action,
        Action::PayWithManaAbilities {
            action: Box::new(cast.clone()),
            abilities: vec![ManaUse {
                source: Id(1),
                mana: Mana::Red
            }],
        }
    );
    assert_eq!(game.snapshot(), &initial);
    // When only the useless and unfundable choices remain, standalone mana
    // is still the ordinary fallback, with no speculative taps committed.
    let mut rejected_setup = setup.clone();
    rejected_setup.objects.remove(4);
    let rejected = Game::with_turns(&defs, &rejected_setup).unwrap();
    let rejected_initial = rejected.snapshot().clone();
    assert_eq!(select(&rejected, &defs, 10000).0.action, float);
    assert_eq!(rejected.snapshot(), &rejected_initial);

    let mut capped_setup = setup.clone();
    capped_setup.objects.splice(
        3..3,
        std::iter::repeat_n(object(UNFUNDED, A, Zone::Hand), 2),
    );
    let capped = Game::with_turns(&defs, &capped_setup).unwrap();
    assert_eq!(select(&capped, &defs, 10000).0.action, float);

    // Once ordinary priority chooses the payable spell, no additional source
    // is tapped by funding. Remove the own-target-only spell for this check.
    let mut pooled_setup = setup;
    pooled_setup.objects.remove(2);
    let mut game = Game::with_turns(&defs, &pooled_setup).unwrap();
    game.act(A, &float).unwrap();
    assert_eq!(
        select(&game, &defs, 10000).0.action,
        Action::Cast {
            spell: Id(4),
            target: Target::Player(B),
            payment: red(1),
        }
    );
}
