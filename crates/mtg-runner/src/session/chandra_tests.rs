//! Chandra through the ordinary Session and replay decisions, in both seat orders.
use super::*;
use mtg_core::CounterKind;
use serde_json::{Value, json};
use std::path::Path;

const CHANDRA: &str = "Chandra, Chill of Compliance";
const CAGE: &str = "Grafdigger's Cage";
const DELVER: &str = "Delver of Secrets";
const ORNITHOPTER: &str = "Ornithopter";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    #[serde(flatten)]
    ability: WindowAbility,
}

#[derive(Deserialize)]
#[serde(tag = "ability", rename_all = "lowercase")]
enum WindowAbility {
    Surveil {
        top: String,
        bury: bool,
        #[serde(default)]
        replacement: bool,
    },
    Mana,
    Stun {
        x: u16,
        target: String,
    },
    Emblem,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    walker_zone: Zone,
    mut cards: Vec<SetupObject>,
) -> Fixture<'a> {
    cards.insert(0, object(CHANDRA, actor, walker_zone));
    for _ in 0..8 {
        cards.extend([
            object("Forest", actor, Library),
            object("Mountain", actor.opponent(), Library),
        ]);
    }
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        cards,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Chandra windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn get(g: &Fixture<'_>, viewer: Player, name: &str, zone: Zone) -> Id {
    let view = g.view(viewer);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.card == name && o.zone == zone)
        .unwrap_or_else(|| panic!("{name} missing from {zone:?}"))
        .id
}

fn loyalty(source: Id, ability: usize) -> Action {
    Action::ActivateLoyalty {
        source,
        ability,
        target: None,
    }
}

fn stun(source: Id, target: Id, x: u16) -> Action {
    Action::ActivateLoyaltyWithX {
        source,
        ability: 2,
        target: Target::Object(target),
        x,
    }
}

fn reject(g: &mut Fixture<'_>, actor: Player, action: Action) {
    g.reject(actor, g.0.revision, action);
}

fn progress(g: &mut Fixture<'_>, turn: u32, step: Step) {
    for _ in 0..180 {
        let p = g.game().decision_actor().unwrap();
        let frame = g.0.observe(p).unwrap();
        let t = frame.game.unwrap().turn.unwrap();
        if (t.number, t.step) == (turn, step) && matches!(frame.prompt, Some(Prompt::Priority(_))) {
            return;
        }
        match frame.prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected prompt en route to turn {turn} {step:?}: {prompt:?}"),
        }
    }
    panic!("did not reach {turn} {step:?}");
}

fn priority(g: &Fixture<'_>, player: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(p)) = g.0.observe(player).unwrap().prompt else {
        panic!("expected priority for {player:?}");
    };
    p
}

fn cast(card: Id, payment: [u16; 6]) -> Action {
    Action::CastSpell {
        spell: card,
        payment,
    }
}

fn cast_creature(card: Id, payment: [u16; 6]) -> Action {
    Action::CastCreature {
        spell: card,
        payment,
    }
}

fn funds(g: &Fixture<'_>, actor: Player, name: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == actor && o.zone == Battlefield && o.card == name && !o.tapped)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

fn payment(
    g: &Fixture<'_>,
    actor: Player,
    action: Action,
    abilities: Vec<ManaUse>,
) -> ManaPaymentPrompt {
    let Prompt::ManaPayment(prompt) =
        g.0.query(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(action),
                abilities,
            },
        )
        .unwrap()
    else {
        panic!("expected funding prompt");
    };
    prompt
}

fn state(g: &Fixture<'_>, actor: Player, target: Option<Id>) -> Value {
    let view = g.view(actor);
    let names = |zone| {
        let mut cards: Vec<_> = view
            .state
            .public_objects
            .iter()
            .chain(&view.state.own_hand)
            .filter(|o| o.zone == zone && o.owner == actor)
            .map(|o| o.card.as_str())
            .collect();
        cards.sort_unstable();
        cards
    };
    let count = |id, kind| {
        view.state
            .public_objects
            .iter()
            .find(|o| o.id == id)
            .and_then(|o| o.counters.get(&kind))
            .copied()
            .unwrap_or(0)
    };
    let loyalty = view
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Battlefield && o.card == CHANDRA && o.controller == actor)
        .map_or(0, |o| count(o.id, CounterKind::Loyalty));
    json!({
        "loyalty": loyalty,
        "stack": view.stack.len(),
        "hand": names(Hand),
        "graveyard": names(Graveyard),
        "exile": names(Exile),
        "library": view.state.library_sizes[actor.index()],
        "emblems": view.emblems.iter().filter(|e| e.player == actor).count(),
        "target": target.map(|id| {
            let object = view.state.public_objects.iter().find(|o| o.id == id).unwrap();
            json!({"tapped": object.tapped, "stun": count(id, CounterKind::Stun)})
        }),
    })
}

