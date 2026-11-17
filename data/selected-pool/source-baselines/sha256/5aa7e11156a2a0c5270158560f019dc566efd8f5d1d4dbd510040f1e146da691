use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn setup(pitch: &str) -> Setup {
    Setup {
        active: A,
        life: [20, 1],
        objects: [
            ("Mountain", A, Zone::Battlefield),
            ("Lightning Bolt", A, Zone::Hand),
            ("Force of Negation", B, Zone::Hand),
            (pitch, B, Zone::Hand),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn bolt(g: &mut Game<'_>) -> Id {
    if g.decision_actor() == Some(B) {
        g.act(B, &Action::Pass).unwrap();
    }
    g.act(A, &Action::TapForMana { source: Id(1) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(2),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    let target = g.observe(A).stack[0].object;
    g.act(A, &Action::Pass).unwrap();
    target
}
fn negate(g: &mut Game<'_>, target: Id, card: Id) -> Result<(), Error> {
    g.act(
        B,
        &Action::CastAlternative {
            spell: Id(3),
            target: Target::Object(target),
            alternative: AlternativePayment::ExileCard { card },
        },
    )
}
#[test]
fn alternate_cost_on_opponents_turn_exiles_blue_card_without_spending_life() {
    let defs = mtg_cards::turn_scenario_definitions();
    for pitch in [
        "Brainstorm",
        "Force of Negation",
        "Force of Will",
        "Hydroblast",
    ] {
        let mut g = Game::with_turns(&defs, &setup(pitch)).unwrap();
        let target = bolt(&mut g);
        assert_eq!(
            g.cast_prompt(B, Id(3)).unwrap().alternative,
            Some(AlternativePrompt::ExileCard {
                life: 0,
                candidates: vec![Id(4)]
            })
        );
        let before = g.snapshot().clone();
        assert_eq!(negate(&mut g, target, Id(3)), Err(Error::Payment));
        assert_eq!(g.snapshot(), &before);
        negate(&mut g, target, Id(4)).unwrap();
        assert_eq!(g.observe(B).state.life, [20, 1]);
        passes(&mut g);
        let v = g.observe(B);
        assert_eq!(v.progress, Progress::Active);
        assert!(v.stack.is_empty());
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Exile && o.id != target)
        );
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Force of Negation" && o.zone == Zone::Graveyard)
        );
    }
}
#[test]
fn alternate_cost_is_forbidden_on_own_turn_but_normal_cost_still_works() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup("Brainstorm");
    input.active = B;
    for _ in 0..3 {
        input.objects.push(SetupObject {
            card: "Island".into(),
            owner: B,
            zone: Zone::Battlefield,
        });
    }
    let mut g = Game::with_turns(&defs, &input).unwrap();
    let target = bolt(&mut g);
    assert_eq!(g.cast_prompt(B, Id(3)), Err(Error::Payment));
    let before = g.snapshot().clone();
    assert_eq!(negate(&mut g, target, Id(4)), Err(Error::Payment));
    assert_eq!(g.snapshot(), &before);
    for source in 5..=7 {
        g.act(B, &Action::TapForMana { source: Id(source) })
            .unwrap();
    }
    assert!(g.cast_prompt(B, Id(3)).unwrap().alternative.is_none());
    g.act(
        B,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(target),
            payment: [0, 3, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let v = g.observe(B);
    assert_eq!(v.state.life, [20, 1]);
    assert!(v.state.own_hand.iter().any(|o| o.id == Id(4)));
    assert!(
        v.state
            .public_objects
            .iter()
            .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Exile)
    );
}
#[test]
fn creature_spells_and_abilities_are_rejected_before_paying_costs() {
    let defs = mtg_cards::turn_scenario_definitions();
    for creature in [true, false] {
        let mut input = setup("Brainstorm");
        input.objects[0].card = if creature { "Forest" } else { "Flooded Strand" }.into();
        input.objects[1].card = "Grizzly Bears".into();
        input.objects.push(SetupObject {
            card: "Forest".into(),
            owner: A,
            zone: Zone::Battlefield,
        });
        let mut g = Game::with_turns(&defs, &input).unwrap();
        if creature {
            for source in [Id(1), Id(5)] {
                g.act(A, &Action::TapForMana { source }).unwrap();
            }
            g.act(
                A,
                &Action::CastCreature {
                    spell: Id(2),
                    payment: [0, 0, 0, 0, 2, 0],
                },
            )
            .unwrap();
        } else {
            g.act(A, &Action::ActivateFetch { source: Id(1) }).unwrap();
        }
        let target = g.observe(A).stack[0].object;
        g.act(A, &Action::Pass).unwrap();
        assert!(g.cast_prompt(B, Id(3)).unwrap().targets.is_empty());
        let before = g.snapshot().clone();
        assert_eq!(negate(&mut g, target, Id(4)), Err(Error::Target));
        assert_eq!(g.snapshot(), &before);
    }
}
#[test]
fn countered_negation_and_lost_target_do_not_exile_the_original_spell() {
    let defs = mtg_cards::turn_scenario_definitions();
    for counter_original in [false, true] {
        let mut input = setup("Brainstorm");
        input.life = [20, 20];
        for (card, zone) in [
            ("Counterspell", Zone::Hand),
            ("Island", Zone::Battlefield),
            ("Island", Zone::Battlefield),
        ] {
            input.objects.push(SetupObject {
                card: card.into(),
                owner: A,
                zone,
            });
        }
        let mut g = Game::with_turns(&defs, &input).unwrap();
        let original = bolt(&mut g);
        negate(&mut g, original, Id(4)).unwrap();
        let target = if counter_original {
            original
        } else {
            g.observe(A).stack[1].object
        };
        g.act(B, &Action::Pass).unwrap();
        for source in [Id(6), Id(7)] {
            g.act(A, &Action::TapForMana { source }).unwrap();
        }
        g.act(
            A,
            &Action::Cast {
                spell: Id(5),
                target: Target::Object(target),
                payment: [0, 2, 0, 0, 0, 0],
            },
        )
        .unwrap();
        passes(&mut g);
        passes(&mut g);
        let v = g.observe(B);
        assert!(v.stack.is_empty());
        assert_eq!(v.state.life, [20, if counter_original { 20 } else { 17 }]);
        let exile: Vec<_> = v
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Exile)
            .map(|o| o.card.as_str())
            .collect();
        assert_eq!(exile, vec!["Brainstorm"]);
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Graveyard)
        );
    }
}
#[test]
fn red_cards_and_lands_cannot_pay_the_alternate_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for pitch in ["Lightning Bolt", "Island", "Volcanic Island"] {
        let mut g = Game::with_turns(&defs, &setup(pitch)).unwrap();
        let target = bolt(&mut g);
        let before = g.snapshot().clone();
        assert_eq!(negate(&mut g, target, Id(4)), Err(Error::Payment));
        assert_eq!(g.snapshot(), &before);
    }
}
