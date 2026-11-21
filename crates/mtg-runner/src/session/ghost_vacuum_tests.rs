//! Frozen Ghost Vacuum through Session decisions and role-relative native comparisons.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};

const VACUUM: &str = "Ghost Vacuum";
const THOPTER: &str = "Ornithopter";
const DELVER: &str = "Delver of Secrets";
const CRYPT: &str = "Tormod's Crypt";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const SIX_BLUE: [u16; 6] = [0, 6, 0, 0, 0, 0];
const WINDOWS: &str = "fixtures/ghost-vacuum/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    exiles: Vec<Exile>,
    return_turn: Option<u32>,
    recast_turn: Option<u32>,
    response: Option<String>,
    #[serde(default)]
    cage: bool,
    returned: Vec<String>,
}

#[derive(Deserialize)]
struct Exile {
    turn: u32,
    target: String,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    a: Player,
    mut cards: Vec<SetupObject>,
) -> Fixture<'a> {
    let b = a.opponent();
    cards.extend([object("Mountain", b, Hand), object("Counterspell", a, Hand)]);
    for _ in 0..4 {
        cards.extend([object("Mountain", a, Library), object("Forest", b, Library)]);
    }
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        cards,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Ghost Vacuum windows v1".into(),
            file: WINDOWS.into(),
            method: format!("{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, card: &str, owner: Player, zone: Zone) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.card == card && o.owner == owner && o.zone == zone)
        .unwrap_or_else(|| panic!("missing {card} owned by {owner:?} in {zone:?}"))
        .id
}

fn public(view: &View, id: Id) -> &PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|o| o.id == id)
        .unwrap()
}

fn role(a: Player, p: Player) -> &'static str {
    if a == p { "activator" } else { "opponent" }
}

fn funds(view: &View, land: &str, mana: Mana, count: usize) -> Vec<ManaUse> {
    let sources: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.controller == view.state.actor && o.zone == Battlefield && o.card == land && !o.tapped
        })
        .take(count)
        .map(|o| use_mana(o.id.0, mana))
        .collect();
    assert_eq!(sources.len(), count);
    sources
}

fn turn_main(g: &mut Fixture<'_>, number: u32) {
    for _ in 0..256 {
        let actor = g.game().decision_actor().unwrap();
        let frame = g.0.observe(actor).unwrap();
        let turn = frame.game.as_ref().unwrap().turn.as_ref().unwrap();
        assert!(turn.number <= number);
        match frame.prompt {
            Some(Prompt::Priority(_))
                if turn.number == number && turn.step == Step::PrecombatMain =>
            {
                return;
            }
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            _ => {
                let decision = crate::choose_decision(
                    g.game(),
                    &mut GeneralistPolicy::new(g.0.definitions),
                    &mut WorkBudget { remaining: 10_000 },
                )
                .unwrap();
                g.act(decision.action);
            }
        }
    }
    panic!("main phase {number} not reached");
}

fn get_priority(g: &mut Fixture<'_>, a: Player) {
    if g.game().decision_actor() != Some(a) {
        g.pass();
    }
    assert_eq!(g.game().decision_actor(), Some(a));
}

fn targeted(
    g: &mut Fixture<'_>,
    actor: Player,
    card: &str,
    target: Target,
    payment: [u16; 6],
    uses: Vec<ManaUse>,
) {
    let spell = find(&g.view(actor), card, actor, Hand);
    assert!(g.query_cast(actor, spell).targets.contains(&target));
    g.act(staged(cast(spell.0, target, payment), uses));
    g.pair();
}

fn return_action(source: Id, payment: [u16; 6]) -> Action {
    Action::ActivateArtifactReturn { source, payment }
}

fn return_prompt(g: &Fixture<'_>, a: Player, source: Id) -> ArtifactReturnPrompt {
    let Prompt::ArtifactReturn(p) =
        g.0.query_for_payment(g.0.revision, a, Query::ArtifactReturn(source), true)
            .unwrap()
    else {
        panic!("expected a return activation prompt");
    };
    p
}

fn exile_prompt(g: &Fixture<'_>, a: Player, source: Id) -> Vec<Id> {
    let Prompt::ArtifactActivation(prompt) =
        g.0.query(g.0.revision, a, Query::ArtifactActivation(source))
            .unwrap()
    else {
        panic!("expected a graveyard target prompt");
    };
    assert!(prompt.targets.is_empty());
    prompt.graveyard_targets.unwrap()
}

