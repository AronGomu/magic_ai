//! Frozen Wail windows through Session, with both permitted replay observations.
use super::*;
use serde_json::{Value, json};

const WAIL: &str = "Wail of the Forgotten";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const UB: [u16; 6] = [0, 1, 1, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    permanent_cards: usize,
    modes: Vec<usize>,
    permanent: Option<String>,
    #[serde(default)]
    owns_permanent: bool,
    #[serde(default)]
    remove_permanent: bool,
    hand: Vec<String>,
    discard: Option<String>,
    library: Vec<String>,
    keep: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    permanent_cards: usize,
    extra: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let mut objects = vec![
        object(WAIL, actor, Hand),
        object("Island", actor, Battlefield),
        object("Swamp", actor, Battlefield),
        object("Lightning Bolt", actor, Graveyard),
        object("Swamp", actor.opponent(), Graveyard),
        object("Swamp", actor.opponent(), Library),
    ];
    objects.extend((0..permanent_cards).map(|_| object("Island", actor, Graveyard)));
    objects.extend(extra);
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Wail windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn card(g: &Fixture<'_>, viewer: Player, name: &str, zone: Zone) -> Id {
    let view = g.view(viewer);
    let [card] = view
        .state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .filter(|card| card.card == name && card.zone == zone)
        .map(|card| card.id)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap_or_else(|ids| panic!("expected one {name} in {zone:?}, got {ids:?}"));
    card
}

fn private(g: &Fixture<'_>, actor: Player, id: Id) {
    let frame = g.0.observe(actor.opponent()).unwrap();
    assert!(frame.prompt.is_none());
    let view = frame.game.unwrap();
    assert_no_private_id(&view, id);
    assert!(!view.mana_values.contains_key(&id));
    assert!(!view.state.own_hand.iter().any(|card| card.id == id));
}

fn mode(index: usize, targets: Vec<Target>) -> ModeSelection {
    ModeSelection { index, targets }
}

fn fund(g: &Fixture<'_>, actor: Player, action: Action) -> Action {
    staged(
        action,
        vec![
            use_mana(2, Mana::Blue),
            use_mana(card(g, actor, "Swamp", Battlefield).0, Mana::Black),
        ],
    )
}

fn publish(environment: &str, name: &str, data: &impl Serialize) {
    if let Some(dir) = std::env::var_os(environment) {
        let file = std::path::PathBuf::from(dir).join(format!("{name}.json"));
        std::fs::write(file, serde_json::to_vec_pretty(data).unwrap()).unwrap();
    }
}

fn replay(g: &Fixture<'_>, stock: bool, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let replayed: rules::Recording =
        serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
    rules::verify(&replayed, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (owner, opponent) in [(one, two), (two, one)] {
            for hidden in &owner.state.own_hand {
                assert_no_private_id(opponent, hidden.id);
            }
        }
        if let Some(ResolutionPrompt::KeepOneAndGraveyard { actor, cards }) =
            &checkpoint.resolution_prompt
        {
            for card in cards {
                assert_no_private_id(&checkpoint.observations[actor.opponent().index()], card.id);
            }
        }
    }
    if stock {
        publish("WAIL_RECORDINGS", &record.case.name, &record);
    }
    if let Some(projection) = projection {
        publish("WAIL_PROJECTIONS", &record.case.name, &projection);
    }
}

fn label(g: &Fixture<'_>, actor: Player, target: Target) -> String {
    match target {
        Target::Player(player) if player == actor => "Caster".into(),
        Target::Player(_) => "Opponent".into(),
        Target::Object(object) => g.view(actor).characteristics[&object].name.clone(),
    }
}

fn sorted(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort();
    names
}

fn board(g: &Fixture<'_>, actor: Player) -> Value {
    let view = g.view(actor);
    let players = [actor, actor.opponent()];
    let public = |zone| {
        players.map(|player| {
            sorted(
                view.state
                    .public_objects
                    .iter()
                    .filter(|card| card.zone == zone && card.owner == player)
                    .map(|card| card.card.clone()),
            )
        })
    };
    json!({
        "battlefield": public(Battlefield),
        "graveyard": public(Graveyard),
        "hands": players.map(|seat| sorted(g.view(seat).state.own_hand.into_iter().map(|card| card.card))),
        "library_sizes": players.map(|seat| view.state.library_sizes[seat.index()]),
        "life": players.map(|seat| view.state.life[seat.index()]),
        "stack_size": view.stack.len(),
    })
}

#[test]
fn wail_paired_printed_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert_eq!(defs[WAIL].card_types(), [CardType::Sorcery].into());
    assert_eq!(defs[WAIL].colors(), [Color::Blue, Color::Black].into());
    assert_eq!(defs[WAIL].mana_cost().unwrap().required, UB);
    assert_eq!(defs[WAIL].mana_value(), 2);
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/wail-of-the-forgotten/windows.json"
    ))
    .unwrap();
    for window in windows {
        for actor in SEATS {
            let other = actor.opponent();
            let mut objects = Vec::new();
            if let Some(permanent) = &window.permanent {
                let owner = if window.owns_permanent { actor } else { other };
                objects.push(object(permanent, owner, Battlefield));
            }
            if window.remove_permanent {
                objects.extend([
                    object(BOLT, other, Hand),
                    object("Mountain", other, Battlefield),
                ]);
            }
            objects.extend(window.hand.iter().map(|name| object(name, other, Hand)));
            objects.extend(
                window
                    .library
                    .iter()
                    .map(|name| object(name, actor, Library)),
            );

            let mut g = fixture(&defs, actor, &window.name, window.permanent_cards, objects);
            let spell = card(&g, actor, WAIL, Hand);
            let return_target = window
                .permanent
                .as_ref()
                .map(|name| card(&g, actor, name, Battlefield));
            let query = |g: &Fixture<'_>, query| {
                g.0.query_for_payment(g.0.revision, actor, query, true)
                    .unwrap()
            };
            assert_eq!(
                g.game()
                    .priority_prompt_for_payment(actor, true)
                    .unwrap()
                    .modal_spells,
                [spell]
            );
            assert!(
                g.0.query_for_payment(g.0.revision, other, Query::Modal(spell), true)
                    .is_err()
            );
            let Prompt::Modal(menu) = query(&g, Query::Modal(spell)) else {
                panic!("expected ordinary modal menu");
            };
            let candidates: Vec<_> = (0..3)
                .map(|index| {
                    let Prompt::ModeCast { cast, .. } =
                        query(&g, Query::ModeCast { spell, mode: index })
                    else {
                        panic!("expected per-mode targets");
                    };
                    assert_eq!(cast.cost.required, UB);
                    sorted(cast.targets.iter().map(|&target| label(&g, actor, target)))
                })
                .collect();
            assert_eq!(
                candidates[0],
                window.permanent.as_deref().into_iter().collect::<Vec<_>>()
            );
            assert_eq!(candidates[1], ["Opponent"]);
            assert!(candidates[2].is_empty());
            let available: Vec<_> = menu.modes.iter().map(|mode| mode.index).collect();
            let maximum = menu.multiple.as_ref().map_or(1, |p| p.maximum);
            assert_eq!(
                maximum,
                if window.permanent_cards == 8 {
                    available.len()
                } else {
                    1
                }
            );
            let initial = json!({
                "mana_value": g.view(actor).mana_values[&spell],
                "available_modes": available,
                "minimum": 1,
                "maximum": maximum,
                "candidates": candidates,
            });

            let selection = |index| match index {
                0 => mode(0, vec![Target::Object(return_target.unwrap())]),
                1 => mode(1, vec![Target::Player(other)]),
                2 => mode(2, vec![]),
                _ => unreachable!(),
            };
            let modes = |choices| Action::CastModes {
                spell,
                modes: choices,
                payment: UB,
            };
            let cast = match window.modes.as_slice() {
                &[index] => {
                    let selected = selection(index);
                    let Prompt::ModeCast { cast, .. } =
                        query(&g, Query::ModeCast { spell, mode: index })
                    else {
                        unreachable!()
                    };
                    cast.mode_action(index, &selected.targets, UB).unwrap()
                }
                // Submit in reverse to verify printed order on the stack and during resolution.
                choices => modes(
                    choices
                        .iter()
                        .rev()
                        .map(|&index| selection(index))
                        .collect(),
                ),
            };
            let land = Target::Object(Id(2));
            for illegal in [
                modes(vec![]),
                modes(vec![mode(1, vec![Target::Player(actor)])]),
                modes(vec![mode(0, vec![land])]),
                modes(vec![mode(2, vec![Target::Player(other)])]),
                modes(vec![mode(2, vec![]), mode(2, vec![])]),
                modes(vec![mode(3, vec![])]),
            ] {
                let illegal = fund(&g, actor, illegal);
                g.reject(actor, g.0.revision, illegal);
            }
            if window.permanent_cards < 8 {
                let illegal = fund(&g, actor, modes(vec![selection(1), selection(2)]));
                g.reject(actor, g.0.revision, illegal);
            }
            let before = g.game().snapshot().clone();
            let action = fund(&g, actor, cast);
            let Action::PayWithManaAbilities {
                action: announcement,
                abilities,
            } = &action
            else {
                unreachable!()
            };
            let Prompt::ManaPayment(payment) = query(
                &g,
                Query::ManaPayment {
                    action: announcement.clone(),
                    abilities: abilities.clone(),
                },
            ) else {
                panic!("expected ordinary mana funding");
            };
            assert_eq!(payment.cost.required, UB);
            assert_eq!(payment.available, UB);
            assert_eq!(&before, g.game().snapshot());
            g.reject(actor, g.0.revision + 1, action.clone());
            let wrong_payment = fund(
                &g,
                actor,
                announcement
                    .as_ref()
                    .clone()
                    .with_mana_allocation([0; 6])
                    .unwrap(),
            );
            g.reject(actor, g.0.revision, wrong_payment);
            g.act(action);
            let stacked = g.view(actor).stack.pop().unwrap();
            assert_ne!(stacked.object, spell);
            let (indices, targets) = match stacked.kind {
                SpellKind::Modal { mode, target, .. } => (vec![mode], vec![target]),
                SpellKind::ModalInstructions { mode, .. } => (vec![mode], vec![]),
                SpellKind::Modes { modes } => (
                    modes.iter().map(|mode| mode.index).collect(),
                    modes
                        .iter()
                        .flat_map(|mode| mode.targets.iter().copied())
                        .collect(),
                ),
                other => panic!("wrong stack kind {other:?}"),
            };
            assert_eq!(indices, window.modes);
            assert_eq!(g.view(actor).mana[actor.index()], [0; 6]);
            assert!(
                g.view(actor)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.id == Id(2) || o.id == Id(3))
                    .all(|o| o.tapped)
            );
            let cast = json!({
                "modes": indices,
                "targets": targets.iter().map(|&target| label(&g, actor, target)).collect::<Vec<_>>(),
                "mana_paid": 2,
                "stack_size": g.view(actor).stack.len(),
            });
            if window.remove_permanent {
                let bolt = card(&g, other, BOLT, Hand);
                let mountain = card(&g, other, "Mountain", Battlefield);
                g.pass();
                g.act(staged(
                    Action::Cast {
                        spell: bolt,
                        target: Target::Object(return_target.unwrap()),
                        payment: RED,
                    },
                    vec![use_mana(mountain.0, Mana::Red)],
                ));
                g.pair();
                assert_no_private_id(&g.view(actor), return_target.unwrap());
            }
            assert_eq!(g.top(actor), stacked.object);
            g.pair();

            let mut choices = Vec::new();
            if let Some(discard) = &window.discard {
                let Some(Prompt::Resolution(ResolutionPrompt::DiscardHand {
                    actor: chooser,
                    count,
                    cards,
                })) = g.0.observe(other).unwrap().prompt
                else {
                    panic!("expected the opponent to discard in {}", window.name);
                };
                assert_eq!((chooser, count), (other, 1));
                let available = sorted(cards.iter().map(|card| card.card.clone()));
                let discarded = cards.iter().find(|card| &card.card == discard).unwrap().id;
                for card in cards {
                    private(&g, other, card.id);
                }
                let choice = |cards| Action::Resolve {
                    choice: ResolutionChoice::DiscardCards { cards },
                };
                g.reject(actor, g.0.revision, choice(vec![discarded]));
                g.reject(other, g.0.revision, choice(vec![]));
                g.reject(other, g.0.revision, choice(vec![Id(2)]));
                g.act(choice(vec![discarded]));
                assert_ne!(card(&g, actor, discard, Graveyard), discarded);
                choices.push(json!({"discard": { "available": available, "chosen": discard }}));
            }
            if let Some(keep) = &window.keep {
                let Some(Prompt::Resolution(ResolutionPrompt::KeepOneAndGraveyard {
                    actor: chooser,
                    cards,
                })) = g.0.observe(actor).unwrap().prompt
                else {
                    panic!("expected a private library choice in {}", window.name);
                };
                assert_eq!(chooser, actor);
                let looked: Vec<_> = cards.iter().map(|card| card.card.clone()).collect();
                assert_eq!(
                    looked,
                    window.library.iter().take(3).cloned().collect::<Vec<_>>()
                );
                let kept = cards.iter().find(|card| &card.card == keep).unwrap().id;
                let graveyard: Vec<_> = cards
                    .iter()
                    .rev()
                    .filter(|card| card.id != kept)
                    .map(|card| card.id)
                    .collect();
                for card in &cards {
                    private(&g, actor, card.id);
                }
                let choice = |card, graveyard| Action::Resolve {
                    choice: ResolutionChoice::KeepOneAndGraveyard { card, graveyard },
                };
                g.reject(other, g.0.revision, choice(kept, graveyard.clone()));
                g.reject(actor, g.0.revision, choice(Id(2), graveyard.clone()));
                g.reject(actor, g.0.revision, choice(kept, vec![kept; cards.len()]));
                let mut duplicated = graveyard.clone();
                if let Some(first) = duplicated.first_mut() {
                    *first = kept;
                    g.reject(actor, g.0.revision, choice(kept, duplicated));
                }
                g.act(choice(kept, graveyard.clone()));
                let new_hand = card(&g, actor, keep, Hand);
                assert_ne!(new_hand, kept);
                assert_no_private_id(&g.view(other), new_hand);
                assert!(g.view(other).revealed_cards.is_empty());
                let after = g.view(other);
                let deposited: Vec<_> = graveyard
                    .iter()
                    .map(|old| {
                        let name = &cards.iter().find(|card| card.id == *old).unwrap().card;
                        after
                            .state
                            .public_objects
                            .iter()
                            .find(|card| &card.card == name && card.zone == Graveyard)
                            .unwrap()
                            .id
                    })
                    .collect();
                for (&old, &new) in graveyard.iter().zip(&deposited) {
                    assert_ne!(old, new);
                }
                assert!(deposited.is_sorted());
                choices.push(json!({"look": { "looked": looked, "kept": keep }}));
            }
            assert!(g.view(actor).stack.is_empty(), "{}", window.name);
            assert_eq!(g.game().decision_actor(), Some(actor));
            assert_eq!(g.view(actor).state.life, [20, 20]);
            assert_ne!(card(&g, actor, WAIL, Graveyard), stacked.object);
            replay(
                &g,
                true,
                Some(
                    json!({ "initial": initial, "cast": cast, "choices": choices, "revealed_keep": g.view(other).revealed_cards, "final": board(&g, actor) }),
                ),
            );
        }
    }
}

