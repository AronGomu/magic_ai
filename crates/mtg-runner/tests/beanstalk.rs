use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

fn setup(objects: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: objects
            .iter()
            .map(|(card, owner, zone)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: *zone,
            })
            .collect(),
    }
}
fn act(g: &mut Game<'_>, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
}
fn resolve(g: &mut Game<'_>) {
    for _ in 0..2 {
        act(g, g.decision_actor().unwrap(), Action::Pass);
    }
}

#[test]
fn ordinary_enchantment_enters_then_draws_even_with_entry_suppression() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs.contains_key("Up the Beanstalk"));
    for suppressor in ["Torpor Orb", "Doorkeeper Thrull"] {
        let mut g = Game::with_turns(
            &defs,
            &setup(&[
                ("Up the Beanstalk", A, Zone::Hand),
                ("Forest", A, Zone::Battlefield),
                ("Forest", A, Zone::Battlefield),
                ("Island", A, Zone::Library),
                (suppressor, B, Zone::Battlefield),
            ]),
        )
        .unwrap();
        for source in [Id(2), Id(3)] {
            act(&mut g, A, Action::TapForMana { source });
        }
        act(
            &mut g,
            A,
            Action::CastSpell {
                spell: Id(1),
                payment: [0, 0, 0, 0, 2, 0],
            },
        );
        assert_eq!(g.observe(A).stack.len(), 1);
        resolve(&mut g);
        assert_eq!(g.observe(A).stack.len(), 1);
        assert!(g.observe(A).state.own_hand.is_empty());
        resolve(&mut g);
        assert_eq!(g.observe(A).state.own_hand.len(), 1);
        assert_eq!(
            defs["Up the Beanstalk"].card_types(),
            [CardType::Enchantment].into()
        );
    }
}

#[test]
fn mana_value_uses_printed_cost_including_colorless_and_wide_sums() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert_eq!(defs["Force of Will"].mana_value(), 5);
    assert_eq!(defs["Force of Negation"].mana_value(), 3);
    assert_eq!(defs["Consign to Memory"].mana_value(), 1);
    assert_eq!(defs["Up the Beanstalk"].mana_value(), 2);
    assert_eq!(defs["Forest"].mana_value(), 0);
    let card = Definition::Enchantment {
        static_abilities: Default::default(),
        cost: ManaCost {
            hybrid: [0; 10],
            phyrexian: [0; 5],
            required: [u16::MAX; 6],
            generic: u16::MAX,
            any_color: false,
        },
        enter_triggers: vec![],
        cast_triggers: vec![],
    };
    assert_eq!(card.mana_value(), 7 * u32::from(u16::MAX));
    assert_eq!(card.colors().len(), 5);
}

#[test]
fn cast_threshold_and_current_controller_determine_trigger_not_spell_type() {
    for creature in [false, true] {
        for generic in [0, 4, 5, 6] {
            for bean_controller in [A, B] {
                let mut defs = mtg_cards::turn_scenario_definitions();
                let cost = ManaCost {
                    any_color: false,
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic,
                };
                // Synthetic cost-boundary fixtures exercise both cast paths;
                // no extra real card is certified by these definitions.
                defs.insert(
                    "Threshold fixture".into(),
                    if creature {
                        Definition::Creature {
                            additional_types: Default::default(),
                            cost,
                            stats: Stats::Fixed {
                                power: 1,
                                toughness: 1,
                            },
                            keywords: Default::default(),
                            abilities: Default::default(),
                        }
                    } else {
                        Definition::Spell {
                            cost,
                            timing: SpellTiming::Sorcery,
                            instructions: vec![],
                        }
                    },
                );
                let mut objects = vec![
                    ("Threshold fixture", A, Zone::Hand),
                    ("Up the Beanstalk", bean_controller, Zone::Battlefield),
                    ("Island", bean_controller, Zone::Library),
                ];
                for _ in 0..generic {
                    objects.push(("Forest", A, Zone::Battlefield));
                }
                let mut g = Game::with_turns(&defs, &setup(&objects)).unwrap();
                for n in 0..generic {
                    act(
                        &mut g,
                        A,
                        Action::TapForMana {
                            source: Id(4 + u64::from(n)),
                        },
                    );
                }
                let payment = [0, 0, 0, 0, generic, 0];
                let action = if creature {
                    Action::CastCreature {
                        spell: Id(1),
                        payment,
                    }
                } else {
                    Action::CastSpell {
                        spell: Id(1),
                        payment,
                    }
                };
                act(&mut g, A, action);
                let triggers = usize::from(generic >= 5 && bean_controller == A);
                assert_eq!(g.observe(A).stack.len(), 1 + triggers);
                if triggers > 0 {
                    resolve(&mut g);
                    assert_eq!(g.observe(A).state.own_hand.len(), 1);
                    assert_eq!(g.observe(A).stack.len(), 1);
                }
                resolve(&mut g);
                assert!(g.observe(A).stack.is_empty());
            }
        }
    }
}

