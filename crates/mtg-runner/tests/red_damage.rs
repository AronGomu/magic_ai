//! CARD17/CARD30 project-original differential scripts with staged ordinary actions.
use mtg_core::{CounterKind, ObjectId as Id, Player, PublicObject, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};

const BOLT: &str = "Lightning Bolt";
const HEAT: &str = "Unholy Heat";
const BAUBLE: &str = "Mishra's Bauble";
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];

#[derive(Deserialize)]
struct Fixture {
    id: String,
    spell: String,
    target: String,
    response: String,
    setup: Setup,
}

fn fixtures() -> Vec<Fixture> {
    serde_json::from_str(include_str!(
        "../../../fixtures/card17-card30/resolution.json"
    ))
    .unwrap()
}

fn cost(mana: Mana) -> ManaCost {
    let mut cost = ManaCost::default();
    cost.required[mana.index()] = 1;
    cost
}

fn definitions(response: &str) -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Reuse M03A's bounded walker/Siege definitions. Only the fixture's
    // target/loyalty/defense behavior applies, with no loyalty activation.
    let domains: Definitions = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/domains-definitions.json"
    ))
    .unwrap();
    for name in ["Jace Beleren", "Invasion of Belenon", "Belenon War Anthem"] {
        defs.insert(name.into(), domains[name].clone());
    }

    for (name, mut cost, stats, keywords) in [
        (
            "Ambush Viper",
            cost(Mana::Green),
            (2, 1),
            vec![Keyword::Flash, Keyword::Deathtouch],
        ),
        ("Elite Vanguard", cost(Mana::White), (2, 1), vec![]),
        (
            "Silver Knight",
            cost(Mana::White),
            (2, 2),
            vec![Keyword::FirstStrike],
        ),
    ] {
        match name {
            "Ambush Viper" => cost.generic = 1,
            "Silver Knight" => cost.required[Mana::White.index()] = 2,
            _ => (),
        }
        defs.insert(
            name.into(),
            Definition::Creature {
                cost,
                stats: Stats::Fixed {
                    power: stats.0,
                    toughness: stats.1,
                },
                keywords: keywords.into_iter().collect(),
                additional_types: Default::default(),
                abilities: Default::default(),
            },
        );
    }
    defs.set_targeting_restrictions(
        "Silver Knight",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Red].into(),
        )],
    )
    .unwrap();
    for (name, mana, effect) in [
        (
            "Unsummon",
            Mana::Blue,
            Effect::ReturnNonlandPermanentAndDrawIfControlled,
        ),
        (
            "Mending Hands",
            Mana::White,
            Effect::ReplaceDamageUntilEndOfTurn {
                kind: DamageReplacementKind::Shield {
                    remaining: 4,
                    from_colors: None,
                },
            },
        ),
        (
            "Giant Growth",
            Mana::Green,
            Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![layers::Change::ModifyStats(3, 3)],
                duration: continuous::Duration::UntilCleanup,
            },
        ),
    ] {
        // The Unsummon fixture always targets the opposing creature, so
        // the shared bounce primitive does not draw a card.
        defs.insert(
            name.into(),
            Definition::Instant {
                cost: cost(mana),
                effect,
            },
        );
    }
    let color = if response == "protect-blue" {
        Color::Blue
    } else {
        Color::Red
    };
    // The defender’s relevant permanents are white creatures. The
    // bounded grant is also attached to defender lands, which are never targets.
    defs.insert(
        "Brave the Elements".into(),
        Definition::Spell {
            timing: SpellTiming::Instant,
            cost: cost(Mana::White),
            instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                restriction: TargetingRestriction::ProtectionFromColors([color].into()),
                player: false,
                permanents: true,
            }],
        },
    );
    defs
}

struct Script<'a> {
    game: Game<'a>,
    caster: Player,
    target: Target,
    target_name: &'a str,
    decisions: Vec<Decision>,
    points: Vec<Value>,
}

