//! Ordinary decision and replay witnesses for CARD06 and the generated Monk.
use mtg_core::{ObjectId as Id, Player, PublicObject, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};

const CUTTER: &str = "Cori-Steel Cutter";
const MONK: &str = "Monk Token";
const BOLT: &str = "Lightning Bolt";
const FREE: [u16; 6] = [0; 6];
const MIXED: [u16; 6] = [0, 1, 0, 1, 0, 0];
const PLAYERS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
struct FlurryFixture {
    setup: Setup,
    destroy: Vec<SetupObject>,
    counter: Vec<SetupObject>,
}

struct Script<'a> {
    game: Game<'a>,
    defs: &'a Definitions,
    case: Case,
    views: Vec<[View; 2]>,
    snapshots: Vec<String>,
    caster: Player,
}

impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, name: &str, caster: Player, mut setup: Setup) -> Self {
        if caster != setup.active {
            setup.active = caster;
            for object in &mut setup.objects {
                object.owner = object.owner.opponent();
            }
        }
        let game = Game::with_turns_and_random(defs, &setup, &[]).unwrap();
        Self {
            views: vec![PLAYERS.map(|p| game.observe(p))],
            snapshots: vec![mtg_replay::hash(game.snapshot()).unwrap()],
            game,
            defs,
            case: Case {
                schema: 5,
                name: format!("{name}-{caster:?}"),
                source: Source {
                    engine: "project-original".into(),
                    revision: "Q02 CARD06".into(),
                    file: file!().into(),
                    method: name.into(),
                    license: "project".into(),
                },
                flow: Flow::Turns,
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
            caster,
        }
    }

    fn view(&self) -> View {
        self.game.observe(self.caster)
    }

    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game
            .act(actor, &action)
            .unwrap_or_else(|error| panic!("{actor:?} {action:?}: {error}"));
        self.case.decisions.push(Decision { actor, action });
        self.views.push(PLAYERS.map(|p| self.game.observe(p)));
        self.snapshots
            .push(mtg_replay::hash(self.game.snapshot()).unwrap());
    }

    fn resolve(&mut self, choice: ResolutionChoice) {
        self.act(Action::Resolve { choice });
    }

    fn reject(&mut self, actor: Player, action: Action) {
        let before = self.game.snapshot().clone();
        let tape = self.game.recorded_random_outcomes().to_vec();
        assert!(self.game.act(actor, &action).is_err(), "{action:?}");
        assert_eq!(self.game.snapshot(), &before);
        assert_eq!(self.game.recorded_random_outcomes(), tape);
        assert_eq!(
            &PLAYERS.map(|p| self.game.observe(p)),
            self.views.last().unwrap()
        );
    }

    fn pair(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn fund(&mut self, action: Action, sources: &[(u64, Mana)]) {
        let actor = self.game.decision_actor().unwrap();
        let abilities: Vec<_> = sources
            .iter()
            .map(|&(source, mana)| ManaUse {
                source: Id(source),
                mana,
            })
            .collect();
        let before = self.game.snapshot().clone();
        let p = self
            .game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        let payment = p.cost.mana_payment(p.available).unwrap();
        assert_eq!(self.game.snapshot(), &before);
        self.act(Action::PayWithManaAbilities {
            action: Box::new(action.with_mana_allocation(payment).unwrap()),
            abilities,
        });
    }

    fn public(&self, card: &str, zone: Zone) -> PublicObject {
        let find = |actor| {
            self.game
                .observe(actor)
                .state
                .public_objects
                .into_iter()
                .find(|object| object.card == card && object.zone == zone)
                .unwrap()
        };
        let object = find(self.caster);
        assert_eq!(object, find(self.caster.opponent()));
        object
    }

    fn monk(&self, id: Id, size: i32, equipped: bool) {
        for actor in PLAYERS {
            let view = self.game.observe(actor);
            let object = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == id)
                .unwrap();
            assert_eq!(
                (object.card.as_str(), object.owner, object.controller),
                (MONK, self.caster, self.caster)
            );
            assert_eq!(object.zone, Zone::Battlefield);
            assert!(object.token);
            let stats = &view.characteristics[&id];
            assert_eq!(stats.stats, Some((size, size)));
            assert_eq!(stats.types, [CardType::Creature].into());
            assert_eq!(stats.colors, [Color::White].into());
            assert_eq!(stats.subtypes, ["Monk".into()].into());
            assert_eq!(stats.abilities.contains("Haste"), equipped);
            assert_eq!(stats.abilities.contains("Trample"), equipped);
        }
    }

    fn counts(&self) -> [u32; 2] {
        let turn = self.view().turn.unwrap();
        [self.caster, self.caster.opponent()].map(|p| turn.spells_cast[p.index()])
    }

    fn attach_prompt(&mut self, source: Id, attach: bool) -> Id {
        let Some(ResolutionPrompt::Attach {
            actor,
            equipment,
            creature,
        }) = self.game.resolution_prompt(self.caster).unwrap()
        else {
            panic!("expected flurry attachment prompt");
        };
        assert_eq!((actor, equipment), (self.caster, source));
        assert!(self.game.resolution_prompt(actor.opponent()).is_err());
        let choice = ResolutionChoice::Attach { attach };
        self.reject(
            actor.opponent(),
            Action::Resolve {
                choice: choice.clone(),
            },
        );
        self.reject(actor, Action::Pass);
        self.reject(
            actor,
            Action::Resolve {
                choice: ResolutionChoice::AttachCreatedToken {
                    creature: Some(source),
                },
            },
        );
        if attach {
            let decision = mtg_runner::choose_decision(
                &self.game,
                &mut GeneralistPolicy::new(self.defs),
                &mut WorkBudget { remaining: 100_000 },
            )
            .unwrap();
            assert_eq!(decision.actor, actor);
            assert_eq!(
                decision.action,
                Action::Resolve {
                    choice: choice.clone()
                }
            );
        }
        self.resolve(choice);
        creature
    }

    fn verify(mut self) {
        let final_view = &self.views.last().unwrap()[0];
        assert!(final_view.stack.is_empty());
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life: final_view.state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(final_view.turn.as_ref().unwrap().step),
            creatures: Some(final_view.creatures.clone()),
            hand_sizes: None,
            library_sizes: None,
        });
        let recording = rules::execute(&self.case, self.defs).unwrap();
        assert_eq!(recording.checkpoints.len(), self.views.len());
        for (point, (views, hash)) in recording
            .checkpoints
            .iter()
            .zip(self.views.iter().zip(&self.snapshots))
        {
            assert_eq!(&point.observations, views);
            assert_eq!(&point.state_hash, hash);
        }
        let bytes = serde_json::to_vec(&recording).unwrap();
        assert_eq!(
            bytes,
            serde_json::to_vec(&rules::execute(&self.case, self.defs).unwrap()).unwrap()
        );
        rules::verify(&serde_json::from_slice(&bytes).unwrap(), self.defs).unwrap();
        let mut tampered = recording;
        tampered.checkpoints.last_mut().unwrap().observations[1]
            .state
            .life[0] -= 1;
        assert!(rules::verify(&tampered, self.defs).is_err());
        if let Some(dir) = std::env::var_os("MTG_CARD06_RECORDINGS") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{}.json", self.case.name)),
                bytes,
            )
            .unwrap();
        }
    }
}

