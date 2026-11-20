//! Boseiju through Session, with seat-swapped ordinary human and bot decisions.
use super::*;
use serde_json::json;

const BOSEIJU: &str = "Boseiju, Who Endures";
const ISAMARU: &str = "Isamaru, Hound of Konda";
const LEYLINE: &str = "Leyline of the Void";
const G: [u16; 6] = [0, 0, 0, 0, 1, 0];
const GG: [u16; 6] = [0, 0, 0, 0, 2, 0];
const INPUT: &str = "fixtures/boseiju/channel.json";

#[derive(Deserialize)]
struct Spec {
    opponent_library: Vec<String>,
    activator_library: Vec<String>,
    windows: Vec<Window>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    target: String,
    legends: Vec<String>,
    search: bool,
    find: Option<String>,
}

fn spec() -> Spec {
    serde_json::from_str(include_str!("../../../../fixtures/boseiju/channel.json")).unwrap()
}

fn channel(target: Id, payment: [u16; 6]) -> Action {
    Action::ActivateChannel {
        source: Id(1),
        target: Some(Target::Object(target)),
        payment,
    }
}

fn resolve(choice: ResolutionChoice) -> Action {
    Action::Resolve { choice }
}

fn card(view: &View, name: &str, owner: Player, zone: Zone) -> mtg_core::PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == name && o.owner == owner && o.zone == zone)
        .unwrap_or_else(|| panic!("{name} missing for {owner:?} in {zone:?}"))
        .clone()
}

fn fixture<'a>(
    defs: &'a Definitions,
    setup: Setup,
    name: &str,
    random_outcomes: Vec<u64>,
) -> Fixture<'a> {
    Fixture::from_case(
        defs,
        rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: name.into(),
            source: rules::Source {
                engine: "project-original".into(),
                revision: "Boseiju channel v1".into(),
                file: INPUT.into(),
                method: name.into(),
                license: "project".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes,
            decisions: vec![],
            assertions: vec![],
        },
    )
}

fn prepared(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    let serialized = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&serialized).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    if let Some(dir) = std::env::var_os("BOSEIJU_RECORDINGS") {
        let path = std::path::PathBuf::from(dir).join(format!("{}.json", record.case.name));
        std::fs::write(path, serialized).unwrap();
    }
    record
}

fn announcement(g: &Fixture<'_>, actor: Player) -> ChannelActivationPrompt {
    let before = g.0.inspect().unwrap();
    let revision = g.0.revision;
    let query = Query::ChannelActivation(Id(1));
    let staged = g.0.observe_for_payment(actor, true).unwrap();
    let Some(Prompt::Priority(priority)) = staged.prompt else {
        panic!("expected priority");
    };
    assert_eq!(priority.channel_sources, [Id(1)]);
    for (revision, player) in [
        (revision.wrapping_sub(1), actor),
        (revision, actor.opponent()),
    ] {
        assert!(
            g.0.query_for_payment(revision, player, query.clone(), true)
                .is_err()
        );
    }
    let Prompt::ChannelActivation(prompt) =
        g.0.query_for_payment(revision, actor, query, true).unwrap()
    else {
        panic!("expected a Channel announcement");
    };
    assert_eq!(g.0.inspect().unwrap(), before);
    prompt
}

fn shared_objects(a: Player, window: &Window, spec: &Spec) -> Vec<SetupObject> {
    let b = a.opponent();
    let mut objects = vec![
        object(BOSEIJU, a, Hand),
        object("Forest", a, Battlefield),
        object("Forest", a, Battlefield),
        object("Karakas", a, Battlefield),
        object("Forest", b, Battlefield),
        object(ISAMARU, b, Battlefield),
        object("Wasteland", b, Battlefield),
        object("Torpor Orb", b, Battlefield),
    ];
    if window.target == LEYLINE {
        objects.push(object(LEYLINE, b, Battlefield));
    }
    objects.extend(
        window
            .legends
            .iter()
            .map(|name| object(name, a, Battlefield)),
    );
    objects.extend(
        spec.opponent_library
            .iter()
            .map(|name| object(name, b, Library)),
    );
    objects.extend(
        spec.activator_library
            .iter()
            .map(|name| object(name, a, Library)),
    );
    objects
}

