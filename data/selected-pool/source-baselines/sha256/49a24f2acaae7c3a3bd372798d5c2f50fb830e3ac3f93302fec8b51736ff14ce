use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn setup(fetch: &str, library: &[&str], life: i32) -> Setup {
    let mut objects = vec![SetupObject {
        card: fetch.into(),
        owner: A,
        zone: Zone::Battlefield,
    }];
    objects.extend(library.iter().map(|n| SetupObject {
        card: (*n).into(),
        owner: A,
        zone: Zone::Library,
    }));
    Setup {
        active: A,
        life: [life, 20],
        objects,
    }
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let actor = g.decision_actor().unwrap();
        g.act(actor, &Action::Pass).unwrap();
    }
}
fn activate(g: &mut Game<'_>) {
    g.act(A, &Action::ActivateFetch { source: Id(1) }).unwrap();
}
fn search(g: &mut Game<'_>, card: Option<Id>) -> Result<(), Error> {
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::SearchLand { card },
        },
    )
}
#[test]
fn all_fetches_search_either_type_including_duals_but_not_other_fetches() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (fetch, matches) in [
        ("Flooded Strand", vec!["Plains", "Island", "Tundra"]),
        ("Polluted Delta", vec!["Island", "Swamp", "Tundra"]),
        ("Bloodstained Mire", vec!["Swamp", "Mountain"]),
        ("Wooded Foothills", vec!["Mountain", "Forest"]),
        ("Windswept Heath", vec!["Plains", "Forest", "Tundra"]),
        ("Marsh Flats", vec!["Plains", "Swamp", "Tundra"]),
        ("Scalding Tarn", vec!["Island", "Mountain", "Tundra"]),
        ("Verdant Catacombs", vec!["Swamp", "Forest"]),
        ("Arid Mesa", vec!["Plains", "Mountain", "Tundra"]),
        ("Misty Rainforest", vec!["Island", "Forest", "Tundra"]),
    ] {
        let mut g = Game::with_turns_and_random(
            &defs,
            &setup(
                fetch,
                &[
                    "Plains",
                    "Island",
                    "Swamp",
                    "Mountain",
                    "Forest",
                    "Tundra",
                    "Polluted Delta",
                ],
                20,
            ),
            &[0; 10],
        )
        .unwrap();
        activate(&mut g);
        assert_eq!(g.observe(A).state.life, [19, 20]);
        let ability = g.observe(A).stack[0].object;
        assert!(
            !g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == ability)
        );
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == fetch && o.zone == Zone::Graveyard)
        );
        passes(&mut g);
        assert!(g.resolution_prompt(B).is_err());
        assert!(g.priority_prompt(A).is_err());
        let ResolutionPrompt::SearchLand { cards, .. } = g.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(
            cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
            matches
        );
        let chosen = cards[0].id;
        search(&mut g, Some(chosen)).unwrap();
        assert!(g.observe(A).stack.is_empty());
        assert!(g.observe(A).resolving.is_none());
        assert_eq!(g.observe(A).state.library_sizes[0], 6);
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.zone == Zone::Battlefield && !o.tapped && o.id != chosen)
        );
        assert_eq!(g.observe(A).turn.unwrap().lands_played, 0);
    }
}
#[test]
fn failing_to_find_is_legal_and_shuffle_is_still_mandatory() {
    let defs = mtg_cards::turn_scenario_definitions();
    for library in [vec![], vec!["Island"], vec!["Island", "Tundra"]] {
        let mut g =
            Game::with_turns_and_random(&defs, &setup("Flooded Strand", &library, 20), &[0; 2])
                .unwrap();
        activate(&mut g);
        passes(&mut g);
        search(&mut g, None).unwrap();
        assert_eq!(g.observe(A).state.library_sizes[0], library.len());
        assert!(g.observe(A).resolving.is_none());
    }
    let mut g = Game::with_turns_and_random(
        &defs,
        &setup("Flooded Strand", &["Island", "Tundra"], 20),
        &[],
    )
    .unwrap();
    activate(&mut g);
    passes(&mut g);
    let before = g.snapshot().clone();
    assert!(matches!(search(&mut g, None), Err(Error::Random(_))));
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn illegal_search_and_mid_shuffle_failure_leave_everything_unchanged() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns_and_random(
        &defs,
        &setup(
            "Flooded Strand",
            &["Island", "Forest", "Mountain", "Tundra"],
            20,
        ),
        &[0],
    )
    .unwrap();
    activate(&mut g);
    passes(&mut g);
    let before = g.snapshot().clone();
    assert!(search(&mut g, Some(Id(3))).is_err());
    assert_eq!(g.snapshot(), &before);
    assert!(matches!(search(&mut g, Some(Id(2))), Err(Error::Random(_))));
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn paying_last_life_loses_before_search_and_activation_revalidates_source() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup("Flooded Strand", &["Island"], 1)).unwrap();
    activate(&mut g);
    assert_eq!(g.observe(A).progress, Progress::Winner(B));
    assert!(g.resolution_prompt(A).is_err());
    let mut g = Game::with_turns(&defs, &setup("Flooded Strand", &["Island"], 20)).unwrap();
    let before = g.snapshot().clone();
    assert!(g.act(B, &Action::ActivateFetch { source: Id(1) }).is_err());
    assert_eq!(g.snapshot(), &before);
    activate(&mut g);
    let before = g.snapshot().clone();
    assert!(g.act(A, &Action::ActivateFetch { source: Id(1) }).is_err());
    assert_eq!(g.snapshot(), &before);
}
#[test]
fn counterspell_cannot_target_ability_but_stifle_can_and_costs_stay_paid() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Flooded Strand", &["Island"], 20);
    for (card, zone) in [
        ("Island", Zone::Battlefield),
        ("Island", Zone::Battlefield),
        ("Counterspell", Zone::Hand),
        ("Stifle", Zone::Hand),
    ] {
        input.objects.push(SetupObject {
            card: card.into(),
            owner: B,
            zone,
        });
    }
    let mut g = Game::with_turns(&defs, &input).unwrap();
    activate(&mut g);
    let ability = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    for id in [3, 4] {
        g.act(B, &Action::TapForMana { source: Id(id) }).unwrap();
    }
    assert!(g.cast_prompt(B, Id(5)).unwrap().targets.is_empty());
    assert_eq!(
        g.cast_prompt(B, Id(6)).unwrap().targets,
        vec![Target::Object(ability)]
    );
    let before = g.snapshot().clone();
    assert!(
        g.act(
            B,
            &Action::Cast {
                spell: Id(5),
                target: Target::Object(ability),
                payment: [0, 2, 0, 0, 0, 0]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    g.act(
        B,
        &Action::Cast {
            spell: Id(6),
            target: Target::Object(ability),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    assert_eq!(g.observe(A).state.life[0], 19);
    assert_eq!(g.observe(A).state.library_sizes[0], 1);
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Flooded Strand")
            .count(),
        1
    );
}
