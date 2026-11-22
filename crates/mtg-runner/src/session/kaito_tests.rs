//! Printed Kaito through ordinary Session actions, both observers and strict replay.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};
use std::path::Path;

const KAITO: &str = "Kaito, Bane of Nightmares";
const BEARS: &str = "Grizzly Bears";
const WALKER: &str = "Chandra, Chill of Compliance";
const BOLT: &str = "Lightning Bolt";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const NINJUTSU: [u16; 6] = [0, 1, 1, 1, 0, 0];
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];
const INPUT: &str = "fixtures/kaito/windows.json";

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    a: Player,
    zone: Zone,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.insert(0, object(KAITO, a, zone));
    objects.extend(
        ["Swamp", "Island", "Forest", "Island", "Island"].map(|name| object(name, a, Library)),
    );
    objects.extend((0..5).map(|_| object("Island", a.opponent(), Library)));
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Kaito v1".into(),
            file: INPUT.into(),
            method: format!("{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, name: &str, owner: Player, zone: Zone) -> Option<PublicObject> {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.card == name && o.owner == owner && o.zone == zone)
        .cloned()
}

fn get(g: &Fixture<'_>, a: Player, name: &str, owner: Player, zone: Zone) -> Id {
    find(&g.view(a), name, owner, zone)
        .unwrap_or_else(|| panic!("{name} missing for {owner:?} in {zone:?}"))
        .id
}

fn mana_board(a: Player) -> Vec<SetupObject> {
    ["Island", "Swamp", "Mountain"]
        .map(|name| object(name, a, Battlefield))
        .into()
}

fn funding(g: &Fixture<'_>, a: Player) -> Vec<ManaUse> {
    [
        ("Island", Mana::Blue),
        ("Swamp", Mana::Black),
        ("Mountain", Mana::Red),
    ]
    .map(|(name, mana)| use_mana(get(g, a, name, a, Battlefield).0, mana))
    .into()
}

fn loyalty(source: Id, ability: usize, target: Option<Id>) -> Action {
    Action::ActivateLoyalty {
        source,
        ability,
        target: target.map(Target::Object),
    }
}

fn ninjutsu(attacker: Id, payment: [u16; 6]) -> Action {
    Action::ActivateNinjutsu {
        source: Id(1),
        attacker,
        payment,
    }
}

fn priority(g: &Fixture<'_>, a: Player, staged: bool) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(a, staged).unwrap().prompt else {
        panic!("expected priority for {a:?}");
    };
    prompt
}

fn invalid(g: &mut Fixture<'_>, actor: Player, action: Action) -> (usize, Decision) {
    g.reject(actor, g.0.revision, action.clone());
    (
        g.0.game.as_ref().unwrap().log.len(),
        Decision { actor, action },
    )
}

fn advance_to(g: &mut Fixture<'_>, number: u32, step: Step) {
    for _ in 0..120 {
        let a = g.game().decision_actor().unwrap();
        let frame = g.0.observe(a).unwrap();
        let turn = frame.game.unwrap().turn.unwrap();
        if (turn.number, turn.step) == (number, step)
            && (matches!(frame.prompt, Some(Prompt::Priority(_))) || step == Step::DeclareAttackers)
        {
            return;
        }
        match frame.prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected {prompt:?} before {number} {step:?}"),
        }
    }
    panic!("did not reach {number} {step:?}");
}

fn declare(g: &mut Fixture<'_>, attacks: Vec<Attack>, blocks: Vec<Block>) {
    advance_to(g, 1, Step::DeclareAttackers);
    g.act(Action::DeclareAttacks { attacks });
    g.pair();
    g.act(Action::DeclareBlockers { blocks });
}

