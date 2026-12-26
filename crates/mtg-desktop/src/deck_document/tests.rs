use super::*;
use std::{
    fs,
    sync::{Arc, Barrier},
    thread,
};

fn store() -> (tempfile::TempDir, DeckStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = DeckStore::open(dir.path().join("decks")).unwrap();
    (dir, store)
}

#[test]
fn text_round_trip_preserves_quantities_sections_and_spelling() {
    // Exercise every combination including very large counts, split names,
    // comments, a BOM, duplicate rows and both sideboard notations.
    for main in [1, 2, 4, 59, 60, 61, 1000, u32::MAX] {
        for side in [0, 1, 4, 10, 15, 16, u32::MAX] {
            for name in [
                "Lightning Bolt",
                "Fire // Ice",
                "Unknown card",
                "Æther Vial",
            ] {
                for separator in ["SB: ", "\n", "Sideboard:\n"] {
                    let mut raw =
                        format!("\u{feff}# Draft\n{main}x {name}\n// Note\n1 Forest\n2 Forest\n");
                    if side > 0 {
                        raw += &format!("{separator}{side} {name}\n");
                    }
                    let deck = parse_import(&raw).unwrap();
                    assert_eq!(deck.main["Forest"], 3);
                    assert_eq!(deck.main[name], main);
                    assert_eq!(deck.sideboard.get(name).copied().unwrap_or_default(), side);
                    assert_eq!(parse_import(&deck.text()).unwrap(), deck);
                }
            }
        }
    }
}

#[test]
fn invalid_text_keeps_exact_source_and_last_list_until_fixed() {
    let (_dir, store) = store();
    let mut doc = DeckDocument::new("Empty").unwrap();
    store.save(&mut doc).unwrap();
    assert_eq!(store.load(&doc.id).unwrap(), doc);
    assert!(doc.list().is_err());
    doc.replace_text("1 Forest".into()).unwrap();
    for row in [
        "0 Island",
        "4294967295 Forest",
        "2 Lightning Bolt (STA) 42",
        "1 Island [SET:2]",
        "https://example.invalid/deck",
        "bad",
        "bad\n3 Forest (SET) 123",
    ] {
        let input = format!("\u{feff}// original\r\n1 Forest\r\n{row}\r\n");
        assert!(matches!(
            doc.replace_text(input.clone()),
            Err(ImportError::Syntax { line: 3, .. })
        ));
        store.save(&mut doc).unwrap();
        let recovered = store.load(&doc.id).unwrap();
        assert_eq!(recovered.unresolved.as_ref(), Some(&input));
        assert_eq!(recovered.deck.main["Forest"], 1);
        assert!(recovered.list().is_err());
    }
    doc.replace_text("60 Forest".into()).unwrap();
    assert_eq!(doc.list().unwrap().main["Forest"], 60);
    doc.deck.sideboard.insert("Island".into(), 0);
    assert!(store.save(&mut doc).is_err());
}

#[test]
fn concurrent_saves_have_one_winner_and_a_recoverable_copy() {
    let (dir, store) = store();
    let mut doc = DeckDocument::new("Same title").unwrap();
    store.save(&mut doc).unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let tasks = ["Left", "Right"].map(|title| {
        let mut edit = doc.clone();
        let barrier = barrier.clone();
        let second = DeckStore::open(dir.path().join("decks")).unwrap();
        thread::spawn(move || {
            edit.title = title.into();
            barrier.wait();
            (second.save(&mut edit), edit)
        })
    });
    let results = tasks.map(|t| t.join().unwrap());
    assert_eq!(results.iter().filter(|(r, _)| r.is_ok()).count(), 1);
    let winner = store.load(&doc.id).unwrap();
    assert_eq!(winner.revision, 2);
    let (_, loser) = results
        .iter()
        .find(|(r, _)| matches!(r, Err(Error::Conflict)))
        .unwrap();
    assert_eq!(loser.revision, 1);
    assert_ne!(loser.title, winner.title);
    let mut copy = loser.copy().unwrap();
    store.save(&mut copy).unwrap();
    assert_ne!(copy.id, doc.id);
    assert_eq!(store.load(&winner.id).unwrap(), winner);
}

