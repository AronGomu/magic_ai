//! Mockingbird through the public Session and both observers of rules replay.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};

const BIRD: &str = "Mockingbird";
const THOPTER: &str = "Ornithopter";
const DELVER: &str = "Delver of Secrets";
const SUPPLIER: &str = "Stitcher's Supplier";
const VOIDWALKER: &str = "Dauthi Voidwalker";
const SPHERE: &str = "Sphere of Resistance";
const MEDALLION: &str = "Sapphire Medallion";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/mockingbird/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    x: u16,
    paid: u16,
    modifier: Option<String>,
    copy: Option<String>,
    candidates: Vec<String>,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, player, change) in [
        (SPHERE, SpellCostPlayer::Any, GenericCostChange::Increase(1)),
        (
            MEDALLION,
            SpellCostPlayer::Controller,
            GenericCostChange::Reduce(1),
        ),
    ] {
        // Both native modifiers apply to the only spell cast in these windows,
        // a blue creature cast by the artifact's controller.
        defs.insert(
            name.into(),
            Definition::Artifact {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::ModifySpellCost { player, change }].into(),
                ability: None,
            },
        );
    }
    defs
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    a: Player,
    mut cards: Vec<SetupObject>,
) -> Fixture<'a> {
    cards.extend([
        object("Ponder", a.opponent(), Hand),
        object("Ponder", a, Library),
        object("Mountain", a, Library),
        object("Forest", a.opponent(), Library),
    ]);
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        cards,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Mockingbird v1".into(),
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

fn blue(amount: u16) -> [u16; 6] {
    [0, amount, 0, 0, 0, 0]
}

fn cast_x(card: Id, x: u16, paid: u16) -> Action {
    Action::CastSpellWithX {
        spell: card,
        x,
        payment: blue(paid),
    }
}

fn island_uses(view: &View, count: usize) -> Vec<ManaUse> {
    let uses: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.controller == view.state.actor
                && o.zone == Battlefield
                && o.card == "Island"
                && !o.tapped
        })
        .take(count)
        .map(|o| use_mana(o.id.0, Mana::Blue))
        .collect();
    assert_eq!(uses.len(), count);
    uses
}

fn entry_copy(g: &Fixture<'_>, a: Player, maximum: Option<u32>) -> (ReplacementPrompt, Vec<Id>) {
    let Some(Prompt::Replacement(prompt)) = g.0.observe(a).unwrap().prompt else {
        panic!("expected optional entry-copy choice");
    };
    let ReplacementEvent::EntryCopy {
        entry_copy,
        maximum_mana_value,
        ..
    } = &prompt.event
    else {
        panic!("expected entry-copy event");
    };
    assert_eq!(*maximum_mana_value, maximum);
    assert_eq!(prompt.actor, a);
    assert!(g.0.observe(a.opponent()).unwrap().prompt.is_none());
    let candidates = entry_copy.clone();
    (prompt, candidates)
}

fn entry_prompt(g: &Fixture<'_>, a: Player, maximum: u32) -> (ReplacementPrompt, Vec<Id>) {
    entry_copy(g, a, Some(maximum))
}

fn replay(g: &Fixture<'_>, export: bool) {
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
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for hand in &other.state.own_hand {
                assert!(!own.characteristics.contains_key(&hand.id));
                assert!(!own.state.own_hand.iter().any(|o| o.id == hand.id));
            }
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    let checked = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&checked, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    for index in 0..2 {
        let mut altered = record.clone();
        altered.checkpoints.last_mut().unwrap().observations[index]
            .state
            .life[index] -= 1;
        assert!(rules::verify(&altered, defs).is_err());
    }
    if export {
        write("MOCKINGBIRD_RECORDINGS", &record.case.name, &bytes);
    }
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            bytes,
        )
        .unwrap();
    }
}

fn projection(view: &View, id: Id, a: Player) -> Value {
    let card = public(view, id);
    let c = &view.characteristics[&id];
    json!({
        "name": card.card,
        "mana_value": view.mana_values[&id],
        "actor_owns": card.owner == a,
        "actor_controls": card.controller == a,
        "tapped": card.tapped,
        "token": card.token,
        "artifact": c.types.contains(&CardType::Artifact),
        "stats": c.stats,
        "subtypes": c.subtypes,
        "flying": c.abilities.contains("Flying"),
        "shadow": c.abilities.contains("Shadow"),
        "plus_counters": card.counters.get(&CounterKind::PlusOnePlusOne).copied().unwrap_or(0),
    })
}