fn damage(g: &mut Fixture<'_>, a: Player) {
    g.pair();
    for player in [a, a.opponent()] {
        let Some(Prompt::Turn(TurnPrompt::CombatDamage(prompt))) =
            g.0.observe(player).unwrap().prompt
        else {
            panic!("missing combat damage prompt for {player:?}");
        };
        g.act(Action::AssignCombatDamage {
            assignments: prompt
                .sources
                .iter()
                .map(|source| {
                    let &[recipient] = source.recipients.as_slice() else {
                        panic!("expected one damage recipient");
                    };
                    DamageAssignment {
                        source: source.source,
                        damage: vec![DamagePortion {
                            recipient,
                            amount: source.power,
                        }],
                    }
                })
                .collect(),
        });
    }
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os(variable) {
        std::fs::write(Path::new(&directory).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, invalid: &[(usize, Decision)]) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.revealed_hand, two.revealed_hand);
        assert_eq!(one.stack, two.stack);
        for (own, opponent) in [(one, two), (two, one)] {
            for card in &opponent.state.own_hand {
                assert!(!own.characteristics.contains_key(&card.id));
                assert!(!own.state.own_hand.iter().any(|o| o.id == card.id));
            }
            assert!(own.characteristics.values().all(|c| c.zone != Library));
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    if record.case.name.starts_with("ninjutsu-late") {
        let mut altered = record.clone();
        let checkpoint = altered
            .checkpoints
            .iter_mut()
            .find(|point| !point.ninjutsu_prompts.is_empty())
            .expect("pooled ninjutsu prompt recorded");
        checkpoint.ninjutsu_prompts[0].attackers.clear();
        assert!(rules::verify(&altered, defs).is_err());
    }
    for (index, decision) in invalid {
        let mut altered = record.clone();
        if let Some(original) = altered.case.decisions.get_mut(*index) {
            *original = decision.clone();
            assert!(rules::execute(&altered.case, defs).is_err());
            assert!(rules::verify(&altered, defs).is_err());
        }
    }
    for seat in SEATS {
        let mut altered = record.clone();
        altered.checkpoints.last_mut().unwrap().observations[seat.index()]
            .state
            .life[0] += 1;
        assert!(rules::verify(&altered, defs).is_err());
    }
    write("KAITO_RECORDINGS", &record.case.name, &bytes);
}

fn projection(g: &Fixture<'_>, a: Player, target: Option<&str>) -> Value {
    let b = a.opponent();
    let view = g.view(a);
    let kaito = find(&view, KAITO, a, Battlefield);
    let target = target.and_then(|name| find(&view, name, b, Battlefield));
    let known_hand = |seat: Player| {
        let mut hand: Vec<_> = g
            .view(seat)
            .state
            .own_hand
            .into_iter()
            .map(|o| o.card)
            .collect();
        hand.sort_unstable();
        hand
    };
    let mut graveyard: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Graveyard && o.owner == a)
        .map(|o| &o.card)
        .collect();
    graveyard.sort_unstable();
    json!({
        "life": ([a, b].map(|seat| view.state.life[seat.index()])),
        "library": ([a, b].map(|seat| view.state.library_sizes[seat.index()])),
        "hand": ([a, b].map(known_hand)),
        "graveyard": graveyard,
        "emblems": view.emblems.iter().filter(|emblem| emblem.player == a).count(),
        "stack": view.stack.len(),
        "kaito": kaito.map(|o| {
            let c = &view.characteristics[&o.id];
            json!({
                "stats": c.stats,
                "creature": c.types.contains(&CardType::Creature),
                "walker": c.types.contains(&CardType::Planeswalker),
                "ninja": c.subtypes.contains("Ninja"),
                "hexproof": c.abilities.contains("Hexproof"),
                "loyalty": o.counters.get(&CounterKind::Loyalty).copied().unwrap_or_default(),
                "tapped": o.tapped,
                "attacking": view.turn.as_ref().unwrap().combat.attackers.contains_key(&o.id),
            })
        }),
        "target": target.map(|o| json!({
            "loyalty": o.counters.get(&CounterKind::Loyalty).copied().unwrap_or_default(),
            "stun": o.counters.get(&CounterKind::Stun).copied().unwrap_or_default(),
            "tapped": o.tapped,
        })),
    })
}

fn assert_kaito(g: &Fixture<'_>, a: Player, id: Id, animated: bool, size: i32) {
    for seat in SEATS {
        let view = g.view(seat);
        let current = &view.characteristics[&id];
        assert_eq!(current.controller, a);
        assert_eq!(current.colors, [Color::Blue, Color::Black].into());
        assert_eq!(current.supertypes, ["Legendary".into()].into());
        let (types, subtype) = if animated {
            ([CardType::Creature].into(), "Ninja")
        } else {
            ([CardType::Planeswalker].into(), "Kaito")
        };
        assert_eq!(current.types, types);
        assert_eq!(current.subtypes, [subtype.into()].into());
        assert_eq!(current.stats, animated.then_some((size, size + 1)));
        let hexproof = TargetingGrant {
            target: Target::Object(id),
            restriction: TargetingRestriction::Hexproof,
        };
        assert_eq!(view.targeting_restrictions.contains(&hexproof), animated);
    }
}

