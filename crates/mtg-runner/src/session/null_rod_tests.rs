//! Null Rod through the ordinary Session priority and staging contracts.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};
use std::path::Path;

const WINDOWS: &str = "fixtures/null-rod/windows.json";
const ROD: &str = "Null Rod";
const PETAL: &str = "Lotus Petal";
const CRYPT: &str = "Tormod's Crypt";
const LATTICE: &str = "Mycosynth Lattice";
const GREEN_TWO: [u16; 6] = [0, 0, 0, 0, 2, 0];
const GREEN_SIX: [u16; 6] = [0, 0, 0, 0, 6, 0];
const WHITE_GREEN: [u16; 6] = [1, 0, 0, 0, 1, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
struct WindowObject {
    card: String,
    zone: Zone,
    count: Option<usize>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    actor: Vec<WindowObject>,
    opponent: Vec<WindowObject>,
}

fn fixture<'a>(defs: &'a Definitions, actor: Player, window: &Window) -> Fixture<'a> {
    let objects = [(&window.actor, actor), (&window.opponent, actor.opponent())]
        .into_iter()
        .flat_map(|(side, owner)| {
            side.iter().flat_map(move |entry| {
                (0..entry.count.unwrap_or(1)).map(move |_| object(&entry.card, owner, entry.zone))
            })
        })
        .collect();
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Null Rod v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{actor:?}", window.name),
            license: "project".into(),
        },
    )
}

fn ids(game: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Vec<Id> {
    let view = game.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .filter(|o| o.owner == owner && o.card == card && o.zone == zone)
        .map(|o| o.id)
        .collect()
}

fn id(game: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    let matches = ids(game, owner, card, zone);
    assert_eq!(matches.len(), 1, "{owner:?}: {card} in {zone:?}");
    matches[0]
}

fn query(game: &Fixture<'_>, actor: Player, query: Query) -> Result<Prompt, String> {
    game.0
        .query_for_payment(game.0.revision, actor, query, true)
}

fn priority(game: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = game.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected priority for {actor:?}");
    };
    prompt
}

fn payment(
    game: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: Vec<ManaUse>,
) -> Result<ManaPaymentPrompt, String> {
    query(
        game,
        actor,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities,
        },
    )
    .map(|prompt| match prompt {
        Prompt::ManaPayment(prompt) => prompt,
        _ => panic!("expected a funding prompt"),
    })
}

fn pay(
    game: &mut Fixture<'_>,
    actor: Player,
    action: Action,
    abilities: Vec<ManaUse>,
    expected: [u16; 6],
) -> ManaPaymentPrompt {
    let before = game.0.inspect().unwrap();
    let funded = payment(game, actor, &action, abilities.clone()).unwrap();
    assert_eq!(funded.available, expected);
    assert_eq!(game.0.inspect().unwrap(), before);
    game.act(staged(action, abilities));
    assert_eq!(game.view(actor).mana[actor.index()], [0; 6]);
    funded
}

fn artifact_actions(game: &Fixture<'_>, actor: Player, land: &str, enabled: bool) -> Value {
    let petal = id(game, actor, PETAL, Battlefield);
    let crypt = id(game, actor, CRYPT, Battlefield);
    let land = id(game, actor, land, Battlefield);
    let options = priority(game, actor);
    let petal_offered = options.mana_sources.contains(&petal);
    let crypt_offered = options.artifact_ability_sources.contains(&crypt);
    let land_offered = options.mana_sources.contains(&land);
    assert_eq!(petal_offered, enabled);
    assert_eq!(crypt_offered, enabled);
    assert!(land_offered);
    assert_eq!(query(game, actor, Query::Mana(petal)).is_ok(), enabled);
    assert_eq!(
        query(game, actor, Query::ArtifactActivation(crypt)).is_ok(),
        enabled
    );
    assert!(query(game, actor, Query::Mana(land)).is_ok());
    assert!(
        game.0
            .observe_for_payment(actor.opponent(), true)
            .unwrap()
            .prompt
            .is_none()
    );
    json!({"petal_mana": petal_offered, "crypt_activation": crypt_offered, "basic_mana": land_offered})
}

