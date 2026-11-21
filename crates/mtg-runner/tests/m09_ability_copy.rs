use mtg_core::{
    CounterKind, ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const FREE: [u16; 6] = [0; 6];

fn instant(effect: Effect) -> Definition {
    Definition::Instant {
        cost: ManaCost::default(),
        effect,
    }
}

fn copier(count: u16, may_choose_new_targets: bool) -> Definition {
    instant(Effect::CopyAbility {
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

fn cast(spell: u64, target: Target) -> Action {
    Action::Cast {
        spell: Id(spell),
        target,
        payment: FREE,
    }
}

fn retarget(target: Option<Target>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CopyTarget { target },
    }
}

struct Play<'a> {
    game: Game<'a>,
    defs: &'a Definitions,
    setup: Setup,
    decisions: Vec<Decision>,
}

impl<'a> Play<'a> {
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
            defs,
            setup,
            decisions: vec![],
        }
    }

    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
    }

    fn reject(&mut self, actor: Player, action: Action, error: Error) {
        let before = self.game.snapshot().clone();
        assert_eq!(self.game.act(actor, &action), Err(error));
        assert_eq!(self.game.snapshot(), &before);
    }

    fn resolve(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn view(&self) -> View {
        self.game.observe(A)
    }

    fn top(&self) -> Spell {
        self.view().stack.pop().unwrap()
    }

    fn record(self, name: &str, life: [i32; 2]) {
        let view = self.view();
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: Source {
                engine: "magic-ai".into(),
                revision: "M09".into(),
                file: "crates/mtg-runner/tests/m09_ability_copy.rs".into(),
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
                creatures: Some(view.creatures),
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions: self.decisions,
        };
        let recording = rules::execute(&case, self.defs).unwrap();
        let bytes = serde_json::to_vec_pretty(&recording).unwrap();
        let decoded = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(recording, decoded);
        rules::verify(&decoded, self.defs).unwrap();
        if let Some(dir) = std::env::var_os("MTG_M09_ABILITY_COPY_EVIDENCE") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join(format!("{name}.json")), bytes).unwrap();
            std::fs::write(
                dir.join(format!("{name}-definitions.json")),
                serde_json::to_vec_pretty(self.defs).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn activated_copy_retains_live_or_departed_source_and_uses_its_own_controller() {
    let mut defs = Definitions::from([
        (
            "Glimmer Cartographer".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost::default(),
                loyalty: 3,
                static_abilities: Default::default(),
            },
        ),
        (
            "Bathe in Blue".into(),
            instant(Effect::ChangeCharacteristics {
                target_type: Some(CardType::Planeswalker),
                changes: vec![layers::Change::Colors([Color::Blue].into())],
                duration: continuous::Duration::UntilCleanup,
            }),
        ),
        (
            "Erase the Map".into(),
            instant(Effect::DestroyPermanent {
                can_regenerate: false,
            }),
        ),
        ("Mirror Gesture".into(), copier(1, true)),
        ("Still the Hand".into(), instant(Effect::CounterAbility)),
        ("Red Screen".into(), creature()),
        ("Blue Screen".into(), creature()),
    ]);
    defs.set_color_indicator("Glimmer Cartographer", [Color::Red].into())
        .unwrap();
    defs.set_loyalty_abilities(
        "Glimmer Cartographer",
        vec![LoyaltyAbility {
            variable: None,
            delta: -1,
            effect: Some(Effect::Damage { amount: 2 }),
            instructions: vec![],
        }],
    )
    .unwrap();
    for (name, color) in [("Red Screen", Color::Red), ("Blue Screen", Color::Blue)] {
        defs.set_targeting_restrictions(
            name,
            vec![
                TargetingRestriction::ProtectionFromColors([color].into()),
                TargetingRestriction::Hexproof,
            ],
        )
        .unwrap();
    }
    for departed in [false, true] {
        let source = Id(1);
        let red_screen = Target::Object(Id(6));
        let blue_screen = Target::Object(Id(7));
        let mut play = Play::new(
            &defs,
            &[
                ("Glimmer Cartographer", A, Zone::Battlefield),
                ("Bathe in Blue", B, Zone::Hand),
                ("Erase the Map", B, Zone::Hand),
                ("Mirror Gesture", B, Zone::Hand),
                ("Still the Hand", A, Zone::Hand),
                ("Red Screen", B, Zone::Battlefield),
                ("Blue Screen", B, Zone::Battlefield),
            ],
        );
        play.act(Action::ActivateLoyalty {
            source,
            ability: 0,
            target: Some(Target::Player(B)),
        });
        let original = play.top();
        play.act(Action::Pass);
        play.act(cast(2, Target::Object(source)));
        play.resolve();
        if departed {
            play.act(Action::Pass);
            play.act(cast(3, Target::Object(source)));
            play.resolve();
            assert!(
                play.view()
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Glimmer Cartographer"
                        && o.id != source
                        && o.zone == Zone::Graveyard)
            );
        }
        play.act(Action::Pass);
        play.act(cast(4, Target::Object(original.object)));
        let producer = play.top();
        play.resolve();
        let Some(ResolutionPrompt::CopyTarget {
            original: template,
            targets,
            remaining: 1,
            ..
        }) = play.game.resolution_prompt(B).unwrap()
        else {
            panic!("expected one ability-copy choice");
        };
        assert_eq!(*template, original);
        assert_eq!(play.top(), producer);
        assert!(targets.contains(&red_screen));
        assert!(!targets.contains(&blue_screen));
        play.reject(A, retarget(Some(red_screen)), Error::Priority);
        play.reject(B, retarget(Some(blue_screen)), Error::Target);
        play.act(retarget(Some(red_screen)));
        let copy = play.top();
        assert_eq!(copy.controller, B);
        assert_ne!(copy.object, original.object);
        assert_eq!(
            copy.kind,
            SpellKind::TargetedAbility {
                source,
                source_card: "Glimmer Cartographer".into(),
                target: red_screen,
                effect: Effect::Damage { amount: 2 },
            }
        );
        assert_eq!(
            play.view().turn.unwrap().spells_cast,
            [0, if departed { 3 } else { 2 }]
        );
        let view = play.view();
        assert!(
            view.state
                .public_objects
                .iter()
                .all(|o| o.id != copy.object)
        );
        if !departed {
            let walker = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == source)
                .unwrap();
            assert_eq!(walker.counters.get(&CounterKind::Loyalty), Some(&2));
        }
        play.act(cast(5, Target::Object(original.object)));
        play.resolve();
        assert_eq!(play.view().stack, vec![copy]);
        play.resolve();
        assert_eq!(
            play.view()
                .creatures
                .iter()
                .find(|c| c.object == Id(6))
                .unwrap()
                .damage,
            2
        );
        play.record(
            if departed {
                "activated-copy-departed-source"
            } else {
                "activated-copy-live-source"
            },
            [20, 20],
        );
    }
}