fn record(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.emblems, two.emblems);
        assert_eq!(one.noncreature_spell_mana, two.noncreature_spell_mana);
        assert_eq!(one.revealed_cards, two.revealed_cards);
        for (own, opponent) in [(one, two), (two, one)] {
            assert!(own.state.own_hand.iter().all(|o| {
                !opponent.characteristics.contains_key(&o.id)
                    && !opponent.mana_values.contains_key(&o.id)
            }));
        }
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(recording, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), decoded);
    for (variable, data) in [
        ("CHANDRA_RECORDINGS", Some(bytes)),
        (
            "CHANDRA_PROJECTIONS",
            projection.map(|p| serde_json::to_vec_pretty(&p).unwrap()),
        ),
    ] {
        if let (Some(directory), Some(data)) = (std::env::var_os(variable), data) {
            std::fs::write(
                Path::new(&directory).join(format!("{}.json", recording.case.name)),
                data,
            )
            .unwrap();
        }
    }
}

fn surveil_window(
    defs: &Definitions,
    actor: Player,
    name: &str,
    top: &str,
    bury: bool,
    replacement: bool,
) {
    let other = actor.opponent();
    let mut setup = vec![
        object(top, actor, Library),
        object("Lightning Bolt", actor, Graveyard),
    ];
    if replacement {
        setup.push(object("Dauthi Voidwalker", other, Battlefield));
    }
    let mut g = fixture(defs, name, actor, Battlefield, setup);
    let chandra = get(&g, actor, CHANDRA, Battlefield);
    let action = loyalty(chandra, 0);
    reject(&mut g, other, action.clone());
    reject(&mut g, actor, loyalty(chandra, 3));
    assert!(priority(&g, actor).loyalty_actions.contains(&action));
    g.act(action.clone());
    let activation = state(&g, actor, None);
    assert_eq!(activation["loyalty"], 4);
    assert_eq!(activation["stack"], 1);
    g.pair();
    let Some(Prompt::Resolution(ResolutionPrompt::Surveil {
        cards, recoverable, ..
    })) = g.0.observe(actor).unwrap().prompt
    else {
        panic!("expected private surveil");
    };
    assert!(g.0.observe(other).unwrap().prompt.is_none());
    let [card] = cards.as_slice() else {
        panic!("expected one card")
    };
    assert_eq!(card.card, top);
    assert!(!g.view(other).characteristics.contains_key(&card.id));
    assert_eq!(recoverable.contains(&card.id), top == "Preordain");
    let choice = |graveyard, top| Action::Resolve {
        choice: ResolutionChoice::Surveil { graveyard, top },
    };
    reject(&mut g, actor, choice(vec![chandra], vec![]));
    let selected = if bury {
        choice(vec![card.id], vec![])
    } else {
        choice(vec![], vec![card.id])
    };
    reject(&mut g, other, selected.clone());
    if name == "surveil-recover" {
        g.bot(&selected);
    } else {
        g.act(selected);
    }
    let final_state = state(&g, actor, None);
    assert_eq!(final_state["library"], if bury { 8 } else { 9 });
    let recovered = bury && top == "Preordain" && !replacement;
    assert_eq!(
        final_state["hand"],
        if recovered { json!([top]) } else { json!([]) }
    );
    assert_eq!(
        final_state["graveyard"],
        if bury && !recovered && !replacement {
            let mut graveyard = ["Lightning Bolt", top];
            graveyard.sort_unstable();
            json!(graveyard)
        } else {
            json!(["Lightning Bolt"])
        }
    );
    assert_eq!(
        final_state["exile"],
        if replacement { json!([top]) } else { json!([]) }
    );
    if recovered {
        assert_ne!(get(&g, actor, top, Hand), card.id);
        assert!(g.view(other).revealed_cards.contains(&top.to_owned()));
    } else {
        assert!(g.view(other).revealed_cards.is_empty());
    }
    reject(&mut g, actor, action);
    record(
        &g,
        Some(json!({
            "activation": activation, "looked_at": card.card, "final": final_state,
        })),
    );
}

