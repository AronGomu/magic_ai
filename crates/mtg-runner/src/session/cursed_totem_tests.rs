//! Ordinary Session decisions and replay in the paired native inputs.
use super::*;
use mtg_core::{
    PublicObject,
    game::{continuous, layers::Change},
};
use serde_json::{Value, json};

const WINDOWS: &str = "fixtures/cursed-totem/windows.json";
const TOTEM: &str = "Cursed Totem";
const DRYAD: &str = "Dryad Arbor";
const PETAL: &str = "Lotus Petal";
const PASHALIK: &str = "Pashalik Mons";
const SUPPLIER: &str = "Stitcher's Supplier";
const HEARSE: &str = "Unlicensed Hearse";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WindowObject {
    card: String,
    zone: Zone,
    count: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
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
            revision: "C03 Cursed Totem v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{actor:?}", window.name),
            license: "project".into(),
        },
    )
}

fn objects(view: &View) -> impl Iterator<Item = &PublicObject> {
    view.state.public_objects.iter().chain(&view.state.own_hand)
}

fn id(game: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    let view = game.view(owner);
    let mut matches =
        objects(&view).filter(|o| o.owner == owner && o.card == card && o.zone == zone);
    let found = matches
        .next()
        .unwrap_or_else(|| panic!("{owner:?}: {card} missing from {zone:?}"));
    assert!(matches.next().is_none());
    found.id
}

fn land_mana(game: &Fixture<'_>, actor: Player, card: &str, mana: Mana) -> Vec<ManaUse> {
    game.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.card == card && o.controller == actor)
        .map(|o| ManaUse { source: o.id, mana })
        .collect()
}

fn query(game: &Fixture<'_>, actor: Player, query: Query) -> Result<Prompt, String> {
    game.0
        .query_for_payment(game.0.revision, actor, query, true)
}

fn priority(game: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = game.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected staged priority");
    };
    prompt
}

fn funding(
    game: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: Vec<ManaUse>,
) -> Result<Prompt, String> {
    query(
        game,
        actor,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities,
        },
    )
}

fn reject(game: &mut Fixture<'_>, actor: Player, action: Action) -> (usize, Decision) {
    let index = game.0.game.as_ref().unwrap().log.len();
    let revision = game.0.revision;
    game.reject(actor, revision, action.clone());
    (index, Decision { actor, action })
}

fn sources(game: &Fixture<'_>, actor: Player, blocked: bool, petal_present: bool) -> Value {
    let prompt = priority(game, actor);
    let dryad = id(game, actor, DRYAD, Battlefield);
    let pashalik = id(game, actor, PASHALIK, Battlefield);
    let basic = id(game, actor, "Island", Battlefield);
    let petal = petal_present
        && prompt
            .mana_sources
            .contains(&id(game, actor, PETAL, Battlefield));
    assert_eq!(
        game.view(actor).characteristics[&dryad].types,
        [CardType::Land, CardType::Creature].into()
    );
    for (request, offered) in [
        (Query::Mana(dryad), prompt.mana_sources.contains(&dryad)),
        (
            Query::SacrificeActivation(pashalik),
            prompt.sacrifice_ability_sources.contains(&pashalik),
        ),
    ] {
        assert_eq!(offered, !blocked);
        match query(game, actor, request) {
            Ok(_) => assert!(!blocked),
            Err(error) => {
                assert!(blocked);
                assert_eq!(error, Error::IllegalObject.to_string());
            }
        }
    }
    assert!(prompt.mana_sources.contains(&basic));
    assert_eq!(petal, petal_present);
    json!({
        "dryad_mana": prompt.mana_sources.contains(&dryad),
        "pashalik_activation": prompt.sacrifice_ability_sources.contains(&pashalik),
        "basic_mana": prompt.mana_sources.contains(&basic),
        "petal_mana": petal,
    })
}

