//! Registered-card announcements and follow-up decisions through the ordinary host.
use super::*;

const CONSIGN: &str = "Consign to Memory";
const PYRO: &str = "Pyrokinesis";
const BAUBLE: &str = "Mishra's Bauble";
const CHANNELER: &str = "Dragon's Rage Channeler";
const CUTTER: &str = "Cori-Steel Cutter";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const BLUE_TWO_RED: [u16; 6] = [0, 1, 0, 2, 0, 0];
const SIX_RED: [u16; 6] = [0, 0, 0, 6, 0, 0];

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    active: Player,
    objects: &[(&str, Player, Zone)],
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects.iter().map(|&(c, p, z)| object(c, p, z)).collect(),
        rules::Source {
            engine: "project-original".into(),
            revision: "Q02 replicate and divided decisions v1".into(),
            file: file!().into(),
            method: name.into(),
            license: "project".into(),
        },
    )
}

fn replay(g: &mut Fixture<'_>) {
    g.replay_to("Q02_REPLICATE_DIVIDED_EVIDENCE_DIR");
}

fn fund(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: abilities.to_vec(),
    };
    let before = g.0.inspect().unwrap();
    assert!(
        g.0.query(g.0.revision, actor.opponent(), query.clone())
            .is_err()
    );
    let Prompt::ManaPayment(prompt) = g.0.query(g.0.revision, actor, query).unwrap() else {
        panic!("expected locked mana payment");
    };
    assert_eq!(g.0.inspect().unwrap(), before);
    prompt
}

fn replicate(target: Id, times: u16, payment: [u16; 6]) -> Action {
    Action::CastReplicate {
        spell: Id(1),
        target: Target::Object(target),
        times,
        payment,
    }
}

fn copy_target(target: Option<Target>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CopyTarget { target },
    }
}

fn divided(assignments: Vec<DamageAllocation>, payment: CastPayment) -> Action {
    Action::CastDividedDamage {
        spell: Id(1),
        assignments,
        payment,
    }
}

fn allocation(target: u64, amount: u16) -> DamageAllocation {
    DamageAllocation {
        target: Id(target),
        amount,
    }
}

