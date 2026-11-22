use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            SetupObject {
                card: "Plains".into(),
                owner: A,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "Swords to Plowshares".into(),
                owner: A,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "Grizzly Bears".into(),
                owner: B,
                zone: Zone::Battlefield,
            },
        ],
    }
}
fn cast(g: &mut Game<'_>, target: Id) {
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(2),
            target: Target::Object(target),
            payment: [1, 0, 0, 0, 0, 0],
        },
    )
    .unwrap();
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
#[test]
fn exile_ignores_indestructible_and_life_gain_is_nonnegative_power_not_toughness() {
    for power in [-2, 0, 2, 6] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        defs.insert(
            "Grizzly Bears".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power,
                    toughness: 7,
                },
                keywords: [Keyword::Indestructible].into(),
            },
        );
        for controller in [A, B] {
            let mut input = setup();
            input.objects[2].owner = controller;
            let mut g = Game::with_turns(&defs, &input).unwrap();
            cast(&mut g, Id(3));
            assert_eq!(g.observe(A).state.life, [20, 20]);
            passes(&mut g);
            let view = g.observe(A);
            let mut life = [20, 20];
            life[controller.index()] += i32::from(power.max(0));
            assert_eq!(view.state.life, life);
            let exiled = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Grizzly Bears")
                .unwrap();
            assert_eq!(exiled.zone, Zone::Exile);
            assert_ne!(exiled.id, Id(3));
            assert!(view.creatures.is_empty());
            assert!(view.stack.is_empty());
        }
    }
}
#[test]
fn targeting_and_payment_are_revalidated_without_committing_partial_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.push(SetupObject {
        card: "Craw Wurm".into(),
        owner: B,
        zone: Zone::Hand,
    });
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::Cast {
                spell: Id(2),
                target: Target::Object(Id(3)),
                payment: [1, 0, 0, 0, 0, 0]
            }
        ),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot(), &before);
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(2)).unwrap().targets,
        vec![Target::Object(Id(3))]
    );
    for target in [
        Target::Player(B),
        Target::Object(Id(1)),
        Target::Object(Id(4)),
        Target::Object(Id(99)),
    ] {
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                A,
                &Action::Cast {
                    spell: Id(2),
                    target,
                    payment: [1, 0, 0, 0, 0, 0]
                }
            ),
            Err(Error::Target)
        );
        assert_eq!(g.snapshot(), &before);
    }
}
#[test]
fn creature_killed_in_response_is_not_exiled_and_no_life_is_gained() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.objects.extend([
        SetupObject {
            card: "Mountain".into(),
            owner: B,
            zone: Zone::Battlefield,
        },
        SetupObject {
            card: "Lightning Bolt".into(),
            owner: B,
            zone: Zone::Hand,
        },
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    cast(&mut g, Id(3));
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(4) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(Id(3)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    passes(&mut g);
    let view = g.observe(A);
    assert_eq!(view.state.life, [20, 20]);
    assert!(view.stack.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .all(|o| o.zone != Zone::Exile)
    );
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Grizzly Bears" && o.zone == Zone::Graveyard)
    );
}
#[test]
fn power_is_read_at_resolution_before_the_removal_spell_enters_graveyard() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Grizzly Bears".into(),
        Definition::Creature {
            additional_types: Default::default(),
            abilities: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::GraveyardCardTypes {
                power_offset: 0,
                toughness_offset: 1,
                controller_only: false,
            },
            keywords: Default::default(),
        },
    );
    let mut input = setup();
    input.objects.extend([
        SetupObject {
            card: "Wasteland".into(),
            owner: B,
            zone: Zone::Battlefield,
        },
        SetupObject {
            card: "Tundra".into(),
            owner: A,
            zone: Zone::Battlefield,
        },
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    cast(&mut g, Id(3));
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::ActivateLand {
            source: Id(4),
            target: Target::Object(Id(5)),
        },
    )
    .unwrap();
    passes(&mut g);
    assert_eq!(g.observe(A).creatures[0].power, 1);
    passes(&mut g);
    // Only Land was in a graveyard at exile; Swords becomes Instant afterward.
    assert_eq!(g.observe(A).state.life, [20, 21]);
}
#[test]
fn exiling_attacker_removes_it_from_combat_before_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup();
    input.active = B;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    passes(&mut g);
    passes(&mut g);
    g.act(
        B,
        &Action::DeclareAttackers {
            attackers: vec![Id(3)],
        },
    )
    .unwrap();
    g.act(B, &Action::Pass).unwrap();
    cast(&mut g, Id(3));
    passes(&mut g);
    assert!(g.observe(A).turn.unwrap().combat.attackers.is_empty());
    assert_eq!(g.observe(A).state.life, [20, 22]);
}