fn cast_and_departure(g: &mut Fixture<'_>, actor: Player) -> (Value, Vec<(usize, Decision)>) {
    let other = actor.opponent();
    let hand = id(g, actor, TOTEM, Hand);
    let cast_totem = Action::CastSpell {
        spell: hand,
        payment: [0, 0, 0, 0, 2, 0],
    };
    let mut projection = json!({"hand": sources(g, actor, false, true)});
    let forests = land_mana(g, actor, "Forest", Mana::Green);
    let before = g.0.inspect().unwrap();
    let Prompt::ManaPayment(preview) = funding(g, actor, &cast_totem, forests.clone()).unwrap()
    else {
        panic!("expected Totem funding");
    };
    assert_eq!(preview.cost.generic, 2);
    assert_eq!(preview.available, [0, 0, 0, 0, 2, 0]);
    assert_eq!(g.0.inspect().unwrap(), before);
    g.act(staged(cast_totem, forests));
    let stack = g.top(actor);
    let view = g.view(actor);
    assert_ne!(stack, hand);
    let c = &view.characteristics[&stack];
    assert_eq!(c.types, [CardType::Artifact].into());
    assert!(c.colors.is_empty());
    assert_eq!(view.mana_values[&stack], 2);
    projection["stack"] = json!({
        "mana_value": view.mana_values[&stack],
        "artifact": c.types.contains(&CardType::Artifact),
        "colorless": c.colors.is_empty(),
        "mana_paid": preview.available.iter().sum::<u16>(),
        "available": sources(g, actor, false, true),
    });
    g.pair();
    let totem = id(g, actor, TOTEM, Battlefield);
    assert_ne!(totem, stack);
    projection["battlefield"] = sources(g, actor, true, true);

    let dryad = id(g, actor, DRYAD, Battlefield);
    let pashalik = id(g, actor, PASHALIK, Battlefield);
    let petal = id(g, actor, PETAL, Battlefield);
    let sacrifice = Action::ActivateSacrifice {
        source: pashalik,
        sacrifice: pashalik,
        payment: [0, 0, 0, 4, 0, 0],
    };
    let mountains = land_mana(g, actor, "Mountain", Mana::Red);
    let supplier = Action::CastCreature {
        spell: id(g, actor, SUPPLIER, Hand),
        payment: [0, 0, 1, 0, 0, 0],
    };
    let black = ManaUse {
        source: petal,
        mana: Mana::Black,
    };
    let blocked_funding = vec![
        black,
        ManaUse {
            source: dryad,
            mana: Mana::Green,
        },
    ];
    let initial = g.0.inspect().unwrap();
    for (action, abilities) in [(&supplier, &blocked_funding), (&sacrifice, &mountains)] {
        assert_eq!(
            funding(g, actor, action, abilities.clone()),
            Err(Error::IllegalObject.to_string())
        );
        assert_eq!(g.0.inspect().unwrap(), initial);
    }
    let Prompt::ManaPayment(preview) = funding(g, actor, &supplier, vec![black]).unwrap() else {
        panic!("expected Supplier funding");
    };
    assert!(preview.mana_sources.iter().all(|p| p.source != dryad));
    let direct = Action::TapLand {
        source: dryad,
        mana: Mana::Green,
    };
    let blocked = vec![
        reject(g, actor, direct.clone()),
        reject(g, actor, sacrifice.clone()),
        reject(g, actor, staged(sacrifice.clone(), mountains.clone())),
        reject(g, actor, staged(supplier.clone(), blocked_funding)),
    ];
    g.reject(other, g.0.revision, direct.clone());
    g.reject(actor, g.0.revision - 1, direct);
    // Staged creature casting and its entrance trigger both remain legal.
    g.act(staged(supplier, vec![black]));
    g.pass();
    projection["battlefield_opponent"] = sources(g, other, true, true);
    g.pass();
    let view = g.view(actor);
    assert!(matches!(&view.stack[0].kind,
        SpellKind::TriggeredAbility { source_card, .. } if source_card == SUPPLIER));
    g.pair();
    let view = g.view(actor);
    let milled = objects(&view)
        .filter(|o| o.zone == Graveyard && o.owner == actor && o.card == "Ponder")
        .count();
    assert_eq!(milled, 3);
    let entered = id(g, actor, SUPPLIER, Battlefield);
    projection["trigger"] = json!({
        "creature_entered": view.characteristics[&entered].types.contains(&CardType::Creature),
        "milled": milled,
        "petal_sacrificed": id(g, actor, PETAL, Graveyard) != petal,
    });

    g.pass();
    let disenchant = land_mana(g, other, "Plains", Mana::White);
    g.act(staged(
        cast(
            id(g, other, "Disenchant", Hand).0,
            Target::Object(totem),
            [2, 0, 0, 0, 0, 0],
        ),
        disenchant,
    ));
    g.pair();
    assert_ne!(id(g, actor, TOTEM, Graveyard), totem);
    projection["removed"] = sources(g, actor, false, false);
    g.act(Action::TapLand {
        source: dryad,
        mana: Mana::Green,
    });
    assert_eq!(g.view(actor).mana[actor.index()][Mana::Green.index()], 1);
    projection["restored_mana"] = json!(g.view(actor).mana[actor.index()][Mana::Green.index()]);

    g.act(staged(sacrifice, mountains));
    let trigger = g.game().trigger_target_prompt(actor).unwrap().unwrap();
    g.act(Action::ChooseTriggerTarget {
        ability: trigger.ability.object,
        target: Some(Target::Player(other)),
    });
    g.pair();
    g.pair();
    let view = g.view(actor);
    assert_eq!(view.state.life[other.index()], 19);
    assert_eq!(
        objects(&view)
            .filter(|o| o.card == "Goblin Token" && o.zone == Battlefield)
            .count(),
        2
    );
    (projection, blocked)
}

