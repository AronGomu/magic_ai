use super::*;
use crate::Zone::{Battlefield, Exile, Graveyard};
use layers::Change;

const A: Player = Player::One;
const B: Player = Player::Two;
const SIX: [u16; 6] = [0, 0, 0, 0, 0, 6];

fn id(value: u64) -> ObjectId {
    ObjectId(value)
}

fn artifact(
    ability: Option<ArtifactAbility>,
    abilities: impl IntoIterator<Item = StaticAbility>,
) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities: abilities.into_iter().collect(),
        ability,
    }
}

fn defs() -> Definitions {
    Definitions::from([
        (
            "Vacuum".into(),
            artifact(
                Some(ArtifactAbility::LinkedExile {
                    return_cost: ManaCost {
                        generic: 6,
                        ..Default::default()
                    },
                    add_subtype: "Spirit".into(),
                    base_stats: [1, 1],
                    counter: CounterKind::Flying,
                }),
                [],
            ),
        ),
        ("Copy".into(), artifact(None, [])),
        (
            "Creature".into(),
            Definition::CreatureFixture {
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 4,
                },
            },
        ),
        (
            "Priest".into(),
            artifact(None, [StaticAbility::ExileUncastCreatureEntry]),
        ),
    ])
}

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

fn pass_pair(g: &mut Game<'_>) {
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::Pass).unwrap();
}

fn activate(g: &mut Game<'_>, source: ObjectId, target: ObjectId) {
    g.act(
        A,
        &Action::ActivateArtifactExile {
            source,
            card: target,
        },
    )
    .unwrap();
}

fn pay_return(g: &mut Game<'_>, source: ObjectId) {
    g.snapshot.mana[A.index()] = SIX;
    g.snapshot.state.objects.get_mut(&source).unwrap().tapped = false;
    g.act(
        A,
        &Action::ActivateArtifactReturn {
            source,
            payment: SIX,
        },
    )
    .unwrap();
    pass_pair(g);
}

#[test]
fn return_requires_main_phase_empty_stack_and_shared_activation_permissions() {
    let mut defs = defs();
    defs.insert(
        "Rod".into(),
        artifact(None, [StaticAbility::CantActivateArtifactAbilities]),
    );
    let mut g = game(
        &defs,
        &[
            ("Vacuum", A, Battlefield),
            ("Vacuum", A, Battlefield),
            ("Creature", B, Graveyard),
            ("Rod", B, Battlefield),
        ],
    );
    g.snapshot.mana[A.index()] = SIX;
    let exile = Action::ActivateArtifactExile {
        source: id(1),
        card: id(3),
    };
    let release = Action::ActivateArtifactReturn {
        source: id(2),
        payment: SIX,
    };
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &exile), Err(Error::IllegalObject));
    assert_eq!(g.act(A, &release), Err(Error::IllegalObject));
    assert_eq!(g.snapshot(), &before);
    zones::move_object(&defs, &mut g.snapshot, id(4), Graveyard).unwrap();
    g.act(A, &exile).unwrap();
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &release), Err(Error::Timing));
    assert_eq!(g.snapshot(), &before);
    pass_pair(&mut g);
    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &release), Err(Error::Timing));
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn the_same_physical_card_gets_fresh_graveyard_and_exile_identities() {
    let defs = defs();
    let mut g = game(
        &defs,
        &[
            ("Vacuum", A, Battlefield),
            ("Vacuum", A, Battlefield),
            ("Creature", B, Graveyard),
        ],
    );
    activate(&mut g, id(1), id(3));
    let briefly_exiled = zones::move_object(&defs, &mut g.snapshot, id(3), Exile).unwrap();
    let new_graveyard =
        zones::move_object(&defs, &mut g.snapshot, briefly_exiled, Graveyard).unwrap();
    pass_pair(&mut g);
    assert!(g.snapshot.stack.is_empty());
    assert_eq!(g.snapshot.state.objects[&new_graveyard].zone, Graveyard);
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .all(|o| o.exiled_with.is_none())
    );

    activate(&mut g, id(2), new_graveyard);
    pass_pair(&mut g);
    let linked = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.zone == Exile)
        .unwrap();
    assert_eq!(linked.exiled_with.unwrap().source, id(2));
    let linked = linked.id;
    let reexiled = zones::move_object(&defs, &mut g.snapshot, linked, Exile).unwrap();
    assert_ne!(reexiled, linked);
    assert!(g.snapshot.state.objects[&reexiled].exiled_with.is_none());
    assert!(
        g.artifact_return_prompt_for_payment(A, id(1), true)
            .is_err()
    );
    pay_return(&mut g, id(2));
    assert_eq!(g.snapshot.state.objects[&reexiled].zone, Exile);
}

