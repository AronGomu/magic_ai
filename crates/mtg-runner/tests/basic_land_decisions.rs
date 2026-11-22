//! Project-authored CARD15/CARD20 scenarios using the registered basic lands.
use mtg_cards::{Catalog, Deck, turn_scenario_definitions};
use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    PublicObject, Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use mtg_runner::{
    matches::{self, Config, Event, MatchRecording},
    session::{Control, Prompt, Query, Response, Session},
};

#[path = "basic_land_decisions/snow_covered_island.rs"]
mod snow_covered_island;
#[path = "basic_land_decisions/snow_covered_mountain.rs"]
mod snow_covered_mountain;
#[path = "basic_land_decisions/snow_covered_swamp.rs"]
mod snow_covered_swamp;

const BASICS: [(&str, Mana); 2] = [("Island", Mana::Blue), ("Mountain", Mana::Red)];
const SPELLS: [&str; 4] = [
    "Harbor Signal",
    "Harbor Flash",
    "Harbor Flare",
    "Harbor Spark",
];

fn payment(mana: Mana) -> [u16; 6] {
    let mut pool = [0; 6];
    pool[mana.index()] = 1;
    pool
}

fn definitions(mana: Mana) -> Definitions {
    let mut defs = turn_scenario_definitions();
    for spell in SPELLS {
        assert!(
            defs.insert(
                spell.into(),
                Definition::Instant {
                    cost: ManaCost {
                        required: payment(mana),
                        ..Default::default()
                    },
                    effect: Effect::Damage { amount: 5 },
                },
            )
            .is_none()
        );
    }
    defs
}

fn setup(rows: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: rows
            .iter()
            .map(|&(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
    }
}

fn act(game: &mut Game<'_>, decisions: &mut Vec<Decision>, actor: Player, action: Action) {
    game.act(actor, &action).unwrap();
    decisions.push(Decision { actor, action });
}

fn reject(game: &mut Game<'_>, actor: Player, action: Action) {
    let state = game.snapshot().clone();
    let views = [game.observe(A), game.observe(B)];
    let tape = game.recorded_random_outcomes().to_vec();
    assert!(game.act(actor, &action).is_err(), "{actor:?} {action:?}");
    assert_eq!(game.snapshot(), &state);
    assert_eq!([game.observe(A), game.observe(B)], views);
    assert_eq!(game.recorded_random_outcomes(), tape);
}

fn pass_pair(game: &mut Game<'_>, decisions: &mut Vec<Decision>) {
    for _ in 0..2 {
        act(
            game,
            decisions,
            game.decision_actor().unwrap(),
            Action::Pass,
        );
    }
}

fn object(view: &View, id: Id) -> &PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|o| o.id == id)
        .unwrap()
}

fn record<T: serde::Serialize>(name: &str, recording: &T) {
    if let Some(dir) = std::env::var_os("MAGIC_BASIC_LAND_ARTIFACTS") {
        use std::{fs::OpenOptions, io::Write, path::PathBuf};
        let path = PathBuf::from(dir).join(format!("{name}.json"));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap();
        file.write_all(&serde_json::to_vec(recording).unwrap())
            .unwrap();
    }
}

fn verify_case(
    name: &str,
    defs: &Definitions,
    setup: Setup,
    decisions: Vec<Decision>,
    game: &Game<'_>,
    life: [i32; 2],
) -> rules::Recording {
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: name.into(),
        source: Source {
            engine: "official-rules".into(),
            revision: "2026-11-06".into(),
            file: "data/rules/MagicCompRules-20261106.txt".into(),
            method: "106.4, 117.2, 305.2, 305.6, 400.7, 601.2g, 605.3, 608.2, 701.23".into(),
            license: "Rules referenced; project-owned scenario".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: game.recorded_random_outcomes().to_vec(),
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
        decisions,
    };
    let recording = rules::execute(&case, defs).unwrap();
    rules::verify(&recording, defs).unwrap();
    assert_eq!(recording, rules::execute(&case, defs).unwrap());
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        [game.observe(A), game.observe(B)]
    );
    for seat in [A, B] {
        let mut changed = recording.clone();
        changed.checkpoints[1].observations[seat.index()].mana[0][0] += 1;
        assert!(rules::verify(&changed, defs).is_err());
    }
    record(name, &recording);
    recording
}