fn reject_activations(game: &mut Fixture<'_>, actor: Player) -> Action {
    let petal = id(game, actor, PETAL, Battlefield);
    let crypt = id(game, actor, CRYPT, Battlefield);
    let tap = Action::TapLand {
        source: petal,
        mana: Mana::Red,
    };
    game.reject(actor, game.0.revision, tap.clone());
    game.reject(
        actor,
        game.0.revision,
        Action::ActivateArtifact {
            source: crypt,
            target: actor.opponent(),
        },
    );
    tap
}

fn cast_and_departure(game: &mut Fixture<'_>, actor: Player) -> (Value, usize, Action) {
    let opponent = actor.opponent();
    let petal = id(game, actor, PETAL, Battlefield);
    let crypt = id(game, actor, CRYPT, Battlefield);
    let rod_card = id(game, actor, ROD, Hand);
    let hand = artifact_actions(game, actor, "Island", true);
    assert!(priority(game, actor).untargeted_spells.contains(&rod_card));
    let cast_rod = Action::CastSpell {
        spell: rod_card,
        payment: GREEN_TWO,
    };
    let forests = ids(game, actor, "Forest", Battlefield);
    let funding = forests
        .iter()
        .map(|&source| ManaUse {
            source,
            mana: Mana::Green,
        })
        .collect::<Vec<_>>();
    game.reject(
        actor,
        game.0.revision,
        staged(cast_rod.clone(), funding[..1].to_vec()),
    );
    let paid = pay(game, actor, cast_rod, funding, GREEN_TWO);
    assert_eq!(
        paid.cost,
        ManaCost {
            generic: 2,
            ..Default::default()
        }
    );
    let rod_spell = game.top(actor);
    assert_ne!(rod_card, rod_spell);
    let view = game.view(actor);
    let stack = json!({
        "mana_value": view.mana_values[&rod_spell],
        "colorless": view.characteristics[&rod_spell].colors.is_empty(),
        "artifact": view.characteristics[&rod_spell].types == [CardType::Artifact].into(),
        "mana_paid": forests.iter().filter(|source| view.state.public_objects.iter().any(
            |o| o.id == **source && o.tapped)).count(),
        "available": artifact_actions(game, actor, "Island", true),
    });
    game.pair();

    let rod = id(game, actor, ROD, Battlefield);
    assert_ne!(rod, rod_spell);
    let blocked = artifact_actions(game, actor, "Island", false);
    let blocked_index = game.0.game.as_ref().unwrap().log.len();
    let invalid_tap = reject_activations(game, actor);
    game.pass();
    let blocked_opponent = artifact_actions(game, opponent, "Plains", false);
    reject_activations(game, opponent);

    let disenchant = id(game, opponent, "Disenchant", Hand);
    let plains = id(game, opponent, "Plains", Battlefield);
    let forest = id(game, opponent, "Forest", Battlefield);
    let opposing_petal = id(game, opponent, PETAL, Battlefield);
    let remove = cast(disenchant.0, Target::Object(rod), WHITE_GREEN);
    let white = use_mana(plains.0, Mana::White);
    let forbidden = vec![white, use_mana(opposing_petal.0, Mana::Green)];
    let initial = payment(game, opponent, &remove, vec![]).unwrap();
    assert_eq!(
        initial
            .mana_sources
            .iter()
            .map(|p| p.source)
            .collect::<Vec<_>>(),
        [plains, forest]
    );
    let still_unfunded = game.0.inspect().unwrap();
    assert_eq!(
        payment(game, opponent, &remove, forbidden.clone()).unwrap_err(),
        Error::IllegalObject.to_string()
    );
    assert_eq!(game.0.inspect().unwrap(), still_unfunded);
    game.reject(opponent, game.0.revision, staged(remove.clone(), forbidden));
    game.reject(actor, game.0.revision, remove.clone());
    game.reject(opponent, game.0.revision - 1, remove.clone());
    pay(
        game,
        opponent,
        remove,
        vec![white, use_mana(forest.0, Mana::Green)],
        WHITE_GREEN,
    );
    game.pair();
    assert_ne!(id(game, actor, ROD, Graveyard), rod);
    let restored = artifact_actions(game, actor, "Island", true);

    game.bot(&Action::ActivateArtifact {
        source: crypt,
        target: opponent,
    });
    assert_eq!(game.view(actor).stack.len(), 1);
    game.pair();
    let bolt = id(game, actor, BOLT, Hand);
    let bears = id(game, opponent, "Grizzly Bears", Battlefield);
    let action = cast(bolt.0, Target::Object(bears), RED);
    pay(game, actor, action, vec![use_mana(petal.0, Mana::Red)], RED);
    assert_eq!(game.view(actor).stack.len(), 1);
    assert_eq!(game.view(actor).mana[actor.index()], [0; 6]);
    game.pair();
    let effects = json!({
        "rod_graveyard": !ids(game, actor, ROD, Graveyard).is_empty(),
        "crypt_paid": !ids(game, actor, CRYPT, Graveyard).is_empty(),
        "petal_paid": !ids(game, actor, PETAL, Graveyard).is_empty(),
        "grave_exiled": !ids(game, opponent, PITCH, Exile).is_empty(),
        "creature_destroyed": !ids(game, opponent, "Grizzly Bears", Graveyard).is_empty(),
    });
    assert_eq!(
        effects,
        json!({
            "rod_graveyard": true, "crypt_paid": true, "petal_paid": true,
            "grave_exiled": true, "creature_destroyed": true,
        })
    );
    (
        json!({
            "hand": hand, "stack": stack, "battlefield": blocked,
            "battlefield_opponent": blocked_opponent, "removed": restored, "effects": effects,
        }),
        blocked_index,
        invalid_tap,
    )
}

