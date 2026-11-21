use super::*;
use mtg_core::{
    PublicObject,
    game::{continuous, layers},
};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;

const LAND: &str = "Mystic Sanctuary";
const FETCH: &str = "Flooded Strand";
const INSTANT: &str = "Brainstorm";
const SORCERY: &str = "Ponder";
const CRYPT: &str = "Tormod's Crypt";
const MAZE: &str = "Root Maze";
const MARKER: &str = "Mountain";
const INPUT: &str = "fixtures/mystic-sanctuary/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    islands: usize,
    target: Option<String>,
    put_card: Option<bool>,
    #[serde(default)]
    fetch: bool,
    #[serde(default)]
    no_spells: bool,
    #[serde(default)]
    force_tap: bool,
    #[serde(default)]
    exile: bool,
}

fn enchantment(static_abilities: BTreeSet<StaticAbility>) -> Definition {
    Definition::Enchantment {
        cost: ManaCost::default(),
        enter_triggers: vec![],
        cast_triggers: vec![],
        static_abilities,
    }
}

fn current_land(view: &View) -> &PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == LAND && o.zone == Battlefield)
        .unwrap()
}

fn named(view: &View, card: &str, owner: Player, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == card && o.owner == owner && o.zone == zone)
        .unwrap()
        .id
}

fn card_names(view: &View, owner: Player, zone: Zone) -> Vec<String> {
    let mut names: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == zone && o.owner == owner)
        .map(|o| o.card.clone())
        .collect();
    names.sort();
    names
}

fn resolve(choice: ResolutionChoice) -> Action {
    Action::Resolve { choice }
}

fn put(put_card: bool) -> Action {
    resolve(ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card })
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for viewer in SEATS {
            let own = &checkpoint.observations[viewer.index()];
            for card in &checkpoint.observations[viewer.opponent().index()]
                .state
                .own_hand
            {
                assert_no_private_id(own, card.id);
                assert!(!own.mana_values.contains_key(&card.id));
            }
        }
    }
    export("SANCTUARY_RECORDINGS", &recording.case.name, &bytes);
}

#[test]
fn paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut with_maze = defs.clone();
    with_maze.insert(
        MAZE.into(),
        enchantment(
            [CardType::Land, CardType::Artifact]
                .map(|kind| StaticAbility::PermanentsEnterTapped {
                    card_type: Some(kind),
                    controller: EntryController::Any,
                })
                .into(),
        ),
    );
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/mystic-sanctuary/windows.json"
    ))
    .unwrap();
    for window in &windows {
        let defs = if window.force_tap { &with_maze } else { &defs };
        for owner in SEATS {
            run_window(defs, owner, window);
        }
    }
}