#[test]
fn land_play_mana_expiry_and_staged_cast_preserve_priority_and_identity() {
    for (land, mana) in BASICS {
        let defs = definitions(mana);
        let input = setup(&[
            (land, A, Zone::Hand),
            (land, A, Zone::Hand),
            (land, B, Zone::Hand),
            (land, A, Zone::Battlefield),
            (SPELLS[0], A, Zone::Hand),
        ]);
        let mut g = Game::with_turns(&defs, &input).unwrap();
        let mut ds = Vec::new();
        let play = |land| Action::PlayLand { land };
        let tap = |source, mana| Action::TapLand { source, mana };
        let lands = g.priority_prompt(A).unwrap().lands;
        assert_eq!(lands, [Id(1), Id(2)]);
        assert!(
            g.observe(B)
                .state
                .own_hand
                .iter()
                .all(|o| !lands.contains(&o.id))
        );
        reject(&mut g, B, play(Id(3)));
        reject(&mut g, A, play(Id(3)));
        reject(&mut g, A, tap(Id(1), mana));

        let announce = Action::Cast {
            spell: Id(5),
            target: Target::Player(B),
            payment: payment(mana),
        };
        let use_mana = ManaUse {
            source: Id(4),
            mana,
        };
        let preview = g.mana_payment_prompt(A, &announce, &[use_mana]).unwrap();
        assert_eq!(preview.available, payment(mana));
        let staged = |abilities| Action::PayWithManaAbilities {
            action: Box::new(announce.clone()),
            abilities,
        };
        reject(&mut g, A, staged(vec![use_mana, use_mana]));
        reject(
            &mut g,
            A,
            staged(vec![ManaUse {
                mana: Mana::Colorless,
                ..use_mana
            }]),
        );
        act(&mut g, &mut ds, A, staged(vec![use_mana]));
        let view = g.observe(A);
        assert!(object(&view, Id(4)).tapped);
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert_eq!(view.stack.len(), 1);
        assert_eq!(g.decision_actor(), Some(A));
        assert!(g.priority_prompt(A).unwrap().lands.is_empty());
        reject(&mut g, A, play(Id(1)));
        pass_pair(&mut g, &mut ds);
        assert_eq!(g.observe(A).state.life, [20, 15]);

        act(&mut g, &mut ds, A, play(Id(1)));
        let view = g.observe(A);
        let entered = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == land && o.zone == Zone::Battlefield && !o.tapped)
            .unwrap();
        assert_ne!(entered.id, Id(1));
        let entered = entered.id;
        assert_eq!(view.state.public_objects, g.observe(B).state.public_objects);
        assert!(view.stack.is_empty());
        assert_eq!(view.turn.unwrap().lands_played, 1);
        assert_eq!(g.decision_actor(), Some(A));
        reject(&mut g, A, play(Id(2)));
        reject(&mut g, A, tap(Id(1), mana));
        reject(&mut g, A, tap(entered, Mana::Colorless));
        let prompt = g.mana_prompt(A, entered).unwrap();
        assert_eq!(
            (prompt.source, prompt.choices, prompt.amount, prompt.cost),
            (entered, vec![mana], 1, ManaActivationCost::Tap)
        );

        act(&mut g, &mut ds, A, tap(entered, mana));
        let view = g.observe(A);
        assert_eq!(view.mana, [payment(mana), [0; 6]]);
        assert!(object(&view, entered).tapped);
        assert!(view.stack.is_empty());
        assert_eq!(g.decision_actor(), Some(A));
        reject(&mut g, A, tap(entered, mana));
        act(&mut g, &mut ds, A, Action::Pass);
        assert_eq!(g.observe(B).mana[0], payment(mana));
        reject(&mut g, B, play(Id(3)));
        reject(&mut g, B, tap(entered, mana));
        act(&mut g, &mut ds, B, Action::Pass);
        assert_eq!(g.observe(A).turn.unwrap().step, Step::BeginningCombat);
        assert_eq!(g.observe(B).mana, [[0; 6]; 2]);
        reject(&mut g, A, play(Id(2)));
        verify_case(&format!("{land}-priority"), &defs, input, ds, &g, [20, 15]);
    }
}

