use mtg_cards::turn_scenario_definitions;
use mtg_core::{Player, game::Progress};
use mtg_policy::{
    WorkBudget,
    match_play::{Action, Prompt, Rule},
};
use mtg_runner::matches::{self, Config, Event, Match, MatchRecording, Phase};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

fn config() -> Config {
    serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap()
}
fn recording() -> &'static MatchRecording {
    static RECORD: OnceLock<MatchRecording> = OnceLock::new();
    RECORD
        .get_or_init(|| matches::play_development(config(), &turn_scenario_definitions()).unwrap())
}

#[test]
fn seeded_matches_repeat_and_sideboard_from_observed_cards() {
    let defs = turn_scenario_definitions();
    let r = recording();
    matches::verify(r, &defs).unwrap();
    let repeated = matches::play_development(config(), &defs).unwrap();
    assert_eq!(
        serde_json::to_vec(r).unwrap(),
        serde_json::to_vec(&repeated).unwrap()
    );
    let mut m = Match::development(r.config.setup.clone(), &defs).unwrap();
    let mut chooser = r.config.setup.first_chooser;
    let mut games = 0;
    let mut seeds = BTreeSet::new();
    for event in &r.events {
        match event {
            Event::Decision {
                actor,
                action: Action::ChooseStarter { starter },
            } => {
                assert_eq!(*actor, chooser);
                assert_eq!(
                    *starter,
                    if r.config.plans[actor.index()].play_first {
                        *actor
                    } else {
                        actor.opponent()
                    }
                );
            }
            Event::Decision {
                actor,
                action: Action::Sideboard { main },
            } => {
                assert!(games > 0);
                assert!(m.observe(*actor).seen_opponent.contains("Forest"));
                assert_eq!(main["Grizzly Bears"], 4);
                assert_eq!(main["Forest"], 54);
            }
            Event::Game(game) => {
                let request = m.game_request().unwrap().unwrap();
                assert!(seeds.insert(request.seed));
                assert_eq!(request.number, games + 1);
                assert_eq!(
                    game.case.opening.as_ref().unwrap().decks,
                    request.opening.decks
                );
                if games > 0 {
                    assert_eq!(
                        request.opening.decks[0]
                            .iter()
                            .filter(|n| *n == "Grizzly Bears")
                            .count(),
                        4
                    );
                }
                if let Progress::Winner(winner) =
                    game.checkpoints.last().unwrap().observations[0].progress
                {
                    chooser = winner.opponent();
                }
                games += 1;
            }
        }
        match event {
            Event::Decision { actor, action } => m.act(*actor, action).unwrap(),
            Event::Game(game) => m.accept_game(game).unwrap(),
        }
    }
    assert_eq!(m.summary(), r.result);
    assert_eq!(r.result.wins[r.result.winner.unwrap().index()], 2);
    assert_eq!(r.result.games, games);
    assert!(matches!(m.phase(), Phase::Finished { .. }));
    assert!(m.prompt(Player::One).is_none() && m.prompt(Player::Two).is_none());
    let fresh = Match::development(r.config.setup.clone(), &defs).unwrap();
    assert_eq!(
        fresh.observe(Player::One).own_main,
        r.config.setup.decks[0].main
    );
}

#[test]
fn replay_rejects_tampered_seed_actions_order_results_and_limits() {
    let defs = turn_scenario_definitions();
    let r = recording();
    let mut changes = Vec::new();
    let mut bad = r.clone();
    bad.config.setup.seed ^= 1;
    changes.push(bad);
    let mut bad = r.clone();
    bad.match_source_hash.clear();
    changes.push(bad);
    let mut bad = r.clone();
    bad.engine_source_hash.clear();
    assert_eq!(
        matches::verify(&bad, &defs).unwrap_err(),
        "incompatible match recording"
    );
    let mut bad = r.clone();
    bad.result.wins = [0, 0];
    changes.push(bad);
    let mut bad = r.clone();
    bad.events.pop();
    changes.push(bad);
    let mut bad = r.clone();
    bad.events.push(r.events[0].clone());
    changes.push(bad);
    let mut bad = r.clone();
    bad.config.max_decisions = 1;
    changes.push(bad);
    let mut bad = r.clone();
    bad.config.max_games = 1;
    changes.push(bad);
    let mut bad = r.clone();
    if let Event::Decision { actor, .. } = &mut bad.events[0] {
        *actor = actor.opponent();
    }
    changes.push(bad);
    let mut bad = r.clone();
    let games: Vec<usize> = bad
        .events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| matches!(e, Event::Game(_)).then_some(i))
        .collect();
    bad.events.swap(games[0], games[1]);
    changes.push(bad);
    let mut bad = r.clone();
    for event in &mut bad.events {
        if let Event::Decision {
            action: Action::Sideboard { main },
            ..
        } = event
        {
            main.insert("Lightning Bolt".into(), 1);
            break;
        }
    }
    changes.push(bad);
    for (i, bad) in changes.iter().enumerate() {
        assert!(
            matches::verify(bad, &defs).is_err(),
            "accepted corruption {i}"
        );
    }
}

