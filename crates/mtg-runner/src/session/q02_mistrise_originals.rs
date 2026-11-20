//! Ordinary Session ports of the unchanged XMage Mistrise Village tests.
use super::*;
use mtg_core::CounterKind;

#[path = "../../tests/support/card11_mistrise.rs"]
mod original;
use original::{BEAR, COUNTERSPELL, NARSET, Original, SECOND_BEAR, SPELLBOMB, STOCK_UP};

const VILLAGE: &str = "Mistrise Village";
const ILLUMINATION: &str = "Hieroglyphic Illumination";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn setup(original: Original, a: Player) -> rules::Case {
    let b = a.opponent();
    let (villages, a_islands, b_islands, counter, counters) = match original {
        Original::Counter => (1, 1, 4, COUNTERSPELL, 2),
        Original::AfterCasting => (1, 8, 3, NEGATION, 1),
        Original::Multiple | Original::NonConsecutive => (2, 8, 6, NEGATION, 2),
        Original::MultipleSpells => (2, 13, 6, NEGATION, 2),
    };
    let mut objects = vec![];
    let mut add = |card, owner, zone, count| {
        objects.extend((0..count).map(|_| object(card, owner, zone)));
    };
    add(VILLAGE, a, Battlefield, villages);
    add("Island", a, Battlefield, a_islands);
    add("Island", b, Battlefield, b_islands);
    add(counter, b, Hand, counters);
    match original {
        Original::Counter => {
            add("Forest", a, Battlefield, 4);
            add(BEAR, a, Hand, 1);
            add(SECOND_BEAR, a, Hand, 1);
        }
        Original::AfterCasting => {
            add(NARSET, a, Hand, 1);
            add(SPELLBOMB, a, Hand, 1);
            add(STOCK_UP, a, Library, 1);
        }
        Original::Multiple | Original::NonConsecutive => {
            add(NARSET, a, Hand, 1);
            add(SPELLBOMB, a, Library, 1);
        }
        Original::MultipleSpells => {
            add(NARSET, a, Hand, 1);
            add(ILLUMINATION, a, Hand, 1);
            add(SPELLBOMB, a, Library, 1);
        }
    }
    // CardTestPlayerBase loads Mage.Tests/RB Aggro.dck and skips initial draws.
    // The explicitly supplied library card is placed above its 71 Mountains.
    add("Mountain", a, Library, 71);
    add("Mountain", b, Library, 71);
    rules::Case {
        schema: 5,
        flow: rules::Flow::Turns,
        name: format!("{}-{a:?}", original.method()),
        source: original.source(),
        setup: Some(Setup {
            active: a,
            life: [20; 2],
            objects,
        }),
        opening: None,
        random_outcomes: if matches!(
            original,
            Original::AfterCasting | Original::Multiple | Original::NonConsecutive
        ) {
            vec![0, 0] // Randomize the three indistinguishable bottomed Mountains.
        } else {
            vec![]
        },
        decisions: vec![],
        assertions: vec![],
    }
}

fn hand(g: &Fixture<'_>, actor: Player, card: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .iter()
        .find(|object| object.card == card)
        .unwrap_or_else(|| panic!("{card} absent from {actor:?}'s hand"))
        .id
}

fn untapped(g: &Fixture<'_>, actor: Player, name: &str) -> Vec<Id> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == actor && o.zone == Battlefield && o.card == name && !o.tapped)
        .map(|o| o.id)
        .collect()
}

