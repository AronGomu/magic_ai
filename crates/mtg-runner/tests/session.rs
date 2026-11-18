use mtg_cards::{Catalog, turn_scenario_definitions};
use mtg_core::{
    ObjectId, Player,
    game::{Action, ResolutionChoice, ResolutionPrompt},
};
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
        Action::PayWithManaAbilities { action, abilities } => Some(Query::ManaPayment {
            action: action.clone(),
            abilities: abilities.clone(),
        }),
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

fn reject_private_library_choices(session: &mut Session<'_>, actor: Player, prompt: &Prompt) {
    let malformed = match prompt {
        Prompt::Resolution(ResolutionPrompt::HandToTop {
            candidates, count, ..
        }) => {
            assert!(*count > 0);
            vec![
                ResolutionChoice::Order { cards: vec![] },
                ResolutionChoice::Order {
                    cards: vec![ObjectId(u64::MAX); *count],
                },
                ResolutionChoice::Order {
                    cards: vec![candidates[0]; count + 1],
                },
            ]
        }
        Prompt::Resolution(ResolutionPrompt::OrderTop { cards, .. }) => {
            let mut foreign: Vec<_> = cards.iter().map(|card| card.id).collect();
            foreign[0] = ObjectId(u64::MAX);
            vec![
                ResolutionChoice::Order { cards: vec![] },
                ResolutionChoice::Order {
                    cards: vec![cards[0].id; cards.len() + 1],
                },
                ResolutionChoice::Order { cards: foreign },
                ResolutionChoice::Shuffle { shuffle: true },
            ]
        }
        Prompt::Resolution(ResolutionPrompt::Shuffle { .. }) => {
            vec![ResolutionChoice::Order { cards: vec![] }]
        }
        Prompt::Resolution(ResolutionPrompt::LookAtLibrary { .. }) => {
            vec![ResolutionChoice::Shuffle { shuffle: true }]
        }
        Prompt::Resolution(ResolutionPrompt::Surveil { cards, .. }) if !cards.is_empty() => {
            vec![ResolutionChoice::Surveil {
                graveyard: vec![cards[0].id],
                top: vec![cards[0].id],
            }]
        }
        Prompt::Resolution(ResolutionPrompt::Keep { cards, count, .. }) => {
            assert!(*count > 0);
            assert!(*count <= cards.len());
            let bottom: Vec<_> = cards[*count..].iter().map(|card| card.id).collect();
            let mut foreign: Vec<_> = cards[..*count].iter().map(|card| card.id).collect();
            foreign[0] = ObjectId(u64::MAX);
            vec![
                ResolutionChoice::Keep {
                    hand: vec![],
                    bottom: bottom.clone(),
                },
                ResolutionChoice::Keep {
                    hand: foreign,
                    bottom,
                },
                ResolutionChoice::Order {
                    cards: cards.iter().map(|card| card.id).collect(),
                },
            ]
        }
        _ => return,
    };
    let before = session.inspect().unwrap();
    let revision = before[actor.index()].revision;
    for action in std::iter::once(Action::Pass).chain(
        malformed
            .into_iter()
            .map(|choice| Action::Resolve { choice }),
    ) {
        assert!(
            session
                .submit(revision, actor, Response::Game(action))
                .is_err()
        );
        assert_eq!(session.inspect().unwrap(), before);
        assert!(session.recording().is_none());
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
                    let spectator = s.observe(decision.actor.opponent()).unwrap();
                    assert_eq!(
                        frame.game.as_ref(),
                        Some(&game.checkpoints[index].observations[decision.actor.index()])
                    );
                    assert!(frame.prompt.is_some());
                    assert!(spectator.prompt.is_none());
                    assert_eq!(
                        spectator.game.as_ref(),
                        Some(
                            &game.checkpoints[index].observations
                                [decision.actor.opponent().index()]
                        )
                    );
                    if let Some(p) = &game.checkpoints[index].resolution_prompt {
                        assert_eq!(frame.prompt.as_ref(), Some(&Prompt::Resolution(p.clone())));
                    }
                    if inspect {
                        s.inspect().unwrap();
                        assert_eq!(s.observe(decision.actor).unwrap(), frame);
                    }
                    if decision.actor == human {
                        if inspect {
                            reject_private_library_choices(
                                &mut s,
                                human,
                                frame.prompt.as_ref().unwrap(),
                            );
                        }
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
fn featured_private_library_choices_round_trip_for_each_human_seat() {
    let defs = turn_scenario_definitions();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.setup.seed = 7;
    let reference = matches::play_development(config, &defs).unwrap();
    for human in [Player::One, Player::Two] {
        let (ordinary, _, _, _) = drive(&reference, human, false);
        let (probed, _, _, _) = drive(&reference, human, true);
        let bytes = serde_json::to_vec(&probed).unwrap();
        assert_eq!(bytes, serde_json::to_vec(&ordinary).unwrap());
        let decoded = serde_json::from_slice(&bytes).unwrap();
        matches::verify(&decoded, &defs).unwrap();

        let mut counts = [0; 7];
        let mut upkeep_draws = 0;
        for event in &probed.events {
            if let Event::Game(game) = event {
                for (index, decision) in game.case.decisions.iter().enumerate() {
                    let checkpoint = &game.checkpoints[index];
                    let view = &checkpoint.observations[human.index()];
                    let after = &game.checkpoints[index + 1].observations[human.index()];
                    if after.stack.iter().any(|spell| {
                        spell.controller == human
                            && matches!(&spell.kind,
                            mtg_core::game::SpellKind::TriggeredAbility { source_card, .. }
                                if source_card == "Mishra's Bauble")
                    }) && view.stack.is_empty()
                    {
                        assert_eq!(
                            after.turn.as_ref().unwrap().step,
                            mtg_core::game::Step::Upkeep
                        );
                        upkeep_draws += 1;
                    }
                    if decision.actor != human {
                        continue;
                    }
                    match (&checkpoint.resolution_prompt, &decision.action) {
                        (
                            Some(ResolutionPrompt::HandToTop { .. }),
                            Action::Resolve {
                                choice: ResolutionChoice::Order { .. },
                            },
                        ) => counts[0] += 1,
                        (
                            Some(ResolutionPrompt::OrderTop { .. }),
                            Action::Resolve {
                                choice: ResolutionChoice::Order { .. },
                            },
                        ) => counts[1] += 1,
                        (
                            Some(ResolutionPrompt::Shuffle { .. }),
                            Action::Resolve {
                                choice: ResolutionChoice::Shuffle { shuffle: false },
                            },
                        ) => counts[2] += 1,
                        (
                            Some(ResolutionPrompt::LookAtLibrary { .. }),
                            Action::Resolve {
                                choice: ResolutionChoice::AcknowledgeLook,
                            },
                        ) => counts[3] += 1,
                        (
                            Some(ResolutionPrompt::Surveil { .. }),
                            Action::Resolve {
                                choice: ResolutionChoice::Surveil { .. },
                            },
                        ) if view.resolving.as_ref().is_some_and(|resolving| {
                            view.stack.iter().any(|spell| {
                                spell.object == resolving.object
                                    && matches!(&spell.kind,
                                    mtg_core::game::SpellKind::TriggeredAbility { source_card, .. }
                                        if source_card == "Dragon's Rage Channeler")
                            })
                        }) =>
                        {
                            counts[4] += 1
                        }
                        (_, Action::CastSpell { spell, .. })
                            if view.state.own_hand.iter().any(|card| {
                                card.id == *spell && card.card == "Mishra's Bauble"
                            }) =>
                        {
                            counts[5] += 1
                        }
                        (_, Action::ActivateArtifact { source, .. })
                            if view.state.public_objects.iter().any(|card| {
                                card.id == *source && card.card == "Mishra's Bauble"
                            }) =>
                        {
                            counts[6] += 1
                        }
                        _ => {}
                    }
                }
            }
        }
        eprintln!(
            "{human:?} witnesses (hand to top, order top, decline shuffle, look, surveil, Bauble cast, Bauble activate): {counts:?}; upkeep triggers: {upkeep_draws}"
        );
        assert!(counts.into_iter().all(|count| count > 0));
        assert!(upkeep_draws > 0);
    }
}

#[test]
fn featured_bounce_and_flow_choices_round_trip_for_each_human_seat() {
    let defs = turn_scenario_definitions();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.setup.seed = 17;
    let reference = matches::play_development(config, &defs).unwrap();
    let exports =
        [Player::One, Player::Two].map(|human| {
            let (probed, _, _, _) = drive(&reference, human, true);
            let bytes = serde_json::to_vec(&probed).unwrap();
            matches::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();

            let mut bounce = 0;
            let mut keep = 0;
            for event in &probed.events {
                let Event::Game(game) = event else { continue };
                for (checkpoint, decision) in game.checkpoints.iter().zip(&game.case.decisions) {
                    if decision.actor != human {
                        continue;
                    }
                    let view = &checkpoint.observations[human.index()];
                    let action = match &decision.action {
                        Action::PayWithManaAbilities { action, .. } => action.as_ref(),
                        action => action,
                    };
                    match action {
                        Action::Cast { spell, .. }
                            if view.state.own_hand.iter().any(|card| {
                                card.id == *spell && card.card == "Boomerang Basics"
                            }) =>
                        {
                            bounce += 1
                        }
                        Action::Resolve {
                            choice: ResolutionChoice::Keep { .. },
                        } if view.state.public_objects.iter().any(|card| {
                            card.zone == mtg_core::Zone::Stack && card.card == "Flow State"
                        }) =>
                        {
                            assert!(matches!(
                                checkpoint.resolution_prompt,
                                Some(ResolutionPrompt::Keep { .. })
                            ));
                            keep += 1;
                        }
                        _ => {}
                    }
                }
            }
            eprintln!(
                "{human:?} ordinary witnesses: {bounce} bounce casts, {keep} Flow State partitions"
            );
            assert!(bounce > 0 && keep > 0);
            bytes
        });
    assert_eq!(exports[0], exports[1]);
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
fn b01_seeded_case(seed: u64, first_chooser: Player) {
    let defs = turn_scenario_definitions();
    let mut covered = std::collections::BTreeSet::new();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.setup.seed = seed;
    config.setup.first_chooser = first_chooser;
    let reference = matches::play_development(config.clone(), &defs)
        .unwrap_or_else(|error| panic!("B01 seed {seed} chooser {first_chooser:?}: {error}"));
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
                let action = match &decision.action {
                    Action::PayWithManaAbilities { action, abilities } => {
                        if !abilities.is_empty() {
                            covered.insert("mana");
                        }
                        action
                    }
                    action => action,
                };
                if let Action::Resolve { choice } = action {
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
                let category = match action {
                    Action::Mulligan { .. } | Action::Bottom { .. } => "opening",
                    Action::TapLand { .. } | Action::TapForMana { .. } => "mana",
                    Action::Cast { .. }
                    | Action::CastAlternative { .. }
                    | Action::CastPaid { .. }
                    | Action::CastMode { .. }
                    | Action::CastReplicate { .. } => "targeted cast",
                    Action::CastSpell { .. } | Action::CastCreature { .. } => "cast",
                    Action::DeclareAttackers { attackers } if !attackers.is_empty() => "attack",
                    Action::DeclareAttacks { attacks } if !attacks.is_empty() => "attack",
                    Action::DeclareBlockers { blocks } if !blocks.is_empty() => "block",
                    Action::AssignCombatDamage { assignments } if !assignments.is_empty() => {
                        "combat damage"
                    }
                    Action::OrderTriggers { .. } | Action::ChooseTriggerTarget { .. } => "trigger",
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
fn b01_seed_7_one() {
    b01_seeded_case(7, Player::One);
}

#[test]
fn b01_seed_7_two() {
    b01_seeded_case(7, Player::Two);
}

#[test]
fn b01_seed_17_one() {
    b01_seeded_case(17, Player::One);
}

#[test]
fn b01_seed_17_two() {
    b01_seeded_case(17, Player::Two);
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
