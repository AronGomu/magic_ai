use mtg_cards::{Catalog, turn_scenario_definitions};
use mtg_core::{ObjectId, Player, game::Action};
use mtg_runner::{
    matches::{self, Config, Event, MatchRecording},
    session::{Control, Prompt, Query, Response, Session, Status},
};
use std::sync::OnceLock;

fn config() -> Config {
    serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap()
}
fn reference(featured: bool) -> &'static MatchRecording {
    static SIMPLE: OnceLock<MatchRecording> = OnceLock::new();
    static FEATURED: OnceLock<MatchRecording> = OnceLock::new();
    (if featured { &FEATURED } else { &SIMPLE }).get_or_init(|| {
        let config = if featured {
            serde_json::from_str(include_str!(
                "../../../fixtures/matches/featured-izzet-mirror.json"
            ))
            .unwrap()
        } else {
            config()
        };
        matches::play_development(config, &turn_scenario_definitions()).unwrap()
    })
}
fn query_for(action: &Action) -> Option<Query> {
    match action {
        Action::TapLand { source, .. } | Action::TapForMana { source } => {
            Some(Query::Mana(*source))
        }
        Action::Cast { spell, .. }
        | Action::CastAlternative { spell, .. }
        | Action::CastReplicate { spell, .. } => Some(Query::TargetedCast(*spell)),
        Action::CastCreature { spell, .. } => Some(Query::CreatureCast(*spell)),
        Action::CastSpell { spell, .. } => Some(Query::SpellCast(*spell)),
        Action::CastMode { spell, mode, .. } => Some(Query::ModeCast {
            spell: *spell,
            mode: *mode,
        }),
        Action::CastDividedDamage { spell, .. } => Some(Query::DividedDamage(*spell)),
        Action::GainClassLevel { source, .. } => Some(Query::ClassLevel(*source)),
        Action::Equip { source, .. } => Some(Query::Equip(*source)),
        Action::ActivateArtifact { source, .. } => Some(Query::ArtifactActivation(*source)),
        Action::ActivateSacrifice { source, .. } => Some(Query::SacrificeActivation(*source)),
        Action::ActivateLand { source, .. } => Some(Query::Activation(*source)),
        _ => None,
    }
}