fn mana_window(defs: &Definitions, actor: Player, name: &str) {
    let mut g = fixture(
        defs,
        name,
        actor,
        Battlefield,
        vec![object(CAGE, actor, Hand), object(DELVER, actor, Hand)],
    );
    let chandra = get(&g, actor, CHANDRA, Battlefield);
    let action = loyalty(chandra, 1);
    assert!(priority(&g, actor).loyalty_actions.contains(&action));
    assert!(!priority(&g, actor).mana_sources.contains(&chandra));
    g.act(action);
    let activation = state(&g, actor, None);
    assert_eq!(activation["stack"], 1);
    assert_eq!(g.view(actor).noncreature_spell_mana[actor.index()], [0; 6]);
    g.pair();
    let view = g.view(actor);
    assert_eq!(view.mana[actor.index()], [0; 6]);
    assert_eq!(view.noncreature_spell_mana[actor.index()], BLUE);
    let delver = get(&g, actor, DELVER, Hand);
    let cage = get(&g, actor, CAGE, Hand);
    let creature = cast_creature(delver, BLUE);
    assert_eq!(
        payment(&g, actor, creature.clone(), vec![]).available,
        [0; 6]
    );
    assert!(g.game().creature_cast_prompt(actor, delver).is_err());
    reject(&mut g, actor, creature.clone());
    reject(&mut g, actor, staged(creature, vec![]));
    assert_eq!(
        payment(&g, actor, cast(cage, [0; 6]), vec![]).available,
        BLUE
    );
    g.bot(&cast(cage, BLUE));
    assert_eq!(g.view(actor).noncreature_spell_mana[actor.index()], [0; 6]);
    let cast_state = state(&g, actor, None);
    g.pair();
    get(&g, actor, CAGE, Battlefield);
    record(
        &g,
        Some(json!({
            "activation": activation, "resolved_blue": 1, "cast": cast_state, "final": state(&g, actor, None),
        })),
    );
}

fn stun_window(defs: &Definitions, actor: Player, name: &str, x: u16, target: &str) {
    let other = actor.opponent();
    let mut g = fixture(
        defs,
        name,
        actor,
        Battlefield,
        vec![
            object(target, other, Battlefield),
            object("Forest", other, Battlefield),
        ],
    );
    let chandra = get(&g, actor, CHANDRA, Battlefield);
    let target = get(&g, actor, target, Battlefield);
    let [option] = priority(&g, actor)
        .variable_loyalty
        .try_into()
        .unwrap_or_else(|_| panic!("one X choice"));
    assert_eq!(option.maximum_x, 3);
    assert_eq!(option.targets, [Target::Object(target)]);
    reject(&mut g, actor, stun(chandra, target, 4));
    reject(&mut g, actor, stun(chandra, chandra, 0));
    reject(&mut g, actor, loyalty(chandra, 2));
    g.act(stun(chandra, target, x));
    let activation = state(&g, actor, Some(target));
    assert_eq!(activation["loyalty"], 3 - x);
    assert_eq!(g.view(actor).stack[0].announced_x(), Some(x));
    g.pair();
    let resolved = state(&g, actor, Some(target));
    assert_eq!(resolved["target"], json!({"tapped": true, "stun": x}));
    reject(&mut g, actor, stun(chandra, target, 0));
    progress(&mut g, 2, Step::Upkeep);
    let after_untap = state(&g, actor, Some(target));
    assert_eq!(
        after_untap["target"],
        json!({"tapped": x > 0, "stun": x.saturating_sub(1)})
    );
    for n in 1..=x {
        progress(&mut g, u32::from(n) * 2 + 2, Step::Upkeep);
        assert_eq!(
            state(&g, actor, Some(target))["target"],
            json!({"tapped": n < x, "stun": x.saturating_sub(n + 1)})
        );
    }
    record(
        &g,
        Some(json!({
            "activation": activation, "x": x, "resolved": resolved, "after_untap": after_untap,
        })),
    );
}

