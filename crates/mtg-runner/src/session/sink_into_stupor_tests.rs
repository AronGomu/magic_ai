//! Ordinary Session decisions, information boundaries and replay for both faces.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};

const FRONT: &str = "Sink into Stupor";
const BACK: &str = "Soporific Springs";
const BEARS: &str = "Grizzly Bears";
const MOON: &str = "Blood Moon";
const BOLT: &str = "Lightning Bolt";
const TWINCAST: &str = "Twincast";
const WINDS: &str = "Invoke the Winds";
const BLUE_THREE: [u16; 6] = [0, 3, 0, 0, 0, 0];
const WINDOWS: &str = "fixtures/sink-into-stupor/windows.json";

#[derive(Deserialize)]
struct Entry {
    card: String,
    zone: Zone,
    count: Option<usize>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    life: Option<i32>,
    actor: Vec<Entry>,
    opponent: Vec<Entry>,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        TWINCAST.into(),
        Definition::TargetedSpell {
            cost: ManaCost {
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    defs.insert(
        MOON.into(),
        Definition::Enchantment {
            cost: ManaCost {
                generic: 2,
                required: RED,
                ..Default::default()
            },
            static_abilities: Default::default(),
            cast_triggers: vec![],
            enter_triggers: vec![],
        },
    );
    defs.set_continuous_effects(
        MOON,
        vec![StaticEffect {
            selection: Selection::NonbasicLands,
            changes: vec![Change::SetBasicLandTypes([BasicLandType::Mountain].into())],
        }],
    )
    .unwrap();
    defs
}

fn case<'a>(defs: &'a Definitions, actor: Player, w: &Window) -> Fixture<'a> {
    let opponent = actor.opponent();
    let objects = [(&w.actor, actor), (&w.opponent, opponent)]
        .into_iter()
        .flat_map(|(entries, owner)| {
            entries.iter().flat_map(move |entry| {
                (0..entry.count.unwrap_or(1)).map(move |_| object(&entry.card, owner, entry.zone))
            })
        })
        .collect();
    let mut life = [20; 2];
    life[actor.index()] = w.life.unwrap_or(20);
    Fixture::with_source(
        defs,
        if w.name == "return-owned" {
            opponent
        } else {
            actor
        },
        life,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Sink into Stupor v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{actor:?}", w.name),
            license: "project".into(),
        },
    )
}

fn id(g: &Fixture<'_>, owner: Player, zone: Zone, card: &str) -> Id {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.zone == zone && o.owner == owner && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} in {owner:?} {zone:?}"))
        .id
}

fn funding(g: &Fixture<'_>, actor: Player, mana: Mana, count: usize) -> Vec<ManaUse> {
    let sources: Vec<_> = g
        .view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.zone == Battlefield
                && o.controller == actor
                && !o.tapped
                && o.card
                    == if mana == Mana::Red {
                        "Mountain"
                    } else {
                        "Island"
                    }
        })
        .take(count)
        .map(|o| use_mana(o.id.0, mana))
        .collect();
    assert_eq!(sources.len(), count);
    sources
}

fn announcement(
    g: &Fixture<'_>,
    actor: Player,
    name: &str,
    target: Target,
    mana: Mana,
    count: usize,
) -> Action {
    let mut payment = [0; 6];
    payment[mana.index()] = count as u16;
    staged(
        cast(id(g, actor, Hand, name).0, target, payment),
        funding(g, actor, mana, count),
    )
}