fn paired(defs: &Definitions, w: &Window, a: Player) {
    let b = a.opponent();
    let mut cards = vec![
        object(BIRD, a, Hand),
        object(THOPTER, a, Battlefield),
        object(SUPPLIER, a, Battlefield),
        object(DELVER, b, Battlefield),
        object(VOIDWALKER, b, Battlefield),
        object(DELVER, b, Hand),
    ];
    cards.extend(std::iter::repeat_n(
        object("Island", a, Battlefield),
        usize::from(w.paid),
    ));
    if let Some(modifier) = &w.modifier {
        cards.push(object(modifier, a, Battlefield));
    }
    let mut g = fixture(defs, &w.name, a, cards);
    let view = g.view(a);
    let hand = find(&view, BIRD, a, Hand);
    assert_eq!(view.mana_values[&hand], 1);
    assert_eq!(
        view.characteristics[&hand].subtypes,
        ["Bard".into(), "Bird".into()].into()
    );
    let revision = g.0.revision;
    let query = Query::CreatureCast(hand);
    assert!(
        g.0.query_for_payment(revision, b, query.clone(), true)
            .is_err()
    );
    let initial = g.game().snapshot().clone();
    let Prompt::CreatureCast(prompt) = g.0.query_for_payment(revision, a, query, true).unwrap()
    else {
        panic!("expected creature announcement");
    };
    let total = prompt.x.unwrap().total(&prompt.cost, w.x).unwrap();
    assert_eq!(total.required, blue(1));
    assert_eq!(total.generic, w.paid - 1);
    let abilities = island_uses(&view, w.paid.into());
    let action = cast_x(hand, w.x, 0);
    let Prompt::ManaPayment(payment) =
        g.0.query_for_payment(
            revision,
            a,
            Query::ManaPayment {
                action: Box::new(action),
                abilities: abilities.clone(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected payment projection");
    };
    assert_eq!(payment.cost, total);
    assert_eq!(payment.available, blue(w.paid));
    assert_eq!(g.game().snapshot(), &initial);
    g.reject(
        a,
        revision,
        Action::CastCreature {
            spell: hand,
            payment: blue(1),
        },
    );
    g.reject(
        a,
        revision,
        staged(cast_x(hand, w.x, w.paid - 1), abilities.clone()),
    );
    g.reject(
        a,
        revision,
        staged(cast_x(hand, w.x, w.paid + 1), abilities.clone()),
    );
    g.act(staged(cast_x(hand, w.x, w.paid), abilities));

    let stack_id = g.top(a);
    assert_ne!(stack_id, hand);
    let view = g.view(a);
    let spell = view.stack.last().unwrap();
    assert_eq!(spell.announced_x(), Some(w.x));
    let SpellKind::VariableCreature { mana_spent, .. } = spell.kind else {
        panic!("expected variable permanent spell");
    };
    assert_eq!(mana_spent, u32::from(w.paid));
    assert_eq!(view.mana_values[&stack_id], 1 + u32::from(w.x));
    assert!(view.state.own_hand.iter().all(|o| o.id != hand));
    assert_eq!(g.view(b).stack, view.stack);
    let cast = json!({
        "x": spell.announced_x(),
        "mana_paid": mana_spent,
        "mana_value": view.mana_values[&stack_id],
        "targets": 0,
        "stack_size": view.stack.len(),
    });
    g.pair();
    let view = g.view(a);
    let (prompt, choices) = entry_prompt(&g, a, mana_spent);
    assert_eq!(prompt.effects[0].id.source, stack_id);
    let mut candidates: Vec<_> = choices
        .iter()
        .map(|&id| public(&view, id).card.clone())
        .collect();
    candidates.sort();
    assert_eq!(candidates, w.candidates);
    let selected = w.copy.as_ref().map(|card| {
        *choices
            .iter()
            .find(|&&id| public(&view, id).card == *card)
            .unwrap()
    });
    let revision = g.0.revision;
    let choose = Action::ChooseEntryCopy { template: selected };
    g.reject(b, revision, choose.clone());
    g.reject(a, revision - 1, choose.clone());
    for illegal in [
        hand,
        stack_id,
        Id(u64::MAX),
        find(&g.view(b), DELVER, b, Hand),
        find(&view, "Island", a, Battlefield),
    ] {
        g.reject(
            a,
            revision,
            Action::ChooseEntryCopy {
                template: Some(illegal),
            },
        );
    }
    if mana_spent < 2 {
        let too_large = find(&view, VOIDWALKER, b, Battlefield);
        g.reject(
            a,
            revision,
            Action::ChooseEntryCopy {
                template: Some(too_large),
            },
        );
    }
    g.act(choose);

    let view = g.view(a);
    let entered = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id > stack_id && o.zone == Battlefield)
        .unwrap();
    assert_eq!(entered.card, w.copy.as_deref().unwrap_or(BIRD));
    assert_eq!(entered.owner, a);
    assert_eq!(entered.controller, a);
    assert!(!entered.token && !entered.tapped);
    assert_eq!(
        entered.permanent_copy,
        selected.map(|template| PermanentCopyProvenance {
            template,
            effect: PermanentCopyEffect::Entry(prompt.effects[0].id),
        })
    );
    let c = &view.characteristics[&entered.id];
    assert_eq!(c.subtypes.contains("Bard"), selected.is_none());
    assert!(c.subtypes.contains("Bird") && c.abilities.contains("Flying"));
    assert!(!entered.counters.contains_key(&CounterKind::Flying));
    assert_eq!(
        view.characteristics[&entered.id],
        g.view(b).characteristics[&entered.id]
    );
    assert!(view.stack.is_empty());
    let trace = json!({
        "cast": cast,
        "entry": {
            "candidates": selected.map(|_| candidates),
            "chosen": w.copy,
            "optional": true,
            "permanent": projection(&view, entered.id, a),
            "stack_size": view.stack.len(),
        },
    });
    write(
        "MOCKINGBIRD_PROJECTIONS",
        &format!("{}-{a:?}", w.name),
        &serde_json::to_vec(&trace).unwrap(),
    );
    replay(&g, w.modifier.is_none());
}

#[test]
fn mockingbird_paired_native_windows() {
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/mockingbird/windows.json"
    ))
    .unwrap();
    let defs = definitions();
    let standard = mtg_cards::turn_scenario_definitions();
    for w in &windows {
        for a in SEATS {
            paired(
                if w.modifier.is_some() {
                    &defs
                } else {
                    &standard
                },
                w,
                a,
            );
        }
    }
}