fn fund(g: &mut Fixture<'_>, actor: Player, action: Action, land: &str, mana: Mana, count: u16) {
    let abilities: Vec<_> = untapped(g, actor, land)
        .into_iter()
        .take(count.into())
        .map(|source| ManaUse { source, mana })
        .collect();
    assert_eq!(abilities.len(), usize::from(count));
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: abilities.clone(),
    };
    let Prompt::ManaPayment(prompt) = g.0.query(g.0.revision, actor, query).unwrap() else {
        panic!("expected a locked mana payment");
    };
    let mut payment = [0; 6];
    payment[mana.index()] = count;
    assert_eq!(prompt.available, payment);
    assert_eq!(prompt.cost.mana_payment(payment), Some(payment));
    g.act(staged(
        action.with_mana_allocation(payment).unwrap(),
        abilities.clone(),
    ));
    let view = g.view(actor);
    assert_eq!(view.mana[actor.index()], [0; 6]);
    for ability in abilities {
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == ability.source && o.tapped)
        );
    }
}

fn activate_village(g: &mut Fixture<'_>, a: Player) {
    let source = untapped(g, a, VILLAGE)[0];
    let revision = g.0.revision;
    let Prompt::Priority(priority) = g.0.observe_for_payment(a, true).unwrap().prompt.unwrap()
    else {
        panic!("expected priority before the Village activation");
    };
    assert!(priority.tap_ability_sources.contains(&source));
    let query = Query::TapActivation(source);
    assert!(
        g.0.query_for_payment(revision, a.opponent(), query.clone(), true)
            .is_err()
    );
    let Prompt::TapActivation(prompt) = g.0.query_for_payment(revision, a, query, true).unwrap()
    else {
        panic!("expected the Village activation");
    };
    assert_eq!(prompt.cost.required, BLUE);
    assert_eq!(prompt.cost.generic, 0);
    assert_eq!(prompt.available, [0; 6]);
    let action = Action::ActivateTapAbility {
        source,
        payment: BLUE,
    };
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: vec![],
    };
    let Prompt::ManaPayment(funding) = g.0.query(revision, a, query).unwrap() else {
        panic!("expected funding options");
    };
    assert!(!funding.mana_sources.iter().any(|m| m.source == source));
    g.reject(
        a,
        revision,
        staged(
            action.clone(),
            vec![ManaUse {
                source,
                mana: Mana::Blue,
            }],
        ),
    );
    g.reject(a, revision, action.clone()); // Unfunded from the pool.
    let pending = g.view(a).next_spell_uncounterable;
    fund(g, a, action.clone(), "Island", Mana::Blue, 1);
    g.reject(a, revision, action);
    let view = g.view(a);
    assert_eq!(view.next_spell_uncounterable, pending);
    assert!(
        view.state
            .public_objects
            .iter()
            .find(|o| o.id == source)
            .unwrap()
            .tapped
    );
    assert!(matches!(
        &view.stack.last().unwrap().kind,
        SpellKind::Ability { source: id, .. } if *id == source
    ));
}

fn cast_untargeted(g: &mut Fixture<'_>, a: Player, card: &str, cost: u16) -> Id {
    let spell = hand(g, a, card);
    let (action, land, mana) = if matches!(card, BEAR | SECOND_BEAR) {
        (
            Action::CastCreature {
                spell,
                payment: [0; 6],
            },
            "Forest",
            Mana::Green,
        )
    } else {
        (
            Action::CastSpell {
                spell,
                payment: [0; 6],
            },
            "Island",
            Mana::Blue,
        )
    };
    fund(g, a, action, land, mana, cost);
    let stack_id = g.top(a);
    assert_ne!(stack_id, spell);
    stack_id
}