#[test]
fn targeted_trigger_copies_keep_illegal_targets_and_bind_ward_to_new_identity() {
    let mut defs = Definitions::from([
        (
            "Echoing Gallery".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        ("Gallery Visitor".into(), creature()),
        ("Ward Attendant".into(), creature()),
        ("Split the Echo".into(), copier(2, true)),
        (
            "Shaded Balcony".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                    restriction: TargetingRestriction::Hexproof,
                    player: true,
                    permanents: false,
                }],
            },
        ),
    ]);
    defs.set_battlefield_watchers(
        "Echoing Gallery",
        BattlefieldWatchers {
            entry: vec![EntryWatcher {
                types: [CardType::Creature].into(),
                controller: EntryController::You,
                another: true,
                ability: EntryTrigger::Targeted(Effect::Damage { amount: 1 }),
            }],
            ..Default::default()
        },
    )
    .unwrap();
    defs.set_targeting_restrictions(
        "Ward Attendant",
        vec![TargetingRestriction::Ward { amount: 1 }],
    )
    .unwrap();
    let mut play = Play::new(
        &defs,
        &[
            ("Echoing Gallery", A, Zone::Battlefield),
            ("Gallery Visitor", A, Zone::Hand),
            ("Ward Attendant", B, Zone::Battlefield),
            ("Split the Echo", A, Zone::Hand),
            ("Shaded Balcony", B, Zone::Hand),
        ],
    );
    play.act(Action::CastCreature {
        spell: Id(2),
        payment: FREE,
    });
    play.resolve();
    let prompt = play.game.trigger_target_prompt(A).unwrap().unwrap();
    let inherited = Target::Player(B);
    play.act(Action::ChooseTriggerTarget {
        ability: prompt.ability.object,
        target: Some(inherited),
    });
    let original = play.top();
    play.act(cast(4, Target::Object(original.object)));
    let producer = play.top();
    play.act(Action::Pass);
    play.act(Action::CastSpell {
        spell: Id(5),
        payment: FREE,
    });
    play.resolve();
    play.resolve();
    let Some(ResolutionPrompt::CopyTarget {
        targets,
        remaining: 2,
        ..
    }) = play.game.resolution_prompt(A).unwrap()
    else {
        panic!("expected the first of two retarget prompts");
    };
    assert!(!targets.contains(&inherited));
    play.reject(A, retarget(Some(inherited)), Error::Target);
    play.act(retarget(None));
    let kept = play.top();
    assert_eq!(kept.kind, original.kind);
    assert_ne!(kept.object, original.object);
    assert_eq!(play.view().resolving.unwrap().object, producer.object);
    let warded = Target::Object(Id(3));
    play.act(retarget(Some(warded)));
    let view = play.view();
    assert_eq!(view.turn.unwrap().spells_cast, [2, 1]);
    let [original_on_stack, kept_on_stack, changed, ward] = view.stack.as_slice() else {
        panic!("expected original, two copies, and ward");
    };
    assert_eq!(original_on_stack, &original);
    assert_eq!(kept_on_stack, &kept);
    assert!(matches!(changed.kind, SpellKind::TargetedTrigger {
        source: Id(1), target: Some(target), ..
    } if target == warded));
    assert!(
        matches!(&ward.kind, SpellKind::TriggeredAbility { instructions, .. }
        if matches!(instructions.as_slice(), [Instruction::Ward { target, payer: A, amount: 1 }]
        if *target == changed.object))
    );
    play.resolve();
    play.act(Action::Resolve {
        choice: ResolutionChoice::PayMana { payment: None },
    });
    assert_eq!(play.view().stack, vec![original, kept]);
    play.resolve();
    play.resolve();
    play.record("targeted-trigger-copies-and-ward", [20, 20]);
}

