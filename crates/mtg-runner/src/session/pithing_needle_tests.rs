//! Pithing Needle through Session decisions, funding and replay in both seats.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};

const NEEDLE: &str = "Pithing Needle";
const KARAKAS: &str = "Karakas";
const BOSEIJU: &str = "Boseiju, Who Endures";
const CRYPT: &str = "Tormod's Crypt";
const PETAL: &str = "Lotus Petal";
const MOON: &str = "Blood Moon";
const FRONT: &str = "Tamiyo, Inquisitive Student";
const BACK: &str = "Tamiyo, Seasoned Scholar";
const WINDOWS: &str = "fixtures/pithing-needle/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WHITE_GREEN: [u16; 6] = [1, 0, 0, 0, 1, 0];
const WHITE_BLUE: [u16; 6] = [1, 1, 0, 0, 0, 0];
const GREEN_TWO: [u16; 6] = [0, 0, 0, 0, 2, 0];
type RejectedDecision = (usize, Decision, Error);

#[derive(Deserialize)]
struct Entry {
    card: String,
    zone: Zone,
    count: Option<usize>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    chosen: String,
    actor: Vec<Entry>,
    opponent: Vec<Entry>,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // A prepared companion for the pinned Blood Moon original test interaction.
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

fn fixture<'a>(defs: &'a Definitions, actor: Player, w: &Window) -> Fixture<'a> {
    let objects = [(&w.actor, actor), (&w.opponent, actor.opponent())]
        .into_iter()
        .flat_map(|(entries, owner)| {
            entries.iter().flat_map(move |entry| {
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
            revision: "C03 Pithing Needle v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{actor:?}", w.name),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Option<Id> {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.card == card && o.zone == zone)
        .map(|o| o.id)
}

fn id(g: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    find(g, owner, card, zone).unwrap_or_else(|| panic!("missing {card} in {zone:?} for {owner:?}"))
}

fn mana(g: &Fixture<'_>, p: Player, land: &str, color: Mana, count: usize) -> Vec<ManaUse> {
    let uses: Vec<_> = g
        .view(p)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == p && !o.tapped && o.card == land)
        .take(count)
        .map(|o| use_mana(o.id.0, color))
        .collect();
    assert_eq!(uses.len(), count);
    uses
}

fn fund(
    g: &Fixture<'_>,
    p: Player,
    action: &Action,
    uses: &[ManaUse],
) -> Result<ManaPaymentPrompt, String> {
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let result = g.0.query_for_payment(
        g.0.revision,
        p,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: uses.to_vec(),
        },
        true,
    );
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    result.map(|prompt| match prompt {
        Prompt::ManaPayment(prompt) => prompt,
        _ => panic!("expected a mana payment prompt"),
    })
}

fn name_choice(name: &str) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::NameCard { name: name.into() },
    }
}

fn cast_needle(g: &mut Fixture<'_>, a: Player, land: &str, color: Mana) -> (Id, Value) {
    let hand = id(g, a, NEEDLE, Hand);
    assert_no_private_id(&g.view(a.opponent()), hand);
    let uses = mana(g, a, land, color, 1);
    let mut payment = [0; 6];
    payment[color.index()] = 1;
    let action = Action::CastSpell {
        spell: hand,
        payment,
    };
    let preview = fund(g, a, &action, &uses).unwrap();
    assert_eq!(
        preview.cost,
        ManaCost {
            generic: 1,
            ..Default::default()
        }
    );
    assert_eq!(preview.available, payment);
    g.reject(a, g.0.revision, staged(action.clone(), vec![]));
    g.act(staged(action, uses.clone()));
    let spell = g.top(a);
    let view = g.view(a.opponent());
    assert_ne!(spell, hand);
    assert_eq!(view.stack[0].controller, a);
    assert!(view.named_card_restrictions.is_empty());
    let card = &view.characteristics[&spell];
    let paid = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.tapped && o.id == uses[0].source)
        .count();
    (
        spell,
        json!({
            "mana_value": view.mana_values[&spell],
            "colorless": card.colors.is_empty(),
            "artifact": card.types == [CardType::Artifact].into(),
            "mana_paid": paid,
        }),
    )
}

