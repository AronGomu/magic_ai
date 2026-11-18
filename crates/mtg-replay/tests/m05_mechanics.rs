use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Recording, Source};

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn enchantment(rules: impl IntoIterator<Item = StaticAbility>) -> Definition {
    Definition::Enchantment {
        cost: ManaCost::default(),
        static_abilities: rules.into_iter().collect(),
        cast_triggers: vec![],
        enter_triggers: vec![],
    }
}

fn creature(abilities: CreatureAbilities) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 20,
        },
        keywords: Default::default(),
        abilities,
    }
}

fn spell(instructions: Vec<Instruction>) -> Definition {
    Definition::Spell {
        timing: SpellTiming::Instant,
        cost: ManaCost::default(),
        instructions,
    }
}

fn instant(effect: Effect) -> Definition {
    Definition::Instant {
        cost: ManaCost::default(),
        effect,
    }
}

struct Scenario<'a> {
    game: Game<'a>,
    defs: &'a Definitions,
    setup: Setup,
    decisions: Vec<Decision>,
}

impl<'a> Scenario<'a> {
    fn new(defs: &'a Definitions, active: Player, objects: Vec<SetupObject>) -> Self {
        let setup = Setup {
            active,
            life: [20; 2],
            objects,
        };
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            defs,
            setup,
            decisions: vec![],
        }
    }

    fn act(&mut self, actor: Player, action: Action) {
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
    }

    fn resolve(&mut self) {
        for _ in 0..2 {
            self.act(self.game.decision_actor().unwrap(), Action::Pass);
        }
    }

    fn cast(&mut self, spell: u64, target: u64) {
        self.act(
            self.setup.active,
            Action::Cast {
                spell: ObjectId(spell),
                target: Target::Object(ObjectId(target)),
                payment: [0; 6],
            },
        );
        self.resolve();
    }

    fn prompt(&self, actor: Player) -> ReplacementPrompt {
        assert_eq!(self.game.decision_actor(), Some(actor));
        assert_eq!(
            self.game.replacement_prompt(actor.opponent()),
            Err(Error::Priority)
        );
        let snapshot = self.game.snapshot();
        let decoded: Snapshot =
            serde_json::from_slice(&serde_json::to_vec(snapshot).unwrap()).unwrap();
        assert_eq!(&decoded, snapshot);
        self.game.replacement_prompt(actor).unwrap().unwrap()
    }

    fn choose(&mut self, prompt: &ReplacementPrompt, effect: ReplacementId) {
        let action = Action::ChooseReplacement { effect };
        let before = self.game.snapshot().clone();
        assert_eq!(
            self.game.act(prompt.actor.opponent(), &action),
            Err(Error::Priority)
        );
        assert_eq!(
            self.game.act(prompt.actor, &Action::Pass),
            Err(Error::PendingDecision)
        );
        let bogus = Action::ChooseReplacement {
            effect: ReplacementId {
                source: ObjectId(u64::MAX),
                ..effect
            },
        };
        assert_eq!(self.game.act(prompt.actor, &bogus), Err(Error::Choice));
        assert_eq!(self.game.snapshot(), &before);
        self.act(prompt.actor, action);
    }

    fn verify(self, name: &str, progress: Progress) -> Recording {
        let view = self.game.observe(A);
        assert_eq!(view.progress, progress);
        let case = Case {
            schema: 5,
            name: name.into(),
            flow: Flow::Turns,
            source: Source {
                engine: "Magic_AI authored synthetic fixture".into(),
                revision: "m05-event-mechanics".into(),
                file: "crates/mtg-replay/tests/m05_mechanics.rs".into(),
                method: name.into(),
                license: "project-original".into(),
            },
            setup: Some(self.setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![rules::Expected {
                checkpoint: self.decisions.len(),
                life: view.state.life,
                stack_size: view.stack.len(),
                progress,
                step: None,
                creatures: Some(view.creatures),
                hand_sizes: Some(view.state.hand_sizes),
                library_sizes: Some(view.state.library_sizes),
            }],
            decisions: self.decisions,
        };
        let recording = rules::execute(&case, self.defs).unwrap();
        let bytes = serde_json::to_vec(&recording).unwrap();
        let decoded: Recording = serde_json::from_slice(&bytes).unwrap();
        rules::verify(&decoded, self.defs).unwrap();
        let mut old = decoded.clone();
        old.schema = 44;
        assert!(
            rules::verify(&old, self.defs)
                .unwrap_err()
                .contains("schema")
        );
        let mut tampered = decoded.clone();
        let prompt = tampered
            .checkpoints
            .iter_mut()
            .find_map(|cp| cp.replacement_prompt.as_mut())
            .unwrap();
        prompt.effects.reverse();
        assert!(rules::verify(&tampered, self.defs).is_err());
        if let Some(directory) = std::env::var_os("MAGIC_M05_MECHANICS_OUTPUT") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join(format!("{name}.json")), bytes).unwrap();
        }
        decoded
    }
}