fn combat_window(defs: &Definitions, name: &str, a: Player) {
    let b = a.opponent();
    let mut board = mana_board(a);
    board.extend([object(BEARS, a, Battlefield), object("Ponder", a, Hand)]);
    let planeswalker = name == "ninjutsu-planeswalker";
    let late = name == "ninjutsu-late";
    if planeswalker {
        board.push(object(WALKER, b, Battlefield));
    }
    let mut g = fixture(defs, name, a, Hand, board);
    assert_eq!(
        g.view(a).characteristics[&Id(1)].types,
        [CardType::Planeswalker].into()
    );
    assert_eq!(g.view(a).mana_values[&Id(1)], 4);
    assert!(priority(&g, a, true).ninjutsu_sources.is_empty());
    let attacker = get(&g, a, BEARS, a, Battlefield);
    let target = planeswalker.then(|| get(&g, a, WALKER, b, Battlefield));
    let destination = target.map_or(Target::Player(b), Target::Object);
    advance_to(&mut g, 1, Step::DeclareAttackers);
    g.act(Action::DeclareAttacks {
        attacks: vec![Attack {
            attacker,
            destination,
        }],
    });
    assert!(priority(&g, a, true).ninjutsu_sources.is_empty());
    assert!(
        g.0.query_for_payment(g.0.revision, a, Query::Ninjutsu(Id(1)), true)
            .is_err()
    );
    g.pair();
    g.act(Action::DeclareBlockers { blocks: vec![] });
    if late {
        damage(&mut g, a);
    }
    let target_name = planeswalker.then_some(WALKER);
    let before = projection(&g, a, target_name);
    let revision = g.0.revision;
    assert_eq!(priority(&g, a, true).ninjutsu_sources, [Id(1)]);
    assert!(priority(&g, a, false).ninjutsu_sources.is_empty());
    let prompt = Query::Ninjutsu(Id(1));
    for (revision, actor) in [(revision - 1, a), (revision, b)] {
        assert!(
            g.0.query_for_payment(revision, actor, prompt.clone(), true)
                .is_err()
        );
    }
    let Prompt::Ninjutsu(p) = g.0.query_for_payment(revision, a, prompt, true).unwrap() else {
        panic!("expected ninjutsu");
    };
    assert_eq!(p.attackers, [attacker]);
    assert_eq!(p.cost.generic, 1);
    assert_eq!(p.cost.required, [0, 1, 1, 0, 0, 0]);
    assert_eq!(p.available, [0; 6]);
    let abilities = funding(&g, a);
    let action = ninjutsu(attacker, NINJUTSU);
    let Prompt::ManaPayment(payment) =
        g.0.query(
            revision,
            a,
            Query::ManaPayment {
                action: Box::new(action.clone()),
                abilities: abilities.clone(),
            },
        )
        .unwrap()
    else {
        panic!("expected staged payment");
    };
    assert_eq!(payment.cost.mana_payment(payment.available), Some(NINJUTSU));
    assert_eq!(projection(&g, a, target_name), before);
    let tamper = vec![
        invalid(&mut g, a, action.clone()),
        invalid(&mut g, a, ninjutsu(Id(1), NINJUTSU)),
    ];
    if late {
        for ManaUse { source, mana } in abilities {
            g.act(Action::TapLand { source, mana });
        }
        assert_eq!(priority(&g, a, false).ninjutsu_sources, [Id(1)]);
        g.act(action);
    } else {
        g.act(Action::PayWithManaAbilities {
            action: Box::new(action),
            abilities,
        });
    }
    let announced = projection(&g, a, target_name);
    assert!(g.view(a).stack[0].kind.is_ability());
    assert_eq!(
        g.view(b)
            .revealed_hand
            .iter()
            .map(|o| o.id)
            .collect::<Vec<_>>(),
        [Id(1)]
    );
    assert!(g.view(b).state.own_hand.is_empty());
    assert_ne!(get(&g, a, BEARS, a, Hand), attacker);
    g.pair();
    let entering = get(&g, a, KAITO, a, Battlefield);
    assert_ne!(entering, Id(1));
    assert_kaito(&g, a, entering, true, 3);
    assert!(g.view(b).revealed_hand.is_empty());
    assert_eq!(
        g.view(a).turn.unwrap().combat.attackers[&entering].destination,
        Some(destination)
    );
    let after = projection(&g, a, target_name);
    if !late {
        damage(&mut g, a);
    }
    advance_to(&mut g, 1, Step::PostcombatMain);
    let later = projection(&g, a, target_name);
    assert_eq!(
        g.view(a).state.life[b.index()],
        if planeswalker {
            20
        } else if late {
            18
        } else {
            17
        }
    );
    if planeswalker {
        assert!(find(&g.view(b), WALKER, b, Graveyard).is_some());
    }
    assert!(
        priority(&g, a, true)
            .loyalty_actions
            .contains(&loyalty(entering, 0, None))
    );
    write(
        "KAITO_PROJECTIONS",
        &format!("{name}-{a:?}"),
        &serde_json::to_vec(
            &json!({"before": before, "announced": announced, "after": after, "later": later}),
        )
        .unwrap(),
    );
    replay(&g, &tamper);
}