fn snapshot(g: &Fixture<'_>, a: Player, target: &str) -> Value {
    let a_view = g.view(a);
    let b_view = g.view(a.opponent());
    let zone_names = |view: &View, zone| {
        let mut names: Vec<_> = view
            .state
            .own_hand
            .iter()
            .chain(&view.state.public_objects)
            .filter(|o| o.zone == zone && o.owner == view.state.actor)
            .map(|o| o.card.clone())
            .collect();
        names.sort();
        names
    };
    json!({
        "life": [a_view.state.life[a.index()], b_view.state.life[a.opponent().index()]],
        "stack_size": a_view.stack.len(),
        "actor_hand": zone_names(&a_view, Hand),
        "opponent_hand": zone_names(&b_view, Hand),
        "actor_graveyard": zone_names(&a_view, Graveyard),
        "opponent_graveyard": zone_names(&b_view, Graveyard),
        "target_on_battlefield": public(&a_view, target, Battlefield) > 0,
    })
}

fn spell_window(g: &mut Fixture<'_>, a: Player, window: &str) -> Value {
    let b = a.opponent();
    let (target, target_name) = match window {
        "return-spell" => {
            let bear = id(g, a, Battlefield, BEARS);
            g.pass();
            let cast = announcement(g, b, FRONT, Target::Object(bear), Mana::Blue, 3);
            g.act(cast);
            let spell = g.top(b);
            g.pass();
            (spell, FRONT)
        }
        "return-copy" => {
            g.pass();
            g.act(announcement(g, b, BOLT, Target::Player(a), Mana::Red, 1));
            let original = g.top(b);
            g.act(announcement(
                g,
                b,
                TWINCAST,
                Target::Object(original),
                Mana::Blue,
                2,
            ));
            g.pair();
            g.act(Action::Resolve {
                choice: ResolutionChoice::CopyTarget { target: None },
            });
            let copy = g.top(a);
            assert_ne!(copy, original);
            (copy, BOLT)
        }
        "return-owned" => {
            let bear = id(g, a, Battlefield, BEARS);
            g.act(announcement(
                g,
                b,
                WINDS,
                Target::Object(bear),
                Mana::Blue,
                5,
            ));
            g.pair();
            assert_eq!(
                g.view(a)
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == bear)
                    .unwrap()
                    .controller,
                b
            );
            g.pass();
            (bear, BEARS)
        }
        "target-departs" => (id(g, b, Battlefield, BEARS), BEARS),
        _ => unreachable!(),
    };
    let front = id(g, a, Hand, FRONT);
    let blue = funding(g, a, Mana::Blue, 3);
    let targeting = g.query_cast(a, front);
    assert_eq!(targeting.cost.required, [0, 2, 0, 0, 0, 0]);
    assert_eq!(targeting.cost.generic, 1);
    assert!(targeting.targets.contains(&Target::Object(target)));
    let view = g.view(a);
    assert!(targeting.targets.iter().all(|target| match target {
        Target::Object(id) => view.state.public_objects.iter().any(|o| {
            o.id == *id
                && o.controller == b
                && !view.characteristics[id].types.contains(&CardType::Land)
        }),
        Target::Player(_) => false,
    }));
    let action = cast(front.0, Target::Object(target), BLUE_THREE);
    let before = g.game().snapshot().clone();
    let preview = |uses| {
        g.0.query_for_payment(
            g.0.revision,
            a,
            Query::ManaPayment {
                action: Box::new(action.clone()),
                abilities: uses,
            },
            true,
        )
        .unwrap()
    };
    let Prompt::ManaPayment(funded) = preview(blue.clone()) else {
        panic!("expected staged funding");
    };
    assert_eq!(funded.available, BLUE_THREE);
    assert_eq!(g.game().snapshot(), &before);
    g.reject(b, g.0.revision, staged(action.clone(), blue.clone()));
    g.reject(a, g.0.revision, staged(action.clone(), blue[..2].to_vec()));
    let invalid = cast(front.0, Target::Object(blue[0].source), BLUE_THREE);
    g.reject(a, g.0.revision, staged(invalid, blue.clone()));

    let action = staged(action, blue);
    if window == "return-owned" {
        g.bot(&action);
    } else {
        g.act(action);
    }
    let top = g.top(a);
    let view = g.view(b);
    assert_no_private_id(&view, front);
    assert_eq!(view.characteristics[&top].name, FRONT);
    assert_eq!(view.characteristics[&top].types, [CardType::Instant].into());
    assert_eq!(view.characteristics[&top].colors, [Color::Blue].into());
    let target_copy = view
        .state
        .public_objects
        .iter()
        .any(|o| o.id == target && o.spell_copy);
    assert_eq!(target_copy, window == "return-copy");
    let announced = json!({
        "target": target_name,
        "target_copy": target_copy,
        "stack_size": view.stack.len(),
        "mana_value": view.mana_values[&top],
        "tapped_islands": view.state.public_objects.iter()
            .filter(|o| o.zone == Battlefield && o.controller == a && o.card == "Island" && o.tapped)
            .count(),
    });

    if window == "target-departs" {
        g.pass();
        g.act(announcement(
            g,
            b,
            BOLT,
            Target::Object(target),
            Mana::Red,
            1,
        ));
        g.pair();
        assert_eq!(g.top(a), top);
        assert!(!g.view(a).characteristics.contains_key(&target));
    }
    g.pair();
    let resolved = snapshot(g, a, target_name);
    assert!(!g.view(a).characteristics.contains_key(&target));
    match window {
        "return-spell" => {
            let returned = id(g, b, Hand, FRONT);
            assert_ne!(returned, target);
            assert_no_private_id(&g.view(a), returned);
        }
        "return-copy" => {
            assert_eq!(g.view(a).stack.len(), 1);
            assert!(g.view(b).state.own_hand.is_empty());
            g.pair();
            assert_eq!(g.view(a).state.life[a.index()], 17);
            id(g, b, Graveyard, BOLT);
        }
        "return-owned" => {
            let returned = id(g, a, Hand, BEARS);
            assert_ne!(returned, target);
            assert_no_private_id(&g.view(b), returned);
        }
        _ => {
            id(g, b, Graveyard, BEARS);
        }
    }
    assert!(g.view(a).stack.is_empty());
    json!({"announced": announced, "resolved": resolved, "settled": snapshot(g, a, target_name)})
}

