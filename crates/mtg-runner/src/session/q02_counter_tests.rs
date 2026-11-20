//! Project-original ordinary decision cases using the registered counters.
use super::*;
use mtg_core::{ObjectId as Id, Zone, Zone::*};

#[path = "q02_daze_windows.rs"]
mod daze_windows;
#[path = "q02_falls_tests.rs"]
mod falls;
#[path = "q02_negation_windows.rs"]
mod negation_windows;
#[path = "q02_replicate_divided_tests.rs"]
mod replicate_divided;

const DAZE: &str = "Daze";
const NEGATION: &str = "Force of Negation";
const WILL: &str = "Force of Will";
const BOLT: &str = "Lightning Bolt";
const PITCH: &str = "Ponder";
const ISLANDS: [&str; 2] = ["Volcanic Island", "Thundering Falls"];
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];

struct Fixture<'a>(Session<'a>, Vec<(usize, Decision)>);

impl<'a> Fixture<'a> {
    fn new(
        defs: &'a Definitions,
        name: &str,
        active: Player,
        life: [i32; 2],
        objects: Vec<SetupObject>,
    ) -> Self {
        Self::with_source(
            defs,
            active,
            life,
            objects,
            rules::Source {
                engine: "project-original".into(),
                revision: "Q02 counter decisions v1".into(),
                file: file!().into(),
                method: name.into(),
                license: "project".into(),
            },
        )
    }

    fn with_source(
        defs: &'a Definitions,
        active: Player,
        life: [i32; 2],
        objects: Vec<SetupObject>,
        source: rules::Source,
    ) -> Self {
        let config = serde_json::from_str(include_str!(
            "../../../../fixtures/matches/forest-creatures.json"
        ))
        .unwrap();
        let mut session = Session::development(config, defs, [Control::Human; 2]).unwrap();
        let setup = Setup {
            active,
            life,
            objects,
        };
        let game = Game::with_turns(defs, &setup).unwrap();
        let case = rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: source.method.clone(),
            source,
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        session.game = Some(ActiveGame {
            log: GameLog::new(case, &game).unwrap(),
            game,
            policy: GeneralistPolicy::new(defs),
        });
        Self(session, vec![])
    }