fn loyalty_window(defs: &Definitions, name: &str, a: Player) {
    let b = a.opponent();
    let target_name = (name == "stun").then_some(BEARS);
    let mut board = vec![object("Lotus Petal", b, Battlefield)];
    if target_name.is_some() {
        board.push(object(BEARS, b, Battlefield));
    }
    if name == "surveil-loss" {
        board.extend([object(BOLT, a, Hand), object("Mountain", a, Battlefield)]);
    }
    let mut g = fixture(defs, name, a, Battlefield, board);
    let kaito = Id(1);
    assert_kaito(&g, a, kaito, true, 3);
    let action = match name {
        "emblem" => loyalty(kaito, 0, None),
        name if name.starts_with("surveil") => {
            if name == "surveil-loss" {
                let spell = get(&g, a, BOLT, a, Hand);
                let land = get(&g, a, "Mountain", a, Battlefield);
                g.act(Action::TapLand {
                    source: land,
                    mana: Mana::Red,
                });
                g.act(Action::Cast {
                    spell,
                    target: Target::Player(b),
                    payment: RED,
                });
                g.pair();
            }
            loyalty(kaito, 1, None)
        }
        "stun" => loyalty(kaito, 2, Some(get(&g, a, BEARS, b, Battlefield))),
        _ => panic!("unknown window"),
    };
    let artifact = get(&g, a, "Lotus Petal", b, Battlefield);
    assert!(
        !priority(&g, a, true)
            .loyalty_actions
            .contains(&loyalty(kaito, 2, Some(artifact)))
    );
    assert!(priority(&g, a, true).loyalty_actions.contains(&action));
    let before = projection(&g, a, target_name);
    let tamper = vec![invalid(&mut g, a, loyalty(kaito, 2, Some(artifact)))];
    g.act(action.clone());
    let announced = projection(&g, a, target_name);
    g.pair();
    let mut illegal = tamper;
    if name.starts_with("surveil") {
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil { actor, cards, .. })) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected surveil");
        };
        assert_eq!(actor, a);
        assert!(g.0.observe(b).unwrap().prompt.is_none());
        assert_eq!(
            cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
            ["Swamp", "Island"]
        );
        let first = cards[0].id;
        let second = cards[1].id;
        illegal.push(invalid(
            &mut g,
            a,
            Action::Resolve {
                choice: ResolutionChoice::Surveil {
                    graveyard: vec![first],
                    top: vec![first],
                },
            },
        ));
        g.act(Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![first],
                top: vec![second],
            },
        });
        assert_eq!(
            g.view(a)
                .state
                .own_hand
                .iter()
                .map(|o| o.card.as_str())
                .collect::<Vec<_>>(),
            if name == "surveil-loss" {
                vec!["Island"]
            } else {
                vec![]
            }
        );
    }
    let after = projection(&g, a, target_name);
    g.reject(a, g.0.revision, action);
    assert_kaito(&g, a, kaito, true, if name == "emblem" { 4 } else { 3 });
    advance_to(&mut g, 2, Step::Upkeep);
    assert_kaito(&g, a, kaito, false, 0);
    let later = projection(&g, a, target_name);
    if name == "stun" {
        let bears = get(&g, b, BEARS, b, Battlefield);
        for (turn, expected) in [(2, 1), (4, 0), (6, 0)] {
            advance_to(&mut g, turn, Step::Upkeep);
            let bear = g
                .view(b)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.id == bears)
                .unwrap();
            assert_eq!(
                bear.counters
                    .get(&CounterKind::Stun)
                    .copied()
                    .unwrap_or_default(),
                expected
            );
            assert_eq!(bear.tapped, turn != 6);
        }
    }
    write(
        "KAITO_PROJECTIONS",
        &format!("{name}-{a:?}"),
        &serde_json::to_vec(
            &json!({"before": before, "announced": announced, "after": after, "later": later}),
        )
        .unwrap(),
    );
    replay(&g, &illegal);
}

#[derive(Deserialize)]
struct Window {
    name: String,
}

#[test]
fn paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("KAITO_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/kaito/windows.json")).unwrap();
    for Window { name } in windows {
        for a in SEATS {
            if name.starts_with("ninjutsu") {
                combat_window(&defs, &name, a);
            } else {
                loyalty_window(&defs, &name, a);
            }
        }
    }
}

#[test]
fn bot_funds_ninjutsu_then_selects_loyalty_and_surveil() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut board = mana_board(a);
        board.push(object(BEARS, a, Battlefield));
        let mut g = fixture(&defs, "bot", a, Hand, board);
        let attacker = get(&g, a, BEARS, a, Battlefield);
        declare(
            &mut g,
            vec![Attack {
                attacker,
                destination: Target::Player(b),
            }],
            vec![],
        );
        g.bot(&Action::PayWithManaAbilities {
            action: Box::new(ninjutsu(attacker, NINJUTSU)),
            abilities: funding(&g, a),
        });
        assert_eq!(g.view(b).revealed_hand[0].card, KAITO);
        g.pair();
        let kaito = get(&g, a, KAITO, a, Battlefield);
        damage(&mut g, a);
        advance_to(&mut g, 1, Step::PostcombatMain);
        assert!(g.view(a).turn.unwrap().life_lost_this_turn[b.index()]);
        g.bot(&loyalty(kaito, 1, None));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil { cards, .. })) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected private bot surveil");
        };
        g.bot(&Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: cards.iter().map(|o| o.id).collect(),
                top: vec![],
            },
        });
        assert_eq!(g.view(a).state.own_hand.len(), 2);
        assert!(find(&g.view(a), "Forest", a, Hand).is_some());
        assert!(g.view(b).state.own_hand.is_empty());
        assert!(g.view(a).stack.is_empty());
        replay(&g, &[]);
    }
}

