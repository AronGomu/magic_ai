use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const PRODUCER: &str = "Silt Imprint";
const MODAL: &str = "Reef Signal";
const LAND: &str = "Reed Pool";
const COUNTER: &str = "Wash Away the Voice";
const WATCHER: &str = "Cadence Bell";
const BRANCH: &str = "Vanishing Spray";
const REPLICATE: &str = "Spreading Glimmer";
const DIVIDED: &str = "Broken Volley";
const FREE: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn instant(effect: Effect) -> Definition {
    Definition::Instant {
        cost: ManaCost::default(),
        effect,
    }
}

fn producer(zone: CardCopyZone, without_mana_cost: bool) -> Definition {
    instant(Effect::CopyCardAndMayCast {
        zone,
        without_mana_cost,
    })
}

fn modal(cost: ManaCost, second: u16) -> Definition {
    Definition::ModalSpell {
        cost,
        timing: SpellTiming::Sorcery,
        modes: vec![
            Effect::Damage { amount: 1 },
            Effect::Damage { amount: second },
        ],
    }
}

fn offer(game: &Game<'_>, actor: Player) -> Box<CardCopyCastPrompt> {
    let Some(ResolutionPrompt::CastCardCopy(p)) = game.resolution_prompt(actor).unwrap() else {
        panic!("expected a card-copy cast offer")
    };
    p
}

fn choose(cast: Option<Action>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CastCardCopy {
            cast: cast.map(Box::new),
        },
    }
}

