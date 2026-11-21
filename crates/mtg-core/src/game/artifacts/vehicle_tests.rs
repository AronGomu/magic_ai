use super::*;
use zones::linked_cards;

const A: Player = Player::One;
const B: Player = Player::Two;
const SOURCE: ObjectId = ObjectId(1);

fn game<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        },
    )
    .unwrap()
}

fn defs() -> Definitions {
    Definitions::from([
        (
            "Vehicle".into(),
            Definition::Vehicle {
                cost: ManaCost::default(),
                crew: 2,
                stats: Stats::ExiledWithSource,
                ability: Some(ArtifactAbility::ExileLinkedGraveyardCards { maximum: 2 }),
            },
        ),
        (
            "Worker".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: Default::default(),
                cost: ManaCost::default(),
                keywords: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
            },
        ),
        (
            "Grave card".into(),
            Definition::BasicLand { mana: Mana::Green },
        ),
    ])
}

fn pass_pair(g: &mut Game<'_>) {
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::Pass).unwrap();
}

fn exile(cards: Vec<ObjectId>) -> Action {
    Action::ActivateArtifactExileCards {
        source: SOURCE,
        cards,
    }
}

fn crew(creatures: Vec<ObjectId>) -> Action {
    Action::Crew {
        source: SOURCE,
        creatures,
    }
}

#[test]
fn vehicle_rechecks_targets_and_counts_only_current_exile_identities() {
    use Zone::*;
    let defs = defs();
    let mut g = game(
        &defs,
        &[
            ("Vehicle", A, Battlefield),
            ("Worker", A, Battlefield),
            ("Worker", A, Battlefield),
            ("Grave card", B, Graveyard),
            ("Grave card", B, Graveyard),
            ("Grave card", B, Exile),
        ],
    );
    let [gone, kept] = [ObjectId(4), ObjectId(5)];
    g.act(A, &exile(vec![gone, kept])).unwrap();
    let hand = zones::move_object(&defs, &mut g.snapshot, gone, Hand).unwrap();
    let returned = zones::move_object(&defs, &mut g.snapshot, hand, Graveyard).unwrap();
    assert_ne!(gone, returned);
    pass_pair(&mut g);
    let link = ExileLink {
        source: SOURCE,
        copy: None,
    };
    let linked: Vec<_> = linked_cards(&g.snapshot.state, link)
        .map(|o| o.id)
        .collect();
    let [linked_id] = linked.as_slice() else {
        panic!("the original identity must be the only exiled target");
    };
    assert_ne!(*linked_id, kept);
    assert_eq!(g.snapshot.state.objects[&returned].zone, Graveyard);
    assert_eq!(g.snapshot.state.objects[&ObjectId(6)].exiled_with, None);

    let worker = ObjectId(2);
    let other_worker = ObjectId(3);
    g.snapshot.tap_unready.extend([SOURCE, worker]);
    g.snapshot
        .state
        .add_counters(SOURCE, CounterKind::PlusOnePlusOne, 1)
        .unwrap();
    g.act(A, &crew(vec![worker, other_worker])).unwrap();
    assert_eq!(creature_stats(&defs, &g.snapshot.state, SOURCE), None);
    pass_pair(&mut g);
    assert_eq!(
        creature_stats(&defs, &g.snapshot.state, SOURCE),
        Some((2, 2))
    );
    let hand = zones::move_object(&defs, &mut g.snapshot, *linked_id, Hand).unwrap();
    let exiled_again = zones::move_object(&defs, &mut g.snapshot, hand, Exile).unwrap();
    assert_eq!(g.snapshot.state.objects[&exiled_again].exiled_with, None);
    assert_eq!(
        creature_stats(&defs, &g.snapshot.state, SOURCE),
        Some((1, 1))
    );
    g.snapshot.state.objects.get_mut(&SOURCE).unwrap().tapped = false;
    assert!(g.artifact_activation_prompt(A, SOURCE).is_err());

    continuous::install(
        &defs,
        &mut g.snapshot,
        SOURCE,
        A,
        continuous::Selection::Source,
        vec![
            layers::Change::RemoveAbilities,
            layers::Change::BaseStats(0, 2),
        ],
        continuous::Duration::UntilCleanup,
    )
    .unwrap();
    assert_eq!(
        creature_stats(&defs, &g.snapshot.state, SOURCE),
        Some((1, 3))
    );
    assert_eq!(g.crew_prompt(A, SOURCE), Err(Error::IllegalObject));
}

