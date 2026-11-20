//! Check the shared short-library and replacement cases against both native captures.
use super::{Script, order_named, policy_choice, reject, state};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Expected, Flow, Recording, Source};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs, path::Path};

const FILE: &str = "fixtures/card04-card22/short-and-replaced-draws.json";

#[derive(Deserialize)]
struct Fixture {
    replacement_source: String,
    opponent_hand: String,
    opponent_library: String,
    cases: Vec<Scenario>,
}

#[derive(Deserialize)]
struct Scenario {
    name: String,
    spell: String,
    hand: Vec<String>,
    library: Vec<String>,
    #[serde(default)]
    put_back: Vec<String>,
    #[serde(default)]
    order: Vec<String>,
    #[serde(default)]
    shuffle: bool,
    #[serde(default)]
    tape: Vec<u64>,
    #[serde(default)]
    replacement_answers: Vec<bool>,
    finish: Finish,
}

#[derive(Deserialize)]
struct Finish {
    hand: Vec<String>,
    library: Vec<String>,
    exile: Vec<String>,
    loses: bool,
}

fn library_ids(game: &Game<'_>, actor: Player) -> Vec<ObjectId> {
    let snapshot = serde_json::to_value(game.snapshot()).unwrap();
    serde_json::from_value(snapshot["turn"]["libraries"][actor.index()].clone()).unwrap()
}

fn zones(game: &Game<'_>, actor: Player) -> Value {
    let mut result = state(game, actor);
    let view = game.observe(actor);
    let mut exiled: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Zone::Exile && o.owner == actor)
        .map(|o| &o.card)
        .collect();
    exiled.sort();
    result["exile"] = json!(exiled);
    result
}

struct Checked<'a> {
    script: Script<'a>,
    changed_opponent: Game<'a>,
    changed_caster: Game<'a>,
    defs: &'a Definitions,
    actor: Player,
}

impl<'a> Checked<'a> {
    fn new(defs: &'a Definitions, setup: &Setup, tape: &[u64]) -> Self {
        let actor = setup.active;
        let create = |setup| Game::with_turns_and_random(defs, setup, tape).unwrap();
        let mut hidden_opponent = setup.clone();
        for object in &mut hidden_opponent.objects {
            if object.owner != actor {
                object.card = match object.zone {
                    Zone::Hand => "Grizzly Bears",
                    Zone::Library => "Mountain",
                    other => panic!("unexpected opponent zone {other:?}"),
                }
                .into();
            }
        }
        let mut hidden_caster = setup.clone();
        let hand = hidden_caster
            .objects
            .iter_mut()
            .find(|o| o.owner == actor && o.card == "Daze" && o.zone == Zone::Hand)
            .unwrap();
        hand.card = "Counterspell".into();
        // The deepest card stays private in these fixtures, including through the
        // two shuffles. If it becomes public, the opponent equality check fails.
        if let Some(deepest) = hidden_caster
            .objects
            .iter_mut()
            .rfind(|o| o.owner == actor && o.zone == Zone::Library)
        {
            deepest.card = "Island".into();
        }
        Self {
            script: Script {
                game: create(setup),
                decisions: vec![],
            },
            changed_opponent: create(&hidden_opponent),
            changed_caster: create(&hidden_caster),
            defs,
            actor,
        }
    }