fn export(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            bytes,
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|a| g.view(a))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for card in &other.state.own_hand {
                assert!(!own.characteristics.contains_key(&card.id));
                assert!(!own.state.own_hand.iter().any(|o| o.id == card.id));
            }
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    let checked = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&checked, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), checked);
    let mut altered = checked;
    if let Some(exile) = altered
        .case
        .decisions
        .iter_mut()
        .find(|d| matches!(d.action, Action::ActivateArtifactExile { .. }))
    {
        if let Action::ActivateArtifactExile { card, .. } = &mut exile.action {
            *card = Id(u64::MAX);
        }
        assert!(rules::verify(&altered, defs).is_err());
    }
    export("GHOST_VACUUM_RECORDINGS", &record.case.name, &bytes);
}

fn zones(view: &View, a: Player, zone: Zone) -> [Vec<&str>; 2] {
    [a, a.opponent()].map(|owner| {
        let mut names: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == zone && o.owner == owner)
            .map(|o| o.card.as_str())
            .collect();
        names.sort_unstable();
        names
    })
}

fn projection(view: &View, a: Player, expected: &[String]) -> Value {
    let mut returned: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.zone == Battlefield
                && view.characteristics[&o.id]
                    .types
                    .contains(&CardType::Creature)
        })
        .collect();
    returned.sort_by_key(|o| &o.card);
    assert_eq!(
        returned.iter().map(|o| &o.card).collect::<Vec<_>>(),
        expected.iter().collect::<Vec<_>>()
    );
    let returned: Vec<_> = returned
        .into_iter()
        .map(|o| {
            let c = &view.characteristics[&o.id];
            let counter = o
                .counters
                .get(&CounterKind::Flying)
                .copied()
                .unwrap_or_default();
            assert_eq!(o.controller, a);
            assert!(!o.token && !o.tapped && o.exiled_with.is_none());
            assert_eq!(c.stats, Some((1, 1)));
            assert!(c.abilities.contains("Flying") && c.abilities.contains("printed"));
            assert_eq!(counter, 1);
            if o.card == THOPTER {
                assert_eq!(c.subtypes, ["Spirit".into(), "Thopter".into()].into());
                assert!(c.types.contains(&CardType::Artifact));
            } else if o.card == DELVER {
                assert_eq!(
                    c.subtypes,
                    ["Human".into(), "Spirit".into(), "Wizard".into()].into()
                );
                assert_eq!(c.colors, [Color::Blue].into());
            }
            json!({
                "card": o.card,
                "owner": role(a, o.owner),
                "controller": role(a, o.controller),
                "tapped": o.tapped,
                "artifact": c.types.contains(&CardType::Artifact),
                "stats": c.stats,
                "subtypes": c.subtypes,
                "flying": c.abilities.contains("Flying"),
                "flying_counters": counter,
            })
        })
        .collect();
    assert!(view.stack.is_empty());
    json!({
        "returned": returned,
        "graveyard": zones(view, a, Graveyard),
        "exile": zones(view, a, Zone::Exile),
        "stack_size": view.stack.len(),
    })
}