#[test]
fn channel_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let spec = spec();
    for window in &spec.windows {
        let mut projection = None;
        for a in [Player::One, Player::Two] {
            let b = a.opponent();
            let name = format!("{}-{a:?}", window.name);
            let tape = if window.search {
                vec![0; spec.opponent_library.len() - 1 - usize::from(window.find.is_some())]
            } else {
                vec![]
            };
            let mut g = fixture(
                &defs,
                Setup {
                    active: a,
                    life: [20; 2],
                    objects: shared_objects(a, window, &spec),
                },
                &name,
                tape.clone(),
            );
            let actor = g.view(a);
            assert_eq!(actor.state.own_hand[0].card, BOSEIJU);
            assert_eq!(
                actor.characteristics[&Id(1)].supertypes,
                ["Legendary".into()].into()
            );
            assert!(actor.characteristics[&Id(1)].colors.is_empty());
            assert!(!g.view(b).characteristics.contains_key(&Id(1)));
            assert!(actor.turn.is_some());
            let target = card(&actor, &window.target, b, Battlefield).id;
            let announced = announcement(&g, a);
            let generic = u16::from(window.legends.is_empty());
            assert_eq!(announced.cost.generic, generic);
            assert_eq!(announced.cost.required, G);
            let mut expected = vec![Target::Object(Id(7)), Target::Object(Id(8))];
            if window.target == LEYLINE {
                expected.push(Target::Object(Id(9)));
            }
            assert_eq!(announced.targets, Some(expected.clone()));
            let mut legal_targets = expected
                .iter()
                .map(|t| match t {
                    Target::Object(id) => actor.characteristics[id].name.clone(),
                    Target::Player(_) => unreachable!(),
                })
                .collect::<Vec<_>>();
            legal_targets.sort();
            let revision = g.0.revision;
            for invalid in [Id(4), Id(5), Id(6), Id(u64::MAX)] {
                g.reject(a, revision, channel(invalid, GG));
            }
            g.reject(
                a,
                revision,
                Action::ActivateChannel {
                    source: Id(1),
                    target: None,
                    payment: GG,
                },
            );
            g.reject(a, revision, channel(target, [0; 6]));

            tap(&mut g, 2, Mana::Green);
            if generic > 0 {
                g.reject(a, g.0.revision, channel(target, G));
                tap(&mut g, 3, Mana::Green);
            }
            let paid = if generic > 0 { GG } else { G };
            assert_eq!(
                g.0.query(g.0.revision, a, Query::ChannelActivation(Id(1)))
                    .unwrap(),
                Prompt::ChannelActivation(ChannelActivationPrompt {
                    available: paid,
                    ..announced
                })
            );
            g.act(channel(target, paid));
            let source_zone = if window.target == LEYLINE {
                Exile
            } else {
                Graveyard
            };
            for observer in [a, b] {
                let view = g.view(observer);
                let source = card(&view, BOSEIJU, a, source_zone);
                assert_ne!(source.id, Id(1));
                assert!(view.state.own_hand.is_empty());
                assert_eq!(view.mana[a.index()], [0; 6]);
                assert_eq!(card(&view, &window.target, b, Battlefield).id, target);
                assert_eq!(view.stack.len(), 1);
                assert!(matches!(&view.stack[0].kind,
                    SpellKind::TargetedAbility { source, source_card, target: selected, .. }
                    if *source == Id(1) && source_card == BOSEIJU && *selected == Target::Object(target)));
                assert_ne!(view.stack[0].object, source.id);
                assert!(view.cast_colors_this_turn[a.index()].is_empty());
            }
            g.reject(a, g.0.revision, channel(target, paid));
            g.pair();
            assert_eq!(g.game().decision_actor(), Some(b));
            assert_eq!(
                g.0.observe(b).unwrap().prompt,
                Some(Prompt::Resolution(ResolutionPrompt::MaySearchLand {
                    actor: b
                }))
            );
            assert!(g.0.observe(a).unwrap().prompt.is_none());
            assert_eq!(g.game().resolution_prompt(a), Err(Error::Priority));
            let choose = resolve(ResolutionChoice::MaySearchLand {
                search: window.search,
            });
            g.reject(a, g.0.revision, choose.clone());
            g.reject(b, g.0.revision - 1, choose.clone());
            assert_ne!(card(&g.view(b), &window.target, b, Graveyard).id, target);

            let mut candidates = vec![];
            let mut seen_names = vec![];
            let mut private_checkpoint = None;
            g.act(choose);
            if window.search {
                let Some(Prompt::Resolution(ResolutionPrompt::SearchLand {
                    actor,
                    cards,
                    searcher,
                    seen,
                })) = g.0.observe(b).unwrap().prompt
                else {
                    panic!("expected the target controller's search");
                };
                assert_eq!(actor, b);
                assert_eq!(searcher, Some(b));
                assert_eq!(
                    seen.iter().map(|c| &c.card).collect::<Vec<_>>(),
                    spec.opponent_library.iter().collect::<Vec<_>>()
                );
                assert_eq!(
                    cards.iter().map(|c| c.card.as_str()).collect::<Vec<_>>(),
                    ["Volcanic Island", "Forest"]
                );
                private_checkpoint = Some(g.0.game.as_ref().unwrap().log.len());
                for observer in [a, b] {
                    let frame = g.0.observe(observer).unwrap();
                    let view = frame.game.as_ref().unwrap();
                    for entry in &seen {
                        assert!(!view.characteristics.contains_key(&entry.id));
                        assert!(!view.state.public_objects.iter().any(|o| o.id == entry.id));
                    }
                    if observer == a {
                        assert!(frame.prompt.is_none());
                    }
                }
                g.reject(
                    b,
                    g.0.revision,
                    resolve(ResolutionChoice::SearchLand {
                        card: Some(seen[0].id),
                    }),
                );
                g.reject(
                    b,
                    g.0.revision,
                    resolve(ResolutionChoice::SearchLand {
                        card: Some(seen[2].id),
                    }),
                );
                g.reject(
                    b,
                    g.0.revision,
                    resolve(ResolutionChoice::SearchLand { card: Some(Id(4)) }),
                );
                let selected = window
                    .find
                    .as_ref()
                    .map(|name| cards.iter().find(|c| &c.card == name).unwrap().id);
                g.reject(
                    a,
                    g.0.revision,
                    resolve(ResolutionChoice::SearchLand { card: selected }),
                );
                g.act(resolve(ResolutionChoice::SearchLand { card: selected }));
                candidates = cards.into_iter().map(|c| c.card).collect::<Vec<_>>();
                seen_names = seen.into_iter().map(|c| c.card).collect::<Vec<_>>();
                if let Some(selected) = selected {
                    let land = card(&g.view(a), window.find.as_ref().unwrap(), b, Battlefield);
                    assert_ne!(land.id, selected);
                    assert_eq!(land.controller, b);
                    assert!(!land.tapped);
                }
            }
            candidates.sort();
            seen_names.sort();
            assert_eq!(g.game().recorded_random_outcomes(), tape);
            let end = g.view(a);
            assert!(end.stack.is_empty() && end.resolving.is_none());
            let record = prepared(&g);
            if let Some(index) = private_checkpoint {
                let mut tampered = record.clone();
                tampered.checkpoints[index].resolution_prompt = None;
                assert!(rules::verify(&tampered, &defs).is_err());
            }
            let row = json!({
                "legal_targets": legal_targets,
                "activation": {
                    "paid_green": paid[Mana::Green.index()],
                    "source_zone": source_zone,
                    "target_on_battlefield": true,
                    "ability_on_stack": true
                },
                "search": {
                    "offered": true,
                    "accepted": window.search,
                    "candidates": candidates,
                    "seen": seen_names,
                    "shuffles": u8::from(!tape.is_empty())
                },
                "final": {
                    "target_zone": "Graveyard",
                    "found": window.find,
                    "library_sizes": [end.state.library_sizes[a.index()], end.state.library_sizes[b.index()]]
                }
            });
            if let Some(previous) = &projection {
                assert_eq!(&row, previous);
            }
            projection = Some(row);
        }
        if let Some(dir) = std::env::var_os("BOSEIJU_PROJECTIONS") {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", window.name));
            std::fs::write(
                path,
                serde_json::to_vec_pretty(&projection.unwrap()).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn ordinary_land_and_off_turn_bot_channel_replay_for_either_seat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        let mut land = Fixture::new(
            &defs,
            &format!("ordinary-boseiju-{a:?}"),
            a,
            [20; 2],
            vec![
                object(BOSEIJU, a, Hand),
                object("Torpor Orb", b, Battlefield),
            ],
        );
        let Some(Prompt::Priority(menu)) = land.0.observe_for_payment(a, true).unwrap().prompt
        else {
            panic!("expected land play");
        };
        assert_eq!(menu.lands, [Id(1)]);
        assert_eq!(menu.channel_sources, [Id(1)]);
        land.act(Action::PlayLand { land: Id(1) });
        let permanent = card(&land.view(a), BOSEIJU, a, Battlefield);
        assert_ne!(permanent.id, Id(1));
        assert!(!permanent.tapped);
        assert!(land.view(a).stack.is_empty());
        assert_eq!(
            land.game().mana_prompt(a, permanent.id).unwrap().choices,
            [Mana::Green]
        );
        tap(&mut land, permanent.id.0, Mana::Green);
        assert!(card(&land.view(a), BOSEIJU, a, Battlefield).tapped);
        assert_eq!(land.view(a).mana[a.index()], G);
        land.reject(a, land.0.revision, channel(Id(2), G));
        prepared(&land);

        let mut g = fixture(
            &defs,
            Setup {
                active: b,
                life: [20; 2],
                objects: vec![
                    object(BOSEIJU, a, Hand),
                    object("Forest", a, Battlefield),
                    object("Forest", a, Battlefield),
                    object("Torpor Orb", b, Battlefield),
                    object("Volcanic Island", b, Library),
                    object("Lightning Bolt", b, Library),
                ],
            },
            &format!("bot-off-turn-boseiju-{a:?}"),
            vec![],
        );
        g.pass();
        assert_eq!(g.game().decision_actor(), Some(a));
        let prompt = announcement(&g, a);
        assert_eq!(prompt.available, [0; 6]);
        let sources = vec![use_mana(2, Mana::Green), use_mana(3, Mana::Green)];
        let action = channel(Id(4), GG);
        let available = |abilities| Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities,
        };
        let projection =
            g.0.query(g.0.revision, a, available(sources.clone()))
                .unwrap();
        assert!(matches!(projection,
            Prompt::ManaPayment(p) if p.cost == prompt.cost && p.available == GG));
        g.reject(a, g.0.revision, staged(channel(Id(4), G), sources.clone()));
        g.reject(
            a,
            g.0.revision,
            staged(channel(Id(4), GG), vec![sources[0]; 2]),
        );
        g.bot(&staged(action, sources));
        g.pair();
        g.bot(&resolve(ResolutionChoice::MaySearchLand { search: true }));
        g.bot(&resolve(ResolutionChoice::SearchLand { card: Some(Id(5)) }));
        assert_eq!(
            card(&g.view(a), "Volcanic Island", b, Battlefield).controller,
            b
        );
        assert_eq!(prepared(&g).case.decisions.len(), 6);
    }
}

