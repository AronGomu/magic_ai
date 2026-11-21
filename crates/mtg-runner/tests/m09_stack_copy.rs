use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{WorkBudget, decisions::TurnPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const FREE: [u16; 6] = [0; 6];
const EXILE_COUNTER: &str = "Seal the Seam";

fn instant(effect: Effect) -> Definition {
    Definition::Instant {
        cost: ManaCost::default(),
        effect,
    }
}

fn copier(count: u16, may_choose_new_targets: bool) -> Definition {
    instant(Effect::CopyInstantOrSorcery {
        count,
        may_choose_new_targets,
    })
}

fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        abilities: CreatureAbilities::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 6,
        },
        keywords: Default::default(),
    }
}

struct Script<'a> {
    game: Game<'a>,
    setup: Setup,
    decisions: Vec<Decision>,
}

impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Self {
        let setup = Setup {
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
        };
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            setup,
            decisions: vec![],
        }
    }

    fn apply(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
    }

    fn passes(&mut self) {
        self.apply(Action::Pass);
        self.apply(Action::Pass);
    }

    fn cast(&mut self, id: u64, target: Target) -> Id {
        self.apply(Action::Cast {
            spell: Id(id),
            target,
            payment: FREE,
        });
        self.game
            .observe(A)
            .stack
            .into_iter()
            .rev()
            .find(|s| !s.kind.is_ability())
            .unwrap()
            .object
    }

    fn record(self, name: &str, defs: &Definitions, life: [i32; 2]) -> rules::Recording {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: Source {
                engine: "magic-ai".into(),
                revision: "M09".into(),
                file: "crates/mtg-runner/tests/m09_stack_copy.rs".into(),
                method: name.into(),
                license: "project-original".into(),
            },
            setup: Some(self.setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: self.decisions.len(),
                life,
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: Some(self.game.observe(A).creatures),
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions: self.decisions,
        };
        let record = rules::execute(&case, defs).unwrap();
        let bytes = serde_json::to_vec_pretty(&record).unwrap();
        let decoded = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(record, decoded);
        rules::verify(&decoded, defs).unwrap();
        assert_eq!(
            record.checkpoints.last().unwrap().observations,
            [self.game.observe(A), self.game.observe(B)],
        );
        if let Some(dir) = std::env::var_os("MTG_M09_STACK_COPY_EVIDENCE") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join(format!("{name}.json")), bytes).unwrap();
            std::fs::write(
                dir.join(format!("{name}-definitions.json")),
                serde_json::to_vec_pretty(defs).unwrap(),
            )
            .unwrap();
        }
        record
    }
}