impl Script<'_> {
    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap_or_else(|error| {
            panic!("{actor:?} {action:?}: {error}");
        });
        self.decisions.push(Decision { actor, action });
        let point = self.point();
        if self.points.last() != Some(&point) {
            self.points.push(point);
        }
    }

    fn resolve_top(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn find(&self, player: Player, name: &str, zone: Zone) -> Id {
        let view = self.game.observe(player);
        view.state
            .public_objects
            .iter()
            .chain(&view.state.own_hand)
            .find(|o| o.owner == player && o.zone == zone && o.card == name)
            .unwrap_or_else(|| panic!("missing {name} in {zone:?}"))
            .id
    }

    fn funded(&mut self, action: Action, sources: &[(Id, Mana)]) {
        let actor = self.game.decision_actor().unwrap();
        let abilities: Vec<_> = sources
            .iter()
            .map(|&(source, mana)| ManaUse { source, mana })
            .collect();
        let before = self.game.snapshot().clone();
        let draft = self
            .game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        assert_eq!(draft.actor, actor);
        assert_eq!(self.game.snapshot(), &before);
        self.act(Action::PayWithManaAbilities {
            action: Box::new(action),
            abilities,
        });
    }

    fn point(&self) -> Value {
        let other = self.caster.opponent();
        let view = self.game.observe(self.caster);
        let opponent = self.game.observe(other);
        assert_eq!(view.state.public_objects, opponent.state.public_objects);
        assert_eq!(view.stack, opponent.stack);
        let public = &view.state.public_objects;
        let graves = [self.caster, other].map(|seat| {
            let mut names: Vec<_> = public
                .iter()
                .filter(|o| o.zone == Zone::Graveyard && o.owner == seat)
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        });
        let mut point = json!({
            "life": [view.state.life[self.caster.index()], view.state.life[other.index()]],
            "stack_size": view.stack.len(),
            "red_paid": public.iter().any(|o| o.id == Id(1) && o.tapped),
            "graveyards": graves,
        });
        if let Target::Object(original) = self.target {
            let obj = public
                .iter()
                .chain(&opponent.state.own_hand)
                .find(|o| {
                    o.card == self.target_name
                        && o.owner == other
                        && matches!(
                            o.zone,
                            Zone::Battlefield | Zone::Hand | Zone::Stack | Zone::Graveyard
                        )
                })
                .or_else(|| {
                    public
                        .iter()
                        .find(|o| o.card == self.target_name && o.owner == self.caster)
                })
                .unwrap();
            point["target_zone"] = json!(format!("{:?}", obj.zone).to_lowercase());
            if obj.zone == Zone::Battlefield {
                let creature = view.creatures.iter().find(|c| c.object == obj.id);
                point["original_object"] = json!(original == obj.id);
                point["damage"] = json!(creature.map_or(0, |c| c.damage));
                point["toughness"] = json!(creature.map_or(0, |c| c.toughness));
                for (name, counter) in [
                    ("loyalty", CounterKind::Loyalty),
                    ("defense", CounterKind::Defense),
                ] {
                    point[name] = json!(obj.counters.get(&counter).copied().unwrap_or(0));
                }
            }
        }
        point
    }
}

fn label(target: Target, caster: Player, public: &[PublicObject]) -> String {
    match target {
        Target::Player(seat) if seat == caster => "Player:One".into(),
        Target::Player(_) => "Player:Two".into(),
        Target::Object(id) => public.iter().find(|o| o.id == id).unwrap().card.clone(),
    }
}

fn reject(game: &mut Game<'_>, actor: Player, action: &Action) {
    let before = game.snapshot().clone();
    let tape = game.recorded_random_outcomes().to_vec();
    assert!(game.act(actor, action).is_err(), "{action:?}");
    assert_eq!(game.snapshot(), &before);
    assert_eq!(game.recorded_random_outcomes(), tape);
}