fn divided_prompt(g: &Fixture<'_>, actor: Player) -> DividedDamagePrompt {
    let query = Query::DividedDamage(Id(1));
    assert!(
        g.0.query_for_payment(g.0.revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    let Prompt::DividedDamage(prompt) =
        g.0.query_for_payment(g.0.revision, actor, query, true)
            .unwrap()
    else {
        panic!("expected allocation prompt");
    };
    prompt
}

#[test]
fn consign_stages_replicate_and_retargets_each_copy_from_the_original() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            &format!("consign-independent-copies-{actor:?}"),
            other,
            &[
                (CONSIGN, actor, Hand),
                ("Island", actor, Battlefield),
                ("Mountain", actor, Battlefield),
                ("Mountain", actor, Battlefield),
                (BAUBLE, other, Hand),
                (CHANNELER, other, Battlefield),
                (BAUBLE, other, Battlefield),
                (CUTTER, actor, Battlefield),
                (BOLT, actor, Hand),
                ("Mountain", actor, Battlefield),
            ],
        );
        g.act(Action::CastSpell {
            spell: Id(5),
            payment: [0; 6],
        });
        g.act(Action::ActivateArtifact {
            source: Id(7),
            target: actor,
        });
        let stack = g.view(other).stack;
        let colorless = stack[0].object;
        let trigger = stack[1].object;
        let activated = stack[2].object;
        g.pass();
        let prompt = g.query_cast(actor, Id(1));
        assert_eq!(
            prompt.targets,
            [Target::Object(colorless), Target::Object(trigger)]
        );
        assert!(!prompt.mana_payable);
        let abilities = vec![
            use_mana(2, Mana::Blue),
            use_mana(3, Mana::Red),
            use_mana(4, Mana::Red),
        ];
        let funding = fund(&g, actor, &replicate(colorless, 2, [0; 6]), &abilities);
        assert_eq!(
            funding.cost,
            prompt
                .replicate
                .unwrap()
                .total_cost(&prompt.cost, 2)
                .unwrap()
        );
        assert_eq!(funding.cost.generic, 2);
        assert_eq!(funding.available, BLUE_TWO_RED);
        let revision = g.0.revision;
        g.reject(
            actor,
            revision,
            staged(replicate(activated, 2, BLUE_TWO_RED), abilities.clone()),
        );
        g.reject(
            actor,
            revision,
            staged(replicate(colorless, 2, BLUE), abilities.clone()),
        );
        let announcement = staged(replicate(colorless, 2, BLUE_TWO_RED), abilities);
        g.act(announcement.clone());
        g.reject(actor, revision, announcement);
        let stack = g.view(actor).stack;
        let original = stack[3].clone();
        assert!(matches!(
            original.kind,
            SpellKind::ReplicatedTargeted {
                replicate_count: 2,
                ..
            }
        ));
        let producer = stack[4].object;
        assert!(stack[4].kind.is_triggered_ability());

        g.pair();
        let revision = g.0.revision;
        let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget {
            original: offered,
            remaining: 2,
            targets,
            ..
        })) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected first copy prompt");
        };
        assert_eq!(*offered, original);
        assert!(targets.contains(&Target::Object(trigger)));
        assert!(!targets.contains(&Target::Object(activated)));
        assert!(!targets.contains(&Target::Object(original.object)));
        g.reject(other, revision, copy_target(None));
        g.reject(
            actor,
            revision,
            copy_target(Some(Target::Object(activated))),
        );
        let first = copy_target(Some(Target::Object(trigger)));
        g.bot(&first);
        let copy_one = g.top(actor);
        g.reject(actor, revision, first);
        let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget {
            original: offered,
            remaining: 1,
            ..
        })) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected second copy prompt");
        };
        assert_eq!(*offered, original);
        g.act(copy_target(None));
        let stack = g.view(actor).stack;
        assert_eq!(stack.len(), 6);
        assert!(!stack.iter().any(|item| item.object == producer));
        assert_eq!(stack[4].object, copy_one);
        assert!(
            matches!(stack[4].kind, SpellKind::ReplicatedTargeted { target: Target::Object(id), .. } if id == trigger)
        );
        assert_eq!(stack[5].kind, original.kind);
        assert_ne!(stack[5].object, copy_one);
        assert_ne!(stack[5].object, original.object);
        assert_eq!(g.view(other).stack, stack);

        // Top copy counters Bauble, next counters surveil. The original loses
        // its target; the ordinary Bauble activation beneath it still resolves.
        for _ in 0..3 {
            g.pair();
        }
        assert_eq!(g.top(actor), activated);
        assert_eq!(public(&g.view(actor), CONSIGN, Graveyard), 1);
        assert_eq!(public(&g.view(actor), BAUBLE, Graveyard), 2);
        g.pass();
        g.act(staged(
            cast(9, Target::Player(other), RED),
            vec![use_mana(10, Mana::Red)],
        ));
        let stack = g.view(actor).stack;
        assert_eq!(stack.len(), 3);
        assert!(
            matches!(&stack[2].kind, SpellKind::TriggeredAbility { source_card, .. } if source_card == CUTTER)
        );
        replay(&mut g);
    }
}

