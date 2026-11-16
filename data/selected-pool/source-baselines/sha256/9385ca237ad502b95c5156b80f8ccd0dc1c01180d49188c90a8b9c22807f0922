use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

fn setup(extra: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Disruptor Flute", A, Zone::Hand),
            ("Ancient Tomb", A, Zone::Battlefield),
        ]
        .into_iter()
        .chain(extra.iter().copied())
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}
fn act(g: &mut Game<'_>, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
}
fn resolve(g: &mut Game<'_>) {
    let actor = g.observe(A).state.priority;
    act(g, actor, Action::Pass);
    act(g, actor.opponent(), Action::Pass);
}
fn tap(g: &mut Game<'_>, actor: Player, source: Id, mana: Mana) {
    act(g, actor, Action::TapLand { source, mana });
}
fn id(g: &Game<'_>, actor: Player, name: &str, zone: Zone) -> Id {
    let v = g.observe(actor);
    v.state
        .public_objects
        .iter()
        .chain(v.state.own_hand.iter())
        .find(|o| o.card == name && o.zone == zone && o.owner == actor)
        .unwrap()
        .id
}
fn cast_flute(g: &mut Game<'_>) {
    tap(g, A, Id(2), Mana::Colorless);
    act(
        g,
        A,
        Action::CastSpell {
            spell: Id(1),
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    resolve(g);
}
fn name(g: &mut Game<'_>, name: &str) {
    act(
        g,
        A,
        Action::Resolve {
            choice: ResolutionChoice::NameCard { name: name.into() },
        },
    );
}
fn flute(g: &mut Game<'_>, card: &str) {
    cast_flute(g);
    name(g, card);
}
fn reject(g: &mut Game<'_>, actor: Player, action: Action) {
    let before = g.snapshot().clone();
    assert!(g.act(actor, &action).is_err());
    assert_eq!(g.snapshot(), &before);
}
fn payment(cost: &ManaCost, mut pool: [u16; 6]) -> [u16; 6] {
    let mut pay = cost.required;
    for i in 0..6 {
        pool[i] = pool[i].checked_sub(pay[i]).unwrap();
    }
    let mut generic = cost.generic;
    for i in 0..6 {
        let n = pool[i].min(generic);
        pay[i] += n;
        generic -= n;
    }
    assert_eq!(generic, 0);
    pay
}

#[test]
fn naming_is_mandatory_public_atomic_and_independent_of_playable_support() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs.can_name_card("Black Lotus"));
    assert!(!defs.contains_key("Black Lotus"));
    assert!(defs.can_name_card("Fire"));
    assert!(!defs.can_name_card("Fire // Ice"));
    for suppressor in [None, Some("Torpor Orb"), Some("Doorkeeper Thrull")] {
        let extra = suppressor
            .map(|s| vec![(s, B, Zone::Battlefield)])
            .unwrap_or_default();
        let mut g = Game::with_turns(&defs, &setup(&extra)).unwrap();
        cast_flute(&mut g);
        let source = id(&g, A, "Disruptor Flute", Zone::Stack);
        assert!(
            matches!(g.resolution_prompt(A).unwrap(),Some(ResolutionPrompt::NameCard {actor:A,source:s}) if s==source)
        );
        assert!(g.observe(A).named_card_restrictions.is_empty());
        for (actor, action) in [
            (A, Action::Pass),
            (
                B,
                Action::Resolve {
                    choice: ResolutionChoice::NameCard {
                        name: "Island".into(),
                    },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::NameCard {
                        name: "not a real card".into(),
                    },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::NameCard {
                        name: "Fire // Ice".into(),
                    },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::NameCard {
                        name: "Monk Token".into(),
                    },
                },
            ),
        ] {
            reject(&mut g, actor, action);
        }
        name(&mut g, "Black Lotus");
        for actor in [A, B] {
            let view = g.observe(actor);
            assert!(view.stack.is_empty());
            let rules = &view.named_card_restrictions;
            assert_eq!(rules.len(), 1);
            assert_eq!(rules[0].name, "Black Lotus");
            assert_eq!(rules[0].spell_tax, 3);
            let flute = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Disruptor Flute")
                .unwrap();
            assert_eq!(flute.zone, Zone::Battlefield);
            assert_eq!(flute.chosen_name.as_deref(), Some("Black Lotus"));
            assert_ne!(flute.id, source);
        }
    }
}