fn counter(g: &mut Fixture<'_>, b: Player, card: &str, target: Id, protected: bool) {
    let a = b.opponent();
    let target_view = g.view(a);
    let target_card = target_view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == target)
        .unwrap();
    for actor in [a, b] {
        assert_eq!(
            g.view(actor).uncounterable_spells.contains(&target),
            protected
        );
    }
    g.pass();
    let spell = hand(g, b, card);
    let prompt = g.query_cast(b, spell);
    assert_eq!(prompt.targets, [Target::Object(target)]);
    assert_eq!(prompt.cost.required, [0, 2, 0, 0, 0, 0]);
    assert_eq!(prompt.cost.generic, u16::from(card == NEGATION));
    if card == NEGATION {
        let another = g
            .view(b)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == NEGATION && o.id != spell)
            .map(|o| o.id);
        assert_eq!(
            prompt.alternative,
            another.map(|id| AlternativePrompt::ExileCard {
                life: 0,
                candidates: vec![id],
            })
        );
    }
    let action = Action::Cast {
        spell,
        target: Target::Object(target),
        payment: [0; 6],
    };
    let cost = if card == NEGATION { 3 } else { 2 };
    fund(g, b, action, "Island", Mana::Blue, cost);
    let counter_id = g.top(b);
    assert_ne!(counter_id, spell);
    assert_eq!(g.view(a).stack.last().unwrap().cost_choice, None);
    g.pair();
    for actor in [a, b] {
        let view = g.view(actor);
        assert!(view.state.public_objects.iter().any(|o| {
            o.card == card && o.owner == b && o.zone == Graveyard && o.id != counter_id
        }));
        assert_eq!(view.stack.iter().any(|s| s.object == target), protected);
        let destination = match (protected, card) {
            (true, _) => Stack,
            (false, NEGATION) => Exile,
            (false, _) => Graveyard,
        };
        assert!(view.state.public_objects.iter().any(|o| {
            o.card == target_card.card
                && o.owner == a
                && o.zone == destination
                && (o.id == target) == protected
        }));
    }
    if protected {
        g.pair();
        assert!(!g.view(a).uncounterable_spells.contains(&target));
    }
}

fn narset_select(g: &mut Fixture<'_>, a: Player, card: &str) {
    let narset = g
        .view(a)
        .state
        .public_objects
        .into_iter()
        .find(|o| o.card == NARSET && o.zone == Battlefield)
        .unwrap()
        .id;
    let action = Action::ActivateLoyalty {
        source: narset,
        ability: 0,
        target: None,
    };
    let Some(Prompt::Priority(prompt)) = g.0.observe(a).unwrap().prompt else {
        panic!("expected priority to use Narset");
    };
    assert!(prompt.loyalty_actions.contains(&action));
    g.act(action);
    assert_eq!(
        g.view(a)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == narset)
            .unwrap()
            .counters[&CounterKind::Loyalty],
        3
    );
    g.pair();
    let Some(Prompt::Resolution(ResolutionPrompt::RevealAndKeep {
        cards, candidates, ..
    })) = g.0.observe(a).unwrap().prompt
    else {
        panic!("expected Narset's private choice");
    };
    let cards_seen: Vec<_> = cards.iter().map(|o| o.card.as_str()).collect();
    assert_eq!(cards_seen, [card, "Mountain", "Mountain", "Mountain"]);
    assert_eq!(candidates, [cards[0].id]);
    for o in &cards {
        assert_no_private_id(&g.view(a.opponent()), o.id);
    }
    let choose = |id| Action::Resolve {
        choice: ResolutionChoice::RevealAndKeep { card: Some(id) },
    };
    g.reject(a, g.0.revision, choose(cards[1].id));
    g.act(choose(cards[0].id));
    assert_ne!(hand(g, a, card), cards[0].id);
    assert_eq!(g.game().recorded_random_outcomes(), [0, 0]);
    for actor in [a, a.opponent()] {
        assert_eq!(g.view(actor).revealed_cards, [card]);
    }
}

fn advance_to(g: &mut Fixture<'_>, turn_number: u32, step: Step) {
    for _ in 0..50 {
        let actor = g.game().decision_actor().unwrap();
        let view = g.view(actor);
        let turn = view.turn.unwrap();
        if turn.number == turn_number && turn.step == step {
            assert!(view.stack.is_empty());
            assert_eq!(actor, turn.active);
            return;
        }
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            prompt => panic!("unexpected phase advancement prompt {prompt:?}"),
        }
    }
    panic!("did not reach turn {turn_number} {step:?}");
}

