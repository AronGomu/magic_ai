use mtg_core::{ObjectId as Id, Player, PublicObject, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Recording, Source};

const SEATS: [Player; 2] = [Player::One, Player::Two];

struct Fixture<'a> {
    game: Game<'a>,
    case: Case,
    views: Vec<[View; 2]>,
}

impl<'a> Fixture<'a> {
    fn new(
        defs: &'a Definitions,
        name: &str,
        active: Player,
        objects: &[(&str, Player, Zone)],
    ) -> Self {
        let setup = Setup {
            active,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        };
        let game = Game::with_turns(defs, &setup).unwrap();
        let views = vec![SEATS.map(|p| game.observe(p))];
        Self {
            game,
            views,
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: format!("{name}-{active:?}"),
                source: Source {
                    engine: "project".into(),
                    revision: "MagicCompRules-20261106".into(),
                    file: "crates/mtg-runner/tests/featured_lands.rs".into(),
                    method: name.into(),
                    license: "project".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
        }
    }

    fn act(&mut self, actor: Player, action: Action) {
        self.game
            .act(actor, &action)
            .unwrap_or_else(|err| panic!("{actor:?} {action:?}: {err:?}"));
        self.record(Decision { actor, action });
    }

    fn record(&mut self, decision: Decision) {
        self.case.decisions.push(decision);
        self.views.push(SEATS.map(|p| self.game.observe(p)));
    }

    fn passes(&mut self, first: Player) {
        self.act(first, Action::Pass);
        self.act(first.opponent(), Action::Pass);
    }

    fn reject(&mut self, actor: Player, action: Action, error: Error) {
        let snapshot = self.game.snapshot().clone();
        let decision_actor = self.game.decision_actor();
        let views = SEATS.map(|p| self.game.observe(p));
        assert_eq!(self.game.act(actor, &action), Err(error), "{action:?}");
        assert_eq!(self.game.snapshot(), &snapshot);
        assert_eq!(SEATS.map(|p| self.game.observe(p)), views);
        assert_eq!(self.game.decision_actor(), decision_actor);
    }

    fn public(&self, name: &str, zone: Zone) -> PublicObject {
        let find = |p| {
            let mut objects = self
                .game
                .observe(p)
                .state
                .public_objects
                .into_iter()
                .filter(|o| o.card == name && o.zone == zone);
            let object = objects.next().expect(name);
            assert!(objects.next().is_none(), "{name} duplicated in {zone:?}");
            object
        };
        let first = find(Player::One);
        assert_eq!(first, find(Player::Two));
        first
    }

    fn verify(mut self, defs: &Definitions, life: [i32; 2], step: Step) {
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(step),
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        });
        let recording = verify(&self.case, defs);
        assert_eq!(
            recording
                .checkpoints
                .iter()
                .map(|checkpoint| &checkpoint.observations)
                .collect::<Vec<_>>(),
            self.views.iter().collect::<Vec<_>>()
        );
    }
}

fn verify(case: &Case, defs: &Definitions) -> Recording {
    let first = rules::execute(case, defs).unwrap();
    rules::verify(&first, defs).unwrap();
    let bytes = serde_json::to_vec(&first).unwrap();
    assert_eq!(
        bytes,
        serde_json::to_vec(&rules::execute(case, defs).unwrap()).unwrap()
    );
    if let Some(dir) = std::env::var_os("MAGIC_AI_FEATURED_LAND_RECORDINGS") {
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{}.json", case.name)),
            bytes,
        )
        .unwrap();
    }
    first
}

fn tap(source: Id, mana: Mana) -> Action {
    Action::TapLand { source, mana }
}

fn activate(source: Id, target: Id) -> Action {
    Action::ActivateLand {
        source,
        target: Target::Object(target),
    }
}

fn one_mana(mana: Mana) -> [u16; 6] {
    let mut pool = [0; 6];
    pool[mana.index()] = 1;
    pool
}