fn paired(defs: &Definitions, w: &Window, a: Player) {
    let b = a.opponent();
    let mut cards = vec![
        object(VACUUM, a, Battlefield),
        object(DELVER, a, Graveyard),
        object(THOPTER, b, Graveyard),
        object("Ponder", b, Graveyard),
        object("Island", b, Battlefield),
        object("Plains", b, Battlefield),
        object("Plains", b, Battlefield),
    ];
    cards.extend(std::iter::repeat_n(
        object("Island", a, Battlefield),
        if w.recast_turn.is_some() { 7 } else { 6 },
    ));
    if w.cage {
        cards.push(object("Grafdigger's Cage", b, Battlefield));
    }
    match w.response.as_deref() {
        Some("crypt") => cards.push(object(CRYPT, b, Battlefield)),
        Some("destroy") => cards.push(object("Disenchant", b, Hand)),
        Some("bounce") => cards.push(object("Boomerang Basics", b, Hand)),
        Some("stifle") => cards.push(object("Stifle", b, Hand)),
        None => {}
        other => panic!("unexpected response {other:?}"),
    }
    let mut g = fixture(defs, &w.name, a, cards);
    let mut source = find(&g.view(a), VACUUM, a, Battlefield);
    let first_source = source;
    let mut exiles = Vec::new();
    for (index, exile) in w.exiles.iter().enumerate() {
        turn_main(&mut g, exile.turn);
        get_priority(&mut g, a);
        if w.recast_turn == Some(exile.turn) {
            let view = g.view(a);
            let spell = find(&view, VACUUM, a, Hand);
            assert!(g.0.query(g.0.revision, b, Query::SpellCast(spell)).is_err());
            g.act(staged(
                Action::CastSpell {
                    spell,
                    payment: BLUE,
                },
                funds(&view, "Island", Mana::Blue, 1),
            ));
            g.pair();
            source = find(&g.view(a), VACUUM, a, Battlefield);
            assert_ne!(source, first_source);
        }
        let owner = if exile.target == DELVER { a } else { b };
        let view = g.view(a);
        let target = find(&view, &exile.target, owner, Graveyard);
        let legal = exile_prompt(&g, a, source);
        assert!(legal.contains(&target));
        assert!(legal.iter().all(|&id| public(&view, id).zone == Graveyard));
        let revision = g.0.revision;
        assert!(
            g.0.query(revision, b, Query::ArtifactActivation(source))
                .is_err()
        );
        let hidden = find(&g.view(b), "Mountain", b, Hand);
        let absent = Id(u64::MAX);
        for query in [Query::ArtifactActivation, Query::ArtifactReturn] {
            assert_eq!(
                g.0.query(revision, a, query(hidden)).unwrap_err(),
                g.0.query(revision, a, query(absent)).unwrap_err()
            );
        }
        let illegal = find(&view, "Counterspell", a, Hand);
        g.reject(
            a,
            revision,
            Action::ActivateArtifactExile {
                source,
                card: illegal,
            },
        );
        if exile.turn == 2 {
            assert!(
                g.0.query_for_payment(revision, a, Query::ArtifactReturn(source), true)
                    .is_err()
            );
            g.reject(a, revision, return_action(source, SIX_BLUE));
        }
        let action = Action::ActivateArtifactExile {
            source,
            card: target,
        };
        g.act(action.clone());
        g.reject(a, revision, action);
        let view = g.view(a);
        let [ability] = view.stack.as_slice() else {
            panic!("expected one exile activation");
        };
        assert_ne!(ability.object, source);
        assert_eq!(ability.controller, a);
        let SpellKind::TargetedAbility {
            source: origin,
            target: chosen,
            effect: Effect::ExileLinkedGraveyardCard { link },
            ..
        } = &ability.kind
        else {
            panic!("expected a linked exile stack ability");
        };
        assert_eq!(
            (*origin, link.source, *chosen),
            (source, source, Target::Object(target))
        );
        assert!(public(&view, source).tapped);
        assert_eq!(public(&view, target).zone, Graveyard);
        exiles.push(json!({
            "target": exile.target, "owner": role(a, owner), "turn": view.turn.as_ref().unwrap().number,
            "source_tapped": public(&view, source).tapped, "stack_size": view.stack.len(),
        }));
        if index == 0 {
            if w.response.as_deref() == Some("crypt") {
                let crypt = find(&g.view(b), CRYPT, b, Battlefield);
                get_priority(&mut g, b);
                g.act(Action::ActivateArtifact {
                    source: crypt,
                    target: b,
                });
                g.pair();
            } else if w.response.as_deref() == Some("destroy") {
                get_priority(&mut g, b);
                let lands = funds(&g.view(b), "Plains", Mana::White, 2);
                targeted(
                    &mut g,
                    b,
                    "Disenchant",
                    Target::Object(source),
                    [2, 0, 0, 0, 0, 0],
                    lands,
                );
            }
        }
        g.pair();
        let view = g.view(a);
        assert!(view.stack.is_empty());
        let fresh = find(&view, &exile.target, owner, Zone::Exile);
        assert_ne!(fresh, target);
        let expected = (w.response.as_deref() != Some("crypt")).then_some(*link);
        assert_eq!(public(&view, fresh).exiled_with, expected);
        if index == 0 && w.response.as_deref() == Some("bounce") {
            turn_main(&mut g, 2);
            get_priority(&mut g, b);
            let lands = funds(&g.view(b), "Island", Mana::Blue, 1);
            targeted(
                &mut g,
                b,
                "Boomerang Basics",
                Target::Object(source),
                BLUE,
                lands,
            );
            assert_ne!(find(&g.view(a), VACUUM, a, Hand), source);
        }
    }
    let mut activation = Value::Null;
    if let Some(turn) = w.return_turn {
        turn_main(&mut g, turn);
        let view = g.view(a);
        let p = return_prompt(&g, a, source);
        assert_eq!(
            p.cost,
            ManaCost {
                generic: 6,
                ..Default::default()
            }
        );
        let cards: Vec<_> = p.creatures.iter().map(|&id| public(&view, id)).collect();
        assert!(
            cards.iter().all(|o| o.zone == Zone::Exile
                && o.exiled_with.is_some_and(|link| link.source == source))
        );
        assert_eq!(
            cards.len(),
            if w.response.as_deref() == Some("stifle") {
                1
            } else {
                w.returned.len()
            }
        );
        let uses = funds(&view, "Island", Mana::Blue, 6);
        g.reject(
            a,
            g.0.revision,
            staged(return_action(source, SIX_BLUE), uses[..5].to_vec()),
        );
        g.reject(a, g.0.revision, return_action(source, SIX_BLUE));
        let action = return_action(source, [0; 6]);
        let Prompt::ManaPayment(p) =
            g.0.query(
                g.0.revision,
                a,
                Query::ManaPayment {
                    action: Box::new(action),
                    abilities: uses.clone(),
                },
            )
            .unwrap()
        else {
            panic!("expected staged mana selection");
        };
        assert_eq!(p.cost.generic, 6);
        assert_eq!(p.available, SIX_BLUE);
        assert_eq!(g.view(a), view);
        g.act(staged(return_action(source, SIX_BLUE), uses));
        let view = g.view(a);
        let [ability] = view.stack.as_slice() else {
            panic!("expected one return activation");
        };
        let SpellKind::Ability {
            source: origin,
            instructions,
            ..
        } = &ability.kind
        else {
            panic!("return must be a targetless ability");
        };
        assert_eq!(*origin, source);
        assert!(
            matches!(&instructions[..], [Instruction::ReturnLinkedCreatures { link, .. }] if link.source == source)
        );
        let sacrificed = find(&view, VACUUM, a, Graveyard);
        assert_ne!(sacrificed, source);
        assert_eq!(view.mana[a.index()], [0; 6]);
        activation = json!({
            "turn": view.turn.as_ref().unwrap().number, "mana_paid": 6, "lands_tapped":
                view.state.public_objects.iter().filter(|o| o.zone == Battlefield && o.controller == a && o.card == "Island" && o.tapped).count(),
            "targets": 0, "source_in_graveyard": public(&view, sacrificed).zone == Graveyard,
            "stack_size": view.stack.len(),
        });
        if w.response.as_deref() == Some("stifle") {
            get_priority(&mut g, b);
            let lands = funds(&g.view(b), "Island", Mana::Blue, 1);
            targeted(
                &mut g,
                b,
                "Stifle",
                Target::Object(ability.object),
                BLUE,
                lands,
            );
        } else {
            g.pair();
        }
    }
    let trace = json!({
        "exiles": exiles, "return_activation": activation,
        "final": projection(&g.view(a), a, &w.returned),
    });
    export(
        "GHOST_VACUUM_PROJECTIONS",
        &format!("{}-{a:?}", w.name),
        &serde_json::to_vec(&trace).unwrap(),
    );
    replay(&g);
}