fn choose_discard(g: &mut Fixture<'_>, actor: Player, name: &str) {
    let discarded = card(g, actor, name, Hand);
    assert!(matches!(
        g.0.observe(actor).unwrap().prompt,
        Some(Prompt::Resolution(ResolutionPrompt::DiscardHand { actor: chooser, .. })) if chooser == actor
    ));
    g.act(Action::Resolve {
        choice: ResolutionChoice::DiscardCards {
            cards: vec![discarded],
        },
    });
}

fn choose_keep(g: &mut Fixture<'_>, actor: Player, name: &str) {
    let Some(Prompt::Resolution(ResolutionPrompt::KeepOneAndGraveyard {
        actor: chooser,
        cards,
    })) = g.0.observe(actor).unwrap().prompt
    else {
        panic!("expected library selection");
    };
    assert_eq!(chooser, actor);
    let kept = cards.iter().find(|card| card.card == name).unwrap().id;
    let graveyard = cards
        .iter()
        .filter(|card| card.id != kept)
        .map(|card| card.id)
        .collect();
    g.act(Action::Resolve {
        choice: ResolutionChoice::KeepOneAndGraveyard {
            card: kept,
            graveyard,
        },
    });
}

#[test]
fn wail_checks_descend_before_staged_mana_and_counts_each_permanent_card_once() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        for activate_first in [false, true] {
            let mut g = fixture(
                &defs,
                actor,
                if activate_first {
                    "float-before-cast"
                } else {
                    "sacrifice-during-cast"
                },
                6,
                [
                    object("Dryad Arbor", actor, Graveyard),
                    object("Lotus Petal", actor, Battlefield),
                    object("Forest", other, Hand),
                    object("Ponder", actor, Library),
                ],
            );
            let spell = card(&g, actor, WAIL, Hand);
            let petal = card(&g, actor, "Lotus Petal", Battlefield);
            let multi = Action::CastModes {
                spell,
                modes: vec![mode(1, vec![Target::Player(other)]), mode(2, vec![])],
                payment: UB,
            };
            let sources = vec![use_mana(2, Mana::Blue), use_mana(petal.0, Mana::Black)];
            assert!(
                g.game()
                    .modal_prompt_for_payment(actor, spell, true)
                    .unwrap()
                    .multiple
                    .is_none()
            );
            assert_eq!(
                g.game().mana_payment_prompt(actor, &multi, &sources),
                Err(Error::Mode)
            );
            g.reject(actor, g.0.revision, staged(multi.clone(), sources.clone()));

            if activate_first {
                g.act(Action::TapLand {
                    source: petal,
                    mana: Mana::Black,
                });
                assert_eq!(
                    g.game()
                        .modal_prompt_for_payment(actor, spell, true)
                        .unwrap()
                        .multiple
                        .unwrap()
                        .maximum,
                    2
                );
                g.act(staged(multi, vec![sources[0]]));
                assert!(matches!(
                    g.view(actor).stack[0].kind,
                    SpellKind::Modes { .. }
                ));
            } else {
                g.act(staged(
                    Action::CastMode {
                        spell,
                        mode: 1,
                        target: Target::Player(other),
                        payment: UB,
                    },
                    sources,
                ));
                assert!(matches!(
                    g.view(actor).stack[0].kind,
                    SpellKind::Modal { mode: 1, .. }
                ));
            }
            assert_ne!(card(&g, actor, "Lotus Petal", Graveyard), petal);
            g.pair();
            choose_discard(&mut g, other, "Forest");
            if activate_first {
                choose_keep(&mut g, actor, "Ponder");
            }
            assert!(g.view(actor).stack.is_empty());
            replay(&g, true, None);
        }
    }
}

