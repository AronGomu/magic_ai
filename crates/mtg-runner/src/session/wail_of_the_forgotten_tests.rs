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
