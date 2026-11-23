//! Frozen Snapcaster Mage through the ordinary Session decision contract.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const MAGE: &str = "Snapcaster Mage";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const ZERO: [u16; 6] = [0; 6];
const WINDOWS: &str = "fixtures/snapcaster-mage/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    card: Option<String>,
    permanent: Option<String>,
    response: Option<String>,
    #[serde(default)]
    opponent_turn: bool,
    #[serde(default)]
    cleanup: bool,
    #[serde(default)]
    payment: u16,
}

fn fixture<'a>(
    defs: &'a Definitions,
    a: Player,
    active: Player,
    name: &str,
    native: bool,
    extra: Vec<SetupObject>,
) -> Fixture<'a> {
    let mut objects = vec![object(MAGE, a, Hand)];
    objects.extend(vec![object("Island", a, Battlefield); 3]);
    objects.extend(vec![object("Mountain", a, Battlefield); 2]);
    objects.extend([
        object("Forest", a, Hand),
        object("Forest", a.opponent(), Hand),
    ]);
    for seat in SEATS {
        objects.extend(vec![object("Island", seat, Library); 3]);
    }
    objects.extend(extra);
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Snapcaster Mage v1".into(),
            file: if native { WINDOWS } else { file!() }.into(),
            method: format!("{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, card: &str, owner: Player, zone: Zone) -> Option<Id> {
    let view = g.view(owner);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|object| object.card == card && object.owner == owner && object.zone == zone)
        .map(|object| object.id)
}

fn id(g: &Fixture<'_>, card: &str, owner: Player, zone: Zone) -> Id {
    find(g, card, owner, zone).unwrap_or_else(|| panic!("missing {card} in {owner:?} {zone:?}"))
}

fn sources(g: &Fixture<'_>, a: Player, land: &str, mana: Mana, count: usize) -> Vec<ManaUse> {
    let uses: Vec<_> = g
        .view(a)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == land && o.zone == Battlefield && o.controller == a && !o.tapped)
        .take(count)
        .map(|o| use_mana(o.id.0, mana))
        .collect();
    assert_eq!(uses.len(), count);
    uses
}

fn fund(g: &mut Fixture<'_>, a: Player, action: Action, abilities: Vec<ManaUse>, cost: ManaCost) {
    assert_eq!(g.game().decision_actor(), Some(a));
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let revision = g.0.revision;
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: abilities.clone(),
    };
    let Prompt::ManaPayment(prompt) =
        g.0.query_for_payment(revision, a, query.clone(), true)
            .unwrap()
    else {
        panic!("expected staged mana payment");
    };
    assert_eq!(prompt.cost, cost);
    assert!(
        g.0.query_for_payment(revision, a.opponent(), query.clone(), true)
            .is_err()
    );
    assert!(g.0.query_for_payment(revision + 1, a, query, true).is_err());
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    g.reject(
        a,
        revision,
        staged(
            action.clone().with_mana_allocation(ZERO).unwrap(),
            abilities.clone(),
        ),
    );
    g.act(staged(action, abilities));
}

fn enter(g: &mut Fixture<'_>, a: Player) {
    if g.game().decision_actor() != Some(a) {
        g.pass();
    }
    let mage = id(g, MAGE, a, Hand);
    let Prompt::Priority(priority) = g.0.observe_for_payment(a, true).unwrap().prompt.unwrap()
    else {
        panic!("expected creature offer");
    };
    assert!(priority.creature_spells.contains(&mage));
    let action = Action::CastCreature {
        spell: mage,
        payment: TWO_BLUE,
    };
    g.reject(a.opponent(), g.0.revision, action.clone());
    let abilities = sources(g, a, "Island", Mana::Blue, 2);
    fund(
        g,
        a,
        action,
        abilities,
        ManaCost {
            generic: 1,
            required: BLUE,
            ..Default::default()
        },
    );
    let stack_id = g.top(a);
    assert_ne!(stack_id, mage);
    g.pair();
    let permanent = id(g, MAGE, a, Battlefield);
    assert_ne!(permanent, stack_id);
    let view = g.view(a);
    let info = &view.characteristics[&permanent];
    assert_eq!(info.colors, [Color::Blue].into());
    assert_eq!(info.types, [CardType::Creature].into());
    assert_eq!(info.subtypes, ["Human".into(), "Wizard".into()].into());
    assert!(info.abilities.contains("Flash"));
    assert_eq!(view.mana_values[&permanent], 2);
    assert!(
        view.creatures
            .iter()
            .any(|state| state.object == permanent && state.power == 2 && state.toughness == 1)
    );
}

