//! Shared private-library continuations with real registered card definitions.
use mtg_core::{ObjectId, Player, PublicObject, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use serde::Deserialize;
use serde_json::{Value, json};

#[path = "common/cantrip_continuations.rs"]
mod cantrip_continuations;

#[derive(Deserialize)]
struct Fixture {
    setup: Setup,
    return_top_first: Vec<String>,
    order_top_first: Vec<String>,
    shuffle_tape: Vec<u64>,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!(
        "../../../fixtures/card04-card22/bauble-after-cantrips.json"
    ))
    .unwrap()
}

fn policy_choice(game: &Game<'_>, defs: &Definitions) -> (Decision, u64) {
    let mut budget = WorkBudget { remaining: 10000 };
    let decision =
        mtg_runner::choose_decision(game, &mut GeneralistPolicy::new(defs), &mut budget).unwrap();
    (decision, budget.remaining)
}

struct Script<'a> {
    game: Game<'a>,
    decisions: Vec<Decision>,
}

impl Script<'_> {
    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
    }

    fn pass_to_resolution(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn cast(&mut self, source: u64, spell: u64) {
        self.act(Action::TapLand {
            source: ObjectId(source),
            mana: Mana::Blue,
        });
        self.act(Action::CastSpell {
            spell: ObjectId(spell),
            payment: [0, 1, 0, 0, 0, 0],
        });
        self.pass_to_resolution();
    }

    fn resolve(&mut self, choice: ResolutionChoice) {
        self.act(Action::Resolve { choice });
    }
}

fn reject(game: &mut Game<'_>, actor: Player, action: &Action) {
    let before = game.snapshot().clone();
    let tape = game.recorded_random_outcomes().to_vec();
    assert!(game.act(actor, action).is_err());
    assert_eq!(game.snapshot(), &before);
    assert_eq!(game.recorded_random_outcomes(), tape);
}

fn state(game: &Game<'_>, actor: Player) -> Value {
    // Inspector-only projection for the differential test. Policy and
    // Session tests use their permitted views instead.
    let snapshot = serde_json::to_value(game.snapshot()).unwrap();
    let view = game.observe(actor);
    let library: Vec<_> = snapshot["turn"]["libraries"][actor.index()]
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
    hand.sort();
    let mut graveyard: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == actor && o.zone == Zone::Graveyard)
        .map(|o| &o.card)
        .collect();
    graveyard.sort();
    json!({"hand": hand, "library": library, "graveyard": graveyard})
}

fn point(game: &Game<'_>, actor: Player, choice: Value) -> Value {
    let mut point = state(game, actor);
    point["actor"] = json!(actor);
    point["choice"] = choice;
    point
}

fn order_named(cards: &[PublicObject], names: &[String]) -> Vec<ObjectId> {
    names
        .iter()
        .map(|name| {
            let mut found = cards.iter().filter(|o| &o.card == name);
            let id = found.next().unwrap().id;
            assert!(found.next().is_none(), "ambiguous scripted name {name}");
            id
        })
        .collect()
}