fn play_to_main(g: &mut Fixture<'_>, number: u32) {
    for _ in 0..128 {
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
            Some(Prompt::Resolution(ResolutionPrompt::RevealTop { .. })) => {
                g.act(Action::Resolve {
                    choice: ResolutionChoice::RevealTop { reveal: true },
                });
            }
            other => panic!("unexpected turn decision: {other:?}"),
        }
    }
    panic!("main phase {number} not reached");
}

fn play_bird(g: &mut Fixture<'_>, a: Player, x: u16, paid: u16) -> Id {
    let view = g.view(a);
    let hand = find(&view, BIRD, a, Hand);
    g.act(staged(
        cast_x(hand, x, paid),
        island_uses(&view, paid.into()),
    ));
    let stack = g.top(a);
    assert_ne!(stack, hand);
    g.pair();
    stack
}

fn bounce(g: &mut Fixture<'_>, a: Player, target: Id) {
    let view = g.view(a);
    let hand = find(&view, "Boomerang Basics", a, Hand);
    g.act(staged(
        cast(hand.0, Target::Object(target), blue(1)),
        island_uses(&view, 1),
    ));
    g.pair();
}

#[test]
fn mockingbird_copies_transformed_face_with_its_own_battlefield_identity() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "transformed-template-and-bounce",
            a,
            vec![
                object(DELVER, b, Battlefield),
                object("Ponder", b, Library),
                object(BIRD, a, Hand),
                object("Boomerang Basics", a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
            ],
        );
        let original_template = find(&g.view(a), DELVER, b, Battlefield);
        play_to_main(&mut g, 3);
        let view = g.view(a);
        assert_eq!(
            find(&view, "Insectile Aberration", b, Battlefield),
            original_template
        );
        assert_eq!(view.mana_values[&original_template], 1);
        let stack = play_bird(&mut g, a, 0, 1);
        assert_eq!(entry_prompt(&g, a, 1).1, [original_template]);
        g.act(Action::ChooseEntryCopy {
            template: Some(original_template),
        });
        let view = g.view(a);
        let copy = find(&view, "Insectile Aberration", a, Battlefield);
        assert_ne!(copy, stack);
        assert_ne!(copy, original_template);
        assert!(public(&view, copy).copies_back_face);
        assert_eq!(public(&view, copy).uncopied_face.as_deref(), Some(BIRD));
        assert_eq!(view.mana_values[&copy], 0);
        assert_eq!(
            view.characteristics[&copy].subtypes,
            ["Bird".into(), "Human".into(), "Insect".into()].into()
        );
        assert_eq!(view.characteristics[&copy].stats, Some((3, 2)));
        assert_eq!(view.characteristics[&copy].colors, [Color::Blue].into());

        bounce(&mut g, a, copy);
        let view = g.view(a);
        let hand = find(&view, BIRD, a, Hand);
        assert_ne!(hand, copy);
        assert_eq!(view.mana_values[&hand], 1);
        assert!(
            view.state
                .own_hand
                .iter()
                .find(|o| o.id == hand)
                .unwrap()
                .permanent_copy
                .is_none()
        );
        let recast = play_bird(&mut g, a, 0, 1);
        assert_ne!(recast, stack);
        let revision = g.0.revision;
        g.reject(
            a,
            revision,
            Action::ChooseEntryCopy {
                template: Some(copy),
            },
        );
        g.act(Action::ChooseEntryCopy { template: None });
        let view = g.view(a);
        let bird = find(&view, BIRD, a, Battlefield);
        assert_ne!(bird, copy);
        assert_eq!(view.characteristics[&bird].stats, Some((1, 1)));
        assert_eq!(
            view.characteristics[&bird].subtypes,
            ["Bard".into(), "Bird".into()].into()
        );
        assert!(view.characteristics[&bird].abilities.contains("Flying"));
        assert!(public(&view, bird).permanent_copy.is_none());
        replay(&g, true);
    }
}