#[test]
fn basic_land_special_action_and_immediate_mana_match_native_boundaries() {
    for (land, mana) in BASICS {
        let defs = definitions(mana);
        let mut first_projection = None;
        for actor in [A, B] {
            let opponent = actor.opponent();
            let mut input = setup(&[
                (land, actor, Zone::Hand),
                (land, actor, Zone::Hand),
                (land, opponent, Zone::Hand),
            ]);
            input.active = actor;
            let mut game = Game::with_turns(&defs, &input).unwrap();
            let play = |land| Action::PlayLand { land };
            reject(&mut game, opponent, play(Id(3)));
            game.act(actor, &play(Id(1))).unwrap();
            reject(&mut game, actor, play(Id(2)));
            let view = game.observe(actor);
            let entered = &view.state.public_objects[0];
            assert!(view.stack.is_empty());
            assert_ne!(entered.id, Id(1));
            assert_eq!(game.decision_actor(), Some(actor));
            let untapped = !entered.tapped;
            let source = entered.id;

            game.act(actor, &Action::TapLand { source, mana }).unwrap();
            let view = game.observe(actor);
            assert_eq!(view.mana[actor.index()], payment(mana));
            assert_eq!(game.decision_actor(), Some(actor));
            let tapped_after_mana = object(&view, source).tapped;
            let mana_stack_size = view.stack.len();
            let colored_mana = view.mana[actor.index()][mana.index()];
            game.act(actor, &Action::Pass).unwrap();
            assert_eq!(game.observe(opponent).mana[actor.index()], payment(mana));
            game.act(opponent, &Action::Pass).unwrap();
            let combat = game.observe(actor);
            assert_eq!(combat.turn.unwrap().step, Step::BeginningCombat);
            let projection = serde_json::json!([
                true,
                true,
                untapped,
                tapped_after_mana,
                mana_stack_size,
                colored_mana,
                combat.mana == [[0; 6]; 2]
            ]);
            assert_eq!(
                projection,
                serde_json::json!([true, true, true, true, 0, 1, true])
            );
            if let Some(prior) = &first_projection {
                assert_eq!(&projection, prior);
            } else {
                first_projection = Some(projection);
            }
        }
        record(land, &first_projection.unwrap());
    }
}