fn targeted(spell: Id, target: Target) -> Action {
    Action::Cast {
        spell,
        target,
        payment: FREE,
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
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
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

    fn reject(&mut self, actor: Player, action: Action, error: Error) {
        let before = self.game.snapshot().clone();
        assert_eq!(self.game.act(actor, &action), Err(error));
        assert_eq!(&before, self.game.snapshot());
    }

    fn passes(&mut self) {
        self.apply(Action::Pass);
        self.apply(Action::Pass);
    }

    fn record(self, name: &str, defs: &Definitions, life: [i32; 2]) -> rules::Recording {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: Source {
                engine: "magic-ai".into(),
                revision: "M09".into(),
                file: "crates/mtg-runner/tests/m09_card_copy.rs".into(),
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
            [self.game.observe(A), self.game.observe(B)]
        );
        if let Some(dir) = std::env::var_os("MTG_M09_CARD_COPY_EVIDENCE") {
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
fn modal_copy_pays_tax_fires_second_cast_and_ceases_after_counter_to_exile() {
    let defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Graveyard, true)),
        (
            MODAL.into(),
            modal(
                ManaCost {
                    required: [0, 0, 0, 4, 0, 0],
                    ..Default::default()
                },
                5,
            ),
        ),
        (LAND.into(), Definition::BasicLand { mana: Mana::Blue }),
        (COUNTER.into(), instant(Effect::CounterNoncreatureAndExile)),
        (
            WATCHER.into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Controller,
                    change: GenericCostChange::Increase(1),
                }]
                .into(),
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
    let mut script = Script::new(
        &defs,
        &[
            (PRODUCER, A, Zone::Hand),
            (MODAL, B, Zone::Graveyard),
            (LAND, A, Zone::Battlefield),
            (LAND, A, Zone::Battlefield),
            (COUNTER, B, Zone::Hand),
            (WATCHER, A, Zone::Battlefield),
        ],
    );
    script.apply(Action::TapLand {
        source: Id(3),
        mana: Mana::Blue,
    });
    script.apply(Action::Cast {
        spell: Id(1),
        target: Target::Object(Id(2)),
        payment: BLUE,
    });
    let producer = script.game.observe(A).stack[0].object;
    script.passes();
    let p = offer(&script.game, A);
    let pending = script.game.observe(A);
    assert_eq!(pending.stack[0].object, producer);
    assert_eq!(pending.resolving.unwrap().object, producer);
    assert_eq!(pending.turn.unwrap().spells_cast, [1, 0]);
    assert_eq!(p.original, Id(2));
    assert!(p.without_mana_cost);
    let copy = pending
        .state
        .public_objects
        .iter()
        .find(|o| o.id == p.copy)
        .unwrap();
    assert!(copy.card_copy && !copy.spell_copy && !copy.token);
    assert_eq!((copy.zone, copy.owner), (Zone::Graveyard, A));
    assert_eq!(script.game.resolution_prompt(B), Err(Error::Priority));

    let cast = |spell, mode, payment| Action::CastMode {
        spell,
        mode,
        target: Target::Player(B),
        payment,
    };
    let announcement = choose(Some(cast(p.copy, 1, FREE)));
    script.reject(B, announcement.clone(), Error::Priority);
    script.reject(A, cast(p.copy, 1, FREE), Error::PendingDecision);
    script.reject(A, choose(Some(cast(p.original, 1, FREE))), Error::Choice);
    script.reject(A, choose(Some(cast(p.copy, 2, FREE))), Error::Mode);
    script.reject(A, choose(Some(Action::Pass)), Error::Choice);
    script.reject(A, announcement.clone(), Error::Payment);

    let abilities = vec![ManaUse {
        source: Id(4),
        mana: Mana::Blue,
    }];
    let funding = script
        .game
        .mana_payment_prompt(A, &announcement, &abilities)
        .unwrap();
    assert_eq!(
        funding.cost,
        ManaCost {
            generic: 1,
            ..Default::default()
        }
    );
    assert_eq!(funding.available, BLUE);
    let funded = |payment| Action::PayWithManaAbilities {
        action: Box::new(announcement.clone().with_mana_allocation(payment).unwrap()),
        abilities: abilities.clone(),
    };
    script.reject(A, funded(FREE), Error::Payment);
    script.apply(funded(BLUE));
    let cast_view = script.game.observe(A);
    let [copy, trigger] = cast_view.stack.as_slice() else {
        panic!("expected copy and cast trigger")
    };
    let spell = copy.object;
    assert_ne!(spell, p.copy);
    assert_ne!(spell, p.original);
    assert!(matches!(
        copy.kind,
        SpellKind::Modal {
            mode: 1,
            target: Target::Player(B),
            ..
        }
    ));
    assert_eq!(copy.cost_choice, Some(CastCostChoice::WithoutManaCost));
    assert!(trigger.kind.is_ability());
    assert_eq!(
        cast_view.cast_colors_this_turn[A.index()],
        [Color::Red].into()
    );
    assert_eq!(cast_view.turn.unwrap().spells_cast, [2, 0]);
    assert!(cast_view.resolving.is_none());
    assert!(
        cast_view
            .state
            .public_objects
            .iter()
            .any(|o| o.id == spell && o.card_copy && !o.spell_copy)
    );
    assert!(
        cast_view
            .state
            .public_objects
            .iter()
            .any(|o| o.id == p.original && o.owner == B && o.zone == Zone::Graveyard)
    );
    script.passes();
    assert_eq!(script.game.observe(A).state.life, [21, 20]);
    script.apply(Action::Pass);
    script.apply(targeted(Id(5), Target::Object(spell)));
    script.passes();
    assert!(script.game.observe(A).stack.is_empty());
    assert!(
        script
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .all(|o| !o.card_copy)
    );
    assert_eq!(script.game.observe(A).state.life, [21, 20]);
    let record = script.record("modal_copy_pays_tax_and_is_countered", &defs, [21, 20]);
    let mut changed = record.clone();
    let p = changed
        .checkpoints
        .iter_mut()
        .find_map(|c| match c.resolution_prompt.as_mut() {
            Some(ResolutionPrompt::CastCardCopy(p)) => Some(p),
            _ => None,
        })
        .unwrap();
    p.copy = p.original;
    assert!(rules::verify(&changed, &defs).is_err());
}

#[test]
fn exile_copy_casts_with_replicate_and_direct_spell_copy_does_not_cast() {
    let defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Exile, false)),
        (
            REPLICATE.into(),
            Definition::ReplicateSpell {
                cost: ManaCost {
                    required: BLUE,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                effect: Effect::Damage { amount: 2 },
                replicate: ManaCost {
                    required: BLUE,
                    ..Default::default()
                },
            },
        ),
        (LAND.into(), Definition::BasicLand { mana: Mana::Blue }),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            (PRODUCER, A, Zone::Hand),
            (REPLICATE, B, Zone::Exile),
            (LAND, A, Zone::Battlefield),
            (LAND, A, Zone::Battlefield),
        ],
    );
    script.apply(targeted(Id(1), Target::Object(Id(2))));
    script.passes();
    let p = offer(&script.game, A);
    let Some(CardCopyOptions::Targeted(cast)) = p.options else {
        panic!("expected a targeted cast")
    };
    assert!(cast.replicate.unwrap().maximum >= 1);
    let announcement = choose(Some(Action::CastReplicate {
        spell: p.copy,
        target: Target::Player(B),
        times: 1,
        payment: FREE,
    }));
    let abilities: Vec<_> = [Id(3), Id(4)]
        .into_iter()
        .map(|source| ManaUse {
            source,
            mana: Mana::Blue,
        })
        .collect();
    let funding = script
        .game
        .mana_payment_prompt(A, &announcement, &abilities)
        .unwrap();
    assert_eq!(funding.cost.required, [0, 2, 0, 0, 0, 0]);
    assert_eq!(funding.available, funding.cost.required);
    script.apply(Action::PayWithManaAbilities {
        action: Box::new(
            announcement
                .with_mana_allocation(funding.available)
                .unwrap(),
        ),
        abilities,
    });
    script.passes();
    script.apply(Action::Resolve {
        choice: ResolutionChoice::CopyTarget {
            target: Some(Target::Player(A)),
        },
    });
    let ready = script.game.observe(A);
    assert_eq!(ready.turn.unwrap().spells_cast, [2, 0]);
    for (spell, card_copy, spell_copy) in [
        (&ready.stack[0], true, false),
        (&ready.stack[1], false, true),
    ] {
        let o = ready
            .state
            .public_objects
            .iter()
            .find(|o| o.id == spell.object)
            .unwrap();
        assert_eq!((o.card_copy, o.spell_copy), (card_copy, spell_copy));
    }
    script.passes();
    script.passes();
    let end = script.game.observe(A);
    assert_eq!(end.state.life, [18, 18]);
    assert!(
        end.state
            .public_objects
            .iter()
            .all(|o| !o.card_copy && !o.spell_copy)
    );
    assert!(
        end.state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2) && o.zone == Zone::Exile)
    );
    script.record("exile_copy_replicates", &defs, [18, 18]);
}