#[test]
fn flash_works_on_opponents_turn_and_does_not_reprice_spells_already_on_stack() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup(&[
        ("Lightning Bolt", B, Zone::Hand),
        ("Mountain", B, Zone::Battlefield),
    ]);
    input.active = B;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    tap(&mut g, B, Id(4), Mana::Red);
    act(
        &mut g,
        B,
        Action::Cast {
            spell: Id(3),
            target: Target::Player(A),
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(&mut g, B, Action::Pass);
    flute(&mut g, "Lightning Bolt");
    assert_eq!(g.observe(A).stack.len(), 1);
    resolve(&mut g);
    assert_eq!(g.observe(A).state.life, [15, 20]);
}

#[test]
fn tax_applies_to_both_players_and_stacks_without_changing_mana_value() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup(&[
        ("Disruptor Flute", A, Zone::Hand),
        ("Ancient Tomb", A, Zone::Battlefield),
    ]);
    for player in [A, B] {
        input.objects.push(SetupObject {
            card: "Lightning Bolt".into(),
            owner: player,
            zone: Zone::Hand,
        });
        for _ in 0..7 {
            input.objects.push(SetupObject {
                card: "Mountain".into(),
                owner: player,
                zone: Zone::Battlefield,
            });
        }
    }
    let mut g = Game::with_turns(&defs, &input).unwrap();
    flute(&mut g, "Lightning Bolt");
    tap(&mut g, A, Id(4), Mana::Colorless);
    act(
        &mut g,
        A,
        Action::CastSpell {
            spell: Id(3),
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    resolve(&mut g);
    name(&mut g, "Lightning Bolt");
    assert_eq!(defs["Lightning Bolt"].mana_value(), 1);
    for actor in [A, B] {
        if g.observe(actor).state.priority != actor {
            act(&mut g, actor.opponent(), Action::Pass);
        }
        let lands: Vec<_> = g
            .observe(actor)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == actor && o.card == "Mountain")
            .map(|o| o.id)
            .collect();
        for land in lands {
            tap(&mut g, actor, land, Mana::Red);
        }
        let spell = id(&g, actor, "Lightning Bolt", Zone::Hand);
        let prompt = g.cast_prompt(actor, spell).unwrap();
        assert_eq!(prompt.cost.generic, 6);
        reject(
            &mut g,
            actor,
            Action::Cast {
                spell,
                target: Target::Player(actor.opponent()),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        act(
            &mut g,
            actor,
            Action::Cast {
                spell,
                target: Target::Player(actor.opponent()),
                payment: [0, 0, 0, 7, 0, 0],
            },
        );
        resolve(&mut g);
    }
}

#[test]
fn all_casting_routes_validate_the_tax_and_prompts_report_the_same_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in [
        "Lightning Bolt",
        "Pyroblast",
        "Ponder",
        "Isamaru, Hound of Konda",
        "Lotus Petal",
        "Up the Beanstalk",
        "Pyrokinesis",
        "Disruptor Flute",
    ] {
        let mut input = setup(&[
            (card, A, Zone::Hand),
            ("Doorkeeper Thrull", B, Zone::Battlefield),
        ]);
        for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            for _ in 0..10 {
                input.objects.push(SetupObject {
                    card: land.into(),
                    owner: A,
                    zone: Zone::Battlefield,
                });
            }
        }
        let mut g = Game::with_turns(&defs, &input).unwrap();
        flute(&mut g, card);
        let sources: Vec<_> = g
            .observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == A && !o.tapped)
            .map(|o| o.id)
            .collect();
        for source in sources {
            if let Ok(p) = g.mana_prompt(A, source) {
                tap(&mut g, A, source, p.choices[0]);
            }
        }
        let base = defs[card].mana_cost().unwrap();
        let expected =
            spell_cost_with_restrictions(card, base, &g.observe(A).named_card_restrictions)
                .unwrap();
        let pool = g.observe(A).mana[0];
        let paid = payment(&expected, pool);
        let underpaid = payment(base, pool);
        let spell = Id(3);
        let action = match &defs[card] {
            Definition::Instant { .. } | Definition::TargetedSpell { .. } => {
                assert_eq!(g.cast_prompt(A, spell).unwrap().cost, expected);
                Action::Cast {
                    spell,
                    target: Target::Player(B),
                    payment: paid,
                }
            }
            Definition::ModalSpell { .. } => {
                let mode = g.modal_prompt(A, spell).unwrap().modes[0].index;
                let p = g.mode_cast_prompt(A, spell, mode).unwrap();
                assert_eq!(p.cost, expected);
                Action::CastMode {
                    spell,
                    mode,
                    target: p.targets[0],
                    payment: paid,
                }
            }
            Definition::Creature { .. } => {
                assert_eq!(g.creature_cast_prompt(A, spell).unwrap().cost, expected);
                Action::CastCreature {
                    spell,
                    payment: paid,
                }
            }
            Definition::DividedCreatureDamage { .. } => {
                let p = g.divided_damage_prompt(A, spell).unwrap();
                assert_eq!(p.cost, expected);
                Action::CastDividedDamage {
                    spell,
                    assignments: vec![DamageAllocation {
                        target: Id(4),
                        amount: p.total_damage,
                    }],
                    payment: CastPayment::Mana(paid),
                }
            }
            _ => {
                assert_eq!(g.spell_cast_prompt(A, spell).unwrap().cost, expected);
                Action::CastSpell {
                    spell,
                    payment: paid,
                }
            }
        };
        let mut bad = action.clone();
        match &mut bad {
            Action::Cast { payment, .. }
            | Action::CastMode { payment, .. }
            | Action::CastCreature { payment, .. }
            | Action::CastSpell { payment, .. } => *payment = underpaid,
            Action::CastDividedDamage { payment, .. } => *payment = CastPayment::Mana(underpaid),
            _ => unreachable!(),
        };
        reject(&mut g, A, bad);
        act(&mut g, A, action);
        assert_eq!(
            g.observe(A).mana[0].iter().sum::<u16>(),
            pool.iter().sum::<u16>() - paid.iter().sum::<u16>()
        );
    }
}