fn run_window(defs: &Definitions, owner: Player, w: &Window) {
    let opponent = owner.opponent();
    let active = if w.fetch { opponent } else { owner };
    let name = format!("{}-{owner:?}", w.name);
    let mut objects = vec![
        object(LAND, owner, if w.fetch { Library } else { Hand }),
        object(MARKER, owner, Library),
        object("Forest", opponent, Library),
        object("Island", opponent, Battlefield),
        object("Wasteland", owner, Battlefield),
        object("Grizzly Bears", owner, Graveyard),
        object(BOLT, opponent, Graveyard),
    ];
    objects.extend(
        ["Island", "Snow-Covered Island", "Volcanic Island", "Island"]
            .into_iter()
            .take(w.islands)
            .map(|card| object(card, owner, Battlefield)),
    );
    if !w.no_spells {
        objects.extend([
            object(INSTANT, owner, Graveyard),
            object(SORCERY, owner, Graveyard),
        ]);
    }
    if w.force_tap {
        objects.push(object(MAZE, opponent, Battlefield));
    }
    if w.fetch {
        objects.push(object(FETCH, owner, Battlefield));
    }
    if w.exile {
        objects.push(object(CRYPT, opponent, Battlefield));
    }
    let mut g = Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Mystic Sanctuary windows v1".into(),
            file: INPUT.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let land = Id(1);
    let rev = g.0.revision;
    if w.fetch {
        let source = named(&g.view(owner), FETCH, owner, Battlefield);
        assert_no_private_id(&g.view(opponent), land);
        g.pass(); // The nonactive player fetches on the opponent's turn.
        g.act(Action::ActivateFetch { source });
        assert_eq!(g.view(owner).state.life[owner.index()], 19);
        assert!(g.view(owner).stack.last().unwrap().kind.is_ability());
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, .. })) =
            g.0.observe(owner).unwrap().prompt
        else {
            panic!("expected fetch selection")
        };
        assert_eq!(
            cards
                .iter()
                .map(|o| (o.id, o.card.as_str()))
                .collect::<Vec<_>>(),
            [(land, LAND)]
        );
        let rev = g.0.revision;
        g.reject(
            owner,
            rev,
            resolve(ResolutionChoice::SearchLand { card: Some(Id(2)) }),
        );
        g.reject(
            opponent,
            rev,
            resolve(ResolutionChoice::SearchLand { card: Some(land) }),
        );
        g.act(resolve(ResolutionChoice::SearchLand { card: Some(land) }));
    } else {
        let Some(Prompt::Priority(priority)) = g.0.observe(owner).unwrap().prompt else {
            panic!("expected land play")
        };
        assert_eq!(priority.lands, [land]);
        g.reject(opponent, rev, Action::PlayLand { land });
        g.act(Action::PlayLand { land });
    }
    let entered = g.view(owner);
    let sanctuary = current_land(&entered);
    let land_id = sanctuary.id;
    let is_island = entered.characteristics[&land_id]
        .subtypes
        .contains("Island");
    assert!(is_island && entered.characteristics[&land_id].types == [CardType::Land].into());
    assert_eq!((sanctuary.owner, sanctuary.controller), (owner, owner));
    assert_ne!(land, land_id);
    assert_eq!(
        entered.turn.as_ref().unwrap().lands_played,
        u16::from(!w.fetch)
    );
    assert_eq!(sanctuary.tapped, w.islands < 3 || w.force_tap);
    assert!(entered.resolving.is_none());
    assert!(entered.stack.is_empty());

    let mut candidates = vec![];
    let mut announced = None;
    let mut put_card = None;
    if let Some(target_name) = &w.target {
        let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(owner).unwrap().prompt else {
            panic!("expected Sanctuary's trigger target")
        };
        assert_eq!(prompt.minimum, 1);
        assert_eq!(
            prompt.targets,
            [INSTANT, SORCERY].map(|card| Target::Object(named(&entered, card, owner, Graveyard)))
        );
        candidates = prompt
            .targets
            .iter()
            .map(|target| match target {
                Target::Object(id) => entered
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == *id)
                    .unwrap()
                    .card
                    .clone(),
                _ => panic!("expected graveyard card"),
            })
            .collect();
        candidates.sort();
        let target_id = named(&entered, target_name, owner, Graveyard);
        let choose = |ability, target| Action::ChooseTriggerTarget { ability, target };
        let ability = prompt.ability.object;
        let revision = g.0.revision;
        let action = choose(ability, Some(Target::Object(target_id)));
        for target in [
            None,
            Some(Target::Player(owner)),
            Some(Target::Object(land_id)),
            Some(Target::Object(named(&entered, BOLT, opponent, Graveyard))),
            Some(Target::Object(named(
                &entered,
                "Grizzly Bears",
                owner,
                Graveyard,
            ))),
        ] {
            g.reject(owner, revision, choose(ability, target));
        }
        g.reject(owner, revision, Action::Pass);
        g.reject(owner, revision - 1, action.clone());
        g.reject(opponent, revision, action.clone());
        if w.name == "three-islands-instant" {
            g.bot(&action);
        } else {
            g.act(action);
        }
        let stack = g.view(opponent).stack;
        assert_eq!(stack.len(), 1);
        assert_eq!(stack[0].controller, owner);
        assert_eq!(
            stack[0].kind,
            SpellKind::TargetedTrigger {
                source: land_id,
                source_card: LAND.into(),
                target: Some(Target::Object(target_id)),
                effect: Effect::MayPutOwnGraveyardSpellOnLibraryTop,
            }
        );
        announced = Some(target_name);
        if w.exile {
            g.pass();
            let source = named(&g.view(opponent), CRYPT, opponent, Battlefield);
            g.act(Action::ActivateArtifact {
                source,
                target: owner,
            });
            g.pair();
            assert_eq!(g.view(owner).stack.len(), 1);
            assert!(card_names(&g.view(owner), owner, Graveyard).is_empty());
        }
        g.pair();
        if let Some(answer) = w.put_card {
            assert_eq!(
                g.0.observe(owner).unwrap().prompt,
                Some(Prompt::Resolution(
                    ResolutionPrompt::MayPutGraveyardCardOnLibraryTop {
                        actor: owner,
                        target: target_id,
                    }
                ))
            );
            assert!(g.view(opponent).resolving.is_some());
            let rev = g.0.revision;
            g.reject(owner, rev, Action::Pass);
            g.reject(
                owner,
                rev,
                resolve(ResolutionChoice::ReturnSourceToHand { return_card: true }),
            );
            g.reject(opponent, rev, put(answer));
            if w.name == "three-islands-instant" {
                g.bot(&put(answer));
            } else {
                g.act(put(answer));
            }
            put_card = Some(answer);
            assert_eq!(
                g.view(owner)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == target_id),
                !answer
            );
            if answer {
                for viewer in SEATS {
                    assert_no_private_id(&g.view(viewer), target_id);
                }
            }
        } else {
            assert!(w.exile);
            let exiled = named(&g.view(owner), target_name, owner, Exile);
            assert_ne!(exiled, target_id);
            assert!(g.view(owner).resolving.is_none());
        }
    } else {
        assert!(matches!(
            g.0.observe(active).unwrap().prompt,
            Some(Prompt::Priority(_))
        ));
    }
    let end = g.view(owner);
    assert!(end.stack.is_empty() && end.resolving.is_none());
    let priority = g.game().priority_prompt(active).unwrap();
    if active == owner {
        assert_eq!(priority.mana_sources.contains(&land_id), !sanctuary.tapped);
        if !sanctuary.tapped {
            assert_eq!(
                g.game().mana_prompt(owner, land_id).unwrap().choices,
                [Mana::Blue]
            );
            tap(&mut g, land_id.0, Mana::Blue);
            assert_eq!(g.view(owner).mana[owner.index()][Mana::Blue.index()], 1);
        }
    }

    // An actual next draw proves the top position without inspecting hidden cards.
    for _ in 0..50 {
        if !g.view(owner).state.own_hand.is_empty() {
            break;
        }
        let decision_actor = g.game().decision_actor().unwrap();
        let action = if matches!(
            g.0.observe(decision_actor).unwrap().prompt,
            Some(Prompt::Priority(_))
        ) {
            Action::Pass
        } else {
            crate::choose_decision(
                g.game(),
                &mut GeneralistPolicy::new(defs),
                &mut WorkBudget { remaining: 10_000 },
            )
            .unwrap()
            .action
        };
        g.act(action);
    }
    let drew = g.view(owner).state.own_hand.into_iter().next().unwrap();
    assert_eq!(
        drew.card,
        if put_card == Some(true) {
            w.target.as_deref().unwrap()
        } else {
            MARKER
        }
    );
    assert_no_private_id(&g.view(opponent), drew.id);
    let projection = json!({
        "entry": {"tapped": sanctuary.tapped, "island": is_island,
                  "controller": sanctuary.controller, "lands_played": entered.turn.unwrap().lands_played},
        "target_candidates": candidates,
        "announced_target": announced,
        "put_card": put_card,
        "final": {"stack_size": end.stack.len(), "library_top": drew.card,
                  "controller_life": end.state.life[owner.index()],
                  "controller_graveyard": card_names(&end, owner, Graveyard),
                  "opponent_graveyard": card_names(&end, opponent, Graveyard),
                  "controller_exile": card_names(&end, owner, Exile)},
    });
    export(
        "SANCTUARY_PROJECTIONS",
        &name,
        &serde_json::to_vec(&projection).unwrap(),
    );
    replay(&g);
}

