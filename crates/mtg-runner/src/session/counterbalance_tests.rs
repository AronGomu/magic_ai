//! Counterbalance through ordinary Session decisions in both seats.
use super::*;
use serde_json::json;
use std::{collections::BTreeSet, path::Path};

const BALANCE: &str = "Counterbalance";
const VEIL: &str = "Veil of Summer";
const PETAL: &str = "Lotus Petal";
const WINDOWS: &str = "fixtures/counterbalance/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE_TWO: [u16; 6] = [0, 2, 0, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    card: String,
    mana: u16,
    top: Option<String>,
    choices: Vec<bool>,
    countered: bool,
    x: Option<u16>,
    half: Option<String>,
    #[serde(default)]
    veil: bool,
    copies: Option<usize>,
}

fn case<'a>(
    defs: &'a Definitions,
    caster: Player,
    name: &str,
    path: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Counterbalance windows v1".into(),
            file: path.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, owner: Player, zone: Zone, name: &str) -> Id {
    let v = g.view(owner);
    v.state
        .own_hand
        .iter()
        .chain(&v.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
        .id
}

fn choice(reveal: bool) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::RevealTop { reveal },
    }
}

fn library(g: &Fixture<'_>, player: Player) -> Vec<Id> {
    let snapshot = serde_json::to_value(g.game().snapshot()).unwrap();
    serde_json::from_value(snapshot["turn"]["libraries"][player.index()].clone()).unwrap()
}

fn assert_prompt(g: &Fixture<'_>, player: Player, spell: Id) {
    assert_eq!(
        g.0.observe(player).unwrap().prompt,
        Some(Prompt::Resolution(
            ResolutionPrompt::MayRevealTopToCounterSpell {
                actor: player,
                spell,
            }
        ))
    );
    assert!(g.0.observe(player.opponent()).unwrap().prompt.is_none());
    assert_eq!(
        g.game().resolution_prompt(player.opponent()),
        Err(Error::Priority)
    );
    let library = library(g, player);
    for viewer in SEATS {
        let view = g.view(viewer);
        for &id in &library {
            assert_no_private_id(&view, id);
            assert!(!view.mana_values.contains_key(&id));
        }
        assert!(view.revealed_cards.is_empty());
        assert_eq!(view.resolving.unwrap().decision_actor, player);
    }
}

fn assert_trigger(trigger: &Spell, actor: Player, spell: Id) -> Id {
    assert_eq!(trigger.controller, actor);
    let SpellKind::TriggeredAbility {
        source,
        source_card,
        instructions,
    } = &trigger.kind
    else {
        panic!("expected an untargeted trigger");
    };
    assert_eq!(source_card, BALANCE);
    assert_eq!(
        instructions,
        &[Instruction::MayRevealTopToCounterSpell { spell }]
    );
    *source
}

fn export(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(path) = std::env::var_os(dir) {
        std::fs::write(Path::new(&path).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.revealed_cards, two.revealed_cards);
        assert_eq!(one.stack, two.stack);
    }
    export("COUNTERBALANCE_RECORDINGS", &recording.case.name, &bytes);
}

fn setup_window<'a>(defs: &'a Definitions, a: Player, w: &Window) -> Fixture<'a> {
    let b = a.opponent();
    let mut objects = vec![object(&w.card, a, Hand), object("Island", a, Library)];
    objects.extend((0..w.mana).map(|_| object("Mountain", a, Battlefield)));
    objects.extend((0..w.copies.unwrap_or(1)).map(|_| object(BALANCE, b, Battlefield)));
    objects.extend(w.top.iter().map(|top| object(top, b, Library)));
    if w.x.is_some() {
        objects.push(object(PETAL, b, Battlefield));
    }
    if w.veil {
        objects.extend([object(VEIL, a, Hand), object("Forest", a, Battlefield)]);
    }
    case(defs, a, &w.name, WINDOWS, objects)
}