#[test]
fn divided_copies_preserve_allocations_and_alternative_costs_without_casting() {
    let mut defs = Definitions::from([
        (
            "Sunder Sparks".into(),
            Definition::DividedCreatureDamage {
                cost: ManaCost {
                    generic: 6,
                    ..ManaCost::default()
                },
                timing: SpellTiming::Instant,
                amount: 3,
                minimum_targets: 1,
                alternative: Some(AlternativeCost::PayLifeAndExile {
                    life: 2,
                    color: Color::Red,
                }),
            },
        ),
        ("Copper Scrap".into(), instant(Effect::Damage { amount: 1 })),
        ("Twin Echo".into(), copier(2, true)),
        (
            EXILE_COUNTER.into(),
            instant(Effect::CounterNoncreatureAndExile),
        ),
        ("Break Rhythm".into(), instant(Effect::Counter)),
        ("Hidden Sprout".into(), creature()),
        ("Sandbank Sprout".into(), creature()),
        ("Gully Sprout".into(), creature()),
        (
            "Cadence Stone".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![CastTrigger {
                    filter: CastFilter::SecondSpell,
                    ability: CastAbility::Instructions {
                        instructions: vec![Instruction::GainLife { amount: 1 }],
                    },
                }],
            },
        ),
    ]);
    for card in ["Sunder Sparks", "Copper Scrap"] {
        defs.set_color_indicator(card, [Color::Red].into()).unwrap();
    }
    defs.set_color_indicator("Twin Echo", [Color::Blue].into())
        .unwrap();
    defs.set_targeting_restrictions("Hidden Sprout", vec![TargetingRestriction::Hexproof])
        .unwrap();
    let mut script = Script::new(
        &defs,
        &[
            ("Sunder Sparks", A, Zone::Hand),
            ("Copper Scrap", A, Zone::Hand),
            ("Twin Echo", B, Zone::Hand),
            (EXILE_COUNTER, A, Zone::Hand),
            ("Break Rhythm", B, Zone::Hand),
            ("Hidden Sprout", A, Zone::Battlefield),
            ("Sandbank Sprout", B, Zone::Battlefield),
            ("Gully Sprout", A, Zone::Battlefield),
            ("Cadence Stone", B, Zone::Battlefield),
        ],
    );
    let allocations = vec![
        DamageAllocation {
            target: Id(6),
            amount: 1,
        },
        DamageAllocation {
            target: Id(7),
            amount: 2,
        },
    ];
    let payment = AlternativePayment::ExileCard { card: Id(2) };
    script.apply(Action::CastDividedDamage {
        spell: Id(1),
        assignments: allocations.clone(),
        payment: CastPayment::Alternative(payment.clone()),
    });
    let original = script.game.observe(A).stack[0].clone();
    assert_eq!(
        original.cost_choice,
        Some(CastCostChoice::Alternative {
            payment,
            life_paid: 2
        })
    );
    script.apply(Action::Pass);
    let copying = script.cast(3, Target::Object(original.object));
    script.passes();
    let prompt = script.game.resolution_prompt(B).unwrap().unwrap();
    let ResolutionPrompt::CopyDividedTargets {
        actor: B,
        original: captured,
        remaining: 2,
        candidates,
    } = &prompt
    else {
        panic!("unexpected prompt {prompt:?}")
    };
    assert_eq!(**captured, original);
    assert_eq!(*candidates, [Id(7), Id(8)]);
    assert_eq!(script.game.observe(A).stack[1].object, copying);
    assert_eq!(
        TurnPolicy
            .resolution(
                &script.game.observe(B),
                &prompt,
                &mut WorkBudget { remaining: 10 }
            )
            .unwrap(),
        Action::Resolve {
            choice: ResolutionChoice::CopyDividedTargets {
                targets: vec![None, None]
            }
        }
    );

    let replace = |targets| Action::Resolve {
        choice: ResolutionChoice::CopyDividedTargets { targets },
    };
    let before = script.game.snapshot().clone();
    assert_eq!(
        script.game.act(A, &replace(vec![None, Some(Id(8))])),
        Err(Error::Priority)
    );
    for (targets, error) in [
        (vec![None], Error::Choice),
        (vec![Some(Id(7)), None], Error::Target),
        (vec![Some(Id(6)), Some(Id(8))], Error::Target),
    ] {
        assert_eq!(script.game.act(B, &replace(targets)), Err(error));
        assert_eq!(script.game.snapshot(), &before);
    }
    script.apply(replace(vec![None, Some(Id(8))]));
    let mid = script.game.observe(A);
    let first = mid.stack.last().unwrap().clone();
    assert_eq!(first.cost_choice, original.cost_choice);
    assert_eq!(first.controller, B);
    assert_eq!(
        first.kind,
        SpellKind::DividedCreatureDamage {
            assignments: vec![
                allocations[0].clone(),
                DamageAllocation {
                    target: Id(8),
                    amount: 2
                }
            ],
        }
    );
    assert!(matches!(
        script.game.resolution_prompt(B).unwrap(),
        Some(ResolutionPrompt::CopyDividedTargets { original: template, remaining: 1, .. })
            if *template == original
    ));
    script.apply(replace(vec![Some(Id(7)), Some(Id(8))]));
    let view = script.game.observe(A);
    assert_eq!(view.stack[0], original);
    assert_eq!(view.stack[1], first);
    let second = &view.stack[2];
    assert_ne!(first.object, second.object);
    assert_eq!(
        second.kind,
        SpellKind::DividedCreatureDamage {
            assignments: vec![
                DamageAllocation {
                    target: Id(7),
                    amount: 1
                },
                DamageAllocation {
                    target: Id(8),
                    amount: 2
                }
            ],
        }
    );
    for copy in [&first, second] {
        let object = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == copy.object)
            .unwrap();
        assert!(object.spell_copy && !object.token);
        assert_eq!(
            (object.owner, object.controller, object.zone),
            (B, B, Zone::Stack)
        );
    }
    assert_eq!(view.turn.unwrap().spells_cast, [1, 1]);
    assert_eq!(view.cast_colors_this_turn[B.index()], [Color::Blue].into());
    assert_eq!(view.state.life, [18, 20]);

    script.cast(4, Target::Object(second.object));
    script.apply(Action::Pass);
    script.cast(5, Target::Object(original.object));
    let watch = script.game.observe(A);
    assert_eq!(watch.turn.unwrap().spells_cast, [2, 2]);
    assert!(matches!(
        watch.stack.last().unwrap().kind,
        SpellKind::TriggeredAbility { source: Id(9), .. }
    ));
    script.passes(); // The second actual B cast triggers Cadence Stone.
    script.passes(); // The original goes to the graveyard.
    script.passes(); // The top copy goes to exile and ceases to exist.
    assert_eq!(script.game.observe(A).stack, vec![first]);
    script.passes(); // The first copy still resolves; the illegal slot deals nothing.
    let end = script.game.observe(A);
    assert!(end.state.public_objects.iter().all(|o| !o.spell_copy));
    assert_eq!(
        end.state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Exile)
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>(),
        ["Copper Scrap"]
    );
    assert_eq!(
        end.state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Graveyard && o.card == "Sunder Sparks")
            .count(),
        1
    );
    assert_eq!(
        end.creatures
            .iter()
            .map(|c| (c.object, c.damage))
            .collect::<Vec<_>>(),
        [(Id(6), 0), (Id(7), 0), (Id(8), 2)]
    );

    let record = script.record("divided-independent-copies", &defs, [18, 21]);
    let mut changed = record.clone();
    let candidates = changed
        .checkpoints
        .iter_mut()
        .find_map(|checkpoint| match &mut checkpoint.resolution_prompt {
            Some(ResolutionPrompt::CopyDividedTargets { candidates, .. }) => Some(candidates),
            _ => None,
        })
        .unwrap();
    candidates.push(Id(6));
    assert!(rules::verify(&changed, &defs).is_err());
    let mut changed = record.clone();
    let copied = changed
        .checkpoints
        .iter_mut()
        .flat_map(|c| &mut c.observations[1].stack)
        .find(|s| s.controller == B && s.cost_choice.is_some())
        .unwrap();
    copied.cost_choice = None;
    assert!(rules::verify(&changed, &defs).is_err());
    let mut stale = record;
    stale.schema -= 1;
    assert!(
        rules::verify(&stale, &defs)
            .unwrap_err()
            .contains("incompatible rules recording schema")
    );
}