fn reach_ultimate(g: &mut Fixture<'_>, chandra: Id) {
    for turn in [1, 3, 5] {
        progress(g, turn, Step::PrecombatMain);
        g.act(loyalty(chandra, 1));
        g.pair();
    }
    progress(g, 7, Step::PrecombatMain);
}

fn emblem_window(defs: &Definitions, actor: Player, name: &str) {
    let mut g = fixture(
        defs,
        name,
        actor,
        Battlefield,
        vec![object(ORNITHOPTER, actor, Hand)],
    );
    let chandra = get(&g, actor, CHANDRA, Battlefield);
    reach_ultimate(&mut g, chandra);
    assert_eq!(state(&g, actor, None)["loyalty"], 6);
    assert!(
        priority(&g, actor)
            .loyalty_actions
            .contains(&loyalty(chandra, 3))
    );
    g.bot(&loyalty(chandra, 3));
    let activation = state(&g, actor, None);
    assert_eq!(activation["loyalty"], 0);
    assert_eq!(activation["emblems"], 0);
    assert_eq!(activation["graveyard"], json!([CHANDRA]));
    g.pair();
    let emblem = state(&g, actor, None);
    assert_eq!(emblem["emblems"], 1);
    let creature = get(&g, actor, ORNITHOPTER, Hand);
    g.act(cast_creature(creature, [0; 6]));
    let cast_state = state(&g, actor, None);
    let view = g.view(actor);
    assert_eq!(cast_state["stack"], 2);
    assert!(matches!(&view.stack[1].kind,
        SpellKind::TriggeredAbility { source, instructions, .. }
            if *source == view.emblems[0].object && *instructions == vec![Instruction::Draw { count: 1 }]));
    g.pair();
    let drawn = state(&g, actor, None);
    assert_eq!(drawn["stack"], 1);
    assert_eq!(drawn["library"], 4);
    g.pair();
    get(&g, actor, ORNITHOPTER, Battlefield);
    record(
        &g,
        Some(json!({
            "activation": activation, "emblem": emblem, "cast": cast_state, "drawn": drawn,
            "final": state(&g, actor, None),
        })),
    );
}

#[test]
fn chandra_paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/chandra/windows.json")).unwrap();
    for actor in SEATS {
        for Window { name, ability } in &windows {
            match ability {
                WindowAbility::Surveil {
                    top,
                    bury,
                    replacement,
                } => surveil_window(&defs, actor, name, top, *bury, *replacement),
                WindowAbility::Mana => mana_window(&defs, actor, name),
                WindowAbility::Stun { x, target } => stun_window(&defs, actor, name, *x, target),
                WindowAbility::Emblem => emblem_window(&defs, actor, name),
            }
        }
    }
}

#[test]
fn chandra_casts_and_funds_an_adventure_with_restricted_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "cast-and-fund-adventure",
            actor,
            Hand,
            vec![
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Brazen Borrower", actor, Hand),
                object(ORNITHOPTER, other, Battlefield),
            ],
        );
        let physical = get(&g, actor, CHANDRA, Hand);
        let initial_funds = funds(&g, actor, "Island", Mana::Blue)
            .into_iter()
            .chain(funds(&g, actor, "Mountain", Mana::Red).into_iter().take(1))
            .collect::<Vec<_>>();
        let chandra_payment = [0, 2, 0, 1, 0, 0];
        let quote = payment(
            &g,
            actor,
            cast(physical, chandra_payment),
            initial_funds.clone(),
        );
        assert_eq!(quote.cost.generic, 1);
        assert_eq!(quote.cost.required, [0, 2, 0, 0, 0, 0]);
        assert_eq!(quote.available, chandra_payment);
        reject(&mut g, actor, cast(physical, chandra_payment));
        g.act(staged(cast(physical, chandra_payment), initial_funds));
        assert_eq!(g.view(actor).mana_values[&g.top(actor)], 3);
        g.pair();
        let chandra = get(&g, actor, CHANDRA, Battlefield);
        let view = g.view(actor);
        let c = &view.characteristics[&chandra];
        assert!(c.supertypes.contains("Legendary"));
        assert_eq!(c.types, [CardType::Planeswalker].into());
        assert_eq!(c.subtypes, ["Chandra".into()].into());
        assert_eq!(c.colors, [Color::Blue].into());
        assert_eq!(state(&g, actor, None)["loyalty"], 3);
        g.act(loyalty(chandra, 1));
        g.pair();

        let borrower = get(&g, actor, "Brazen Borrower", Hand);
        let creature = get(&g, actor, ORNITHOPTER, Battlefield);
        assert_eq!(
            payment(&g, actor, cast_creature(borrower, [0; 6]), vec![]).available,
            [0; 6]
        );
        let red = funds(&g, actor, "Mountain", Mana::Red);
        assert_eq!(red.len(), 1);
        let adventure = Action::Cast {
            spell: borrower,
            target: Target::Object(creature),
            payment: [0, 1, 0, 1, 0, 0],
        };
        let quoted = payment(&g, actor, adventure.clone(), red.clone());
        assert_eq!(quoted.adventure.as_deref(), Some("Petty Theft"));
        assert_eq!(quoted.available, [0, 1, 0, 1, 0, 0]);
        g.act(staged(adventure, red));
        g.pair();
        get(&g, other, ORNITHOPTER, Hand);
        get(&g, actor, "Brazen Borrower", Exile);
        assert_eq!(g.view(actor).noncreature_spell_mana[actor.index()], [0; 6]);
        record(&g, None);
    }
}