    fn game(&self) -> &Game<'a> {
        &self.0.game.as_ref().unwrap().game
    }

    fn view(&self, actor: Player) -> View {
        self.0.observe(actor).unwrap().game.unwrap()
    }

    fn act(&mut self, action: Action) {
        let actor = self.game().decision_actor().unwrap();
        let revision = self.0.revision;
        assert!(self.0.observe(actor.opponent()).unwrap().prompt.is_none());
        self.0
            .submit(revision, actor, Response::Game(action))
            .unwrap();
        assert_eq!(self.0.revision, revision + 1);
    }

    fn reject(&mut self, actor: Player, revision: u64, action: Action) {
        let before = self.0.inspect().unwrap();
        let snapshot = self.game().snapshot().clone();
        assert!(
            self.0
                .submit(revision, actor, Response::Game(action))
                .is_err()
        );
        assert_eq!(self.0.inspect().unwrap(), before);
        assert_eq!(self.game().snapshot(), &snapshot);
    }

    fn bot(&mut self, expected: &Action) {
        let actor = self.game().decision_actor().unwrap();
        let index = self.0.game.as_ref().unwrap().log.len();
        self.1.push((
            index,
            Decision {
                actor,
                action: expected.clone(),
            },
        ));
        self.0.controls[actor.index()] = Control::Bot;
        self.0.advance().unwrap();
        self.0.controls[actor.index()] = Control::Human;
    }

    fn pass(&mut self) {
        self.act(Action::Pass);
    }

    fn pair(&mut self) {
        self.pass();
        self.pass();
    }

    fn top(&self, actor: Player) -> Id {
        self.view(actor).stack.last().unwrap().object
    }

    fn query_cast(&self, actor: Player, spell: Id) -> CastPrompt {
        let query = Query::TargetedCast(spell);
        assert!(
            self.0
                .query_for_payment(self.0.revision, actor.opponent(), query.clone(), true)
                .is_err()
        );
        let Prompt::TargetedCast(prompt) = self
            .0
            .query_for_payment(self.0.revision, actor, query, true)
            .unwrap()
        else {
            panic!("expected a cast prompt");
        };
        prompt
    }

    fn replay(&mut self) {
        self.replay_to("Q02_COUNTER_EVIDENCE_DIR");
    }

    fn replay_to(&mut self, evidence_dir: &str) {
        // Finish the prepared game normally so the Session log can seal it.
        // Use passes outside mandatory choices and let the empty libraries end it.
        for _ in 0..60 {
            let Some(actor) = self.game().decision_actor() else {
                break;
            };
            let action = match self.0.observe(actor).unwrap().prompt {
                Some(Prompt::Priority(_)) => Action::Pass,
                _ => {
                    crate::choose_decision(
                        self.game(),
                        &mut GeneralistPolicy::new(self.0.definitions),
                        &mut WorkBudget { remaining: 10000 },
                    )
                    .unwrap()
                    .action
                }
            };
            self.act(action);
        }
        let active = self.0.game.as_ref().unwrap();
        let defs = self.0.definitions;
        let record = active.log.finish(&active.game, defs, false, true).unwrap();
        for (index, decision) in &self.1 {
            assert_eq!(&record.case.decisions[*index], decision);
        }
        assert_eq!(
            record.checkpoints.last().unwrap().observations,
            [self.view(Player::One), self.view(Player::Two)]
        );
        let serialized = serde_json::to_vec(&record).unwrap();
        rules::verify(&serde_json::from_slice(&serialized).unwrap(), defs).unwrap();
        assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
        if let Some(dir) = std::env::var_os(evidence_dir) {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", record.case.name));
            std::fs::write(path, serialized).unwrap();
        }
    }
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn cast(spell: u64, target: Target, payment: [u16; 6]) -> Action {
    Action::Cast {
        spell: Id(spell),
        target,
        payment,
    }
}

fn alternative(spell: u64, target: Id, alternative: AlternativePayment) -> Action {
    Action::CastAlternative {
        spell: Id(spell),
        target: Target::Object(target),
        alternative,
    }
}

fn pitch(card: u64) -> AlternativePayment {
    AlternativePayment::ExileCard { card: Id(card) }
}

fn use_mana(source: u64, mana: Mana) -> ManaUse {
    ManaUse {
        source: Id(source),
        mana,
    }
}

fn staged(action: Action, abilities: Vec<ManaUse>) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities,
    }
}

fn tap(g: &mut Fixture<'_>, source: u64, mana: Mana) {
    g.act(Action::TapLand {
        source: Id(source),
        mana,
    });
}

fn bolt(g: &mut Fixture<'_>, caster: Player) -> Id {
    g.act(staged(
        cast(2, Target::Player(caster.opponent()), RED),
        vec![use_mana(1, Mana::Red)],
    ));
    g.top(caster)
}

fn public(view: &View, card: &str, zone: Zone) -> usize {
    view.state
        .public_objects
        .iter()
        .filter(|o| o.card == card && o.zone == zone)
        .count()
}

fn assert_no_private_id(view: &View, id: Id) {
    assert!(!view.characteristics.contains_key(&id));
    assert!(!view.state.public_objects.iter().any(|o| o.id == id));
}