fn prepare_veil(g: &mut Fixture<'_>, a: Player) {
    let forest = find(g, a, Battlefield, "Forest");
    let mut green = [0; 6];
    green[Mana::Green.index()] = 1;
    g.act(staged(
        Action::CastSpell {
            spell: find(g, a, Hand, VEIL),
            payment: green,
        },
        vec![use_mana(forest.0, Mana::Green)],
    ));
    let veil = g.view(a).stack[0].object;
    g.pair();
    assert_prompt(g, a.opponent(), veil);
    g.act(choice(false));
    g.pair();
    assert!(g.view(a).uncounterable_players.contains(&a));
}

fn announce(g: &mut Fixture<'_>, a: Player, w: &Window) -> Id {
    let hand = find(g, a, Hand, &w.card);
    let mut payment = [0; 6];
    payment[Mana::Red.index()] = w.mana;
    let action = match (w.x, &w.half, w.card.as_str()) {
        (Some(x), _, _) => Action::CastSpellWithX {
            spell: hand,
            x,
            payment,
        },
        (_, Some(half), _) => Action::CastSplit {
            spell: hand,
            half: half.clone(),
            payment,
        },
        (_, _, BOLT) => cast(hand.0, Target::Player(a.opponent()), payment),
        _ => Action::CastSpell {
            spell: hand,
            payment,
        },
    };
    let uses: Vec<_> = g
        .view(a)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == a && o.card == "Mountain")
        .map(|o| use_mana(o.id.0, Mana::Red))
        .collect();
    if uses.is_empty() {
        g.act(action);
    } else {
        g.reject(a, g.0.revision, action.clone());
        g.act(staged(action, uses));
    }
    let v = g.view(a);
    let original = &v.stack[0];
    assert_eq!(original.controller, a);
    assert!(!original.kind.is_ability());
    assert_ne!(original.object, hand);
    assert_eq!(original.announced_x(), w.x);
    assert_eq!(v.mana_values[&original.object], u32::from(w.mana));
    assert_eq!(
        v.characteristics[&original.object].name,
        w.half.as_deref().unwrap_or(&w.card)
    );
    assert_eq!(v.mana[a.index()], [0; 6]);
    original.object
}

fn assert_order(g: &mut Fixture<'_>, b: Player, spell: Id, copies: usize) {
    let initial = g.view(b);
    let source_ids: BTreeSet<_> = initial
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == BALANCE && o.zone == Battlefield)
        .map(|o| o.id)
        .collect();
    assert_eq!(source_ids.len(), copies);
    if copies == 1 {
        assert_eq!(
            assert_trigger(&initial.stack[1], b, spell),
            *source_ids.first().unwrap()
        );
        return;
    }
    let Some(Prompt::Triggers(prompt)) = g.0.observe(b).unwrap().prompt else {
        panic!("expected trigger ordering");
    };
    assert_eq!(prompt.actor, b);
    assert_eq!(
        prompt
            .abilities
            .iter()
            .map(|item| assert_trigger(item, b, spell))
            .collect::<BTreeSet<_>>(),
        source_ids
    );
    let ids: Vec<_> = prompt
        .abilities
        .iter()
        .rev()
        .map(|item| item.object)
        .collect();
    g.reject(
        b,
        g.0.revision,
        Action::OrderTriggers {
            abilities: vec![ids[0]; copies],
        },
    );
    g.act(Action::OrderTriggers {
        abilities: ids.clone(),
    });
    assert_eq!(
        g.view(b).stack[1..]
            .iter()
            .map(|item| item.object)
            .collect::<Vec<_>>(),
        ids
    );
}