#[test]
fn funding_sacrifices_the_legend_after_the_discount_locks() {
    use continuous::{Selection, StaticEffect};
    use layers::Change;

    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.mark_legendary("Lotus Petal").unwrap();
    defs.set_continuous_effects(
        "Lotus Petal",
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![
                Change::Types {
                    add: [CardType::Creature].into(),
                    remove: Default::default(),
                },
                Change::BaseStats(1, 1),
            ],
        }],
    )
    .unwrap();
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("locked-discount-{a:?}"),
            a,
            [20; 2],
            vec![
                object(BOSEIJU, a, Hand),
                object("Lotus Petal", a, Battlefield),
                object("Torpor Orb", b, Battlefield),
                object("Forest", b, Library),
            ],
        );
        let announcement = announcement(&g, a);
        assert_eq!(announcement.cost.generic, 0);
        assert_eq!(announcement.cost.required, G);
        let action = channel(Id(3), G);
        let abilities = vec![use_mana(2, Mana::Green)];
        let before = g.0.inspect().unwrap();
        let Prompt::ManaPayment(funded) =
            g.0.query(
                g.0.revision,
                a,
                Query::ManaPayment {
                    action: Box::new(action.clone()),
                    abilities: abilities.clone(),
                },
            )
            .unwrap()
        else {
            panic!("expected payment projection");
        };
        assert_eq!(funded.cost, announcement.cost);
        assert_eq!(funded.available, G);
        assert!(funded.mana_sources.is_empty());
        assert_eq!(g.0.inspect().unwrap(), before);
        g.act(staged(action, abilities));
        assert!(g.game().object_faces(Id(2)).is_none());
        card(&g.view(b), "Lotus Petal", a, Graveyard);
        card(&g.view(b), BOSEIJU, a, Graveyard);
        g.pair();
        g.act(resolve(ResolutionChoice::MaySearchLand { search: false }));
        prepared(&g);
    }
}