fn land_window(g: &mut Fixture<'_>, a: Player, window: &str) -> Value {
    let front = id(g, a, Hand, FRONT);
    let another = id(g, a, Hand, "Island");
    let Some(Prompt::Priority(menu)) = g.0.observe_for_payment(a, true).unwrap().prompt else {
        panic!("expected land play");
    };
    assert_eq!(menu.land_faces.get(&front).map(String::as_str), Some(BACK));
    assert_eq!(menu.lands, [front, another]);
    if window == "land-pay" {
        assert!(menu.spells.contains(&front));
    }
    assert_no_private_id(&g.view(a.opponent()), front);
    let view = g.view(a);
    assert_eq!(view.mana_values[&front], 3);
    assert_eq!(
        view.characteristics[&front].types,
        [CardType::Instant].into()
    );

    let play = Action::PlayLand { land: front };
    g.reject(a.opponent(), g.0.revision, play.clone());
    if window == "land-decline" {
        g.bot(&play);
    } else {
        g.act(play);
    }
    let choice = match g.0.observe(a).unwrap().prompt {
        Some(Prompt::Replacement(p)) => {
            let life = g.view(a).state.life[a.index()];
            let ReplacementEvent::EntryLife { entry_life, .. } = p.event else {
                panic!("expected the entry life choice");
            };
            assert_eq!(entry_life, 3);
            assert_eq!(p.actor, a);
            assert!(p.confirm);
            assert_eq!(p.effects[0].source_card, BACK);
            assert_eq!(g.view(a).turn.unwrap().lands_played, 0);
            assert_eq!(g.view(a).state.own_hand[0].id, front);
            assert!(g.view(a).stack.is_empty());
            assert_no_private_id(&g.view(a.opponent()), front);
            let action = Action::ConfirmReplacement {
                effect: p.effects[0].id,
                accept: window == "land-pay",
            };
            g.reject(a.opponent(), g.0.revision, action.clone());
            g.reject(a, g.0.revision - 1, action.clone());
            g.reject(a, g.0.revision, Action::Pass);
            g.reject(
                a,
                g.0.revision,
                Action::ChooseReplacement {
                    effect: p.effects[0].id,
                },
            );
            if window == "land-decline" {
                g.bot(&action);
            } else {
                assert_eq!(window, "land-pay");
                g.act(action);
            }
            json!({"amount": entry_life, "life_before": life, "stack_size": 0})
        }
        _ => {
            assert!(matches!(window, "land-unaffordable" | "land-blood-moon"));
            Value::Null
        }
    };
    let land = id(g, a, Battlefield, BACK);
    assert_ne!(land, front);
    let view = g.view(a);
    let faces = g.game().object_faces(land).unwrap();
    assert_eq!(
        (faces.original, faces.underlying, faces.effective),
        (FRONT, BACK, BACK)
    );
    assert!(faces.is_back_face_up());
    assert_eq!(view.characteristics[&land].types, [CardType::Land].into());
    assert!(view.characteristics[&land].colors.is_empty());
    assert_eq!(view.mana_values[&land], 0);
    assert!(view.stack.is_empty());
    assert_eq!(view.turn.unwrap().lands_played, 1);
    g.reject(a, g.0.revision, Action::PlayLand { land: another });
    let entered = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == land)
        .unwrap();
    assert_eq!(
        entered.tapped,
        matches!(window, "land-decline" | "land-unaffordable")
    );
    let usable_mana = g.game().mana_prompt(a, land).ok().map(|p| {
        assert_eq!(p.choices.len(), 1);
        p.choices[0]
    });
    assert_eq!(
        usable_mana,
        match window {
            "land-pay" => Some(Mana::Blue),
            "land-blood-moon" => Some(Mana::Red),
            _ => None,
        }
    );
    if let Some(mana) = usable_mana {
        tap(g, land.0, mana);
        assert_eq!(g.view(a).mana[a.index()][mana.index()], 1);
    }
    json!({
        "choice": choice,
        "entered": {
            "name": entered.card,
            "mana_value": view.mana_values[&land],
            "life": view.state.life[a.index()],
            "tapped": entered.tapped,
            "mana": usable_mana,
            "land_plays": 1,
            "stack_size": view.stack.len(),
        },
    })
}

