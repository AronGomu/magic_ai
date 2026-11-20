//! A01 printed Crypt through Session and strict two-observer replay.
use super::*;
use serde_json::{Value, json};

const CRYPT: &str = "Tormod's Crypt";
const PLATING: &str = "Lazotep Plating";
const LEYLINE: &str = "Leyline of the Void";
const INPUT: &str = "fixtures/tormods-crypt/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
enum Role {
    Activator,
    Opponent,
}

impl Role {
    fn player(self, activator: Player) -> Player {
        match self {
            Self::Activator => activator,
            Self::Opponent => activator.opponent(),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize)]
enum Plating {
    #[default]
    None,
    Before,
    Response,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    target: Role,
    #[serde(default)]
    empty_opponent: bool,
    #[serde(default)]
    plating: Plating,
    #[serde(default)]
    leyline: bool,
}

#[derive(Deserialize)]
struct Spec {
    activator_graveyard: Vec<String>,
    opponent_graveyard: Vec<String>,
    windows: Vec<Window>,
}

fn activate(source: Id, target: Player) -> Action {
    Action::ActivateArtifact { source, target }
}

fn public(view: &View, name: &str, owner: Player, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == name && o.owner == owner && o.zone == zone)
        .unwrap_or_else(|| panic!("missing {name} for {owner:?} in {zone:?}"))
        .id
}

fn zone(view: &View, owner: Player, zone: Zone) -> Vec<String> {
    let mut cards = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == owner && o.zone == zone)
        .map(|o| o.card.clone())
        .collect::<Vec<_>>();
    cards.sort();
    cards
}

fn roles(view: &View, actor: Player, destination: Zone) -> [Vec<String>; 2] {
    [actor, actor.opponent()].map(|owner| zone(view, owner, destination))
}

fn stack_ability(g: &Fixture<'_>, actor: Player, source: Id, target: Player) -> Id {
    let observers = SEATS.map(|p| g.view(p));
    assert_eq!(observers[0].stack, observers[1].stack);
    let [ability] = observers[0].stack.as_slice() else {
        panic!("expected one stack ability")
    };
    assert_eq!(ability.controller, actor);
    assert_eq!(
        ability.kind,
        SpellKind::TargetedAbility {
            source,
            source_card: CRYPT.into(),
            target: Target::Player(target),
            effect: Effect::ExileTargetGraveyard,
        }
    );
    assert_ne!(ability.object, source);
    ability.object
}

fn replay(g: &Fixture<'_>, name: &str) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    let bytes = serde_json::to_vec(&record).unwrap();
    let round_trip = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&round_trip, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), round_trip);
    let mut adulterated = round_trip;
    adulterated.checkpoints.last_mut().unwrap().observations[1]
        .state
        .public_objects
        .clear();
    assert!(rules::verify(&adulterated, defs).is_err());
    if let Some(dir) = std::env::var_os("CRYPT_RECORDINGS") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            bytes,
        )
        .unwrap();
    }
    record
}

fn cast_plating(g: &mut Fixture<'_>, actor: Player) {
    let view = g.view(actor);
    for island in view
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == actor && o.card == "Island")
    {
        g.act(Action::TapLand {
            source: island.id,
            mana: Mana::Blue,
        });
    }
    let spell = view
        .state
        .own_hand
        .iter()
        .find(|o| o.card == PLATING)
        .unwrap()
        .id;
    g.act(Action::CastSpell {
        spell,
        payment: [0, 2, 0, 0, 0, 0],
    });
    g.pair();
}