#[test]
fn entry_counts_current_controller_and_subtype() {
    use layers::Change::{Control, SetBasicLandTypes};
    const EFFECT: &str = "Island state fixture";
    for owner in SEATS {
        let opponent = owner.opponent();
        for (name, card, third_owner, change, qualifies) in [
            (
                "stolen-island-counts",
                "Island",
                opponent,
                Control(owner),
                true,
            ),
            (
                "lost-island-excluded",
                "Island",
                owner,
                Control(opponent),
                false,
            ),
            (
                "gained-island-type-counts",
                "Mountain",
                owner,
                SetBasicLandTypes([BasicLandType::Island].into()),
                true,
            ),
            (
                "lost-island-type-excluded",
                "Island",
                owner,
                SetBasicLandTypes([BasicLandType::Mountain].into()),
                false,
            ),
        ] {
            let mut defs = mtg_cards::turn_scenario_definitions();
            defs.insert(EFFECT.into(), enchantment(Default::default()));
            defs.set_continuous_effects(
                EFFECT,
                vec![continuous::StaticEffect {
                    selection: continuous::Selection::Object(Id(4)),
                    changes: vec![change],
                }],
            )
            .unwrap();
            let mut g = Fixture::new(
                &defs,
                &format!("{name}-{owner:?}"),
                owner,
                [20; 2],
                vec![
                    object(LAND, owner, Hand),
                    object("Island", owner, Battlefield),
                    object("Island", owner, Battlefield),
                    object(card, third_owner, Battlefield),
                    object(EFFECT, opponent, Battlefield),
                    object(INSTANT, owner, Graveyard),
                ],
            );
            let view = g.view(owner);
            let third = &view.characteristics[&Id(4)];
            assert_eq!(
                third.controller == owner && third.subtypes.contains("Island"),
                qualifies
            );
            g.act(Action::PlayLand { land: Id(1) });
            assert_eq!(!current_land(&g.view(owner)).tapped, qualifies);
            assert_eq!(
                g.game().trigger_target_prompt(owner).unwrap().is_some(),
                qualifies
            );
            replay(&g);
        }
    }
}