fn choose(g: &mut Fixture<'_>, a: Player, target: Id, bot: bool) -> Vec<String> {
    let Prompt::TriggerTarget(prompt) = g.0.observe(a).unwrap().prompt.unwrap() else {
        panic!("expected Snapcaster trigger target");
    };
    assert_eq!(prompt.minimum, 1);
    assert!(
        matches!(&prompt.ability.kind, SpellKind::PendingTargetedTrigger {
        source_card, effect: Effect::GrantManaFlashback, ..
    } if source_card == MAGE)
    );
    assert!(g.view(a).mana_flashback.is_empty());
    let public = g.view(a).state.public_objects;
    let mut candidates: Vec<_> = prompt
        .targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("expected a graveyard card")
            };
            let card = public.iter().find(|o| o.id == *id).unwrap();
            assert_eq!((card.owner, card.zone), (a, Graveyard));
            card.card.clone()
        })
        .collect();
    candidates.sort();
    let choice = |target| Action::ChooseTriggerTarget {
        ability: prompt.ability.object,
        target,
    };
    let accepted = choice(Some(Target::Object(target)));
    let revision = g.0.revision;
    for invalid in [
        None,
        Some(Target::Player(a)),
        Some(Target::Object(id(g, "Forest", a, Hand))),
    ] {
        g.reject(a, revision, choice(invalid));
    }
    for card in public.iter().filter(|card| card.zone == Graveyard) {
        let target = Target::Object(card.id);
        if !prompt.targets.contains(&target) {
            g.reject(a, revision, choice(Some(target)));
        }
    }
    g.reject(a.opponent(), revision, accepted.clone());
    g.reject(a, revision - 1, accepted.clone());
    if bot {
        g.bot(&accepted);
    } else {
        g.act(accepted);
    }
    assert_eq!(g.top(a), prompt.ability.object);
    assert!(g.view(a).mana_flashback.is_empty());
    candidates
}

fn priority(g: &mut Fixture<'_>, a: Player) -> PriorityPrompt {
    if g.game().decision_actor() != Some(a) {
        g.pass();
    }
    let Prompt::Priority(prompt) = g.0.observe_for_payment(a, true).unwrap().prompt.unwrap() else {
        panic!("expected priority");
    };
    prompt
}

fn export(dir: &str, name: &str, value: &impl Serialize) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(
            PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec(value).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(g.game(), defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.mana_flashback, two.mana_flashback);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (viewer, other) in [(one, two), (two, one)] {
            for card in &other.state.own_hand {
                assert_no_private_id(viewer, card.id);
                assert!(!viewer.mana_values.contains_key(&card.id));
            }
            for id in &viewer.mana_flashback {
                assert!(
                    viewer
                        .state
                        .public_objects
                        .iter()
                        .any(|card| card.id == *id && card.zone == Graveyard)
                );
            }
        }
    }
    let decoded = serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    export("SNAPCASTER_RECORDINGS", &record.case.name, &record);
}

fn names(g: &Fixture<'_>, a: Player, zone: Zone) -> [Vec<String>; 2] {
    let view = g.view(a);
    [a, a.opponent()].map(|owner| {
        let mut names: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == zone && o.owner == owner)
            .map(|o| o.card.clone())
            .collect();
        names.sort();
        names
    })
}

fn next_turn(g: &mut Fixture<'_>, a: Player) {
    let turn = g.view(a).turn.unwrap().number;
    while g.view(a).turn.unwrap().number == turn {
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            Prompt::Turn(TurnPrompt::Blockers(_)) => {
                g.act(Action::DeclareBlockers { blocks: vec![] })
            }
            prompt => panic!("unexpected end of turn decision: {prompt:?}"),
        }
    }
}

