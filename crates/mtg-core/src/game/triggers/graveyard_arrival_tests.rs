use super::*;
use crate::CounterKind::{MinusOneMinusOne as MINUS, PlusOnePlusOne as PLUS};
use Player::{One as A, Two as B};
use Zone::{Battlefield, Graveyard, Hand, Stack};

fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 7,
            toughness: 7,
        },
        keywords: [Keyword::Indestructible].into(),
        abilities: CreatureAbilities {
            static_abilities: [StaticAbility::EnterWithCounters {
                kind: MINUS,
                count: 6,
            }]
            .into(),
            your_graveyard_permanent_batch: Some(PermanentGraveyardTrigger {
                while_has_counter: MINUS,
                instructions: vec![Instruction::RemoveCountersFromSource {
                    kind: MINUS,
                    count: 1,
                }],
            }),
            ..Default::default()
        },
    }
}

fn start(defs: &Definitions) -> Game<'_> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: vec![],
        },
    )
    .unwrap()
}

fn insert(s: &mut Snapshot, name: &str, owner: Player, zone: Zone) -> ObjectId {
    s.state.insert(name.into(), owner, zone).unwrap()
}

fn enter(defs: &Definitions, s: &mut Snapshot, name: &str, owner: Player) -> ObjectId {
    let hand = insert(s, name, owner, Hand);
    entries::enter_battlefield(defs, s, hand).unwrap().unwrap()
}

#[test]
fn graveyard_arrival_counts_each_permanent_card_type_and_excludes_transient_objects() {
    for (types, qualifies) in [
        (vec![CardType::Artifact], true),
        (vec![CardType::Battle], true),
        (vec![CardType::Creature], true),
        (vec![CardType::Enchantment], true),
        (vec![CardType::Land], true),
        (vec![CardType::Planeswalker], true),
        (vec![CardType::Kindred, CardType::Artifact], true),
        (vec![CardType::Kindred, CardType::Instant], false),
        (vec![CardType::Sorcery], false),
    ] {
        let defs = Definitions::from([
            ("watcher".into(), creature()),
            ("probe".into(), Definition::CardFixture { types }),
        ]);
        let s = &mut start(&defs).snapshot;
        let a = enter(&defs, s, "watcher", A);
        let b = enter(&defs, s, "watcher", B);
        let real = insert(s, "probe", B, Hand);
        let token = insert(s, "watcher", A, Battlefield);
        s.state.objects.get_mut(&token).unwrap().token = true;
        let spell_copy = insert(s, "watcher", A, Stack);
        s.state.objects.get_mut(&spell_copy).unwrap().spell_copy = true;
        let card_copy = insert(s, "watcher", A, Stack);
        s.state.objects.get_mut(&card_copy).unwrap().card_copy = true;
        zones::move_batch(&defs, s, &[token, spell_copy, real, card_copy], Graveyard).unwrap();
        assert_eq!(s.waiting_triggers.len(), usize::from(qualifies));
        if qualifies {
            let trigger = &s.waiting_triggers[0];
            assert_eq!(trigger.controller, B);
            assert_eq!(trigger.kind.source(), Some(b));
        }
        assert_eq!(s.state.objects[&a].counter_count(MINUS), 6);
    }
}

