use Player::{One as A, Two as B};
use mtg_core::{CounterKind, ObjectId, Player, PlayerCounterKind, Zone, game::*};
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

    fn cast_instructions(&mut self, id: u64) {
        self.act(
            self.setup.active,
            Action::CastSpell {
                spell: ObjectId(id),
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
        for schema in [44, 45, 46, 47, 48, 49] {
            let mut old = decoded.clone();
            old.schema = schema;
            assert!(
                rules::verify(&old, self.defs)
                    .unwrap_err()
                    .contains("schema")
            );
        }
        let mut tampered = decoded.clone();
        if let Some(prompt) = tampered
            .checkpoints
            .iter_mut()
            .find_map(|cp| cp.replacement_prompt.as_mut())
        {
            if let ReplacementEvent::DamageShield { damage_shield } = &mut prompt.event {
                damage_shield.packets[0].amount += 1;
            } else if let ReplacementEvent::EntryCopy { entry_copy, .. } = &mut prompt.event {
                entry_copy.push(ObjectId(u64::MAX));
            } else if prompt.confirm {
                prompt.confirm = false;
            } else {
                prompt.effects.reverse();
            }
            assert!(rules::verify(&tampered, self.defs).is_err());
        }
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
                    draw_number: None,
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
        (
            "Pocket Gate".into(),
            enchantment([library.clone(), battlefield.clone()]),
        ),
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

fn shield(target: Target, remaining: u32) -> Instruction {
    Instruction::ReplaceDamageUntilEndOfTurn {
        target,
        kind: DamageReplacementKind::Shield {
            remaining,
            from_colors: None,
        },
    }
}

fn redirect(target: Target, to: Target) -> Instruction {
    Instruction::ReplaceDamageUntilEndOfTurn {
        target,
        kind: DamageReplacementKind::Redirect { to },
    }
}

#[test]
fn combat_shield_allocates_across_sources_before_redirecting_actual_damage() {
    let mut radiant = creature(CreatureAbilities::default());
    let Definition::Creature { keywords, .. } = &mut radiant else {
        unreachable!()
    };
    keywords.insert(Keyword::Lifelink);
    let mut defs = Definitions::from([
        ("Radiant Scout".into(), radiant),
        ("Ink Scout".into(), creature(CreatureAbilities::default())),
        (
            "Echo Array".into(),
            enchantment([StaticAbility::DoubleDamage]),
        ),
        (
            "Mirror Ward".into(),
            spell(vec![
                shield(Target::Player(B), 2),
                redirect(Target::Player(B), Target::Player(A)),
            ]),
        ),
    ]);
    defs.set_combat_damage_player_abilities(
        "Ink Scout",
        vec![CombatDamagePlayerAbility::AddCounters {
            kind: PlayerCounterKind::Rad,
            amount: CombatDamageAmount::Dealt,
        }],
    )
    .unwrap();
    let mut s = Scenario::new(
        &defs,
        A,
        vec![
            object("Radiant Scout", A, Zone::Battlefield),
            object("Ink Scout", A, Zone::Battlefield),
            object("Echo Array", A, Zone::Battlefield),
            object("Mirror Ward", A, Zone::Hand),
        ],
    );
    s.cast_instructions(4);
    let player = Target::Player(B);
    s.resolve(); // Beginning of combat
    s.resolve(); // Declare attackers
    s.act(
        A,
        Action::DeclareAttacks {
            attacks: [1, 2]
                .map(|id| Attack {
                    attacker: ObjectId(id),
                    destination: player,
                })
                .to_vec(),
        },
    );
    s.resolve();
    s.act(B, Action::DeclareBlockers { blocks: vec![] });
    s.resolve();
    s.act(
        A,
        Action::AssignCombatDamage {
            assignments: [1, 2]
                .map(|id| DamageAssignment {
                    source: ObjectId(id),
                    damage: vec![DamagePortion {
                        recipient: player,
                        amount: 2,
                    }],
                })
                .to_vec(),
        },
    );
    s.act(
        B,
        Action::AssignCombatDamage {
            assignments: vec![],
        },
    );

    let prompt = s.prompt(B);
    assert!(matches!(prompt.event, ReplacementEvent::DamageBatch { .. }));
    let double_ink = prompt
        .effects
        .iter()
        .find(|option| {
            option.source_card == "Echo Array"
                && option
                    .damage
                    .is_some_and(|damage| damage.source == ObjectId(2))
        })
        .unwrap();
    s.choose(&prompt, double_ink.id);

    let prompt = s.prompt(B);
    let ward = prompt
        .effects
        .iter()
        .find(|option| option.damage.is_none())
        .unwrap();
    assert_eq!(ward.source_card, "Mirror Ward");
    s.choose(&prompt, ward.id);

    let prompt = s.prompt(B);
    assert_eq!(
        prompt.event,
        ReplacementEvent::DamageShield {
            damage_shield: DamageShieldAllocation {
                amount: 2,
                packets: [(1, 2), (2, 4)]
                    .map(|(source, amount)| DamageEvent {
                        source: ObjectId(source),
                        target: player,
                        amount,
                    })
                    .to_vec(),
            },
        }
    );
    let before = s.game.snapshot().clone();
    let split = Action::AllocateDamageShield {
        amounts: vec![1, 1],
    };
    assert_eq!(s.game.act(A, &split), Err(Error::Priority));
    assert_eq!(
        s.game.act(
            B,
            &Action::ChooseReplacement {
                effect: prompt.effects[0].id
            }
        ),
        Err(Error::Choice)
    );
    for amounts in [
        vec![2],
        vec![3, 0],
        vec![2, 1],
        vec![1, 0],
        vec![0, u32::MAX],
    ] {
        assert_eq!(
            s.game.act(B, &Action::AllocateDamageShield { amounts }),
            Err(Error::Choice)
        );
    }
    assert_eq!(s.game.snapshot(), &before);
    for viewer in [A, B] {
        let view = s.game.observe(viewer);
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(view.damage_replacements.len(), 2);
    }
    s.act(B, split);

    let prompt = s.prompt(B);
    assert_eq!(
        prompt.event,
        ReplacementEvent::Damage {
            damage: DamageEvent {
                source: ObjectId(1),
                target: player,
                amount: 1,
            }
        }
    );
    assert_eq!(s.game.observe(B).state.life, [20; 2]);
    assert_eq!(s.game.observe(B).damage_replacements.len(), 2);
    let mirror = prompt
        .effects
        .iter()
        .find(|option| option.source_card == "Mirror Ward")
        .unwrap();
    s.choose(&prompt, mirror.id);
    assert_eq!(s.game.observe(B).state.life, [17, 20]);
    s.resolve(); // Ink Scout applies the actual combat damage as counters.
    for viewer in [A, B] {
        let view = s.game.observe(viewer);
        assert_eq!(
            view.state.player_counters[A.index()][&PlayerCounterKind::Rad],
            3
        );
        assert!(view.state.player_counters[B.index()].is_empty());
        assert_eq!(view.damage_replacements.len(), 1);
    }
    let mut record = s.verify("combat-shield-allocation", Progress::Active);
    let prompt = record
        .checkpoints
        .iter_mut()
        .filter_map(|cp| cp.replacement_prompt.as_mut())
        .find(|p| matches!(p.event, ReplacementEvent::DamageShield { .. }))
        .unwrap();
    let ReplacementEvent::DamageShield { damage_shield } = &mut prompt.event else {
        unreachable!()
    };
    damage_shield.packets.swap(0, 1);
    assert!(rules::verify(&record, &defs).is_err());
}

#[test]
fn redirected_damage_uses_the_new_controller_and_preserves_indestructibility() {
    let sentinel = Target::Object(ObjectId(1));
    let mut defender = creature(CreatureAbilities::default());
    let Definition::Creature {
        keywords, stats, ..
    } = &mut defender
    else {
        unreachable!()
    };
    keywords.insert(Keyword::Indestructible);
    *stats = Stats::Fixed {
        power: 2,
        toughness: 2,
    };
    let mut defs = Definitions::from([
        ("Unyielding Sentinel".into(), defender),
        (
            "Echo Array".into(),
            enchantment([StaticAbility::DoubleDamage]),
        ),
        (
            "Routing Ward".into(),
            spell(vec![
                redirect(Target::Player(B), sentinel),
                Instruction::ReplaceDamageUntilEndOfTurn {
                    target: sentinel,
                    kind: DamageReplacementKind::Shield {
                        remaining: 2,
                        from_colors: Some([Color::Red].into()),
                    },
                },
            ]),
        ),
        ("Red Flare".into(), instant(Effect::Damage { amount: 3 })),
        ("Silver Flare".into(), instant(Effect::Damage { amount: 1 })),
        ("Mending Ward".into(), instant(Effect::RegeneratePermanent)),
    ]);
    defs.set_color_indicator("Red Flare", [Color::Red].into())
        .unwrap();
    let mut s = Scenario::new(
        &defs,
        A,
        vec![
            object("Unyielding Sentinel", A, Zone::Battlefield),
            object("Echo Array", B, Zone::Battlefield),
            object("Routing Ward", A, Zone::Hand),
            object("Red Flare", A, Zone::Hand),
            object("Silver Flare", A, Zone::Hand),
            object("Mending Ward", A, Zone::Hand),
        ],
    );
    s.cast(6, 1);
    s.cast_instructions(3);
    for (id, amount) in [(5, 1), (4, 3)] {
        s.act(
            A,
            Action::Cast {
                spell: ObjectId(id),
                target: Target::Player(B),
                payment: [0; 6],
            },
        );
        let object = s.game.observe(A).stack[0].object;
        s.resolve();
        let prompt = s.prompt(B);
        assert_eq!(
            prompt.event,
            ReplacementEvent::Damage {
                damage: DamageEvent {
                    source: object,
                    target: Target::Player(B),
                    amount,
                }
            }
        );
        let routing = prompt
            .effects
            .iter()
            .find(|option| option.source_card == "Routing Ward")
            .unwrap();
        s.choose(&prompt, routing.id);
        if id == 4 {
            let prompt = s.prompt(A);
            assert_eq!(
                prompt.event,
                ReplacementEvent::Damage {
                    damage: DamageEvent {
                        source: object,
                        target: sentinel,
                        amount,
                    }
                }
            );
            let shield = prompt
                .effects
                .iter()
                .find(|option| option.source_card == "Routing Ward")
                .unwrap();
            s.choose(&prompt, shield.id);
        } else {
            assert!(s.game.replacement_prompt(A).unwrap().is_none());
            assert_eq!(s.game.observe(A).damage_replacements.len(), 2);
        }
    }
    let view = s.game.observe(A);
    assert_eq!(view.state.life, [20; 2]);
    assert_eq!(view.creatures[0].damage, 4);
    assert_eq!(view.regeneration_shields.len(), 1);
    assert!(
        !view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == ObjectId(1))
            .unwrap()
            .tapped
    );
    s.verify("redirected-indestructible-damage", Progress::Active);
}

#[test]
fn finite_shields_and_redirection_track_counters_bypass_and_departure() {
    let player = Target::Player(B);
    let walker = Target::Object(ObjectId(1));
    let battle = Target::Object(ObjectId(2));
    let defs = Definitions::from([
        (
            "Kite Pilot".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost::default(),
                loyalty: 7,
                static_abilities: Default::default(),
            },
        ),
        (
            "Training Rampart".into(),
            Definition::NonSiegeBattle {
                cost: ManaCost::default(),
                defense: 5,
            },
        ),
        (
            "Turning Ward".into(),
            spell(vec![redirect(player, walker), shield(walker, 3)]),
        ),
        (
            "Relay Ward".into(),
            spell(vec![redirect(walker, battle), shield(battle, 2)]),
        ),
        ("Small Flare".into(), instant(Effect::Damage { amount: 2 })),
        ("Large Flare".into(), instant(Effect::Damage { amount: 3 })),
        (
            "Lift Away".into(),
            instant(Effect::ReturnNonlandPermanentAndDrawIfControlled),
        ),
        (
            "Unyielding Flame".into(),
            enchantment([StaticAbility::DamageCantBePrevented]),
        ),
    ]);
    for bypass in [false, true] {
        let mut objects = vec![
            object("Kite Pilot", B, Zone::Battlefield),
            object("Training Rampart", A, Zone::Battlefield),
            object("Turning Ward", A, Zone::Hand),
            object("Relay Ward", A, Zone::Hand),
            object("Small Flare", A, Zone::Hand),
            object("Large Flare", A, Zone::Hand),
            object("Lift Away", A, Zone::Hand),
            object("Small Flare", A, Zone::Hand),
            object("Small Flare", B, Zone::Library),
        ];
        if bypass {
            objects.push(object("Unyielding Flame", A, Zone::Battlefield));
        }
        let mut s = Scenario::new(&defs, A, objects);
        s.cast_instructions(3);
        s.act(
            A,
            Action::Cast {
                spell: ObjectId(5),
                target: player,
                payment: [0; 6],
            },
        );
        s.resolve();
        let view = s.game.observe(A);
        let pilot = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == ObjectId(1))
            .unwrap();
        assert_eq!(
            pilot.counters[&CounterKind::Loyalty],
            if bypass { 5 } else { 7 }
        );
        assert_eq!(
            view.damage_replacements[1].kind,
            DamageReplacementKind::Shield {
                remaining: if bypass { 3 } else { 1 },
                from_colors: None,
            }
        );

        s.cast_instructions(4);
        s.act(
            A,
            Action::Cast {
                spell: ObjectId(6),
                target: player,
                payment: [0; 6],
            },
        );
        s.resolve();
        if !bypass {
            let prompt = s.prompt(B);
            assert!(matches!(prompt.event, ReplacementEvent::Damage {
                damage: DamageEvent { target, amount: 3, .. },
            } if target == walker));
            let relay = prompt
                .effects
                .iter()
                .find(|o| o.source_card == "Relay Ward")
                .unwrap();
            s.choose(&prompt, relay.id);
        }
        let view = s.game.observe(B);
        let rampart = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == ObjectId(2))
            .unwrap();
        assert_eq!(
            rampart.counters[&CounterKind::Defense],
            if bypass { 2 } else { 4 }
        );
        assert_eq!(view.state.life, [20; 2]);

        s.cast(7, 1);
        assert!(s.game.observe(A).damage_replacements.iter().all(|effect| {
            effect.target == battle && matches!(effect.kind, DamageReplacementKind::Shield { .. })
        }));
        s.act(
            A,
            Action::Cast {
                spell: ObjectId(8),
                target: player,
                payment: [0; 6],
            },
        );
        s.resolve();
        assert_eq!(s.game.observe(A).state.life, [20, 18]);

        // Reaching the following upkeep clears the unused bypassed shield.
        for _ in 0..30 {
            if s.game.observe(A).turn.unwrap().number == 2 {
                break;
            }
            let actor = s.game.decision_actor().unwrap();
            let action = match s.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(_)) => Action::DeclareAttacks { attacks: vec![] },
                Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
                Some(TurnPrompt::CombatDamage(_)) => Action::AssignCombatDamage {
                    assignments: vec![],
                },
                Some(prompt) => panic!("unexpected {prompt:?}"),
                None => Action::Pass,
            };
            s.act(actor, action);
        }
        let view = s.game.observe(B);
        assert_eq!(view.turn.unwrap().number, 2);
        assert!(view.damage_replacements.is_empty());
        s.verify(
            if bypass {
                "redirected-counters-bypass"
            } else {
                "redirected-counters"
            },
            Progress::Active,
        );
    }
}