#[test]
fn counter_and_disappearing_target_prevent_the_search() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in [Player::One, Player::Two] {
        for counter in [true, false] {
            let b = a.opponent();
            let mut g = Fixture::new(
                &defs,
                &format!("boseiju-counter-{counter}-{a:?}"),
                a,
                [20; 2],
                vec![
                    object(BOSEIJU, a, Hand),
                    object("Forest", a, Battlefield),
                    object("Forest", a, Battlefield),
                    object("Wasteland", b, Battlefield),
                    object("Karakas", a, Battlefield),
                    object("Stifle", b, Hand),
                    object("Island", b, Battlefield),
                    object("Forest", b, Library),
                ],
            );
            g.act(staged(
                channel(Id(4), GG),
                vec![use_mana(2, Mana::Green), use_mana(3, Mana::Green)],
            ));
            let ability = g.top(a);
            g.pass();
            if counter {
                let prompt = g.query_cast(b, Id(6));
                assert_eq!(prompt.targets, [Target::Object(ability)]);
                g.act(staged(
                    cast(6, Target::Object(ability), [0, 1, 0, 0, 0, 0]),
                    vec![use_mana(7, Mana::Blue)],
                ));
                g.pair();
                card(&g.view(a), "Wasteland", b, Battlefield);
            } else {
                g.act(Action::ActivateLand {
                    source: Id(4),
                    target: Target::Object(Id(5)),
                });
                g.pair();
                assert_eq!(g.top(a), ability);
                g.pair();
                card(&g.view(a), "Wasteland", b, Graveyard);
                card(&g.view(b), "Karakas", a, Graveyard);
            }
            assert!(g.view(b).stack.is_empty());
            assert_eq!(g.game().resolution_prompt(b), Ok(None));
            assert_eq!(g.view(a).state.library_sizes[b.index()], 1);
            card(&g.view(b), BOSEIJU, a, Graveyard);
            prepared(&g);
        }
    }
}