#[test]
fn simultaneous_damage_uses_apnap_and_rechecks_the_remaining_effects() {
    let defs = Definitions::from([
        (
            "Insulated Sentinel".into(),
            creature(CreatureAbilities {
                static_abilities: [StaticAbility::PreventDamageToThis { amount: 2 }].into(),
                ..Default::default()
            }),
        ),
        (
            "Echo Lattice".into(),
            enchantment([StaticAbility::DoubleDamage]),
        ),
        (
            "Prism Lattice".into(),
            enchantment([StaticAbility::DoubleDamage]),
        ),
        (
            "Forked Pulse".into(),
            Definition::DividedCreatureDamage {
                timing: SpellTiming::Instant,
                cost: ManaCost::default(),
                amount: 8,
                minimum_targets: 2,
                alternative: None,
            },
        ),
    ]);
    let mut s = Scenario::new(
        &defs,
        B,
        vec![
            object("Insulated Sentinel", A, Zone::Battlefield),
            object("Insulated Sentinel", B, Zone::Battlefield),
            object("Echo Lattice", A, Zone::Battlefield),
            object("Prism Lattice", A, Zone::Battlefield),
            object("Forked Pulse", B, Zone::Hand),
        ],
    );
    s.act(
        B,
        Action::CastDividedDamage {
            spell: ObjectId(5),
            payment: CastPayment::Mana([0; 6]),
            assignments: [1, 2]
                .map(|target| DamageAllocation {
                    target: ObjectId(target),
                    amount: 4,
                })
                .to_vec(),
        },
    );
    let source = s.game.observe(B).stack[0].object;
    s.resolve();
    for (actor, target, prior_amount, first_source, second_source) in
        [(B, 2, 2, 2, 3), (A, 1, 8, 3, 4)]
    {
        for (amount, chosen, available) in [(4, first_source, 3), (prior_amount, second_source, 2)]
        {
            let prompt = s.prompt(actor);
            assert_eq!(
                prompt.event,
                ReplacementEvent::Damage {
                    damage: DamageEvent {
                        source,
                        target: Target::Object(ObjectId(target)),
                        amount,
                    }
                }
            );
            assert_eq!(prompt.effects.len(), available);
            for viewer in [A, B] {
                assert!(
                    s.game
                        .observe(viewer)
                        .creatures
                        .iter()
                        .all(|c| c.damage == 0)
                );
            }
            let effect = prompt
                .effects
                .iter()
                .find(|e| e.id.source == ObjectId(chosen))
                .unwrap()
                .id;
            s.choose(&prompt, effect);
        }
    }
    for viewer in [A, B] {
        assert_eq!(
            s.game
                .observe(viewer)
                .creatures
                .iter()
                .map(|c| c.damage)
                .collect::<Vec<_>>(),
            [14, 8]
        );
    }
    s.verify("simultaneous-damage-apnap", Progress::Active);
}

