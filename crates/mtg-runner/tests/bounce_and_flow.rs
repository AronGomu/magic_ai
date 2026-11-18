//! Project-original intermediate comparisons using ordinary rules decisions.
use mtg_core::{ObjectId, Player, PublicObject, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture {
    id: String,
    setup: Setup,
    exchange: Option<String>,
    bounce: Option<String>,
    bounce_owner: Option<Player>,
    class_reentry: Option<String>,
    keep: Option<Vec<String>>,
    bottom: Option<Vec<String>>,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut domains: Definitions = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/domains-definitions.json"
    ))
    .unwrap();
    domains.retain(|name, _| {
        matches!(
            name.as_str(),
            "Jace Beleren" | "Invasion of Belenon" | "Belenon War Anthem"
        )
    });
    defs.extend_disjoint(&domains).unwrap();
    // The native Delver remains on its front face throughout this main phase.
    assert!(
        defs.insert(
            "Delver of Secrets".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1
                },
                keywords: Default::default(),
                abilities: CreatureAbilities::default(),
            },
        )
        .is_none()
    );
    // External companion only. These scenarios use its battlefield draw replacement.
    assert!(
        defs.insert(
            "Notion Thief".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic: 2,
                    required: [0, 1, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 1
                },
                keywords: [Keyword::Flash].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::ReplaceDraw {
                        player: DrawPlayer::Opponent,
                        replacement: DrawReplacement::DrawForController {
                            except_first_in_own_draw_step: true,
                        },
                    }]
                    .into(),
                    ..Default::default()
                },
            },
        )
        .is_none()
    );
    defs
}

struct Script<'a> {
    game: Game<'a>,
    decisions: Vec<Decision>,
    views: Vec<[View; 2]>,
    actor: Player,
}