fn enter(g: &mut Fixture<'_>, a: Player, spell: Id, chosen: &str, bot: bool) -> Id {
    g.pair();
    assert_eq!(g.top(a), spell);
    assert!(find(g, a, NEEDLE, Battlefield).is_none());
    assert!(g.view(a).named_card_restrictions.is_empty());
    let own = g.0.observe(a).unwrap();
    assert_eq!(
        own.prompt,
        Some(Prompt::Resolution(ResolutionPrompt::NameCard {
            actor: a,
            source: spell
        }))
    );
    assert!(g.0.observe(a.opponent()).unwrap().prompt.is_none());

    let rev = g.0.revision;
    for illegal in ["", "Clue Token", "Fire // Ice", "not a Magic card"] {
        g.reject(a, rev, name_choice(illegal));
    }
    g.reject(a, rev, Action::Pass);
    g.reject(a.opponent(), rev, name_choice(chosen));
    g.reject(a, rev - 1, name_choice(chosen));
    if bot {
        g.bot(&name_choice(chosen));
    } else {
        g.act(name_choice(chosen));
    }
    let permanent = id(g, a, NEEDLE, Battlefield);
    assert_ne!(permanent, spell);
    for viewer in SEATS {
        let view = g.view(viewer);
        assert!(view.stack.is_empty());
        assert_eq!(
            view.named_card_restrictions,
            vec![NamedCardRestriction {
                source: permanent,
                name: chosen.into(),
                spell_tax: 0,
                disable_nonmana: true,
            }]
        );
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == permanent)
                .unwrap()
                .chosen_name
                .as_deref(),
            Some(chosen)
        );
    }
    permanent
}

fn remove(g: &mut Fixture<'_>, a: Player, needle: Id, uses: Vec<ManaUse>, payment: [u16; 6]) {
    let b = a.opponent();
    let card = id(g, b, "Disenchant", Hand);
    let action = cast(card.0, Target::Object(needle), payment);
    assert_eq!(fund(g, b, &action, &uses).unwrap().available, payment);
    g.act(staged(action, uses));
    g.pair();
    let graveyard = id(g, a, NEEDLE, Graveyard);
    assert_ne!(graveyard, needle);
    let view = g.view(b);
    assert!(view.named_card_restrictions.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .find(|o| o.id == graveyard)
            .unwrap()
            .chosen_name
            .is_none()
    );
}

fn priority(g: &Fixture<'_>, p: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(p, true).unwrap().prompt else {
        panic!("expected priority for {p:?}");
    };
    prompt
}

fn mixed_karakas(g: &mut Fixture<'_>, a: Player, w: &Window) -> (Value, Vec<RejectedDecision>) {
    let b = a.opponent();
    let ours = id(g, a, KARAKAS, Battlefield);
    let theirs = id(g, b, KARAKAS, Battlefield);
    let target = id(g, b, FRONT, Battlefield);
    let action = |source| Action::ActivateLand {
        source,
        target: Target::Object(target),
    };
    let available = |g: &Fixture<'_>, p, source| {
        let prompt = priority(g, p);
        json!({
            "mana": prompt.mana_sources.contains(&source)
                && g.game().mana_prompt(p, source).unwrap().choices == [Mana::White],
            "bounce": prompt.targeted_ability_sources.contains(&source),
        })
    };
    let before = available(g, a, ours);
    assert_eq!(before, json!({"mana": true, "bounce": true}));
    let (spell, stack) = cast_needle(g, a, "Forest", Mana::Green);
    let on_stack = available(g, a, ours);
    assert_eq!(on_stack, before);
    let needle = enter(g, a, spell, &w.chosen, true);
    let mut illegal = vec![];
    let ours_locked = available(g, a, ours);
    illegal.push(reject_at(g, a, action(ours), Error::IllegalObject));
    g.pass();
    let theirs_locked = available(g, b, theirs);
    illegal.push(reject_at(g, b, action(theirs), Error::IllegalObject));
    assert_eq!(ours_locked, json!({"mana": true, "bounce": false}));
    assert_eq!(theirs_locked, ours_locked);
    let uses = vec![
        use_mana(theirs.0, Mana::White),
        mana(g, b, "Forest", Mana::Green, 1)[0],
    ];
    remove(g, a, needle, uses, WHITE_GREEN);
    let restored = available(g, a, ours);
    assert_eq!(restored, before);
    g.act(action(ours));
    g.pair();
    assert_ne!(id(g, b, FRONT, Hand), target);
    (
        json!({
            "stack": stack, "chosen": w.chosen, "before": before, "on_stack": on_stack,
            "locked": [ours_locked, theirs_locked], "restored": restored,
            "funded_with_named_land": g.view(b).state.public_objects.iter().any(|o| o.id == theirs && o.tapped),
            "bounced": find(g, b, FRONT, Hand).is_some(),
        }),
        illegal,
    )
}