fn window(defs: &Definitions, a: Player, w: &Window) {
    let b = a.opponent();
    let mut g = setup_window(defs, a, w);
    if w.veil {
        prepare_veil(&mut g, a);
    }
    let top = library(&g, b);
    let spell = announce(&mut g, a, w);
    let copies = w.copies.unwrap_or(1);
    assert_order(&mut g, b, spell, copies);
    let v = g.view(a);
    let tapped = v
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == a && o.card == "Mountain" && o.tapped)
        .count();
    assert_eq!(tapped, usize::from(w.mana));
    assert_eq!(v.stack.len(), copies + 1);
    let announced = json!({
        "name": v.characteristics[&spell].name,
        "mana_value": v.mana_values[&spell],
        "x": v.stack[0].announced_x(),
        "mana_paid": tapped,
        "triggers": v.stack.len() - 1,
    });

    let mut choices = vec![];
    for index in 0..copies {
        g.pair();
        if top.is_empty() {
            assert!(g.view(b).resolving.is_none());
            assert_eq!(g.view(b).stack.len(), 1);
            assert!(g.view(b).revealed_cards.is_empty());
            break;
        }
        assert_prompt(&g, b, spell);
        let live_spell = g.view(b).stack.iter().any(|item| item.object == spell);
        let reveal = w.choices[index];
        let before = g.0.revision;
        g.reject(a, before, choice(reveal));
        g.reject(b, before - 1, choice(reveal));
        g.reject(
            b,
            before,
            Action::Resolve {
                choice: ResolutionChoice::AcknowledgeLook,
            },
        );
        g.reject(b, before, Action::Pass);

        // Both a matching and a mismatching unknown top produce the same bot choice.
        if matches!(w.name.as_str(), "match" | "miss") {
            g.bot(&choice(true));
        } else {
            let bot = crate::choose_decision(
                g.game(),
                &mut GeneralistPolicy::new(defs),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap()
            .action;
            assert_eq!(bot, choice(live_spell && !w.veil));
            g.act(choice(reveal));
        }
        let revealed = g.view(b).revealed_cards;
        assert_eq!(revealed, g.view(a).revealed_cards);
        assert_eq!(
            revealed,
            w.top.iter().filter(|_| reveal).cloned().collect::<Vec<_>>()
        );
        assert_eq!(library(&g, b), top);
        choices.push(json!({"reveal": reveal, "spell_on_stack": live_spell, "revealed": revealed}));
    }
    let v = g.view(a);
    let countered = v.stack.is_empty();
    assert_eq!(countered, w.countered);
    if !countered {
        assert_eq!(v.stack[0].object, spell);
        g.pair();
    }
    let v = g.view(a);
    assert!(v.stack.is_empty());
    assert_eq!(library(&g, b), top);
    let zone = if w.card == PETAL && !countered {
        Battlefield
    } else {
        Graveyard
    };
    assert_ne!(find(&g, a, zone, &w.card), spell);
    let life = [v.state.life[a.index()], v.state.life[b.index()]];
    assert_eq!(
        life,
        [20, if w.card == BOLT && !countered { 17 } else { 20 }]
    );
    let petal = v
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == b && o.card == PETAL)
        .count();
    assert_eq!(petal, usize::from(w.x.is_some() && countered));
    let result = json!({
        "cast": announced,
        "choices": choices,
        "settled": {
            "countered": countered,
            "life": life,
            "spell_zone": zone,
            "library_size": top.len(),
            "petal_on_board": petal,
        }
    });
    export(
        "COUNTERBALANCE_PROJECTIONS",
        &format!("{}-{a:?}", w.name),
        &serde_json::to_vec(&result).unwrap(),
    );
    replay(&g);
}

#[test]
fn paired_cast_choices_and_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/counterbalance/windows.json"
    ))
    .unwrap();
    for a in SEATS {
        for w in &windows {
            window(&defs, a, w);
        }
    }
}

