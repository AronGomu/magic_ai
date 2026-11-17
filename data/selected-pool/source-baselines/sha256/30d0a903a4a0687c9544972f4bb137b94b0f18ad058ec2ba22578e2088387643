use mtg_cards::{Catalog, Deck};
use std::collections::BTreeMap;
#[test]
fn partitions_preserve_the_pool_and_allow_unequal_exchange_sizes() {
    let deck = Deck::parse("56 Island\n4 Ponder\nSideboard\n2 Brainstorm").unwrap();
    let next = deck
        .sideboarded(BTreeMap::from([
            ("Island".into(), 56),
            ("Ponder".into(), 4),
            ("Brainstorm".into(), 1),
        ]))
        .unwrap();
    assert_eq!(next.main.values().sum::<u32>(), 61);
    assert_eq!(next.sideboard, BTreeMap::from([("Brainstorm".into(), 1)]));
    assert_eq!(next.sideboarded(deck.main.clone()).unwrap(), deck);
    assert!(next.validate_for_play(&Catalog::default()).is_err());
}
#[test]
fn illegal_sideboard_choices_never_change_the_registered_deck() {
    let deck = Deck::parse("60 Island\nSideboard\n15 Mountain").unwrap();
    let original = deck.clone();
    for main in [
        BTreeMap::from([("Island".into(), 59)]),
        BTreeMap::from([("Island".into(), 61)]),
        BTreeMap::from([("Island".into(), 60), ("Forest".into(), 1)]),
        BTreeMap::from([("Island".into(), 60), ("Mountain".into(), 0)]),
    ] {
        assert!(deck.sideboarded(main).is_err());
        assert_eq!(deck, original);
    }
    // Moving 16 cards out of a larger main deck is not permitted either.
    let large = Deck::parse("76 Island").unwrap();
    assert!(
        large
            .sideboarded(BTreeMap::from([("Island".into(), 60)]))
            .is_err()
    );
}