    fn game(&self) -> &Game<'a> {
        &self.script.game
    }

    fn point(&self) -> Value {
        json!({"actor": self.actor, "zones": zones(self.game(), self.actor)})
    }

    fn compare_views(&self) {
        let opponent = self.actor.opponent();
        assert_eq!(
            self.game().observe(opponent),
            self.changed_caster.observe(opponent)
        );
        assert_eq!(
            self.game().observe(self.actor),
            self.changed_opponent.observe(self.actor)
        );
    }

    fn act(&mut self, action: Action) {
        let actor = self.actor;
        let other = actor.opponent();
        let game = &mut self.script.game;
        assert_eq!(game.decision_actor(), Some(actor));
        let resolution = game.resolution_prompt(actor).unwrap();
        let replacement = game.replacement_prompt(actor).unwrap();
        assert_ne!(resolution.is_some(), replacement.is_some());
        assert_eq!(
            resolution,
            self.changed_opponent.resolution_prompt(actor).unwrap()
        );
        assert_eq!(
            replacement,
            self.changed_opponent.replacement_prompt(actor).unwrap()
        );
        assert!(game.resolution_prompt(other).ok().flatten().is_none());
        assert!(game.replacement_prompt(other).ok().flatten().is_none());
        assert_eq!(
            policy_choice(game, self.defs),
            policy_choice(&self.changed_opponent, self.defs)
        );
        reject(game, other, &action);
        reject(game, actor, &Action::Pass);
        match &action {
            Action::Resolve {
                choice: ResolutionChoice::Order { cards },
            } => {
                let mut foreign = cards.clone();
                foreign[0] = game.observe(other).state.own_hand[0].id;
                let mut extra = cards.clone();
                extra.push(cards[0]);
                let mut invalid = vec![foreign, extra, vec![]];
                if cards.len() > 1 {
                    invalid.push(vec![cards[0]; cards.len()]);
                }
                for cards in invalid {
                    reject(
                        game,
                        actor,
                        &Action::Resolve {
                            choice: ResolutionChoice::Order { cards },
                        },
                    );
                }
            }
            Action::ConfirmReplacement { effect, accept } => reject(
                game,
                actor,
                &Action::ConfirmReplacement {
                    effect: ReplacementId {
                        source: ObjectId(1),
                        ..*effect
                    },
                    accept: *accept,
                },
            ),
            _ => {}
        }
        self.script.act(action.clone());
        self.changed_opponent.act(actor, &action).unwrap();
        self.changed_caster.act(actor, &action).unwrap();
        self.compare_views();
    }

    fn resolve(&mut self, choice: ResolutionChoice) {
        self.act(Action::Resolve { choice });
    }

    fn cast(&mut self) {
        self.script.cast(1, 2);
        for decision in &self.script.decisions {
            self.changed_opponent
                .act(decision.actor, &decision.action)
                .unwrap();
            self.changed_caster
                .act(decision.actor, &decision.action)
                .unwrap();
        }
        self.compare_views();
    }

    fn replacements(&mut self, source: &str, answers: &[bool], tape: &[u64]) -> Vec<Value> {
        let mut points = vec![];
        for &accept in answers {
            let prompt = self.game().replacement_prompt(self.actor).unwrap().unwrap();
            assert_eq!(prompt.actor, self.actor);
            assert_eq!(prompt.event, ReplacementEvent::Draw { draw: self.actor });
            assert!(prompt.confirm);
            let [option] = &prompt.effects[..] else {
                panic!("one optional replacement")
            };
            assert_eq!(option.source_card, source);
            assert_eq!(self.game().recorded_random_outcomes(), tape);
            let mut point = self.point();
            point["accept"] = json!(accept);
            point["source"] = json!(option.source_card);
            points.push(point);
            self.act(Action::ConfirmReplacement {
                effect: option.id,
                accept,
            });
        }
        points
    }
}