#[test]
fn stack_copies_keep_the_link_and_permanent_copies_get_their_own_pairs() {
    let defs = defs();
    let mut g = game(
        &defs,
        &[
            ("Vacuum", A, Battlefield),
            ("Copy", A, Battlefield),
            ("Creature", A, Graveyard),
            ("Creature", B, Graveyard),
            ("Creature", B, Graveyard),
        ],
    );
    activate(&mut g, id(1), id(3));
    let original = g.snapshot.stack[0].clone();
    stack_copy::copy_single(
        &defs,
        &mut g.snapshot,
        B,
        &original,
        "Vacuum",
        Some(Target::Object(id(4))),
    )
    .unwrap();
    pass_pair(&mut g);
    pass_pair(&mut g);
    permanent_copy::resolve(&defs, &mut g.snapshot, id(2), id(1), id(100)).unwrap();
    assert!(
        g.artifact_return_prompt_for_payment(A, id(2), true)
            .unwrap()
            .creatures
            .is_empty()
    );
    activate(&mut g, id(2), id(5));
    let from_first_copy = ExileLink::of(&g.snapshot.state.objects[&id(2)]);
    permanent_copy::resolve(&defs, &mut g.snapshot, id(2), id(1), id(101)).unwrap();
    pass_pair(&mut g);
    g.snapshot.state.objects.get_mut(&id(2)).unwrap().tapped = false;
    assert!(
        g.artifact_return_prompt_for_payment(A, id(2), true)
            .unwrap()
            .creatures
            .is_empty()
    );
    assert_eq!(
        linked_creatures(&defs, &g.snapshot, from_first_copy).len(),
        1
    );

    pay_return(&mut g, id(1));
    let entrants: Vec<_> = g
        .snapshot
        .state
        .objects
        .values()
        .filter(|o| o.card == "Creature" && o.zone == Battlefield)
        .collect();
    assert_eq!(entrants.len(), 2);
    assert!(
        entrants
            .iter()
            .all(|o| o.controller == A && o.counters[&CounterKind::Flying] == 1)
    );
    assert_eq!(
        linked_creatures(&defs, &g.snapshot, from_first_copy).len(),
        1
    );
}

#[test]
fn redirected_sacrifice_and_entry_replacement_preserve_zone_boundaries() {
    let mut defs = defs();
    defs.insert("Replacement".into(), artifact(None, []));
    defs.set_graveyard_replacements(
        "Replacement",
        vec![GraveyardReplacement {
            player: ReplacementPlayer::Opponent,
            include_tokens: true,
            counter: None,
        }],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("Vacuum", A, Battlefield),
            ("Replacement", B, Battlefield),
            ("Priest", B, Battlefield),
            ("Creature", B, Graveyard),
        ],
    );
    activate(&mut g, id(1), id(4));
    pass_pair(&mut g);
    let cards = linked_creatures(
        &defs,
        &g.snapshot,
        ExileLink::of(&g.snapshot.state.objects[&id(1)]),
    );
    assert_eq!(cards.len(), 1);
    pay_return(&mut g, id(1));
    let objects = &g.snapshot.state.objects;
    assert!(!objects.contains_key(&cards[0]));
    assert_eq!(objects.values().filter(|o| o.zone == Exile).count(), 2);
    assert!(
        objects.values().filter(|o| o.zone == Exile).all(|o| {
            o.exiled_with.is_none() && o.counters.is_empty() && o.owner == o.controller
        })
    );
}

#[test]
fn entry_changes_and_counters_follow_the_new_permanent_but_are_not_copiable() {
    let defs = defs();
    let mut g = game(
        &defs,
        &[
            ("Vacuum", A, Battlefield),
            ("Copy", A, Battlefield),
            ("Creature", B, Graveyard),
        ],
    );
    activate(&mut g, id(1), id(3));
    pass_pair(&mut g);
    pay_return(&mut g, id(1));
    let entrant = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "Creature" && o.zone == Battlefield)
        .unwrap()
        .id;
    let values = |g: &Game<'_>, object| g.observe(A).characteristics[&object].clone();
    assert_eq!(values(&g, entrant).stats, Some((1, 1)));
    assert!(
        values(&g, entrant).subtypes.contains("Spirit")
            && values(&g, entrant).abilities.contains("Flying")
    );
    assert!(!continuous::tap_ready(&defs, &g.snapshot, entrant));
    permanent_copy::resolve(&defs, &mut g.snapshot, id(2), entrant, id(100)).unwrap();
    assert_eq!(values(&g, id(2)).stats, Some((3, 4)));
    assert!(
        !values(&g, id(2)).subtypes.contains("Spirit")
            && !values(&g, id(2)).abilities.contains("Flying")
    );

    continuous::install(
        &defs,
        &mut g.snapshot,
        id(2),
        A,
        continuous::Selection::Object(entrant),
        vec![Change::RemoveAbilities, Change::BaseStats(2, 5)],
        continuous::Duration::Indefinite,
    )
    .unwrap();
    assert_eq!(values(&g, entrant).stats, Some((2, 5)));
    assert!(!values(&g, entrant).abilities.contains("Flying"));
    assert_eq!(
        g.snapshot.state.objects[&entrant].counters[&CounterKind::Flying],
        1
    );
    g.snapshot
        .state
        .add_permanent_counters(entrant, CounterKind::Flying, 1)
        .unwrap();
    assert!(values(&g, entrant).abilities.contains("Flying"));

    let graveyard = zones::move_object(&defs, &mut g.snapshot, entrant, Graveyard).unwrap();
    let back = entries::enter_battlefield(&defs, &mut g.snapshot, graveyard)
        .unwrap()
        .unwrap();
    assert_eq!(values(&g, back).stats, Some((3, 4)));
    assert!(
        !values(&g, back).subtypes.contains("Spirit")
            && !values(&g, back).abilities.contains("Flying")
    );
    assert_eq!(g.snapshot.state.objects[&back].controller, B);
}