#[test]
fn entry_control_priority_changes_the_chooser_before_devour_and_tapped_entry() {
    let defs = Definitions::from([
        (
            "Taker".into(),
            enchantment([StaticAbility::ControlOpponentCreatureEntry]),
        ),
        (
            "Terrain".into(),
            enchantment([StaticAbility::PermanentsEnterTapped {
                card_type: Some(CardType::Creature),
                controller: EntryController::You,
            }]),
        ),
        ("Body".into(), creature(CreatureAbilities::default())),
        (
            "Grazer".into(),
            creature(CreatureAbilities {
                static_abilities: [StaticAbility::Devour { multiplier: 2 }].into(),
                ..Default::default()
            }),
        ),
    ]);
    let mut case = Scenario::new(
        &defs,
        A,
        vec![
            object("Taker", B, Zone::Battlefield),
            object("Taker", B, Zone::Battlefield),
            object("Terrain", B, Zone::Battlefield),
            object("Body", A, Zone::Battlefield),
            object("Body", B, Zone::Battlefield),
            object("Grazer", A, Zone::Hand),
        ],
    );
    case.act(
        A,
        Action::CastCreature {
            spell: ObjectId(6),
            payment: [0; 6],
        },
    );
    case.resolve();
    let first = case.prompt(A);
    assert_eq!(
        first
            .effects
            .iter()
            .map(|o| o.id.source)
            .collect::<Vec<_>>(),
        [ObjectId(1), ObjectId(2)]
    );
    case.choose(&first, first.effects[1].id);
    let second = case.prompt(B);
    assert_eq!(second.event, first.event);
    assert_eq!(second.effects.len(), 2);
    assert_eq!(second.effects[0].id.source, ObjectId(3));
    case.choose(&second, second.effects[0].id);
    let Some(ResolutionPrompt::Devour(devour)) = case.game.resolution_prompt(B).unwrap() else {
        panic!("the new controller must make the devour choice");
    };
    assert_eq!(devour.candidates, vec![ObjectId(5)]);
    assert!(
        case.game
            .observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == ObjectId(5))
    );
    case.act(
        B,
        Action::Resolve {
            choice: ResolutionChoice::Devour {
                creatures: devour.candidates,
            },
        },
    );
    for viewer in [A, B] {
        let view = case.game.observe(viewer);
        let entrant = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Grazer")
            .unwrap();
        assert_eq!(
            (entrant.owner, entrant.controller, entrant.tapped),
            (A, B, true)
        );
        assert_eq!(entrant.counters[&CounterKind::PlusOnePlusOne], 2);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == ObjectId(4))
        );
    }
    case.verify("entry-control-priority-and-devour", Progress::Active);
}