#[test]
fn land_play_and_immediate_mana_are_special_action_and_stackless_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        for (name, mana, choices, subtypes) in [
            (
                "Volcanic Island",
                Mana::Blue,
                &[Mana::Blue, Mana::Red][..],
                &["Island", "Mountain"][..],
            ),
            (
                "Volcanic Island",
                Mana::Red,
                &[Mana::Blue, Mana::Red][..],
                &["Island", "Mountain"][..],
            ),
            (
                "Wasteland",
                Mana::Colorless,
                &[Mana::Colorless][..],
                &[][..],
            ),
        ] {
            let mut f = Fixture::new(
                &defs,
                &format!("play-{mana:?}"),
                actor,
                &[
                    (name, actor, Zone::Hand),
                    ("Scalding Tarn", actor, Zone::Hand),
                    ("Flooded Strand", other, Zone::Hand),
                    ("Thundering Falls", other, Zone::Battlefield),
                ],
            );
            let play = Action::PlayLand { land: Id(1) };
            assert_eq!(f.game.priority_prompt(actor).unwrap().lands, [Id(1), Id(2)]);
            f.reject(other, play.clone(), Error::Priority);
            f.act(actor, play);
            let land = f.public(name, Zone::Battlefield);
            assert_ne!(land.id, Id(1));
            assert_eq!(
                (land.owner, land.controller, land.tapped),
                (actor, actor, false)
            );
            for observer in SEATS {
                let view = f.game.observe(observer);
                let current = &view.characteristics[&land.id];
                assert_eq!(current.types, [CardType::Land].into());
                assert_eq!(
                    current.subtypes,
                    subtypes.iter().map(|&t| t.to_owned()).collect()
                );
                assert!(!current.supertypes.contains("Basic"));
                assert_eq!(view.turn.unwrap().lands_played, 1);
                assert!(view.stack.is_empty());
                assert_eq!(view.state.priority, actor);
            }

            let prompt = f.game.priority_prompt(actor).unwrap();
            assert!(prompt.lands.is_empty());
            assert_eq!(prompt.mana_sources, [land.id]);
            assert_eq!(
                prompt.targeted_ability_sources.contains(&land.id),
                name == "Wasteland"
            );
            f.reject(actor, Action::PlayLand { land: Id(2) }, Error::Timing);
            assert_eq!(f.game.mana_prompt(actor, land.id).unwrap().choices, choices);
            f.reject(actor, tap(land.id, Mana::Green), Error::Choice);
            f.act(actor, tap(land.id, mana));
            assert!(f.public(name, Zone::Battlefield).tapped);
            for observer in SEATS {
                let view = f.game.observe(observer);
                assert_eq!(view.mana[actor.index()], one_mana(mana));
                assert_eq!(view.mana[other.index()], [0; 6]);
                assert!(view.stack.is_empty());
                assert_eq!(view.state.priority, actor);
            }
            assert!(
                f.game
                    .priority_prompt(actor)
                    .unwrap()
                    .mana_sources
                    .is_empty()
            );
            f.reject(actor, tap(land.id, mana), Error::IllegalObject);
            if name == "Wasteland" {
                assert!(
                    f.game
                        .priority_prompt(actor)
                        .unwrap()
                        .targeted_ability_sources
                        .is_empty()
                );
                f.reject(actor, activate(land.id, Id(4)), Error::IllegalObject);
            }
            f.act(actor, Action::Pass);
            assert!(f.game.priority_prompt(other).unwrap().lands.is_empty());
            f.reject(other, Action::PlayLand { land: Id(3) }, Error::Timing);
            f.act(other, Action::Pass);
            assert_eq!(f.game.observe(actor).mana, [[0; 6]; 2]);
            f.reject(actor, Action::PlayLand { land: Id(2) }, Error::Timing);
            f.verify(&defs, [20; 2], Step::BeginningCombat);
        }
    }
}

