//! Synthetic entry trigger exercises the generic targeted-trigger resolution seam.
//! These definitions are deliberately outside the playable catalog.
use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Tax Token Fixture".into(),
        Definition::TokenCreature {
            additional_types: Default::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            colors: Default::default(),
            subtypes: Default::default(),
            keywords: Default::default(),
            abilities: CreatureAbilities {
                enter_triggers: vec![EntryTrigger::Targeted(Effect::CounterUnlessPay {
                    amount: 1,
                })],
                ..Default::default()
            },
        },
    );
    defs.insert(
        "Create Tax Token Fixture".into(),
        Definition::Spell {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0; 6],
                generic: 0,
                any_color: false,
            },
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::CreateToken {
                token: "Tax Token Fixture".into(),
                may_attach_source: false,
            }],
        },
    );
    defs.insert(
        "Counter Fixture".into(),
        Definition::Instant {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0; 6],
                generic: 0,
                any_color: false,
            },
            effect: Effect::Counter,
        },
    );
    defs
}
fn start(defs: &Definitions) -> Game<'_> {
    let input = Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Lightning Bolt", A, Zone::Hand),
            ("Mountain", A, Zone::Battlefield),
            ("Mountain", A, Zone::Battlefield),
            ("Create Tax Token Fixture", B, Zone::Hand),
            ("Counter Fixture", A, Zone::Hand),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    };
    let mut g = Game::with_turns(defs, &input).unwrap();
    g.act(A, &Action::TapForMana { source: Id(2) }).unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: Id(1),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::CastSpell {
            spell: Id(4),
            payment: [0; 6],
        },
    )
    .unwrap();
    pair(&mut g);
    let p = g.trigger_target_prompt(B).unwrap().unwrap();
    assert_eq!(p.minimum, 1);
    let target = g.observe(A).stack[0].object;
    g.act(
        B,
        &Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: Some(Target::Object(target)),
        },
    )
    .unwrap();
    g
}
#[test]
fn targeted_entry_tax_offers_payment_to_the_target_spell_controller() {
    let defs = definitions();
    for pay in [false, true] {
        let mut g = start(&defs);
        pair(&mut g);
        let ResolutionPrompt::PayMana { actor, cost, .. } =
            g.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(actor, A);
        assert_eq!(cost.generic, 1);
        assert_eq!(g.decision_actor(), Some(A));
        let before = g.snapshot().clone();
        for (actor, action) in [
            (
                B,
                Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None },
                },
            ),
            (A, Action::Pass),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some([0; 6]),
                    },
                },
            ),
        ] {
            assert!(g.act(actor, &action).is_err());
            assert_eq!(g.snapshot(), &before);
        }
        if pay {
            g.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::TapMana {
                        source: Id(3),
                        mana: Mana::Red,
                    },
                },
            )
            .unwrap();
        }
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: pay.then_some([0, 0, 0, 1, 0, 0]),
                },
            },
        )
        .unwrap();
        assert!(g.observe(A).resolving.is_none());
        if pay {
            pair(&mut g);
        }
        let v = g.observe(A);
        assert_eq!(v.state.life, [20, if pay { 17 } else { 20 }]);
        assert!(v.stack.is_empty());
        assert!(
            v.state
                .public_objects
                .iter()
                .any(|o| o.card == "Tax Token Fixture" && o.zone == Zone::Battlefield)
        );
    }
}
#[test]
fn targeted_entry_tax_with_a_removed_spell_does_not_request_payment() {
    let defs = definitions();
    let mut g = start(&defs);
    let target = g.observe(A).stack[0].object;
    assert_eq!(g.decision_actor(), Some(A));
    g.act(
        A,
        &Action::Cast {
            spell: Id(5),
            target: Target::Object(target),
            payment: [0; 6],
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.observe(A).resolving.is_none());
    assert_eq!(g.observe(A).state.life, [20, 20]);
}
