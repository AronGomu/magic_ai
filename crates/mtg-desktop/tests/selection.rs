use mtg_cards::{Card, Catalog, Implementation};
use mtg_core::Player;
use mtg_desktop::{
    live::{State, Worker},
    selection::{self, DeckFiles},
};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

struct Files(PathBuf);
impl Files {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "magic-selection-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }
    fn request(&self) -> DeckFiles {
        // Synthetic admission flags test the gate; never ship this as evidence.
        let catalog = Catalog {
            cards: [
                (
                    "Forest".into(),
                    Card {
                        oracle_id: Some("synthetic-forest".into()),
                        legacy_legal: Some(true),
                        copy_limit: None,
                        implementation: Implementation::Validated,
                    },
                ),
                (
                    "Grizzly Bears".into(),
                    Card {
                        oracle_id: Some("synthetic-bears".into()),
                        legacy_legal: Some(true),
                        copy_limit: Some(4),
                        implementation: Implementation::Validated,
                    },
                ),
            ]
            .into(),
        };
        DeckFiles {
            human_deck: self.write("human.txt", "56 Forest\n4 Grizzly Bears\n"),
            opponent_deck: self.write("opponent.txt", "60 Forest\nSB: 4 Grizzly Bears\n"),
            catalog: self.write("catalog.json", &serde_json::to_string(&catalog).unwrap()),
            bot_plan: None,
            human: Player::Two,
            seed: 42,
        }
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn validated_inputs_are_frozen_and_human_seat_and_bot_plan_are_preserved() {
    let files = Files::new();
    let mut request = files.request();
    request.bot_plan = Some(files.write("plan.json", r#"{"play_first":false,"rules":[{"when_seen_any":["Forest"],"bring_in":{"Grizzly Bears":4},"take_out":{"Forest":4}}]}"#));
    let ready = selection::decks(request.clone()).unwrap();
    assert!(!ready.is_development());
    assert_eq!(ready.config().setup.decks[1].main["Grizzly Bears"], 4);
    assert_eq!(ready.config().setup.first_chooser, Player::Two);
    assert_eq!(ready.config().setup.seed, 42);
    assert!(!ready.config().plans[0].play_first);
    assert_eq!(ready.config().plans[0].rules.len(), 1);
    assert_eq!(ready.files().len(), 4);
    assert!(ready.files().iter().all(|f| f.sha256.len() == 64));
    std::fs::write(&request.catalog, "{}").unwrap();
    std::fs::write(&request.human_deck, "not a deck").unwrap();
    let worker = Worker::prepared(ready, || {});
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let u = worker.snapshot();
        if u.state != State::Starting {
            assert_eq!(u.state, State::Running, "{:?}", u.error);
            let f = u.frame.unwrap();
            assert_eq!(f.match_view.actor, Player::Two);
            assert_eq!(f.match_view.own_main["Grizzly Bears"], 4);
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    worker.join().unwrap();
    assert!(selection::decks(request).is_err());
}

#[test]
fn imports_reject_syntax_illegal_unsupported_unknown_and_missing_runtime_cards() {
    let files = Files::new();
    let request = files.request();
    std::fs::write(&request.human_deck, "Forest\n").unwrap();
    let e = selection::decks(request.clone()).unwrap_err();
    assert!(e.contains("Your deck: line 1"));
    let request = files.request();
    std::fs::write(&request.human_deck, "55 Forest\n5 Grizzly Bears\n").unwrap();
    assert!(
        selection::decks(request)
            .unwrap_err()
            .contains("copies exceed limit")
    );
    for (legal, implementation, expected) in [
        (Some(false), Implementation::Validated, "Legacy legality"),
        (None, Implementation::Validated, "Legacy legality"),
        (Some(true), Implementation::Implemented, "not validated"),
        (Some(true), Implementation::Unsupported, "not validated"),
    ] {
        let request = files.request();
        let mut catalog: Catalog =
            serde_json::from_str(&std::fs::read_to_string(&request.catalog).unwrap()).unwrap();
        let card = catalog.cards.get_mut("Forest").unwrap();
        card.legacy_legal = legal;
        card.implementation = implementation;
        std::fs::write(&request.catalog, serde_json::to_vec(&catalog).unwrap()).unwrap();
        let e = selection::decks(request).unwrap_err();
        assert!(
            e.contains(expected) && e.contains("Your deck") && e.contains("Opponent deck"),
            "{e}"
        );
    }
    let request = files.request();
    std::fs::write(&request.opponent_deck, "56 Forest\n4 Unknown Card\n").unwrap();
    assert!(
        selection::decks(request.clone())
            .unwrap_err()
            .contains("Unknown Card: unknown card")
    );
    let mut catalog: Catalog =
        serde_json::from_str(&std::fs::read_to_string(&request.catalog).unwrap()).unwrap();
    catalog.cards.insert(
        "Unknown Card".into(),
        catalog.cards["Grizzly Bears"].clone(),
    );
    std::fs::write(&request.catalog, serde_json::to_vec(&catalog).unwrap()).unwrap();
    assert!(
        selection::decks(request)
            .unwrap_err()
            .contains("Unknown Card: no supported game definition")
    );
}

#[test]
fn loader_rejects_raw_metadata_bad_files_and_inapplicable_sideboard_plans() {
    let files = Files::new();
    let mut request = files.request();
    std::fs::write(&request.catalog, r#"{"schema_version":1,"names":{}}"#).unwrap();
    assert!(
        selection::decks(request.clone())
            .unwrap_err()
            .contains("not raw Oracle metadata")
    );
    request.catalog = files.0.clone();
    assert!(
        selection::decks(request)
            .unwrap_err()
            .contains("regular file")
    );
    let mut request = files.request();
    request.bot_plan=Some(files.write("bad-plan.json",r#"{"play_first":true,"rules":[{"when_seen_any":["Island"],"bring_in":{"Grizzly Bears":5},"take_out":{"Forest":5}}]}"#));
    assert!(
        selection::decks(request)
            .unwrap_err()
            .contains("Bot sideboard plan, rule 1")
    );
    let mut request = files.request();
    request.human_deck = files.0.join("missing.txt");
    assert!(selection::decks(request).unwrap_err().contains("Your deck"));
}

#[test]
fn development_is_explicit_and_rejects_invalid_fixtures_before_start() {
    let files = Files::new();
    let path = files.write(
        "fixture.json",
        include_str!("../../../fixtures/matches/forest-creatures.json"),
    );
    let ready = selection::development(path.clone(), Player::One).unwrap();
    assert!(ready.is_development());
    let mut config = ready.config().clone();
    config.work_per_decision = 0;
    std::fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
    assert!(
        selection::development(path, Player::One)
            .unwrap_err()
            .contains("positive deterministic")
    );
}

#[test]
fn saved_and_file_lists_have_identical_admission_for_either_seat() {
    use mtg_desktop::deck_document::{DeckDocument, DeckStore};
    use sha2::{Digest, Sha256};
    let files = Files::new();
    let mut request = files.request();
    request.seed = u64::MAX;
    let store = DeckStore::open(files.0.join("library")).unwrap();
    let docs = [&request.human_deck, &request.opponent_deck].map(|path| {
        let mut doc = DeckDocument::new("Mirror").unwrap();
        doc.replace_text(std::fs::read_to_string(path).unwrap())
            .unwrap();
        store.save(&mut doc).unwrap();
        Some(doc)
    });
    for human in [Player::One, Player::Two] {
        request.human = human;
        let files = selection::decks(request.clone()).unwrap();
        let saved = selection::from_sources(request.clone(), docs.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(files.config()).unwrap(),
            serde_json::to_value(saved.config()).unwrap()
        );
        assert_eq!(saved.human(), human);
        assert_eq!(saved.config().setup.first_chooser, human);
        assert_eq!(saved.config().setup.seed, u64::MAX);
        assert_eq!(saved.files().len(), 1);
        assert_eq!(saved.documents().len(), 2);
        for (src, doc) in saved.documents().iter().zip(&docs) {
            let doc = doc.as_ref().unwrap();
            assert_eq!(src.id, doc.id);
            assert_eq!(src.revision, doc.revision);
            assert_eq!(src.sha256, format!("{:x}", Sha256::digest(doc.deck.text())));
        }
    }
    std::fs::write(&request.catalog, r#"{"cards":{}}"#).unwrap();
    assert_eq!(
        selection::decks(request.clone()).unwrap_err(),
        selection::from_sources(request.clone(), docs).unwrap_err()
    );
    std::fs::write(&request.human_deck, "Bad list").unwrap();
    std::fs::write(&request.opponent_deck, "Bad list").unwrap();
    request.catalog = PathBuf::new();
    let error = selection::decks(request).unwrap_err();
    for cause in [
        "Your deck: line 1",
        "Opponent deck: line 1",
        "Card catalog: choose a file",
    ] {
        assert!(error.contains(cause), "{error}");
    }
}

#[test]
fn streaming_catalog_loader_handles_large_catalogs_and_rejects_malformed_json() {
    let files = Files::new();
    let mut request = files.request();
    let mut catalog: Catalog =
        serde_json::from_str(&std::fs::read_to_string(&request.catalog).unwrap()).unwrap();
    for i in 0..2000 {
        catalog.cards.insert(
            format!("Unused Card \"{i}\""),
            Card {
                oracle_id: Some(format!("extra-{i}")),
                legacy_legal: Some(false),
                copy_limit: Some(4),
                implementation: Implementation::Unsupported,
            },
        );
    }
    request.catalog = files.write(
        "large-catalog.json",
        &serde_json::to_string(&catalog).unwrap(),
    );
    let ready = selection::decks(request.clone()).unwrap();
    assert_eq!(ready.oracle_id("Forest"), Some("synthetic-forest"));
    assert_eq!(ready.oracle_id("Grizzly Bears"), Some("synthetic-bears"));
    // Non-deck entries are filtered out during streaming deserialization.
    assert_eq!(ready.oracle_id("Unused Card \"0\""), None);

    // Malformed JSON inside a skipped entry still fails catalog loading.
    let broken = format!(
        r#"{{"cards":{{"Unused":[1,2,3,"broken"{},"Forest":{{"oracle_id":"synthetic-forest","legacy_legal":true,"copy_limit":null,"implementation":"validated"}}}}}}"#,
        ""
    );
    request.catalog = files.write("broken-catalog.json", &broken);
    assert!(
        selection::decks(request.clone())
            .unwrap_err()
            .contains("Card catalog")
    );

    // Trailing garbage after a valid catalog JSON object is rejected.
    request.catalog = files.write("trailing.json", r#"{"cards":{}} trailing"#);
    assert!(
        selection::decks(request)
            .unwrap_err()
            .contains("Card catalog")
    );
}