#[test]
fn divided_copy_announces_fresh_allocations_and_pays_phyrexian_cost() {
    let defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Graveyard, false)),
        (
            DIVIDED.into(),
            Definition::DividedCreatureDamage {
                cost: ManaCost {
                    phyrexian: [0, 0, 0, 1, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                amount: 3,
                minimum_targets: 2,
                alternative: None,
            },
        ),
        (
            BRANCH.into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
            },
        ),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            (PRODUCER, A, Zone::Hand),
            (DIVIDED, A, Zone::Graveyard),
            (BRANCH, B, Zone::Battlefield),
            (BRANCH, B, Zone::Battlefield),
        ],
    );
    script.apply(targeted(Id(1), Target::Object(Id(2))));
    script.passes();
    let p = offer(&script.game, A);
    let Some(CardCopyOptions::DividedDamage(divided)) = p.options else {
        panic!("expected allocation prompt")
    };
    assert_eq!(divided.candidates, [Id(3), Id(4)]);
    let cast = |second| {
        choose(Some(Action::CastDividedDamage {
            spell: p.copy,
            assignments: vec![
                DamageAllocation {
                    target: Id(3),
                    amount: 2,
                },
                DamageAllocation {
                    target: second,
                    amount: 1,
                },
            ],
            payment: CastPayment::Phyrexian {
                life_symbols: [0, 0, 0, 1, 0],
                payment: FREE,
            },
        }))
    };
    script.reject(A, cast(Id(3)), Error::Target);
    script.apply(cast(Id(4)));
    let after = script.game.observe(A);
    assert_eq!(after.state.life, [18, 20]);
    assert_eq!(
        after.stack[0].cost_choice,
        Some(CastCostChoice::PhyrexianLife {
            symbols: [0, 0, 0, 1, 0]
        })
    );
    script.passes();
    let end = script.game.observe(A);
    assert!(end.state.public_objects.iter().all(|o| !o.card_copy));
    assert!(end.state.public_objects.iter().all(|o| o.id != Id(3)));
    assert!(
        end.state
            .public_objects
            .iter()
            .any(|o| o.id == Id(4) && o.zone == Zone::Battlefield)
    );
    script.record("divided_card_copy_pays_life", &defs, [18, 20]);
}