fn advance_to(g: &mut Fixture<'_>, turn: u32, step: Step) {
    for _ in 0..100 {
        let actor = g.game().decision_actor().unwrap();
        let frame = g.0.observe(actor).unwrap();
        let now = frame.game.as_ref().unwrap().turn.as_ref().unwrap();
        if (now.number, now.step) == (turn, step)
            && matches!(frame.prompt, Some(Prompt::Priority(_)))
        {
            return;
        }
        match frame.prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            unknown => panic!("unexpected prompt: {unknown:?}"),
        }
    }
    panic!("failed to reach turn {turn} {step:?}");
}

fn hearse_state(g: &Fixture<'_>, actor: Player, hearse: Id) -> Value {
    let prompt = priority(g, actor);
    let view = g.view(actor);
    let object = objects(&view).find(|o| o.id == hearse).unwrap();
    let current = &view.characteristics[&hearse];
    json!({
        "creature": current.types.contains(&CardType::Creature),
        "artifact": current.types.contains(&CardType::Artifact),
        "tapped": object.tapped,
        "power": current.stats.map_or(0, |(power, _)| power),
        "crew_legal": prompt.crew_sources.iter().any(|source| source.source == hearse),
        "exile_legal": prompt.graveyard_exile_sources.iter().any(|source| source.source == hearse && source.has_targets),
        "exiled_targets": objects(&view).filter(|o| o.zone == Exile).count(),
        "ready_pilots": objects(&view).filter(|o| o.controller == actor && o.zone == Battlefield && !o.tapped
            && ["Grizzly Bears", PASHALIK].contains(&o.card.as_str())).count(),
        "stack_size": view.stack.len(),
    })
}