#[test]
fn bot_funds_both_printed_volcanic_colors_through_normal_cast_routing() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        for (name, mana) in [("Brainstorm", Mana::Blue), ("Lightning Bolt", Mana::Red)] {
            let other = actor.opponent();
            let mut f = Fixture::new(
                &defs,
                name,
                actor,
                &[
                    ("Volcanic Island", actor, Zone::Battlefield),
                    (name, actor, Zone::Hand),
                    ("Ponder", actor, Zone::Library),
                    ("Daze", actor, Zone::Library),
                    ("Wasteland", actor, Zone::Library),
                ],
            );
            let d = mtg_runner::policy_step(
                &mut f.game,
                &mut GeneralistPolicy::new(&defs),
                &mut WorkBudget { remaining: 1000 },
            )
            .unwrap();
            assert_eq!(d.actor, actor);
            let Action::PayWithManaAbilities { action, abilities } = &d.action else {
                panic!("expected funded {name}, got {d:?}");
            };
            assert_eq!(
                abilities,
                &[ManaUse {
                    source: Id(1),
                    mana
                }]
            );
            match &**action {
                Action::CastSpell { spell, .. } if mana == Mana::Blue => assert_eq!(*spell, Id(2)),
                Action::Cast { spell, target, .. } if mana == Mana::Red => {
                    assert_eq!((*spell, *target), (Id(2), Target::Player(other)));
                }
                _ => panic!("wrong cast for {name}: {action:?}"),
            }
            f.record(d);
            let view = f.game.observe(actor);
            assert_eq!(view.stack.len(), 1);
            assert_eq!(view.mana, [[0; 6]; 2]);
            assert!(f.public("Volcanic Island", Zone::Battlefield).tapped);
            f.passes(actor);
            let mut life = [20; 2];
            if mana == Mana::Blue {
                let Some(ResolutionPrompt::HandToTop {
                    candidates, count, ..
                }) = f.game.resolution_prompt(actor).unwrap()
                else {
                    panic!("expected Brainstorm put-back");
                };
                assert_eq!(count, 2);
                let cards = candidates.into_iter().take(count).collect();
                f.act(
                    actor,
                    Action::Resolve {
                        choice: ResolutionChoice::Order { cards },
                    },
                );
            } else {
                life[other.index()] = 17;
            }
            f.verify(&defs, life, Step::PrecombatMain);
        }
    }
}

#[test]
fn volcanic_and_wasteland_fund_price_and_each_counts_once() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut f = Fixture::new(
            &defs,
            "price-payment",
            actor,
            &[
                ("Volcanic Island", actor, Zone::Battlefield),
                ("Wasteland", actor, Zone::Battlefield),
                ("Price of Progress", actor, Zone::Hand),
                ("Island", other, Zone::Battlefield),
                ("Thundering Falls", other, Zone::Battlefield),
                ("Polluted Delta", actor, Zone::Hand),
            ],
        );
        let cast = |mana| Action::PayWithManaAbilities {
            action: Box::new(Action::CastSpell {
                spell: Id(3),
                payment: [0, 0, 0, 1, 0, 1],
            }),
            abilities: vec![
                ManaUse {
                    source: Id(2),
                    mana: Mana::Colorless,
                },
                ManaUse {
                    source: Id(1),
                    mana,
                },
            ],
        };
        f.reject(actor, cast(Mana::Green), Error::Choice);
        f.act(actor, cast(Mana::Red));
        assert_eq!(f.game.observe(actor).stack.len(), 1);
        assert_eq!(f.game.observe(actor).mana, [[0; 6]; 2]);
        assert!(f.public("Wasteland", Zone::Battlefield).tapped);
        assert!(f.public("Volcanic Island", Zone::Battlefield).tapped);
        assert!(f.game.priority_prompt(actor).unwrap().lands.is_empty());
        f.reject(actor, Action::PlayLand { land: Id(6) }, Error::Timing);
        f.passes(actor);
        let mut life = [18; 2];
        life[actor.index()] = 16;
        f.verify(&defs, life, Step::PrecombatMain);
    }
}