#[test]
fn only_visible_opponent_cards_reach_match_policy_and_failed_accept_is_atomic() {
    let defs = turn_scenario_definitions();
    let r = recording();
    let mut m = Match::development(r.config.setup.clone(), &defs).unwrap();
    let mut other_setup = r.config.setup.clone();
    other_setup.decks[1].sideboard = [("Island".into(), 4)].into();
    other_setup.decks[1].main.insert("Forest".into(), 55);
    other_setup.decks[1].main.insert("Island".into(), 1);
    let other = Match::development(other_setup, &defs).unwrap();
    assert_eq!(m.observe(Player::One), other.observe(Player::One));
    let Event::Decision { actor, action } = &r.events[0] else {
        panic!()
    };
    m.act(*actor, action).unwrap();
    let Event::Game(game) = &r.events[1] else {
        panic!()
    };
    let before = serde_json::to_value(m.inspector()).unwrap();
    let mut bad = game.clone();
    bad.case.opening.as_mut().unwrap().starting_player = actor.opponent();
    assert!(m.accept_game(&bad).is_err());
    assert_eq!(serde_json::to_value(m.inspector()).unwrap(), before);
    m.accept_game(game).unwrap();
    for actor in [Player::One, Player::Two] {
        let permitted: BTreeSet<String> = game
            .checkpoints
            .iter()
            .flat_map(|c| &c.observations[actor.index()].state.public_objects)
            .filter(|o| o.owner == actor.opponent())
            .map(|o| o.card.clone())
            .collect();
        assert_eq!(m.observe(actor).seen_opponent, permitted);
    }
    let before = serde_json::to_value(m.inspector()).unwrap();
    assert!(m.accept_game(game).is_err());
    assert_eq!(serde_json::to_value(m.inspector()).unwrap(), before);
}

#[test]
fn sideboard_policy_respects_observations_budget_and_registered_baseline() {
    let defs = turn_scenario_definitions();
    let c = config();
    let m = Match::development(c.setup.clone(), &defs).unwrap();
    let mut v = m.observe(Player::One);
    let prompt = Prompt::Sideboard { actor: Player::One };
    let choose = |v: &mtg_policy::match_play::View| {
        c.plans[0]
            .choose(v, &prompt, &mut WorkBudget { remaining: 10000 })
            .unwrap()
    };
    assert_eq!(
        choose(&v),
        Action::Sideboard {
            main: v.registered_main.clone()
        }
    );
    v.seen_opponent.insert("Forest".into());
    let action = choose(&v);
    let Action::Sideboard { main } = &action else {
        panic!()
    };
    assert_eq!(main["Grizzly Bears"], 4);
    v.own_main = main.clone();
    assert_eq!(choose(&v), action);
    assert!(
        c.plans[0]
            .choose(&v, &prompt, &mut WorkBudget { remaining: 1 })
            .is_err()
    );
    assert!(
        c.plans[0]
            .choose(
                &v,
                &Prompt::Sideboard { actor: Player::Two },
                &mut WorkBudget { remaining: 10000 }
            )
            .is_err()
    );
    let mut plan = c.plans[0].clone();
    plan.rules[0].bring_in.insert("Grizzly Bears".into(), 3);
    assert!(
        plan.choose(&v, &prompt, &mut WorkBudget { remaining: 10000 })
            .is_err()
    );
}

#[test]
fn exhausted_budgets_are_errors_without_match_results() {
    let defs = turn_scenario_definitions();
    let mut c = config();
    c.max_games = 1;
    assert!(
        matches::play_development(c, &defs)
            .unwrap_err()
            .contains("no match result")
    );
    let mut c = config();
    c.max_decisions = 1;
    assert!(matches::play_development(c, &defs).is_err());
    let mut c = config();
    c.work_per_decision = 1;
    assert!(matches::play_development(c, &defs).is_err());
}