fn land_actions(
    game: &Fixture<'_>,
    actor: Player,
    island: Id,
    waste: Id,
    target: Id,
    artifact: bool,
) -> Value {
    let view = game.view(actor);
    let prompt = priority(game, actor);
    let island_mana = prompt.mana_sources.contains(&island);
    let waste_mana = prompt.mana_sources.contains(&waste);
    let waste_activation = prompt.targeted_ability_sources.contains(&waste);
    assert_eq!([island_mana, waste_mana, waste_activation], [!artifact; 3]);
    for source in [island, waste] {
        assert_eq!(query(game, actor, Query::Mana(source)).is_ok(), !artifact);
        assert_eq!(
            view.characteristics[&source]
                .types
                .contains(&CardType::Artifact),
            artifact
        );
        assert!(
            view.characteristics[&source]
                .types
                .contains(&CardType::Land)
        );
        assert!(view.characteristics[&source].abilities.contains("printed"));
    }
    let activation = query(game, actor, Query::Activation(waste));
    if artifact {
        assert_eq!(activation.unwrap_err(), Error::IllegalObject.to_string());
    } else {
        let Prompt::Activation(activation) = activation.unwrap() else {
            panic!("expected Wasteland targets");
        };
        assert!(activation.targets.contains(&Target::Object(target)));
    }
    json!({
        "island_is_artifact": view.characteristics[&island].types.contains(&CardType::Artifact),
        "wasteland_is_artifact": view.characteristics[&waste].types.contains(&CardType::Artifact),
        "island_mana": island_mana, "wasteland_mana": waste_mana,
        "wasteland_activation": waste_activation,
    })
}

fn current_artifact_type(game: &mut Fixture<'_>, actor: Player) -> (Value, usize, Action) {
    let island = id(game, actor, "Island", Battlefield);
    let waste = id(game, actor, "Wasteland", Battlefield);
    let target = id(game, actor.opponent(), "Ancient Tomb", Battlefield);
    let initial = land_actions(game, actor, island, waste, target, false);
    let lattice = id(game, actor, LATTICE, Hand);
    let forests = ids(game, actor, "Forest", Battlefield);
    let payment = forests
        .iter()
        .map(|&source| ManaUse {
            source,
            mana: Mana::Green,
        })
        .collect();
    // The artifact *spell* is legal while Null Rod is already on the battlefield.
    pay(
        game,
        actor,
        Action::CastSpell {
            spell: lattice,
            payment: GREEN_SIX,
        },
        payment,
        GREEN_SIX,
    );
    game.pair();
    let with_lattice = land_actions(game, actor, island, waste, target, true);
    assert!(priority(game, actor).mana_sources.is_empty());
    let tap = Action::TapForMana { source: island };
    game.reject(actor, game.0.revision, tap.clone());
    game.reject(
        actor,
        game.0.revision,
        Action::ActivateLand {
            source: waste,
            target: Target::Object(target),
        },
    );
    let index = game.0.game.as_ref().unwrap().log.len();
    game.bot(&Action::Pass);
    (
        json!({"before_lattice": initial, "with_lattice": with_lattice}),
        index,
        tap,
    )
}