#[test]
fn vehicle_crew_counts_current_signed_power_and_rolls_back_failed_costs() {
    use Zone::*;
    let defs = defs();
    let mut g = game(
        &defs,
        &[
            ("Vehicle", A, Battlefield),
            ("Worker", A, Battlefield),
            ("Worker", A, Battlefield),
            ("Worker", A, Battlefield),
            ("Worker", B, Battlefield),
            ("Grave card", B, Graveyard),
        ],
    );
    let [first, second, negative] = [ObjectId(2), ObjectId(3), ObjectId(4)];
    g.snapshot
        .state
        .objects
        .get_mut(&negative)
        .unwrap()
        .temporary_stats = [-2, 0];
    g.snapshot.tap_unready.insert(second);
    let prompt = g.crew_prompt(A, SOURCE).unwrap();
    assert_eq!(prompt.selected_power(&[first, second, negative]), Some(1));
    for invalid in [
        vec![first],
        vec![second, second],
        vec![first, second, negative],
        vec![SOURCE, first, second],
        vec![ObjectId(5), first],
        vec![ObjectId(1000), first],
    ] {
        let before = g.snapshot.clone();
        assert_eq!(g.act(A, &crew(invalid)), Err(Error::Payment));
        assert_eq!(g.snapshot(), &before);
    }
    let original_allocator = g.snapshot.state.next_id;
    g.snapshot.state.next_id = u64::MAX;
    let before = g.snapshot.clone();
    assert_eq!(g.act(A, &crew(vec![first, second])), Err(Error::Capacity));
    assert_eq!(g.snapshot(), &before);
    g.snapshot.state.next_id = original_allocator;
    g.act(A, &exile(vec![ObjectId(6)])).unwrap();
    pass_pair(&mut g);
    g.act(A, &crew(vec![first, second])).unwrap();
    assert!(g.snapshot.state.objects[&SOURCE].tapped);
    assert!(g.snapshot.state.objects[&second].tapped);
    assert!(!g.snapshot.state.objects[&negative].tapped);
    pass_pair(&mut g);
    assert_eq!(
        creature_stats(&defs, &g.snapshot.state, SOURCE),
        Some((1, 1))
    );
}

#[test]
fn vehicle_copies_keep_the_link_and_retarget_to_one_graveyard() {
    use Zone::*;
    let defs = defs();
    let mut g = game(
        &defs,
        &[
            ("Vehicle", A, Battlefield),
            ("Vehicle", A, Battlefield),
            ("Grave card", B, Graveyard),
            ("Grave card", B, Graveyard),
            ("Grave card", A, Graveyard),
            ("Grave card", A, Graveyard),
        ],
    );
    let [first, second, alternate, other] = [ObjectId(3), ObjectId(4), ObjectId(5), ObjectId(6)];
    g.act(A, &exile(vec![first, second])).unwrap();
    let original = g.snapshot.stack[0].clone();
    let before = g.snapshot.clone();
    assert_eq!(
        stack_copy::place(
            &defs,
            &mut g.snapshot,
            B,
            &original,
            "Vehicle",
            stack_copy::NewTargets::Graveyard(&[Some(alternate), None])
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot(), &before);
    stack_copy::place(
        &defs,
        &mut g.snapshot,
        B,
        &original,
        "Vehicle",
        stack_copy::NewTargets::Graveyard(&[Some(alternate), Some(other)]),
    )
    .unwrap();
    pass_pair(&mut g);
    pass_pair(&mut g);
    let link = ExileLink {
        source: SOURCE,
        copy: None,
    };
    assert_eq!(linked_cards(&g.snapshot.state, link).count(), 4);
    assert_eq!(
        linked_cards(
            &g.snapshot.state,
            ExileLink {
                source: ObjectId(2),
                copy: None
            }
        )
        .count(),
        0
    );
    permanent_copy::resolve(&defs, &mut g.snapshot, SOURCE, ObjectId(2), original.object).unwrap();
    let new_link = ExileLink::of(&g.snapshot.state.objects[&SOURCE]);
    assert_ne!(new_link, link);
    assert_eq!(linked_cards(&g.snapshot.state, new_link).count(), 0);
}