#[test]
fn redirected_draw_rechecks_the_new_drawer_and_attributes_empty_draw_at_sba() {
    let take = StaticAbility::ReplaceDraw {
        player: DrawPlayer::Opponent,
        replacement: DrawReplacement::DrawForController {
            except_first_in_own_draw_step: false,
        },
    };
    let exile = StaticAbility::ReplaceDraw {
        player: DrawPlayer::You,
        replacement: DrawReplacement::ExileTop,
    };
    let defs = Definitions::from([
        ("Take".into(), enchantment([take])),
        ("Divert".into(), enchantment([exile])),
        (
            "Draw".into(),
            spell(vec![
                Instruction::Draw { count: 1 },
                Instruction::GainLife { amount: 2 },
            ]),
        ),
        ("Land".into(), Definition::BasicLand { mana: Mana::Green }),
    ]);
    for (exile_draw, has_top_card, suffix, progress) in [
        (true, false, "empty-exile", Progress::Active),
        (true, true, "exile-top", Progress::Active),
        (false, false, "empty-loss", Progress::Winner(A)),
    ] {
        let mut objects = vec![
            object("Take", B, Zone::Battlefield),
            object("Divert", A, Zone::Battlefield),
            object("Draw", A, Zone::Hand),
            object("Land", A, Zone::Library),
        ];
        if exile_draw {
            objects.extend([
                object("Divert", B, Zone::Battlefield),
                object("Divert", B, Zone::Battlefield),
            ]);
        }
        if has_top_card {
            objects.push(object("Land", B, Zone::Library));
        }
        let mut case = Scenario::new(&defs, A, objects);
        case.cast_instructions(3);
        let first = case.prompt(A);
        assert_eq!(first.event, ReplacementEvent::Draw { draw: A });
        case.choose(&first, first.effects[0].id);
        if exile_draw {
            let second = case.prompt(B);
            assert_eq!(second.event, ReplacementEvent::Draw { draw: B });
            assert_eq!(case.game.observe(A).progress, Progress::Active);
            case.choose(&second, second.effects[0].id);
        }
        let view = case.game.observe(A);
        assert_eq!(view.state.library_sizes, [1, 0]);
        assert_eq!(view.state.hand_sizes, [0, 0]);
        assert_eq!(view.state.life, [22, 20]);
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .any(|object| object.owner == B
                    && object.card == "Land"
                    && object.zone == Zone::Exile),
            has_top_card
        );
        case.verify(&format!("redirected-draw-{suffix}"), progress);
    }
}