fn native_window(defs: &Definitions, spec: &Spec, window: &Window, a: Player) -> Value {
    let b = a.opponent();
    let target = window.target.player(a);
    let name = format!("{}-{a:?}", window.name);
    let mut objects = vec![
        object(CRYPT, a, Hand),
        object("Mountain", a, Hand),
        object("Forest", b, Hand),
        object("Island", a, Library),
        object("Swamp", b, Library),
    ];
    objects.extend(
        spec.activator_graveyard
            .iter()
            .map(|card| object(card, a, Graveyard)),
    );
    if !window.empty_opponent {
        objects.extend(
            spec.opponent_graveyard
                .iter()
                .map(|card| object(card, b, Graveyard)),
        );
    }
    if window.plating != Plating::None {
        objects.extend([
            object(PLATING, b, Hand),
            object("Island", b, Battlefield),
            object("Island", b, Battlefield),
        ]);
    }
    if window.leyline {
        objects.push(object(LEYLINE, b, Battlefield));
    }
    let mut g = Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "Tormod's Crypt v1".into(),
            file: INPUT.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );

    // The printed artifact follows normal sorcery timing and is payable with no mana.
    let initial = g.view(a);
    let hand = initial
        .state
        .own_hand
        .iter()
        .find(|o| o.card == CRYPT)
        .unwrap()
        .id;
    assert_eq!(
        initial.characteristics[&hand].types,
        [CardType::Artifact].into()
    );
    assert!(initial.characteristics[&hand].colors.is_empty());
    assert_eq!(initial.mana_values[&hand], 0);
    assert!(!g.view(b).characteristics.contains_key(&hand));
    let cast = Action::CastSpell {
        spell: hand,
        payment: [0; 6],
    };
    g.reject(a, g.0.revision, activate(hand, b));
    let Prompt::SpellCast(cost) = g.0.query(g.0.revision, a, Query::SpellCast(hand)).unwrap()
    else {
        panic!("expected cast prompt")
    };
    assert!(cost.cost.is_zero());
    g.act(cast);
    let cast_id = public(&g.view(a), CRYPT, a, Stack);
    assert_ne!(cast_id, hand);
    g.pair();
    let source = public(&g.view(a), CRYPT, a, Battlefield);
    assert_ne!(source, cast_id);
    assert!(
        g.view(a)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == source && !o.tapped)
    );

    if window.plating == Plating::Before {
        g.pass();
        cast_plating(&mut g, b);
    }
    let [ours, theirs] = [a, b].map(|p| g.0.observe(p).unwrap());
    let Some(Prompt::Priority(priority)) = ours.prompt else {
        panic!("expected priority")
    };
    assert_eq!(priority.artifact_ability_sources, [source]);
    assert!(theirs.prompt.is_none());
    let query = Query::ArtifactActivation(source);
    assert!(g.0.query(g.0.revision, b, query.clone()).is_err());
    assert!(g.0.query(g.0.revision - 1, a, query.clone()).is_err());
    let Prompt::ArtifactActivation(prompt) = g.0.query(g.0.revision, a, query).unwrap() else {
        panic!("expected artifact prompt")
    };
    let mut targets = prompt
        .targets
        .iter()
        .map(|p| if *p == a { "Activator" } else { "Opponent" })
        .collect::<Vec<_>>();
    targets.sort();
    if window.plating == Plating::Before {
        assert_eq!(targets, ["Activator"]);
        g.reject(a, g.0.revision, activate(source, b));
    } else {
        assert_eq!(targets, ["Activator", "Opponent"]);
    }

    let paid_zone = if window.leyline { Exile } else { Graveyard };
    g.act(activate(source, target));
    let activation_checkpoint = g.0.game.as_ref().unwrap().log.len();
    let ability = stack_ability(&g, a, source, target);
    let paid = public(&g.view(a), CRYPT, a, paid_zone);
    assert_ne!(paid, source);
    assert_ne!(paid, ability);
    g.reject(a, g.0.revision, activate(source, target));
    let intermediate = g.view(a);
    assert_eq!(intermediate.mana[a.index()], [0; 6]);
    let target_graveyard = intermediate
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == target && o.zone == Graveyard)
        .map(|o| (o.id, o.card.clone()))
        .collect::<Vec<_>>();
    assert_eq!(target_graveyard.is_empty(), window.empty_opponent);
    let activation = json!({
        "source_zone": paid_zone, "mana_paid": 0, "target": if target == a { "Activator" } else { "Opponent" },
        "graveyards": roles(&intermediate, a, Graveyard), "exile": roles(&intermediate, a, Exile),
    });

    if window.plating == Plating::Response {
        g.pass();
        cast_plating(&mut g, b);
        assert_eq!(stack_ability(&g, a, source, b), ability);
        assert!(g.view(a).targeting_restrictions.contains(&TargetingGrant {
            target: Target::Player(b),
            restriction: TargetingRestriction::Hexproof,
        }));
    }
    g.pair();
    let end = g.view(a);
    assert!(end.stack.is_empty() && end.resolving.is_none());
    for (old, name) in target_graveyard {
        if window.plating == Plating::Response {
            assert_eq!(public(&end, &name, target, Graveyard), old);
        } else {
            assert_ne!(public(&end, &name, target, Exile), old);
        }
    }
    let untouched = target.opponent();
    for o in intermediate
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == untouched && o.zone == Graveyard)
    {
        assert_eq!(public(&end, &o.card, untouched, Graveyard), o.id);
    }
    for actor in [a, b] {
        let view = g.view(actor);
        assert_eq!(view.state.public_objects, end.state.public_objects);
        assert_eq!(view.state.library_sizes, [1; 2]);
        assert_eq!(view.state.hand_sizes, [1; 2]);
        assert_eq!(view.state.own_hand.len(), 1);
        assert_eq!(
            view.state.own_hand[0].card,
            if actor == a { "Mountain" } else { "Forest" }
        );
        let opponent_hand = if actor == a { Id(3) } else { Id(2) };
        for hidden in [opponent_hand, Id(4), Id(5)] {
            assert!(!view.characteristics.contains_key(&hidden));
            assert!(!view.state.public_objects.iter().any(|o| o.id == hidden));
        }
    }
    assert!(g.game().recorded_random_outcomes().is_empty());
    let record = replay(&g, &name);
    assert_eq!(
        record.checkpoints[activation_checkpoint].observations[a.index()],
        intermediate
    );
    if window.plating == Plating::Before {
        let mut forged = record;
        forged.case.decisions[activation_checkpoint - 1].action = activate(source, b);
        assert!(rules::verify(&forged, defs).is_err());
    }
    json!({ "legal_targets": targets, "activation": activation, "final": {
        "graveyards": roles(&end, a, Graveyard), "exile": roles(&end, a, Exile),
    } })
}