#[test]
fn graveyard_arrivals_in_both_seats_prepare_in_apnap_order() {
    let defs = Definitions::from([
        ("watcher".into(), creature()),
        (
            "adventure".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    let s = &mut start(&defs).snapshot;
    let b = enter(&defs, s, "watcher", B);
    let a = enter(&defs, s, "watcher", A);
    let first = insert(s, "watcher", B, Hand);
    let second = insert(s, "adventure", A, Zone::Exile);
    let third = insert(s, "adventure", A, Stack);
    s.state.adventure_fronts.insert(third, "watcher".into());
    zones::move_batch(&defs, s, &[first, second, third], Graveyard).unwrap();
    triggers::prepare(&defs, s).unwrap();
    assert_eq!(
        s.stack
            .iter()
            .map(|spell| (spell.controller, spell.kind.source()))
            .collect::<Vec<_>>(),
        [(A, Some(a)), (B, Some(b))]
    );
}

#[test]
fn graveyard_arrival_uses_owner_and_post_event_source_control_and_keeps_stacked_ability() {
    let defs = Definitions::from([("watcher".into(), creature())]);
    let s = &mut start(&defs).snapshot;
    let watcher = enter(&defs, s, "watcher", A);
    assert!(control::gain(s, watcher, B));
    let from_a = insert(s, "watcher", A, Battlefield);
    assert!(control::gain(s, from_a, B));
    zones::move_object(&defs, s, from_a, Graveyard).unwrap();
    assert!(s.waiting_triggers.is_empty());
    let from_b = insert(s, "watcher", B, Battlefield);
    assert!(control::gain(s, from_b, A));
    zones::move_object(&defs, s, from_b, Graveyard).unwrap();
    let trigger = s.waiting_triggers.pop().unwrap();
    assert_eq!(trigger.controller, B);
    assert_eq!(trigger.kind.source(), Some(watcher));
    assert!(control::gain(s, watcher, A));
    continuous::install(
        &defs,
        s,
        watcher,
        A,
        continuous::Selection::Object(watcher),
        vec![layers::Change::RemoveAbilities],
        continuous::Duration::UntilCleanup,
    )
    .unwrap();
    let under_loss = insert(s, "watcher", A, Hand);
    zones::move_object(&defs, s, under_loss, Graveyard).unwrap();
    assert!(s.waiting_triggers.is_empty());
    let SpellKind::TriggeredAbility { instructions, .. } = &trigger.kind else {
        panic!()
    };
    let instructions = instructions.clone();
    resolution::begin(&defs, s, trigger, instructions).unwrap();
    assert_eq!(s.state.objects[&watcher].counter_count(MINUS), 5);
    assert_eq!(creature_stats(&defs, &s.state, watcher), Some((2, 2)));
}

#[test]
fn counter_cancellation_and_zero_toughness_are_simultaneous_with_graveyard_arrivals() {
    let defs = Definitions::from([("watcher".into(), creature())]);
    for plus in [5, 6] {
        let s = &mut start(&defs).snapshot;
        let stays = enter(&defs, s, "watcher", A);
        let dies = enter(&defs, s, "watcher", A);
        s.state.add_permanent_counters(stays, PLUS, plus).unwrap();
        s.state.add_permanent_counters(dies, MINUS, 1).unwrap();
        assert_eq!(creature_stats(&defs, &s.state, dies), Some((0, 0)));
        assert!(state_based_actions(&defs, s).unwrap());
        assert!(!s.state.objects.contains_key(&dies));
        let departed = s
            .state
            .objects
            .values()
            .find(|o| o.zone == Graveyard)
            .unwrap();
        assert!(departed.counters.is_empty());
        assert_eq!(s.state.objects[&stays].counter_count(PLUS), 0);
        assert_eq!(s.state.objects[&stays].counter_count(MINUS), 6 - plus);
        assert_eq!(s.waiting_triggers.len(), usize::from(plus == 5));
        if let Some(trigger) = s.waiting_triggers.first() {
            assert_eq!(trigger.kind.source(), Some(stays));
        }
    }
}

#[test]
fn entry_uses_prospective_abilities_and_arrival_uses_restored_abilities() {
    let mut defs = Definitions::from([
        ("watcher".into(), creature()),
        (
            "blanker".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
    ]);
    defs.set_continuous_effects(
        "blanker",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::CreaturesYouControl,
            changes: vec![layers::Change::RemoveAbilities],
        }],
    )
    .unwrap();
    let s = &mut start(&defs).snapshot;
    let early = enter(&defs, s, "watcher", A);
    let blanker = enter(&defs, s, "blanker", A);
    let late = enter(&defs, s, "watcher", A);
    assert_eq!(s.state.objects[&early].counter_count(MINUS), 6);
    assert_eq!(creature_stats(&defs, &s.state, early), Some((1, 1)));
    assert_eq!(s.state.objects[&late].counter_count(MINUS), 0);
    let covered = insert(s, "watcher", A, Hand);
    zones::move_object(&defs, s, covered, Graveyard).unwrap();
    assert!(s.waiting_triggers.is_empty());
    zones::move_object(&defs, s, blanker, Graveyard).unwrap();
    assert_eq!(s.waiting_triggers.len(), 1);
    assert_eq!(s.waiting_triggers[0].kind.source(), Some(early));
}