fn window(defs: &Definitions, a: Player, w: &Window) {
    let b = a.opponent();
    let mut extra = vec![
        object("Grizzly Bears", a, Graveyard),
        object("Island", a, Graveyard),
        object("Spell Pierce", b, Graveyard),
    ];
    if let Some(card) = &w.card {
        extra.extend([object(card, a, Graveyard), object("Ponder", a, Graveyard)]);
    }
    if let Some(card) = &w.permanent {
        extra.push(object(card, b, Battlefield));
    }
    let response_spell = w
        .response
        .as_deref()
        .filter(|card| *card != "Tormod's Crypt");
    let response_cost = if response_spell == Some("Sink into Stupor") {
        3
    } else {
        2
    };
    if let Some(card) = response_spell {
        extra.push(object(card, b, Hand));
        extra.extend(vec![object("Island", b, Battlefield); response_cost]);
    } else if let Some(crypt) = &w.response {
        extra.push(object(crypt, b, Battlefield));
    }
    let active = if w.opponent_turn { b } else { a };
    let mut g = fixture(defs, a, active, &w.name, true, extra);
    let target = w.card.as_ref().map(|card| id(&g, card, a, Graveyard));
    enter(&mut g, a);
    let trigger_expected = target.is_some()
        && !matches!(
            w.permanent.as_deref(),
            Some("Doorkeeper Thrull" | "Silent Gravestone")
        );
    let (candidates, chosen) = if trigger_expected {
        let target = target.unwrap();
        let candidates = choose(&mut g, a, target, false);
        if w.response.as_deref() == Some("Tormod's Crypt") {
            g.pass();
            assert_eq!(g.game().decision_actor(), Some(b));
            let source = id(&g, "Tormod's Crypt", b, Battlefield);
            g.act(Action::ActivateArtifact { source, target: a });
            g.pair();
            assert_eq!(names(&g, a, Graveyard)[0], Vec::<String>::new());
            assert_ne!(id(&g, BOLT, a, Exile), target);
        }
        g.pair();
        (candidates, w.card.as_deref())
    } else {
        assert!(g.view(a).stack.is_empty());
        assert_eq!(g.game().decision_actor(), Some(active));
        (vec![], None)
    };
    let grant_expected = trigger_expected && w.response.as_deref() != Some("Tormod's Crypt");
    assert_eq!(
        g.view(a).mana_flashback.iter().copied().collect::<Vec<_>>(),
        target
            .filter(|_| grant_expected)
            .into_iter()
            .collect::<Vec<_>>()
    );
    let prompt = priority(&mut g, a);
    let offer = target
        .is_some_and(|id| prompt.spells.contains(&id) || prompt.untargeted_spells.contains(&id));
    assert_eq!(offer, w.cleanup || w.payment > 0);
    let mut cast_state = Value::Null;
    if w.payment > 0 {
        let target = target.unwrap();
        let mut abilities = sources(&g, a, "Mountain", Mana::Red, 1);
        let mut paid = RED;
        if w.payment == 2 {
            abilities.extend(sources(&g, a, "Island", Mana::Blue, 1));
            paid[Mana::Blue.index()] = 1;
        }
        let cast = cast(target.0, Target::Player(b), paid);
        g.reject(a, g.0.revision, cast.clone());
        fund(
            &mut g,
            a,
            cast,
            abilities,
            ManaCost {
                generic: w.payment - 1,
                required: RED,
                ..Default::default()
            },
        );
        let on_stack = g.top(a);
        assert_ne!(target, on_stack);
        assert!(g.view(a).mana_flashback.is_empty());
        let value = g.view(a).mana_values[&on_stack];
        assert_eq!(value, 1);
        cast_state = json!({"mana_paid": w.payment, "mana_value": value});
        if let Some(card) = response_spell {
            g.pass();
            let answer = id(&g, card, b, Hand);
            let abilities = sources(&g, b, "Island", Mana::Blue, response_cost);
            let mut response_mana = ZERO;
            response_mana[Mana::Blue.index()] = response_cost.try_into().unwrap();
            g.act(staged(
                super::cast(answer.0, Target::Object(on_stack), response_mana),
                abilities,
            ));
        }
        g.pair();
        assert_ne!(id(&g, BOLT, a, Exile), on_stack);
        assert_eq!(
            g.view(a).state.life[b.index()],
            if w.response.is_some() { 20 } else { 17 }
        );
        assert!(g.game().cast_prompt_for_payment(a, target, true).is_err());
    }
    let life = g.view(a).state.life;
    let mut projection = json!({
        "target_candidates": candidates, "chosen": chosen, "offer": offer, "flashback_cast": cast_state,
        "life": [life[a.index()], life[b.index()]], "graveyards": names(&g, a, Graveyard), "exile": names(&g, a, Exile),
    });
    if w.cleanup {
        next_turn(&mut g, a);
        let prompt = priority(&mut g, a);
        let target = target.unwrap();
        let can_cast = prompt.spells.contains(&target);
        assert!(!can_cast);
        assert!(g.view(a).mana_flashback.is_empty());
        assert_eq!(id(&g, BOLT, a, Graveyard), target);
        g.reject(a, g.0.revision, cast(target.0, Target::Player(b), RED));
        projection["after_cleanup_offer"] = json!(can_cast);
    }
    replay(&g);
    export(
        "SNAPCASTER_PROJECTIONS",
        &format!("{}-{a:?}", w.name),
        &projection,
    );
}