fn current_type(g: &mut Fixture<'_>, actor: Player) -> (Value, Vec<(usize, Decision)>) {
    let other = actor.opponent();
    let hearse = id(g, actor, HEARSE, Battlefield);
    let bear = id(g, actor, "Grizzly Bears", Battlefield);
    let alternate = id(g, actor, PASHALIK, Battlefield);
    let ornithopter = id(g, other, "Ornithopter", Graveyard);
    assert_eq!(
        query(g, actor, Query::SacrificeActivation(alternate)),
        Err(Error::IllegalObject.to_string())
    );
    let mut projection = json!({"initial": hearse_state(g, actor, hearse)});
    assert_eq!(projection["initial"]["exile_legal"], true);
    assert_eq!(projection["initial"]["crew_legal"], true);
    g.act(Action::ActivateArtifactExileCards {
        source: hearse,
        cards: ["Ponder", "Preordain"]
            .map(|card| id(g, other, card, Graveyard))
            .to_vec(),
    });
    g.pair();
    advance_to(g, 3, Step::PrecombatMain);
    projection["before_crew"] = hearse_state(g, actor, hearse);
    g.act(Action::Crew {
        source: hearse,
        creatures: vec![bear],
    });
    projection["crew_on_stack"] = hearse_state(g, actor, hearse);
    assert_eq!(projection["crew_on_stack"]["exile_legal"], true);
    assert_eq!(projection["crew_on_stack"]["ready_pilots"], 1);
    g.pair();
    projection["crewed"] = hearse_state(g, actor, hearse);
    assert_eq!(projection["crewed"]["creature"], true);
    assert_eq!(projection["crewed"]["power"], 2);
    assert_eq!(projection["crewed"]["tapped"], false);
    assert_eq!(projection["crewed"]["crew_legal"], false);
    assert_eq!(projection["crewed"]["exile_legal"], false);
    for request in [Query::Crew(hearse), Query::ArtifactActivation(hearse)] {
        assert_eq!(
            query(g, actor, request),
            Err(Error::IllegalObject.to_string())
        );
    }
    let blocked = vec![
        reject(
            g,
            actor,
            Action::Crew {
                source: hearse,
                creatures: vec![alternate],
            },
        ),
        reject(
            g,
            actor,
            Action::ActivateArtifactExileCards {
                source: hearse,
                cards: vec![ornithopter],
            },
        ),
    ];
    g.bot(&Action::Pass);
    advance_to(g, 4, Step::Upkeep);
    g.pass();
    projection["after_cleanup"] = hearse_state(g, actor, hearse);
    assert_eq!(projection["after_cleanup"]["creature"], false);
    assert_eq!(projection["after_cleanup"]["crew_legal"], true);
    assert_eq!(projection["after_cleanup"]["exile_legal"], true);
    g.bot(&Action::ActivateArtifactExileCards {
        source: hearse,
        cards: vec![ornithopter],
    });
    g.pair();
    let exiled = id(g, other, "Ornithopter", Exile);
    let view = g.view(actor);
    assert_eq!(
        objects(&view).find(|o| o.id == exiled).unwrap().exiled_with,
        Some(ExileLink {
            source: hearse,
            copy: None
        })
    );
    (projection, blocked)
}

fn verify(g: &Fixture<'_>, projection: Value, blocked: Vec<(usize, Decision)>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    for (index, decision) in blocked {
        let mut forged = record.case.clone();
        forged.decisions.insert(index, decision);
        assert_eq!(
            rules::execute(&forged, defs).unwrap_err(),
            format!("decision {index}: {}", Error::IllegalObject)
        );
    }
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (viewer, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert!(!viewer.characteristics.contains_key(&hidden.id));
            }
        }
    }
    for (var, payload) in [
        ("TOTEM_RECORDINGS", bytes),
        (
            "TOTEM_PROJECTIONS",
            serde_json::to_vec_pretty(&projection).unwrap(),
        ),
    ] {
        if let Some(dir) = std::env::var_os(var) {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{}.json", record.case.name)),
                payload,
            )
            .unwrap();
        }
    }
}

#[test]
fn cursed_totem_native_windows_replay_in_both_seat_orders() {
    let mut with_dryad = mtg_cards::turn_scenario_definitions();
    // This fixture only uses Arbor as an established battlefield source.
    with_dryad.insert(
        DRYAD.into(),
        Definition::Creature {
            additional_types: [CardType::Land].into(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    with_dryad
        .set_color_indicator(DRYAD, [Color::Green].into())
        .unwrap();
    with_dryad
        .set_creature_subtypes(DRYAD, ["Dryad".into()])
        .unwrap();
    with_dryad
        .set_continuous_effects(
            DRYAD,
            vec![continuous::StaticEffect {
                selection: continuous::Selection::Source,
                changes: vec![Change::Subtypes {
                    add: ["Forest".into()].into(),
                    remove: Default::default(),
                }],
            }],
        )
        .unwrap();
    let standard = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/cursed-totem/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for actor in SEATS {
            let defs = if window.name == "cast-and-departure" {
                &with_dryad
            } else {
                &standard
            };
            let mut game = fixture(defs, actor, window);
            let (projection, blocked) = match window.name.as_str() {
                "cast-and-departure" => cast_and_departure(&mut game, actor),
                "current-creature-type" => current_type(&mut game, actor),
                name => panic!("unexpected window {name}"),
            };
            verify(&game, projection, blocked);
        }
    }
}