#[test]
fn registered_counters_stage_normal_costs_and_replay_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (card, blue) in [(DAZE, 2), (NEGATION, 3), (WILL, 5)] {
        for actor in [Player::One, Player::Two] {
            let other = actor.opponent();
            let mut objects = vec![
                object("Mountain", other, Battlefield),
                object(BOLT, other, Hand),
                object(card, actor, Hand),
                object(PITCH, actor, Hand),
            ];
            objects.extend((0..blue).map(|_| object("Island", actor, Battlefield)));
            // On its controller's own turn, Negation still counters a response.
            let active = if card == NEGATION { actor } else { other };
            let mut g = Fixture::new(
                &defs,
                &format!("normal-{card}-{actor:?}"),
                active,
                [20; 2],
                objects,
            );
            if active == actor {
                g.pass();
            }
            let target = bolt(&mut g, other);
            g.pass();
            let p = g.query_cast(actor, Id(3));
            assert!(!p.mana_payable);
            assert_eq!(p.targets, [Target::Object(target)]);
            assert_eq!(p.alternative.is_some(), card != NEGATION);
            assert_no_private_id(&g.view(other), Id(4));
            let payment = [0, blue as u16, 0, 0, 0, 0];
            let normal = cast(3, Target::Object(target), payment);
            let abilities: Vec<_> = (5..5 + blue).map(|id| use_mana(id, Mana::Blue)).collect();
            let action = staged(normal.clone(), abilities.clone());
            let revision = g.0.revision;
            if card == NEGATION {
                g.reject(actor, revision, alternative(3, target, pitch(4)));
            }
            let duplicate = [abilities.as_slice(), &abilities[..1]].concat();
            g.reject(actor, revision, staged(normal.clone(), duplicate));
            let Prompt::ManaPayment(projected) =
                g.0.query_for_payment(
                    revision,
                    actor,
                    Query::ManaPayment {
                        action: Box::new(normal),
                        abilities,
                    },
                    true,
                )
                .unwrap()
            else {
                panic!("expected staged funding projection");
            };
            assert_eq!(projected.available, payment);
            assert_eq!(g.view(actor).mana[actor.index()], [0; 6]);
            if card == NEGATION {
                g.bot(&action);
            } else {
                g.act(action.clone());
            }
            g.reject(actor, revision, action);
            let view = g.view(actor);
            assert_eq!(view.stack.last().unwrap().cost_choice, None);
            assert_eq!(view.mana[actor.index()], [0; 6]);
            assert_eq!(view.state.life, [20; 2]);
            assert_eq!(
                view.state.own_hand.iter().map(|o| o.id).collect::<Vec<_>>(),
                [Id(4)]
            );
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == "Island" && o.tapped)
                    .count(),
                blue as usize
            );
            g.pair();
            if card == DAZE {
                g.bot(&Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None },
                });
            }
            assert_eq!(
                public(
                    &g.view(actor),
                    BOLT,
                    if card == NEGATION { Exile } else { Graveyard }
                ),
                1
            );
            assert!(g.view(other).stack.is_empty());
            g.replay();
        }
    }
}

#[test]
fn daze_returns_a_tapped_dual_and_only_the_payer_can_fund_the_tax() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (index, other) in [Player::One, Player::Two].into_iter().enumerate() {
        let actor = other.opponent();
        let land = ISLANDS[index];
        let mut g = Fixture::new(
            &defs,
            &format!("daze-pay-{land}"),
            other,
            [20; 2],
            vec![
                object("Mountain", other, Battlefield),
                object(BOLT, other, Hand),
                object(DAZE, actor, Hand),
                object(land, actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Volcanic Island", other, Battlefield),
            ],
        );
        let target = bolt(&mut g, other);
        g.pass();
        tap(&mut g, 4, Mana::Blue);
        let p = g.query_cast(actor, Id(3));
        assert_eq!(
            p.alternative,
            Some(AlternativePrompt::ReturnLand {
                candidates: vec![Id(4)]
            })
        );
        let daze = |land| alternative(3, target, AlternativePayment::ReturnLand { land: Id(land) });
        g.reject(actor, g.0.revision, daze(5));
        g.bot(&daze(4));
        let returned = g
            .view(actor)
            .state
            .own_hand
            .into_iter()
            .find(|o| o.card == land)
            .unwrap();
        assert_ne!(returned.id, Id(4));
        assert_no_private_id(&g.view(other), returned.id);
        assert_eq!(g.view(actor).mana[actor.index()], [0, 1, 0, 0, 0, 0]);

        g.pair();
        let frame = g.0.observe(other).unwrap();
        let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
            actor: payer,
            cost,
            target: taxed,
            mana_sources,
            ..
        })) = frame.prompt
        else {
            panic!("expected payer-side Daze tax");
        };
        assert_eq!((payer, cost.generic, taxed), (other, 1, target));
        assert_eq!(
            mana_sources
                .iter()
                .map(|source| source.source)
                .collect::<Vec<_>>(),
            [Id(6)]
        );
        let pay = Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: Some(RED) },
        };
        let funded = staged(pay.clone(), vec![use_mana(6, Mana::Red)]);
        g.reject(actor, frame.revision, funded.clone());
        g.reject(other, frame.revision, pay);
        g.reject(
            other,
            frame.revision,
            staged(
                Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some([0; 6]),
                    },
                },
                vec![use_mana(6, Mana::Red)],
            ),
        );
        if index == 0 {
            g.act(funded);
        } else {
            let mana = mana_sources[0].choices[0];
            let mut payment = [0; 6];
            payment[mana.index()] = 1;
            g.bot(&staged(
                Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some(payment),
                    },
                },
                vec![use_mana(6, mana)],
            ));
        }
        assert_eq!(g.view(other).mana[other.index()], [0; 6]);
        assert_eq!(g.view(other).stack[0].object, target);
        g.pair();
        assert_eq!(g.view(actor).state.life[actor.index()], 17);
        assert_eq!(public(&g.view(other), BOLT, Graveyard), 1);
        g.replay();
    }
}