#[test]
fn mockingbird_additions_are_copiable_but_live_changes_are_not() {
    use continuous::{Selection, StaticEffect};
    use layers::Change;
    const CLONE: &str = "Entry Copy Fixture";
    const ANTHEM: &str = "Creature Anthem Fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        CLONE.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: CreatureAbilities {
                static_abilities: [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Creature,
                }]
                .into(),
                ..Default::default()
            },
        },
    );
    defs.insert(
        ANTHEM.into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
            static_abilities: Default::default(),
        },
    );
    defs.set_continuous_effects(
        ANTHEM,
        vec![StaticEffect {
            selection: Selection::CreaturesYouControl,
            changes: vec![Change::ModifyStats(3, 3), Change::Ability("Reach".into())],
        }],
    )
    .unwrap();

    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "copy-additions-vs-live-effects",
            a,
            vec![
                object(DELVER, b, Battlefield),
                object(ANTHEM, b, Battlefield),
                object(BIRD, a, Hand),
                object(CLONE, a, Hand),
                object("Boomerang Basics", a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
            ],
        );
        let view = g.view(a);
        let template = find(&view, DELVER, b, Battlefield);
        assert_eq!(view.characteristics[&template].stats, Some((4, 4)));
        assert!(view.characteristics[&template].abilities.contains("Reach"));
        play_bird(&mut g, a, 0, 1);
        g.act(Action::ChooseEntryCopy {
            template: Some(template),
        });
        let first = find(&g.view(a), DELVER, a, Battlefield);
        bounce(&mut g, a, template);
        assert!(!g.view(a).characteristics.contains_key(&template));
        let view = g.view(a);
        let clone = find(&view, CLONE, a, Hand);
        g.act(Action::CastCreature {
            spell: clone,
            payment: [0; 6],
        });
        g.pair();
        let (prompt, candidates) = entry_copy(&g, a, None);
        assert_eq!(candidates, [first]);
        g.act(Action::ChooseEntryCopy {
            template: Some(first),
        });
        let view = g.view(a);
        let second = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == DELVER && o.id != first && o.zone == Battlefield)
            .unwrap();
        assert_eq!(second.uncopied_face.as_deref(), Some(CLONE));
        assert_eq!(
            second.permanent_copy,
            Some(PermanentCopyProvenance {
                template: first,
                effect: PermanentCopyEffect::Entry(prompt.effects[0].id),
            })
        );
        for id in [first, second.id] {
            let c = &view.characteristics[&id];
            assert_eq!(c.stats, Some((1, 1)));
            assert!(c.subtypes.contains("Bird") && c.abilities.contains("Flying"));
            assert!(!c.abilities.contains("Reach"));
        }
        replay(&g, false);
    }
}