#[test]
fn uses_the_current_top_even_after_the_source_leaves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = case(
            &defs,
            a,
            "top-changes-source-leaves",
            file!(),
            vec![
                object(BOLT, a, Hand),
                object("Mountain", a, Battlefield),
                object(BALANCE, b, Battlefield),
                object("Brainstorm", b, Hand),
                object("Disenchant", b, Hand),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object("Plains", b, Battlefield),
                object("Grizzly Bears", b, Library),
                object("Preordain", b, Library),
                object("Swamp", b, Library),
            ],
        );
        let source = find(&g, b, Battlefield, BALANCE);
        let original_top = library(&g, b);
        let bolt = find(&g, a, Hand, BOLT);
        let mountain = find(&g, a, Battlefield, "Mountain");
        g.act(staged(
            cast(bolt.0, Target::Player(b), RED),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        let spell = g.view(a).stack[0].object;
        assert_eq!(assert_trigger(&g.view(a).stack[1], b, spell), source);

        g.pass();
        let island = find(&g, b, Battlefield, "Island");
        let mut blue = [0; 6];
        blue[Mana::Blue.index()] = 1;
        g.act(staged(
            Action::CastSpell {
                spell: find(&g, b, Hand, "Brainstorm"),
                payment: blue,
            },
            vec![use_mana(island.0, Mana::Blue)],
        ));
        assert_eq!(g.view(b).stack.len(), 3);
        g.pair();
        let new_top = find(&g, b, Hand, "Preordain");
        let bottom = find(&g, b, Hand, "Swamp");
        g.act(Action::Resolve {
            choice: ResolutionChoice::Order {
                cards: vec![new_top, bottom],
            },
        });
        let top = library(&g, b);
        assert_ne!(top[0], original_top[0]);

        g.pass();
        let untapped = g
            .view(b)
            .state
            .public_objects
            .iter()
            .find(|o| o.zone == Battlefield && o.controller == b && o.card == "Island" && !o.tapped)
            .unwrap()
            .id;
        let plains = find(&g, b, Battlefield, "Plains");
        let disenchant = find(&g, b, Hand, "Disenchant");
        g.act(staged(
            cast(disenchant.0, Target::Object(source), [1, 1, 0, 0, 0, 0]),
            vec![
                use_mana(untapped.0, Mana::Blue),
                use_mana(plains.0, Mana::White),
            ],
        ));
        g.pair();
        assert_eq!(public(&g.view(b), BALANCE, Battlefield), 0);
        assert_eq!(assert_trigger(&g.view(a).stack[1], b, spell), source);
        g.pair();
        assert_prompt(&g, b, spell);
        g.act(choice(true));
        assert_eq!(g.view(a).revealed_cards, ["Preordain"]);
        assert!(g.view(a).stack.is_empty());
        assert_eq!(library(&g, b), top);
        replay(&g);
    }
}

#[test]
fn a_removed_spell_does_not_redirect_its_trigger_to_another_spell() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = case(
            &defs,
            a,
            "same-name-spells",
            file!(),
            vec![
                object(BOLT, a, Hand),
                object(BOLT, a, Hand),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object(BALANCE, b, Battlefield),
                object("Counterspell", b, Hand),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object("Preordain", b, Library),
            ],
        );
        let mountains: Vec<_> = g
            .view(a)
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Mountain")
            .map(|o| o.id)
            .collect();
        for mountain in mountains {
            let bolt = find(&g, a, Hand, BOLT);
            g.act(staged(
                cast(bolt.0, Target::Player(b), RED),
                vec![use_mana(mountain.0, Mana::Red)],
            ));
        }
        let stack = g.view(a).stack;
        let first = stack[0].object;
        let second = stack[2].object;
        assert_trigger(&stack[1], b, first);
        assert_trigger(&stack[3], b, second);
        g.pass();
        let islands = g
            .view(b)
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Island")
            .map(|o| use_mana(o.id.0, Mana::Blue))
            .collect();
        g.act(staged(
            cast(
                find(&g, b, Hand, "Counterspell").0,
                Target::Object(second),
                BLUE_TWO,
            ),
            islands,
        ));
        g.pair();
        g.pair();
        assert_prompt(&g, b, second);
        g.act(choice(true));
        assert_eq!(g.view(a).revealed_cards, ["Preordain"]);
        assert_eq!(g.view(a).stack[0].object, first);
        assert_eq!(g.view(a).stack.len(), 2);
        g.pair();
        assert_prompt(&g, b, first);
        g.act(choice(true));
        assert_eq!(public(&g.view(a), BOLT, Graveyard), 2);
        assert_eq!(g.view(a).state.life, [20; 2]);
        replay(&g);
    }
}