#[test]
fn pinned_windows_replay_and_compare_in_both_seats() {
    let defs = definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/sink-into-stupor/windows.json"
    ))
    .unwrap();
    for w in windows {
        for actor in [Player::One, Player::Two] {
            let mut game = case(&defs, actor, &w);
            let values = if w.name.starts_with("land-") {
                land_window(&mut game, actor, &w.name)
            } else {
                spell_window(&mut game, actor, &w.name)
            };
            if let Some(dir) = std::env::var_os("STUPOR_PROJECTIONS") {
                let path = std::path::PathBuf::from(dir).join(format!("{}-{actor:?}.json", w.name));
                std::fs::write(path, serde_json::to_vec_pretty(&values).unwrap()).unwrap();
            }
            game.replay_to("STUPOR_RECORDINGS");
        }
    }
}

#[test]
fn last_three_life_can_be_paid_and_the_game_ends_after_entry() {
    let defs = definitions();
    for actor in [Player::One, Player::Two] {
        let mut life = [20; 2];
        life[actor.index()] = 3;
        let mut g = Fixture::new(
            &defs,
            &format!("land-last-life-{actor:?}"),
            actor,
            life,
            vec![object(FRONT, actor, Hand)],
        );
        g.act(Action::PlayLand { land: Id(1) });
        let p = g.game().replacement_prompt(actor).unwrap().unwrap();
        assert_eq!(g.view(actor).state.life[actor.index()], 3);
        g.act(Action::ConfirmReplacement {
            effect: p.effects[0].id,
            accept: true,
        });
        let view = g.view(actor);
        assert_eq!(view.state.life[actor.index()], 0);
        assert_eq!(view.progress, Progress::Winner(actor.opponent()));
        assert!(
            !view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == BACK)
                .unwrap()
                .tapped
        );
        g.replay_to("STUPOR_RECORDINGS");
    }
}