fn cast(spell: u64, target: Target) -> Action {
    Action::Cast {
        spell: Id(spell),
        target,
        payment: FREE,
    }
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn scenario(objects: Vec<SetupObject>) -> Setup {
    Setup {
        active: Player::One,
        life: [20; 2],
        objects,
    }
}

fn response_point(s: &Script<'_>) -> Value {
    let view = s.view();
    let tokens: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.token)
        .map(|o| {
            let c = &view.characteristics[&o.id];
            let (power, toughness) = c.stats.unwrap();
            s.monk(o.id, power, c.abilities.contains("Haste"));
            let Definition::TokenCreature { abilities, .. } = &s.defs[MONK] else {
                panic!()
            };
            let prowess = abilities.cast_triggers.iter().any(|trigger| {
                trigger.filter == CastFilter::NoncreatureSpell
                    && matches!(&trigger.ability, CastAbility::Instructions { instructions }
                    if instructions == &[Instruction::BoostSourceUntilEndOfTurn {
                        power: 1,
                        toughness: 1,
                    }])
            });
            json!([
                o.card,
                power,
                toughness,
                prowess,
                c.abilities.contains("Haste"),
                c.abilities.contains("Trample")
            ])
        })
        .collect();
    json!({
        "counts": s.counts(),
        "life": ([s.caster, s.caster.opponent()].map(|p| view.state.life[p.index()])),
        "stack_size": view.stack.len(),
        "cutter_on_board": view.state.public_objects.iter().any(|o| o.card == CUTTER && o.zone == Zone::Battlefield),
        "bolts_in_graveyard": view.state.public_objects.iter().filter(|o| o.card == BOLT && o.owner == s.caster && o.zone == Zone::Graveyard).count(),
        "tokens": tokens,
    })
}