#[test]
fn nonmana_sources_are_disabled_but_mana_abilities_remain_legal() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in [
        "Wasteland",
        "Flooded Strand",
        "Mishra's Bauble",
        "Stormchaser's Talent",
        "Cori-Steel Cutter",
        "Lotus Petal",
        "Ancient Tomb",
        "Volcanic Island",
    ] {
        if !defs.contains_key(card) {
            panic!("missing test card {card}");
        }
        let mut input = setup(&[
            (card, A, Zone::Battlefield),
            ("Volcanic Island", B, Zone::Battlefield),
            ("Isamaru, Hound of Konda", A, Zone::Battlefield),
        ]);
        for land in [
            "Island", "Island", "Island", "Island", "Island", "Mountain", "Mountain",
        ] {
            input.objects.push(SetupObject {
                card: land.into(),
                owner: A,
                zone: Zone::Battlefield,
            });
        }
        let mut g = Game::with_turns(&defs, &input).unwrap();
        flute(&mut g, card);
        for source in 6..=12 {
            let p = g.mana_prompt(A, Id(source)).unwrap();
            tap(&mut g, A, Id(source), p.choices[0]);
        }
        match &defs[card] {
            Definition::FetchLand { .. } => {
                assert!(!g.priority_prompt(A).unwrap().fetch_sources.contains(&Id(3)));
                reject(&mut g, A, Action::ActivateFetch { source: Id(3) });
            }
            Definition::ActivatedLand { .. } => {
                assert!(g.activation_prompt(A, Id(3)).is_err());
                reject(
                    &mut g,
                    A,
                    Action::ActivateLand {
                        source: Id(3),
                        target: Target::Object(Id(4)),
                    },
                );
            }
            Definition::Artifact {
                ability: Some(_), ..
            } => {
                assert!(g.artifact_activation_prompt(A, Id(3)).is_err());
                reject(
                    &mut g,
                    A,
                    Action::ActivateArtifact {
                        source: Id(3),
                        target: B,
                    },
                );
            }
            Definition::Class { .. } => {
                assert!(g.class_level_prompt(A, Id(3)).is_err());
                reject(
                    &mut g,
                    A,
                    Action::GainClassLevel {
                        source: Id(3),
                        payment: [0, 4, 0, 0, 0, 0],
                    },
                );
            }
            Definition::Equipment { .. } => {
                assert!(g.equip_prompt(A, Id(3)).is_err());
                reject(
                    &mut g,
                    A,
                    Action::Equip {
                        source: Id(3),
                        target: Id(5),
                        payment: [0, 1, 0, 1, 0, 0],
                    },
                );
            }
            _ => {
                let p = g.mana_prompt(A, Id(3)).unwrap();
                tap(&mut g, A, Id(3), p.choices[0]);
                assert_eq!(g.observe(A).mana[0].iter().sum::<u16>(), 7 + p.amount);
            }
        }
    }
}