#[test]
fn divided_card_copy_without_candidates_can_cast_with_zero_targets() {
    let defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Graveyard, true)),
        (
            DIVIDED.into(),
            Definition::DividedCreatureDamage {
                cost: ManaCost {
                    generic: 3,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                amount: 3,
                minimum_targets: 0,
                alternative: None,
            },
        ),
    ]);
    let mut script = Script::new(
        &defs,
        &[(PRODUCER, A, Zone::Hand), (DIVIDED, A, Zone::Graveyard)],
    );
    script.apply(targeted(Id(1), Target::Object(Id(2))));
    script.passes();
    let prompt = offer(&script.game, A);
    let Some(CardCopyOptions::DividedDamage(divided)) = prompt.options else {
        panic!("expected a zero-target allocation prompt");
    };
    assert!(divided.candidates.is_empty());
    assert_eq!((divided.minimum_targets, divided.maximum_targets), (0, 0));
    assert!(divided.mana_payable);
    script.apply(choose(Some(Action::CastDividedDamage {
        spell: prompt.copy,
        assignments: vec![],
        payment: CastPayment::Mana(FREE),
    })));
    assert_eq!(
        script.game.observe(A).stack[0].kind,
        SpellKind::DividedCreatureDamage {
            assignments: vec![]
        }
    );
    script.passes();
    script.record("divided_card_copy_zero_targets", &defs, [20, 20]);
}

#[test]
fn decline_and_target_loss_leave_no_copy_or_cast_permission() {
    let defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Graveyard, true)),
        (MODAL.into(), modal(ManaCost::default(), 3)),
        (LAND.into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            BRANCH.into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::ExileAllGraveyards],
            },
        ),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            (PRODUCER, A, Zone::Hand),
            (MODAL, B, Zone::Graveyard),
            (PRODUCER, A, Zone::Hand),
            (BRANCH, B, Zone::Hand),
            (LAND, B, Zone::Graveyard),
            (LAND, A, Zone::Battlefield),
            (MODAL, A, Zone::Exile),
        ],
    );
    assert_eq!(
        script.game.cast_prompt(A, Id(1)).unwrap().targets,
        [Target::Object(Id(2))]
    );
    script.apply(targeted(Id(1), Target::Object(Id(2))));
    script.passes();
    let p = offer(&script.game, A);
    script.reject(
        A,
        Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(6),
                mana: Mana::Blue,
            },
        },
        Error::Choice,
    );
    let decline = mtg_runner::choose_decision(
        &script.game,
        &mut mtg_policy::generalist::GeneralistPolicy::new(&defs),
        &mut mtg_policy::WorkBudget { remaining: 1000 },
    )
    .unwrap();
    assert_eq!(decline.action, choose(None));
    script.apply(decline.action);
    assert!(
        script
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .all(|o| !o.card_copy)
    );
    assert_eq!(script.game.observe(A).turn.unwrap().spells_cast, [1, 0]);
    script.reject(A, choose(None), Error::Timing);
    script.reject(
        A,
        Action::CastMode {
            spell: p.copy,
            mode: 0,
            target: Target::Player(B),
            payment: FREE,
        },
        Error::IllegalObject,
    );

    script.apply(targeted(Id(3), Target::Object(Id(2))));
    script.apply(Action::Pass);
    script.apply(Action::CastSpell {
        spell: Id(4),
        payment: FREE,
    });
    script.passes();
    script.passes();
    assert!(script.game.observe(A).stack.is_empty());
    assert!(
        script
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .all(|o| !o.card_copy)
    );
    assert!(script.game.resolution_prompt(A).unwrap().is_none());
    script.record("decline_and_missing_card", &defs, [20, 20]);
}