#[test]
fn mockingbird_returned_without_casting_has_a_zero_mana_limit() {
    let defs = mtg_cards::turn_scenario_definitions();
    const VACUUM: &str = "Ghost Vacuum";
    for a in SEATS {
        let b = a.opponent();
        let mut cards = vec![
            object(BIRD, a, Graveyard),
            object(VACUUM, a, Battlefield),
            object(THOPTER, b, Battlefield),
            object(THOPTER, b, Graveyard),
            object(DELVER, a, Battlefield),
            object("Forest", b, Library),
        ];
        cards.extend(std::iter::repeat_n(object("Island", a, Battlefield), 6));
        let mut g = fixture(&defs, "uncast-bird", a, cards);
        let view = g.view(a);
        let source = find(&view, VACUUM, a, Battlefield);
        let card = find(&view, BIRD, a, Graveyard);
        g.act(Action::ActivateArtifactExile { source, card });
        g.pair();
        let exile = find(&g.view(a), BIRD, a, Zone::Exile);
        assert_ne!(exile, card);
        play_to_main(&mut g, 3);
        let card = find(&g.view(a), THOPTER, b, Graveyard);
        g.act(Action::ActivateArtifactExile { source, card });
        g.pair();
        play_to_main(&mut g, 5);
        g.act(staged(
            Action::ActivateArtifactReturn {
                source,
                payment: blue(6),
            },
            island_uses(&g.view(a), 6),
        ));
        g.pair();
        let view = g.view(a);
        let (prompt, candidates) = entry_prompt(&g, a, 0);
        let thopter = find(&view, THOPTER, b, Battlefield);
        assert_eq!(candidates, [thopter]);
        assert_eq!(prompt.effects[0].id.source, exile);
        g.act(Action::ChooseEntryCopy {
            template: Some(thopter),
        });
        let view = g.view(a);
        let copy = find(&view, THOPTER, a, Battlefield);
        let c = &view.characteristics[&copy];
        assert_eq!(
            c.subtypes,
            ["Bird".into(), "Spirit".into(), "Thopter".into()].into()
        );
        assert_eq!(c.stats, Some((1, 1)));
        assert!(c.abilities.contains("Flying"));
        assert_eq!(
            public(&view, copy).counters.get(&CounterKind::Flying),
            Some(&1)
        );
        assert_eq!(view.mana_values[&copy], 0);
        replay(&g, true);
    }
}

#[test]
fn mockingbird_bot_stages_mana_and_can_decline_copying() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "generalist-cast-and-decline",
            a,
            vec![
                object(BIRD, a, Hand),
                object("Island", a, Battlefield),
                object(DELVER, b, Battlefield),
            ],
        );
        let view = g.view(a);
        let hand = find(&view, BIRD, a, Hand);
        g.bot(&staged(cast_x(hand, 0, 1), island_uses(&view, 1)));
        g.pair();
        let delver = find(&g.view(a), DELVER, b, Battlefield);
        assert_eq!(entry_prompt(&g, a, 1).1, [delver]);
        g.bot(&Action::ChooseEntryCopy { template: None });
        let view = g.view(a);
        let id = find(&view, BIRD, a, Battlefield);
        assert!(public(&view, id).permanent_copy.is_none());
        assert!(view.characteristics[&id].abilities.contains("Flying"));
        replay(&g, true);
    }
}