#[test]
fn wasteland_target_selection_and_bot_destruction_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        for self_target in [false, true] {
            let mut f = Fixture::new(
                &defs,
                if self_target {
                    "wasteland-self"
                } else {
                    "wasteland-destroy"
                },
                actor,
                &[
                    ("Wasteland", actor, Zone::Battlefield),
                    ("Volcanic Island", other, Zone::Battlefield),
                    ("Island", other, Zone::Battlefield),
                    ("Scalding Tarn", other, Zone::Hand),
                    ("Dragon's Rage Channeler", other, Zone::Battlefield),
                ],
            );
            assert_eq!(
                f.game.activation_prompt(actor, Id(1)).unwrap().targets,
                [Target::Object(Id(1)), Target::Object(Id(2))]
            );
            for invalid in [Id(3), Id(4), Id(5), Id(99)] {
                f.reject(actor, activate(Id(1), invalid), Error::Target);
            }
            f.reject(other, activate(Id(1), Id(2)), Error::Priority);
            let target = if self_target { Id(1) } else { Id(2) };
            let expected = activate(Id(1), target);
            if self_target {
                f.act(actor, expected);
            } else {
                let d = mtg_runner::policy_step(
                    &mut f.game,
                    &mut GeneralistPolicy::new(&defs),
                    &mut WorkBudget { remaining: 1000 },
                )
                .unwrap();
                assert_eq!((d.actor, &d.action), (actor, &expected));
                f.record(d);
            }

            let sacrificed = f.public("Wasteland", Zone::Graveyard);
            assert_ne!(sacrificed.id, Id(1));
            assert_eq!(sacrificed.owner, actor);
            for observer in SEATS {
                let view = f.game.observe(observer);
                assert_eq!(view.state.priority, actor);
                assert_eq!(view.stack.len(), 1);
                let item = &view.stack[0];
                assert_eq!(item.controller, actor);
                assert_ne!(item.object, sacrificed.id);
                assert!(matches!(
                    &item.kind, SpellKind::TargetedAbility {
                        source: Id(1), source_card, target: Target::Object(id), ..
                    } if source_card == "Wasteland" && *id == target
                ));
            }
            f.passes(actor);
            assert_eq!(f.public("Wasteland", Zone::Graveyard), sacrificed);
            if self_target {
                assert_eq!(f.public("Volcanic Island", Zone::Battlefield).id, Id(2));
            } else {
                let destroyed = f.public("Volcanic Island", Zone::Graveyard);
                assert_ne!(destroyed.id, Id(2));
                assert_eq!(destroyed.owner, other);
            }
            f.verify(&defs, [20; 2], Step::PrecombatMain);
        }
    }
}

#[test]
fn daze_returns_tapped_volcanic_in_response_and_consign_rejects_wasteland() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut f = Fixture::new(
            &defs,
            "wasteland-daze",
            actor,
            &[
                ("Wasteland", actor, Zone::Battlefield),
                ("Volcanic Island", other, Zone::Battlefield),
                ("Thundering Falls", actor, Zone::Battlefield),
                ("Lightning Bolt", actor, Zone::Hand),
                ("Daze", other, Zone::Hand),
                ("Consign to Memory", other, Zone::Hand),
            ],
        );
        f.act(actor, tap(Id(3), Mana::Red));
        f.act(
            actor,
            Action::Cast {
                spell: Id(4),
                target: Target::Player(other),
                payment: one_mana(Mana::Red),
            },
        );
        let bolt = f.game.observe(actor).stack[0].object;
        f.act(actor, activate(Id(1), Id(2)));
        let wasteland = f.game.observe(actor).stack[1].object;
        let sacrificed = f.public("Wasteland", Zone::Graveyard);
        f.act(actor, Action::Pass);
        f.act(other, tap(Id(2), Mana::Blue));
        assert!(f.game.cast_prompt(other, Id(6)).unwrap().targets.is_empty());
        f.reject(
            other,
            Action::CastReplicate {
                spell: Id(6),
                target: Target::Object(wasteland),
                times: 0,
                payment: one_mana(Mana::Blue),
            },
            Error::Target,
        );
        assert_eq!(
            f.game.cast_prompt(other, Id(5)).unwrap().alternative,
            Some(AlternativePrompt::ReturnLand {
                candidates: vec![Id(2)]
            })
        );
        f.act(
            other,
            Action::CastAlternative {
                spell: Id(5),
                target: Target::Object(bolt),
                alternative: AlternativePayment::ReturnLand { land: Id(2) },
            },
        );
        let defender = f.game.observe(other);
        let attacker = f.game.observe(actor);
        assert_eq!(defender.stack.len(), 3);
        assert_eq!(attacker.stack, defender.stack);
        let returned = defender
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Volcanic Island")
            .unwrap();
        assert_ne!(returned.id, Id(2));
        assert!(!returned.tapped);
        assert!(!attacker.characteristics.contains_key(&returned.id));
        assert!(!attacker.characteristics.contains_key(&Id(2)));
        assert_eq!(defender.mana[other.index()], one_mana(Mana::Blue));
        f.passes(other);
        f.act(
            actor,
            Action::Resolve {
                choice: ResolutionChoice::PayMana { payment: None },
            },
        );
        assert_eq!(f.game.observe(actor).stack[0].object, wasteland);
        f.passes(actor);
        assert_eq!(f.public("Wasteland", Zone::Graveyard), sacrificed);
        assert!(f.game.observe(other).state.own_hand.contains(returned));
        f.verify(&defs, [20; 2], Step::PrecombatMain);
    }
}