#[test]
fn flurry_survives_real_responses_and_matches_pinned_xmage() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in PLAYERS {
        for destroy in [true, false] {
            let FlurryFixture {
                mut setup,
                destroy: abrade_setup,
                counter,
            } = serde_json::from_str(include_str!("../../../fixtures/card06/flurry.json")).unwrap();
            let (name, expected) = if destroy {
                setup.objects.extend(abrade_setup);
                (
                    "destroy",
                    include_str!("../../../fixtures/card06/xmage/destroy.json"),
                )
            } else {
                setup.objects.extend(counter);
                (
                    "counter",
                    include_str!("../../../fixtures/card06/xmage/counter.json"),
                )
            };
            let mut s = Script::new(&defs, name, caster, setup);
            let other = caster.opponent();
            let mut trace = json!({});
            s.fund(cast(4, Target::Player(other)), &[(2, Mana::Red)]);
            s.pair();
            assert_eq!(s.counts(), [1, 0]);
            s.fund(cast(5, Target::Player(other)), &[(3, Mana::Red)]);
            let [bolt, flurry]: [Spell; 2] = s
                .view()
                .stack
                .try_into()
                .unwrap_or_else(|_| panic!("expected bolt and flurry"));
            assert!(
                matches!(&flurry.kind, SpellKind::TriggeredAbility {source, source_card, ..} if *source == Id(1) && source_card == CUTTER)
            );
            trace["flurry"] = response_point(&s);
            s.act(Action::Pass);
            if destroy {
                let abrade = |mode| Action::CastMode {
                    spell: Id(8),
                    mode,
                    target: Target::Object(Id(1)),
                    payment: FREE,
                };
                s.reject(
                    other,
                    Action::PayWithManaAbilities {
                        action: Box::new(
                            abrade(0).with_mana_allocation([0, 0, 0, 2, 0, 0]).unwrap(),
                        ),
                        abilities: [6, 7]
                            .map(|id| ManaUse {
                                source: Id(id),
                                mana: Mana::Red,
                            })
                            .into(),
                    },
                );
                s.fund(abrade(1), &[(6, Mana::Red), (7, Mana::Red)]);
                trace["mode"] = json!(["Two", 1]);
            } else {
                let daze = |land, target| Action::CastAlternative {
                    spell: Id(7),
                    target: Target::Object(target),
                    alternative: AlternativePayment::ReturnLand { land },
                };
                s.reject(other, daze(Id(6), flurry.object));
                s.act(daze(Id(6), bolt.object));
                let hand = s.game.observe(other).state.own_hand;
                assert_eq!(hand.len(), 1);
                assert_eq!(hand[0].card, "Island");
                assert_ne!(hand[0].id, Id(6));
                assert!(s.view().state.own_hand.is_empty());
            }
            trace["response"] = response_point(&s);
            s.pair();
            if destroy {
                assert_ne!(s.public(CUTTER, Zone::Graveyard).id, Id(1));
            } else {
                let Some(ResolutionPrompt::PayMana {
                    actor,
                    target,
                    cost,
                    mana_sources,
                    ..
                }) = s.game.resolution_prompt(caster).unwrap()
                else {
                    panic!("expected Daze tax")
                };
                assert_eq!((actor, target, cost.generic), (caster, bolt.object, 1));
                assert!(mana_sources.is_empty());
                s.reject(
                    caster,
                    Action::Resolve {
                        choice: ResolutionChoice::PayMana {
                            payment: Some(FREE),
                        },
                    },
                );
                s.resolve(ResolutionChoice::PayMana { payment: None });
                trace["tax"] = json!(["One", cost.generic, false]);
            }
            trace["response_resolved"] = response_point(&s);
            assert_eq!(s.view().stack.last().unwrap(), &flurry);
            s.pair();
            if destroy {
                assert!(s.game.resolution_prompt(caster).unwrap().is_none());
                assert_eq!(s.public(MONK, Zone::Battlefield).attached_to, None);
                s.pair();
            } else {
                let token = s.attach_prompt(Id(1), true);
                assert_eq!(s.public(CUTTER, Zone::Battlefield).attached_to, Some(token));
                trace["attach"] = json!(["One", CUTTER, MONK, true]);
            }
            trace["finished"] = response_point(&s);
            assert_eq!(
                trace,
                serde_json::from_str::<Value>(expected).unwrap(),
                "{name}"
            );
            s.verify();
        }
    }
}