fn exercise(original: Original) {
    let defs = mtg_cards::mistrise_original_definitions();
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        let mut g = Fixture::from_case(&defs, setup(original, a));
        activate_village(&mut g, a);
        if original == Original::Multiple {
            activate_village(&mut g, a);
            assert_eq!(g.view(a).stack.len(), 2);
            g.pair();
        }
        g.pair();
        assert_eq!(g.view(b).next_spell_uncounterable, [a].into());
        match original {
            Original::Counter => {
                let bear = cast_untargeted(&mut g, a, BEAR, 2);
                counter(&mut g, b, COUNTERSPELL, bear, true);
                advance_to(&mut g, 1, Step::PostcombatMain);
                let second = cast_untargeted(&mut g, a, SECOND_BEAR, 2);
                counter(&mut g, b, COUNTERSPELL, second, false);
            }
            Original::AfterCasting => {
                let narset = cast_untargeted(&mut g, a, NARSET, 3);
                assert_eq!(g.view(b).uncounterable_spells, [narset].into());
                g.pair();
                narset_select(&mut g, a, STOCK_UP);
                advance_to(&mut g, 1, Step::PostcombatMain);
                let stock_up = cast_untargeted(&mut g, a, STOCK_UP, 3);
                counter(&mut g, b, NEGATION, stock_up, false);
                cast_untargeted(&mut g, a, SPELLBOMB, 1);
                g.pair();
            }
            Original::Multiple | Original::NonConsecutive | Original::MultipleSpells => {
                let narset = cast_untargeted(&mut g, a, NARSET, 3);
                if original == Original::MultipleSpells {
                    let illumination = cast_untargeted(&mut g, a, ILLUMINATION, 4);
                    assert_eq!(g.view(b).uncounterable_spells, [narset].into());
                    assert!(!g.view(b).uncounterable_spells.contains(&illumination));
                    g.pair();
                    hand(&g, a, SPELLBOMB);
                    hand(&g, a, "Mountain");
                    assert_eq!(g.top(a), narset);
                }
                counter(&mut g, b, NEGATION, narset, true);
                if original != Original::MultipleSpells {
                    narset_select(&mut g, a, SPELLBOMB);
                }
                advance_to(&mut g, 1, Step::PostcombatMain);
                let protected = original == Original::NonConsecutive;
                if protected {
                    activate_village(&mut g, a);
                    g.pair();
                }
                let spellbomb = cast_untargeted(&mut g, a, SPELLBOMB, 1);
                counter(&mut g, b, NEGATION, spellbomb, protected);
            }
        }
        advance_to(&mut g, original.end_turn(), Step::End);
        let live = g.0.game.as_ref().unwrap();
        let record = live.log.finish_prepared(&live.game, &defs).unwrap();
        let bytes = serde_json::to_vec(&record).unwrap();
        let roundtrip = serde_json::from_slice(&bytes).unwrap();
        rules::verify(&roundtrip, &defs).unwrap();
        original::verify_assertions(&roundtrip).unwrap();
        if a == Player::One && original == Original::AfterCasting {
            let mut tampered = roundtrip;
            tampered.case.random_outcomes[0] = 1;
            assert!(rules::verify(&tampered, &defs).is_err());
        }
        if let Some(dir) = std::env::var_os("CARD11_MISTRISE_RECORDINGS_DIR") {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", record.case.name));
            std::fs::write(path, bytes).unwrap();
        }
    }
}

#[test]
fn xmage_test_counter() {
    exercise(Original::Counter);
}

#[test]
fn xmage_test_cast_counter_after_casting_spell() {
    exercise(Original::AfterCasting);
}

#[test]
fn xmage_test_multiple_mistrise() {
    exercise(Original::Multiple);
}

#[test]
fn xmage_test_multiple_mistrise_not_consecutive() {
    exercise(Original::NonConsecutive);
}

#[test]
fn xmage_test_casting_multiple_spells() {
    exercise(Original::MultipleSpells);
}