fn hand_channel(g: &mut Fixture<'_>, a: Player, w: &Window) -> (Value, Vec<RejectedDecision>) {
    let b = a.opponent();
    let controller_card = id(g, a, BOSEIJU, Hand);
    let opponent_card = id(g, b, BOSEIJU, Hand);
    let petal = id(g, b, PETAL, Battlefield);
    let action = |source, target| Action::ActivateChannel {
        source,
        target: Some(Target::Object(target)),
        payment: GREEN_TWO,
    };
    let available = |g: &Fixture<'_>, p, source| priority(g, p).channel_sources.contains(&source);
    let before = available(g, a, controller_card);
    let (spell, stack) = cast_needle(g, a, "Forest", Mana::Green);
    let on_stack = available(g, a, controller_card);
    assert!(before && on_stack);
    let needle = enter(g, a, spell, &w.chosen, false);
    let mut illegal = vec![];
    for (p, source, target) in [
        (a, controller_card, petal),
        (b, opponent_card, id(g, a, CRYPT, Battlefield)),
    ] {
        if p == b {
            g.pass();
        }
        assert!(!available(g, p, source));
        assert_no_private_id(&g.view(p.opponent()), source);
        let action = action(source, target);
        let uses = mana(g, p, "Forest", Mana::Green, 2);
        assert_eq!(
            fund(g, p, &action, &uses).unwrap_err(),
            Error::IllegalObject.to_string()
        );
        illegal.push(reject_at(g, p, action.clone(), Error::IllegalObject));
        illegal.push(reject_at(g, p, staged(action, uses), Error::IllegalObject));
    }
    let uses = vec![
        mana(g, b, "Plains", Mana::White, 1)[0],
        mana(g, b, "Island", Mana::Blue, 1)[0],
    ];
    remove(g, a, needle, uses, WHITE_BLUE);
    let restored = available(g, a, controller_card);
    assert!(restored);
    let activate = action(controller_card, petal);
    let uses = mana(g, a, "Forest", Mana::Green, 2);
    assert_eq!(fund(g, a, &activate, &uses).unwrap().available, GREEN_TWO);
    g.act(staged(activate, uses));
    g.pair();
    if matches!(
        g.game().resolution_prompt(b),
        Ok(Some(ResolutionPrompt::MaySearchLand { .. }))
    ) {
        g.act(Action::Resolve {
            choice: ResolutionChoice::MaySearchLand { search: false },
        });
    }
    assert_ne!(id(g, a, BOSEIJU, Graveyard), controller_card);
    assert_ne!(id(g, b, PETAL, Graveyard), petal);
    (
        json!({
            "stack": stack, "chosen": w.chosen, "before": before, "on_stack": on_stack,
            "locked": [false, false], "restored": restored,
            "discarded": find(g, a, BOSEIJU, Graveyard).is_some(),
            "petal_destroyed": find(g, b, PETAL, Graveyard).is_some(),
        }),
        illegal,
    )
}