#[test]
fn wail_bot_uses_modes_and_private_choices_with_ordinary_funding() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "bot-and-graveyard-change",
            8,
            [
                object("Grizzly Bears", other, Battlefield),
                object("Tormod's Crypt", other, Battlefield),
                object("Forest", other, Hand),
                object("Ponder", actor, Library),
                object("Plains", actor, Library),
                object("Ornithopter", actor, Library),
            ],
        );
        let bear = card(&g, actor, "Grizzly Bears", Battlefield);
        let forest = card(&g, other, "Forest", Hand);
        let crypt = card(&g, actor, "Tormod's Crypt", Battlefield);
        let spell = card(&g, actor, WAIL, Hand);
        g.bot(&fund(
            &g,
            actor,
            Action::CastModes {
                spell,
                modes: vec![
                    mode(0, vec![Target::Object(bear)]),
                    mode(1, vec![Target::Player(other)]),
                    mode(2, vec![]),
                ],
                payment: UB,
            },
        ));
        g.pass();
        g.act(Action::ActivateArtifact {
            source: crypt,
            target: actor,
        });
        g.pair();
        assert!(
            g.view(actor)
                .state
                .public_objects
                .iter()
                .all(|o| o.owner != actor || o.zone != Graveyard)
        );
        g.pair();
        g.bot(&Action::Resolve {
            choice: ResolutionChoice::DiscardCards {
                cards: vec![forest],
            },
        });
        let Some(Prompt::Resolution(ResolutionPrompt::KeepOneAndGraveyard { cards, .. })) =
            g.0.observe(actor).unwrap().prompt
        else {
            panic!("the announced mode must remain after losing descend");
        };
        let [ponder, plains, ornithopter] = cards.as_slice() else {
            panic!("expected three library cards");
        };
        g.bot(&Action::Resolve {
            choice: ResolutionChoice::KeepOneAndGraveyard {
                card: plains.id,
                graveyard: vec![ornithopter.id, ponder.id],
            },
        });
        assert!(g.view(actor).stack.is_empty());
        assert_ne!(card(&g, other, "Grizzly Bears", Hand), bear);
        replay(&g, true, None);
    }
}