#[test]
fn graveyard_return_is_a_replaceable_move_to_hand() {
    let defs = Definitions::from([
        (
            "Diversion".into(),
            enchantment([StaticAbility::ExileInsteadOfPuttingInHand {
                from: HandMoveOrigin::Graveyard,
                player: ReplacementPlayer::Opponent,
            }]),
        ),
        ("Recall".into(), instant(Effect::ReturnGraveyardSpell)),
        ("Spark".into(), instant(Effect::Damage { amount: 1 })),
    ]);
    let mut case = Scenario::new(
        &defs,
        A,
        vec![
            object("Diversion", B, Zone::Battlefield),
            object("Diversion", B, Zone::Battlefield),
            object("Recall", A, Zone::Hand),
            object("Spark", A, Zone::Graveyard),
        ],
    );
    case.cast(3, 4);
    let prompt = case.prompt(A);
    assert_eq!(
        prompt.event,
        ReplacementEvent::Zone {
            object: ObjectId(4),
            from: Zone::Graveyard,
            destination: Zone::Hand,
        }
    );
    case.choose(&prompt, prompt.effects[1].id);
    let view = case.game.observe(B);
    assert_eq!(view.state.hand_sizes, [0, 0]);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Spark" && o.zone == Zone::Exile && o.id != ObjectId(4))
    );
    case.verify("graveyard-return-to-exile", Progress::Active);
}

#[test]
fn simultaneous_token_entry_choices_use_the_new_controller_and_keep_token_owner() {
    let defs = Definitions::from([
        (
            "Taker".into(),
            enchantment([StaticAbility::ControlOpponentCreatureEntry]),
        ),
        (
            "Terrain".into(),
            enchantment([StaticAbility::PermanentsEnterTapped {
                card_type: Some(CardType::Creature),
                controller: EntryController::You,
            }]),
        ),
        (
            "Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                colors: Default::default(),
                subtypes: Default::default(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
        (
            "Maker".into(),
            spell(vec![Instruction::CreateTokens {
                token: "Token".into(),
                count: 2,
            }]),
        ),
    ]);
    let mut case = Scenario::new(
        &defs,
        A,
        vec![
            object("Taker", B, Zone::Battlefield),
            object("Terrain", B, Zone::Battlefield),
            object("Terrain", B, Zone::Battlefield),
            object("Maker", A, Zone::Hand),
        ],
    );
    case.cast_instructions(4);
    for index in 0..2 {
        let prompt = case.prompt(B);
        assert_eq!(
            prompt.event,
            ReplacementEvent::TokenEntry {
                token_entry: "Token".into(),
                token_index: index
            }
        );
        assert!(
            !case
                .game
                .observe(B)
                .state
                .public_objects
                .iter()
                .any(|o| o.token)
        );
        case.choose(&prompt, prompt.effects[index].id);
    }
    let view = case.game.observe(A);
    let tokens: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.token)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|o| o.owner == A && o.controller == B && o.tapped)
    );
    case.verify("simultaneous-token-entry", Progress::Active);
}