#[test]
fn alternate_force_triggers_before_countering_but_negation_does_not() {
    for (card, expected) in [("Force of Will", true), ("Force of Negation", false)] {
        let defs = mtg_cards::turn_scenario_definitions();
        let mut g = Game::with_turns(
            &defs,
            &setup(&[
                ("Mountain", A, Zone::Battlefield),
                ("Lightning Bolt", A, Zone::Hand),
                (card, B, Zone::Hand),
                ("Brainstorm", B, Zone::Hand),
                ("Up the Beanstalk", B, Zone::Battlefield),
                ("Island", B, Zone::Library),
            ]),
        )
        .unwrap();
        act(&mut g, A, Action::TapForMana { source: Id(1) });
        act(
            &mut g,
            A,
            Action::Cast {
                spell: Id(2),
                target: Target::Player(B),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        act(&mut g, A, Action::Pass);
        let before = g.snapshot().clone();
        assert!(
            g.act(
                B,
                &Action::CastAlternative {
                    spell: Id(3),
                    target: Target::Object(Id(999)),
                    alternative: AlternativePayment::ExileCard { card: Id(4) }
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
        act(
            &mut g,
            B,
            Action::CastAlternative {
                spell: Id(3),
                target: Target::Object(Id(7)),
                alternative: AlternativePayment::ExileCard { card: Id(4) },
            },
        );
        assert_eq!(g.observe(A).stack.len(), if expected { 3 } else { 2 });
        if expected {
            resolve(&mut g);
            assert_eq!(g.observe(A).stack.len(), 2);
            assert_eq!(g.observe(B).state.own_hand.len(), 1);
        }
        resolve(&mut g);
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(g.observe(B).state.own_hand.len(), usize::from(expected));
    }
}

#[test]
fn additional_replicate_payments_and_stack_copies_do_not_trigger_beanstalk() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    let mut case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/replicate/consignTwoCopies.json"
    ))
    .unwrap();
    let old_count = case.setup.as_ref().unwrap().objects.len() as u32;
    case.setup.as_mut().unwrap().objects.push(SetupObject {
        card: "Up the Beanstalk".into(),
        owner: A,
        zone: Zone::Battlefield,
    });
    // Initial setup IDs are stable; generated identities shift by the appended permanent.
    let mut json = serde_json::to_value(&case).unwrap();
    fn shift(v: &mut serde_json::Value, old: u32) {
        match v {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    if ["Object", "spell", "source"].contains(&k.as_str())
                        && v.as_u64().is_some_and(|id| id > u64::from(old))
                    {
                        *v = serde_json::json!(v.as_u64().unwrap() + 1);
                    } else {
                        shift(v, old);
                    }
                }
            }
            serde_json::Value::Array(v) => {
                for x in v {
                    shift(x, old);
                }
            }
            _ => (),
        }
    }
    shift(&mut json["decisions"], old_count);
    case = serde_json::from_value(json).unwrap();
    let record = rules::execute(&case, &defs).unwrap();
    rules::verify(&record, &defs).unwrap();
    assert!(
        record.checkpoints.last().unwrap().observations[0]
            .stack
            .is_empty()
    );
}

#[test]
fn shared_beanstalk_scenarios_replay_and_reject_tampered_draws() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    for source in [
        include_str!("../../../fixtures/beanstalk/beanEntry.json"),
        include_str!("../../../fixtures/beanstalk/beanEntryOrb.json"),
        include_str!("../../../fixtures/beanstalk/beanEntryThrull.json"),
        include_str!("../../../fixtures/beanstalk/beanForceAlternate.json"),
        include_str!("../../../fixtures/beanstalk/beanForcePaid.json"),
        include_str!("../../../fixtures/beanstalk/beanMultipleForce.json"),
        include_str!("../../../fixtures/beanstalk/beanNegationAlternate.json"),
        include_str!("../../../fixtures/beanstalk/beanOpponentForce.json"),
    ] {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        let mut changed = record.clone();
        changed.checkpoints.last_mut().unwrap().observations[0]
            .state
            .library_sizes[0] += 1;
        assert!(rules::verify(&changed, &defs).is_err());
        changed = record;
        changed.schema = 24;
        assert!(rules::verify(&changed, &defs).is_err());
    }
}

