use super::*;
use crate::{live::State, selection::Registration};
use std::time::{Duration, Instant};

#[test]
fn results_distinguish_the_winner_missing_outcome_and_stopped_sessions() {
    for winner in [None, Some(Player::One), Some(Player::Two)] {
        let mut u = frames::update(Case::Terminal, Player::Two);
        let frame = u.frame.as_mut().unwrap();
        let Status::Finished(ref mut s) = frame.status else {
            unreachable!()
        };
        s.winner = winner;
        s.wins = match winner {
            None => [1, 1],
            Some(Player::One) => [2, 1],
            Some(Player::Two) => [1, 2],
        };
        s.draws = 3;
        s.games = 3 + s.wins.iter().copied().map(u32::from).sum::<u32>();
        frame.match_view.wins = s.wins;
        frame.match_view.draws = s.draws;
        frame.match_view.completed_games = s.games;
        let (mut h, rx) = open(u, Player::Two);
        if let Some(player) = winner {
            h.get_by_label(&format!("Player {} wins", player.index() + 1));
            h.get_by_label_contains("Draws 3    Games 6");
            if player == Player::Two {
                capture(&mut h, "result-draws");
            }
        } else {
            h.get_by_label("No winner recorded");
            assert!(h.query_by_label_contains("wins").is_none());
        }
        let mut failed = frames::update(Case::Failure, Player::Two);
        failed.error = Some("Process disconnected".to_owned());
        deliver(&mut h, failed, 2, 0);
        h.get_by_label("Process disconnected");
        assert!(h.query_by_label("Match complete").is_none());
        let mut cancel = frames::update(Case::Terminal, Player::Two);
        cancel.state = State::Cancelled;
        deliver(&mut h, cancel, 3, 0);
        h.get_by_label("Session cancelled");
        assert!(h.query_by_label_contains("wins").is_none());
        assert!(h.query_by_label("Save verified replay").is_none());
        assert!(h.query_by_label_contains("Match score").is_none());
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn export_acknowledgement_is_bound_to_the_request_and_finished_revision() {
    for (ack, path, revision) in [
        (2, "result.json", 0),
        (1, "other.json", 0),
        (1, "result.json", 1),
    ] {
        let mut u = frames::update(Case::Terminal, Player::One);
        let (mut h, rx) = open(u.clone(), Player::One);
        let dir = tempfile::tempdir().unwrap();
        h.state_mut()
            .active
            .as_mut()
            .unwrap()
            .set_history_directory(dir.path().to_owned());
        h.get_by_label("Recording filename").focus();
        h.run_steps(3);
        h.get_by_label("Recording filename")
            .type_text("result.json");
        h.run_steps(3);
        click(&mut h, "Save verified replay");
        assert!(
            matches!(rx.try_recv(),Ok(Command::Save(p)) if p == std::path::Path::new("result.json"))
        );
        u.saved = Some(path.into());
        u.saved_sha256 = Some([0; 32]);
        deliver(&mut h, u.clone(), 2, 0);
        assert!(h.state().match_app().unwrap().is_busy());
        u.frame.as_mut().unwrap().revision += revision;
        deliver(&mut h, u, 3, ack);
        h.get_by_label_contains("Save confirmation did not match");
        assert!(h.state().match_app().unwrap().update().saved.is_none());
        assert!(h.query_by_label("Open replay").is_none());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}

#[test]
fn rematch_drops_the_old_worker_and_revalidates_only_the_initial_registration() {
    for human in [Player::One, Player::Two] {
        let (mut h, rx) = open(frames::update(Case::Terminal, human), human);
        let config = Prepared::preview(human).config().clone();
        assert_ne!(
            config.setup.decks[human.index()].main,
            h.state()
                .match_app()
                .unwrap()
                .update()
                .frame
                .as_ref()
                .unwrap()
                .match_view
                .own_main
        );
        h.state_mut().mode = Mode::Development;
        h.state_mut().original = Some(std::sync::Arc::new(Registration::fixture(
            config.clone(),
            human,
        )));
        h.run_steps(3);
        click(&mut h, "Rematch");
        h.run_steps(3);
        h.get_by_label_contains("no saved replay");
        click(&mut h, "Stay");
        h.run_steps(3);
        h.get_by_label("Match complete");
        click(&mut h, "Rematch");
        h.run_steps(3);
        click(&mut h, "Continue without saving");
        h.run_steps(4);
        assert!(h.state().match_app().is_none());
        h.get_by_label("Review a rematch");
        assert!(h.state().seed.is_empty());
        click(&mut h, "Load and validate");
        h.get_by_label_contains("Seed must be");
        click(&mut h, "Use previous seed");
        assert_eq!(h.state().seed, config.setup.seed.to_string());
        h.get_by_label("Rematch seed").focus();
        h.run_steps(3);
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        h.get_by_label("Rematch seed").type_text("778");
        h.run_steps(3);
        click(&mut h, "Load and validate");
        let deadline = Instant::now() + Duration::from_secs(20);
        while h.state().is_loading() {
            assert!(Instant::now() < deadline);
            h.run_steps(2);
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
        let reviewed = h.state().prepared.as_ref().unwrap();
        let mut expected = config;
        expected.setup.seed = 778;
        assert_eq!(*reviewed.config(), expected);
        assert_eq!(reviewed.human(), human);
        assert!(reviewed.is_development());
        assert!(h.state().match_app().is_none());
        h.get_by_label("Start development match");
        if human == Player::Two {
            capture(&mut h, "rematch-review");
        }
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn registered_rematch_rechecks_catalog_decks_and_the_opponents_plan_without_file_reads() {
    use crate::selection::{self, DeckFiles};
    use mtg_cards::{Card, Catalog, Implementation};
    // Development-only admission metadata. The two seats have distinct lists.
    let catalog = Catalog {
        cards: [("Forest", None), ("Grizzly Bears", Some(4))]
            .map(|(name, copy_limit)| {
                (
                    name.to_owned(),
                    Card {
                        oracle_id: Some(format!("synthetic-{name}")),
                        legacy_legal: Some(true),
                        copy_limit,
                        implementation: Implementation::Validated,
                    },
                )
            })
            .into(),
    };
    for human in [Player::One, Player::Two] {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, text).unwrap();
            path
        };
        let ready=selection::decks(DeckFiles{
            human_deck:write("your.txt","56 Forest\n4 Grizzly Bears\n"),
            opponent_deck:write("their.txt","60 Forest\nSB: 4 Grizzly Bears\n"),
            catalog:write("catalog.json",&serde_json::to_string(&catalog).unwrap()),
            bot_plan:Some(write("plan.json",r#"{"play_first":false,"rules":[{"when_seen_any":["Forest"],"bring_in":{"Grizzly Bears":2},"take_out":{"Forest":2}}]}"#)),
            human,seed:123
        }).unwrap();
        let mut original = Registration::from_review(&ready);
        drop(dir);
        let mut expected = ready.config().clone();
        expected.setup.seed = 124;
        let reviewed = original.revalidate(124).unwrap();
        assert_eq!(*reviewed.config(), expected);
        assert_eq!(reviewed.human(), human);
        assert!(!reviewed.is_development());
        assert_eq!(reviewed.files().len(), 4);
        // Even frozen inputs have to pass the normal gate before Start.
        original.config.setup.decks[human.index()].main.clear();
        assert!(original.revalidate(125).is_err());
    }
}