#[test]
fn historical_wasteland_fixture_inputs_replay_on_current_source() {
    let defs = mtg_cards::turn_scenario_definitions();
    for text in [
        include_str!("../../../fixtures/lands/wastelandDestroysDual.json"),
        include_str!("../../../fixtures/lands/fetchRespondsToWasteland.json"),
        include_str!("../../../fixtures/lands/stifleWasteland.json"),
    ] {
        verify(&serde_json::from_str(text).unwrap(), &defs);
    }
}

fn free_instant(defs: &mut Definitions, name: &str, effect: Effect) {
    defs.insert(
        name.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect,
        },
    );
}

fn cast_at(spell: Id, target: Id) -> Action {
    Action::Cast {
        spell,
        target: Target::Object(target),
        payment: [0; 6],
    }
}

#[test]
fn wasteland_rechecks_live_basic_status_and_honors_destruction_protection() {
    use continuous::Duration;
    use layers::Change;

    for (name, effect) in [
        (
            "basic-response",
            Effect::ChangeCharacteristics {
                target_type: Some(CardType::Land),
                changes: vec![Change::Supertypes {
                    add: ["Basic".into()].into(),
                    remove: Default::default(),
                }],
                duration: Duration::UntilCleanup,
            },
        ),
        (
            "indestructible-response",
            Effect::ChangeCharacteristics {
                target_type: Some(CardType::Land),
                changes: vec![Change::Ability("Indestructible".into())],
                duration: Duration::UntilCleanup,
            },
        ),
        ("regeneration-response", Effect::RegeneratePermanent),
    ] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        free_instant(&mut defs, name, effect);
        for actor in SEATS {
            let other = actor.opponent();
            let mut f = Fixture::new(
                &defs,
                name,
                actor,
                &[
                    ("Wasteland", actor, Zone::Battlefield),
                    ("Volcanic Island", other, Zone::Battlefield),
                    (name, other, Zone::Hand),
                ],
            );
            f.act(actor, activate(Id(1), Id(2)));
            let sacrificed = f.public("Wasteland", Zone::Graveyard);
            f.act(actor, Action::Pass);
            f.act(other, cast_at(Id(3), Id(2)));
            f.passes(other);

            let view = f.game.observe(actor);
            assert_eq!(view.stack.len(), 1);
            let current = &view.characteristics[&Id(2)];
            assert_eq!(
                current.subtypes,
                ["Island".into(), "Mountain".into()].into()
            );
            assert_eq!(
                current.supertypes.contains("Basic"),
                name == "basic-response"
            );
            assert_eq!(
                current.abilities.contains("Indestructible"),
                name == "indestructible-response"
            );
            assert_eq!(
                view.regeneration_shields.len(),
                usize::from(name == "regeneration-response")
            );
            f.passes(actor);
            let saved = f.public("Volcanic Island", Zone::Battlefield);
            assert_eq!(saved.id, Id(2));
            assert_eq!(saved.tapped, name == "regeneration-response");
            assert!(f.game.observe(actor).regeneration_shields.is_empty());
            assert_eq!(f.public("Wasteland", Zone::Graveyard), sacrificed);
            f.verify(&defs, [20; 2], Step::PrecombatMain);
        }
    }
}