#[test]
fn wail_rechecks_player_hexproof_and_bypasses_draw_replacements() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "hexproof-and-notion-thief",
            8,
            [
                object("Lazotep Plating", other, Hand),
                object("Forest", other, Hand),
                object("Island", other, Battlefield),
                object("Plains", other, Battlefield),
                object("Notion Thief", other, Battlefield),
                object("Grizzly Bears", actor, Battlefield),
                object("Ponder", actor, Library),
                object("Ornithopter", actor, Library),
            ],
        );
        let spells = |name| card(&g, actor, name, Hand);
        let bears = card(&g, actor, "Grizzly Bears", Battlefield);
        let island = g
            .view(actor)
            .state
            .public_objects
            .iter()
            .find(|o| o.owner == other && o.zone == Battlefield && o.card == "Island")
            .unwrap()
            .id;
        let plains = card(&g, actor, "Plains", Battlefield);
        g.act(fund(
            &g,
            actor,
            Action::CastModes {
                spell: spells(WAIL),
                modes: vec![
                    mode(0, vec![Target::Object(bears)]),
                    mode(1, vec![Target::Player(other)]),
                    mode(2, vec![]),
                ],
                payment: UB,
            },
        ));
        g.pass();
        let plating = card(&g, other, "Lazotep Plating", Hand);
        g.act(staged(
            Action::CastSpell {
                spell: plating,
                payment: [1, 1, 0, 0, 0, 0],
            },
            vec![
                use_mana(island.0, Mana::Blue),
                use_mana(plains.0, Mana::White),
            ],
        ));
        g.pair();
        if let Some(Prompt::Resolution(ResolutionPrompt::Amass { .. })) =
            g.0.observe(other).unwrap().prompt
        {
            g.act(Action::Resolve {
                choice: ResolutionChoice::Amass { army: None },
            });
        }
        g.pair();
        choose_keep(&mut g, actor, "Ponder");
        assert_eq!(g.view(other).state.own_hand[0].card, "Forest");
        assert_ne!(card(&g, actor, "Grizzly Bears", Hand), bears);
        assert!(g.view(actor).stack.is_empty());
        assert!(g.view(other).revealed_cards.is_empty());
        replay(&g, true, None);
    }
}