#[test]
fn consign_counters_replicate_itself_or_copies_after_the_original_leaves() {
    let defs = mtg_cards::turn_scenario_definitions();
    let actor = Player::Two;
    let other = actor.opponent();
    for counter_trigger in [false, true] {
        let answer = if counter_trigger { CONSIGN } else { WILL };
        let mut g = fixture(
            &defs,
            if counter_trigger {
                "consign-replicate-countered"
            } else {
                "consign-original-countered"
            },
            other,
            &[
                (CONSIGN, actor, Hand),
                ("Island", actor, Battlefield),
                ("Mountain", actor, Battlefield),
                ("Mountain", actor, Battlefield),
                (BAUBLE, other, Hand),
                (CHANNELER, other, Battlefield),
                (answer, other, Hand),
                (PITCH, other, Hand),
                ("Island", other, Battlefield),
            ],
        );
        g.act(Action::CastSpell {
            spell: Id(5),
            payment: [0; 6],
        });
        let stack = g.view(actor).stack;
        let (colorless, surveil) = (stack[0].object, stack[1].object);
        g.pass();
        g.act(staged(
            replicate(surveil, 2, BLUE_TWO_RED),
            vec![
                use_mana(2, Mana::Blue),
                use_mana(3, Mana::Red),
                use_mana(4, Mana::Red),
            ],
        ));
        let stack = g.view(actor).stack;
        let (original, trigger) = (stack[2].clone(), stack[3].object);
        g.pass();
        if counter_trigger {
            let targets = g.query_cast(other, Id(7)).targets;
            assert!(targets.contains(&Target::Object(trigger)));
            assert!(!targets.contains(&Target::Object(original.object)));
            g.act(staged(
                cast(7, Target::Object(trigger), BLUE),
                vec![use_mana(9, Mana::Blue)],
            ));
        } else {
            g.act(alternative(7, original.object, pitch(8)));
        }
        assert!(matches!(
            &g.view(other).stack.last().unwrap().kind,
            SpellKind::TriggeredAbility { source_card, .. } if source_card == CHANNELER
        ));
        g.pair();
        g.pair();
        if counter_trigger {
            assert_eq!(g.top(actor), original.object);
            g.pair();
            assert_eq!(g.top(actor), colorless);
        } else {
            assert_eq!(g.top(actor), trigger);
            assert_eq!(public(&g.view(actor), CONSIGN, Graveyard), 1);
            g.pair();
            assert!(matches!(
                g.0.observe(actor).unwrap().prompt,
                Some(Prompt::Resolution(ResolutionPrompt::CopyTarget { original: offered, remaining: 2, .. }))
                    if *offered == original
            ));
            g.act(copy_target(Some(Target::Object(colorless))));
            g.act(copy_target(None));
            g.pair();
            g.pair();
            assert!(g.view(actor).stack.is_empty());
            assert_eq!(public(&g.view(actor), BAUBLE, Graveyard), 1);
        }
        replay(&mut g);
    }
}