#[test]
fn optional_draw_consent_is_per_draw_and_keeps_the_top_card_private_until_commit() {
    let defs = Definitions::from([
        (
            "Ledger Prism".into(),
            enchantment([StaticAbility::MayReplaceDraw {
                player: DrawPlayer::You,
                replacement: DrawReplacement::ExileTop,
            }]),
        ),
        (
            "Review Notes".into(),
            spell(vec![Instruction::Draw { count: 2 }]),
        ),
        (
            "Sealed Leaf".into(),
            Definition::BasicLand { mana: Mana::Green },
        ),
        (
            "Sealed Reed".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
    ]);

    let mut case = Scenario::new(
        &defs,
        A,
        vec![
            object("Ledger Prism", A, Zone::Battlefield),
            object("Review Notes", A, Zone::Hand),
            object("Sealed Leaf", A, Zone::Library),
            object("Sealed Reed", A, Zone::Library),
        ],
    );
    case.cast_instructions(2);
    let prompt = case.prompt(A);
    assert!(prompt.confirm);
    assert_eq!(prompt.event, ReplacementEvent::Draw { draw: A });
    let effect = prompt.effects[0].id;
    let accept = Action::ConfirmReplacement {
        effect,
        accept: true,
    };
    let decline = Action::ConfirmReplacement {
        effect,
        accept: false,
    };
    let before = case.game.snapshot().clone();
    assert_eq!(case.game.act(B, &decline), Err(Error::Priority));
    assert_eq!(
        case.game.act(A, &Action::ChooseReplacement { effect }),
        Err(Error::Choice)
    );
    assert_eq!(
        case.game.act(
            A,
            &Action::ConfirmReplacement {
                effect: ReplacementId {
                    ability: 99,
                    ..effect
                },
                accept: true,
            }
        ),
        Err(Error::Choice)
    );
    assert_eq!(case.game.snapshot(), &before);
    for viewer in [A, B] {
        let serialized = serde_json::to_string(&(case.game.observe(viewer), &prompt)).unwrap();
        assert!(!serialized.contains("Sealed"));
    }

    case.act(A, decline);
    assert_eq!(case.prompt(A), prompt);
    case.act(A, accept);

    let own = case.game.observe(A);
    assert_eq!(own.state.own_hand[0].card, "Sealed Leaf");
    let other = case.game.observe(B);
    assert_eq!(other.state.hand_sizes, [1, 0]);
    assert!(
        other
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Sealed Reed" && o.zone == Zone::Exile)
    );
    assert!(
        !serde_json::to_string(&other)
            .unwrap()
            .contains("Sealed Leaf")
    );

    let recording = case.verify("optional-draw-decline-then-accept", Progress::Active);
    let mut tampered = recording.clone();
    let response = tampered
        .case
        .decisions
        .iter_mut()
        .find_map(|d| match &mut d.action {
            Action::ConfirmReplacement { accept, .. } => Some(accept),
            _ => None,
        })
        .unwrap();
    *response = true;
    assert!(rules::verify(&tampered, &defs).is_err());
}

#[test]
fn declining_optional_draw_leaves_competing_replacement_and_empty_draw_uses_sba() {
    let defs = Definitions::from([
        (
            "Quiet Lens".into(),
            enchantment([StaticAbility::MayReplaceDraw {
                player: DrawPlayer::Any,
                replacement: DrawReplacement::Skip,
            }]),
        ),
        (
            "Reroute Lens".into(),
            enchantment([StaticAbility::ReplaceDraw {
                player: DrawPlayer::Opponent,
                replacement: DrawReplacement::DrawForController {
                    except_first_in_own_draw_step: false,
                },
            }]),
        ),
        (
            "Two Tasks".into(),
            spell(vec![
                Instruction::Draw { count: 1 },
                Instruction::GainLife { amount: 2 },
            ]),
        ),
        ("Reserve".into(), Definition::BasicLand { mana: Mana::Red }),
    ]);
    for (competing, accept, name, progress) in [
        (
            true,
            false,
            "optional-draw-decline-then-redirect",
            Progress::Active,
        ),
        (
            true,
            true,
            "optional-draw-accept-over-redirect",
            Progress::Active,
        ),
        (
            false,
            false,
            "optional-draw-decline-empty-loss",
            Progress::Winner(B),
        ),
        (false, true, "optional-draw-accept-empty", Progress::Active),
    ] {
        let mut objects = vec![
            object("Quiet Lens", A, Zone::Battlefield),
            object("Two Tasks", A, Zone::Hand),
            object("Reserve", B, Zone::Library),
        ];
        if competing {
            objects.push(object("Reroute Lens", B, Zone::Battlefield));
        }
        let mut case = Scenario::new(&defs, A, objects);
        case.cast_instructions(2);
        let prompt = case.prompt(A);
        let effect = prompt.effects[0].id;
        let action = Action::ConfirmReplacement { effect, accept };
        if competing {
            assert_eq!(prompt.effects.len(), 2);
            assert!(!prompt.confirm);
            assert_eq!(case.game.act(A, &action), Err(Error::Choice));
            case.choose(&prompt, effect);
        }
        assert!(case.prompt(A).confirm);
        assert_eq!(case.game.observe(A).progress, Progress::Active);
        case.act(A, action);
        let view = case.game.observe(B);
        assert_eq!(view.state.life, [22, 20]);
        assert_eq!(
            view.state.hand_sizes,
            [0, usize::from(competing && !accept)]
        );
        case.verify(name, progress);
    }
}

#[test]
fn departed_ability_source_keeps_controller_and_damage_traits_through_redirection() {
    let victim = Target::Object(ObjectId(2));
    let mut source = creature(CreatureAbilities {
        static_abilities: [StaticAbility::ThisDamageCantBePrevented].into(),
        ..Default::default()
    });
    let Definition::Creature { keywords, .. } = &mut source else {
        unreachable!()
    };
    keywords.insert(Keyword::Deathtouch);
    let sigil = Definition::Equipment {
        cost: ManaCost::default(),
        equip_cost: ManaCost::default(),
        power: 0,
        toughness: 0,
        keywords: [Keyword::Lifelink].into(),
        cast_triggers: vec![],
    };
    let mut defs = Definitions::from([
        ("Briar Relay".into(), source),
        (
            "Granite Screen".into(),
            creature(CreatureAbilities {
                static_abilities: [StaticAbility::PreventDamageToThis { amount: 4 }].into(),
                ..Default::default()
            }),
        ),
        (
            "Prism Ward".into(),
            spell(vec![redirect(Target::Player(B), victim), shield(victim, 3)]),
        ),
        ("Feed Sigil".into(), sigil),
    ]);
    defs.set_sacrifice_ability(
        "Briar Relay",
        SacrificeAbility {
            tap: false,
            sacrifice_source: true,
            cost: ManaCost::default(),
            subtype: String::new(),
            instructions: vec![Instruction::Damage {
                target: Target::Player(B),
                amount: 1,
            }],
        },
    )
    .unwrap();
    let mut case = Scenario::new(
        &defs,
        A,
        vec![
            object("Briar Relay", A, Zone::Battlefield),
            object("Granite Screen", B, Zone::Battlefield),
            object("Prism Ward", A, Zone::Hand),
            object("Feed Sigil", A, Zone::Battlefield),
        ],
    );
    case.cast_instructions(3);
    case.act(
        A,
        Action::Equip {
            source: ObjectId(4),
            target: ObjectId(1),
            payment: [0; 6],
        },
    );
    case.resolve();
    case.act(
        A,
        Action::ActivateSacrifice {
            source: ObjectId(1),
            sacrifice: ObjectId(1),
            payment: [0; 6],
        },
    );
    let view = case.game.observe(A);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Briar Relay" && o.zone == Zone::Graveyard)
    );
    case.resolve();
    let view = case.game.observe(A);
    assert_eq!(view.state.life, [21, 20]);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Granite Screen" && o.zone == Zone::Graveyard)
    );
    case.verify("departed-damage-source-redirect", Progress::Active);
}