#[test]
fn exile_play_permission_uses_either_face_and_keeps_the_physical_owner() {
    let defs = definitions();
    for actor in [Player::One, Player::Two] {
        let owner = actor.opponent();
        for play_land in [false, true] {
            let mut g = Fixture::new(
                &defs,
                &format!("exile-play-{play_land}-{actor:?}"),
                actor,
                [20; 2],
                vec![
                    object("Dauthi Voidwalker", actor, Battlefield),
                    object("Lotus Petal", actor, Battlefield),
                    object(FRONT, owner, Hand),
                    object("Island", owner, Battlefield),
                    object("Island", owner, Battlefield),
                    object("Island", owner, Battlefield),
                    object(BEARS, owner, Battlefield),
                    object("Wasteland", owner, Battlefield),
                ],
            );
            g.pass();
            g.act(announcement(
                &g,
                owner,
                FRONT,
                Target::Object(Id(2)),
                Mana::Blue,
                3,
            ));
            g.pair();
            let exiled = id(&g, owner, Exile, FRONT);
            let play = Action::PlayLand { land: exiled };
            g.reject(actor, g.0.revision, play.clone());
            g.act(Action::ActivateSacrifice {
                source: Id(1),
                sacrifice: Id(1),
                payment: [0; 6],
            });
            g.pair();
            g.act(Action::Resolve {
                choice: ResolutionChoice::ExilePlayPermission { card: exiled },
            });
            let menu = g.game().priority_prompt(actor).unwrap();
            assert_eq!(menu.land_faces[&exiled], BACK);
            assert!(menu.spells.contains(&exiled));
            if play_land {
                g.act(play);
                let prompt = g.game().replacement_prompt(actor).unwrap().unwrap();
                assert_eq!(prompt.actor, actor);
                g.act(Action::ConfirmReplacement {
                    effect: prompt.effects[0].id,
                    accept: true,
                });
                let land = id(&g, owner, Battlefield, BACK);
                let view = g.view(actor);
                let entered = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == land)
                    .unwrap();
                assert_eq!(entered.controller, actor);
                assert_eq!(view.state.life[actor.index()], 17);
                assert!(view.exile_play_permissions.is_empty());
                g.pass();
                g.act(Action::ActivateLand {
                    source: Id(8),
                    target: Target::Object(land),
                });
                g.pair();
                assert!(!g.view(actor).transformed_fronts.contains_key(&land));
            } else {
                let cast = g.query_cast(actor, exiled);
                assert!(cast.cost.is_zero());
                g.act(super::cast(exiled.0, Target::Object(Id(7)), [0; 6]));
                g.pair();
                assert!(g.view(actor).exile_play_permissions.is_empty());
                assert_eq!(g.view(actor).turn.unwrap().lands_played, 0);
            }
            let fresh = id(&g, owner, Graveyard, FRONT);
            let view = g.view(actor);
            assert_eq!(view.mana_values[&fresh], 3);
            assert_eq!(
                view.characteristics[&fresh].types,
                [CardType::Instant].into()
            );
            assert_eq!(view.characteristics[&fresh].colors, [Color::Blue].into());
            g.replay_to("STUPOR_RECORDINGS");
        }
    }
}