fn trace_cantrips(
    defs: &Definitions,
    fixture: &Fixture,
    setup: Setup,
    shuffle: bool,
) -> (Case, Value) {
    let actor = setup.active;
    let random_outcomes = if shuffle {
        fixture.shuffle_tape.clone()
    } else {
        vec![]
    };
    let mut script = Script {
        game: Game::with_turns_and_random(defs, &setup, &random_outcomes).unwrap(),
        decisions: vec![],
    };
    script.cast(1, 4);
    let Some(ResolutionPrompt::HandToTop {
        candidates, count, ..
    }) = script.game.resolution_prompt(actor).unwrap()
    else {
        panic!("Brainstorm hand choice")
    };
    let hand = script.game.observe(actor).state.own_hand;
    assert_eq!(count, 2);
    assert_eq!(candidates, hand.iter().map(|o| o.id).collect::<Vec<_>>());
    let mut trace = json!({
        "return_prompt": point(&script.game, actor, state(&script.game, actor)["hand"].clone()),
        "returned": fixture.return_top_first
    });
    let returned_ids = order_named(&hand, &fixture.return_top_first);
    script.resolve(ResolutionChoice::Order {
        cards: returned_ids.clone(),
    });
    script.cast(2, 5);
    let Some(ResolutionPrompt::OrderTop { cards, .. }) =
        script.game.resolution_prompt(actor).unwrap()
    else {
        panic!("Ponder ordering choice")
    };
    assert!(cards.iter().all(|o| !returned_ids.contains(&o.id)));
    trace["order_prompt"] = point(
        &script.game,
        actor,
        json!(cards.iter().map(|o| &o.card).collect::<Vec<_>>()),
    );
    let ordered = order_named(&cards, &fixture.order_top_first);
    script.resolve(ResolutionChoice::Order { cards: ordered });
    assert_eq!(
        script.game.resolution_prompt(actor).unwrap(),
        Some(ResolutionPrompt::Shuffle { actor })
    );
    trace["shuffle_prompt"] = point(&script.game, actor, json!(shuffle));
    assert!(script.game.recorded_random_outcomes().is_empty());

    if shuffle {
        // Fail after two actual swaps. Cloning a shorter tape with the same
        // legal prefix proves that partial random work cannot escape.
        let mut short = Game::with_turns_and_random(
            defs,
            &setup,
            &random_outcomes[..random_outcomes.len() - 1],
        )
        .unwrap();
        for decision in &script.decisions {
            short.act(decision.actor, &decision.action).unwrap();
        }
        reject(
            &mut short,
            actor,
            &Action::Resolve {
                choice: ResolutionChoice::Shuffle { shuffle: true },
            },
        );
        short
            .act(
                actor,
                &Action::Resolve {
                    choice: ResolutionChoice::Shuffle { shuffle: false },
                },
            )
            .unwrap();
        assert!(short.recorded_random_outcomes().is_empty());
    }
    let old_hand = script.game.observe(actor).state.own_hand;
    script.resolve(ResolutionChoice::Shuffle { shuffle });
    assert_eq!(script.game.recorded_random_outcomes(), random_outcomes);
    let new_hand = script.game.observe(actor).state.own_hand;
    let drawn: Vec<_> = new_hand.iter().filter(|o| !old_hand.contains(o)).collect();
    assert_eq!(drawn.len(), 1);
    assert!(cards.iter().all(|o| o.id != drawn[0].id));
    assert_eq!(
        drawn[0].card,
        if shuffle { "Daze" } else { "Volcanic Island" }
    );
    if shuffle {
        // Compare the native post-shuffle order to the actual Rust draw
        // followed by its remaining library, before Bauble acts.
        let mut post_shuffle = trace["shuffle_prompt"].clone();
        post_shuffle.as_object_mut().unwrap().remove("choice");
        let mut library = state(&script.game, actor)["library"]
            .as_array()
            .unwrap()
            .clone();
        library.insert(0, json!(drawn[0].card));
        post_shuffle["library"] = json!(library);
        trace["shuffled"] = post_shuffle;
    }

    script.act(Action::ActivateArtifact {
        source: ObjectId(3),
        target: actor,
    });
    script.pass_to_resolution();
    let Some(ResolutionPrompt::LookAtLibrary { player, cards, .. }) =
        script.game.resolution_prompt(actor).unwrap()
    else {
        panic!("Bauble look choice")
    };
    assert_eq!(player, actor);
    let expected = if shuffle { "Unholy Heat" } else { "Daze" };
    assert_eq!(
        cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
        [expected]
    );
    trace["bauble_prompt"] = point(&script.game, actor, json!([expected]));
    script.resolve(ResolutionChoice::AcknowledgeLook);
    assert_eq!(script.game.observe(actor).delayed_triggers.len(), 1);
    assert_eq!(script.game.observe(actor).progress, Progress::Active);
    trace["final"] = state(&script.game, actor);

    let mut sizes = [1; 2];
    sizes[actor.index()] = 3;
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: if shuffle {
            "bauble-after-cantrips-shuffle"
        } else {
            "bauble-after-cantrips-keep"
        }
        .into(),
        source: Source {
            engine: "project".into(),
            revision: "card04-card22-v1".into(),
            file: "fixtures/card04-card22/bauble-after-cantrips.json".into(),
            method: "Brainstorm into Ponder into Bauble".into(),
            license: "project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes,
        assertions: vec![Expected {
            checkpoint: script.decisions.len(),
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: Some(sizes),
            library_sizes: Some(sizes),
        }],
        decisions: script.decisions,
    };
    (case, trace)
}