#[test]
fn alternative_counter_costs_pay_the_tax_in_addition_to_life_exile_or_return() {
    let defs = mtg_cards::turn_scenario_definitions();
    for counter in ["Force of Will", "Force of Negation", "Daze"] {
        let mut input = setup(&[
            (counter, A, Zone::Hand),
            ("Ponder", A, Zone::Hand),
            ("Island", A, Zone::Battlefield),
            ("Mountain", A, Zone::Battlefield),
            ("Mountain", A, Zone::Battlefield),
            ("Lightning Bolt", B, Zone::Hand),
            ("Mountain", B, Zone::Battlefield),
        ]);
        input.active = B;
        let mut g = Game::with_turns(&defs, &input).unwrap();
        act(&mut g, B, Action::Pass);
        flute(&mut g, counter);
        tap(&mut g, B, Id(9), Mana::Red);
        act(
            &mut g,
            B,
            Action::Cast {
                spell: Id(8),
                target: Target::Player(A),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        act(&mut g, B, Action::Pass);
        let target = Target::Object(g.observe(A).stack[0].object);
        assert!(g.cast_prompt(A, Id(3)).is_err());
        tap(&mut g, A, Id(5), Mana::Blue);
        tap(&mut g, A, Id(6), Mana::Red);
        tap(&mut g, A, Id(7), Mana::Red);
        let p = g.cast_prompt(A, Id(3)).unwrap();
        assert_eq!(p.alternative_mana.generic, 3);
        assert!(p.alternative.is_some());
        let alternative = if counter == "Daze" {
            AlternativePayment::ReturnLand { land: Id(5) }
        } else {
            AlternativePayment::ExileCard { card: Id(4) }
        };
        reject(
            &mut g,
            A,
            Action::CastAlternative {
                spell: Id(3),
                target,
                alternative: alternative.clone(),
            },
        );
        reject(
            &mut g,
            A,
            Action::CastPaid {
                spell: Id(3),
                target,
                payment: CastPayment::AlternativeAndMana {
                    alternative: alternative.clone(),
                    payment: [0, 0, 0, 2, 0, 0],
                },
            },
        );
        act(
            &mut g,
            A,
            Action::CastPaid {
                spell: Id(3),
                target,
                payment: CastPayment::AlternativeAndMana {
                    alternative,
                    payment: [0, 1, 0, 2, 0, 0],
                },
            },
        );
        assert_eq!(g.observe(A).mana[0], [0; 6]);
        assert_eq!(
            g.observe(A).state.life[0],
            if counter == "Force of Will" { 17 } else { 18 }
        );
        if counter == "Daze" {
            assert!(
                g.observe(A)
                    .state
                    .own_hand
                    .iter()
                    .any(|o| o.card == "Island")
            );
        } else {
            assert!(
                g.observe(A)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Ponder" && o.zone == Zone::Exile)
            );
        }
        resolve(&mut g);
        if counter == "Daze" {
            act(
                &mut g,
                B,
                Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None },
                },
            );
        }
        assert!(g.observe(A).stack.is_empty());
    }
}