#[test]
fn chandra_mana_cannot_pay_a_counter_tax_and_empties_at_the_step_boundary() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "mana-tax-and-expiration",
            actor,
            Battlefield,
            vec![
                object(ORNITHOPTER, actor, Hand),
                object(DAZE, other, Hand),
                object("Island", other, Battlefield),
            ],
        );
        let chandra = get(&g, actor, CHANDRA, Battlefield);
        g.act(loyalty(chandra, 1));
        g.pair();
        let creature = get(&g, actor, ORNITHOPTER, Hand);
        g.act(cast_creature(creature, [0; 6]));
        let on_stack = g.top(actor);
        g.pass();
        g.act(Action::CastAlternative {
            spell: get(&g, other, DAZE, Hand),
            target: Target::Object(on_stack),
            alternative: AlternativePayment::ReturnLand {
                land: get(&g, other, "Island", Battlefield),
            },
        });
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
            cost, available, ..
        })) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected Daze's separate payment")
        };
        assert_eq!(cost.generic, 1);
        assert_eq!(available, [0; 6]);
        assert_eq!(g.view(actor).noncreature_spell_mana[actor.index()], BLUE);
        let pay = Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: Some(BLUE),
            },
        };
        assert_eq!(payment(&g, actor, pay.clone(), vec![]).available, [0; 6]);
        reject(&mut g, actor, pay);
        g.act(Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        });
        get(&g, actor, ORNITHOPTER, Graveyard);
        assert_eq!(g.view(actor).noncreature_spell_mana[actor.index()], BLUE);
        progress(&mut g, 1, Step::BeginningCombat);
        assert_eq!(g.view(actor).noncreature_spell_mana[actor.index()], [0; 6]);
        reject(&mut g, actor, loyalty(chandra, 0));
        record(&g, None);
    }
}