#[test]
fn only_opposing_spells_are_targets_and_uncounterability_does_not_stop_the_move() {
    let defs = definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("uncounterable-and-target-domain-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(FRONT, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Volcanic Island", actor, Battlefield),
                object(BOLT, actor, Hand),
                object("Veil of Summer", opponent, Hand),
                object("Forest", opponent, Battlefield),
                object("Mountain", opponent, Battlefield),
                object(BOLT, opponent, Hand),
                object("Wasteland", opponent, Battlefield),
            ],
        );
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: Id(7),
                payment: [0, 0, 0, 0, 1, 0],
            },
            vec![use_mana(8, Mana::Green)],
        ));
        g.pair();
        g.pass();
        g.act(announcement(
            &g,
            opponent,
            BOLT,
            Target::Player(actor),
            Mana::Red,
            1,
        ));
        let opposing_bolt = g.top(opponent);
        assert!(g.view(actor).uncounterable_players.contains(&opponent));
        g.act(Action::ActivateLand {
            source: Id(11),
            target: Target::Object(Id(5)),
        });
        let ability = g.top(opponent);
        g.pass();
        g.act(staged(
            cast(6, Target::Player(opponent), RED),
            vec![use_mana(5, Mana::Red)],
        ));
        let own_bolt = g.top(actor);
        let prompt = g.query_cast(actor, Id(1));
        assert_eq!(prompt.targets, [Target::Object(opposing_bolt)]);
        for illegal in [ability, own_bolt] {
            let action = announcement(&g, actor, FRONT, Target::Object(illegal), Mana::Blue, 3);
            g.reject(actor, g.0.revision, action);
        }
        g.act(announcement(
            &g,
            actor,
            FRONT,
            Target::Object(opposing_bolt),
            Mana::Blue,
            3,
        ));
        g.pair();
        let returned = id(&g, opponent, Hand, BOLT);
        assert_ne!(returned, opposing_bolt);
        assert_no_private_id(&g.view(actor), returned);
        assert_eq!(
            g.view(actor)
                .stack
                .iter()
                .map(|s| s.object)
                .collect::<Vec<_>>(),
            [ability, own_bolt]
        );
        g.replay_to("STUPOR_RECORDINGS");
    }
}

#[test]
fn entry_life_respects_payment_bans_and_independent_tapped_replacements() {
    let mut defs = definitions();
    for (name, rule) in [
        (
            "Life payment restriction",
            StaticAbility::PlayersCantPayLife,
        ),
        (
            "Land entry restriction",
            StaticAbility::PermanentsEnterTapped {
                card_type: Some(CardType::Land),
                controller: EntryController::Any,
            },
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [rule].into(),
                ability: None,
            },
        );
    }
    for actor in [Player::One, Player::Two] {
        for (name, can_pay) in [
            ("Life payment restriction", false),
            ("Land entry restriction", true),
        ] {
            let mut g = Fixture::new(
                &defs,
                &format!("{name}-{actor:?}"),
                actor,
                [20; 2],
                vec![
                    object(FRONT, actor, Hand),
                    object(name, actor.opponent(), Battlefield),
                ],
            );
            g.act(Action::PlayLand { land: Id(1) });
            if can_pay {
                let order = g.game().replacement_prompt(actor).unwrap().unwrap();
                assert!(!order.confirm);
                assert_eq!(order.effects.len(), 2);
                let own = order
                    .effects
                    .iter()
                    .find(|e| e.source_card == BACK)
                    .unwrap();
                g.act(Action::ChooseReplacement { effect: own.id });
                let entry = g.game().replacement_prompt(actor).unwrap().unwrap();
                assert!(entry.confirm);
                assert_eq!(entry.effects[0].id, own.id);
                assert_eq!(g.view(actor).state.life[actor.index()], 20);
                g.act(Action::ConfirmReplacement {
                    effect: own.id,
                    accept: true,
                });
            } else {
                assert!(g.game().replacement_prompt(actor).unwrap().is_none());
            }
            let view = g.view(actor);
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.card == BACK)
                    .unwrap()
                    .tapped
            );
            assert_eq!(
                view.state.life[actor.index()],
                if can_pay { 17 } else { 20 }
            );
            g.replay_to("STUPOR_RECORDINGS");
        }
    }
}