#[test]
fn legal_indestructible_target_still_offers_search_with_live_library_restrictions() {
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        for blocked in [true, false] {
            let mut defs = mtg_cards::turn_scenario_definitions();
            let restriction = if blocked {
                StaticAbility::CantSearchLibraries(SearchPlayer::Opponent)
            } else {
                StaticAbility::LimitLibrarySearch {
                    player: SearchPlayer::Opponent,
                    cards: 2,
                }
            };
            defs.insert(
                "Search gate".into(),
                Definition::Enchantment {
                    cost: ManaCost::default(),
                    static_abilities: [restriction].into(),
                    enter_triggers: vec![],
                    cast_triggers: vec![],
                },
            );
            // Protection from green permits a colorless land's ability, even
            // when the activator pays for it with green mana.
            defs.set_targeting_restrictions(
                "Darksteel Gargoyle",
                vec![TargetingRestriction::ProtectionFromColors(
                    [Color::Green].into(),
                )],
            )
            .unwrap();
            let mut g = fixture(
                &defs,
                Setup {
                    active: a,
                    life: [20; 2],
                    objects: vec![
                        object(BOSEIJU, a, Hand),
                        object("Forest", a, Battlefield),
                        object("Forest", a, Battlefield),
                        object("Darksteel Gargoyle", b, Battlefield),
                        object("Search gate", a, Battlefield),
                        object("Ponder", b, Library),
                        object("Thundering Falls", b, Library),
                        object("Volcanic Island", b, Library),
                    ],
                },
                &format!("boseiju-indestructible-blocked-{blocked}-{a:?}"),
                if blocked { vec![] } else { vec![0] },
            );
            assert_eq!(
                announcement(&g, a).targets,
                Some(vec![Target::Object(Id(4))])
            );
            g.act(staged(
                channel(Id(4), GG),
                vec![use_mana(2, Mana::Green), use_mana(3, Mana::Green)],
            ));
            g.pair();
            assert_eq!(
                card(&g.view(a), "Darksteel Gargoyle", b, Battlefield).id,
                Id(4)
            );
            if blocked {
                assert!(g.view(a).stack.is_empty());
                assert_eq!(g.game().resolution_prompt(a), Ok(None));
                assert_eq!(g.view(b).state.library_sizes[b.index()], 3);
            } else {
                assert_eq!(g.game().decision_actor(), Some(b));
                g.act(resolve(ResolutionChoice::MaySearchLand { search: true }));
                let Some(ResolutionPrompt::SearchLand { cards, seen, .. }) =
                    g.game().resolution_prompt(b).unwrap()
                else {
                    panic!("expected restricted search");
                };
                assert!(cards.iter().map(|o| o.id).eq([Id(7)]));
                assert!(seen.iter().map(|o| o.id).eq([Id(6), Id(7)]));
                g.reject(
                    b,
                    g.0.revision,
                    resolve(ResolutionChoice::SearchLand { card: Some(Id(8)) }),
                );
                g.act(resolve(ResolutionChoice::SearchLand { card: Some(Id(7)) }));
                assert_eq!(g.game().recorded_random_outcomes(), &[0]);
                let view = g.view(a);
                let land = card(&view, "Thundering Falls", b, Battlefield);
                assert_ne!(land.id, Id(7));
                assert!(land.tapped);
                assert!(view.resolving.is_none());
                assert!(matches!(&view.stack[..],
                    [Spell { kind: SpellKind::TriggeredAbility { source, .. }, .. }] if *source == land.id));
            }
            prepared(&g);
        }
    }
}