#[test]
fn alternative_costs_survive_an_uncounterable_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in [DAZE, NEGATION, WILL] {
        for other in [Player::One, Player::Two] {
            let actor = other.opponent();
            let mut g = Fixture::new(
                &defs,
                &format!("protected-{card}-{actor:?}"),
                other,
                [20; 2],
                vec![
                    object("Mountain", other, Battlefield),
                    object(BOLT, other, Hand),
                    object(card, actor, Hand),
                    object(PITCH, actor, Hand),
                    object("Mountain", actor, Hand),
                    object("Volcanic Island", actor, Battlefield),
                    object("Forest", other, Battlefield),
                    object("Veil of Summer", other, Hand),
                    object("Mountain", other, Library),
                ],
            );
            let target = bolt(&mut g, other);
            g.act(staged(
                Action::CastSpell {
                    spell: Id(8),
                    payment: [0, 0, 0, 0, 1, 0],
                },
                vec![use_mana(7, Mana::Green)],
            ));
            g.pair();
            assert!(g.view(actor).uncounterable_players.contains(&other));
            g.pass();
            let prompt = g.query_cast(actor, Id(3));
            assert_eq!(prompt.targets, [Target::Object(target)]);
            let due = u16::from(card == WILL);
            let payment = if card == DAZE {
                AlternativePayment::ReturnLand { land: Id(6) }
            } else {
                assert_eq!(
                    prompt.alternative,
                    Some(AlternativePrompt::ExileCard {
                        life: due,
                        candidates: vec![Id(4)],
                    })
                );
                for bad in [3, 5, 9] {
                    g.reject(actor, g.0.revision, alternative(3, target, pitch(bad)));
                }
                pitch(4)
            };
            let cast = alternative(3, target, payment.clone());
            let rev = g.0.revision;
            g.act(cast.clone());
            g.reject(actor, rev + 1, cast);
            let after = g.view(actor);
            assert_eq!(
                after.stack.last().unwrap().cost_choice,
                Some(CastCostChoice::Alternative {
                    payment,
                    life_paid: u32::from(due),
                })
            );
            assert_eq!(after.state.life[actor.index()], 20 - i32::from(due));
            g.pair();
            if card == DAZE {
                assert!(
                    matches!(g.0.observe(other).unwrap().prompt, Some(Prompt::Resolution(ResolutionPrompt::PayMana { target: id, .. })) if id == target)
                );
                g.act(Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None },
                });
            }
            let after = g.view(other);
            assert_eq!(after.stack[0].object, target);
            assert_eq!(after.stack.len(), 1);
            assert_eq!(public(&after, BOLT, Exile), 0);
            assert_eq!(public(&after, PITCH, Exile), usize::from(card != DAZE));
            assert_eq!(public(&after, card, Graveyard), 1);
            g.pair();
            assert_eq!(g.view(actor).state.life[actor.index()], 17 - i32::from(due));
            g.replay();
        }
    }
}