#[test]
fn pyrokinesis_commits_either_cost_and_never_redistributes_lost_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (actor, mana) in [(Player::One, true), (Player::Two, false)] {
        let other = actor.opponent();
        let mut objects = vec![
            (PYRO, actor, Hand),
            (CUTTER, actor, Hand),
            (PITCH, actor, Hand),
            ("Grizzly Bears", other, Battlefield),
            ("Craw Wurm", other, Battlefield),
            (BOLT, other, Hand),
            ("Mountain", other, Battlefield),
        ];
        objects.extend([("Mountain", actor, Battlefield); 6]);
        let mut g = fixture(
            &defs,
            if mana {
                "pyrokinesis-mana-partial-loss"
            } else {
                "pyrokinesis-pitch-partial-loss"
            },
            other,
            &objects,
        );
        g.pass();
        let prompt = divided_prompt(&g, actor);
        assert_eq!(prompt.candidates, [Id(4), Id(5)]);
        assert_eq!(
            (
                prompt.minimum_targets,
                prompt.maximum_targets,
                prompt.total_damage
            ),
            (0, 2, 4)
        );
        assert_eq!(
            prompt.alternative,
            Some(AlternativePrompt::ExileCard {
                life: 0,
                candidates: vec![Id(2)]
            })
        );
        assert_eq!(prompt.cost.generic, 4);
        assert!(!prompt.mana_payable);
        assert_no_private_id(&g.view(other), Id(2));
        let assignments = vec![allocation(4, 1), allocation(5, 3)];
        let cost = CastPayment::Alternative(pitch(2));
        let revision = g.0.revision;
        for (invalid, payment) in [
            (assignments.clone(), CastPayment::Alternative(pitch(1))),
            (assignments.clone(), CastPayment::Alternative(pitch(3))),
            (vec![allocation(4, 1), allocation(4, 3)], cost.clone()),
            (vec![allocation(4, 0), allocation(5, 4)], cost.clone()),
            (vec![allocation(5, 3)], cost.clone()),
            (vec![allocation(7, 4)], cost.clone()),
        ] {
            g.reject(actor, revision, divided(invalid, payment));
        }
        let action = if mana {
            let abilities: Vec<_> = (8..=13).map(|id| use_mana(id, Mana::Red)).collect();
            let funding = fund(
                &g,
                actor,
                &divided(assignments.clone(), CastPayment::Mana([0; 6])),
                &abilities,
            );
            assert_eq!(funding.cost, prompt.cost);
            assert_eq!(funding.available, SIX_RED);
            g.reject(
                actor,
                revision,
                staged(
                    divided(assignments.clone(), CastPayment::Mana(SIX_RED)),
                    abilities[..5].to_vec(),
                ),
            );
            staged(
                divided(assignments.clone(), CastPayment::Mana(SIX_RED)),
                abilities,
            )
        } else {
            divided(assignments.clone(), cost)
        };
        g.act(action.clone());
        g.reject(actor, revision, action);
        let view = g.view(other);
        let committed = view.stack.last().unwrap();
        assert_eq!(
            committed.kind,
            SpellKind::DividedCreatureDamage { assignments }
        );
        assert_eq!(
            committed.cost_choice,
            if mana {
                None
            } else {
                Some(CastCostChoice::Alternative {
                    payment: pitch(2),
                    life_paid: 0,
                })
            }
        );
        assert_eq!(public(&view, CUTTER, Exile), usize::from(!mana));
        assert_eq!(view.mana[actor.index()], [0; 6]);
        g.pass();
        g.act(staged(
            cast(6, Target::Object(Id(4)), RED),
            vec![use_mana(7, Mana::Red)],
        ));
        g.pair();
        assert_eq!(public(&g.view(actor), "Grizzly Bears", Graveyard), 1);
        g.pair();
        let view = g.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(public(&view, PYRO, Graveyard), 1);
        assert_eq!(
            view.creatures
                .iter()
                .find(|c| c.object == Id(5))
                .unwrap()
                .damage,
            3
        );
        replay(&mut g);
    }
}

#[test]
fn pyrokinesis_allows_zero_targets_and_bot_prefers_a_valid_split() {
    let defs = mtg_cards::turn_scenario_definitions();
    let actor = Player::One;
    let other = actor.opponent();
    for (name, count, bot) in [
        ("pyrokinesis-zero-empty", 0, false),
        ("pyrokinesis-zero-available", 2, false),
        ("pyrokinesis-bot-split", 2, true),
    ] {
        let mut objects = vec![(PYRO, actor, Hand), (CUTTER, actor, Hand)];
        objects.extend(std::iter::repeat_n(
            ("Grizzly Bears", other, Battlefield),
            count,
        ));
        let mut g = fixture(&defs, name, actor, &objects);
        let prompt = divided_prompt(&g, actor);
        assert_eq!(prompt.candidates.len(), count);
        assert_eq!(prompt.minimum_targets, 0);
        let assignments = if bot {
            vec![allocation(3, 2), allocation(4, 2)]
        } else {
            vec![]
        };
        let cast = divided(assignments.clone(), CastPayment::Alternative(pitch(2)));
        if bot {
            g.bot(&cast);
        } else {
            g.act(cast);
        }
        let view = g.view(other);
        assert_eq!(
            view.stack[0].kind,
            SpellKind::DividedCreatureDamage { assignments }
        );
        assert_eq!(public(&view, CUTTER, Exile), 1);
        g.pair();
        let view = g.view(actor);
        assert_eq!(view.creatures.len(), if bot { 0 } else { count });
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(public(&view, PYRO, Graveyard), 1);
        replay(&mut g);
    }
}