impl Script<'_> {
    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
        self.views.push(self.views());
    }

    fn views(&self) -> [View; 2] {
        [Player::One, Player::Two].map(|seat| self.game.observe(seat))
    }

    fn pair(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn tap(&mut self, count: u16) {
        for _ in 0..count {
            let source = self
                .game
                .observe(self.actor)
                .state
                .public_objects
                .iter()
                .find(|o| {
                    o.card == "Island"
                        && o.controller == self.actor
                        && o.zone == Zone::Battlefield
                        && !o.tapped
                })
                .unwrap()
                .id;
            self.act(Action::TapForMana { source });
        }
    }

    fn hand(&self, name: &str) -> ObjectId {
        self.game
            .observe(self.actor)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == name)
            .unwrap()
            .id
    }

    fn reject(&mut self, actor: Player, action: &Action) {
        let before = self.game.snapshot().clone();
        let tape = self.game.recorded_random_outcomes().to_vec();
        let views = self.views();
        assert!(self.game.act(actor, action).is_err());
        assert_eq!(self.game.snapshot(), &before);
        assert_eq!(self.game.recorded_random_outcomes(), tape);
        assert_eq!(self.views(), views);
    }

    fn permanent(&self, name: &str) -> PublicObject {
        self.game
            .observe(self.actor)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == name && o.zone == Zone::Battlefield)
            .unwrap()
    }

    fn owned_permanent(&self, name: &str, owner: Player) -> PublicObject {
        self.game
            .observe(owner)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == name && o.zone == Zone::Battlefield && o.owner == owner)
            .unwrap()
    }

    fn seat(&self, player: Player) -> Player {
        // Canonicalize actors by role for comparisons to XMage, which starts at seat One.
        if player == self.actor {
            Player::One
        } else {
            Player::Two
        }
    }

    fn state(&self) -> Value {
        // Inspector-only projection. Policy and Session use their permitted views.
        let snapshot = serde_json::to_value(self.game.snapshot()).unwrap();
        let seats = [self.actor, self.actor.opponent()].map(|seat| {
            let view = self.game.observe(seat);
            let library: Vec<_> = snapshot["turn"]["libraries"][seat.index()]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| {
                    snapshot["state"]["objects"][id.to_string()]["card"]
                        .as_str()
                        .unwrap()
                })
                .collect();
            let mut hand: Vec<_> = view.state.own_hand.iter().map(|o| &o.card).collect();
            let mut battlefield: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.controller == seat && o.zone == Zone::Battlefield)
                .map(|o| format!("{}|{}", o.card, o.tapped))
                .collect();
            let mut graveyard: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == seat && o.zone == Zone::Graveyard)
                .map(|o| &o.card)
                .collect();
            hand.sort();
            graveyard.sort();
            battlefield.sort();
            json!({"life": view.state.life[seat.index()], "hand": hand,
                   "graveyard": graveyard, "library": library, "battlefield": battlefield})
        });
        json!({"seats": seats, "stack_size": self.game.observe(self.actor).stack.len()})
    }

    fn exchange(&mut self, target: &str) {
        let target = self.permanent(target);
        self.tap(2);
        self.act(Action::CastCreature {
            spell: self.hand("Gilded Drake"),
            payment: [0, 2, 0, 0, 0, 0],
        });
        self.pair();
        let prompt = self
            .game
            .trigger_target_prompt(self.actor)
            .unwrap()
            .unwrap();
        assert_eq!(prompt.targets, [Target::Object(target.id)]);
        self.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(target.id)),
        });
        self.pair();
        let exchanged = self.owned_permanent(&target.card, self.actor.opponent());
        assert_eq!(exchanged.id, target.id);
        assert_eq!(
            (exchanged.owner, exchanged.controller),
            (self.actor.opponent(), self.actor)
        );
        let drake = self.owned_permanent("Gilded Drake", self.actor);
        assert_eq!(
            (drake.owner, drake.controller),
            (self.actor, self.actor.opponent())
        );
    }

    fn bounce(&mut self, name: &str, owner: Option<Player>, trace: &mut Value) {
        let target = owner.map_or_else(
            || self.permanent(name),
            |owner| {
                self.owned_permanent(
                    name,
                    if owner == Player::One {
                        self.actor
                    } else {
                        self.actor.opponent()
                    },
                )
            },
        );
        let spell = self.hand("Boomerang Basics");
        let act = |target| Action::Cast {
            spell,
            target,
            payment: [0, 1, 0, 0, 0, 0],
        };
        self.reject(self.actor, &act(Target::Object(target.id)));
        self.tap(1);
        let legal = self.game.cast_prompt(self.actor, spell).unwrap().targets;
        let view = self.game.observe(self.actor);
        let mut candidates: Vec<_> = legal
            .iter()
            .map(|target| {
                let Target::Object(id) = target else {
                    panic!("nonland permanent required")
                };
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == *id)
                    .unwrap()
                    .card
                    .clone()
            })
            .collect();
        candidates.sort();
        self.reject(self.actor, &act(Target::Player(self.actor)));
        self.reject(
            self.actor,
            &act(Target::Object(self.permanent("Island").id)),
        );
        self.act(act(Target::Object(target.id)));
        trace["target"] = json!({
            "selected": name, "owner": self.seat(target.owner),
            "controller": self.seat(target.controller), "candidates": candidates,
        });
        trace["bounce_on_stack"] = self.state();
        if target.class_level > 1 {
            trace["old_class_level"] = json!(target.class_level);
        }
        self.pair();

        let owner_view = self.game.observe(target.owner);
        let returned = owner_view
            .state
            .own_hand
            .iter()
            .find(|o| o.card == name)
            .unwrap();
        assert_eq!(
            (returned.owner, returned.controller),
            (target.owner, target.owner)
        );
        assert!(!returned.tapped && returned.counters.is_empty());
        assert!(returned.attached_to.is_none());
        assert!(
            !owner_view
                .state
                .public_objects
                .iter()
                .any(|o| o.id == target.id)
        );
        trace["fresh_return"] = json!(returned.id != target.id);
        assert_eq!(trace["fresh_return"], true);
        assert!(
            !self
                .game
                .observe(target.owner.opponent())
                .state
                .own_hand
                .iter()
                .any(|o| o.id == returned.id)
        );
    }

    fn level_class(&mut self, name: &str) -> ObjectId {
        let source = self.permanent(name).id;
        self.tap(4);
        self.act(Action::GainClassLevel {
            source,
            payment: [0, 4, 0, 0, 0, 0],
        });
        self.pair();
        let prompt = self
            .game
            .trigger_target_prompt(self.actor)
            .unwrap()
            .unwrap();
        assert_eq!(prompt.targets.len(), 1);
        self.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(prompt.targets[0]),
        });
        self.pair();
        assert_eq!(self.permanent(name).class_level, 2);
        source
    }

    fn recast_class(&mut self, name: &str, old_permanent: ObjectId, trace: &mut Value) {
        trace["after_bounce"] = self.state();
        let spell = self.hand(name);
        self.tap(1);
        self.act(Action::CastSpell {
            spell,
            payment: [0, 1, 0, 0, 0, 0],
        });
        self.pair();
        self.pair();
        let permanent = self.permanent(name);
        assert_ne!(permanent.id, old_permanent);
        assert_ne!(permanent.id, spell);
        assert_eq!(permanent.class_level, 1);
        let token = self.permanent("Otter Token");
        assert!(token.token);
        trace["class_reentered"] = json!({"level": permanent.class_level, "otters": 1});
    }

    fn flow(
        &mut self,
        defs: &Definitions,
        setup: &Setup,
        keep: &[String],
        bottom: &[String],
        trace: &mut Value,
    ) {
        let spell = self.hand("Flow State");
        let action = Action::CastSpell {
            spell,
            payment: [0, 2, 0, 0, 0, 0],
        };
        self.reject(self.actor, &action);
        self.tap(2);
        self.act(action);
        trace["flow_on_stack"] = self.state();
        self.pair();
        let prompt = self.game.resolution_prompt(self.actor).unwrap();
        if keep.is_empty() {
            assert!(prompt.is_none());
        } else {
            let Some(ResolutionPrompt::Keep {
                actor,
                cards,
                count,
            }) = prompt
            else {
                panic!("expected Flow State partition");
            };
            assert_eq!(actor, self.actor);
            assert_eq!(count, keep.len());
            assert_eq!(cards.len(), keep.len() + bottom.len());
            assert!(self.game.resolution_prompt(actor.opponent()).is_err());
            trace["keep"] = json!({"actor": self.seat(actor), "count": count,
                "cards": cards.iter().map(|o| &o.card).collect::<Vec<_>>()});
            check_private_policy(self, defs, setup);

            let lookup = |names: &[String]| {
                names
                    .iter()
                    .map(|name| cards.iter().find(|o| o.card == *name).unwrap().id)
                    .collect::<Vec<_>>()
            };
            let hand = lookup(keep);
            let bottom = lookup(bottom);
            let select = |hand, bottom| Action::Resolve {
                choice: ResolutionChoice::Keep { hand, bottom },
            };
            self.reject(actor, &Action::Pass);
            self.reject(actor, &select(vec![], cards.iter().map(|o| o.id).collect()));
            let mut foreign = hand.clone();
            foreign[0] = self.game.observe(actor.opponent()).state.own_hand[0].id;
            self.reject(actor, &select(foreign, bottom.clone()));
            if cards.len() > 1 {
                self.reject(
                    actor,
                    &select(vec![cards[0].id; count], vec![cards[0].id; bottom.len()]),
                );
            }
            let action = select(hand.clone(), bottom);
            self.reject(actor.opponent(), &action);
            self.act(action);
            let view = self.game.observe(actor);
            for name in keep {
                let put = view
                    .state
                    .own_hand
                    .iter()
                    .find(|o| o.card == *name)
                    .unwrap();
                assert!(!hand.contains(&put.id));
            }
        }
        let view = self.game.observe(self.actor);
        assert_eq!(view.progress, Progress::Active);
        assert!(view.stack.is_empty());
        trace["after_flow"] = self.state();
        let before = &trace["flow_on_stack"]["seats"][0];
        let after = &trace["after_flow"]["seats"][0];
        let mut expected_hand = before["hand"].as_array().unwrap().clone();
        expected_hand.extend(keep.iter().map(|name| json!(name)));
        expected_hand.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        let expected_library: Vec<_> = before["library"]
            .as_array()
            .unwrap()
            .iter()
            .skip(3)
            .cloned()
            .chain(bottom.iter().map(|name| json!(name)))
            .collect();
        assert_eq!(after["hand"], json!(expected_hand));
        assert_eq!(after["library"], json!(expected_library));
        assert_eq!(
            trace["after_flow"]["seats"][1],
            trace["flow_on_stack"]["seats"][1]
        );
    }
}