#[test]
fn repeated_ninjutsu_and_countering_keep_only_the_live_reveal() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut board = mana_board(a);
        board.extend(mana_board(a));
        board.extend([
            object(BEARS, a, Battlefield),
            object("Ornithopter", a, Battlefield),
            object("Stifle", b, Hand),
            object("Island", b, Battlefield),
        ]);
        let mut g = fixture(&defs, "repeat-and-counter", a, Hand, board);
        let bears = get(&g, a, BEARS, a, Battlefield);
        let thopter = get(&g, a, "Ornithopter", a, Battlefield);
        declare(
            &mut g,
            [bears, thopter]
                .map(|attacker| Attack {
                    attacker,
                    destination: Target::Player(b),
                })
                .into(),
            vec![],
        );
        g.act(Action::PayWithManaAbilities {
            action: Box::new(ninjutsu(bears, NINJUTSU)),
            abilities: funding(&g, a),
        });
        let original = g.top(a);
        let abilities = g
            .view(a)
            .state
            .public_objects
            .into_iter()
            .filter(|o| o.zone == Battlefield && o.owner == a && !o.tapped)
            .map(|o| {
                use_mana(
                    o.id.0,
                    match o.card.as_str() {
                        "Island" => Mana::Blue,
                        "Swamp" => Mana::Black,
                        "Mountain" => Mana::Red,
                        _ => panic!("not a land"),
                    },
                )
            })
            .collect();
        let illegal = vec![invalid(&mut g, a, ninjutsu(bears, [0; 6]))];
        g.act(Action::PayWithManaAbilities {
            action: Box::new(ninjutsu(thopter, NINJUTSU)),
            abilities,
        });
        let newest = g.top(a);
        assert_eq!(g.view(b).revealed_hand.len(), 1);
        g.pass();
        let island = get(&g, b, "Island", b, Battlefield);
        let stifle = get(&g, b, "Stifle", b, Hand);
        g.act(Action::TapLand {
            source: island,
            mana: Mana::Blue,
        });
        g.act(Action::Cast {
            spell: stifle,
            target: Target::Object(newest),
            payment: [0, 1, 0, 0, 0, 0],
        });
        g.pair();
        assert_eq!(
            g.view(a).stack.iter().map(|s| s.object).collect::<Vec<_>>(),
            [original]
        );
        assert_eq!(g.view(b).revealed_hand[0].id, Id(1));
        assert!(find(&g.view(a), BEARS, a, Hand).is_some());
        assert!(find(&g.view(a), "Ornithopter", a, Hand).is_some());
        g.pair();
        assert!(g.view(b).revealed_hand.is_empty());
        let kaito = get(&g, a, KAITO, a, Battlefield);
        assert_eq!(
            g.view(a)
                .turn
                .unwrap()
                .combat
                .attackers
                .keys()
                .copied()
                .collect::<Vec<_>>(),
            [kaito]
        );
        damage(&mut g, a);
        assert_eq!(g.view(a).state.life[b.index()], 17);
        replay(&g, &illegal);
    }
}

#[test]
fn attacker_remains_blocked_after_its_blocker_leaves_and_first_strike_allows_swap() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut vanguard = defs[BEARS].clone();
    let Definition::Creature { keywords, .. } = &mut vanguard else {
        unreachable!()
    };
    keywords.insert(Keyword::FirstStrike);
    defs.insert("First strike fixture".into(), vanguard);
    for a in SEATS {
        let b = a.opponent();
        let mut board = mana_board(a);
        board.extend([
            object("Mountain", a, Battlefield),
            object(BEARS, a, Battlefield),
            object("First strike fixture", a, Battlefield),
            object("Ornithopter", b, Battlefield),
            object(BOLT, a, Hand),
        ]);
        let mut g = fixture(&defs, "first-strike-and-blocker", a, Hand, board);
        let bears = get(&g, a, BEARS, a, Battlefield);
        let first = get(&g, a, "First strike fixture", a, Battlefield);
        let blocker = get(&g, a, "Ornithopter", b, Battlefield);
        declare(
            &mut g,
            [bears, first]
                .map(|attacker| Attack {
                    attacker,
                    destination: Target::Player(b),
                })
                .into(),
            vec![Block {
                blocker,
                attacker: bears,
            }],
        );
        let land = g
            .view(a)
            .state
            .public_objects
            .into_iter()
            .filter(|o| o.card == "Mountain" && o.owner == a)
            .last()
            .unwrap()
            .id;
        g.act(Action::TapLand {
            source: land,
            mana: Mana::Red,
        });
        let bolt = get(&g, a, BOLT, a, Hand);
        g.act(Action::Cast {
            spell: bolt,
            target: Target::Object(blocker),
            payment: RED,
        });
        g.pair();
        assert!(g.view(a).turn.unwrap().combat.attackers[&bears].blocked);
        let p = g
            .game()
            .ninjutsu_prompt_for_payment(a, Id(1), true)
            .unwrap();
        assert_eq!(p.attackers, [first]);
        let illegal = vec![invalid(&mut g, a, ninjutsu(bears, NINJUTSU))];
        damage(&mut g, a);
        assert_eq!(g.view(a).turn.unwrap().step, Step::FirstStrikeDamage);
        assert_eq!(g.view(a).state.life[b.index()], 18);
        g.act(Action::PayWithManaAbilities {
            action: Box::new(ninjutsu(first, NINJUTSU)),
            abilities: funding(&g, a),
        });
        g.pair();
        damage(&mut g, a);
        assert_eq!(g.view(a).state.life[b.index()], 15);
        replay(&g, &illegal);
    }
}