#[test]
fn printed_windows_verify_both_seats() {
    let spec: Spec = serde_json::from_str(include_str!(
        "../../../../fixtures/tormods-crypt/windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for window in &spec.windows {
        let [one, two] = SEATS.map(|a| native_window(&defs, &spec, window, a));
        assert_eq!(one, two, "{}", window.name);
        if let Some(dir) = std::env::var_os("CRYPT_PROJECTIONS") {
            std::fs::write(
                std::path::PathBuf::from(dir).join(format!("{}.json", window.name)),
                serde_json::to_vec_pretty(&one).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn off_turn_bot_activation_survives_its_source_and_checks_the_graveyard_on_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for countered in [false, true] {
            let (name, response, land, mana) = if countered {
                ("stifle", "Stifle", "Island", Mana::Blue)
            } else {
                ("late-arrival", "Lightning Bolt", "Mountain", Mana::Red)
            };
            let name = format!("{name}-{a:?}");
            let mut g = Fixture::new(
                &defs,
                &name,
                b,
                [20; 2],
                vec![
                    object(CRYPT, a, Battlefield),
                    object(response, b, Hand),
                    object(land, b, Battlefield),
                    object("Ponder", b, Graveyard),
                ],
            );
            g.reject(b, g.0.revision, activate(Id(1), a));
            g.reject(a, g.0.revision, activate(Id(1), b));
            g.pass();
            g.bot(&activate(Id(1), b));
            let ability = stack_ability(&g, a, Id(1), b);
            let sacrificed = public(&g.view(a), CRYPT, a, Graveyard);
            g.pass();
            g.act(Action::TapLand {
                source: Id(3),
                mana,
            });
            let mut payment = [0; 6];
            payment[mana.index()] = 1;
            g.act(Action::Cast {
                spell: Id(2),
                target: if countered {
                    Target::Object(ability)
                } else {
                    Target::Player(a)
                },
                payment,
            });
            g.pair();
            let view = g.view(a);
            let arrived = public(&view, response, b, Graveyard);
            if countered {
                assert!(view.stack.is_empty());
                assert_eq!(public(&view, "Ponder", b, Graveyard), Id(4));
            } else {
                assert_eq!(stack_ability(&g, a, Id(1), b), ability);
                g.pair();
                let end = g.view(a);
                assert!(end.stack.is_empty());
                assert_ne!(public(&end, response, b, Exile), arrived);
                assert_ne!(public(&end, "Ponder", b, Exile), Id(4));
                assert!(zone(&end, b, Graveyard).is_empty());
            }
            assert_eq!(public(&g.view(a), CRYPT, a, Graveyard), sacrificed);
            replay(&g, &name);
        }
    }
}
