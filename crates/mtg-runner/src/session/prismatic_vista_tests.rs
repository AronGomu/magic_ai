//! The Vista uses the ordinary fetch decision and a Basic supertype filter.
use super::*;

#[test]
fn vista_searches_for_basic_lands_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for find in [false, true] {
            let name = format!("prismatic-vista-{actor:?}-{find}");
            let random_outcomes = vec![0; if find { 3 } else { 4 }];
            let mut game = Fixture::from_case(
                &defs,
                rules::Case {
                    schema: 5,
                    flow: rules::Flow::Turns,
                    source: rules::Source {
                        engine: "project-original".into(),
                        revision: "C03 Prismatic Vista v1".into(),
                        file: file!().into(),
                        method: name.clone(),
                        license: "project".into(),
                    },
                    name,
                    opening: None,
                    setup: Some(Setup {
                        active: actor,
                        life: [20; 2],
                        objects: vec![
                            object("Prismatic Vista", actor, Battlefield),
                            object("Snow-Covered Island", actor, Library),
                            object("Swamp", actor, Library),
                            object("Watery Grave", actor, Library),
                            object("Dryad Arbor", actor, Library),
                            object("Ponder", actor, Library),
                            object("Island", opponent, Library),
                        ],
                    }),
                    random_outcomes: random_outcomes.clone(),
                    decisions: vec![],
                    assertions: vec![],
                },
            );
            let Some(Prompt::Priority(prompt)) = game.0.observe(actor).unwrap().prompt else {
                panic!("expected priority");
            };
            assert_eq!(prompt.fetch_sources, [Id(1)]);
            game.act(Action::ActivateFetch { source: Id(1) });
            let view = game.view(actor);
            assert_eq!(view.state.life[actor.index()], 19);
            assert!(view.state.public_objects.iter().any(|object| {
                object.card == "Prismatic Vista" && object.zone == Graveyard && object.id != Id(1)
            }));
            game.pair();

            let Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, .. })) =
                game.0.observe(actor).unwrap().prompt
            else {
                panic!("expected the private basic land search");
            };
            assert!(game.0.observe(opponent).unwrap().prompt.is_none());
            assert_eq!(
                cards.iter().map(|card| card.id).collect::<Vec<_>>(),
                [Id(2), Id(3)]
            );
            let select = |card| Action::Resolve {
                choice: ResolutionChoice::SearchLand { card },
            };
            for id in [Id(4), Id(5), Id(6), Id(7)] {
                game.reject(actor, game.0.revision, select(Some(id)));
            }
            game.act(select(find.then_some(Id(2))));
            assert_eq!(game.game().recorded_random_outcomes(), random_outcomes);
            let view = game.view(actor);
            assert_eq!(
                view.state.public_objects.iter().any(|object| {
                    object.card == "Snow-Covered Island"
                        && object.zone == Battlefield
                        && object.id != Id(2)
                        && !object.tapped
                }),
                find
            );
            game.replay_to("PRISMATIC_VISTA_EVIDENCE_DIR");
        }
    }
}