#[test]
fn policy_funds_ordinary_enchantment_and_timing_rejects_opponent_cast_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Up the Beanstalk", A, Zone::Hand),
            ("Forest", A, Zone::Battlefield),
            ("Forest", A, Zone::Battlefield),
            ("Island", A, Zone::Library),
            ("Up the Beanstalk", B, Zone::Hand),
            ("Forest", B, Zone::Battlefield),
            ("Forest", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    let mut policy = mtg_policy::controlled::ControlledPolicy::new(&defs);
    for _ in 0..3 {
        mtg_runner::policy_step(
            &mut g,
            &mut policy,
            &mut mtg_policy::WorkBudget { remaining: 10000 },
        )
        .unwrap();
    }
    assert_eq!(g.observe(A).stack.len(), 1);
    act(&mut g, A, Action::Pass);
    for source in [Id(6), Id(7)] {
        act(&mut g, B, Action::TapForMana { source });
    }
    assert!(g.spell_cast_prompt(B, Id(5)).is_err());
    let before = g.snapshot().clone();
    assert!(
        g.act(
            B,
            &Action::CastSpell {
                spell: Id(5),
                payment: [0, 0, 0, 0, 2, 0]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn queued_draw_survives_source_removal_or_countering_the_triggering_spell() {
    for remove_source in [false, true] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        defs.insert(
            "Response fixture".into(),
            Definition::TargetedSpell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                effect: if remove_source {
                    Effect::ReturnNonlandPermanentAndDrawIfControlled
                } else {
                    Effect::Counter
                },
            },
        );
        let mut g = Game::with_turns(
            &defs,
            &setup(&[
                ("Mountain", A, Zone::Battlefield),
                ("Lightning Bolt", A, Zone::Hand),
                ("Force of Will", B, Zone::Hand),
                ("Brainstorm", B, Zone::Hand),
                ("Up the Beanstalk", B, Zone::Battlefield),
                ("Island", B, Zone::Library),
                ("Response fixture", A, Zone::Hand),
            ]),
        )
        .unwrap();
        act(&mut g, A, Action::TapForMana { source: Id(1) });
        act(
            &mut g,
            A,
            Action::Cast {
                spell: Id(2),
                target: Target::Player(B),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        act(&mut g, A, Action::Pass);
        act(
            &mut g,
            B,
            Action::CastAlternative {
                spell: Id(3),
                target: Target::Object(Id(8)),
                alternative: AlternativePayment::ExileCard { card: Id(4) },
            },
        );
        act(&mut g, B, Action::Pass);
        act(
            &mut g,
            A,
            Action::Cast {
                spell: Id(7),
                target: Target::Object(Id(if remove_source { 5 } else { 10 })),
                payment: [0; 6],
            },
        );
        resolve(&mut g);
        resolve(&mut g);
        assert_eq!(
            g.observe(B).state.own_hand.len(),
            if remove_source { 2 } else { 1 }
        );
        resolve(&mut g);
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(
            g.observe(A).state.life,
            [20, if remove_source { 19 } else { 16 }]
        );
    }
}

#[test]
fn five_mana_paid_for_consign_and_its_four_copies_still_do_not_trigger() {
    use mtg_replay::rules::Case;
    let defs = mtg_cards::turn_scenario_definitions();
    let mut case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/replicate/consignTwoCopies.json"
    ))
    .unwrap();
    let objects = &mut case.setup.as_mut().unwrap().objects;
    for card in ["Up the Beanstalk", "Forest", "Forest"] {
        objects.push(SetupObject {
            card: card.into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
    for d in &case.decisions[..5] {
        act(&mut g, d.actor, d.action.clone());
    }
    for source in [Id(8), Id(9)] {
        act(&mut g, A, Action::TapForMana { source });
    }
    act(
        &mut g,
        A,
        Action::CastReplicate {
            spell: Id(3),
            target: Target::Object(Id(10)),
            times: 4,
            payment: [0, 1, 0, 1, 3, 0],
        },
    );
    // Bauble, Channeler trigger, Consign, replicate trigger; no Beanstalk draw.
    assert_eq!(g.observe(A).stack.len(), 4);
    assert!(g.trigger_prompt(A).unwrap().is_none());
    resolve(&mut g);
    for _ in 0..4 {
        act(
            &mut g,
            A,
            Action::Resolve {
                choice: ResolutionChoice::CopyTarget { target: None },
            },
        );
    }
    assert_eq!(g.observe(A).stack.len(), 7);
    assert_eq!(g.observe(A).turn.as_ref().unwrap().spells_cast, [1, 1]);
    assert!(g.trigger_prompt(A).unwrap().is_none());
}