#[test]
fn mockingbird_counts_only_mana_spent_on_a_free_cast_with_a_tax() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for taxed in [false, true] {
            let mut cards = vec![
                object(BIRD, b, Hand),
                object(VOIDWALKER, a, Battlefield),
                object(THOPTER, b, Battlefield),
                object(DELVER, b, Battlefield),
                object("Thoughtseize", a, Hand),
                object("Swamp", a, Battlefield),
                object("Island", a, Battlefield),
            ];
            if taxed {
                cards.push(object("Damping Sphere", b, Battlefield));
            }
            let mut g = fixture(&defs, &format!("alternate-cast-tax-{taxed}"), a, cards);
            let hand = find(&g.view(b), BIRD, b, Hand);
            let view = g.view(a);
            let discard = find(&view, "Thoughtseize", a, Hand);
            let swamp = find(&view, "Swamp", a, Battlefield);
            let walker = find(&view, VOIDWALKER, a, Battlefield);
            g.act(staged(
                cast(discard.0, Target::Player(b), [0, 0, 1, 0, 0, 0]),
                vec![use_mana(swamp.0, Mana::Black)],
            ));
            g.pair();
            g.act(Action::Resolve {
                choice: ResolutionChoice::Discard { card: Some(hand) },
            });
            let exile = find(&g.view(a), BIRD, b, Zone::Exile);
            assert_ne!(exile, hand);
            g.act(Action::ActivateSacrifice {
                source: walker,
                sacrifice: walker,
                payment: [0; 6],
            });
            g.pair();
            g.act(Action::Resolve {
                choice: ResolutionChoice::ExilePlayPermission { card: exile },
            });
            let p = g
                .game()
                .creature_cast_prompt_for_payment(a, exile, true)
                .unwrap();
            let paid = u16::from(taxed);
            assert_eq!(p.x.unwrap().maximum, 0);
            assert_eq!(p.cost.generic, paid);
            assert_eq!(p.cost.required, [0; 6]);
            g.reject(a, g.0.revision, cast_x(exile, 1, 0));
            let action = cast_x(exile, 0, paid);
            g.act(if taxed {
                staged(action, island_uses(&g.view(a), 1))
            } else {
                action
            });
            let view = g.view(a);
            let spell = view.stack.last().unwrap();
            assert_eq!(spell.cost_choice, Some(CastCostChoice::WithoutManaCost));
            assert_eq!(view.mana_values[&spell.object], 1);
            g.pair();
            let view = g.view(a);
            let thopter = find(&view, THOPTER, b, Battlefield);
            let delver = find(&view, DELVER, b, Battlefield);
            assert_eq!(
                entry_prompt(&g, a, u32::from(paid)).1,
                if taxed {
                    vec![thopter, delver]
                } else {
                    vec![thopter]
                }
            );
            g.act(Action::ChooseEntryCopy {
                template: Some(thopter),
            });
            let copy = g
                .view(a)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.zone == Battlefield && o.controller == a && o.card == THOPTER)
                .unwrap();
            assert_eq!(copy.owner, b);
            assert_eq!(copy.permanent_copy.unwrap().template, thopter);
            replay(&g, true);
        }
    }
}

#[test]
fn mockingbird_rereads_the_battlefield_after_responses_and_excludes_unspent_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "template-departs-with-mana-leftover",
            a,
            vec![
                object(BIRD, a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object(DELVER, b, Battlefield),
                object(VOIDWALKER, b, Battlefield),
                object("Lightning Bolt", b, Hand),
                object("Stifle", b, Hand),
                object("Island", b, Battlefield),
                object("Mountain", b, Battlefield),
            ],
        );
        let view = g.view(a);
        let hand = find(&view, BIRD, a, Hand);
        let two_mana = island_uses(&view, 2);
        g.reject(
            a,
            g.0.revision,
            staged(cast_x(hand, 0, 2), two_mana.clone()),
        );
        g.act(staged(cast_x(hand, 0, 1), two_mana));
        let stack = g.top(a);
        assert_eq!(g.view(a).mana[a.index()], blue(1));
        g.pass();
        let view = g.view(b);
        let delver = find(&view, DELVER, b, Battlefield);
        let stifle = find(&view, "Stifle", b, Hand);
        g.reject(
            b,
            g.0.revision,
            staged(
                cast(stifle.0, Target::Object(stack), blue(1)),
                island_uses(&view, 1),
            ),
        );
        let bolt = find(&view, "Lightning Bolt", b, Hand);
        let mountain = find(&view, "Mountain", b, Battlefield);
        g.act(staged(
            cast(bolt.0, Target::Object(delver), RED),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        g.pair();
        assert!(
            g.view(a)
                .state
                .public_objects
                .iter()
                .all(|o| o.id != delver)
        );
        g.pair();
        let view = g.view(a);
        assert_eq!(view.mana[a.index()], blue(1));
        assert!(g.game().replacement_prompt(a).unwrap().is_none());
        let bird = find(&view, BIRD, a, Battlefield);
        assert!(public(&view, bird).permanent_copy.is_none());
        replay(&g, true);
    }
}