#[test]
fn full_featured_deck_has_development_definitions_but_unknown_cards_are_rejected() {
    let deck = mtg_cards::Deck::parse(include_str!("../../../docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks/legacy-izzet-delver.txt")).unwrap();
    assert_eq!(deck.sideboard.values().sum::<u32>(), 15);
    let mut c = config();
    c.setup.decks = [deck.clone(), deck];
    let defs = turn_scenario_definitions();
    assert!(Match::development(c.setup.clone(), &defs).is_ok());
    c.setup.decks[0].sideboard.remove("Karakas");
    c.setup.decks[0]
        .sideboard
        .insert("Unsupported test card".into(), 1);
    let error = Match::development(c.setup, &defs)
        .err()
        .expect("unknown card rejected");
    assert!(error.contains("no supported game definition"), "{error}");
}

#[test]
fn featured_match_sideboards_privately_from_public_evidence_and_preserves_the_pool() {
    let c: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    let deck = mtg_cards::Deck::parse(include_str!("../../../docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks/legacy-izzet-delver.txt")).unwrap();
    assert_eq!(c.setup.decks, [deck.clone(), deck]);
    let defs = turn_scenario_definitions();
    let record = matches::play_development(c.clone(), &defs).unwrap();
    matches::verify(&record, &defs).unwrap();
    let mut m = Match::development(c.setup.clone(), &defs).unwrap();
    let mut exchanges = 0;
    let mut games = 0;
    for event in &record.events {
        match event {
            Event::Decision { actor, action } => {
                let view = m.observe(*actor);
                let opponent_before = m.observe(actor.opponent());
                let expected = c.plans[actor.index()]
                    .choose(
                        &view,
                        &m.prompt(*actor).unwrap(),
                        &mut WorkBudget {
                            remaining: c.work_per_decision,
                        },
                    )
                    .unwrap();
                assert_eq!(*action, expected);
                if let Action::Sideboard { main } = action {
                    assert!(games > 0);
                    let rule = &c.plans[actor.index()].rules[0];
                    assert!(!rule.when_seen_any.is_disjoint(&view.seen_opponent));
                    assert_eq!(main.values().sum::<u32>(), 60);
                    assert_eq!(main["Pyroblast"], 2);
                    assert_eq!(main["Gilded Drake"], 1);
                    assert_eq!(main["Consign to Memory"], 2);
                    assert!(!main.contains_key("Force of Will"));
                    let partition = c.setup.decks[actor.index()]
                        .sideboarded(main.clone())
                        .unwrap();
                    assert_eq!(partition.sideboard.values().sum::<u32>(), 15);
                    exchanges += 1;
                }
                m.act(*actor, action).unwrap();
                // The first submission cannot expose the proposed identities.
                if matches!(m.phase(), Phase::Sideboarding { .. }) {
                    assert_eq!(m.observe(actor.opponent()), opponent_before);
                }
            }
            Event::Game(game) => {
                let request = m.game_request().unwrap().unwrap();
                assert_eq!(
                    request.opening.decks,
                    game.case.opening.as_ref().unwrap().decks
                );
                m.accept_game(game).unwrap();
                games += 1;
            }
        }
    }
    assert_eq!(games, record.result.games);
    assert_eq!(exchanges, 2 * (games - 1));
    assert!(games >= 2);
    assert_eq!(m.summary(), record.result);
}

#[test]
fn featured_alternate_sideboard_replays_every_card_omitted_by_the_stock_plan() {
    let defs = turn_scenario_definitions();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.setup.seed = 7;
    config.setup.first_chooser = Player::One;

    let bring_in = BTreeMap::from([
        ("Force of Negation".into(), 1),
        ("Karakas".into(), 1),
        ("Price of Progress".into(), 2),
        ("Pyrokinesis".into(), 1),
        ("Torpor Orb".into(), 1),
    ]);
    for (plan, deck) in config.plans.iter_mut().zip(&config.setup.decks) {
        let omitted: BTreeMap<_, _> = deck
            .sideboard
            .iter()
            .filter(|(name, _)| {
                !plan
                    .rules
                    .iter()
                    .any(|rule| rule.bring_in.contains_key(*name))
            })
            .map(|(name, copies)| (name.clone(), *copies))
            .collect();
        assert_eq!(omitted, bring_in);
        plan.play_first = false;
        plan.rules = vec![Rule {
            when_seen_any: BTreeSet::new(),
            bring_in: bring_in.clone(),
            take_out: BTreeMap::from([("Force of Will".into(), 4), ("Daze".into(), 2)]),
        }];
    }

    let record = matches::play_development(config, &defs).unwrap();
    matches::verify(&record, &defs).unwrap();
    assert!(record.result.winner.is_some());
    let mut games = 0;
    for event in &record.events {
        if let Event::Game(game) = event {
            let opening = game.case.opening.as_ref().unwrap();
            if games == 0 {
                assert_eq!(opening.starting_player, Player::Two);
            }
            for (seat, deck) in opening.decks.iter().enumerate() {
                assert_eq!(deck.len(), 60);
                for (name, copies) in &bring_in {
                    let registered = &record.config.setup.decks[seat].main;
                    let expected = registered.get(name).copied().unwrap_or(0)
                        + if games == 0 { 0 } else { *copies };
                    assert_eq!(
                        deck.iter().filter(|card| *card == name).count(),
                        expected as usize
                    );
                }
            }
            games += 1;
        }
    }
    assert!(games >= 2);
}