fn check_private_policy(script: &Script<'_>, defs: &Definitions, setup: &Setup) {
    let actor = script.actor;
    let policy = |game: &Game<'_>| {
        let mut budget = WorkBudget { remaining: 4096 };
        let decision =
            mtg_runner::choose_decision(game, &mut GeneralistPolicy::new(defs), &mut budget)
                .unwrap();
        assert!(matches!(
            decision.action,
            Action::Resolve {
                choice: ResolutionChoice::Keep { .. }
            }
        ));
        (decision, budget.remaining)
    };
    let perturb = |owner, zones: &[Zone]| {
        let mut changed = setup.clone();
        for zone in zones {
            changed
                .objects
                .iter_mut()
                .find(|o| o.owner == owner && o.zone == *zone)
                .unwrap()
                .card = "Grizzly Bears".into();
        }
        let mut game = Game::with_turns(defs, &changed).unwrap();
        for d in &script.decisions {
            game.act(d.actor, &d.action).unwrap();
        }
        game
    };
    let changed_opp = perturb(actor.opponent(), &[Zone::Hand, Zone::Library]);
    assert_eq!(script.game.observe(actor), changed_opp.observe(actor));
    assert_eq!(
        script.game.resolution_prompt(actor),
        changed_opp.resolution_prompt(actor)
    );
    assert_eq!(policy(&script.game), policy(&changed_opp));
    let changed_actor = perturb(actor, &[Zone::Library]);
    assert_eq!(
        script.game.observe(actor.opponent()),
        changed_actor.observe(actor.opponent())
    );
    assert_ne!(
        script.game.resolution_prompt(actor),
        changed_actor.resolution_prompt(actor)
    );
}