#[test]
fn copy_and_face_priorities_recheck_control_and_intrinsic_abilities() {
    let face_up = StaticAbility::PermanentsEnterBackFaceUp {
        controller: EntryController::Any,
    };
    let mut defs = Definitions::from([
        (
            "Pattern Relay".into(),
            enchantment([StaticAbility::MayCopyPermanentEntry {
                entrant_type: CardType::Battle,
                template_type: CardType::Creature,
                controller: EntryController::Any,
            }]),
        ),
        ("Hinge Array".into(), enchantment([face_up])),
        (
            "Claim Array".into(),
            enchantment([StaticAbility::ControlOpponentCreatureEntry]),
        ),
        (
            "Braking Array".into(),
            enchantment([StaticAbility::PermanentsEnterTapped {
                card_type: Some(CardType::Creature),
                controller: EntryController::Any,
            }]),
        ),
        (
            "Reservoir Gate".into(),
            Definition::Siege {
                cost: ManaCost::default(),
                defense: 5,
                back_face: "Reservoir Charter".into(),
                enter_triggers: vec![],
            },
        ),
        ("Reservoir Charter".into(), enchantment([])),
        (
            "Salvage Mast".into(),
            creature(CreatureAbilities {
                static_abilities: [StaticAbility::Devour { multiplier: 1 }].into(),
                enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::GainLife {
                    amount: 3,
                }])],
                ..Default::default()
            }),
        ),
        ("Spare Buoy".into(), creature(CreatureAbilities::default())),
        (
            "Recall Valve".into(),
            instant(Effect::ReturnNonlandPermanentAndDrawIfControlled),
        ),
    ]);
    defs.set_color_indicator("Reservoir Charter", [Color::Blue].into())
        .unwrap();
    defs.set_color_indicator("Salvage Mast", [Color::Green].into())
        .unwrap();

    for (owner, accept) in [(A, true), (B, true), (A, false), (B, false)] {
        let claimant = owner.opponent();
        let mut case = Scenario::new(
            &defs,
            owner,
            vec![
                object("Pattern Relay", owner, Zone::Battlefield),
                object("Hinge Array", owner, Zone::Battlefield),
                object("Hinge Array", claimant, Zone::Battlefield),
                object("Claim Array", claimant, Zone::Battlefield),
                object("Claim Array", claimant, Zone::Battlefield),
                object("Braking Array", claimant, Zone::Battlefield),
                object("Salvage Mast", owner, Zone::Battlefield),
                object("Spare Buoy", claimant, Zone::Battlefield),
                object("Reservoir Gate", owner, Zone::Hand),
                object("Recall Valve", owner, Zone::Hand),
                object("Spare Buoy", owner, Zone::Library),
            ],
        );
        case.act(
            owner,
            Action::CastSpell {
                spell: ObjectId(9),
                payment: [0; 6],
            },
        );
        case.resolve();
        let copy = case.prompt(owner);
        assert_eq!(copy.effects[0].id.source, ObjectId(1));
        let ReplacementEvent::EntryCopy {
            entry_copy,
            entry_object,
            entry_index,
            ..
        } = &copy.event
        else {
            panic!("copy must precede the competing back-face effects")
        };
        assert_eq!(*entry_copy, [ObjectId(7), ObjectId(8)]);
        assert_eq!(*entry_index, 0);
        let spell_id = entry_object.unwrap();
        for viewer in [A, B] {
            let view = case.game.observe(viewer);
            assert_eq!(view.stack.last().unwrap().object, spell_id);
            assert!(view.transformed_fronts.is_empty());
        }

        let before = case.game.snapshot().clone();
        let choose = Action::ChooseEntryCopy {
            template: accept.then_some(ObjectId(7)),
        };
        assert_eq!(case.game.act(claimant, &choose), Err(Error::Priority));
        assert_eq!(
            case.game.act(
                owner,
                &Action::ChooseEntryCopy {
                    template: Some(ObjectId(1))
                }
            ),
            Err(Error::Choice)
        );
        assert_eq!(
            case.game.act(
                owner,
                &Action::ChooseReplacement {
                    effect: copy.effects[0].id
                }
            ),
            Err(Error::Choice)
        );
        assert_eq!(&before, case.game.snapshot());
        case.act(owner, choose);

        if accept {
            let control = case.prompt(owner);
            assert_eq!(
                control
                    .effects
                    .iter()
                    .map(|e| e.id.source)
                    .collect::<Vec<_>>(),
                [ObjectId(4), ObjectId(5)]
            );
            case.choose(&control, control.effects[1].id);
        }
        let controller = if accept { claimant } else { owner };
        let face = case.prompt(controller);
        assert_eq!(
            face.effects.iter().map(|e| e.id.source).collect::<Vec<_>>(),
            [ObjectId(2), ObjectId(3)]
        );
        case.choose(&face, face.effects[0].id);
        if accept {
            let ordinary = case.prompt(controller);
            assert_eq!(
                ordinary
                    .effects
                    .iter()
                    .map(|e| e.id.source)
                    .collect::<Vec<_>>(),
                [ObjectId(6), spell_id]
            );
            case.choose(&ordinary, ordinary.effects[0].id);
            let Some(ResolutionPrompt::Devour(devour)) =
                case.game.resolution_prompt(controller).unwrap()
            else {
                panic!("copied devour")
            };
            assert_eq!(devour.candidates, [ObjectId(8)]);
            case.act(
                controller,
                Action::Resolve {
                    choice: ResolutionChoice::Devour {
                        creatures: devour.candidates,
                    },
                },
            );
        }

        let mut entrant_id = ObjectId(0);
        for viewer in [A, B] {
            let view = case.game.observe(viewer);
            assert_eq!(view.battles.len(), 0);
            let (&id, front) = view.transformed_fronts.iter().next().unwrap();
            entrant_id = id;
            assert_eq!(front, "Reservoir Gate");
            let entrant = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == id)
                .unwrap();
            assert_ne!(id, spell_id);
            assert_eq!(
                (entrant.owner, entrant.controller, entrant.tapped),
                (owner, controller, accept)
            );
            assert!(!entrant.token);
            assert_eq!(
                entrant.card,
                if accept {
                    "Salvage Mast"
                } else {
                    "Reservoir Charter"
                }
            );
            assert_eq!(
                entrant.uncopied_face.as_deref(),
                accept.then_some("Reservoir Charter")
            );
            assert_eq!(
                view.characteristics[&id].colors,
                [if accept { Color::Green } else { Color::Blue }].into()
            );
            if accept {
                assert_eq!(entrant.counters[&CounterKind::PlusOnePlusOne], 1);
                assert!(
                    matches!(view.stack[0].kind, SpellKind::TriggeredAbility { source, .. } if source == id)
                );
                assert_eq!(view.stack[0].controller, controller);
            }
        }
        if accept {
            case.resolve();
            assert_eq!(case.game.observe(owner).state.life[claimant.index()], 23);
        }
        case.cast(10, entrant_id.0);
        let after = case.game.observe(owner);
        let returned = after
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Reservoir Gate")
            .unwrap();
        assert_ne!(returned.id, entrant_id);
        assert_eq!(
            (returned.controller, returned.uncopied_face.as_ref()),
            (owner, None)
        );
        assert!(
            !case
                .game
                .observe(claimant)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == returned.id)
        );
        assert!(after.transformed_fronts.is_empty());

        let recorded = case.verify(
            &format!("entry-copy-face-{owner:?}-{accept}"),
            Progress::Active,
        );
        if accept {
            for viewer in [A, B] {
                let mut corrupt = recorded.clone();
                let copied = corrupt
                    .checkpoints
                    .iter_mut()
                    .flat_map(|cp| &mut cp.observations[viewer.index()].state.public_objects)
                    .find(|o| o.id == entrant_id)
                    .unwrap();
                copied.uncopied_face = None;
                assert!(rules::verify(&corrupt, &defs).is_err());
            }
        }
    }
}