#[test]
fn wail_batches_library_moves_and_keeps_replacement_choices_private() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "library-replacements",
            8,
            [
                object("Dauthi Voidwalker", other, Battlefield),
                object("Rest in Peace", actor, Battlefield),
                object("Forest", other, Hand),
                object("Ponder", actor, Library),
                object("Ornithopter", actor, Library),
                object("Plains", actor, Library),
            ],
        );
        let spell = card(&g, actor, WAIL, Hand);
        g.act(fund(
            &g,
            actor,
            Action::CastModes {
                spell,
                modes: vec![mode(1, vec![Target::Player(other)]), mode(2, vec![])],
                payment: UB,
            },
        ));
        let stack_id = g.top(actor);
        g.pair();
        choose_discard(&mut g, other, "Forest");
        card(&g, actor, "Forest", Exile);
        let Some(Prompt::Resolution(ResolutionPrompt::KeepOneAndGraveyard { cards, .. })) =
            g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected library selection");
        };
        let [ponder, ornithopter, plains] = cards.as_slice() else {
            panic!("expected three cards");
        };
        g.act(Action::Resolve {
            choice: ResolutionChoice::KeepOneAndGraveyard {
                card: ponder.id,
                graveyard: vec![ornithopter.id, plains.id],
            },
        });
        for (object, source) in [
            (ornithopter.id, "Dauthi Voidwalker"),
            (plains.id, "Rest in Peace"),
        ] {
            let Some(Prompt::Replacement(prompt)) = g.0.observe(actor).unwrap().prompt else {
                panic!("expected a choice of graveyard replacements");
            };
            assert!(
                matches!(prompt.event, ReplacementEvent::Zone { object: id, from: Library, destination: Graveyard } if id == object)
            );
            assert!(g.view(actor).state.own_hand.is_empty());
            assert!(
                g.view(other)
                    .state
                    .public_objects
                    .iter()
                    .all(|o| !["Ornithopter", "Plains"].contains(&o.card.as_str()))
            );
            private(&g, actor, ponder.id);
            let effect = prompt
                .effects
                .iter()
                .find(|option| option.source_card == source)
                .unwrap()
                .id;
            g.reject(other, g.0.revision, Action::ChooseReplacement { effect });
            g.act(Action::ChooseReplacement { effect });
        }
        let Some(Prompt::Replacement(prompt)) = g.0.observe(actor).unwrap().prompt else {
            panic!("expected a choice for the spell's own graveyard move");
        };
        assert!(
            matches!(prompt.event, ReplacementEvent::Zone { object, from: Zone::Stack, destination: Graveyard } if object == stack_id)
        );
        let effect = prompt
            .effects
            .iter()
            .find(|option| option.source_card == "Rest in Peace")
            .unwrap()
            .id;
        g.act(Action::ChooseReplacement { effect });
        let kept = card(&g, actor, "Ponder", Hand);
        assert_no_private_id(&g.view(other), kept);
        let view = g.view(other);
        let shadow = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Ornithopter" && o.zone == Exile)
            .unwrap();
        assert_eq!(shadow.counters[&mtg_core::CounterKind::Void], 1);
        card(&g, other, "Plains", Exile);
        card(&g, other, WAIL, Exile);
        assert!(view.stack.is_empty());
        replay(&g, true, None);
    }
}