#[test]
fn paired_native_windows() {
    let rows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/snapcaster-mage/windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        for w in &rows {
            window(&defs, a, w);
        }
    }
}

#[test]
fn priority_bot_casts_from_graveyard_after_the_source_is_removed() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            b,
            "rust-bot-source-removed",
            false,
            vec![
                object(BOLT, a, Graveyard),
                object(BOLT, b, Hand),
                object(BOLT, b, Hand),
                object("Mountain", b, Battlefield),
                object("Mountain", b, Battlefield),
            ],
        );
        let grave = id(&g, BOLT, a, Graveyard);
        let original = id(&g, BOLT, b, Hand);
        let opponent_mana = sources(&g, b, "Mountain", Mana::Red, 1);
        g.act(staged(
            cast(original.0, Target::Player(a), RED),
            opponent_mana,
        ));
        // Flash both while a spell is on the stack and during an opponent's turn.
        enter(&mut g, a);
        choose(&mut g, a, grave, true);
        let mage = id(&g, MAGE, a, Battlefield);
        priority(&mut g, b);
        let removal = id(&g, BOLT, b, Hand);
        let opponent_mana = sources(&g, b, "Mountain", Mana::Red, 1);
        g.act(staged(
            cast(removal.0, Target::Object(mage), RED),
            opponent_mana,
        ));
        g.pair();
        assert!(find(&g, MAGE, a, Graveyard).is_some());
        g.pair();
        assert!(g.view(a).mana_flashback.contains(&grave));
        g.pair(); // The opponent's Bolt resolves.
        assert_eq!(g.view(a).state.life[a.index()], 17);
        // The flashback grant survives after the source is gone.
        priority(&mut g, a);
        let use_red = sources(&g, a, "Mountain", Mana::Red, 1);
        tap(&mut g, use_red[0].source.0, Mana::Red);
        g.bot(&cast(grave.0, Target::Player(b), RED));
        g.pair();
        assert!(find(&g, BOLT, a, Exile).is_some());
        assert!(find(&g, MAGE, a, Graveyard).is_some());
        replay(&g);
    }
}