#[test]
fn animated_loyalty_damage_and_last_loyalty_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "last-loyalty",
            a,
            Battlefield,
            vec![
                object(BOLT, a, Hand),
                object("Mountain", a, Battlefield),
                object(BOLT, b, Hand),
                object("Mountain", b, Battlefield),
                object(BEARS, b, Battlefield),
            ],
        );
        let kaito = Id(1);
        g.pass();
        let bolt = get(&g, b, BOLT, b, Hand);
        let mountain = get(&g, b, "Mountain", b, Battlefield);
        g.act(Action::TapLand {
            source: mountain,
            mana: Mana::Red,
        });
        let illegal = vec![invalid(
            &mut g,
            b,
            Action::Cast {
                spell: bolt,
                target: Target::Object(kaito),
                payment: RED,
            },
        )];
        g.pass();
        let land = get(&g, a, "Mountain", a, Battlefield);
        let bolt = get(&g, a, BOLT, a, Hand);
        g.act(Action::TapLand {
            source: land,
            mana: Mana::Red,
        });
        g.act(Action::Cast {
            spell: bolt,
            target: Target::Object(kaito),
            payment: RED,
        });
        g.pair();
        let view = g.view(a);
        assert_eq!(
            view.creatures
                .iter()
                .find(|c| c.object == kaito)
                .unwrap()
                .damage,
            3
        );
        assert_eq!(
            find(&view, KAITO, a, Battlefield).unwrap().counters[&CounterKind::Loyalty],
            4
        );

        advance_to(&mut g, 2, Step::DeclareAttackers);
        assert_kaito(&g, a, kaito, false, 0);
        let bears = get(&g, b, BEARS, b, Battlefield);
        g.act(Action::DeclareAttacks {
            attacks: vec![Attack {
                attacker: bears,
                destination: Target::Object(kaito),
            }],
        });
        g.pair();
        g.act(Action::DeclareBlockers { blocks: vec![] });
        damage(&mut g, b);
        assert_eq!(
            find(&g.view(a), KAITO, a, Battlefield).unwrap().counters[&CounterKind::Loyalty],
            2
        );

        advance_to(&mut g, 3, Step::PrecombatMain);
        assert_kaito(&g, a, kaito, true, 3);
        g.act(loyalty(kaito, 2, Some(bears)));
        assert!(find(&g.view(a), KAITO, a, Graveyard).is_some());
        assert_eq!(g.view(a).stack.len(), 1);
        g.pair();
        let bear = find(&g.view(a), BEARS, b, Battlefield).unwrap();
        assert_eq!(bear.counters[&CounterKind::Stun], 2);
        assert!(bear.tapped);
        replay(&g, &illegal);
    }
}