#[test]
fn wail_spell_copy_inherits_the_modes_and_can_change_each_target() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Twincast".into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "copy-modes",
            8,
            [
                object("Twincast", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Grizzly Bears", actor, Battlefield),
                object("Ornithopter", other, Battlefield),
                object("Ponder", actor, Library),
                object("Brainstorm", actor, Hand),
            ],
        );
        let wail = card(&g, actor, WAIL, Hand);
        let bears = card(&g, actor, "Grizzly Bears", Battlefield);
        let ornithopter = card(&g, actor, "Ornithopter", Battlefield);
        g.act(fund(
            &g,
            actor,
            Action::CastModes {
                spell: wail,
                modes: vec![
                    mode(0, vec![Target::Object(bears)]),
                    mode(1, vec![Target::Player(other)]),
                    mode(2, vec![]),
                ],
                payment: UB,
            },
        ));
        let source = g.top(actor);
        g.pass();
        let islands = g
            .view(other)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == other && o.zone == Battlefield && o.card == "Island")
            .map(|o| use_mana(o.id.0, Mana::Blue))
            .collect();
        g.act(staged(
            Action::Cast {
                spell: card(&g, other, "Twincast", Hand),
                target: Target::Object(source),
                payment: [0, 2, 0, 0, 0, 0],
            },
            islands,
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CopyModeTargets {
            actor: chooser,
            targets,
            ..
        })) = g.0.observe(other).unwrap().prompt
        else {
            panic!("expected copy targets");
        };
        assert_eq!(chooser, other);
        assert_eq!(targets[0].original, Target::Object(bears));
        assert_eq!(targets[1].original, Target::Player(other));
        assert_eq!(targets[1].candidates, [Target::Player(actor)]);
        let copy = |targets| Action::Resolve {
            choice: ResolutionChoice::CopyModalTargets { targets },
        };
        g.reject(
            other,
            g.0.revision,
            copy(vec![Some(Target::Object(ornithopter))]),
        );
        g.reject(
            other,
            g.0.revision,
            copy(vec![None, Some(Target::Object(ornithopter))]),
        );
        g.act(copy(vec![
            Some(Target::Object(ornithopter)),
            Some(Target::Player(actor)),
        ]));
        let view = g.view(actor);
        let [original, copy] = view.stack.as_slice() else {
            panic!("expected original and copy");
        };
        assert_eq!(original.object, source);
        assert_eq!(copy.controller, other);
        let SpellKind::Modes { modes } = &copy.kind else {
            panic!("copied announced modes");
        };
        assert_eq!(modes.iter().map(|m| m.index).collect::<Vec<_>>(), [0, 1, 2]);
        g.pair();
        choose_discard(&mut g, actor, "Brainstorm");
        choose_keep(&mut g, other, "Swamp");
        g.pair();
        choose_discard(&mut g, other, "Ornithopter");
        choose_keep(&mut g, actor, "Ponder");
        let view = g.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(|card| card.card == WAIL)
                .count(),
            1
        );
        replay(&g, false, None);
    }
}