#[test]
fn spell_target_domains_and_negations_lost_target_preserve_paid_costs() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in [DAZE, NEGATION, WILL] {
        let actor = Player::Two;
        let other = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("target-domain-{card}"),
            other,
            [20; 2],
            vec![
                object("Mountain", other, Battlefield),
                object(BOLT, other, Hand),
                object(card, actor, Hand),
                object(PITCH, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Mishra's Bauble", other, Battlefield),
                object("Gilded Drake", other, Hand),
                object("Counterspell", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
            ],
        );
        g.act(staged(
            Action::CastCreature {
                spell: Id(9),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(6, Mana::Blue), use_mana(7, Mana::Blue)],
        ));
        let creature = g.top(other);
        g.act(Action::ActivateArtifact {
            source: Id(8),
            target: actor,
        });
        let ability = g.top(other);
        let bolt = bolt(&mut g, other);
        g.pass();
        let mut targets = vec![Target::Object(bolt)];
        if card != NEGATION {
            targets.insert(0, Target::Object(creature));
        }
        let prompt = g.query_cast(actor, Id(3));
        assert_eq!(prompt.targets, targets);
        let payment = if card == DAZE {
            AlternativePayment::ReturnLand { land: Id(5) }
        } else {
            pitch(4)
        };
        g.reject(
            actor,
            g.0.revision,
            alternative(3, ability, payment.clone()),
        );
        if card == NEGATION {
            g.reject(
                actor,
                g.0.revision,
                alternative(3, creature, payment.clone()),
            );
        }
        g.act(alternative(3, bolt, payment));
        g.pass();
        g.act(staged(
            cast(10, Target::Object(bolt), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(11, Mana::Blue), use_mana(12, Mana::Blue)],
        ));
        g.pair();
        g.pair();
        let after = g.view(other);
        assert_eq!(
            after.stack.iter().map(|s| s.object).collect::<Vec<_>>(),
            [creature, ability]
        );
        assert!(after.resolving.is_none());
        assert_eq!(public(&after, BOLT, Graveyard), 1);
        assert_eq!(public(&after, BOLT, Exile), 0);
        assert_eq!(public(&after, PITCH, Exile), usize::from(card != DAZE));
        assert_eq!(
            after.state.life[actor.index()],
            20 - i32::from(card == WILL)
        );
        if card == DAZE {
            assert_eq!(
                g.view(actor)
                    .state
                    .own_hand
                    .iter()
                    .filter(|o| o.card == "Island")
                    .count(),
                1
            );
        }
        g.replay();
    }
}

#[test]
fn last_life_will_is_a_human_option_but_the_bot_uses_mana_or_passes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for islands in [0, 5] {
        let actor = Player::Two;
        let other = actor.opponent();
        let mut objects = vec![
            object("Mountain", other, Battlefield),
            object(BOLT, other, Hand),
            object(WILL, actor, Hand),
            object(PITCH, actor, Hand),
        ];
        objects.extend((0..islands).map(|_| object("Island", actor, Battlefield)));
        let mut g = Fixture::new(
            &defs,
            &format!("last-life-will-{islands}"),
            other,
            [20, 1],
            objects,
        );
        let target = bolt(&mut g, other);
        g.pass();
        assert_eq!(
            g.query_cast(actor, Id(3)).alternative,
            Some(AlternativePrompt::ExileCard {
                life: 1,
                candidates: vec![Id(4)],
            })
        );
        let expected = if islands == 5 {
            staged(
                cast(3, Target::Object(target), [0, 5, 0, 0, 0, 0]),
                (5..10).map(|id| use_mana(id, Mana::Blue)).collect(),
            )
        } else {
            Action::Pass
        };
        g.bot(&expected);
        assert_eq!(public(&g.view(other), PITCH, Exile), 0);
        if islands > 0 {
            assert_eq!(g.view(actor).state.life, [20, 1]);
            g.pair();
        } else {
            assert_eq!(g.view(actor).state.life, [20, -2]);
            assert_eq!(g.view(actor).progress, Progress::Winner(other));
        }
        g.replay();
    }

    let mut g = Fixture::new(
        &defs,
        "human-will-pays-last-life",
        Player::One,
        [20, 1],
        vec![
            object("Mountain", Player::One, Battlefield),
            object(BOLT, Player::One, Hand),
            object(WILL, Player::Two, Hand),
            object(PITCH, Player::Two, Hand),
        ],
    );
    let target = bolt(&mut g, Player::One);
    g.pass();
    g.act(alternative(3, target, pitch(4)));
    let after = g.view(Player::Two);
    assert_eq!(after.state.life, [20, 0]);
    assert_eq!(after.progress, Progress::Winner(Player::One));
    assert_eq!(after.stack.len(), 2);
    assert_eq!(after.stack[0].object, target);
    assert_eq!(public(&after, PITCH, Exile), 1);
    assert!(g.game().decision_actor().is_none());
    g.replay();
}