#[test]
fn regeneration_choices_resume_lethal_sbas_and_cannot_regenerate_destruction() {
    let defs = Definitions::from([
        ("Clay Ward".into(), instant(Effect::RegeneratePermanent)),
        ("Glass Ward".into(), instant(Effect::RegeneratePermanent)),
        ("Reservoir Beast".into(), creature(Default::default())),
        (
            "Crushing Wave".into(),
            instant(Effect::Damage { amount: 20 }),
        ),
        (
            "Sever the Thread".into(),
            instant(Effect::DestroyPermanent {
                can_regenerate: false,
            }),
        ),
    ]);
    let mut s = Scenario::new(
        &defs,
        A,
        vec![
            object("Reservoir Beast", B, Zone::Battlefield),
            object("Clay Ward", A, Zone::Hand),
            object("Glass Ward", A, Zone::Hand),
            object("Crushing Wave", A, Zone::Hand),
            object("Sever the Thread", A, Zone::Hand),
        ],
    );
    s.cast(2, 1);
    s.cast(3, 1);
    s.cast(4, 1);
    let prompt = s.prompt(B);
    assert_eq!(
        prompt.event,
        ReplacementEvent::Destroy {
            destroy: ObjectId(1)
        }
    );
    let shield = prompt
        .effects
        .iter()
        .find(|o| o.source_card == "Glass Ward")
        .unwrap()
        .id;
    s.choose(&prompt, shield);
    for viewer in [A, B] {
        let v = s.game.observe(viewer);
        assert_eq!(v.creatures[0].damage, 0);
        assert!(
            v.state
                .public_objects
                .iter()
                .find(|o| o.id == ObjectId(1))
                .unwrap()
                .tapped
        );
        assert_eq!(v.regeneration_shields.len(), 1);
        assert_eq!(v.regeneration_shields[0].source_card, "Clay Ward");
    }
    s.cast(5, 1);
    let v = s.game.observe(A);
    assert!(v.creatures.is_empty());
    assert!(v.regeneration_shields.is_empty());
    assert!(
        v.state
            .public_objects
            .iter()
            .any(|o| o.card == "Reservoir Beast"
                && o.zone == Zone::Graveyard
                && o.id != ObjectId(1))
    );
    s.verify("regeneration-choice-and-prohibition", Progress::Active);
}

#[test]
fn draw_replacement_routes_through_mill_journal_and_replaces_an_empty_draw() {
    let mut defs = Definitions::from([
        (
            "Dry Well".into(),
            enchantment([StaticAbility::ReplaceDraw {
                player: DrawPlayer::Opponent,
                replacement: DrawReplacement::Skip,
            }]),
        ),
        (
            "Grain Sieve".into(),
            enchantment([StaticAbility::ReplaceDraw {
                player: DrawPlayer::Opponent,
                replacement: DrawReplacement::Mill { count: 1 },
            }]),
        ),
        ("Recall Spindle".into(), enchantment([])),
        ("Ash Spindle".into(), enchantment([])),
        ("Page".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "Read Twice".into(),
            spell(vec![Instruction::Draw { count: 2 }]),
        ),
        (
            "Watchful Spore".into(),
            creature(CreatureAbilities {
                draw_watchers: vec![DrawWatcher {
                    player: DrawPlayer::Any,
                    except_first_in_own_draw_step: false,
                    ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
                }],
                ..Default::default()
            }),
        ),
    ]);
    for (source, counter) in [
        ("Recall Spindle", Some(mtg_core::CounterKind::Void)),
        ("Ash Spindle", None),
    ] {
        defs.set_graveyard_replacements(
            source,
            vec![GraveyardReplacement {
                player: ReplacementPlayer::Opponent,
                include_tokens: false,
                counter,
            }],
        )
        .unwrap();
    }
    let mut s = Scenario::new(
        &defs,
        B,
        vec![
            object("Dry Well", A, Zone::Battlefield),
            object("Grain Sieve", A, Zone::Battlefield),
            object("Recall Spindle", A, Zone::Battlefield),
            object("Ash Spindle", A, Zone::Battlefield),
            object("Watchful Spore", A, Zone::Battlefield),
            object("Read Twice", B, Zone::Hand),
            object("Page", B, Zone::Library),
        ],
    );
    s.act(
        B,
        Action::CastSpell {
            spell: ObjectId(6),
            payment: [0; 6],
        },
    );
    s.resolve();
    let spell_on_stack = s.game.observe(B).stack[0].object;
    for (expected, source) in [
        (ReplacementEvent::Draw { draw: B }, "Grain Sieve"),
        (
            ReplacementEvent::Zone {
                object: ObjectId(7),
                from: Zone::Library,
                destination: Zone::Graveyard,
            },
            "Recall Spindle",
        ),
        (ReplacementEvent::Draw { draw: B }, "Grain Sieve"),
        (
            ReplacementEvent::Zone {
                object: spell_on_stack,
                from: Zone::Stack,
                destination: Zone::Graveyard,
            },
            "Ash Spindle",
        ),
    ] {
        let prompt = s.prompt(B);
        assert_eq!(prompt.event, expected);
        assert_eq!(prompt.effects.len(), 2);
        assert!(s.game.observe(A).state.own_hand.is_empty());
        let effect = prompt
            .effects
            .iter()
            .find(|o| o.source_card == source)
            .unwrap()
            .id;
        s.choose(&prompt, effect);
    }
    let v = s.game.observe(B);
    assert_eq!(v.state.library_sizes, [0, 0]);
    assert_eq!(v.state.hand_sizes, [0, 0]);
    assert!(v.stack.is_empty());
    let exiled = v
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Page")
        .unwrap();
    assert_eq!(exiled.zone, Zone::Exile);
    assert_eq!(exiled.counters.get(&mtg_core::CounterKind::Void), Some(&1));
    s.verify("draw-replacement-nested-and-empty", Progress::Active);
}