#[test]
fn ghost_vacuum_paired_native_windows() {
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/ghost-vacuum/windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for w in &windows {
        for a in SEATS {
            paired(&defs, w, a);
        }
    }
}

#[test]
fn ghost_vacuum_bot_casts_then_exiles_and_funds_return() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut cards = vec![
            object(VACUUM, a, Hand),
            object(THOPTER, b, Graveyard),
            object("Ponder", b, Graveyard),
        ];
        cards.extend(std::iter::repeat_n(object("Island", a, Battlefield), 6));
        let mut g = fixture(&defs, "bot-activations", a, cards);
        let view = g.view(a);
        let spell = find(&view, VACUUM, a, Hand);
        g.bot(&staged(
            Action::CastSpell {
                spell,
                payment: BLUE,
            },
            funds(&view, "Island", Mana::Blue, 1),
        ));
        g.pair();
        let view = g.view(a);
        let source = find(&view, VACUUM, a, Battlefield);
        let card = find(&view, THOPTER, b, Graveyard);
        g.bot(&Action::ActivateArtifactExile { source, card });
        g.pair();
        assert!(
            g.0.query_for_payment(g.0.revision, a, Query::ArtifactReturn(source), true)
                .is_err()
        );
        turn_main(&mut g, 3);
        let view = g.view(a);
        // A second legal graveyard target is available when the bot decides to
        // reserve the tap for the return. It stages six mana abilities.
        assert_eq!(
            exile_prompt(&g, a, source),
            [find(&view, "Ponder", b, Graveyard)]
        );
        g.bot(&staged(
            return_action(source, SIX_BLUE),
            funds(&view, "Island", Mana::Blue, 6),
        ));
        g.pair();
        projection(&g.view(a), a, &[THOPTER.into()]);
        replay(&g);
    }
}