fn verify(
    game: &Fixture<'_>,
    actor: Player,
    projection: Option<Value>,
    index: usize,
    illegal: Action,
) {
    let active = game.0.game.as_ref().unwrap();
    let defs = game.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    let mut forged = record.case.clone();
    forged.decisions.insert(
        index,
        Decision {
            actor,
            action: illegal,
        },
    );
    assert_eq!(
        rules::execute(&forged, defs).unwrap_err(),
        format!("decision {index}: {}", Error::IllegalObject)
    );
    for (index, decision) in &game.1 {
        assert_eq!(record.case.decisions[*index], *decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| game.view(p))
    );
    for point in &record.checkpoints {
        let [one, two] = &point.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (viewer, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert!(!viewer.characteristics.contains_key(&hidden.id));
            }
        }
    }
    let export = |variable: &str, output: &[u8]| {
        if let Some(dir) = std::env::var_os(variable) {
            std::fs::write(
                Path::new(&dir).join(format!("{}.json", record.case.name)),
                output,
            )
            .unwrap();
        }
    };
    export("NULL_ROD_RECORDINGS", &bytes);
    if let Some(projection) = projection {
        export(
            "NULL_ROD_PROJECTIONS",
            &serde_json::to_vec_pretty(&projection).unwrap(),
        );
    }
}

#[test]
fn native_windows_replay_in_both_seat_orders() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Use only the Lattice's battlefield type effect. Its other clauses
    // are immaterial to a colorless cost and the ensuing priority menu.
    defs.insert(
        LATTICE.into(),
        Definition::Artifact {
            cost: ManaCost {
                generic: 6,
                ..Default::default()
            },
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    defs.set_continuous_effects(
        LATTICE,
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Battlefield,
                card_type: None,
                color: None,
                controller: None,
            },
            changes: vec![Change::AddTypesAndSubtypes {
                types: [CardType::Artifact].into(),
                subtypes: Default::default(),
            }],
        }],
    )
    .unwrap();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/null-rod/windows.json")).unwrap();
    for window in &windows {
        for actor in SEATS {
            let mut game = fixture(&defs, actor, window);
            let (projection, index, illegal) = match window.name.as_str() {
                "cast-and-departure" => cast_and_departure(&mut game, actor),
                "current-artifact-type" => current_artifact_type(&mut game, actor),
                name => panic!("unexpected window {name}"),
            };
            verify(&game, actor, Some(projection), index, illegal);
        }
    }
}

#[test]
fn null_rod_stops_equip_but_preserves_cast_trigger_and_attachment() {
    let definitions = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &definitions,
            &format!("equipment-trigger-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(ROD, opponent, Battlefield),
                object("Cori-Steel Cutter", actor, Battlefield),
                object("Grizzly Bears", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object(BOLT, actor, Hand),
                object(BOLT, actor, Hand),
            ],
        );
        let equip = Action::Equip {
            source: Id(2),
            target: Id(3),
            payment: [0, 1, 0, 1, 0, 0],
        };
        let funding = vec![use_mana(4, Mana::Blue), use_mana(5, Mana::Red)];
        assert!(!priority(&game, actor).equip_sources.contains(&Id(2)));
        assert_eq!(
            query(&game, actor, Query::Equip(Id(2))).unwrap_err(),
            Error::IllegalObject.to_string()
        );
        assert_eq!(
            payment(&game, actor, &equip, funding.clone()).unwrap_err(),
            Error::IllegalObject.to_string()
        );
        let forbidden = staged(equip, funding);
        let revision = game.0.revision;
        game.reject(actor, revision, forbidden.clone());
        for (bolt, land) in [(8, 6), (9, 7)] {
            game.act(staged(
                cast(bolt, Target::Player(opponent), RED),
                vec![use_mana(land, Mana::Red)],
            ));
            game.pair();
        }
        let Some(Prompt::Resolution(ResolutionPrompt::Attach {
            equipment,
            creature,
            ..
        })) = game.0.observe(actor).unwrap().prompt
        else {
            panic!("expected Cutter's triggered attachment decision");
        };
        assert_eq!(equipment, Id(2));
        game.act(Action::Resolve {
            choice: ResolutionChoice::Attach { attach: true },
        });
        game.pair();
        let view = game.view(actor);
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == equipment)
                .unwrap()
                .attached_to,
            Some(creature)
        );
        assert_eq!(view.state.life[opponent.index()], 14);
        verify(&game, actor, None, 0, forbidden);
    }
}