#[test]
fn village_entry_checks_control_and_land_subtypes() {
    let defs = mtg_cards::mistrise_original_definitions();
    let a = Player::One;
    let b = a.opponent();
    for (land, owner, enters_tapped) in [
        ("Island", a, true),
        ("Mountain", b, true),
        ("Mountain", a, false),
        ("Forest", a, false),
        ("Volcanic Island", a, false),
    ] {
        let mut g = Fixture::new(
            &defs,
            "mistrise-entry",
            a,
            [20; 2],
            vec![object(VILLAGE, a, Hand), object(land, owner, Battlefield)],
        );
        let land = hand(&g, a, VILLAGE);
        g.act(Action::PlayLand { land });
        let village = g
            .view(a)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == VILLAGE)
            .unwrap();
        assert_ne!(village.id, land);
        assert_eq!(village.zone, Battlefield);
        assert_eq!(village.tapped, enters_tapped);
        let mana = g.0.query(g.0.revision, a, Query::Mana(village.id));
        if enters_tapped {
            assert!(mana.is_err());
            assert!(
                g.0.query_for_payment(g.0.revision, a, Query::TapActivation(village.id), true)
                    .is_err()
            );
        } else {
            let Prompt::Mana(prompt) = mana.unwrap() else {
                panic!("expected the Village mana ability");
            };
            assert_eq!(prompt.choices, [Mana::Blue]);
            tap(&mut g, village.id.0, Mana::Blue);
            assert_eq!(g.view(a).mana[a.index()], BLUE);
            assert!(
                g.0.query_for_payment(g.0.revision, a, Query::TapActivation(village.id), true)
                    .is_err()
            );
            assert!(g.view(a).stack.is_empty());
        }
    }
}

#[test]
fn village_ability_outlives_source_and_unused_protection_expires() {
    let defs = mtg_cards::mistrise_original_definitions();
    let a = Player::One;
    let b = a.opponent();
    let mut g = Fixture::new(
        &defs,
        "mistrise-cleanup",
        a,
        [20; 2],
        vec![
            object(VILLAGE, a, Battlefield),
            object("Island", a, Battlefield),
            object("Mountain", a, Battlefield),
            object("Wasteland", b, Battlefield),
            object("Mountain", b, Battlefield),
            object("Mountain", b, Library),
            object(BOLT, a, Hand),
            object(BOLT, b, Hand),
        ],
    );
    let village = untapped(&g, a, VILLAGE)[0];
    activate_village(&mut g, a);
    let ability = g.top(a);
    assert!(g.view(a).next_spell_uncounterable.is_empty());
    assert!(!g.view(b).uncounterable_spells.contains(&ability));
    g.pass();
    g.act(Action::ActivateLand {
        source: untapped(&g, b, "Wasteland")[0],
        target: Target::Object(village),
    });
    g.pair();
    assert_eq!(public(&g.view(a), VILLAGE, Graveyard), 1);
    assert_eq!(g.top(a), ability);
    g.pair();
    assert_eq!(g.view(b).next_spell_uncounterable, [a].into());

    let a_bolt = Action::Cast {
        spell: hand(&g, a, BOLT),
        target: Target::Player(b),
        payment: RED,
    };
    g.reject(a, g.0.revision, a_bolt.clone());
    g.pass();
    let b_bolt = Action::Cast {
        spell: hand(&g, b, BOLT),
        target: Target::Player(a),
        payment: RED,
    };
    fund(&mut g, b, b_bolt, "Mountain", Mana::Red, 1);
    assert!(g.view(a).uncounterable_spells.is_empty());
    assert_eq!(g.view(a).next_spell_uncounterable, [a].into());
    g.pair();
    advance_to(&mut g, 2, Step::PrecombatMain);
    assert!(g.view(b).next_spell_uncounterable.is_empty());
    g.pass();
    fund(&mut g, a, a_bolt, "Mountain", Mana::Red, 1);
    assert!(g.view(b).uncounterable_spells.is_empty());
}
