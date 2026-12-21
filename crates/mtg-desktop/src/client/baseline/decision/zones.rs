use super::*;
use mtg_core::Zone;

fn edit(h: &mut Screen, label: &str, text: &str) {
    h.get_by_label(label).focus();
    h.run_steps(3);
    h.get_by_label(label).type_text(text);
    h.run_steps(3);
}

fn visible(h: &mut Screen) {
    report::inspect(h, "public board", [1100., 960.], None);
}

fn key(h: &mut Screen, label: &str) {
    h.get_by_label(label).focus();
    h.run_steps(4);
    let button = h.get_by_label(label);
    assert!(button.is_focused());
    assert!(
        button.rect().top() >= 0. && button.rect().bottom() <= 600.,
        "{label} {:?}",
        button.rect()
    );
    h.key_press(Key::Enter);
    h.run_steps(4);
}

#[test]
fn narrow_zone_directory_counts_pinning_resize_and_filter_reset() {
    let actor = Player::One;
    let mut update = frames::update(Case::Priority, actor);
    let view = update.frame.as_mut().unwrap().game.as_mut().unwrap();
    view.state.library_sizes[1] = 52;
    for (n, name) in ["Preordain", "Forest", "Preordain"].into_iter().enumerate() {
        let mut card = view.state.own_hand[0].clone();
        card.id = ObjectId(25 + n as u64);
        card.card = name.into();
        card.zone = Zone::Graveyard;
        view.state.public_objects.push(card);
    }
    let (mut h, rx) = open(update.clone(), actor);
    h.set_size(egui::vec2(800., 600.));
    h.run_steps(4);
    key(&mut h, "Zones");
    h.get_by_label("Player 1 graveyard (3)").focus();
    h.run_steps(3);
    for label in [
        "Player 1 exile (0)",
        "Player 1 hand (3)",
        "Player 1 library (54)",
        "Player 2 graveyard (0)",
        "Player 2 exile (0)",
        "Player 2 hand (3)",
        "Player 2 library (52)",
    ] {
        h.key_press(Key::Tab);
        h.run_steps(4);
        let target = h.get_by_label(label);
        let hand = h.get_by_label("YOUR HAND");
        assert!(target.is_focused(), "{label}");
        assert!(
            target.rect().bottom() <= hand.rect().top(),
            "{label} {:?}",
            target.rect()
        );
    }
    h.key_press(Key::Enter);
    h.run_steps(3);
    h.get_by_label("52 total · 0 visible");
    h.get_by_label("No cards visible");
    let title = h.get_by_label("Player 2 · Library");
    assert!(
        title.rect().top() >= h.get_by_label("Return to battlefield").rect().bottom(),
        "heading scrolled out of view"
    );
    assert!(h.query_by_label("Find card").is_none());
    visible(&mut h);
    capture(&mut h, "library-count");
    key(&mut h, "All zones");
    key(&mut h, "Player 1 graveyard (3)");
    let order = |h: &Screen| {
        let mut nodes: Vec<_> = (25..28)
            .map(|id| (id, h.get_by_label(&format!("#{id}")).rect().top()))
            .collect();
        nodes.sort_by(|a, b| a.1.total_cmp(&b.1));
        nodes.into_iter().map(|(id, _)| id).collect::<Vec<_>>()
    };
    assert_eq!(order(&h), [25, 26, 27]);
    for label in ["Name", "Mana value"] {
        key(&mut h, label);
        assert_eq!(order(&h), [26, 25, 27]);
    }
    key(&mut h, "Type");
    assert_eq!(order(&h), [26, 25, 27]);
    key(&mut h, "Zone order");
    assert_eq!(order(&h), [25, 26, 27]);
    capture(&mut h, "zone-order");
    edit(&mut h, "Find card", "ordAIN");
    assert!(h.query_by_label("#26").is_none());
    assert_eq!(h.query_all_by_label("Preordain").count(), 2);
    key(&mut h, "Pin zone");
    let table = |h: &Screen| h.get_by_label("BATTLEFIELD").rect().center();
    let before = table(&h);
    key(&mut h, "Larger");
    let larger = table(&h);
    assert!(larger.distance(before) > 4.);
    key(&mut h, "Smaller");
    assert!(before.distance(table(&h)) <= 1.);
    h.get_by_label("Filter on");
    capture(&mut h, "zone-pin");
    key(&mut h, "Unpin zone");
    h.get_by_label("Return to battlefield");
    assert!(h.query_by_label("#26").is_none());
    key(&mut h, "Pin zone");
    let frame = update.frame.as_mut().unwrap();
    frame.revision += 1;
    let cards = &mut frame.game.as_mut().unwrap().state.public_objects;
    cards.retain(|c| c.id != ObjectId(25));
    cards.last_mut().unwrap().zone = Zone::Exile;
    deliver(&mut h, update, 2, 0);
    h.get_by_label("1 total · 1 visible");
    h.get_by_label("No visible cards match.");
    assert!(h.query_by_label("Preordain").is_none());
    key(&mut h, "Close zone");
    assert!(h.get_by_label("Zones").is_focused());
    key(&mut h, "Zones");
    key(&mut h, "Player 1 graveyard (1)");
    h.get_by_label("#26");
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(h.get_by_label("Zones").is_focused());
    assert!(rx.try_recv().is_err());
}