#[test]
fn pyrokinesis_stack_copy_preserves_cost_and_amounts_after_a_target_leaves() {
    const ECHO: &str = "Cinder Echo";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        ECHO.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    let actor = Player::One;
    let other = actor.opponent();
    for zero in [false, true] {
        let mut g = fixture(
            &defs,
            if zero {
                "pyrokinesis-copy-zero"
            } else {
                "pyrokinesis-copy-partial-loss"
            },
            actor,
            &[
                (PYRO, actor, Hand),
                (CUTTER, actor, Hand),
                (ECHO, actor, Hand),
                ("Grizzly Bears", other, Battlefield),
                ("Craw Wurm", other, Battlefield),
                ("Child of Night", other, Battlefield),
                (BOLT, other, Hand),
                ("Mountain", other, Battlefield),
            ],
        );
        let assignments = if zero {
            vec![]
        } else {
            vec![allocation(4, 1), allocation(5, 3)]
        };
        g.act(divided(
            assignments.clone(),
            CastPayment::Alternative(pitch(2)),
        ));
        let original = g.view(actor).stack[0].clone();
        g.act(cast(3, Target::Object(original.object), [0; 6]));
        g.pass();
        g.act(staged(
            cast(7, Target::Object(Id(4)), RED),
            vec![use_mana(8, Mana::Red)],
        ));
        g.pair();
        g.pair();
        let expected = if zero {
            assert!(matches!(
                g.0.observe(actor).unwrap().prompt,
                Some(Prompt::Priority(_))
            ));
            vec![]
        } else {
            let Some(Prompt::Resolution(ResolutionPrompt::CopyDividedTargets {
                original: announced,
                candidates,
                ..
            })) = g.0.observe(actor).unwrap().prompt
            else {
                panic!("expected original damage slots and current creature candidates");
            };
            assert_eq!(original, *announced);
            assert_eq!(candidates, [Id(5), Id(6)]);
            let retarget = |targets| Action::Resolve {
                choice: ResolutionChoice::CopyDividedTargets { targets },
            };
            let revision = g.0.revision;
            for invalid in [
                vec![Some(Id(4)), Some(Id(6))],
                vec![Some(Id(5)), None],
                vec![Some(Id(6))],
            ] {
                g.reject(actor, revision, retarget(invalid));
            }
            let new_targets = retarget(vec![None, Some(Id(6))]);
            g.act(new_targets.clone());
            g.reject(actor, revision, new_targets);
            vec![allocation(4, 1), allocation(6, 3)]
        };
        let view = g.view(other);
        assert_eq!(view.stack.len(), 2);
        assert_eq!(view.stack[0], original);
        assert_ne!(view.stack[1].object, original.object);
        assert_eq!(view.stack[1].cost_choice, original.cost_choice);
        assert_eq!(
            view.stack[1].kind,
            SpellKind::DividedCreatureDamage {
                assignments: expected
            }
        );
        assert_eq!(public(&view, CUTTER, Exile), 1);
        g.pair();
        let view = g.view(actor);
        assert_eq!(
            public(&view, "Child of Night", Graveyard),
            usize::from(!zero)
        );
        assert_eq!(
            view.creatures
                .iter()
                .find(|c| c.object == Id(5))
                .unwrap()
                .damage,
            0
        );
        g.pair();
        let view = g.view(actor);
        assert_eq!(
            view.creatures
                .iter()
                .find(|c| c.object == Id(5))
                .unwrap()
                .damage,
            if zero { 0 } else { 3 }
        );
        assert_eq!(public(&view, PYRO, Graveyard), 1);
        replay(&mut g);
    }
}