#[test]
fn negation_rechecks_current_spell_type_after_the_layer_source_leaves() {
    use continuous::{Selection, StaticEffect};
    use layers::Change;

    let mut defs = mtg_cards::turn_scenario_definitions();
    let lens = "Stack Lens";
    defs.insert(
        lens.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    defs.set_continuous_effects(
        lens,
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Stack,
                card_type: Some(CardType::Creature),
                color: None,
                controller: None,
            },
            changes: vec![Change::Types {
                add: [CardType::Artifact].into(),
                remove: [CardType::Creature].into(),
            }],
        }],
    )
    .unwrap();
    let a = Player::One;
    let b = Player::Two;
    let mut g = Fixture::new(
        &defs,
        "negation-spell-type-recheck",
        a,
        [20; 2],
        vec![
            object("Gilded Drake", a, Hand),
            object("Abrade", a, Hand),
            object("Island", a, Battlefield),
            object("Island", a, Battlefield),
            object("Mountain", a, Battlefield),
            object("Mountain", a, Battlefield),
            object(lens, b, Battlefield),
            object(NEGATION, b, Hand),
            object("Island", b, Battlefield),
            object("Island", b, Battlefield),
            object("Island", b, Battlefield),
        ],
    );
    g.act(staged(
        Action::CastCreature {
            spell: Id(1),
            payment: [0, 2, 0, 0, 0, 0],
        },
        [3, 4].map(|id| use_mana(id, Mana::Blue)).to_vec(),
    ));
    let drake = g.top(a);
    g.pass();
    assert_eq!(g.query_cast(b, Id(8)).targets, [Target::Object(drake)]);
    // The legacy mana heuristic also reads the current type. The stack
    // representation still remembers that the cast used CastCreature.
    let decision = crate::choose_decision(
        g.game(),
        &mut mtg_policy::controlled::ControlledPolicy::new(&defs),
        &mut WorkBudget { remaining: 10000 },
    )
    .unwrap();
    assert_eq!(
        decision.action,
        Action::TapLand {
            source: Id(9),
            mana: Mana::Blue,
        }
    );
    g.bot(&staged(
        cast(8, Target::Object(drake), [0, 3, 0, 0, 0, 0]),
        [9, 10, 11].map(|id| use_mana(id, Mana::Blue)).to_vec(),
    ));
    g.pass();
    g.act(staged(
        Action::CastMode {
            spell: Id(2),
            mode: 1,
            target: Target::Object(Id(7)),
            payment: [0, 0, 0, 2, 0, 0],
        },
        [5, 6].map(|id| use_mana(id, Mana::Red)).to_vec(),
    ));
    g.pair();
    let after = g.view(b);
    assert!(
        after.characteristics[&drake]
            .types
            .contains(&CardType::Creature)
    );
    g.pair();
    let after = g.view(b);
    assert_eq!(after.stack[0].object, drake);
    assert_eq!(after.stack.len(), 1);
    assert_eq!(public(&after, "Gilded Drake", Exile), 0);
    assert_eq!(public(&after, NEGATION, Graveyard), 1);
    assert_eq!(after.mana[b.index()], [0; 6]);
    g.replay();
}