fn drive(
    reference: &MatchRecording,
    human: Player,
    inspect: bool,
) -> (MatchRecording, usize, usize, usize) {
    let defs = turn_scenario_definitions();
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut s = Session::development(reference.config.clone(), &defs, controls).unwrap();
    let mut choices = 0;
    let mut mulligans = 0;
    let mut queries = 0;
    for event in &reference.events {
        match event {
            Event::Decision { actor, action } => {
                let frame = s.observe(*actor).unwrap();
                assert!(matches!(frame.prompt, Some(Prompt::Match(_))));
                assert!(s.observe(actor.opponent()).unwrap().prompt.is_none());
                if *actor == human {
                    s.submit(frame.revision, *actor, Response::Match(action.clone()))
                        .unwrap();
                    choices += 1;
                } else {
                    s.advance().unwrap();
                }
            }
            Event::Game(game) => {
                assert_eq!(s.status(), Status::Transition);
                s.advance().unwrap();
                for (index, decision) in game.case.decisions.iter().enumerate() {
                    let frame = s.observe(decision.actor).unwrap();
                    assert_eq!(
                        frame.game.as_ref(),
                        Some(&game.checkpoints[index].observations[decision.actor.index()])
                    );
                    assert!(frame.prompt.is_some());
                    assert!(
                        s.observe(decision.actor.opponent())
                            .unwrap()
                            .prompt
                            .is_none()
                    );
                    if inspect {
                        s.inspect().unwrap();
                        assert_eq!(s.observe(decision.actor).unwrap(), frame);
                    }
                    if decision.actor == human {
                        if matches!(decision.action, Action::Mulligan { take: true }) {
                            mulligans += 1;
                        }
                        if let Some(query) = query_for(&decision.action) {
                            s.query(frame.revision, human, query).unwrap();
                            queries += 1;
                            assert_eq!(s.observe(human).unwrap(), frame);
                        }
                        let before = s.inspect().unwrap();
                        assert!(
                            s.submit(
                                frame.revision,
                                human.opponent(),
                                Response::Game(decision.action.clone())
                            )
                            .is_err()
                        );
                        assert!(
                            s.submit(
                                frame.revision,
                                human,
                                Response::Match(mtg_policy::match_play::Action::ChooseStarter {
                                    starter: human
                                })
                            )
                            .is_err()
                        );
                        assert_eq!(s.inspect().unwrap(), before);
                        s.submit(
                            frame.revision,
                            human,
                            Response::Game(decision.action.clone()),
                        )
                        .unwrap();
                        let after = s.inspect().unwrap();
                        assert!(
                            s.submit(
                                frame.revision,
                                human,
                                Response::Game(decision.action.clone())
                            )
                            .is_err()
                        );
                        assert_eq!(s.inspect().unwrap(), after);
                        choices += 1;
                    } else {
                        s.advance().unwrap();
                    }
                    assert_eq!(
                        s.observe(decision.actor).unwrap().game.as_ref(),
                        Some(&game.checkpoints[index + 1].observations[decision.actor.index()])
                    );
                }
                assert_eq!(s.status(), Status::Transition);
                s.advance().unwrap();
            }
        }
    }
    assert_eq!(s.status(), Status::Transition);
    s.advance().unwrap();
    assert_eq!(s.status(), Status::Finished(reference.result.clone()));
    let frame = s.inspect().unwrap();
    s.advance().unwrap();
    assert_eq!(frame, s.inspect().unwrap());
    let recording = s.into_recording().unwrap();
    matches::verify(&recording, &defs).unwrap();
    // Human provenance is honest; every actual choice, checkpoint and seed is equal.
    let mut normalized = recording.clone();
    for (actual, expected) in normalized.events.iter_mut().zip(&reference.events) {
        if let (Event::Game(a), Event::Game(b)) = (actual, expected) {
            assert!(a.case.source.engine.contains("human/bot"));
            a.case.source = b.case.source.clone();
            a.case.name = b.case.name.clone();
        }
    }
    assert_eq!(&normalized, reference);
    if let Some(output) = std::env::var_os("MAGIC_SESSION_ARTIFACTS") {
        use std::io::Write;
        let output = std::path::PathBuf::from(output);
        let output = if output.is_absolute() {
            output
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(output)
        };
        std::fs::create_dir_all(&output).unwrap();
        let label = format!(
            "{}-seed-{}-chooser-{:?}-{human:?}-inspection-{inspect}",
            if reference.config.setup.decks[0].main.contains_key("Forest") {
                "controlled"
            } else {
                "featured"
            },
            reference.config.setup.seed,
            reference.config.setup.first_chooser
        );
        let bytes = serde_json::to_vec(&recording).unwrap();
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join(format!("{label}.json")))
            .unwrap()
            .write_all(&bytes)
            .unwrap();
        let receipt = serde_json::json!({"human": human, "inspection": inspect,
            "human_responses": choices, "human_mulligans": mulligans, "staged_queries": queries,
            "recording": format!("{label}.json"), "games": recording.result.games,
            "stimulus": "Recorded legal actions submitted through the human interface; not manual UI acceptance"});
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join(format!("{label}-receipt.json")))
            .unwrap()
            .write_all(&serde_json::to_vec_pretty(&receipt).unwrap())
            .unwrap();
    }
    (recording, choices, mulligans, queries)
}

#[test]
fn both_human_seats_finish_matches_with_mulligans_sideboarding_and_identical_bot_choices() {
    for human in [Player::One, Player::Two] {
        let (_, choices, mulligans, queries) = drive(reference(false), human, true);
        assert!(choices > 20 && mulligans > 0 && queries > 0);
    }
}