#[test]
fn mockingbird_uses_copied_entry_triggers_and_ignores_ward_as_a_copy_filter() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        for (name, orb, template_name) in [
            ("copied-supplier-trigger", false, SUPPLIER),
            ("copied-trigger-suppressed-by-orb", true, SUPPLIER),
            ("copying-a-creature-with-ward", true, "Hexing Squelcher"),
        ] {
            let mut cards = vec![
                object(BIRD, a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object(SUPPLIER, b, Battlefield),
                object("Hexing Squelcher", b, Battlefield),
            ];
            if orb {
                cards.push(object("Torpor Orb", b, Battlefield));
            }
            let mut g = fixture(&defs, name, a, cards);
            play_bird(&mut g, a, 1, 2);
            let view = g.view(a);
            let supplier = find(&view, SUPPLIER, b, Battlefield);
            let squelcher = find(&view, "Hexing Squelcher", b, Battlefield);
            assert_eq!(entry_prompt(&g, a, 2).1, [supplier, squelcher]);
            let template = find(&view, template_name, b, Battlefield);
            g.act(Action::ChooseEntryCopy {
                template: Some(template),
            });
            let view = g.view(a);
            if orb {
                assert!(view.stack.is_empty());
                let copy = find(&view, template_name, a, Battlefield);
                assert!(view.characteristics[&copy].abilities.contains("Flying"));
                assert_eq!(view.state.life, [20; 2]);
                assert_eq!(view.state.library_sizes[a.index()], 2);
            } else {
                let copy = find(&view, SUPPLIER, a, Battlefield);
                assert!(matches!(
                    view.stack.as_slice(),
                    [stacked] if stacked.controller == a && matches!(&stacked.kind, SpellKind::TriggeredAbility { source, .. } if *source == copy)
                ));
                g.pair();
                assert_eq!(g.view(a).state.library_sizes[a.index()], 0);
                assert_eq!(g.view(a).state.library_sizes[b.index()], 1);
            }
            replay(&g, true);
        }
    }
}

#[test]
fn mockingbird_copies_a_token_as_a_card_and_uses_flying_in_combat() {
    const FISH: &str = "Fish Token";
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            "token-template-flying-combat",
            a,
            vec![
                object(BIRD, a, Hand),
                object("Island", a, Battlefield),
                object(FISH, b, Battlefield),
                object("Grizzly Bears", b, Battlefield),
                object(THOPTER, b, Battlefield),
            ],
        );
        play_bird(&mut g, a, 0, 1);
        let view = g.view(a);
        let fish = find(&view, FISH, b, Battlefield);
        let thopter = find(&view, THOPTER, b, Battlefield);
        assert_eq!(entry_prompt(&g, a, 1).1, [fish, thopter]);
        assert!(public(&view, fish).token);
        assert!(!view.characteristics[&fish].abilities.contains("Flying"));
        g.act(Action::ChooseEntryCopy {
            template: Some(fish),
        });
        let view = g.view(a);
        let bird = find(&view, FISH, a, Battlefield);
        assert!(!public(&view, bird).token);
        assert_eq!(
            view.characteristics[&bird].subtypes,
            ["Bird".into(), "Fish".into()].into()
        );
        play_to_main(&mut g, 3);
        g.pair();
        g.pair();
        g.act(Action::DeclareAttackers {
            attackers: vec![bird],
        });
        g.pair();
        let Some(Prompt::Turn(TurnPrompt::Blockers(blockers))) = g.0.observe(b).unwrap().prompt
        else {
            panic!("expected blockers prompt");
        };
        assert_eq!(
            blockers.legal_pairs,
            [Block {
                blocker: thopter,
                attacker: bird
            }]
        );
        g.act(Action::DeclareBlockers {
            blocks: vec![Block {
                blocker: thopter,
                attacker: bird,
            }],
        });
        replay(&g, true);
    }
}