fn run(fixture: &Fixture, caster: Player, rejected_inputs: bool) -> (Value, Vec<u8>) {
    let defs = definitions(&fixture.response);
    let mut setup = fixture.setup.clone();
    let other = caster.opponent();
    if caster != setup.active {
        setup.active = caster;
        for object in &mut setup.objects {
            object.owner = object.owner.opponent();
        }
    }
    let game = Game::with_turns(&defs, &setup).unwrap();
    let initial = game.observe(caster);
    let target = if fixture.target == "Player:Two" {
        Target::Player(other)
    } else {
        Target::Object(
            initial
                .state
                .public_objects
                .iter()
                .find(|o| o.card == fixture.target)
                .unwrap()
                .id,
        )
    };
    let mut script = Script {
        game,
        caster,
        target,
        target_name: &fixture.target,
        decisions: vec![],
        points: vec![],
    };
    script.points.push(script.point());
    let announce = |target, payment| Action::Cast {
        spell: Id(2),
        target,
        payment,
    };
    let prompt = script
        .game
        .cast_prompt_for_payment(caster, Id(2), true)
        .unwrap();
    assert_eq!(prompt.cost.required, RED);
    assert!(!prompt.mana_payable);
    assert_eq!(prompt.available, [0; 6]);
    assert!(
        script
            .game
            .cast_prompt_for_payment(other, Id(2), true)
            .is_err()
    );
    let mut candidates: Vec<_> = prompt
        .targets
        .iter()
        .map(|&t| label(t, caster, &initial.state.public_objects))
        .collect();
    candidates.sort_unstable();
    let mut expected = vec!["Jace Beleren", fixture.setup.objects[2].card.as_str()];
    if fixture.spell == BOLT {
        expected.extend(["Invasion of Belenon", "Player:One", "Player:Two"]);
    } else {
        assert_eq!(fixture.spell, HEAT);
    }
    expected.sort_unstable();
    assert_eq!(candidates, expected, "{}", fixture.id);

    let red = ManaUse {
        source: Id(1),
        mana: Mana::Red,
    };
    let staged = |target, payment, abilities| Action::PayWithManaAbilities {
        action: Box::new(announce(target, payment)),
        abilities,
    };
    if rejected_inputs {
        for illegal in [
            Target::Object(Id(1)),
            Target::Object(Id(6)),
            Target::Object(Id(7)),
            Target::Object(Id(u64::MAX)),
        ] {
            assert!(
                script
                    .game
                    .mana_payment_prompt(caster, &announce(illegal, RED), &[red])
                    .is_err()
            );
            reject(&mut script.game, caster, &staged(illegal, RED, vec![red]));
        }
        if fixture.spell == HEAT {
            for illegal in [
                Target::Player(caster),
                Target::Player(other),
                Target::Object(Id(5)),
            ] {
                reject(&mut script.game, caster, &staged(illegal, RED, vec![red]));
            }
        }
        reject(&mut script.game, caster, &staged(target, [0; 6], vec![red]));
        reject(
            &mut script.game,
            caster,
            &staged(target, RED, vec![red, red]),
        );
        reject(&mut script.game, other, &staged(target, RED, vec![red]));
    }
    let mut pooled = Game::with_turns(&defs, &setup).unwrap();
    pooled
        .act(
            caster,
            &Action::TapLand {
                source: red.source,
                mana: red.mana,
            },
        )
        .unwrap();
    assert_eq!(
        pooled.cast_prompt(caster, Id(2)).unwrap().targets,
        prompt.targets
    );
    pooled.act(caster, &announce(target, RED)).unwrap();
    script.funded(announce(target, RED), &[(red.source, red.mana)]);
    assert_eq!(script.game.observe(caster), pooled.observe(caster));
    assert_eq!(script.game.observe(other), pooled.observe(other));
    assert!(matches!(
        script.game.observe(caster).stack[0].kind,
        SpellKind::Targeted {target: announced, ..} if announced == target
    ));

    match fixture.response.as_str() {
        "none" => (),
        "bauble" => {
            let source = script.find(caster, BAUBLE, Zone::Battlefield);
            script.act(Action::ActivateArtifact {
                source,
                target: other,
            });
            assert_ne!(script.find(caster, BAUBLE, Zone::Graveyard), source);
            script.resolve_top();
            let Some(ResolutionPrompt::LookAtLibrary { cards, .. }) =
                script.game.resolution_prompt(caster).unwrap()
            else {
                panic!("Bauble look")
            };
            assert_eq!(cards[0].card, "Island");
            assert!(script.game.resolution_prompt(other).is_err());
            script.act(Action::Resolve {
                choice: ResolutionChoice::AcknowledgeLook,
            });
        }
        response => {
            let responder = match response {
                "bounce" | "reenter" => caster,
                _ => {
                    script.act(Action::Pass);
                    other
                }
            };
            let (land, mana, name) = match response {
                "bounce" | "reenter" => ("Island", Mana::Blue, "Unsummon"),
                "protect-red" | "protect-blue" => ("Plains", Mana::White, "Brave the Elements"),
                "shield" => ("Plains", Mana::White, "Mending Hands"),
                "growth" => ("Forest", Mana::Green, "Giant Growth"),
                "extraction" => ("Swamp", Mana::Black, "Surgical Extraction"),
                unexpected => panic!("unexpected response {unexpected}"),
            };
            let spell = script.find(responder, name, Zone::Hand);
            let payment = cost(mana).required;
            let action = match response {
                "protect-red" | "protect-blue" => Action::CastSpell { spell, payment },
                "extraction" => Action::CastPaid {
                    spell,
                    target: Target::Object(script.find(caster, BAUBLE, Zone::Graveyard)),
                    payment: CastPayment::Phyrexian {
                        life_symbols: [0; 5],
                        payment,
                    },
                },
                _ => Action::Cast {
                    spell,
                    target,
                    payment,
                },
            };
            script.funded(
                action,
                &[(script.find(responder, land, Zone::Battlefield), mana)],
            );
            script.resolve_top();
            if response == "extraction" {
                let bauble = script.find(caster, BAUBLE, Zone::Graveyard);
                script.act(Action::Resolve {
                    choice: ResolutionChoice::ExileNamed {
                        cards: vec![bauble],
                    },
                });
            }
            if response == "reenter" {
                let bounced = script.find(other, &fixture.target, Zone::Hand);
                assert_ne!(target, Target::Object(bounced));
                script.act(Action::Pass);
                let forests: Vec<_> = script
                    .game
                    .observe(other)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| {
                        o.owner == other && o.zone == Zone::Battlefield && o.card == "Forest"
                    })
                    .map(|o| (o.id, Mana::Green))
                    .collect();
                script.funded(
                    Action::CastCreature {
                        spell: bounced,
                        payment: [0, 0, 0, 0, 2, 0],
                    },
                    &forests,
                );
                script.resolve_top();
                let returned = script.find(other, &fixture.target, Zone::Battlefield);
                assert_ne!(returned, bounced);
                assert_ne!(Target::Object(returned), target);
            }
        }
    }
    script.resolve_top();
    assert!(script.game.observe(caster).stack.is_empty());
    assert!(script.game.recorded_random_outcomes().is_empty());
    assert_ne!(script.find(caster, &fixture.spell, Zone::Graveyard), Id(2));

    let trace = json!({"candidates": candidates, "checkpoints": script.points});
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("{} {caster:?}", fixture.id),
        source: Source {
            engine: "project".into(),
            revision: "Q02 CARD17/CARD30".into(),
            file: "fixtures/card17-card30/resolution.json".into(),
            method: fixture.id.clone(),
            license: "project".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        decisions: script.decisions,
        assertions: vec![Expected {
            checkpoint: 0,
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
    };
    let recording = rules::execute(&case, &defs).unwrap();
    let final_views = [Player::One, Player::Two].map(|seat| script.game.observe(seat));
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        final_views
    );
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
    (trace, bytes)
}