fn check_private_prefixes(case: &Case, defs: &Definitions) {
    let setup = case.setup.as_ref().unwrap();
    let actor = setup.active;
    let opponent = actor.opponent();
    let create = |setup| Game::with_turns_and_random(defs, setup, &case.random_outcomes).unwrap();
    let mut ordinary = create(setup);
    let mut hidden_opponent = setup.clone();
    hidden_opponent.objects[11].card = "Mountain".into();
    hidden_opponent.objects[12].card = "Island".into();
    let mut changed_opponent = create(&hidden_opponent);
    let mut hidden_caster = setup.clone();
    hidden_caster.objects[5].card = "Counterspell".into(); // old hand
    hidden_caster.objects[7].card = "Dragon's Rage Channeler".into(); // drawn/returned
    let mut changed_caster = create(&hidden_caster);
    let mut compared = 0;
    for decision in &case.decisions {
        if let Some(prompt) = ordinary.resolution_prompt(decision.actor).unwrap() {
            compared += 1;
            assert_eq!(decision.actor, actor);
            assert_eq!(ordinary.observe(actor), changed_opponent.observe(actor));
            assert_eq!(
                Some(prompt.clone()),
                changed_opponent.resolution_prompt(actor).unwrap()
            );
            assert_ne!(
                ordinary.observe(opponent),
                changed_opponent.observe(opponent)
            );
            assert_eq!(
                policy_choice(&ordinary, defs),
                policy_choice(&changed_opponent, defs)
            );
            let caster_view = (ordinary.observe(actor), Some(prompt.clone()));
            let changed_view = (
                changed_caster.observe(actor),
                changed_caster.resolution_prompt(actor).unwrap(),
            );
            if matches!(prompt, ResolutionPrompt::Shuffle { .. }) {
                assert_eq!(caster_view, changed_view);
            } else {
                assert_ne!(caster_view, changed_view);
            }
            assert_eq!(ordinary.observe(opponent), changed_caster.observe(opponent));
            assert!(ordinary.resolution_prompt(opponent).is_err());
            reject(&mut ordinary, opponent, &decision.action);
            if let Action::Resolve {
                choice: ResolutionChoice::Order { cards },
            } = &decision.action
            {
                let mut duplicate = cards.clone();
                duplicate[1] = duplicate[0];
                reject(
                    &mut ordinary,
                    actor,
                    &Action::Resolve {
                        choice: ResolutionChoice::Order { cards: duplicate },
                    },
                );
                let mut other_hand = cards.clone();
                other_hand[0] = ordinary.observe(opponent).state.own_hand[0].id;
                reject(
                    &mut ordinary,
                    actor,
                    &Action::Resolve {
                        choice: ResolutionChoice::Order { cards: other_hand },
                    },
                );
            }
        }
        for game in [&mut ordinary, &mut changed_opponent, &mut changed_caster] {
            game.act(decision.actor, &decision.action).unwrap();
        }
        assert_eq!(ordinary.observe(opponent), changed_caster.observe(opponent));
    }
    assert_eq!(compared, 4);
    let recording = rules::execute(case, defs).unwrap();
    assert_eq!(
        recording.checkpoints.last().unwrap().state_hash,
        mtg_replay::hash(ordinary.snapshot()).unwrap()
    );
    rules::verify(&recording, defs).unwrap();
    let mut tampered = recording;
    let index = tampered
        .checkpoints
        .iter()
        .position(|p| matches!(p.resolution_prompt, Some(ResolutionPrompt::OrderTop { .. })))
        .unwrap();
    let Some(ResolutionPrompt::OrderTop { cards, .. }) =
        &mut tampered.checkpoints[index].resolution_prompt
    else {
        unreachable!()
    };
    cards.reverse();
    assert_eq!(
        rules::verify(&tampered, defs).unwrap_err(),
        "rules recording mismatch"
    );
}

#[test]
fn bauble_reads_post_ponder_top_after_brainstorm_for_both_seats() {
    let fixture = fixture();
    let defs = mtg_cards::turn_scenario_definitions();
    for shuffle in [false, true] {
        let branch = if shuffle { "shuffle.json" } else { "keep.json" };
        for actor in [Player::One, Player::Two] {
            let mut setup = fixture.setup.clone();
            if actor != setup.active {
                setup.active = actor;
                for o in &mut setup.objects {
                    o.owner = o.owner.opponent();
                }
            }
            let (case, trace) = trace_cantrips(&defs, &fixture, setup, shuffle);
            check_private_prefixes(&case, &defs);
            if actor == Player::One {
                let accepted = if shuffle {
                    include_str!("../../../fixtures/card04-card22/xmage/shuffle.json")
                } else {
                    include_str!("../../../fixtures/card04-card22/xmage/keep.json")
                };
                assert_eq!(
                    trace,
                    serde_json::from_str::<Value>(accepted).unwrap(),
                    "{branch}"
                );
                if let Some(dir) = std::env::var_os("MTG_PRIVATE_LIBRARY_RUST") {
                    let path = std::path::Path::new(&dir).join(branch);
                    std::fs::write(path, serde_json::to_vec_pretty(&trace).unwrap()).unwrap();
                }
                if let Some(dir) = std::env::var_os("MTG_PRIVATE_LIBRARY_XMAGE") {
                    let path = std::path::Path::new(&dir).join(branch);
                    let native: Value =
                        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                    assert_eq!(trace, native, "{branch}");
                }
            }
        }
    }
}