#[test]
fn daze_returns_an_island_and_both_basics_can_fund_resolution() {
    for (land, mana) in BASICS {
        let defs = definitions(mana);
        let input = setup(&[
            (SPELLS[0], A, Zone::Hand),
            (land, A, Zone::Battlefield),
            ("Daze", B, Zone::Hand),
            ("Island", B, Zone::Battlefield),
            ("Mountain", B, Zone::Battlefield),
            (land, A, Zone::Battlefield),
        ]);
        let mut g = Game::with_turns(&defs, &input).unwrap();
        let mut ds = Vec::new();
        act(
            &mut g,
            &mut ds,
            A,
            Action::PayWithManaAbilities {
                action: Box::new(Action::Cast {
                    spell: Id(1),
                    target: Target::Player(B),
                    payment: payment(mana),
                }),
                abilities: vec![ManaUse {
                    source: Id(2),
                    mana,
                }],
            },
        );
        let spell = g.observe(A).stack[0].object;
        act(&mut g, &mut ds, A, Action::Pass);
        assert_eq!(
            g.cast_prompt(B, Id(3)).unwrap().alternative,
            Some(AlternativePrompt::ReturnLand {
                candidates: vec![Id(4)]
            })
        );
        let daze = |land| Action::CastAlternative {
            spell: Id(3),
            target: Target::Object(spell),
            alternative: AlternativePayment::ReturnLand { land },
        };
        reject(&mut g, B, daze(Id(5)));
        act(&mut g, &mut ds, B, daze(Id(4)));
        let returned = g.observe(B).state.own_hand[0].id;
        assert_ne!(returned, Id(4));
        assert!(!g.observe(A).characteristics.contains_key(&returned));
        pass_pair(&mut g, &mut ds);
        let Some(ResolutionPrompt::PayMana {
            actor,
            mana_sources,
            ..
        }) = g.resolution_prompt(A).unwrap()
        else {
            panic!("Daze should offer the spell's controller payment");
        };
        assert_eq!(actor, A);
        assert_eq!(
            mana_sources
                .iter()
                .map(|p| (p.source, p.choices.clone()))
                .collect::<Vec<_>>(),
            [(Id(6), vec![mana])]
        );
        reject(
            &mut g,
            A,
            Action::TapLand {
                source: Id(6),
                mana,
            },
        );
        let fund = |mana| Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(6),
                mana,
            },
        };
        reject(&mut g, A, fund(Mana::Colorless));
        let before = g.observe(A);
        act(&mut g, &mut ds, A, fund(mana));
        let funded = g.observe(A);
        assert_eq!(funded.stack, before.stack);
        assert_eq!(funded.state.priority, before.state.priority);
        assert_eq!(funded.mana, [payment(mana), [0; 6]]);
        assert!(object(&funded, Id(6)).tapped);
        assert!(g.resolution_prompt(A).unwrap().is_some());
        reject(&mut g, A, fund(mana));
        act(
            &mut g,
            &mut ds,
            A,
            Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: Some(payment(mana)),
                },
            },
        );
        assert_eq!(g.observe(A).mana, [[0; 6]; 2]);
        assert_eq!(g.observe(A).stack[0].object, spell);
        assert_eq!(g.observe(A).stack.len(), 1);
        pass_pair(&mut g, &mut ds);
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(g.observe(A).state.life, [20, 15]);
        verify_case(&format!("{land}-daze"), &defs, input, ds, &g, [20, 15]);
    }
}

#[test]
fn featured_fetches_offer_and_enter_the_exact_eligible_basic() {
    let defs = turn_scenario_definitions();
    for (fetch, candidates, choices) in [
        (
            "Bloodstained Mire",
            vec![Id(3)],
            vec![("Mountain", Id(3), Mana::Red)],
        ),
        (
            "Scalding Tarn",
            vec![Id(2), Id(3)],
            vec![
                ("Island", Id(2), Mana::Blue),
                ("Mountain", Id(3), Mana::Red),
            ],
        ),
    ] {
        for (land, chosen, mana) in choices {
            let input = setup(&[
                (fetch, A, Zone::Battlefield),
                ("Island", A, Zone::Library),
                ("Mountain", A, Zone::Library),
                ("Plains", A, Zone::Library),
            ]);
            let mut g = Game::with_turns_and_random(&defs, &input, &[0]).unwrap();
            let mut ds = Vec::new();
            act(&mut g, &mut ds, A, Action::ActivateFetch { source: Id(1) });
            assert_eq!(g.observe(B).state.life, [19, 20]);
            assert!(
                g.observe(B)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == fetch && o.zone == Zone::Graveyard)
            );
            pass_pair(&mut g, &mut ds);
            let Some(ResolutionPrompt::SearchLand { cards, .. }) = g.resolution_prompt(A).unwrap()
            else {
                panic!("fetch should request a private library choice");
            };
            assert_eq!(cards.iter().map(|o| o.id).collect::<Vec<_>>(), candidates);
            assert!(g.resolution_prompt(B).is_err());
            assert!(
                cards
                    .iter()
                    .all(|o| !g.observe(B).characteristics.contains_key(&o.id))
            );
            let search = |id| Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: Some(id) },
            };
            reject(&mut g, A, search(Id(4)));
            act(&mut g, &mut ds, A, search(chosen));
            let view = g.observe(A);
            assert_eq!(view.turn.unwrap().lands_played, 0);
            assert_eq!(view.state.library_sizes, [2, 0]);
            let entered = view
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Zone::Battlefield)
                .unwrap();
            assert_eq!(entered.card, land);
            assert_ne!(entered.id, chosen);
            assert!(!entered.tapped);
            assert_eq!(g.mana_prompt(A, entered.id).unwrap().choices, [mana]);
            verify_case(&format!("{fetch}-{land}"), &defs, input, ds, &g, [19, 20]);
        }
    }
}