#[test]
fn library_put_and_bounce_route_as_zone_moves() {
    let library = StaticAbility::ExileInsteadOfPuttingInHand {
        from: HandMoveOrigin::Library,
        player: ReplacementPlayer::Any,
    };
    let battlefield = StaticAbility::ExileInsteadOfPuttingInHand {
        from: HandMoveOrigin::Battlefield,
        player: ReplacementPlayer::Any,
    };
    let defs = Definitions::from([
        ("Pocket Gate".into(), enchantment([library, battlefield])),
        ("Archive Gate".into(), enchantment([library, battlefield])),
        ("Sample".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "Recall Study".into(),
            spell(vec![Instruction::Look {
                count: 1,
                choice: LookChoice::Keep { count: 1 },
            }]),
        ),
        (
            "Reverse Current".into(),
            instant(Effect::ReturnNonlandPermanentAndDrawIfControlled),
        ),
        ("Boulder".into(), creature(Default::default())),
    ]);
    let mut s = Scenario::new(
        &defs,
        B,
        vec![
            object("Pocket Gate", A, Zone::Battlefield),
            object("Archive Gate", A, Zone::Battlefield),
            object("Boulder", B, Zone::Battlefield),
            object("Recall Study", B, Zone::Hand),
            object("Reverse Current", B, Zone::Hand),
            object("Sample", B, Zone::Library),
            object("Sample", B, Zone::Library),
        ],
    );
    s.act(
        B,
        Action::CastSpell {
            spell: ObjectId(4),
            payment: [0; 6],
        },
    );
    s.resolve();
    s.act(
        B,
        Action::Resolve {
            choice: ResolutionChoice::Keep {
                hand: vec![ObjectId(6)],
                bottom: vec![],
            },
        },
    );
    let prompt = s.prompt(B);
    assert_eq!(
        prompt.event,
        ReplacementEvent::Zone {
            object: ObjectId(6),
            from: Zone::Library,
            destination: Zone::Hand
        }
    );
    let encoded = serde_json::to_string(&prompt).unwrap();
    assert!(!encoded.contains("Sample"));
    s.choose(&prompt, prompt.effects[0].id);
    assert_eq!(s.game.observe(B).state.hand_sizes, [0, 1]);
    s.cast(5, 3);
    let prompt = s.prompt(B);
    assert_eq!(
        prompt.event,
        ReplacementEvent::Zone {
            object: ObjectId(3),
            from: Zone::Battlefield,
            destination: Zone::Hand
        }
    );
    s.choose(&prompt, prompt.effects[1].id);
    let view = s.game.observe(B);
    assert_eq!(view.state.library_sizes, [0, 0]);
    assert_eq!(view.state.hand_sizes, [0, 1]);
    assert_eq!(view.state.own_hand[0].card, "Sample");
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Boulder" && o.zone == Zone::Exile && o.id != ObjectId(3))
    );
    s.verify("put-bounce-and-draw", Progress::Active);
}