#[test]
fn cli_verifies_success_and_does_not_publish_a_technical_failure() {
    use std::{fs, process::Command};
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let dir = Temp(std::env::temp_dir().join(format!("magic-match-cli-{}", std::process::id())));
    fs::create_dir(&dir.0).unwrap();
    let input = dir.0.join("input.json");
    let output = dir.0.join("recording.json");
    fs::write(&input, serde_json::to_vec(&config()).unwrap()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_mtg-runner"))
        .arg("controlled-match")
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let verified = Command::new(env!("CARGO_BIN_EXE_mtg-runner"))
        .arg("match-verify")
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        verified.status.success(),
        "{}",
        String::from_utf8_lossy(&verified.stderr)
    );
    let r: MatchRecording = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    assert_eq!(&r, recording());

    // Transparent gzip verification for match-verify and rules-verify.
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;
    let gz_match = dir.0.join("recording.json.gz");
    {
        let mut enc = GzEncoder::new(fs::File::create(&gz_match).unwrap(), Compression::fast());
        enc.write_all(&fs::read(&output).unwrap()).unwrap();
        enc.finish().unwrap();
    }
    let verified_gz = Command::new(env!("CARGO_BIN_EXE_mtg-runner"))
        .arg("match-verify")
        .arg(&gz_match)
        .output()
        .unwrap();
    assert!(
        verified_gz.status.success(),
        "{}",
        String::from_utf8_lossy(&verified_gz.stderr)
    );
    let first_game = r
        .events
        .iter()
        .find_map(|e| match e {
            Event::Game(g) => Some(g.as_ref()),
            _ => None,
        })
        .unwrap();
    let gz_game = dir.0.join("game.json.gz");
    {
        let mut enc = GzEncoder::new(fs::File::create(&gz_game).unwrap(), Compression::fast());
        serde_json::to_writer(&mut enc, first_game).unwrap();
        enc.finish().unwrap();
    }
    let verified_game_gz = Command::new(env!("CARGO_BIN_EXE_mtg-runner"))
        .arg("rules-verify")
        .arg(&gz_game)
        .output()
        .unwrap();
    assert!(
        verified_game_gz.status.success(),
        "{}",
        String::from_utf8_lossy(&verified_game_gz.stderr)
    );
    let mut c = config();
    c.max_decisions = 1;
    fs::write(&input, serde_json::to_vec(&c).unwrap()).unwrap();
    let failed_output = dir.0.join("failed.json");
    let failed = Command::new(env!("CARGO_BIN_EXE_mtg-runner"))
        .arg("controlled-match")
        .arg(&input)
        .arg(&failed_output)
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert!(!failed_output.exists());
}

#[test]
fn qualified_replay_rechecks_unused_sideboard_card() {
    use mtg_cards::{Card, Catalog, Implementation};

    let mut config = config();
    config.setup.decks[1].sideboard.insert("Island".into(), 1);
    let catalog = Catalog {
        cards: config
            .setup
            .decks
            .iter()
            .flat_map(|deck| deck.main.keys().chain(deck.sideboard.keys()))
            .map(|name| {
                (
                    name.clone(),
                    Card {
                        oracle_id: Some(format!("test:{name}")),
                        legacy_legal: Some(true),
                        copy_limit: (!matches!(name.as_str(), "Forest" | "Island")).then_some(4),
                        implementation: Implementation::Validated,
                    },
                )
            })
            .collect(),
    };

    let definitions = turn_scenario_definitions();
    let record = matches::play_development(config, &definitions).unwrap();
    matches::verify_qualified(&record, &definitions, &catalog).unwrap();

    let mut unqualified = catalog;
    unqualified.cards.get_mut("Island").unwrap().implementation = Implementation::Implemented;
    let error = matches::verify_qualified(&record, &definitions, &unqualified).unwrap_err();
    assert!(
        error.contains("Island: implementation is not validated"),
        "{error}"
    );
    matches::verify(&record, &definitions).unwrap();
}
