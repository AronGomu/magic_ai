//! Exercise the search-exile rule before registering its printed consumer.
use super::*;

const EXILER: &str = "Search Exiler Fixture";
const TUTOR: &str = "Search To Top Fixture";

#[test]
fn search_exile_transfers_private_search_and_grants_paid_play_until_the_card_leaves() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        EXILER.into(),
        Definition::Creature {
            cost: ManaCost::default(),
            additional_types: Default::default(),
            stats: Stats::Fixed {
                power: 3,
                toughness: 2,
            },
            keywords: Default::default(),
            abilities: CreatureAbilities {
                static_abilities: [StaticAbility::ExileCardsFoundInOpponentsLibrarySearches].into(),
                ..Default::default()
            },
        },
    );
    defs.insert(
        TUTOR.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            instructions: vec![Instruction::SearchLibraryShuffleTop],
        },
    );
    for searcher in [Player::One, Player::Two] {
        let finder = searcher.opponent();
        for fetch in [false, true] {
            let mut g = Fixture::new(
                &defs,
                &format!("search-exile-{searcher:?}-{fetch}"),
                searcher,
                [20; 2],
                vec![
                    object(EXILER, finder, Battlefield),
                    object(
                        if fetch { "Flooded Strand" } else { TUTOR },
                        searcher,
                        if fetch { Battlefield } else { Hand },
                    ),
                    object(
                        if fetch { "Island" } else { "Lightning Bolt" },
                        searcher,
                        Library,
                    ),
                    object("Mountain", finder, Battlefield),
                    object("Forest", finder, Library),
                    object("Mountain", searcher, Battlefield),
                    object("Lightning Bolt", searcher, Hand),
                ],
            );
            if fetch {
                g.act(Action::ActivateFetch { source: Id(2) });
            } else {
                g.act(Action::CastSpell {
                    spell: Id(2),
                    payment: [0; 6],
                });
            }
            g.pair();
            let prompt = g.0.observe(finder).unwrap().prompt;
            assert!(g.0.observe(searcher).unwrap().prompt.is_none());
            let choice = match prompt {
                Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, seen, .. }))
                    if fetch =>
                {
                    assert_eq!((cards[0].id, seen[0].id), (Id(3), Id(3)));
                    ResolutionChoice::SearchLand { card: Some(Id(3)) }
                }
                Some(Prompt::Resolution(ResolutionPrompt::SearchLibrary { cards, .. }))
                    if !fetch =>
                {
                    assert_eq!(cards[0].id, Id(3));
                    ResolutionChoice::SearchLibrary { card: Some(Id(3)) }
                }
                _ => panic!("expected the private search prompt"),
            };
            g.reject(
                searcher,
                g.0.revision,
                Action::Resolve {
                    choice: choice.clone(),
                },
            );
            g.act(Action::Resolve { choice });

            let view = g.view(finder);
            let (&exiled, &beneficiary) = view.found_card_play_permissions.iter().next().unwrap();
            assert_eq!(beneficiary, finder);
            assert_ne!(exiled, Id(3));
            assert!(
                view.state.public_objects.iter().any(|card| {
                    card.id == exiled && card.zone == Exile && card.owner == searcher
                })
            );
            g.act(staged(
                cast(7, Target::Object(Id(1)), [0, 0, 0, 1, 0, 0]),
                vec![use_mana(6, Mana::Red)],
            ));
            g.pair();
            assert!(!g.view(finder).characteristics.contains_key(&Id(1)));

            for _ in 0..40 {
                let actor = g.game().decision_actor().unwrap();
                let turn = g.view(actor).turn.unwrap();
                if (turn.active, turn.step) == (finder, Step::PrecombatMain) {
                    break;
                }
                match g.0.observe(actor).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => g.pass(),
                    Prompt::Turn(TurnPrompt::Attackers(_)) => {
                        g.act(Action::DeclareAttackers { attackers: vec![] });
                    }
                    prompt => panic!("unexpected prompt before finder main phase: {prompt:?}"),
                }
            }
            assert_eq!(g.view(finder).turn.unwrap().number, 2);
            assert_eq!(
                g.view(finder).found_card_play_permissions.get(&exiled),
                Some(&finder)
            );
            if fetch {
                g.act(Action::PlayLand { land: exiled });
                assert!(g.view(finder).state.public_objects.iter().any(|card| {
                    card.card == "Island"
                        && card.zone == Battlefield
                        && card.owner == searcher
                        && card.controller == finder
                }));
            } else {
                let spell = || Action::Cast {
                    spell: exiled,
                    target: Target::Player(searcher),
                    payment: [0, 0, 0, 1, 0, 0],
                };
                let prompt = g.query_cast(finder, exiled);
                assert_eq!(prompt.cost.required, [0, 0, 0, 1, 0, 0]);
                g.reject(
                    finder,
                    g.0.revision,
                    Action::Cast {
                        spell: exiled,
                        target: Target::Player(searcher),
                        payment: [0; 6],
                    },
                );
                g.act(staged(spell(), vec![use_mana(4, Mana::Red)]));
                g.pair();
                assert_eq!(g.view(finder).state.life[searcher.index()], 17);
            }
            assert!(g.view(finder).found_card_play_permissions.is_empty());
            g.replay_to("SEARCH_EXILE_EVIDENCE_DIR");
        }
    }
}