fn trace(
    fixture: &Fixture,
    scenario: &Scenario,
    defs: &Definitions,
    actor: Player,
) -> (Recording, Value) {
    let Scenario {
        name,
        spell,
        hand,
        library,
        tape,
        order,
        shuffle,
        replacement_answers,
        put_back,
        finish,
    } = scenario;
    let mut setup = Setup {
        active: actor,
        life: [20; 2],
        objects: [("Island", Zone::Battlefield), (spell, Zone::Hand)]
            .into_iter()
            .chain(hand.iter().map(|name| (name.as_str(), Zone::Hand)))
            .chain(library.iter().map(|name| (name.as_str(), Zone::Library)))
            .chain(
                (!replacement_answers.is_empty())
                    .then_some((fixture.replacement_source.as_str(), Zone::Battlefield)),
            )
            .map(|(card, zone)| SetupObject {
                card: card.into(),
                zone,
                owner: actor,
            })
            .collect(),
    };
    setup.objects.extend(
        [
            (&fixture.opponent_hand, Zone::Hand),
            (&fixture.opponent_library, Zone::Library),
        ]
        .into_iter()
        .map(|(card, zone)| SetupObject {
            card: card.clone(),
            zone,
            owner: actor.opponent(),
        }),
    );
    let mut checked = Checked::new(defs, &setup, tape);
    checked.compare_views();
    let original_library = library_ids(checked.game(), actor);
    let mut result = json!({"scenario": name});
    checked.cast();
    assert!(checked.game().recorded_random_outcomes().is_empty());

    if spell == "Ponder" {
        let count = library.len().min(3);
        match checked.game().resolution_prompt(actor).unwrap() {
            Some(ResolutionPrompt::OrderTop {
                actor: chooser,
                cards,
            }) => {
                assert_eq!(chooser, actor);
                assert_eq!(
                    cards.iter().map(|o| o.id).collect::<Vec<_>>(),
                    original_library[..count]
                );
                assert_eq!(
                    cards.iter().map(|o| &o.card).collect::<Vec<_>>(),
                    library[..count].iter().collect::<Vec<_>>()
                );
                let mut point = checked.point();
                point["cards"] = json!(library[..count]);
                result["order"] = point;
                let ordered = order_named(&cards, order);
                if let Some(deeper) = original_library.get(count) {
                    let mut outside_window = ordered.clone();
                    outside_window[0] = *deeper;
                    reject(
                        &mut checked.script.game,
                        actor,
                        &Action::Resolve {
                            choice: ResolutionChoice::Order {
                                cards: outside_window,
                            },
                        },
                    );
                }
                checked.resolve(ResolutionChoice::Order { cards: ordered });
            }
            Some(ResolutionPrompt::Shuffle { .. }) if count == 0 => {}
            other => panic!("{name}: unexpected Ponder look {other:?}"),
        }
        assert_eq!(
            checked.game().resolution_prompt(actor).unwrap(),
            Some(ResolutionPrompt::Shuffle { actor })
        );
        let mut point = checked.point();
        assert_eq!(
            point["zones"]["library"].as_array().unwrap()[..count],
            json!(order).as_array().unwrap()[..]
        );
        point["accept"] = json!(shuffle);
        result["shuffle"] = point;
        assert!(checked.game().recorded_random_outcomes().is_empty());
        if tape.len() > 1 {
            let mut truncated =
                Game::with_turns_and_random(defs, &setup, &tape[..tape.len() - 1]).unwrap();
            for decision in &checked.script.decisions {
                truncated.act(decision.actor, &decision.action).unwrap();
            }
            reject(
                &mut truncated,
                actor,
                &Action::Resolve {
                    choice: ResolutionChoice::Shuffle { shuffle: true },
                },
            );
            truncated
                .act(
                    actor,
                    &Action::Resolve {
                        choice: ResolutionChoice::Shuffle { shuffle: false },
                    },
                )
                .unwrap();
            assert!(truncated.recorded_random_outcomes().is_empty());
            assert!(truncated.replacement_prompt(actor).unwrap().is_some());
        }
        let old_hand = checked.game().observe(actor).state.own_hand;
        checked.resolve(ResolutionChoice::Shuffle { shuffle: *shuffle });
        if *shuffle {
            let mut after_shuffle = zones(checked.game(), actor)["library"]
                .as_array()
                .unwrap()
                .clone();
            if replacement_answers.is_empty() && !library.is_empty() {
                // The ordinary shuffle and draw finish in one action. Read the
                // actual new hand object to recover the top prior to that draw.
                let view = checked.game().observe(actor);
                let drawn: Vec<_> = view
                    .state
                    .own_hand
                    .iter()
                    .filter(|o| !old_hand.contains(o))
                    .collect();
                assert_eq!(drawn.len(), 1);
                assert!(!original_library.contains(&drawn[0].id));
                after_shuffle.insert(0, json!(drawn[0].card));
            }
            result["shuffled"] = json!({"library": after_shuffle});
        }
    }

    result["draw_replacements"] =
        json!(checked.replacements(&fixture.replacement_source, replacement_answers, tape));
    if spell == "Brainstorm" {
        let Some(ResolutionPrompt::HandToTop {
            actor: chooser,
            candidates,
            count,
        }) = checked.game().resolution_prompt(actor).unwrap()
        else {
            panic!("{name}: Brainstorm must finish its put-back before the SBA");
        };
        assert_eq!(chooser, actor);
        let view = checked.game().observe(actor);
        assert_eq!(view.progress, Progress::Active);
        assert_eq!(count, view.state.own_hand.len().min(2));
        assert_eq!(
            candidates,
            view.state.own_hand.iter().map(|o| o.id).collect::<Vec<_>>()
        );
        assert!(candidates.iter().all(|id| !original_library.contains(id)));
        let mut point = checked.point();
        point["cards"] = point["zones"]["hand"].clone();
        result["return"] = point;
        let returned = order_named(&view.state.own_hand, put_back);
        checked.resolve(ResolutionChoice::Order {
            cards: returned.clone(),
        });
        assert!(
            library_ids(checked.game(), actor)
                .iter()
                .all(|id| !returned.contains(id))
        );
    }

    let game = checked.game();
    assert_eq!(game.recorded_random_outcomes(), tape);
    let view = game.observe(actor);
    assert!(view.stack.is_empty() && view.resolving.is_none());
    assert!(game.replacement_prompt(actor).ok().flatten().is_none());
    let progress = if finish.loses {
        Progress::Winner(actor.opponent())
    } else {
        Progress::Active
    };
    let outcome = if finish.loses {
        format!("Winner:{:?}", actor.opponent())
    } else {
        "Active".into()
    };
    assert_eq!(view.progress, progress);
    let final_zones = zones(game, actor);
    assert_eq!(
        final_zones,
        json!({"hand": finish.hand, "library": finish.library, "exile": finish.exile, "graveyard": [spell]}),
        "{name}"
    );
    result["final"] = json!({"zones": final_zones, "outcome": outcome});

    let final_hash = mtg_replay::hash(game.snapshot()).unwrap();
    let mut hand_sizes = [1; 2];
    hand_sizes[actor.index()] = finish.hand.len();
    let mut library_sizes = [1; 2];
    library_sizes[actor.index()] = finish.library.len();
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: name.clone(),
        source: Source {
            engine: "project".into(),
            revision: "card04-card22-continuations-v1".into(),
            file: FILE.into(),
            method: name.clone(),
            license: "project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: tape.clone(),
        assertions: vec![Expected {
            checkpoint: checked.script.decisions.len(),
            life: [20; 2],
            progress,
            stack_size: 0,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: Some(hand_sizes),
            library_sizes: Some(library_sizes),
        }],
        decisions: checked.script.decisions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    assert_eq!(recording.checkpoints.last().unwrap().state_hash, final_hash);
    let recording: Recording =
        serde_json::from_slice(&serde_json::to_vec(&recording).unwrap()).unwrap();
    rules::verify(&recording, defs).unwrap();
    if let Some(index) = recording
        .checkpoints
        .iter()
        .position(|p| p.replacement_prompt.is_some())
    {
        let mut tampered = recording.clone();
        let prompt_to_change = tampered.checkpoints[index]
            .replacement_prompt
            .as_mut()
            .unwrap();
        prompt_to_change.effects[0].source_card.push('!');
        assert_eq!(
            rules::verify(&tampered, defs).unwrap_err(),
            "rules recording mismatch"
        );
    }
    (recording, result)
}

fn compare(engine: &str, name: &str, rust: &Value, native: &Value, loses: bool) {
    let mut native = native.clone();
    let fields = native.as_object_mut().unwrap();
    assert!(fields.remove("callbacks").unwrap().is_array());
    let before_loss = fields.remove("before_loss");
    assert_eq!(before_loss.is_some(), loses, "{engine}/{name}");
    let mut expected = rust.clone();
    if loses {
        assert_eq!(
            before_loss.unwrap(),
            rust["final"]["zones"],
            "{engine}/{name} before loss"
        );
        if engine == "xmage" {
            // PlayerImpl.leave clears these three containers after the loss.
            // Require the exact pre-loss state above, then compare the raw end
            // state with only that known departure cleanup applied.
            for zone in ["hand", "library", "graveyard"] {
                expected["final"]["zones"][zone] = json!([]);
            }
        }
    }
    assert_eq!(native, expected, "{engine}/{name}");
}

#[test]
fn short_and_replaced_draws_match_pinned_references_and_replay_for_both_seats() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture: Fixture = serde_json::from_slice(&fs::read(root.join(FILE)).unwrap()).unwrap();
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        fixture.replacement_source.clone(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::MayReplaceDraw {
                player: DrawPlayer::You,
                replacement: DrawReplacement::ExileTop,
            }]
            .into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    let output = std::env::var_os("MAGIC_CANTRIP_OUTPUT");
    let fresh = std::env::var_os("MAGIC_CANTRIP_NATIVE");
    let mut local = Vec::new();
    for scenario in &fixture.cases {
        for actor in [Player::One, Player::Two] {
            let (recording, result) = trace(&fixture, scenario, &defs, actor);
            if let Some(dir) = &output {
                let dir = Path::new(dir);
                fs::write(
                    dir.join(format!("{}-{actor:?}.replay.json", scenario.name)),
                    serde_json::to_vec_pretty(&recording).unwrap(),
                )
                .unwrap();
                if actor == Player::One {
                    fs::write(
                        dir.join(format!("{}.json", scenario.name)),
                        serde_json::to_vec_pretty(&result).unwrap(),
                    )
                    .unwrap();
                }
            }
            if actor == Player::One {
                local.push(result);
            }
        }
    }
    for engine in ["forge", "xmage"] {
        let path = root.join(format!(
            "fixtures/card04-card22/native-continuations/{engine}.json"
        ));
        let captures: Vec<Value> = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(captures.len(), fixture.cases.len());
        for ((case, native), rust) in fixture.cases.iter().zip(captures).zip(&local) {
            compare(engine, &case.name, rust, &native, case.finish.loses);
            if let Some(dir) = &fresh {
                let path = Path::new(dir)
                    .join(engine)
                    .join("traces")
                    .join(format!("{}.json", case.name));
                let capture: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
                assert_eq!(
                    capture, native,
                    "{engine}/{} raw callback or state changed",
                    case.name
                );
            }
        }
    }
}