#[test]
fn session_exposes_card_copy_only_to_the_decider_and_rejects_forged_casts() {
    use mtg_policy::match_play;
    use mtg_runner::{
        matches::{Config, Match},
        session::{Control, Prompt, Query, Response, Session, Status},
    };

    let defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Graveyard, true)),
        (MODAL.into(), modal(ManaCost::default(), 4)),
        (LAND.into(), Definition::BasicLand { mana: Mana::Blue }),
    ]);
    let config = |seed| -> Config {
        let deck = serde_json::json!({
            "main": { (LAND): 52, (MODAL): 4, (PRODUCER): 4 }, "sideboard": {}
        });
        serde_json::from_value(serde_json::json!({
            "setup": { "decks": [deck, deck], "first_chooser": "One", "seed": seed },
            "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
            "max_games": 3, "max_decisions": 120, "work_per_decision": 1000
        }))
        .unwrap()
    };
    for starter in [A, B] {
        let start = match_play::Action::ChooseStarter { starter };
        let config = (0..64)
            .map(config)
            .find(|cfg| {
                let mut host = Match::development(cfg.setup.clone(), &defs).unwrap();
                host.act(A, &start).unwrap();
                let request = host.game_request().unwrap().unwrap();
                let game = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
                let hand = game.observe(starter).state.own_hand;
                [MODAL, PRODUCER]
                    .iter()
                    .all(|card| hand.iter().any(|o| o.card == *card))
            })
            .expect("fixture seed with both spells in opening hand");
        let mut session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
        session.submit(0, A, Response::Match(start)).unwrap();
        session.advance().unwrap();
        let submit = |session: &mut Session<'_>, action| {
            let Status::Decision { actor, .. } = session.status() else {
                panic!("expected a decision")
            };
            let frame = session.observe(actor).unwrap();
            session
                .submit(frame.revision, actor, Response::Game(action))
                .unwrap();
        };
        for _ in 0..2 {
            submit(&mut session, Action::Mulligan { take: false });
        }
        for _ in 0..6 {
            let view = session.observe(starter).unwrap().game.unwrap();
            if view.turn.unwrap().step == Step::PrecombatMain {
                break;
            }
            submit(&mut session, Action::Pass);
        }
        let frame = session.observe(starter).unwrap();
        assert_eq!(
            frame.game.as_ref().unwrap().turn.as_ref().unwrap().step,
            Step::PrecombatMain
        );
        let hand = &frame.game.as_ref().unwrap().state.own_hand;
        let card = |name| hand.iter().find(|o| o.card == name).unwrap().id;
        let opponent = starter.opponent();
        let target = Target::Player(opponent);
        submit(
            &mut session,
            Action::CastMode {
                spell: card(MODAL),
                mode: 0,
                target,
                payment: FREE,
            },
        );
        submit(&mut session, Action::Pass);
        submit(&mut session, Action::Pass);
        let frame_after = session.observe(starter).unwrap();
        let original = frame_after
            .game
            .unwrap()
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == MODAL && o.zone == Zone::Graveyard)
            .unwrap()
            .id;
        submit(
            &mut session,
            targeted(card(PRODUCER), Target::Object(original)),
        );
        submit(&mut session, Action::Pass);
        submit(&mut session, Action::Pass);

        let before = session.inspect().unwrap();
        let frame = &before[starter.index()];
        assert!(before[opponent.index()].prompt.is_none());
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(p))) = &frame.prompt else {
            panic!("expected actor-only resolution prompt")
        };
        let Some(CardCopyOptions::Modal(modes)) = &p.options else {
            panic!("expected copied modal options")
        };
        assert_eq!(
            modes.iter().map(|(mode, _)| mode.index).collect::<Vec<_>>(),
            [0, 1]
        );
        let cast = |spell| {
            choose(Some(Action::CastMode {
                spell,
                mode: 1,
                target,
                payment: FREE,
            }))
        };
        for (revision, actor, action) in [
            (frame.revision - 1, starter, cast(p.copy)),
            (frame.revision, opponent, cast(p.copy)),
            (frame.revision, starter, cast(original)),
        ] {
            assert!(
                session
                    .submit(revision, actor, Response::Game(action))
                    .is_err()
            );
            assert_eq!(session.inspect().unwrap(), before);
        }
        assert!(
            session
                .query(frame.revision, starter, Query::Modal(p.copy))
                .is_err()
        );
        assert_eq!(session.inspect().unwrap(), before);
        submit(&mut session, cast(p.copy));
        let cast_frames = session.inspect().unwrap();
        for frame in &cast_frames {
            let view = frame.game.as_ref().unwrap();
            assert!(view.resolving.is_none());
            assert!(matches!(
                view.stack[0].kind,
                SpellKind::Modal { mode: 1, .. }
            ));
            assert_eq!(view.turn.as_ref().unwrap().spells_cast[starter.index()], 3);
        }
        submit(&mut session, Action::Pass);
        submit(&mut session, Action::Pass);
        let after = session.inspect().unwrap();
        for frame in &after {
            let view = frame.game.as_ref().unwrap();
            assert!(view.stack.is_empty());
            assert_eq!(view.state.life[opponent.index()], 15);
            assert!(view.state.public_objects.iter().all(|o| !o.card_copy));
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.id == original && o.zone == Zone::Graveyard)
            );
        }
        if let Some(dir) = std::env::var_os("MTG_M09_CARD_COPY_EVIDENCE") {
            let file = std::path::PathBuf::from(dir).join(format!("session-{starter:?}.json"));
            std::fs::write(
                file,
                serde_json::to_vec_pretty(&[before, cast_frames, after]).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn untargeted_cast_and_triggers_wait_above_the_still_resolving_producer() {
    let defs = Definitions::from([
        (
            PRODUCER.into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::CopyCardAndMayCast {
                        target: Id(2),
                        zone: CardCopyZone::Graveyard,
                        without_mana_cost: true,
                    },
                    Instruction::MayShuffle,
                ],
            },
        ),
        (
            BRANCH.into(),
            Definition::Spell {
                cost: ManaCost {
                    required: BLUE,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::GainLife { amount: 2 }],
            },
        ),
        (
            WATCHER.into(),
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
    let mut script = Script::new(
        &defs,
        &[
            (PRODUCER, A, Zone::Hand),
            (BRANCH, B, Zone::Graveyard),
            (WATCHER, A, Zone::Battlefield),
        ],
    );
    script.apply(Action::CastSpell {
        spell: Id(1),
        payment: FREE,
    });
    let producer = script.game.observe(A).stack[0].object;
    script.passes();
    let p = offer(&script.game, A);
    let Some(CardCopyOptions::Untargeted(cast)) = p.options else {
        panic!("expected an untargeted cast")
    };
    assert!(cast.cost.is_zero());
    script.apply(choose(Some(Action::CastSpell {
        spell: p.copy,
        payment: FREE,
    })));
    let pending = script.game.observe(A);
    assert_eq!(pending.resolving.unwrap().object, producer);
    assert_eq!(pending.stack.len(), 2);
    assert_eq!(pending.stack[0].object, producer);
    let copy = pending.stack[1].object;
    assert!(matches!(
        pending.stack[1].kind,
        SpellKind::Instructions { .. }
    ));
    assert_eq!(pending.turn.unwrap().spells_cast, [2, 0]);
    assert_eq!(
        script.game.resolution_prompt(A).unwrap(),
        Some(ResolutionPrompt::Shuffle { actor: A })
    );
    script.reject(A, Action::Pass, Error::PendingDecision);
    script.apply(Action::Resolve {
        choice: ResolutionChoice::Shuffle { shuffle: false },
    });
    let stack = script.game.observe(A).stack;
    assert_eq!(stack.len(), 2);
    assert_eq!(stack[0].object, copy);
    assert!(stack[1].kind.is_ability());
    script.passes();
    script.passes();
    assert_eq!(script.game.observe(A).state.life, [23, 20]);
    assert!(
        script
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .all(|o| !o.card_copy)
    );
    script.record("untargeted_copy_waits_for_producer", &defs, [23, 20]);
}

#[test]
fn targeted_copy_can_pay_an_alternative_cost_and_ward_uses_its_stack_identity() {
    let mut defs = Definitions::from([
        (PRODUCER.into(), producer(CardCopyZone::Exile, false)),
        (
            BRANCH.into(),
            Definition::AlternativeInstant {
                cost: ManaCost {
                    required: [0, 0, 0, 3, 0, 0],
                    ..Default::default()
                },
                effect: Effect::DamageCreature { amount: 2 },
                alternative: AlternativeCost::PayLifeAndExile {
                    life: 1,
                    color: Color::Red,
                },
            },
        ),
        (
            WATCHER.into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: Default::default(),
            },
        ),
    ]);
    defs.set_targeting_restrictions(
        WATCHER,
        vec![TargetingRestriction::WardWithCost(WardCost::Life(2))],
    )
    .unwrap();
    let mut script = Script::new(
        &defs,
        &[
            (PRODUCER, A, Zone::Hand),
            (BRANCH, B, Zone::Exile),
            (BRANCH, A, Zone::Hand),
            (WATCHER, B, Zone::Battlefield),
        ],
    );
    script.apply(targeted(Id(1), Target::Object(Id(2))));
    script.passes();
    let p = offer(&script.game, A);
    let Some(CardCopyOptions::Targeted(cast)) = p.options else {
        panic!("expected targeted alternative-cost cast")
    };
    assert_eq!(
        cast.alternative,
        Some(AlternativePrompt::ExileCard {
            life: 1,
            candidates: vec![Id(3)]
        })
    );
    let payment = AlternativePayment::ExileCard { card: Id(3) };
    script.apply(choose(Some(Action::CastAlternative {
        spell: p.copy,
        target: Target::Object(Id(4)),
        alternative: payment.clone(),
    })));
    let stack = script.game.observe(A).stack;
    assert_eq!(stack.len(), 2);
    let spell = stack[0].object;
    assert_ne!(spell, p.copy);
    assert_eq!(
        stack[0].cost_choice,
        Some(CastCostChoice::Alternative {
            payment,
            life_paid: 1
        })
    );
    script.passes();
    assert!(
        matches!(script.game.resolution_prompt(A), Ok(Some(ResolutionPrompt::PayLife { target, amount: 2, .. })) if target == spell)
    );
    script.apply(Action::Resolve {
        choice: ResolutionChoice::PayLife { pay: true },
    });
    script.passes();
    let end = script.game.observe(A);
    assert_eq!(end.state.life, [17, 20]);
    assert!(end.state.public_objects.iter().all(|o| !o.card_copy));
    assert!(
        end.state
            .public_objects
            .iter()
            .any(|o| o.id == Id(2) && o.owner == B && o.zone == Zone::Exile)
    );
    assert!(
        end.state
            .public_objects
            .iter()
            .any(|o| o.card == BRANCH && o.owner == A && o.zone == Zone::Exile)
    );
    script.record("alternative_copy_and_ward", &defs, [17, 20]);
}

#[test]
fn paid_card_copy_cast_can_fund_through_a_sacrifice_replacement() {
    for with_draw in [false, true] {
        card_copy_funding_branch(with_draw);
    }
}

fn card_copy_funding_branch(with_draw: bool) {
    let producer = if with_draw {
        Definition::Spell {
            timing: SpellTiming::Instant,
            cost: ManaCost::default(),
            instructions: vec![
                Instruction::CopyCardAndMayCast {
                    target: Id(2),
                    zone: CardCopyZone::Graveyard,
                    without_mana_cost: false,
                },
                Instruction::Draw { count: 1 },
            ],
        }
    } else {
        producer(CardCopyZone::Graveyard, false)
    };
    let mut defs = Definitions::from([
        (PRODUCER.into(), producer),
        (
            MODAL.into(),
            modal(
                ManaCost {
                    required: BLUE,
                    ..ManaCost::default()
                },
                3,
            ),
        ),
        (
            LAND.into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Blue],
                    amount: 2,
                    cost: ManaActivationCost::TapSacrifice,
                    damage_controller: 0,
                },
            },
        ),
    ]);
    defs.set_graveyard_replacements(
        LAND,
        vec![GraveyardReplacement {
            counter: None,
            player: ReplacementPlayer::Any,
            include_tokens: false,
        }],
    )
    .unwrap();
    let mut objects = vec![
        (PRODUCER, A, Zone::Hand),
        (MODAL, B, Zone::Graveyard),
        (LAND, A, Zone::Battlefield),
        (LAND, B, Zone::Battlefield),
        (LAND, B, Zone::Battlefield),
    ];
    if with_draw {
        objects.push((MODAL, A, Zone::Library));
    }
    let mut script = Script::new(&defs, &objects);
    let cast_producer = if with_draw {
        Action::CastSpell {
            spell: Id(1),
            payment: [0; 6],
        }
    } else {
        targeted(Id(1), Target::Object(Id(2)))
    };
    script.apply(cast_producer);
    script.passes();
    let copy = offer(&script.game, A).copy;
    let announcement = choose(Some(Action::CastMode {
        spell: copy,
        mode: 1,
        target: Target::Player(B),
        payment: BLUE,
    }));
    let abilities = vec![ManaUse {
        source: Id(3),
        mana: Mana::Blue,
    }];
    assert_eq!(
        script
            .game
            .mana_payment_prompt(A, &announcement, &abilities)
            .unwrap()
            .cost
            .required,
        BLUE
    );
    let before = [script.game.observe(A), script.game.observe(B)];
    script.apply(Action::PayWithManaAbilities {
        action: Box::new(announcement),
        abilities,
    });
    assert_eq!([script.game.observe(A), script.game.observe(B)], before);
    let sacrifice = script.game.replacement_prompt(A).unwrap().unwrap();
    assert_eq!(sacrifice.cost, Some(ZoneCost::Sacrifice));
    script.apply(Action::ChooseReplacement {
        effect: sacrifice.effects[0].id,
    });
    let effect = script.game.replacement_prompt(A).unwrap().unwrap();
    assert_eq!(effect.cost, None);
    script.apply(Action::ChooseReplacement {
        effect: effect.effects[0].id,
    });
    let view = script.game.observe(A);
    assert_eq!(view.mana[0], BLUE);
    assert_eq!(view.state.own_hand.len(), usize::from(with_draw));
    assert!(script.game.observe(B).state.own_hand.is_empty());
    script.passes();
    let name = if with_draw {
        "resolution-funding-copy-sacrifice-then-draw"
    } else {
        "resolution-funding-copy-sacrifice"
    };
    script.record(name, &defs, [20, 17]);
}