fn named_static(g: &mut Fixture<'_>, a: Player, w: &Window) -> Value {
    let b = a.opponent();
    let (spell, stack) = cast_needle(g, a, "Mountain", Mana::Red);
    enter(g, a, spell, &w.chosen, false);
    let card = id(g, a, MOON, Hand);
    let action = Action::CastSpell {
        spell: card,
        payment: [0, 0, 0, 3, 0, 0],
    };
    let uses = mana(g, a, "Mountain", Mana::Red, 3);
    let cost = fund(g, a, &action, &uses).unwrap().cost;
    assert_eq!(
        cost,
        ManaCost {
            generic: 2,
            required: RED,
            ..Default::default()
        }
    );
    g.act(staged(action, uses));
    g.pair();
    let moon = id(g, a, MOON, Battlefield);
    g.pass();
    let waste = id(g, b, "Wasteland", Battlefield);
    let prompt = priority(g, b);
    let added_type = g.view(b).characteristics[&waste]
        .subtypes
        .contains("Mountain");
    let adds_red = prompt.mana_sources.contains(&waste)
        && g.game().mana_prompt(b, waste).unwrap().choices == [Mana::Red];
    assert!(added_type && adds_red);
    assert!(!prompt.targeted_ability_sources.contains(&waste));
    json!({
        "stack": stack, "chosen": w.chosen,
        "named_spell_paid": cost.generic + cost.required.iter().sum::<u16>(),
        "named_static_active": g.view(b).state.public_objects.iter().any(|o| o.id == moon) && added_type,
        "wasteland_red_mana": adds_red,
    })
}

fn current_face(g: &mut Fixture<'_>, a: Player, w: &Window) -> (Value, Vec<RejectedDecision>) {
    let b = a.opponent();
    let front = id(g, a, FRONT, Battlefield);
    let (spell, stack) = cast_needle(g, a, "Island", Mana::Blue);
    let needle = enter(g, a, spell, &w.chosen, false);
    assert_eq!(g.view(a).characteristics[&front].name, FRONT);
    let meditate = id(g, a, "Meditate", Hand);
    let action = Action::CastSpell {
        spell: meditate,
        payment: [0, 3, 0, 0, 0, 0],
    };
    let uses = mana(g, a, "Island", Mana::Blue, 3);
    assert_eq!(
        fund(g, a, &action, &uses).unwrap().available,
        [0, 3, 0, 0, 0, 0]
    );
    g.act(staged(action, uses));
    g.pair(); // Draw four and put the mandatory third-draw trigger on the stack.
    assert!(g.view(a).stack.last().unwrap().kind.is_triggered_ability());
    g.pair();
    let back = id(g, a, BACK, Battlefield);
    assert_ne!(back, front);
    let loyalty = || Action::ActivateLoyalty {
        source: back,
        ability: 0,
        target: None,
    };
    let locked = !priority(g, a).loyalty_actions.contains(&loyalty());
    assert!(locked);
    let illegal = reject_at(g, a, loyalty(), Error::IllegalObject);
    assert_eq!(
        g.view(a)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == back)
            .unwrap()
            .counters[&mtg_core::CounterKind::Loyalty],
        2
    );
    g.pass();
    let uses = vec![
        mana(g, b, "Plains", Mana::White, 1)[0],
        mana(g, b, "Forest", Mana::Green, 1)[0],
    ];
    remove(g, a, needle, uses, WHITE_GREEN);
    let restored = priority(g, a).loyalty_actions.contains(&loyalty());
    assert!(restored);
    g.act(loyalty());
    g.pair();
    let total = g
        .view(a)
        .state
        .public_objects
        .iter()
        .find(|o| o.id == back)
        .unwrap()
        .counters[&mtg_core::CounterKind::Loyalty];
    assert_eq!(total, 4);
    (
        json!({
            "stack": stack, "chosen": w.chosen, "transformed": g.view(a).characteristics[&back].name,
            "loyalty_blocked": locked, "loyalty_restored": restored, "loyalty_after_activation": total,
        }),
        vec![illegal],
    )
}

fn reject_at(g: &mut Fixture<'_>, actor: Player, action: Action, error: Error) -> RejectedDecision {
    let query = match &action {
        Action::ActivateChannel { source, .. } => Some(Query::ChannelActivation(*source)),
        Action::ActivateLand { source, .. } => Some(Query::Activation(*source)),
        _ => None,
    };
    if let Some(query) = query {
        assert_eq!(
            g.0.query_for_payment(g.0.revision, actor, query, true)
                .unwrap_err(),
            error.to_string()
        );
    }
    g.reject(actor, g.0.revision, action.clone());
    (
        g.0.game.as_ref().unwrap().log.len(),
        Decision { actor, action },
        error,
    )
}