const STACK_IMPRINT: &str = "Threadglass Echo";
const CARD_IMPRINT: &str = "Threadglass Recall";
const CHANNELER: &str = "Dragon's Rage Channeler";

fn order_cast_triggers(s: &mut Script<'_>, sources: &[Id]) {
    let prompt = s.game.trigger_prompt(s.caster).unwrap().unwrap();
    assert!(s.game.trigger_prompt(s.caster.opponent()).is_err());
    assert_eq!(prompt.abilities.len(), sources.len());
    let abilities: Vec<_> = sources
        .iter()
        .map(|id| {
            prompt.abilities.iter().find(|ability|
            matches!(ability.kind, SpellKind::TriggeredAbility { source, .. } if source == *id)
        ).unwrap().object
        })
        .collect();
    s.reject(
        s.caster,
        Action::OrderTriggers {
            abilities: vec![abilities[0]; abilities.len()],
        },
    );
    s.act(Action::OrderTriggers { abilities });
}

fn surveil_keep(s: &mut Script<'_>) {
    s.pair();
    let Some(ResolutionPrompt::Surveil { actor, cards, .. }) =
        s.game.resolution_prompt(s.caster).unwrap()
    else {
        panic!("expected Channeler surveil")
    };
    assert_eq!(actor, s.caster);
    assert_eq!(cards.len(), 1);
    assert!(s.game.resolution_prompt(actor.opponent()).is_err());
    s.resolve(ResolutionChoice::Surveil {
        graveyard: vec![],
        top: vec![cards[0].id],
    });
}