#[test]
fn inspection_resets_trays_details_and_search_without_feeding_the_log() {
    for actor in [Player::One, Player::Two] {
        let mut update = frames::update(Case::Priority, actor);
        let (mut h, rx) = open(update.clone(), actor);
        let name = format!("Player {} hand (3)", actor.opponent().index() + 1);
        click(&mut h, "Private inspection");
        assert!(matches!(rx.try_recv().unwrap(), Command::Inspect(true)));
        deliver(&mut h, update.clone(), 2, 1);
        click(&mut h, "Zones");
        click(&mut h, &name);
        edit(&mut h, "Find card", frames::HIDDEN);
        click(&mut h, "Pin zone");
        h.get_by_label("Visible by private inspection");
        h.query_all_by_label(frames::HIDDEN)
            .next()
            .unwrap()
            .click_accesskit();
        h.run_steps(3);
        h.get_by_label("Object #99");
        click(&mut h, "Private inspection");
        assert!(matches!(rx.try_recv().unwrap(), Command::Inspect(false)));
        // No acknowledgement yet. The initial mailbox still contains the secret.
        visible(&mut h);
        assert!(h.query_by_label("Close zone").is_none());
        assert!(h.query_by_label("Object #99").is_none());
        deliver(&mut h, update.clone(), 3, 2);
        click(&mut h, "Log");
        visible(&mut h);
        click(&mut h, "Zones");
        click(&mut h, &name);
        h.get_by_label("3 total · 0 visible");
        visible(&mut h);
        // Current permission for one object. No inference about the other two.
        let frame = update.frame.as_mut().unwrap();
        frame.revision += 1;
        let mut card = update
            .inspection
            .as_ref()
            .unwrap()
            .game
            .as_ref()
            .unwrap()
            .state
            .own_hand[0]
            .clone();
        card.card = "Public moment".into();
        frame.game.as_mut().unwrap().revealed_hand = vec![card];
        deliver(&mut h, update.clone(), 4, 2);
        click(&mut h, "Zones");
        click(&mut h, &name);
        h.get_by_label("3 total · 1 visible");
        h.get_by_label("Currently revealed");
        h.get_by_label("Find card").focus();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::Z);
        h.run_steps(2);
        visible(&mut h);
        click(&mut h, "Public moment");
        h.get_by_label("Object #99");
        let frame = update.frame.as_mut().unwrap();
        frame.revision += 1;
        frame.game.as_mut().unwrap().revealed_hand.clear();
        deliver(&mut h, update, 5, 2);
        click(&mut h, "Log");
        visible(&mut h);
        h.get_by_label("Hand reveal · 1 visible");
        assert!(h.query_by_label_contains("Public moment").is_none());
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn coalesced_changes_are_bounded_scoped_and_never_fill_a_hidden_zone() {
    let mut update = frames::update(Case::Priority, Player::One);
    let (mut h, rx) = open(update.clone(), Player::One);
    let f = update.frame.as_mut().unwrap();
    f.revision += 3;
    let v = f.game.as_mut().unwrap();
    v.revealed_cards = vec!["Brief glimpse".into()];
    v.state.library_sizes[1] = 52;
    v.state.life[1] -= 2;
    deliver(&mut h, update.clone(), 4, 0);
    deliver(&mut h, update.clone(), 5, 0);
    click(&mut h, "Log");
    h.get_by_label("Some live updates were skipped.");
    h.get_by_label("Gap · 2 unseen revisions");
    h.get_by_label("Player 2 · life 20 to 18");
    h.get_by_label("Revealed · Brief glimpse");
    capture(&mut h, "activity");
    click(&mut h, "Reveals");
    assert!(h.query_by_label_contains("life 20 to").is_none());
    edit(&mut h, "Search log", "Absent");
    h.get_by_label("No visible changes match these filters.");
    click(&mut h, "Reset");
    click(&mut h, "Game");
    let f = update.frame.as_mut().unwrap();
    f.revision += 1;
    let v = f.game.as_mut().unwrap();
    v.revealed_cards.clear();
    v.turn.as_mut().unwrap().number += 1;
    deliver(&mut h, update.clone(), 6, 0);
    h.get_by_label("Revealed · Brief glimpse");
    click(&mut h, "This turn");
    assert!(h.query_by_label_contains("Brief glimpse").is_none());
    click(&mut h, "Zones");
    click(&mut h, "Player 2 library (52)");
    h.get_by_label("52 total · 0 visible");
    assert!(
        h.query_by_role_and_label(Role::Button, "Brief glimpse")
            .is_none()
    );
    let f = update.frame.as_mut().unwrap();
    f.revision += 1;
    f.game.as_mut().unwrap().revealed_cards = (1..=104).map(|n| format!("Sighting {n}")).collect();
    deliver(&mut h, update.clone(), 7, 0);
    click(&mut h, "Log");
    h.get_by_label("Older events are outside the recent history.");
    assert_eq!(
        h.query_all_by_label_contains("Revealed · Sighting ")
            .count(),
        96
    );
    let top = |h: &Screen| h.get_by_label("Revealed · Sighting 104").rect().top();
    let before = top(&h);
    h.key_press(Key::PageDown);
    h.run_steps(3);
    assert!(top(&h) < before);
    h.key_press(Key::PageUp);
    h.run_steps(3);
    assert!((top(&h) - before).abs() <= 1.);
    let f = update.frame.as_mut().unwrap();
    f.revision += 1;
    f.match_view.completed_games += 1;
    f.game.as_mut().unwrap().revealed_cards.clear();
    deliver(&mut h, update, 8, 0);
    click(&mut h, "Log");
    assert!(h.query_by_label_contains("Sighting").is_none());
    assert!(h.query_by_label_contains("skipped").is_none());
    visible(&mut h);
    assert!(rx.try_recv().is_err());
}