#[test]
fn casts_the_printed_enchantment_and_triggers_only_for_opposing_casts() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Twincast".into(),
        Definition::TargetedSpell {
            cost: ManaCost {
                required: BLUE_TWO,
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for b in SEATS {
        let a = b.opponent();
        let mut g = case(
            &defs,
            b,
            "cast-enchantment-copy-spell",
            file!(),
            vec![
                object(BALANCE, b, Hand),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object("Island", b, Hand),
                object("Mountain", b, Battlefield),
                object(BOLT, b, Hand),
                object("Twincast", a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Preordain", b, Library),
            ],
        );
        let source = find(&g, b, Hand, BALANCE);
        let blue_funding = |view: &View| {
            view.state
                .public_objects
                .iter()
                .filter(|o| {
                    o.card == "Island" && o.zone == Battlefield && o.controller == view.state.actor
                })
                .map(|o| use_mana(o.id.0, Mana::Blue))
                .collect::<Vec<_>>()
        };
        let action = Action::CastSpell {
            spell: source,
            payment: BLUE_TWO,
        };
        g.reject(b, g.0.revision, action.clone());
        g.act(staged(action, blue_funding(&g.view(b))));
        let v = g.view(b);
        let enchantment = &v.stack[0];
        assert_eq!(v.stack.len(), 1);
        assert_eq!(v.mana_values[&enchantment.object], 2);
        let c = &v.characteristics[&enchantment.object];
        assert_eq!(c.types, [CardType::Enchantment].into());
        assert_eq!(c.colors, [Color::Blue].into());
        g.pair();
        let source = find(&g, b, Battlefield, BALANCE);
        assert!(g.view(b).stack.is_empty());

        g.act(Action::PlayLand {
            land: find(&g, b, Hand, "Island"),
        });
        assert!(g.view(b).stack.is_empty());
        let mountain = find(&g, b, Battlefield, "Mountain");
        tap(&mut g, mountain.0, Mana::Red);
        assert!(g.view(b).stack.is_empty());
        let bolt = find(&g, b, Hand, BOLT);
        g.act(cast(bolt.0, Target::Player(a), RED));
        let stack = g.view(b).stack;
        assert_eq!(stack.len(), 1); // The enchantment's controller cast it.
        let bolt = stack[0].object;

        g.pass();
        let twin = find(&g, a, Hand, "Twincast");
        g.act(staged(
            cast(twin.0, Target::Object(bolt), BLUE_TWO),
            blue_funding(&g.view(a)),
        ));
        let stack = g.view(b).stack;
        assert_eq!(stack.len(), 3);
        let twin = stack[1].object;
        assert_eq!(assert_trigger(&stack[2], b, twin), source);
        g.pair();
        assert_prompt(&g, b, twin);
        g.act(choice(false));
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::CopyTarget { target: None },
        });
        let v = g.view(b);
        assert_eq!(v.stack.len(), 2);
        assert_eq!(v.stack[0].object, bolt);
        assert_ne!(v.stack[1].object, bolt);
        assert_eq!(v.stack[1].controller, a);
        let turns = v.turn.unwrap();
        assert_eq!(turns.spells_cast[b.index()], 2);
        assert_eq!(turns.spells_cast[a.index()], 1); // Copying never cast a spell.
        g.pair();
        g.pair();
        assert_eq!(g.view(b).state.life[a.index()], 14);
        replay(&g);
    }
}