#[test]
fn stack_copy_and_cast_card_copy_have_distinct_flurry_and_prowess_boundaries() {
    use Player::{One as A, Two as B};
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, effect) in [
        (
            STACK_IMPRINT,
            Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: false,
            },
        ),
        (
            CARD_IMPRINT,
            Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect,
            },
        );
    }
    for caster in PLAYERS {
        for cast_copy in [false, true] {
            let name = if cast_copy {
                "cast-card-copy"
            } else {
                "stack-copy"
            };
            let mut s = Script::new(
                &defs,
                name,
                caster,
                scenario(vec![
                    object(CUTTER, A, Zone::Battlefield),
                    object(MONK, A, Zone::Battlefield),
                    object(CHANNELER, A, Zone::Battlefield),
                    object("Mountain", A, Zone::Battlefield),
                    object(
                        BOLT,
                        A,
                        if cast_copy {
                            Zone::Graveyard
                        } else {
                            Zone::Hand
                        },
                    ),
                    object(
                        if cast_copy {
                            CARD_IMPRINT
                        } else {
                            STACK_IMPRINT
                        },
                        A,
                        Zone::Hand,
                    ),
                    object("Ponder", A, Zone::Library),
                    object("Island", B, Zone::Library),
                ]),
            );
            let opponent = caster.opponent();
            let template = if cast_copy {
                Id(5)
            } else {
                s.fund(cast(5, Target::Player(opponent)), &[(4, Mana::Red)]);
                order_cast_triggers(&mut s, &[Id(2), Id(3)]);
                surveil_keep(&mut s);
                s.pair();
                s.monk(Id(2), 2, false);
                s.view().stack[0].object
            };
            s.act(cast(6, Target::Object(template)));
            let token = if cast_copy {
                order_cast_triggers(&mut s, &[Id(2), Id(3)]);
                surveil_keep(&mut s);
                s.pair();
                assert_eq!(s.counts(), [1, 0]);
                s.pair();
                let Some(ResolutionPrompt::CastCardCopy(prompt)) =
                    s.game.resolution_prompt(caster).unwrap()
                else {
                    panic!("expected card-copy cast offer")
                };
                assert_eq!((prompt.actor, prompt.original), (caster, template));
                assert!(prompt.without_mana_cost);
                assert!(s.game.resolution_prompt(opponent).is_err());
                let choose = |id| Action::Resolve {
                    choice: ResolutionChoice::CastCardCopy {
                        cast: Some(Box::new(Action::Cast {
                            spell: id,
                            target: Target::Player(opponent),
                            payment: FREE,
                        })),
                    },
                };
                s.reject(caster, choose(template));
                s.act(choose(prompt.copy));
                order_cast_triggers(&mut s, &[Id(2), Id(3), Id(1)]);
                s.pair();
                s.attach_prompt(Id(1), false)
            } else {
                order_cast_triggers(&mut s, &[Id(2), Id(3), Id(1)]);
                s.pair();
                s.attach_prompt(Id(1), false)
            };
            assert_ne!(token, Id(2));
            assert_eq!(s.counts(), [2, 0]);
            s.monk(token, 1, false);
            surveil_keep(&mut s);
            s.pair();
            s.monk(Id(2), 3, false);
            s.monk(token, 1, false);
            if !cast_copy {
                let original = s.view().stack[0].clone();
                s.pair();
                let [bottom, copy]: [Spell; 2] = s.view().stack.try_into().unwrap();
                assert_eq!(bottom, original);
                assert_ne!(copy.object, bottom.object);
            }
            let copied_spell = s.view().stack.last().unwrap().object;
            let copy = s
                .view()
                .state
                .public_objects
                .into_iter()
                .find(|object| object.id == copied_spell)
                .unwrap();
            assert_eq!((copy.spell_copy, copy.card_copy), (!cast_copy, cast_copy));
            assert_ne!(copy.id, template);
            assert_eq!(s.counts(), [2, 0]);
            s.pair();
            if !cast_copy {
                s.pair();
            }
            assert!(s.view().stack.is_empty());
            assert!(
                !s.view()
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.spell_copy || o.card_copy)
            );
            assert_eq!(
                s.view().state.life[opponent.index()],
                if cast_copy { 17 } else { 14 }
            );
            assert_eq!(s.counts(), [2, 0]);
            s.monk(Id(2), 3, false);
            s.monk(token, 1, false);
            assert_eq!(
                s.view()
                    .creatures
                    .iter()
                    .filter(|c| s.view().characteristics[&c.object]
                        .subtypes
                        .contains("Monk"))
                    .count(),
                2
            );

            // Continue on the normal phase/turn decisions through cleanup.
            for _ in 0..48 {
                if s.view().turn.as_ref().unwrap().number == 2 {
                    break;
                }
                let actor = s.game.decision_actor().unwrap();
                let action = match s.game.turn_prompt(actor).unwrap() {
                    Some(TurnPrompt::Attackers(_)) => {
                        Action::DeclareAttackers { attackers: vec![] }
                    }
                    Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
                    None => Action::Pass,
                    other => panic!("unexpected turn prompt {other:?}"),
                };
                s.act(action);
            }
            assert_eq!(s.view().turn.unwrap().number, 2);
            assert_eq!(s.counts(), [0, 0]);
            s.monk(Id(2), 1, false);
            s.monk(token, 1, false);
            s.verify();
        }
    }
}