#[test]
fn chandra_copied_x_retargets_and_original_checks_its_target_again() {
    const COPY: &str = "Fixture copy an ability";
    const CRYPT: &str = "Tormod's Crypt";
    const VACUUM: &str = "Ghost Vacuum";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        COPY.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyAbility {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "copy-retarget-and-departure",
            actor,
            Battlefield,
            vec![
                object(CRYPT, other, Battlefield),
                object(VACUUM, other, Battlefield),
                object("Forest", other, Battlefield),
                object("Preordain", other, Graveyard),
                object(COPY, other, Hand),
            ],
        );
        let chandra = get(&g, actor, CHANDRA, Battlefield);
        let crypt = get(&g, actor, CRYPT, Battlefield);
        let vacuum = get(&g, actor, VACUUM, Battlefield);
        let activation = stun(chandra, crypt, 3);
        g.act(activation);
        let original = g.top(actor);
        get(&g, actor, CHANDRA, Graveyard);
        g.pass();
        g.act(Action::Cast {
            spell: get(&g, other, COPY, Hand),
            target: Target::Object(original),
            payment: [0; 6],
        });
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget {
            targets,
            original: template,
            ..
        })) = g.0.observe(other).unwrap().prompt
        else {
            panic!("expected retarget prompt");
        };
        assert_eq!(template.announced_x(), Some(3));
        assert!(targets.contains(&Target::Object(vacuum)));
        let choose = |target| Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(target)),
            },
        };
        let forest = get(&g, other, "Forest", Battlefield);
        reject(&mut g, other, choose(forest));
        g.act(choose(vacuum));
        let view = g.view(other);
        assert_eq!(view.stack.len(), 2);
        assert_eq!(view.stack[1].announced_x(), Some(3));
        assert_eq!(view.stack[1].controller, other);

        // Tap the copy's target in response. The copy must still put counters on it.
        g.pass();
        g.act(Action::ActivateArtifactExile {
            source: vacuum,
            card: get(&g, other, "Preordain", Graveyard),
        });
        g.pair();
        assert_eq!(
            state(&g, actor, Some(vacuum))["target"],
            json!({"tapped": true, "stun": 0})
        );
        g.pair();
        assert_eq!(
            state(&g, actor, Some(vacuum))["target"],
            json!({"tapped": true, "stun": 3})
        );
        g.pass();
        g.act(Action::ActivateArtifact {
            source: crypt,
            target: actor,
        });
        g.pair();
        g.pair();
        assert!(g.view(actor).stack.is_empty());
        get(&g, actor, CRYPT, Graveyard);
        get(&g, actor, CHANDRA, Exile);
        assert_eq!(
            state(&g, actor, Some(vacuum))["target"],
            json!({"tapped": true, "stun": 3})
        );
        record(&g, None);
    }
}

#[test]
fn chandra_bot_can_choose_a_nonzero_x_and_a_legal_threat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let mut g = fixture(
            &defs,
            "bot-stun",
            actor,
            Battlefield,
            vec![
                object("Dauthi Voidwalker", actor.opponent(), Battlefield),
                object("Forest", actor.opponent(), Battlefield),
            ],
        );
        let chandra = get(&g, actor, CHANDRA, Battlefield);
        let target = get(&g, actor, "Dauthi Voidwalker", Battlefield);
        g.bot(&stun(chandra, target, 2));
        g.pair();
        assert_eq!(
            state(&g, actor, Some(target))["target"],
            json!({"tapped": true, "stun": 2})
        );
        record(&g, None);
    }
}

#[test]
fn chandra_emblem_ignores_opponent_casts_and_uncast_stack_copies() {
    const SPELL: &str = "Fixture gain life";
    const COPY: &str = "Fixture copy a spell";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        SPELL.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::GainLife { amount: 1 }],
        },
    );
    defs.insert(
        COPY.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: false,
            },
        },
    );
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "emblem-copies",
            actor,
            Battlefield,
            vec![
                object(SPELL, actor, Hand),
                object(COPY, actor, Hand),
                object(COPY, other, Hand),
            ],
        );
        let chandra = get(&g, actor, CHANDRA, Battlefield);
        reach_ultimate(&mut g, chandra);
        g.act(loyalty(chandra, 3));
        g.pair();
        let spell = get(&g, actor, SPELL, Hand);
        g.act(cast(spell, [0; 6]));
        let id = g.view(actor).stack[0].object;
        assert_eq!(g.view(actor).stack.len(), 2);
        let copy = |spell| Action::Cast {
            spell,
            target: Target::Object(id),
            payment: [0; 6],
        };
        g.act(copy(get(&g, actor, COPY, Hand)));
        assert_eq!(g.view(actor).stack.len(), 4);
        g.pass();
        g.act(copy(get(&g, other, COPY, Hand)));
        assert_eq!(g.view(actor).stack.len(), 5);
        g.pair();
        assert_eq!(g.view(actor).stack.len(), 5); // The opponent's copy replaced the copier.
        g.pair();
        g.pair(); // Draw for the controller's cast of the copy spell.
        g.pair();
        assert_eq!(g.view(actor).stack.len(), 3); // Copying under the emblem adds no trigger.
        g.pair();
        g.pair();
        g.pair();
        let final_view = g.view(actor);
        assert_eq!(final_view.state.library_sizes[actor.index()], 3);
        assert_eq!(final_view.state.library_sizes[other.index()], 5);
        assert_eq!(final_view.state.life[actor.index()], 22);
        assert_eq!(final_view.state.life[other.index()], 21);
        assert!(final_view.stack.is_empty());
        record(&g, None);
    }
}