#[test]
fn alternative_costs_and_missing_costs() {
    let defs = mtg_cards::turn_scenario_definitions();
    let no_cost_defs = mtg_cards::negation_pitch_color_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            a,
            "rust-no-alternative-stacking",
            false,
            vec![
                object(WILL, a, Graveyard),
                object("Preordain", a, Hand),
                object(BOLT, b, Hand),
                object("Mountain", b, Battlefield),
            ],
        );
        let will = id(&g, WILL, a, Graveyard);
        enter(&mut g, a);
        choose(&mut g, a, will, false);
        g.pair();
        g.pass();
        let bolt = id(&g, BOLT, b, Hand);
        let abilities = sources(&g, b, "Mountain", Mana::Red, 1);
        g.act(staged(cast(bolt.0, Target::Player(a), RED), abilities));
        g.pass();
        let mut view = g.view(a);
        let on_stack = view.stack.pop().unwrap().object;
        let offered = g.query_cast(a, will);
        assert_eq!((offered.cost.generic, offered.cost.required), (3, TWO_BLUE));
        assert!(offered.alternative.is_none());
        let pitch_card = id(&g, "Preordain", a, Hand);
        g.reject(
            a,
            g.0.revision,
            alternative(will.0, on_stack, pitch(pitch_card.0)),
        );
        g.pair();
        assert_eq!(id(&g, WILL, a, Graveyard), will);
        replay(&g);

        let mut g = fixture(
            &no_cost_defs,
            a,
            a,
            "rust-missing-mana-cost",
            false,
            vec![object("Ancestral Vision", a, Graveyard)],
        );
        let vision = id(&g, "Ancestral Vision", a, Graveyard);
        enter(&mut g, a);
        assert_eq!(choose(&mut g, a, vision, false), ["Ancestral Vision"]);
        g.pair();
        assert!(g.view(a).mana_flashback.contains(&vision));
        assert!(!priority(&mut g, a).untargeted_spells.contains(&vision));
        g.reject(
            a,
            g.0.revision,
            Action::CastSpell {
                spell: vision,
                payment: ZERO,
            },
        );
        replay(&g);
    }
}

#[test]
fn flashback_prices_split_halves_and_variable_costs_before_payment() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for (name, card) in [
            ("rust-split-flashback", "Rough // Tumble"),
            ("rust-x-flashback", "Meltdown"),
        ] {
            let mut g = fixture(
                &defs,
                a,
                a,
                name,
                false,
                vec![
                    object(card, a, Graveyard),
                    object("Lotus Petal", b, Battlefield),
                ],
            );
            let spell = id(&g, card, a, Graveyard);
            enter(&mut g, a);
            choose(&mut g, a, spell, false);
            g.pair();
            let offered = priority(&mut g, a);
            let paid = [0, 1, 0, 1, 0, 0];
            let action = if card == "Meltdown" {
                assert!(offered.untargeted_spells.contains(&spell));
                Action::CastSpellWithX {
                    spell,
                    x: 1,
                    payment: paid,
                }
            } else {
                assert!(offered.split_spells.contains(&spell));
                let prompt = g.game().split_prompt_for_payment(a, spell, true).unwrap();
                assert_eq!(
                    prompt
                        .halves
                        .iter()
                        .map(|half| (half.name.as_str(), half.cost.generic))
                        .collect::<Vec<_>>(),
                    [("Rough", 1), ("Tumble", 5)]
                );
                Action::CastSplit {
                    spell,
                    half: "Rough".into(),
                    payment: paid,
                }
            };
            let mut abilities = sources(&g, a, "Island", Mana::Blue, 1);
            abilities.extend(sources(&g, a, "Mountain", Mana::Red, 1));
            fund(
                &mut g,
                a,
                action,
                abilities,
                ManaCost {
                    generic: 1,
                    required: RED,
                    ..Default::default()
                },
            );
            assert_eq!(g.view(a).mana_values[&g.top(a)], 2);
            g.pair();
            assert!(find(&g, card, a, Exile).is_some());
            if card == "Meltdown" {
                assert!(find(&g, "Lotus Petal", b, Graveyard).is_some());
                assert!(find(&g, MAGE, a, Battlefield).is_some());
            } else {
                assert!(find(&g, MAGE, a, Graveyard).is_some());
            }
            replay(&g);
        }
    }
}