#[test]
fn wail_card_copy_can_announce_descend_modes_in_a_cast_permission_window() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    const COPY: &str = "Wail copy fixture";
    defs.insert(
        COPY.into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "cast-card-copy",
            8,
            [
                object(COPY, actor, Hand),
                object(WAIL, actor, Graveyard),
                object("Forest", other, Hand),
                object("Ponder", actor, Library),
            ],
        );
        let original = card(&g, actor, WAIL, Graveyard);
        g.act(staged(
            Action::Cast {
                spell: card(&g, actor, COPY, Hand),
                target: Target::Object(original),
                payment: [0, 1, 0, 0, 0, 0],
            },
            vec![use_mana(2, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(prompt))) =
            g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected permission to cast the card copy");
        };
        assert_eq!(prompt.original, original);
        assert!(prompt.without_mana_cost);
        let Some(ResolutionCastOptions::MultipleModes(modal)) = &prompt.options else {
            panic!("expected an ordinary modal choice for the copy");
        };
        let multiple = modal.multiple.as_ref().unwrap();
        assert!(multiple.cost.is_zero());
        assert_eq!(multiple.maximum, 2);
        let choices = |spell| Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(Action::CastModes {
                    spell,
                    modes: vec![mode(1, vec![Target::Player(other)]), mode(2, vec![])],
                    payment: [0; 6],
                })),
            },
        };
        g.reject(actor, g.0.revision, choices(original));
        g.bot(&choices(prompt.copy));
        assert!(matches!(
            g.view(actor).stack[0].kind,
            SpellKind::Modes { .. }
        ));
        g.pair();
        choose_discard(&mut g, other, "Forest");
        choose_keep(&mut g, actor, "Ponder");
        assert_eq!(card(&g, actor, WAIL, Graveyard), original);
        assert!(g.view(actor).stack.is_empty());
        replay(&g, false, None);
    }
}