const PROTECT: &str = "Threadglass Ward";
const SHELTERED: &str = "Threadglass Sentinel";
const SHROUDED: &str = "Threadglass Recluse";

fn artifact_protection() -> TargetingRestriction {
    TargetingRestriction::ProtectionFromCardTypes([CardType::Artifact].into())
}

#[test]
fn staged_equip_rechecks_protection_and_source_or_target_departure() {
    use Player::{One as A, Two as B};
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, restriction) in [
        (SHELTERED, artifact_protection()),
        (SHROUDED, TargetingRestriction::Shroud),
    ] {
        defs.insert(name.into(), defs["Grizzly Bears"].clone());
        defs.set_targeting_restrictions(name, vec![restriction])
            .unwrap();
    }
    defs.insert(
        PROTECT.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                restriction: artifact_protection(),
                player: false,
                permanents: true,
            }],
        },
    );
    for caster in PLAYERS {
        for (name, answer) in [
            ("equip-protected-before-resolution", PROTECT),
            ("equip-detach-protected", PROTECT),
            ("equip-target-departs", BOLT),
            ("equip-source-departs", "Abrade"),
        ] {
            let mut s = Script::new(
                &defs,
                name,
                caster,
                scenario(vec![
                    object(CUTTER, A, Zone::Hand),
                    object("Mountain", A, Zone::Battlefield),
                    object("Island", A, Zone::Battlefield),
                    object("Mountain", A, Zone::Battlefield),
                    object("Island", A, Zone::Battlefield),
                    object("Mishra's Bauble", A, Zone::Hand),
                    object(SHELTERED, A, Zone::Battlefield),
                    object(SHROUDED, A, Zone::Battlefield),
                    object("Grizzly Bears", B, Zone::Battlefield),
                    object("Mountain", B, Zone::Battlefield),
                    object("Mountain", B, Zone::Battlefield),
                    object(answer, if answer == PROTECT { A } else { B }, Zone::Hand),
                ]),
            );
            let other = caster.opponent();
            let play = |id| Action::CastSpell {
                spell: Id(id),
                payment: FREE,
            };
            s.fund(play(1), &[(2, Mana::Red), (3, Mana::Blue)]);
            let spell = s.view().stack[0].object;
            s.pair();
            let cutter = s.public(CUTTER, Zone::Battlefield).id;
            assert_ne!(cutter, spell);
            assert_ne!(cutter, Id(1));
            s.act(play(6));
            s.pair();
            let monk = s.attach_prompt(cutter, false);
            s.pair();
            s.monk(monk, 1, false);
            let prompt = s
                .game
                .equip_prompt_for_payment(caster, cutter, true)
                .unwrap();
            let cost = ManaCost {
                required: [0, 0, 0, 1, 0, 0],
                generic: 1,
                ..Default::default()
            };
            assert_eq!(
                (prompt.actor, prompt.source, prompt.cost, prompt.available),
                (caster, cutter, cost.clone(), FREE)
            );
            assert_eq!(prompt.targets, [monk]);
            let equip = |target, payment| Action::Equip {
                source: cutter,
                target,
                payment,
            };
            let abilities = vec![
                ManaUse {
                    source: Id(4),
                    mana: Mana::Red,
                },
                ManaUse {
                    source: Id(5),
                    mana: Mana::Blue,
                },
            ];
            let staged = |target, payment, abilities| Action::PayWithManaAbilities {
                action: Box::new(equip(target, payment)),
                abilities,
            };
            s.reject(caster, equip(monk, FREE));
            for illegal in [Id(7), Id(8), Id(9), cutter] {
                s.reject(caster, staged(illegal, MIXED, abilities.clone()));
            }
            s.reject(caster, staged(monk, MIXED, vec![abilities[0]; 2]));
            s.reject(caster, staged(monk, FREE, abilities.clone()));
            let preview = s
                .game
                .mana_payment_prompt(caster, &equip(monk, FREE), &abilities)
                .unwrap();
            assert_eq!((preview.available, preview.cost), (MIXED, cost));
            s.fund(equip(monk, FREE), &[(4, Mana::Red), (5, Mana::Blue)]);
            assert_eq!(s.counts(), [2, 0]);
            assert_eq!(s.view().mana, [[0; 6]; 2]);
            assert!(
                s.view()
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| [Id(4), Id(5)].contains(&o.id))
                    .all(|o| o.tapped)
            );
            s.monk(monk, 1, false);
            assert!(
                s.game
                    .equip_prompt_for_payment(caster, cutter, true)
                    .is_err()
            );

            let already_attached = name == "equip-detach-protected";
            if already_attached {
                s.pair();
                s.monk(monk, 2, true);
                assert_eq!(s.public(CUTTER, Zone::Battlefield).attached_to, Some(monk));
            }
            assert!(
                s.game
                    .equip_prompt_for_payment(other, cutter, true)
                    .is_err()
            );
            if answer != PROTECT {
                s.act(Action::Pass);
            }
            match answer {
                PROTECT => s.act(play(12)),
                BOLT => s.fund(cast(12, Target::Object(monk)), &[(10, Mana::Red)]),
                _ => s.fund(
                    Action::CastMode {
                        spell: Id(12),
                        mode: 1,
                        target: Target::Object(cutter),
                        payment: FREE,
                    },
                    &[(10, Mana::Red), (11, Mana::Red)],
                ),
            }
            s.pair();
            if answer == PROTECT {
                s.monk(monk, if already_attached { 3 } else { 2 }, already_attached);
                s.pair();
            }
            if !already_attached {
                s.pair();
            }
            assert!(s.view().stack.is_empty());
            assert_eq!(s.counts(), if answer == PROTECT { [3, 0] } else { [2, 1] });
            if answer == BOLT {
                for actor in PLAYERS {
                    let view = s.game.observe(actor);
                    assert!(
                        !view
                            .state
                            .public_objects
                            .iter()
                            .any(|o| o.id == monk || o.token)
                    );
                    assert!(!view.characteristics.contains_key(&monk));
                }
                s.reject(caster, equip(monk, FREE));
            } else {
                s.monk(monk, if answer == PROTECT { 2 } else { 1 }, false);
            }
            if answer == "Abrade" {
                assert_ne!(s.public(CUTTER, Zone::Graveyard).id, cutter);
            } else {
                assert_eq!(s.public(CUTTER, Zone::Battlefield).attached_to, None);
                assert!(
                    s.game
                        .equip_prompt_for_payment(caster, cutter, true)
                        .unwrap()
                        .targets
                        .is_empty()
                );
            }
            s.verify();
        }
    }
}