#[test]
fn wasteland_controller_activates_and_both_lands_move_to_their_owners() {
    for actor in SEATS {
        let other = actor.opponent();
        let mut defs = mtg_cards::turn_scenario_definitions();
        for (name, recipient) in [("Borrowed Ground", actor), ("Lent Ground", other)] {
            free_instant(
                &mut defs,
                name,
                Effect::ChangeCharacteristics {
                    target_type: Some(CardType::Land),
                    changes: vec![layers::Change::Control(recipient)],
                    duration: continuous::Duration::UntilCleanup,
                },
            );
        }
        let mut f = Fixture::new(
            &defs,
            "wasteland-controller",
            actor,
            &[
                ("Wasteland", other, Zone::Battlefield),
                ("Volcanic Island", actor, Zone::Battlefield),
                ("Borrowed Ground", actor, Zone::Hand),
                ("Lent Ground", actor, Zone::Hand),
            ],
        );
        f.reject(actor, activate(Id(1), Id(2)), Error::IllegalObject);
        f.act(actor, cast_at(Id(3), Id(1)));
        f.passes(actor);
        f.act(actor, cast_at(Id(4), Id(2)));
        f.passes(actor);
        assert_eq!(f.public("Wasteland", Zone::Battlefield).controller, actor);
        assert_eq!(
            f.public("Volcanic Island", Zone::Battlefield).controller,
            other
        );
        f.act(actor, activate(Id(1), Id(2)));
        assert_eq!(f.game.observe(actor).stack[0].controller, actor);
        f.passes(actor);
        let source = f.public("Wasteland", Zone::Graveyard);
        let target = f.public("Volcanic Island", Zone::Graveyard);
        assert_eq!((source.owner, source.controller), (other, other));
        assert_eq!((target.owner, target.controller), (actor, actor));
        assert_ne!(source.id, Id(1));
        assert_ne!(target.id, Id(2));
        f.verify(&defs, [20; 2], Step::PrecombatMain);
    }
}

#[test]
fn wasteland_tap_sacrifice_and_destruction_resume_through_separate_replacement_choices() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for name in ["Silt Vault", "Clay Vault"] {
        defs.insert(
            name.into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_graveyard_replacements(
            name,
            vec![GraveyardReplacement {
                player: ReplacementPlayer::Opponent,
                include_tokens: false,
                counter: None,
            }],
        )
        .unwrap();
    }
    for actor in SEATS {
        let other = actor.opponent();
        let mut f = Fixture::new(
            &defs,
            "wasteland-zone-replacements",
            actor,
            &[
                ("Wasteland", actor, Zone::Battlefield),
                ("Volcanic Island", other, Zone::Battlefield),
                ("Silt Vault", other, Zone::Battlefield),
                ("Clay Vault", other, Zone::Battlefield),
                ("Silt Vault", actor, Zone::Battlefield),
                ("Clay Vault", actor, Zone::Battlefield),
            ],
        );
        f.act(actor, activate(Id(1), Id(2)));
        let prompt = f.game.replacement_prompt(actor).unwrap().unwrap();
        assert_eq!(prompt.cost, Some(ZoneCost::Sacrifice));
        assert_eq!(prompt.effects.len(), 2);
        assert!(f.game.replacement_prompt(other).is_err());
        let land = f.public("Wasteland", Zone::Battlefield);
        assert_eq!(land.id, Id(1));
        assert!(land.tapped);
        for observer in SEATS {
            assert!(f.game.observe(observer).stack.is_empty());
            assert!(f.game.priority_prompt(observer).is_err());
        }
        f.act(
            actor,
            Action::ChooseReplacement {
                effect: prompt.effects[0].id,
            },
        );
        let exiled = f.public("Wasteland", Zone::Exile);
        assert_ne!(exiled.id, Id(1));
        assert_eq!(f.game.observe(actor).stack.len(), 1);

        f.passes(actor);
        let prompt = f.game.replacement_prompt(other).unwrap().unwrap();
        assert_eq!(prompt.cost, None);
        assert_eq!(prompt.effects.len(), 2);
        assert!(f.game.replacement_prompt(actor).is_err());
        assert_eq!(f.public("Volcanic Island", Zone::Battlefield).id, Id(2));
        f.act(
            other,
            Action::ChooseReplacement {
                effect: prompt.effects[1].id,
            },
        );
        assert_ne!(f.public("Volcanic Island", Zone::Exile).id, Id(2));
        assert_eq!(f.public("Wasteland", Zone::Exile), exiled);
        f.verify(&defs, [20; 2], Step::PrecombatMain);
    }
}