fn run(defs: &Definitions, fixture: &Fixture, actor: Player) -> Value {
    let mut setup = fixture.setup.clone();
    if actor != setup.active {
        setup.active = actor;
        for obj in &mut setup.objects {
            obj.owner = obj.owner.opponent();
        }
    }
    let mut script = Script {
        game: Game::with_turns(defs, &setup).unwrap(),
        actor,
        decisions: vec![],
        views: vec![],
    };
    script.views.push(script.views());
    let mut trace = json!({});
    if let Some(target) = &fixture.exchange {
        script.exchange(target);
    }
    if let Some(keep) = &fixture.keep {
        script.flow(
            defs,
            &setup,
            keep,
            fixture.bottom.as_deref().unwrap(),
            &mut trace,
        );
    }
    let old_class = fixture
        .class_reentry
        .as_deref()
        .map(|name| script.level_class(name));
    if let Some(target) = &fixture.bounce {
        script.bounce(target, fixture.bounce_owner, &mut trace);
    }
    if let Some(name) = &fixture.class_reentry {
        script.recast_class(name, old_class.unwrap(), &mut trace);
    }
    trace["final"] = script.state();
    let final_view = script.game.observe(actor);
    assert_eq!(final_view.progress, Progress::Active);
    assert!(final_view.stack.is_empty());
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("{}-{actor:?}", fixture.id),
        source: Source {
            engine: "Magic_AI authored".into(),
            revision: "e170cb989fd6ed02c40ac7fb7d197b5bd2a322d3".into(),
            file: "fixtures/card03-card10/zones.json".into(),
            method: fixture.id.clone(),
            license: "Project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: script.decisions.len(),
            life: final_view.state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: final_view.turn.map(|turn| turn.step),
            creatures: Some(final_view.creatures),
            hand_sizes: Some(final_view.state.hand_sizes),
            library_sizes: Some(final_view.state.library_sizes),
        }],
        decisions: script.decisions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    assert_eq!(recording.checkpoints.len(), script.views.len());
    for (checkpoint, views) in recording.checkpoints.iter().zip(script.views) {
        assert_eq!(checkpoint.observations, views);
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(
        serde_json::to_vec(&rules::execute(&case, defs).unwrap()).unwrap(),
        bytes
    );
    if let Some(folder) = std::env::var_os("MTG_BOUNCE_FLOW_RECORDINGS") {
        std::fs::write(
            std::path::Path::new(&folder).join(format!("{}.json", case.name)),
            bytes,
        )
        .unwrap();
    }
    let mut altered = recording.clone();
    if let Some(ResolutionPrompt::Keep { count, .. }) = altered
        .checkpoints
        .iter_mut()
        .find_map(|p| p.resolution_prompt.as_mut())
    {
        *count += 1;
        assert_eq!(
            rules::verify(&altered, defs).unwrap_err(),
            "rules recording mismatch"
        );
    }
    let mut altered = recording;
    if let Some(Decision {
        action: Action::Cast { target, .. },
        ..
    }) = altered
        .case
        .decisions
        .iter_mut()
        .find(|d| matches!(d.action, Action::Cast { .. }))
    {
        *target = Target::Player(actor);
        assert!(rules::verify(&altered, defs).is_err());
    }
    trace
}

#[test]
fn authored_zones_agree_for_both_actor_seats_and_with_pinned_native_runs() {
    let fixtures: Vec<Fixture> =
        serde_json::from_str(include_str!("../../../fixtures/card03-card10/zones.json")).unwrap();
    let path = std::env::var_os("MTG_BOUNCE_FLOW_XMAGE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/card03-card10/xmage")
        });
    let defs = definitions();
    for fixture in fixtures {
        let projections = [Player::One, Player::Two].map(|actor| run(&defs, &fixture, actor));
        assert_eq!(projections[0], projections[1], "{}", fixture.id);
        let mut native: Value = serde_json::from_slice(
            &std::fs::read(path.join(format!("{}.json", fixture.id))).unwrap(),
        )
        .unwrap();
        // Rust's single count is mandatory. Check both native endpoints before
        // comparing the shared prompt projection.
        let minimum = native
            .as_object_mut()
            .unwrap()
            .remove("native_keep_minimum");
        let expected_minimum = fixture
            .keep
            .as_ref()
            .filter(|keep| !keep.is_empty())
            .map(|keep| json!(keep.len()));
        assert_eq!(minimum, expected_minimum, "{}", fixture.id);
        assert_eq!(projections[0], native, "{}", fixture.id);
    }
}