#[test]
fn life_loss_is_event_history_and_emblems_stack_after_recasting_kaito() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut board = mana_board(a);
        board.extend([
            object("Swamp", a, Battlefield),
            object("Plains", a, Battlefield),
            object("Karakas", a, Battlefield),
            object(BOLT, a, Hand),
            object("Swords to Plowshares", a, Hand),
            object("Craw Wurm", b, Battlefield),
        ]);
        let mut g = fixture(&defs, "cast-life-history-and-emblems", a, Hand, board);
        let mut abilities = funding(&g, a);
        let swamp = g
            .view(a)
            .state
            .public_objects
            .into_iter()
            .filter(|o| o.card == "Swamp" && o.owner == a)
            .last()
            .unwrap()
            .id;
        abilities.push(use_mana(swamp.0, Mana::Black));
        let cast = Action::CastSpell {
            spell: Id(1),
            payment: [0, 1, 2, 1, 0, 0],
        };
        let Prompt::SpellCast(prompt) =
            g.0.query_for_payment(g.0.revision, a, Query::SpellCast(Id(1)), true)
                .unwrap()
        else {
            panic!("expected planeswalker cast");
        };
        assert_eq!(prompt.cost.generic, 2);
        assert_eq!(prompt.cost.required, [0, 1, 1, 0, 0, 0]);
        g.act(Action::PayWithManaAbilities {
            action: Box::new(cast.clone()),
            abilities,
        });
        assert_eq!(g.view(a).stack[0].kind, SpellKind::Permanent);
        g.pair();
        let kaito = get(&g, a, KAITO, a, Battlefield);
        assert_kaito(&g, a, kaito, true, 3);
        g.act(loyalty(kaito, 0, None));
        g.pair();
        assert_kaito(&g, a, kaito, true, 4);

        advance_to(&mut g, 3, Step::PrecombatMain);
        g.act(loyalty(kaito, 0, None));
        g.pair();
        assert_kaito(&g, a, kaito, true, 5);
        let land = get(&g, a, "Karakas", a, Battlefield);
        g.act(Action::ActivateLand {
            source: land,
            target: Target::Object(kaito),
        });
        g.pair();
        assert!(find(&g.view(a), KAITO, a, Battlefield).is_none());
        assert_eq!(g.view(b).emblems.len(), 2);
        let hand = get(&g, a, KAITO, a, Hand);

        let plains = get(&g, a, "Plains", a, Battlefield);
        let wurm = get(&g, a, "Craw Wurm", b, Battlefield);
        let sword = get(&g, a, "Swords to Plowshares", a, Hand);
        g.act(Action::TapLand {
            source: plains,
            mana: Mana::White,
        });
        g.act(Action::Cast {
            spell: sword,
            target: Target::Object(wurm),
            payment: [1, 0, 0, 0, 0, 0],
        });
        g.pair();
        assert_eq!(g.view(a).state.life[b.index()], 26);
        let land = get(&g, a, "Mountain", a, Battlefield);
        let bolt = get(&g, a, BOLT, a, Hand);
        g.act(Action::TapLand {
            source: land,
            mana: Mana::Red,
        });
        g.act(Action::Cast {
            spell: bolt,
            target: Target::Player(b),
            payment: RED,
        });
        g.pair();
        assert_eq!(g.view(a).state.life[b.index()], 23);

        let mut abilities = funding(&g, a);
        let already = abilities.pop().unwrap();
        assert_eq!(already.source, land);
        abilities.push(use_mana(swamp.0, Mana::Black));
        // Both the Mountain and Karakas have been used in this main phase.
        // Put the drawn basic land down to finance the fourth unit.
        let drawn = get(&g, a, "Swamp", a, Hand);
        g.act(Action::PlayLand { land: drawn });
        let third_swamp = g
            .view(a)
            .state
            .public_objects
            .into_iter()
            .filter(|o| o.card == "Swamp" && o.owner == a)
            .last()
            .unwrap()
            .id;
        abilities.push(use_mana(third_swamp.0, Mana::Black));
        g.act(Action::PayWithManaAbilities {
            action: Box::new(Action::CastSpell {
                spell: hand,
                payment: [0, 1, 3, 0, 0, 0],
            }),
            abilities,
        });
        g.pair();
        let fresh = get(&g, a, KAITO, a, Battlefield);
        assert_ne!(fresh, kaito);
        assert_kaito(&g, a, fresh, true, 5);
        g.act(loyalty(fresh, 1, None));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil { cards, .. })) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected surveil");
        };
        g.act(Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![],
                top: cards.iter().map(|o| o.id).collect(),
            },
        });
        assert_eq!(find(&g.view(a), "Island", a, Hand).unwrap().card, "Island");
        advance_to(&mut g, 4, Step::Upkeep);
        assert_eq!(g.view(a).turn.unwrap().life_lost_this_turn, [false; 2]);
        replay(&g, &[]);
    }
}