#[test]
fn modal_copy_uses_the_chosen_mode_and_its_own_source_qualities_and_controller() {
    let mut defs = Definitions::from([
        (
            "Flare or Fizzle".into(),
            Definition::ModalSpell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                modes: vec![Effect::Damage { amount: 1 }, Effect::Damage { amount: 3 }],
            },
        ),
        ("Borrowed Glimmer".into(), copier(1, true)),
        ("Garnet Guard".into(), creature()),
        ("Veil Guard".into(), creature()),
        ("Ward Guard".into(), creature()),
    ]);
    defs.set_color_indicator("Flare or Fizzle", [Color::Red].into())
        .unwrap();
    defs.set_color_indicator("Borrowed Glimmer", [Color::Blue].into())
        .unwrap();
    defs.set_targeting_restrictions(
        "Garnet Guard",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Red].into(),
        )],
    )
    .unwrap();
    defs.set_targeting_restrictions("Veil Guard", vec![TargetingRestriction::Hexproof])
        .unwrap();
    defs.set_targeting_restrictions("Ward Guard", vec![TargetingRestriction::Ward { amount: 1 }])
        .unwrap();
    let mut script = Script::new(
        &defs,
        &[
            ("Flare or Fizzle", A, Zone::Hand),
            ("Borrowed Glimmer", B, Zone::Hand),
            ("Garnet Guard", A, Zone::Battlefield),
            ("Veil Guard", B, Zone::Battlefield),
            ("Ward Guard", A, Zone::Battlefield),
        ],
    );
    script.apply(Action::CastMode {
        spell: Id(1),
        payment: FREE,
        mode: 1,
        target: Target::Player(B),
    });
    let original = script.game.observe(A).stack[0].object;
    script.apply(Action::Pass);
    script.cast(2, Target::Object(original));
    script.passes();
    let ResolutionPrompt::CopyTarget { targets, .. } =
        script.game.resolution_prompt(B).unwrap().unwrap()
    else {
        panic!()
    };
    assert!(!targets.contains(&Target::Object(Id(3))));
    assert!(targets.contains(&Target::Object(Id(4))));
    assert!(targets.contains(&Target::Object(Id(5))));
    script.apply(Action::Resolve {
        choice: ResolutionChoice::CopyTarget {
            target: Some(Target::Object(Id(5))),
        },
    });
    let view = script.game.observe(A);
    let copy = &view.stack[1];
    assert!(matches!(
        copy.kind,
        SpellKind::Modal {
            mode: 1,
            effect: Effect::Damage { amount: 3 },
            target: Target::Object(Id(5))
        }
    ));
    assert!(matches!(&view.stack[2].kind,
        SpellKind::TriggeredAbility { source: Id(5), instructions, .. }
        if matches!(instructions.as_slice(), [Instruction::Ward { target, payer: B, amount: 1 }] if *target == copy.object)
    ));
    script.passes();
    script.apply(Action::Resolve {
        choice: ResolutionChoice::PayMana { payment: None },
    });
    assert_eq!(script.game.observe(A).stack.len(), 1);
    script.passes();
    assert!(
        script
            .game
            .observe(A)
            .creatures
            .iter()
            .all(|c| c.damage == 0)
    );
    script.record("modal-copy-source-and-ward", &defs, [20, 17]);
}