#[test]
fn transformed_and_copied_back_faces_use_object_mana_value() {
    let mut back = creature(CreatureAbilities::default());
    let Definition::Creature { cost, .. } = &mut back else {
        unreachable!()
    };
    cost.generic = 7;
    cost.required[4] = 1;
    let mut defs = Definitions::from([
        (
            "Glasswater Bastion".into(),
            Definition::Siege {
                cost: ManaCost {
                    generic: 4,
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                defense: 3,
                back_face: "Glasswater Sentinel".into(),
                enter_triggers: vec![],
            },
        ),
        ("Glasswater Sentinel".into(), back),
        (
            "Toll Archivist".into(),
            creature(CreatureAbilities {
                cast_triggers: [5, 6]
                    .map(|minimum| CastTrigger {
                        filter: CastFilter::ManaValueAtLeast { minimum },
                        ability: CastAbility::Instructions {
                            instructions: vec![Instruction::GainLife { amount: 2 }],
                        },
                    })
                    .into(),
                ..Default::default()
            }),
        ),
        (
            "Mirror Lattice".into(),
            creature(CreatureAbilities {
                static_abilities: [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Creature,
                }]
                .into(),
                ..Default::default()
            }),
        ),
        (
            "Breaking Wave".into(),
            instant(Effect::Damage { amount: 3 }),
        ),
        (
            "Cull the Shallows".into(),
            instant(Effect::DestroyCreatureByManaValue {
                maximum: 2,
                revolt_maximum: 4,
            }),
        ),
    ]);
    defs.set_color_indicator("Glasswater Sentinel", [Color::Blue].into())
        .unwrap();
    let mut case = Scenario::new(
        &defs,
        A,
        vec![
            object("Glasswater Bastion", A, Zone::Battlefield),
            object("Toll Archivist", A, Zone::Battlefield),
            object("Breaking Wave", A, Zone::Hand),
            object("Mirror Lattice", A, Zone::Hand),
            object("Mirror Lattice", A, Zone::Hand),
            object("Cull the Shallows", A, Zone::Hand),
            object("Cull the Shallows", A, Zone::Hand),
            object("Glasswater Sentinel", B, Zone::Battlefield),
            object("Glasswater Bastion", B, Zone::Hand),
            object("Breaking Wave", A, Zone::Library),
        ],
    );
    case.cast(3, 1);
    case.resolve();
    let exiled = case.game.siege_cast_prompt(A).unwrap().unwrap().card;
    for viewer in [A, B] {
        let view = case.game.observe(viewer);
        assert_eq!(view.mana_values[&exiled], 5);
        assert_eq!(
            view.characteristics[&exiled].types,
            [CardType::Battle].into()
        );
        assert_eq!(view.characteristics[&exiled].colors, [Color::Red].into());
        assert!(!view.mana_values.contains_key(&ObjectId(10)));
        assert_eq!(view.mana_values.contains_key(&ObjectId(9)), viewer == B);
    }
    case.act(
        A,
        Action::ResolveSiege {
            cast: true,
            payment: [0; 6],
        },
    );
    let spell = case.game.observe(A).stack[0].object;
    for viewer in [A, B] {
        let view = case.game.observe(viewer);
        assert_eq!(view.mana_values[&spell], 5);
        assert_eq!(
            view.characteristics[&spell].types,
            [CardType::Creature].into()
        );
        assert_eq!(view.characteristics[&spell].colors, [Color::Blue].into());
        assert_eq!(view.transformed_fronts[&spell], "Glasswater Bastion");
        assert_eq!(view.cast_colors_this_turn[A.index()], [Color::Blue].into());
        assert_eq!(view.stack.len(), 2);
        assert!(view.stack[1].kind.is_triggered_ability());
    }
    case.resolve();
    case.resolve();
    let (&back_id, _) = case
        .game
        .observe(A)
        .transformed_fronts
        .iter()
        .next()
        .unwrap();
    assert_ne!(back_id, spell);
    assert_eq!(case.game.observe(A).state.life[A.index()], 22);

    let mut template = back_id;
    let mut copies = vec![];
    for hand in [4, 5] {
        case.act(
            A,
            Action::CastCreature {
                spell: ObjectId(hand),
                payment: [0; 6],
            },
        );
        case.resolve();
        let prompt = case.prompt(A);
        assert!(
            matches!(&prompt.event, ReplacementEvent::EntryCopy { entry_copy, .. } if entry_copy.contains(&template))
        );
        let spell = case.game.observe(A).stack[0].object;
        case.act(
            A,
            Action::ChooseEntryCopy {
                template: Some(template),
            },
        );
        template = case
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.copies_back_face)
            .map(|o| o.id)
            .max()
            .unwrap();
        assert_ne!(template, spell);
        copies.push(template);
    }
    for viewer in [A, B] {
        let view = case.game.observe(viewer);
        assert_eq!(view.mana_values[&back_id], 5);
        assert_eq!(view.mana_values[&ObjectId(8)], 8);
        for &copy in &copies {
            let faces = case.game.object_faces(copy).unwrap();
            assert_eq!(faces.original, "Mirror Lattice");
            assert_eq!(faces.underlying, "Mirror Lattice");
            assert_eq!(faces.effective, "Glasswater Sentinel");
            assert!(faces.copying && faces.copies_back_face && !faces.is_back_face_up());
            assert_eq!(faces.mana_cost(&defs), None);
            assert_eq!(view.mana_values[&copy], 0);
            assert_eq!(view.characteristics[&copy].colors, [Color::Blue].into());
        }
    }
    case.cast(6, back_id.0);
    assert!(case.game.object_faces(back_id).is_some());
    case.cast(7, copies[0].0);
    assert!(case.game.object_faces(copies[0]).is_none());
    let view = case.game.observe(B);
    let grave = view
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Zone::Graveyard && o.card == "Mirror Lattice")
        .unwrap();
    assert_eq!(
        (grave.owner, grave.controller, grave.copies_back_face),
        (A, A, false)
    );
    assert!(grave.uncopied_face.is_none());
    assert_eq!(view.mana_values[&copies[1]], 0);
    let recording = case.verify("transformed-and-copied-face-mana-value", Progress::Active);
    for viewer in [A, B] {
        let mut tampered = recording.clone();
        let value = tampered
            .checkpoints
            .iter_mut()
            .find_map(|cp| {
                cp.observations[viewer.index()]
                    .mana_values
                    .get_mut(&back_id)
            })
            .unwrap();
        *value = 0;
        assert!(rules::verify(&tampered, &defs).is_err());
    }
}