#[test]
fn untargeted_trigger_copy_of_copy_and_departed_template() {
    let defs = Definitions::from([
        (
            "Whispering Ford".into(),
            Definition::TriggeredLand {
                types: [BasicLandType::Island].into(),
                enters_tapped: true,
                enter_triggers: vec![TriggeredAbility {
                    instructions: vec![Instruction::GainLife { amount: 3 }],
                }],
                enters_tapped_unless: None,
                untapped_triggers: vec![],
            },
        ),
        ("Echo Once".into(), copier(1, true)),
        ("Echo Again".into(), copier(1, false)),
        (
            "Sever the Echo".into(),
            instant(Effect::CounterTriggeredOrColorless),
        ),
        ("Stop the Spell".into(), instant(Effect::Counter)),
    ]);
    for stale in [false, true] {
        let mut play = Play::new(
            &defs,
            &[
                ("Whispering Ford", A, Zone::Hand),
                ("Echo Once", A, Zone::Hand),
                ("Echo Again", A, Zone::Hand),
                ("Sever the Echo", A, Zone::Hand),
                ("Stop the Spell", A, Zone::Hand),
            ],
        );
        play.act(Action::PlayLand { land: Id(1) });
        let original = play.top();
        play.reject(A, cast(5, Target::Object(original.object)), Error::Target);
        play.act(cast(2, Target::Object(original.object)));
        let producer = play.top();
        play.reject(A, cast(3, Target::Object(producer.object)), Error::Target);
        if stale {
            play.act(cast(4, Target::Object(original.object)));
            play.resolve();
            assert_eq!(play.view().stack, vec![producer]);
            play.resolve();
            play.record("ability-copy-template-countered-first", [20, 20]);
            continue;
        }
        play.resolve();
        let copy = play.top();
        assert_ne!(copy.object, original.object);
        assert_eq!(copy.kind, original.kind);
        assert!(play.view().resolving.is_none());
        play.act(cast(3, Target::Object(copy.object)));
        play.resolve();
        let recopy = play.top();
        assert_ne!(recopy.object, copy.object);
        assert_ne!(recopy.object, original.object);
        assert_eq!(recopy.kind, original.kind);
        play.act(cast(4, Target::Object(copy.object)));
        play.resolve();
        assert_eq!(play.view().stack, vec![original, recopy]);
        play.resolve();
        play.resolve();
        assert_eq!(play.view().turn.unwrap().spells_cast, [3, 0]);
        play.record("untargeted-trigger-copy-of-copy", [26, 20]);
    }
}

#[test]
fn untargeted_activated_copy_searches_for_its_controller_without_repaying() {
    let defs = Definitions::from([
        (
            "Tideglass Trail".into(),
            Definition::FetchLand {
                types: [BasicLandType::Island].into(),
            },
        ),
        ("Mirror Gesture".into(), copier(1, true)),
        (
            "Tideglass Shoal".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
    ]);
    let mut play = Play::new(
        &defs,
        &[
            ("Tideglass Trail", A, Zone::Battlefield),
            ("Mirror Gesture", B, Zone::Hand),
            ("Tideglass Shoal", A, Zone::Library),
            ("Tideglass Shoal", B, Zone::Library),
        ],
    );
    play.act(Action::ActivateFetch { source: Id(1) });
    let original = play.top();
    play.act(Action::Pass);
    play.act(cast(2, Target::Object(original.object)));
    play.resolve();

    let copy = play.top();
    assert_ne!(copy.object, original.object);
    assert_eq!(copy.kind, original.kind);
    assert_eq!(copy.controller, B);
    for (actor, card) in [(B, Id(4)), (A, Id(3))] {
        play.resolve();
        let Some(ResolutionPrompt::SearchLand { cards, .. }) =
            play.game.resolution_prompt(actor).unwrap()
        else {
            panic!("expected a separate search choice for {actor:?}");
        };
        assert_eq!(cards.iter().map(|o| o.id).collect::<Vec<_>>(), [card]);
        play.act(Action::Resolve {
            choice: ResolutionChoice::SearchLand { card: Some(card) },
        });
        assert!(play.view().resolving.is_none());
    }
    let view = play.view();
    assert_eq!(view.turn.unwrap().spells_cast, [0, 1]);
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .filter(|o| o.card == "Tideglass Trail")
            .count(),
        1
    );
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .filter(|o| o.card == "Tideglass Shoal" && o.zone == Zone::Battlefield)
            .count(),
        2
    );
    play.record("untargeted-activated-copy-and-independent-search", [19, 20]);
}