#[test]
fn an_untargeted_copy_can_be_copied_and_runs_its_own_instructions() {
    let defs = Definitions::from([
        (
            "Collect Dew".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GainLife { amount: 1 }],
            },
        ),
        ("First Reflection".into(), copier(1, true)),
        ("Second Reflection".into(), copier(1, false)),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            ("Collect Dew", A, Zone::Hand),
            ("First Reflection", A, Zone::Hand),
            ("Second Reflection", A, Zone::Hand),
        ],
    );
    script.apply(Action::CastSpell {
        spell: Id(1),
        payment: FREE,
    });
    let original = script.game.observe(A).stack[0].object;
    script.cast(2, Target::Object(original));
    script.passes();
    let view = script.game.observe(A);
    assert!(view.resolving.is_none());
    let first = view.stack[1].object;
    script.cast(3, Target::Object(first));
    script.passes();
    let view = script.game.observe(A);
    assert_eq!(view.turn.unwrap().spells_cast, [3, 0]);
    assert_eq!(view.stack.len(), 3);
    assert_eq!(view.stack[2].kind, view.stack[0].kind);
    for _ in 0..3 {
        script.passes();
    }
    assert!(
        script
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .all(|o| !o.spell_copy)
    );
    script.record("untargeted-copy-of-copy", &defs, [23, 20]);
}

#[test]
fn the_generic_effect_requires_the_original_to_still_be_on_the_stack() {
    let defs = Definitions::from([
        (
            "Kindle the Wick".into(),
            instant(Effect::Damage { amount: 3 }),
        ),
        ("Glass Echo".into(), copier(1, true)),
        (
            EXILE_COUNTER.into(),
            instant(Effect::CounterNoncreatureAndExile),
        ),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            ("Kindle the Wick", A, Zone::Hand),
            ("Glass Echo", A, Zone::Hand),
            (EXILE_COUNTER, B, Zone::Hand),
        ],
    );
    let original = script.cast(1, Target::Player(B));
    script.cast(2, Target::Object(original));
    script.apply(Action::Pass);
    script.cast(3, Target::Object(original));
    script.passes();
    script.passes();
    let view = script.game.observe(A);
    assert!(view.resolving.is_none() && view.stack.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Kindle the Wick" && o.zone == Zone::Exile)
    );
    script.record("generic-copy-lost-target", &defs, [20, 20]);
}

#[test]
fn a_fixed_target_copy_inherits_phyrexian_symbols_without_paying_life() {
    let defs = Definitions::from([
        (
            "Violet Toll".into(),
            Definition::Instant {
                cost: ManaCost {
                    phyrexian: [0, 0, 1, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 2 },
            },
        ),
        ("Fixed Reflection".into(), copier(1, false)),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            ("Violet Toll", A, Zone::Hand),
            ("Fixed Reflection", B, Zone::Hand),
        ],
    );
    let symbols = [0, 0, 1, 0, 0];
    script.apply(Action::CastPaid {
        spell: Id(1),
        target: Target::Player(B),
        payment: CastPayment::Phyrexian {
            life_symbols: symbols,
            payment: FREE,
        },
    });
    let original = script.game.observe(A).stack[0].clone();
    assert_eq!(
        original.cost_choice,
        Some(CastCostChoice::PhyrexianLife { symbols })
    );
    script.apply(Action::Pass);
    script.cast(2, Target::Object(original.object));
    script.passes();
    let view = script.game.observe(B);
    assert!(view.resolving.is_none());
    assert_eq!(view.stack[1].controller, B);
    assert_eq!(view.stack[1].kind, original.kind);
    assert_eq!(view.stack[1].cost_choice, original.cost_choice);
    assert_eq!(view.state.life, [18, 20]);
    script.passes();
    script.passes();
    script.record("fixed-target-copy-phyrexian-history", &defs, [18, 16]);
}