#[test]
fn ghost_vacuum_control_change_preserves_link_and_uses_ability_controller() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut cards = vec![
            object(VACUUM, a, Battlefield),
            object(DELVER, a, Graveyard),
            object("Invoke the Winds", b, Hand),
        ];
        cards.extend(std::iter::repeat_n(object("Island", b, Battlefield), 11));
        let mut g = fixture(&defs, "stolen-source", a, cards);
        let view = g.view(a);
        let source = find(&view, VACUUM, a, Battlefield);
        let card = find(&view, DELVER, a, Graveyard);
        g.act(Action::ActivateArtifactExile { source, card });
        g.pair();
        turn_main(&mut g, 2);
        let uses = funds(&g.view(b), "Island", Mana::Blue, 5);
        targeted(
            &mut g,
            b,
            "Invoke the Winds",
            Target::Object(source),
            [0, 5, 0, 0, 0, 0],
            uses,
        );
        let view = g.view(b);
        assert_eq!(public(&view, source).controller, b);
        assert_eq!(
            return_prompt(&g, b, source).creatures,
            [find(&view, DELVER, a, Zone::Exile)]
        );
        g.act(staged(
            return_action(source, SIX_BLUE),
            funds(&view, "Island", Mana::Blue, 6),
        ));
        g.pair();
        let view = g.view(b);
        assert_eq!(public(&view, find(&view, VACUUM, a, Graveyard)).owner, a);
        projection(&view, b, &[DELVER.into()]);
        replay(&g);
    }
}

#[test]
fn ghost_vacuum_batch_uses_entry_choices_counters_and_triggers() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut cards = vec![
            object(VACUUM, a, Battlefield),
            object("Gluttonous Slime", b, Graveyard),
            object("Orcish Bowmasters", b, Graveyard),
            object("Grizzly Bears", a, Battlefield),
        ];
        cards.extend(std::iter::repeat_n(object("Island", a, Battlefield), 6));
        let mut g = fixture(&defs, "devour-and-entry-trigger", a, cards);
        let source = find(&g.view(a), VACUUM, a, Battlefield);
        for (turn, name) in [(1, "Gluttonous Slime"), (3, "Orcish Bowmasters")] {
            turn_main(&mut g, turn);
            let card = find(&g.view(a), name, b, Graveyard);
            g.act(Action::ActivateArtifactExile { source, card });
            g.pair();
        }
        turn_main(&mut g, 5);
        let view = g.view(a);
        let bears = find(&view, "Grizzly Bears", a, Battlefield);
        let bowmasters = find(&view, "Orcish Bowmasters", b, Zone::Exile);
        g.act(staged(
            return_action(source, SIX_BLUE),
            funds(&view, "Island", Mana::Blue, 6),
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::Devour(devour))) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected a Devour choice at entry");
        };
        assert_eq!(devour.candidates, [bears]);
        let sacrifice = |creatures| Action::Resolve {
            choice: ResolutionChoice::Devour { creatures },
        };
        g.reject(a, g.0.revision, sacrifice(vec![bowmasters]));
        g.act(sacrifice(vec![bears]));
        let view = g.view(a);
        let slime = find(&view, "Gluttonous Slime", b, Battlefield);
        let new_bowmasters = find(&view, "Orcish Bowmasters", b, Battlefield);
        assert_ne!(new_bowmasters, bowmasters);
        assert_eq!(view.characteristics[&slime].stats, Some((2, 2)));
        assert_eq!(view.characteristics[&new_bowmasters].stats, Some((1, 1)));
        assert_eq!(
            public(&view, slime).counters,
            [(CounterKind::PlusOnePlusOne, 1), (CounterKind::Flying, 1)].into()
        );
        assert_eq!(
            public(&view, new_bowmasters).counters,
            [(CounterKind::Flying, 1)].into()
        );
        assert!(view.characteristics[&slime].subtypes.contains("Spirit"));
        assert!(
            view.characteristics[&new_bowmasters]
                .abilities
                .contains("Flying")
        );
        let Some(Prompt::TriggerTarget(trigger)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected Bowmasters's printed entry ability");
        };
        assert!(
            matches!(trigger.ability.kind, SpellKind::PendingTargetedTrigger { source, .. } if source == new_bowmasters)
        );
        g.act(Action::ChooseTriggerTarget {
            ability: trigger.ability.object,
            target: Some(Target::Player(b)),
        });
        g.pair();
        assert_eq!(g.view(a).state.life[b.index()], 19);
        replay(&g);
    }
}