#[test]
fn substituted_draws_resume_each_cantrip_at_its_own_next_instruction() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Project-original stand-in for an optional draw replacement. This scope
    // isolates the shared continuation from any off-mirror card's other rules.
    defs.insert(
        "Blind Archive".into(),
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
    for (spell, library, tape) in [
        ("Brainstorm", vec!["Unholy Heat", "Lightning Bolt"], vec![]),
        (
            "Ponder",
            vec!["Unholy Heat", "Lightning Bolt", "Wasteland"],
            vec![0, 0],
        ),
    ] {
        let actor = Player::Two;
        let setup = Setup {
            active: actor,
            life: [20; 2],
            objects: [
                ("Island", Zone::Battlefield),
                (spell, Zone::Hand),
                ("Blind Archive", Zone::Battlefield),
                ("Daze", Zone::Hand),
            ]
            .into_iter()
            .chain(library.iter().map(|name| (*name, Zone::Library)))
            .map(|(card, zone)| SetupObject {
                owner: actor,
                card: card.into(),
                zone,
            })
            .collect(),
        };
        let mut script = Script {
            game: Game::with_turns_and_random(&defs, &setup, &tape).unwrap(),
            decisions: vec![],
        };
        script.cast(1, 2);
        if spell == "Ponder" {
            let Some(ResolutionPrompt::OrderTop { cards, .. }) =
                script.game.resolution_prompt(actor).unwrap()
            else {
                panic!("Ponder should order before its draw");
            };
            script.resolve(ResolutionChoice::Order {
                cards: cards.iter().map(|o| o.id).collect(),
            });
            script.resolve(ResolutionChoice::Shuffle { shuffle: true });
            assert_eq!(script.game.recorded_random_outcomes(), tape);
        }
        let sizes: &[_] = if spell == "Brainstorm" {
            &[(2, true), (1, false), (0, true)]
        } else {
            &[(3, true)]
        };
        for (size, accept) in sizes {
            let prompt = script.game.replacement_prompt(actor).unwrap().unwrap();
            assert_eq!(prompt.actor, actor);
            assert_eq!(prompt.event, ReplacementEvent::Draw { draw: actor });
            assert_eq!(
                script.game.observe(actor).state.library_sizes[actor.index()],
                *size
            );
            assert!(prompt.confirm);
            let [option] = prompt.effects.as_slice() else {
                panic!("single optional replacement")
            };
            let effect = option.id;
            let answer = Action::ConfirmReplacement {
                effect,
                accept: *accept,
            };
            reject(&mut script.game, actor.opponent(), &answer);
            script.act(answer);
        }
        let expected_hand = if spell == "Brainstorm" {
            let Some(ResolutionPrompt::HandToTop {
                count, candidates, ..
            }) = script.game.resolution_prompt(actor).unwrap()
            else {
                panic!("Brainstorm must collect put-backs after the last substituted draw");
            };
            assert_eq!(
                state(&script.game, actor)["hand"],
                json!(["Daze", "Lightning Bolt"])
            );
            assert_eq!(count, 2);
            script.resolve(ResolutionChoice::Order { cards: candidates });
            json!([])
        } else {
            json!(["Daze"])
        };
        let view = script.game.observe(actor);
        assert_eq!(view.progress, Progress::Active);
        assert!(view.resolving.is_none());
        assert!(view.stack.is_empty());
        assert_eq!(state(&script.game, actor)["hand"], expected_hand);
        let exiled: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Exile)
            .map(|o| o.card.as_str())
            .collect();
        assert_eq!(
            exiled,
            if spell == "Brainstorm" {
                ["Unholy Heat"]
            } else {
                ["Lightning Bolt"]
            }
        );
    }
}