#[test]
fn entry_projection_applies_type_setting_and_control_to_the_entrant() {
    const EFFECT: &str = "Nonbasic land projection fixture";
    for owner in SEATS {
        let opponent = owner.opponent();
        for change_control in [false, true] {
            let mut defs = mtg_cards::turn_scenario_definitions();
            let (change, count, island_controller, land_controller, name) = if change_control {
                (
                    layers::Change::Control(opponent),
                    3,
                    opponent,
                    opponent,
                    "incoming-control",
                )
            } else {
                (
                    layers::Change::SetBasicLandTypes([BasicLandType::Mountain].into()),
                    2,
                    owner,
                    owner,
                    "incoming-ability-loss",
                )
            };
            defs.insert(EFFECT.into(), enchantment(Default::default()));
            defs.set_continuous_effects(
                EFFECT,
                vec![continuous::StaticEffect {
                    selection: continuous::Selection::NonbasicLands,
                    changes: vec![change],
                }],
            )
            .unwrap();
            let mut objects = vec![
                object(LAND, owner, Hand),
                object(EFFECT, opponent, Battlefield),
                object(INSTANT, opponent, Graveyard),
                object(SORCERY, owner, Graveyard),
            ];
            objects.extend((0..count).map(|_| object("Island", island_controller, Battlefield)));
            let mut g = Fixture::new(&defs, &format!("{name}-{owner:?}"), owner, [20; 2], objects);
            g.act(Action::PlayLand { land: Id(1) });
            let view = g.view(owner);
            let land = current_land(&view);
            assert_eq!(land.controller, land_controller);
            assert!(!land.tapped);
            if change_control {
                let prompt = g.game().trigger_target_prompt(opponent).unwrap().unwrap();
                assert_eq!(prompt.targets, [Target::Object(Id(3))]);
                assert!(g.0.observe(owner).unwrap().prompt.is_none());
                g.act(Action::ChooseTriggerTarget {
                    ability: prompt.ability.object,
                    target: Some(Target::Object(Id(3))),
                });
                g.pair();
                assert_eq!(
                    g.0.observe(opponent).unwrap().prompt,
                    Some(Prompt::Resolution(
                        ResolutionPrompt::MayPutGraveyardCardOnLibraryTop {
                            actor: opponent,
                            target: Id(3),
                        }
                    ))
                );
                g.act(put(true));
                assert_eq!(g.view(owner).state.library_sizes[opponent.index()], 1);
                assert_eq!(named(&g.view(owner), SORCERY, owner, Graveyard), Id(4));
            } else {
                assert!(g.game().trigger_target_prompt(owner).unwrap().is_none());
                assert_eq!(
                    view.characteristics[&land.id].subtypes,
                    ["Mountain".into()].into()
                );
                assert_eq!(
                    g.game().mana_prompt(owner, land.id).unwrap().choices,
                    [Mana::Red]
                );
            }
            replay(&g);
        }
    }
}