#[test]
fn featured_human_match_preserves_staged_choices_and_inspection_cannot_change_bot_play() {
    let (inspected, choices, _, queries) = drive(reference(true), Player::One, true);
    let (ordinary, _, _, _) = drive(reference(true), Player::One, false);
    assert!(choices > 100 && queries > 20);
    assert_eq!(inspected, ordinary);
}

#[test]
fn human_waits_and_invalid_actions_queries_and_revisions_are_atomic() {
    let defs = turn_scenario_definitions();
    assert!(Session::new(config(), &Catalog::default(), &defs, [Control::Human; 2]).is_err());
    let mut s = Session::development(config(), &defs, [Control::Human; 2]).unwrap();
    let before = s.inspect().unwrap();
    s.advance().unwrap();
    assert_eq!(before, s.inspect().unwrap());
    assert!(
        s.submit(0, Player::One, Response::Game(Action::Pass))
            .is_err()
    );
    assert!(
        s.submit(
            1,
            Player::One,
            Response::Match(mtg_policy::match_play::Action::ChooseStarter {
                starter: Player::One
            })
        )
        .is_err()
    );
    assert_eq!(before, s.inspect().unwrap());
    s.submit(
        0,
        Player::One,
        Response::Match(mtg_policy::match_play::Action::ChooseStarter {
            starter: Player::One,
        }),
    )
    .unwrap();
    s.advance().unwrap();
    let before = s.inspect().unwrap();
    let revision = before[0].revision;
    assert!(
        s.query(revision, Player::One, Query::Mana(ObjectId(0)))
            .is_err()
    );
    assert!(
        s.submit(
            revision,
            Player::One,
            Response::Game(Action::Bottom { cards: vec![] })
        )
        .is_err()
    );
    assert_eq!(before, s.inspect().unwrap());
    s.submit(
        revision,
        Player::One,
        Response::Game(Action::Mulligan { take: true }),
    )
    .unwrap();
    assert!(s.recording().is_none());
}

#[test]
fn deterministic_limits_latch_technical_failures_without_a_match_recording() {
    let defs = turn_scenario_definitions();
    for mode in 0..3 {
        let mut config = config();
        match mode {
            0 => config.max_decisions = 1,
            1 => config.work_per_decision = 1,
            _ => config.max_games = 1,
        }
        let mut s = Session::development(config, &defs, [Control::Bot; 2]).unwrap();
        let error = loop {
            if let Err(error) = s.advance() {
                break error;
            }
        };
        assert_eq!(s.status(), Status::Failed(error.clone()));
        assert!(s.recording().is_none());
        let before = s.inspect().unwrap();
        assert_eq!(s.advance().unwrap_err(), error);
        assert_eq!(before, s.inspect().unwrap());
    }
}