#[test]
fn gilded_drake_changes_the_monks_prowess_controller_until_bounce() {
    use Player::{One as A, Two as B};
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in PLAYERS {
        let mut s = Script::new(
            &defs,
            "monk-exchange-bounce",
            caster,
            scenario(vec![
                object(CUTTER, A, Zone::Battlefield),
                object("Mountain", A, Zone::Battlefield),
                object("Mountain", A, Zone::Battlefield),
                object("Mountain", A, Zone::Battlefield),
                object(BOLT, A, Zone::Hand),
                object(BOLT, A, Zone::Hand),
                object(BOLT, A, Zone::Hand),
                object("Gilded Drake", B, Zone::Hand),
                object(BOLT, B, Zone::Hand),
                object("Boomerang Basics", B, Zone::Hand),
                object("Island", B, Zone::Battlefield),
                object("Island", B, Zone::Battlefield),
                object("Mountain", B, Zone::Battlefield),
                object("Island", B, Zone::Library),
                object("Ponder", B, Zone::Library),
            ]),
        );
        let other = caster.opponent();
        s.fund(cast(5, Target::Player(other)), &[(2, Mana::Red)]);
        s.pair();
        s.fund(cast(6, Target::Player(other)), &[(3, Mana::Red)]);
        s.pair();
        let monk = s.attach_prompt(Id(1), true);
        s.pair();
        s.monk(monk, 2, true);
        let turn = |s: &Script<'_>| s.view().turn.unwrap();
        for _ in 0..48 {
            if turn(&s).number == 2 && turn(&s).step == Step::PrecombatMain {
                break;
            }
            let actor = s.game.decision_actor().unwrap();
            let action = match s.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers { attackers: vec![] },
                Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
                None => Action::Pass,
                other => panic!("unexpected turn prompt {other:?}"),
            };
            s.act(action);
        }
        assert_eq!(
            (turn(&s).number, turn(&s).step, turn(&s).active),
            (2, Step::PrecombatMain, other)
        );
        // Play the drawn Island to pay for Boomerang later.
        let land = s
            .game
            .observe(other)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Island")
            .unwrap()
            .id;
        s.act(Action::PlayLand { land });
        let played_land = s
            .game
            .observe(other)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Island" && ![Id(11), Id(12)].contains(&o.id))
            .unwrap()
            .id;

        s.fund(
            Action::CastCreature {
                spell: Id(8),
                payment: FREE,
            },
            &[(11, Mana::Blue), (12, Mana::Blue)],
        );
        s.pair();
        let choice = s.game.trigger_target_prompt(other).unwrap().unwrap();
        assert_eq!(choice.targets, [Target::Object(monk)]);
        s.act(Action::ChooseTriggerTarget {
            ability: choice.ability.object,
            target: Some(Target::Object(monk)),
        });
        s.pair();
        let exchanged = s.public(MONK, Zone::Battlefield);
        assert_eq!(
            (exchanged.id, exchanged.owner, exchanged.controller),
            (monk, caster, other)
        );
        assert_eq!(
            s.public("Gilded Drake", Zone::Battlefield).controller,
            caster
        );
        assert_eq!(s.public(CUTTER, Zone::Battlefield).attached_to, Some(monk));
        assert!(s.game.equip_prompt_for_payment(other, Id(1), true).is_err());

        s.fund(cast(9, Target::Player(caster)), &[(13, Mana::Red)]);
        let stack = s.view().stack;
        assert_eq!(stack.len(), 2);
        assert!(
            matches!(stack[1].kind, SpellKind::TriggeredAbility {source, ..} if source == monk)
        );
        assert_eq!(stack[1].controller, other);
        s.act(Action::Pass);
        s.fund(cast(7, Target::Player(other)), &[(4, Mana::Red)]);
        assert_eq!(s.view().stack.len(), 3);
        s.pair();
        assert_eq!(s.view().characteristics[&monk].stats, Some((2, 2)));
        s.pair();
        assert_eq!(s.view().characteristics[&monk].stats, Some((3, 3)));
        s.pair();
        assert_eq!(s.counts(), [1, 2]);

        s.fund(
            cast(10, Target::Object(monk)),
            &[(played_land.0, Mana::Blue)],
        );
        assert_eq!(s.view().stack.last().unwrap().controller, other);
        s.pair();
        assert_eq!(s.view().characteristics[&monk].stats, Some((4, 4)));
        s.pair();
        assert!(s.view().stack.is_empty());
        assert_eq!(s.public(CUTTER, Zone::Battlefield).attached_to, None);
        for actor in PLAYERS {
            let view = s.game.observe(actor);
            assert!(
                !view
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.token || o.id == monk)
            );
            assert!(!view.state.own_hand.iter().any(|o| o.token));
        }
        assert_eq!(s.game.observe(other).state.own_hand[0].card, "Ponder");
        assert_eq!(s.counts(), [1, 3]);
        s.verify();
    }
}