#[test]
fn malformed_and_future_documents_are_quarantined_without_overwrite() {
    let (dir, store) = store();
    let mut good = DeckDocument::new("../../escape").unwrap();
    good.folder = Some(Folder {
        id: Id::new().unwrap(),
        name: "/root/escape".into(),
    });
    store.save(&mut good).unwrap();
    assert!(!dir.path().join("escape").exists());
    let mut future = good.copy().unwrap();
    store.save(&mut future).unwrap();
    let bad_path = dir.path().join("decks").join(format!("{}.json", future.id));
    let bytes = br#"{"version":88,"newFields":true}"#;
    fs::write(&bad_path, bytes).unwrap();
    assert!(matches!(store.save(&mut future), Err(Error::Version(88))));
    assert_eq!(fs::read(bad_path).unwrap(), bytes);
    assert!(serde_json::from_str::<Id>(r#""../../escape""#).is_err());
    let docs = dir.path().join("decks");
    fs::write(docs.join(format!("{}.json", Id::new().unwrap())), b"broken").unwrap();
    fs::write(docs.join(".interrupted"), b"partial").unwrap();
    let scan = store.scan().unwrap();
    assert_eq!(scan.documents, [good.clone()]);
    assert_eq!(scan.errors.len(), 2);
    let mut collision = good.clone();
    collision.revision = 0;
    assert!(store.save(&mut collision).is_err());
    assert_eq!(store.load(&good.id).unwrap(), good);
}

#[test]
fn explicit_lossy_export_never_clobbers_an_existing_file() {
    let (dir, store) = store();
    let mut doc = DeckDocument::new("Example").unwrap();
    doc.replace_text("60 Island\nSB: 2 Forest".into()).unwrap();
    doc.order = vec!["Forest".into(), "Island".into()];
    doc.printings
        .insert("Island".into(), [("sample".into(), 2)].into());
    store.save(&mut doc).unwrap();
    assert_eq!(store.load(&doc.id).unwrap(), doc);
    let output = dir.path().join("list.txt");
    assert!(doc.export(&output, false).is_err());
    assert!(!output.exists());
    doc.export(&output, true).unwrap();
    let expected = doc.deck.text();
    doc.deck.main.insert("Island".into(), 59);
    assert!(doc.export(&output, true).is_err());
    assert_eq!(fs::read_to_string(output).unwrap(), expected);
}

#[test]
fn pinned_search_separates_names_faces_verdict_and_engine_support() {
    use mtg_cards::{Card, Catalog, Implementation};
    let index = CardIndex::spawn(|| {}).unwrap().recv().unwrap();
    assert!(index.metadata_error.is_none(), "{:?}", index.metadata_error);
    assert!(
        index
            .suggestions("fire // ice", 10)
            .contains(&"Fire // Ice")
    );
    let delver = index.info("Delver of Secrets").unwrap();
    assert_eq!(delver.card_faces.len(), 2);
    assert_eq!(delver.card_faces[1].name, "Insectile Aberration");
    assert_eq!(
        index.info("Insectile Aberration").unwrap().oracle_id,
        delver.oracle_id
    );
    assert!(index.info("Fire").is_none());
    assert!(index.info("Everythingamajig").is_none());
    assert!(
        index
            .info("Island")
            .unwrap()
            .type_line
            .as_ref()
            .unwrap()
            .contains("Land")
    );
    assert_eq!(index.info("Lightning Bolt").unwrap().name, "Lightning Bolt");
    let bolt = index.lookup("Lightning Bolt", None);
    assert_eq!(bolt.metadata.unwrap().mana_cost.as_deref(), Some("{R}"));
    assert!(bolt.verdict.is_none());
    let alias = Card {
        oracle_id: Some(delver.oracle_id.clone()),
        legacy_legal: None,
        copy_limit: Some(4),
        implementation: Implementation::Unsupported,
    };
    let catalog = Catalog {
        cards: [("Local alias".into(), alias)].into(),
    };
    let lookup = index.lookup("Local alias", Some(&catalog));
    assert_eq!(lookup.metadata.unwrap().oracle_id, delver.oracle_id);
    assert_eq!(
        lookup.verdict.unwrap().implementation,
        Implementation::Unsupported
    );
    assert!(!lookup.defined);
}

#[test]
fn library_index_cache_hits_invalidates_and_recovers_from_corruption() {
    let (dir, store) = store();
    let decks_dir = dir.path().join("decks");
    let index_path = decks_dir.join(".library-index.json");

    let mut alpha = DeckDocument::new("Alpha").unwrap();
    alpha
        .replace_text("56 Island\n4 Lightning Bolt\nSB: 15 Mountain".into())
        .unwrap();
    alpha.order = vec!["Lightning Bolt".into(), "Island".into()];
    alpha.folder = Some(Folder {
        id: Id::new().unwrap(),
        name: "Blue".into(),
    });
    store.save(&mut alpha).unwrap();

    let mut beta = DeckDocument::new("Beta").unwrap();
    beta.replace_text("60 Forest".into()).unwrap();
    store.save(&mut beta).unwrap();

    // First scan builds the index; second scan hits it and returns identical docs.
    let first = store.scan().unwrap();
    assert!(index_path.is_file());
    let second = store.scan().unwrap();
    assert_eq!(first.documents, second.documents);
    assert!(second.errors.is_empty());

    // Modified file invalidates only that entry.
    alpha.title = "Alpha Updated".into();
    store.save(&mut alpha).unwrap();
    let after_modify = store.scan().unwrap();
    assert!(
        after_modify
            .documents
            .iter()
            .any(|d| d.id == alpha.id && d.title == "Alpha Updated" && d.revision == 2)
    );

    // Added file is discovered immediately.
    let mut gamma = DeckDocument::new("Gamma").unwrap();
    gamma.replace_text("60 Plains".into()).unwrap();
    store.save(&mut gamma).unwrap();
    let after_add = store.scan().unwrap();
    assert_eq!(after_add.documents.len(), 3);

    // Deleted file is pruned from the listing and cache.
    fs::remove_file(decks_dir.join(format!("{}.json", beta.id))).unwrap();
    let after_delete = store.scan().unwrap();
    assert_eq!(after_delete.documents.len(), 2);
    assert!(after_delete.documents.iter().all(|d| d.id != beta.id));

    // Corrupt, truncated, wrong-version, and out-of-bounds index files automatically rebuild.
    for broken in [
        b"{truncated".as_slice(),
        br#"{"version":99,"cards":[],"entries":[]}"#,
        br#"{"version":1,"cards":[],"entries":[["a.json",[0,0,0,0,0,0],"00000000000000000000000000000000",1,"X",null,"Legacy",[[99,4]],[],null,{},[],0,false]]}"#,
    ] {
        fs::write(&index_path, broken).unwrap();
        let recovered = store.scan().unwrap();
        assert_eq!(recovered.documents, after_delete.documents);
        assert!(recovered.errors.is_empty());
        // Follow-up scan succeeds from the newly rebuilt valid cache.
        assert_eq!(store.scan().unwrap().documents, after_delete.documents);
    }
}