fn record(g: &Fixture<'_>, projection: Option<&Value>, illegal: Vec<RejectedDecision>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let replay = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&replay).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    for (index, choice, error) in illegal {
        let mut forged = replay.case.clone();
        forged.decisions.insert(index, choice);
        assert_eq!(
            rules::execute(&forged, defs).unwrap_err(),
            format!("decision {index}: {error}")
        );
    }
    for (index, decision) in replay.case.decisions.iter().enumerate() {
        if matches!(
            decision.action,
            Action::Resolve {
                choice: ResolutionChoice::NameCard { .. }
            }
        ) {
            let mut forged = replay.case.clone();
            forged.decisions[index].action = name_choice("Clue Token");
            assert_eq!(
                rules::execute(&forged, defs).unwrap_err(),
                format!("decision {index}: {}", Error::Choice)
            );
        }
    }
    for (index, decision) in &g.1 {
        assert_eq!(&replay.case.decisions[*index], decision);
    }
    assert_eq!(
        replay.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for point in &replay.checkpoints {
        let [one, two] = &point.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.named_card_restrictions, two.named_card_restrictions);
        for (viewer, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(viewer, hidden.id);
            }
        }
    }
    let export = |var, data: &[u8]| {
        if let Some(dir) = std::env::var_os(var) {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{}.json", replay.case.name)),
                data,
            )
            .unwrap();
        }
    };
    export("PITHING_NEEDLE_RECORDINGS", &bytes);
    if let Some(projection) = projection {
        export(
            "PITHING_NEEDLE_PROJECTIONS",
            &serde_json::to_vec_pretty(projection).unwrap(),
        );
    }
}

#[test]
fn recasting_requires_a_new_name_and_card_catalogue_is_independent_of_play() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(!defs.contains_key("Black Lotus"));
    let w: Window = serde_json::from_value(json!({
        "name": "reenter-with-new-name", "chosen": "Black Lotus",
        "actor": [
            {"card": NEEDLE, "zone": "Hand"},
            {"card": "Boomerang Basics", "zone": "Hand"},
            {"card": "Forest", "zone": "Battlefield", "count": 2},
            {"card": "Island", "zone": "Battlefield"},
            {"card": "Island", "zone": "Library"},
        ],
        "opponent": [],
    }))
    .unwrap();
    for a in SEATS {
        let mut g = fixture(&defs, a, &w);
        let (spell, _) = cast_needle(&mut g, a, "Forest", Mana::Green);
        let first = enter(&mut g, a, spell, &w.chosen, false);
        let bounce = id(&g, a, "Boomerang Basics", Hand);
        let uses = mana(&g, a, "Island", Mana::Blue, 1);
        g.act(staged(
            cast(bounce.0, Target::Object(first), [0, 1, 0, 0, 0, 0]),
            uses,
        ));
        g.pair();
        let hand = id(&g, a, NEEDLE, Hand);
        assert_ne!(hand, first);
        assert!(
            g.view(a)
                .state
                .own_hand
                .iter()
                .find(|o| o.id == hand)
                .unwrap()
                .chosen_name
                .is_none()
        );
        let (spell, _) = cast_needle(&mut g, a, "Forest", Mana::Green);
        let second = enter(&mut g, a, spell, "Fire", false);
        assert_ne!(first, second);
        record(&g, None, vec![]);
    }
}

#[test]
fn native_windows_through_both_seats() {
    let defs = definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/pithing-needle/windows.json"
    ))
    .unwrap();
    for w in &windows {
        for a in SEATS {
            let mut g = fixture(&defs, a, w);
            let (projection, illegal) = match w.name.as_str() {
                "mixed-karakas" => mixed_karakas(&mut g, a, w),
                "hand-channel" => hand_channel(&mut g, a, w),
                "named-static" => (named_static(&mut g, a, w), vec![]),
                "current-face" => current_face(&mut g, a, w),
                name => panic!("unexpected window {name}"),
            };
            record(&g, Some(&projection), illegal);
        }
    }
}