#[test]
fn divided_alternative_cost_and_replicate_charge_tax_once() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup(&[
        ("Pyrokinesis", A, Zone::Hand),
        ("Lightning Bolt", A, Zone::Hand),
        ("Doorkeeper Thrull", B, Zone::Battlefield),
    ]);
    for _ in 0..3 {
        input.objects.push(SetupObject {
            card: "Island".into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    let mut g = Game::with_turns(&defs, &input).unwrap();
    flute(&mut g, "Pyrokinesis");
    for source in [6, 7, 8] {
        tap(&mut g, A, Id(source), Mana::Blue);
    }
    let p = g.divided_damage_prompt(A, Id(3)).unwrap();
    assert_eq!(p.alternative_mana.generic, 3);
    assert!(!p.mana_payable);
    let alternative = AlternativePayment::ExileCard { card: Id(4) };
    let assignments = vec![DamageAllocation {
        target: Id(5),
        amount: 4,
    }];
    reject(
        &mut g,
        A,
        Action::CastDividedDamage {
            spell: Id(3),
            assignments: assignments.clone(),
            payment: CastPayment::Alternative(alternative.clone()),
        },
    );
    act(
        &mut g,
        A,
        Action::CastDividedDamage {
            spell: Id(3),
            assignments,
            payment: CastPayment::AlternativeAndMana {
                alternative,
                payment: [0, 3, 0, 0, 0, 0],
            },
        },
    );
    resolve(&mut g);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Doorkeeper Thrull" && o.zone == Zone::Graveyard)
    );

    let mut input = setup(&[
        ("Consign to Memory", A, Zone::Hand),
        ("Lotus Petal", B, Zone::Hand),
    ]);
    for _ in 0..5 {
        input.objects.push(SetupObject {
            card: "Island".into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    input.objects[3].owner = A;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    flute(&mut g, "Consign to Memory");
    act(
        &mut g,
        A,
        Action::CastSpell {
            spell: Id(4),
            payment: [0; 6],
        },
    );
    let target = Target::Object(g.observe(A).stack[0].object);
    for source in 5..=9 {
        tap(&mut g, A, Id(source), Mana::Blue);
    }
    let p = g.cast_prompt(A, Id(3)).unwrap();
    assert_eq!(p.cost.generic, 3);
    assert_eq!(p.replicate.unwrap().maximum, 1);
    reject(
        &mut g,
        A,
        Action::CastReplicate {
            spell: Id(3),
            target,
            times: 1,
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    act(
        &mut g,
        A,
        Action::CastReplicate {
            spell: Id(3),
            target,
            times: 1,
            payment: [0, 5, 0, 0, 0, 0],
        },
    );
    assert_eq!(g.observe(A).mana[0], [0; 6]);
    assert_eq!(g.observe(A).stack.len(), 3);
}

#[test]
fn leaving_and_reentering_resets_the_name_and_existing_abilities_still_resolve() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Boomerang Basics", A, Zone::Hand),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Forest", A, Zone::Library),
        ]),
    )
    .unwrap();
    flute(&mut g, "Lightning Bolt");
    tap(&mut g, A, Id(4), Mana::Blue);
    let target = Target::Object(id(&g, A, "Disruptor Flute", Zone::Battlefield));
    act(
        &mut g,
        A,
        Action::Cast {
            spell: Id(3),
            target,
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    resolve(&mut g);
    assert!(g.observe(A).named_card_restrictions.is_empty());
    let v = g.observe(A);
    let returned = v
        .state
        .own_hand
        .iter()
        .find(|o| o.card == "Disruptor Flute")
        .unwrap();
    assert!(returned.chosen_name.is_none());
    let spell = returned.id;
    tap(&mut g, A, Id(5), Mana::Blue);
    tap(&mut g, A, Id(6), Mana::Blue);
    act(
        &mut g,
        A,
        Action::CastSpell {
            spell,
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    resolve(&mut g);
    name(&mut g, "Fire");
    assert_eq!(g.observe(A).named_card_restrictions[0].name, "Fire");

    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Karakas", B, Zone::Battlefield),
            ("Isamaru, Hound of Konda", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    act(&mut g, A, Action::Pass);
    act(
        &mut g,
        B,
        Action::ActivateLand {
            source: Id(3),
            target: Target::Object(Id(4)),
        },
    );
    act(&mut g, B, Action::Pass);
    flute(&mut g, "Karakas");
    assert_eq!(g.observe(A).stack.len(), 1);
    resolve(&mut g);
    assert!(
        g.observe(A)
            .state
            .own_hand
            .iter()
            .any(|o| o.card == "Isamaru, Hound of Konda")
    );
}

#[test]
fn policy_funds_taxed_alternatives_and_does_not_fund_disabled_abilities() {
    use mtg_policy::{
        WorkBudget,
        controlled::{Choice, ControlledPolicy, Prompt},
    };
    let defs = mtg_cards::turn_scenario_definitions();
    for card in ["Stormchaser's Talent", "Cori-Steel Cutter"] {
        let mut g = Game::with_turns(
            &defs,
            &setup(&[
                (card, A, Zone::Battlefield),
                ("Island", A, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
                ("Isamaru, Hound of Konda", A, Zone::Battlefield),
            ]),
        )
        .unwrap();
        flute(&mut g, card);
        let mut policy = ControlledPolicy::new(&defs);
        let view = g.observe(A);
        let prompt = g.priority_prompt(A).unwrap();
        assert_eq!(
            policy
                .choose(
                    &view,
                    Prompt::Priority(&prompt),
                    &mut WorkBudget { remaining: 10000 }
                )
                .unwrap(),
            Choice::Action(Action::Pass)
        );
    }
    let mut input = setup(&[
        ("Force of Will", A, Zone::Hand),
        ("Ponder", A, Zone::Hand),
        ("Mountain", A, Zone::Battlefield),
        ("Mountain", A, Zone::Battlefield),
        ("Mountain", A, Zone::Battlefield),
        ("Lightning Bolt", B, Zone::Hand),
        ("Mountain", B, Zone::Battlefield),
    ]);
    input.active = B;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    act(&mut g, B, Action::Pass);
    flute(&mut g, "Force of Will");
    tap(&mut g, B, Id(9), Mana::Red);
    act(
        &mut g,
        B,
        Action::Cast {
            spell: Id(8),
            target: Target::Player(A),
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(&mut g, B, Action::Pass);
    let mut policy = ControlledPolicy::new(&defs);
    for _ in 0..4 {
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    }
    assert_eq!(g.observe(A).stack.len(), 2);
    assert_eq!(g.observe(A).state.life[0], 17);
    assert_eq!(g.observe(A).mana[0], [0; 6]);
}

#[test]
fn named_mana_source_works_during_resolution_payment() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Lightning Bolt", A, Zone::Hand),
            ("Mountain", A, Zone::Battlefield),
            ("Lotus Petal", A, Zone::Battlefield),
            ("Daze", B, Zone::Hand),
            ("Island", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    flute(&mut g, "Lotus Petal");
    tap(&mut g, A, Id(4), Mana::Red);
    act(
        &mut g,
        A,
        Action::Cast {
            spell: Id(3),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    let target = Target::Object(g.observe(A).stack[0].object);
    act(&mut g, A, Action::Pass);
    act(
        &mut g,
        B,
        Action::CastAlternative {
            spell: Id(6),
            target,
            alternative: AlternativePayment::ReturnLand { land: Id(7) },
        },
    );
    resolve(&mut g);
    let Some(ResolutionPrompt::PayMana { mana_sources, .. }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert!(mana_sources.iter().any(|s| s.source == Id(5)));
    act(
        &mut g,
        A,
        Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(5),
                mana: Mana::Blue,
            },
        },
    );
    act(
        &mut g,
        A,
        Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: Some([0, 1, 0, 0, 0, 0]),
            },
        },
    );
    resolve(&mut g);
    assert_eq!(g.observe(A).state.life, [18, 17]);
}

#[test]
fn name_tax_and_alternative_choices_are_recorded_and_reexecuted() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    for name in [
        "fluteNamesUnsupported",
        "fluteTaxesBolt",
        "fluteTaxesOpponent",
        "fluteAlternativeForce",
        "fluteUnderOrb",
        "fluteUnderThrull",
        "fluteNamesFace",
        "fluteManaPetal",
        "fluteStopsWasteland",
        "fluteDoubleTax",
        "fluteRemoved",
        "fluteBoltUnpayable",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/flute")
            .join(format!("{name}.json"));
        let case: Case = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        let mut raw = serde_json::to_value(&record).unwrap();
        let checkpoints = raw["checkpoints"].as_array_mut().unwrap();
        let checkpoint = checkpoints
            .iter_mut()
            .find(|c| {
                c["observations"][0]["named_card_restrictions"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty())
            })
            .unwrap();
        checkpoint["observations"][0]["named_card_restrictions"][0]["name"] = "Island".into();
        assert!(rules::verify(&serde_json::from_value(raw).unwrap(), &defs).is_err());
    }
}