/// B01 release gate: every run is a complete ordinary match, with independent
/// seeded re-execution and both human seats driven through the public API.
#[test]
fn b01_seeded_paired_seats_reexecute_complete_featured_matches() {
    let defs = turn_scenario_definitions();
    let mut covered = std::collections::BTreeSet::new();
    for seed in [7, 17] {
        for first_chooser in [Player::One, Player::Two] {
            let mut config: Config = serde_json::from_str(include_str!(
                "../../../fixtures/matches/featured-izzet-mirror.json"
            ))
            .unwrap();
            config.setup.seed = seed;
            config.setup.first_chooser = first_chooser;
            let reference =
                matches::play_development(config.clone(), &defs).unwrap_or_else(|error| {
                    panic!("B01 seed {seed} chooser {first_chooser:?}: {error}")
                });
            matches::verify(&reference, &defs).unwrap();
            if let Some(output) = std::env::var_os("MAGIC_SESSION_ARTIFACTS") {
                use std::io::Write;
                let output = std::path::PathBuf::from(output);
                assert!(
                    output.is_absolute(),
                    "B01 evidence path must be absolute and fresh"
                );
                std::fs::create_dir_all(&output).unwrap();
                let file = output.join(format!(
                    "b01-seed-{seed}-chooser-{first_chooser:?}-headless.json"
                ));
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(file)
                    .unwrap()
                    .write_all(&serde_json::to_vec(&reference).unwrap())
                    .unwrap();
            }
            for event in &reference.events {
                if let Event::Game(game) = event {
                    for decision in &game.case.decisions {
                        if let Action::Resolve { choice } = &decision.action {
                            use mtg_core::game::ResolutionChoice;
                            let detail = match choice {
                                ResolutionChoice::SearchLand { .. } => Some("search resolution"),
                                ResolutionChoice::Surveil { .. } => Some("surveil resolution"),
                                ResolutionChoice::Keep { .. } => Some("keep resolution"),
                                ResolutionChoice::Order { .. } => Some("order resolution"),
                                _ => None,
                            };
                            if let Some(detail) = detail {
                                covered.insert(detail);
                            }
                        }
                        let category = match &decision.action {
                            Action::Mulligan { .. } | Action::Bottom { .. } => "opening",
                            Action::TapLand { .. } | Action::TapForMana { .. } => "mana",
                            Action::Cast { .. }
                            | Action::CastAlternative { .. }
                            | Action::CastPaid { .. }
                            | Action::CastMode { .. }
                            | Action::CastReplicate { .. } => "targeted cast",
                            Action::CastSpell { .. } | Action::CastCreature { .. } => "cast",
                            Action::DeclareAttackers { attackers } if !attackers.is_empty() => {
                                "attack"
                            }
                            Action::DeclareBlockers { blocks } if !blocks.is_empty() => "block",
                            Action::AssignCombatDamage { assignments }
                                if !assignments.is_empty() =>
                            {
                                "combat damage"
                            }
                            Action::OrderTriggers { .. } | Action::ChooseTriggerTarget { .. } => {
                                "trigger"
                            }
                            Action::Resolve { .. } => "resolution",
                            Action::ActivateFetch { .. } => "fetch",
                            _ => continue,
                        };
                        covered.insert(category);
                    }
                }
            }
            assert!(reference.result.winner.is_some());
            assert!(reference.result.games >= 2);
            assert_eq!(
                serde_json::to_vec(&reference).unwrap(),
                serde_json::to_vec(&matches::play_development(config, &defs).unwrap()).unwrap()
            );
            assert!(reference.events.iter().any(|event| matches!(
                event,
                Event::Decision {
                    action: mtg_policy::match_play::Action::Sideboard { .. },
                    ..
                }
            )));
            for human in [Player::One, Player::Two] {
                // Existing helper verifies every checkpoint, legal staged query,
                // private prompt boundary, stale input and completed replay.
                let (ordinary, _, _, _) = drive(&reference, human, false);
                let (inspected, _, _, _) = drive(&reference, human, true);
                assert_eq!(ordinary, inspected);
            }
        }
    }
    for category in [
        "opening",
        "mana",
        "targeted cast",
        "cast",
        "attack",
        "block",
        "combat damage",
        "trigger",
        "resolution",
        "fetch",
        "search resolution",
        "surveil resolution",
        "keep resolution",
        "order resolution",
    ] {
        assert!(
            covered.contains(category),
            "B01 missing actual fixture decision coverage: {category}"
        );
    }
}

#[test]
fn b01_featured_work_exhaustion_is_a_latched_incident_without_a_result() {
    let defs = turn_scenario_definitions();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.work_per_decision = 1;
    let mut session = Session::development(config, &defs, [Control::Bot; 2]).unwrap();
    session.advance().unwrap(); // starter
    session.advance().unwrap(); // seeded opening
    let before = session.inspect().unwrap();
    let error = session.advance().unwrap_err();
    assert!(error.contains("policy work budget exhausted"));
    assert_eq!(session.status(), Status::Failed(error.clone()));
    assert!(session.recording().is_none());
    let after = session.inspect().unwrap();
    for (old, new) in before.iter().zip(&after) {
        assert_eq!(old.revision, new.revision);
        assert_eq!(old.game, new.game);
        assert_eq!(old.match_view, new.match_view);
    }
    assert_eq!(session.advance().unwrap_err(), error);
    assert_eq!(session.inspect().unwrap(), after);
}