#[test]
fn price_and_wasteland_distinguish_basic_status_from_land_subtypes() {
    let defs = turn_scenario_definitions();
    let input = setup(&[
        ("Wasteland", A, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
        ("Mountain", B, Zone::Battlefield),
        ("Volcanic Island", B, Zone::Battlefield),
        ("Mountain", A, Zone::Battlefield),
        ("Mountain", A, Zone::Battlefield),
        ("Price of Progress", A, Zone::Hand),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let mut ds = Vec::new();
    assert_eq!(
        g.activation_prompt(A, Id(1)).unwrap().targets,
        [Target::Object(Id(1)), Target::Object(Id(4))]
    );
    for id in [Id(2), Id(3)] {
        reject(
            &mut g,
            A,
            Action::ActivateLand {
                source: Id(1),
                target: Target::Object(id),
            },
        );
    }
    act(
        &mut g,
        &mut ds,
        A,
        Action::PayWithManaAbilities {
            action: Box::new(Action::CastSpell {
                spell: Id(7),
                payment: [0, 0, 0, 2, 0, 0],
            }),
            abilities: [Id(5), Id(6)]
                .map(|source| ManaUse {
                    source,
                    mana: Mana::Red,
                })
                .into(),
        },
    );
    pass_pair(&mut g, &mut ds);
    // Exactly one nonbasic each. Volcanic Island has both subtypes but is one
    // land, and neither actual basic adds to the damage.
    for seat in [A, B] {
        assert_eq!(g.observe(seat).state.life, [18, 18]);
    }
    verify_case("Price-and-Wasteland-basics", &defs, input, ds, &g, [18, 18]);
}

fn config(land: &str) -> Config {
    let deck = Deck {
        main: std::iter::once((land.into(), 44))
            .chain(SPELLS.map(|s| (s.into(), 4)))
            .collect(),
        ..Default::default()
    };
    serde_json::from_value(serde_json::json!({
        "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": 1},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 3, "max_decisions": 400, "work_per_decision": 10000
    }))
    .unwrap()
}

fn drive_human_seat(
    reference: &MatchRecording,
    definitions: &Definitions,
    human: Player,
    land: &str,
    mana: Mana,
) {
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session =
        Session::development(reference.config.clone(), definitions, controls).unwrap();
    let (mut plays, mut payments) = (0, 0);
    for event in &reference.events {
        match event {
            Event::Decision { actor, action } => {
                if *actor == human {
                    let frame = session.observe(human).unwrap();
                    session
                        .submit(frame.revision, human, Response::Match(action.clone()))
                        .unwrap();
                } else {
                    session.advance().unwrap();
                }
            }
            Event::Game(g) => {
                session.advance().unwrap();
                for (index, d) in g.case.decisions.iter().enumerate() {
                    let before = session.inspect().unwrap();
                    let frame = &before[d.actor.index()];
                    let other = &before[d.actor.opponent().index()];
                    assert!(frame.prompt.is_some() && other.prompt.is_none());
                    for seat in [A, B] {
                        let view = before[seat.index()].game.as_ref().unwrap();
                        assert_eq!(view, &g.checkpoints[index].observations[seat.index()]);
                        assert!(view.state.own_hand.iter().all(|o| {
                            !before[seat.opponent().index()]
                                .game
                                .as_ref()
                                .unwrap()
                                .characteristics
                                .contains_key(&o.id)
                        }));
                    }
                    if d.actor != human {
                        session.advance().unwrap();
                        continue;
                    }

                    let revision = frame.revision;
                    let response = Response::Game(d.action.clone());
                    let illegal = match &d.action {
                        Action::PlayLand { land } => {
                            plays += 1;
                            assert!(
                                matches!(&frame.prompt, Some(Prompt::Priority(p)) if p.lands.contains(land))
                            );
                            let hidden = other.game.as_ref().unwrap().state.own_hand[0].id;
                            Some(Action::PlayLand { land: hidden })
                        }
                        Action::TapLand {
                            source,
                            mana: chosen,
                        } => {
                            payments += 1;
                            assert_eq!(*chosen, mana);
                            assert!(
                                matches!(session.query(revision, human, Query::Mana(*source)).unwrap(), Prompt::Mana(p) if p.choices == [mana])
                            );
                            Some(Action::TapLand {
                                source: *source,
                                mana: Mana::Colorless,
                            })
                        }
                        Action::PayWithManaAbilities { action, abilities } => {
                            payments += 1;
                            assert!(abilities.iter().all(|a| a.mana == mana));
                            let query = Query::ManaPayment {
                                action: action.clone(),
                                abilities: abilities.clone(),
                            };
                            assert!(matches!(
                                session.query(revision, human, query.clone()).unwrap(),
                                Prompt::ManaPayment(_)
                            ));
                            assert!(
                                session
                                    .query(revision, human.opponent(), query.clone())
                                    .is_err()
                            );
                            assert!(session.query(revision - 1, human, query).is_err());
                            Some(Action::PayWithManaAbilities {
                                action: action.clone(),
                                abilities: vec![ManaUse {
                                    mana: Mana::Colorless,
                                    ..abilities[0]
                                }],
                            })
                        }
                        _ => None,
                    };
                    if let Some(illegal) = illegal {
                        assert!(
                            session
                                .submit(revision, human, Response::Game(illegal))
                                .is_err()
                        );
                        assert!(
                            session
                                .submit(revision, human.opponent(), response.clone())
                                .is_err()
                        );
                        assert_eq!(session.inspect().unwrap(), before);
                    }
                    session.submit(revision, human, response.clone()).unwrap();
                    let after = session.inspect().unwrap();
                    assert!(
                        session
                            .submit(revision, human, response)
                            .unwrap_err()
                            .contains("stale")
                    );
                    assert_eq!(session.inspect().unwrap(), after);
                }
                let finish = session.inspect().unwrap();
                for seat in [A, B] {
                    assert_eq!(
                        finish[seat.index()].game.as_ref().unwrap(),
                        &g.checkpoints.last().unwrap().observations[seat.index()]
                    );
                }
                session.advance().unwrap();
            }
        }
    }
    assert!(
        plays > 0 && payments > 0,
        "{human:?}: {plays} plays, {payments} payments"
    );
    session.advance().unwrap();
    let recording = session.into_recording().unwrap();
    matches::verify(&recording, definitions).unwrap();
    record(&format!("{land}-human-{human:?}"), &recording);
    let mut normalized = recording;
    assert_eq!(normalized.events.len(), reference.events.len());
    for (actual, expected) in normalized.events.iter_mut().zip(&reference.events) {
        if let (Event::Game(a), Event::Game(b)) = (actual, expected) {
            assert!(a.case.source.engine.contains("human/bot"));
            a.case.source = b.case.source.clone();
            a.case.name = b.case.name.clone();
        }
    }
    assert_eq!(&normalized, reference);
}

#[test]
fn bot_and_either_human_seat_share_land_and_mana_decisions_in_ordinary_replay() {
    for (land, mana) in BASICS {
        verify_match(land, mana);
    }
}

fn verify_match(land: &str, mana: Mana) {
    let defs = definitions(mana);
    let config = config(land);
    // The authored definitions never supply admission metadata.
    assert!(
        Session::new(
            config.clone(),
            &Catalog::default(),
            &defs,
            [Control::Human; 2]
        )
        .is_err()
    );
    let reference = matches::play_development(config, &defs).unwrap();
    matches::verify(&reference, &defs).unwrap();
    assert!(matches::verify_qualified(&reference, &defs, &Catalog::default()).is_err());
    for human in [A, B] {
        drive_human_seat(&reference, &defs, human, land, mana);
    }
    record(&format!("{land}-match"), &reference);
}