#[test]
fn granted_and_printed_cabal_therapy_costs_are_independent() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for (name, sacrifice) in [
            ("rust-therapy-mana", false),
            ("rust-therapy-sacrifice", true),
        ] {
            let mut g = fixture(
                &defs,
                a,
                a,
                name,
                false,
                vec![
                    object("Cabal Therapy", a, Graveyard),
                    object("Swamp", a, Battlefield),
                ],
            );
            let spell = id(&g, "Cabal Therapy", a, Graveyard);
            enter(&mut g, a);
            choose(&mut g, a, spell, false);
            g.pair();
            let mage = id(&g, MAGE, a, Battlefield);
            assert_eq!(
                g.query_cast(a, spell).alternative,
                Some(AlternativePrompt::FlashbackSacrificeCreature {
                    required: false,
                    candidates: vec![mage],
                })
            );
            if sacrifice {
                g.act(Action::CastAlternative {
                    spell,
                    target: Target::Player(b),
                    alternative: AlternativePayment::FlashbackSacrificeCreature { creature: mage },
                });
                assert!(find(&g, MAGE, a, Graveyard).is_some());
            } else {
                let abilities = sources(&g, a, "Swamp", Mana::Black, 1);
                fund(
                    &mut g,
                    a,
                    cast(spell.0, Target::Player(b), BLACK),
                    abilities,
                    ManaCost {
                        required: BLACK,
                        ..Default::default()
                    },
                );
                assert_eq!(id(&g, MAGE, a, Battlefield), mage);
            }
            g.pair();
            g.act(Action::Resolve {
                choice: ResolutionChoice::NameCard {
                    name: "Ponder".into(),
                },
            });
            assert!(find(&g, "Cabal Therapy", a, Exile).is_some());
            replay(&g);
        }
    }
}

#[test]
fn hybrid_symbols_and_optional_additional_costs_work_with_flashback() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let gust = "Fracturing Gust";
        let mut extra = vec![
            object(gust, a, Graveyard),
            object("Darksteel Gargoyle", b, Battlefield),
            object("Ornithopter", b, Battlefield),
        ];
        extra.extend(vec![object("Forest", a, Battlefield); 5]);
        let mut g = fixture(&defs, a, a, "rust-hybrid-flashback", false, extra);
        let card = id(&g, gust, a, Graveyard);
        enter(&mut g, a);
        choose(&mut g, a, card, false);
        g.pair();
        let pay = sources(&g, a, "Forest", Mana::Green, 5);
        fund(
            &mut g,
            a,
            Action::CastSpell {
                spell: card,
                payment: [0, 0, 0, 0, 5, 0],
            },
            pay,
            defs[gust].mana_cost().unwrap().clone(),
        );
        g.pair();
        assert_eq!(g.view(a).state.life[a.index()], 22);
        assert!(find(&g, "Ornithopter", b, Graveyard).is_some());
        assert!(find(&g, "Darksteel Gargoyle", b, Battlefield).is_some());
        assert!(find(&g, gust, a, Exile).is_some());
        replay(&g);

        let thirst = "Bloodchief's Thirst";
        let mut extra = vec![
            object(thirst, a, Graveyard),
            object("Grizzly Bears", b, Battlefield),
        ];
        extra.extend(vec![object("Swamp", a, Battlefield); 4]);
        let mut g = fixture(&defs, a, a, "rust-kicked-flashback", false, extra);
        let spell = id(&g, thirst, a, Graveyard);
        enter(&mut g, a);
        choose(&mut g, a, spell, false);
        g.pair();
        let target = Target::Object(id(&g, "Grizzly Bears", b, Battlefield));
        let kicker = g.query_cast(a, spell).kicker.unwrap();
        assert!(kicker.targets.contains(&target));
        assert_eq!(
            (kicker.total_cost.generic, kicker.total_cost.required),
            (2, [0, 0, 2, 0, 0, 0])
        );
        let pay = sources(&g, a, "Swamp", Mana::Black, 4);
        fund(
            &mut g,
            a,
            Action::CastKicked {
                spell,
                target,
                payment: [0, 0, 4, 0, 0, 0],
            },
            pay,
            kicker.total_cost,
        );
        assert!(matches!(
            g.view(a).stack.last().unwrap().cost_choice,
            Some(CastCostChoice::Kicked { .. })
        ));
        g.pair();
        assert!(find(&g, "Grizzly Bears", b, Graveyard).is_some());
        assert!(find(&g, thirst, a, Exile).is_some());
        replay(&g);
    }
}