#[test]
fn staged_red_damage_matches_native_and_replays_both_seats() {
    let fixtures = fixtures();
    let native: Value = serde_json::from_str(include_str!(
        "../../../fixtures/card17-card30/xmage-traces.json"
    ))
    .unwrap();
    assert_eq!(native.as_object().unwrap().len(), fixtures.len());
    for fixture in fixtures {
        let (trace, replay) = run(&fixture, Player::One, true);
        assert_eq!(trace, native[&fixture.id], "XMage {}", fixture.id);
        assert_eq!(
            (trace.clone(), replay),
            run(&fixture, Player::One, false),
            "{}",
            fixture.id,
        );
        let (other, replay) = run(&fixture, Player::Two, true);
        assert_eq!(other, trace, "mirrored {}", fixture.id);
        assert_eq!(
            (other, replay),
            run(&fixture, Player::Two, false),
            "mirrored {}",
            fixture.id
        );
    }
}

#[test]
fn ordinary_bot_funds_a_legal_red_damage_announcement_without_hidden_inputs() {
    for spell in [BOLT, HEAT] {
        let defs = mtg_cards::turn_scenario_definitions();
        for caster in [Player::One, Player::Two] {
            let mut baseline = None;
            for hidden in ["Island", "Unholy Heat"] {
                let mut objects = vec![];
                for (card, owner, zone) in [
                    ("Mountain", caster, Zone::Battlefield),
                    (spell, caster, Zone::Hand),
                    ("Grizzly Bears", caster.opponent(), Zone::Battlefield),
                    (hidden, caster.opponent(), Zone::Hand),
                    (hidden, caster.opponent(), Zone::Library),
                ] {
                    objects.push(SetupObject {
                        card: card.into(),
                        owner,
                        zone,
                    });
                }
                let mut game = Game::with_turns(
                    &defs,
                    &Setup {
                        active: caster.opponent(),
                        life: [20, 3],
                        objects,
                    },
                )
                .unwrap();
                game.act(caster.opponent(), &Action::Pass).unwrap();
                let before = game.snapshot().clone();
                let mut budget = WorkBudget { remaining: 10000 };
                let choice = mtg_runner::choose_decision(
                    &game,
                    &mut GeneralistPolicy::new(&defs),
                    &mut budget,
                )
                .unwrap();
                assert_eq!(game.snapshot(), &before);
                let Action::PayWithManaAbilities { action, abilities } = &choice.action else {
                    panic!("{choice:?}")
                };
                assert_eq!(
                    abilities,
                    &[ManaUse {
                        source: Id(1),
                        mana: Mana::Red
                    }]
                );
                let Action::Cast {
                    spell: Id(2),
                    target,
                    payment: RED,
                } = *action.as_ref()
                else {
                    panic!("{choice:?}")
                };
                assert!(
                    game.cast_prompt_for_payment(caster, Id(2), true)
                        .unwrap()
                        .targets
                        .contains(&target)
                );
                if spell == HEAT {
                    assert_eq!(target, Target::Object(Id(3)));
                }
                let observed = (game.observe(caster), choice.clone(), budget.remaining);
                if let Some(expected) = &baseline {
                    assert_eq!(expected, &observed);
                } else {
                    baseline = Some(observed);
                }
                game.act(caster, &choice.action).unwrap();
            }
        }
    }

    // The ordinary cast menu can target a walker. The existing Generalist
    // reserves creature removal when the only opposing target is a walker.
    let defs = definitions("none");
    let setup = Setup {
        active: Player::One,
        life: [20; 2],
        objects: [
            ("Mountain", Player::One, Zone::Battlefield),
            (HEAT, Player::One, Zone::Hand),
            ("Jace Beleren", Player::Two, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    };
    let game = Game::with_turns(&defs, &setup).unwrap();
    assert_eq!(
        game.cast_prompt_for_payment(Player::One, Id(2), true)
            .unwrap()
            .targets,
        [Target::Object(Id(3))]
    );
    let choice = mtg_runner::choose_decision(
        &game,
        &mut GeneralistPolicy::new(&defs),
        &mut WorkBudget { remaining: 10000 },
    )
    .unwrap();
    assert_eq!(choice.action, Action::Pass);
}

#[test]
fn featured_session_preserves_human_targeting_and_funding_in_both_seats() {
    use mtg_runner::{
        matches::{self, Config, Event},
        session::{Control, Prompt, Query, Response, Session, Status},
    };

    let defs = mtg_cards::turn_scenario_definitions();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.setup.seed = 7;
    let reference = matches::play_development(config.clone(), &defs).unwrap();
    for human in [Player::One, Player::Two] {
        let mut controls = [Control::Bot; 2];
        controls[human.index()] = Control::Human;
        let mut session = Session::development(config.clone(), &defs, controls).unwrap();
        let mut covered = [0; 2];
        for event in &reference.events {
            match event {
                Event::Decision { actor, action } if *actor == human => {
                    let revision = session.observe(human).unwrap().revision;
                    session
                        .submit(revision, human, Response::Match(action.clone()))
                        .unwrap();
                }
                Event::Decision { .. } => {
                    session.advance().unwrap();
                }
                Event::Game(game) => {
                    session.advance().unwrap();
                    for (i, decision) in game.case.decisions.iter().enumerate() {
                        let frame = session.observe(decision.actor).unwrap();
                        let other = session.observe(decision.actor.opponent()).unwrap();
                        assert!(other.prompt.is_none());
                        assert_eq!(
                            frame.game.as_ref(),
                            Some(&game.checkpoints[i].observations[decision.actor.index()])
                        );
                        assert_eq!(
                            other.game.as_ref(),
                            Some(
                                &game.checkpoints[i].observations
                                    [decision.actor.opponent().index()]
                            )
                        );
                        if decision.actor != human {
                            session.advance().unwrap();
                            continue;
                        }
                        if let Action::PayWithManaAbilities { action, abilities } = &decision.action
                            && let Action::Cast { spell, target, .. } = **action
                        {
                            let hand = &frame.game.as_ref().unwrap().state.own_hand;
                            let name = hand
                                .iter()
                                .find(|card| card.id == spell)
                                .map(|card| card.card.as_str());
                            if matches!(name, Some(BOLT | HEAT)) {
                                covered[usize::from(name == Some(HEAT))] += 1;
                                let revision = frame.revision;
                                let before = session.inspect().unwrap();
                                let Prompt::TargetedCast(prompt) = session
                                    .query_for_payment(
                                        revision,
                                        human,
                                        Query::TargetedCast(spell),
                                        true,
                                    )
                                    .unwrap()
                                else {
                                    panic!("expected targeted cast menu")
                                };
                                assert!(prompt.targets.contains(&target));
                                let query = Query::ManaPayment {
                                    action: action.clone(),
                                    abilities: abilities.clone(),
                                };
                                let Prompt::ManaPayment(payment) =
                                    session.query(revision, human, query.clone()).unwrap()
                                else {
                                    panic!("expected payment menu")
                                };
                                assert_eq!(payment.cost.required, RED);
                                assert!(session.query(revision - 1, human, query.clone()).is_err());
                                assert!(session.query(revision, human.opponent(), query).is_err());
                                let illegal = Action::PayWithManaAbilities {
                                    action: Box::new(Action::Cast {
                                        spell,
                                        target: if name == Some(HEAT) {
                                            Target::Player(human.opponent())
                                        } else {
                                            Target::Object(Id(u64::MAX))
                                        },
                                        payment: RED,
                                    }),
                                    abilities: abilities.clone(),
                                };
                                assert!(
                                    session
                                        .submit(revision, human, Response::Game(illegal))
                                        .is_err()
                                );
                                assert_eq!(session.inspect().unwrap(), before);
                            }
                        }
                        session
                            .submit(
                                frame.revision,
                                human,
                                Response::Game(decision.action.clone()),
                            )
                            .unwrap();
                    }
                    session.advance().unwrap();
                }
            }
        }
        assert_eq!(
            session.advance().unwrap(),
            Status::Finished(reference.result.clone())
        );
        assert!(
            covered.into_iter().all(|count| count > 0),
            "{human:?} {covered:?}"
        );
        eprintln!(
            "featured human {human:?}: Bolt {}, Heat {}",
            covered[0], covered[1]
        );
        let actual = session.into_recording().unwrap();
        matches::verify(
            &serde_json::from_slice(&serde_json::to_vec(&actual).unwrap()).unwrap(),
            &defs,
        )
        .unwrap();
        assert_eq!(actual.events.len(), reference.events.len());
        for (actual, expected) in actual.events.iter().zip(&reference.events) {
            match (actual, expected) {
                (Event::Game(a), Event::Game(b)) => {
                    assert!(a.case.source.engine.contains("human/bot"));
                    let mut normalized = a.clone();
                    normalized.case.source = b.case.source.clone();
                    normalized.case.name = b.case.name.clone();
                    assert_eq!(&normalized, b);
                }
                _ => assert_eq!(actual, expected),
            }
        }
    }
}