#[test]
fn a_per_spell_counter_prohibition_still_allows_a_public_reveal() {
    let defs = mtg_cards::mistrise_original_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = case(
            &defs,
            a,
            "protected-next-spell",
            file!(),
            vec![
                object(BALANCE, b, Battlefield),
                object("Preordain", b, Library),
                object("Mistrise Village", a, Battlefield),
                object("Island", a, Battlefield),
                object("Mountain", a, Battlefield),
                object(BOLT, a, Hand),
            ],
        );
        let village = find(&g, a, Battlefield, "Mistrise Village");
        let island = find(&g, a, Battlefield, "Island");
        let mut blue = [0; 6];
        blue[Mana::Blue.index()] = 1;
        g.act(staged(
            Action::ActivateTapAbility {
                source: village,
                payment: blue,
            },
            vec![use_mana(island.0, Mana::Blue)],
        ));
        let v = g.view(a);
        assert_eq!(v.stack.len(), 1);
        assert!(v.stack[0].kind.is_ability());
        g.pair();
        let bolt = find(&g, a, Hand, BOLT);
        let mountain = find(&g, a, Battlefield, "Mountain");
        g.act(staged(
            cast(bolt.0, Target::Player(b), RED),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        let spell = g.view(a).stack[0].object;
        assert_eq!(g.view(b).uncounterable_spells, [spell].into());
        assert!(g.view(b).uncounterable_players.is_empty());
        assert_trigger(&g.view(b).stack[1], b, spell);
        g.pair();
        assert_prompt(&g, b, spell);
        let bot = crate::choose_decision(
            g.game(),
            &mut GeneralistPolicy::new(&defs),
            &mut WorkBudget { remaining: 10000 },
        )
        .unwrap()
        .action;
        assert_eq!(bot, choice(false));
        g.act(choice(true));
        assert_eq!(g.view(a).revealed_cards, ["Preordain"]);
        assert_eq!(g.view(a).stack[0].object, spell);
        g.pair();
        assert_eq!(g.view(a).state.life[b.index()], 17);
        replay(&g);
    }
}

#[test]
fn alternative_payment_does_not_replace_the_printed_mana_value() {
    let defs = mtg_cards::turn_scenario_definitions();
    for b in SEATS {
        let a = b.opponent();
        let mut g = case(
            &defs,
            b,
            "alternative-cost",
            file!(),
            vec![
                object(BALANCE, b, Battlefield),
                object("Grizzly Bears", b, Library),
                object("Mountain", b, Battlefield),
                object(BOLT, b, Hand),
                object("Island", a, Battlefield),
                object(DAZE, a, Hand),
            ],
        );
        let bolt = find(&g, b, Hand, BOLT);
        let mountain = find(&g, b, Battlefield, "Mountain");
        g.act(staged(
            cast(bolt.0, Target::Player(a), RED),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        let spell = g.top(b);
        g.pass();
        let island = find(&g, a, Battlefield, "Island");
        g.act(Action::CastAlternative {
            spell: find(&g, a, Hand, DAZE),
            target: Target::Object(spell),
            alternative: AlternativePayment::ReturnLand { land: island },
        });
        let v = g.view(a);
        let daze = v.stack[1].object;
        assert_eq!(v.mana_values[&daze], 2);
        assert_trigger(&v.stack[2], b, daze);
        g.pair();
        assert_prompt(&g, b, daze);
        g.act(choice(true));
        assert_eq!(g.view(a).revealed_cards, ["Grizzly Bears"]);
        assert_eq!(g.top(b), spell);
        assert_ne!(find(&g, a, Hand, "Island"), island);
        assert_eq!(public(&g.view(a), DAZE, Graveyard), 1);
        g.pair();
        assert_eq!(g.view(a).state.life[a.index()], 17);
        replay(&g);
    }
}