#[test]
fn ninjutsu_keeps_the_retired_destination_and_respects_entry_replacement() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Uncast creature entry replacement".into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::ExileUncastCreatureEntry].into(),
            cast_triggers: vec![],
            enter_triggers: vec![],
        },
    );
    for a in SEATS {
        let b = a.opponent();
        for exile in [false, true] {
            let mut board = mana_board(a);
            board.extend([
                object(BEARS, a, Battlefield),
                object(WALKER, b, Battlefield),
                object(BOLT, a, Hand),
                object("Mountain", a, Battlefield),
            ]);
            if exile {
                board.push(object("Uncast creature entry replacement", b, Battlefield));
            }
            let name = if exile {
                "entry-replacement"
            } else {
                "retired-destination"
            };
            let mut g = fixture(&defs, name, a, Hand, board);
            let attacker = get(&g, a, BEARS, a, Battlefield);
            let walker = get(&g, a, WALKER, b, Battlefield);
            declare(
                &mut g,
                vec![Attack {
                    attacker,
                    destination: Target::Object(walker),
                }],
                vec![],
            );
            g.act(Action::PayWithManaAbilities {
                action: Box::new(ninjutsu(attacker, NINJUTSU)),
                abilities: funding(&g, a),
            });
            if !exile {
                let mountain = g
                    .view(a)
                    .state
                    .public_objects
                    .into_iter()
                    .find(|o| o.card == "Mountain" && !o.tapped)
                    .unwrap()
                    .id;
                let bolt = get(&g, a, BOLT, a, Hand);
                g.act(Action::TapLand {
                    source: mountain,
                    mana: Mana::Red,
                });
                g.act(Action::Cast {
                    spell: bolt,
                    target: Target::Object(walker),
                    payment: RED,
                });
                g.pair();
                assert!(find(&g.view(a), WALKER, b, Graveyard).is_some());
            }
            g.pair();
            assert!(g.view(b).revealed_hand.is_empty());
            assert!(g.view(a).turn.unwrap().combat.attackers.is_empty());
            let zone = if exile { Exile } else { Battlefield };
            let entry = find(&g.view(a), KAITO, a, zone).unwrap();
            assert_ne!(entry.id, Id(1));
            assert_eq!(entry.tapped, !exile);
            assert!(find(&g.view(a), BEARS, a, Hand).is_some());
            replay(&g, &[]);
        }
    }
}

#[test]
fn ninjutsu_rejects_a_fresh_hand_identity_after_a_repeated_activation() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut board = mana_board(a);
        board.extend(mana_board(a));
        board.extend([
            object(BEARS, a, Battlefield),
            object("Ornithopter", a, Battlefield),
            object("Karakas", a, Battlefield),
        ]);
        let mut g = fixture(&defs, "fresh-hand-identity", a, Hand, board);
        let first = get(&g, a, BEARS, a, Battlefield);
        let second = get(&g, a, "Ornithopter", a, Battlefield);
        declare(
            &mut g,
            [first, second]
                .map(|attacker| Attack {
                    attacker,
                    destination: Target::Player(b),
                })
                .into(),
            vec![],
        );
        for attacker in [first, second] {
            let abilities = [
                ("Island", Mana::Blue),
                ("Swamp", Mana::Black),
                ("Mountain", Mana::Red),
            ]
            .map(|(name, mana)| {
                let source = g
                    .view(a)
                    .state
                    .public_objects
                    .into_iter()
                    .find(|o| o.card == name && !o.tapped)
                    .unwrap()
                    .id;
                use_mana(source.0, mana)
            })
            .into();
            g.act(Action::PayWithManaAbilities {
                action: Box::new(ninjutsu(attacker, NINJUTSU)),
                abilities,
            });
        }
        g.pair();
        assert_eq!(g.view(a).stack.len(), 1);
        let kaito = get(&g, a, KAITO, a, Battlefield);
        let karakas = get(&g, a, "Karakas", a, Battlefield);
        g.act(Action::ActivateLand {
            source: karakas,
            target: Target::Object(kaito),
        });
        g.pair();
        let new_card = get(&g, a, KAITO, a, Hand);
        assert_ne!(new_card, Id(1));
        assert!(g.view(b).revealed_hand.is_empty());
        g.pair();
        assert_eq!(get(&g, a, KAITO, a, Hand), new_card);
        assert!(g.view(a).turn.unwrap().combat.attackers.is_empty());
        replay(&g, &[]);
    }
}

#[test]
fn bot_keeps_the_last_library_card_when_life_payment_enables_the_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("life-payment-and-one-card-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(KAITO, actor, Battlefield),
                object("Island", actor, Library),
                object("Scalding Tarn", opponent, Battlefield),
                object("Forest", opponent, Library),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
            ],
        );
        g.pass();
        g.act(Action::ActivateFetch { source: Id(3) });
        g.pair();
        if matches!(
            g.0.observe(opponent).unwrap().prompt,
            Some(Prompt::Resolution(ResolutionPrompt::SearchLand { .. }))
        ) {
            g.act(Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: None },
            });
        }
        assert_eq!(g.view(actor).state.life[opponent.index()], 19);
        assert!(g.view(actor).turn.unwrap().life_lost_this_turn[opponent.index()]);
        g.bot(&loyalty(Id(1), 1, None));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil { cards, .. })) =
            g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected single-card surveil");
        };
        assert_eq!(cards.len(), 1);
        g.bot(&Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![],
                top: vec![cards[0].id],
            },
        });
        assert_eq!(g.view(actor).progress, Progress::Active);
        assert_eq!(g.view(actor).state.own_hand[0].card, "Island");
        replay(&g, &[]);
    }
}
