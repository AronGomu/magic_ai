//! Both halves through the human and bot Session paths in both seats.
use super::*;
use mtg_core::game::{continuous::Duration, layers::Change};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

const CARD: &str = "Rough // Tumble";
const WINDOWS: &str = "fixtures/rough-tumble/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const TAMIYO: &str = "Tamiyo, Inquisitive Student";
const RED_BLUE: [u16; 6] = [0, 1, 0, 1, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    half: String,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
    response: Option<Reply>,
}

#[derive(Deserialize)]
struct Reply {
    card: String,
    target: String,
    mana: u16,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, cost, power, toughness, keywords) in [
        (
            "Invisible Stalker",
            mana_cost(1, Mana::Blue, 1),
            1,
            1,
            vec![],
        ),
        (
            "Burrenton Forge-Tender",
            mana_cost(0, Mana::White, 1),
            1,
            1,
            vec![],
        ),
        (
            "Giant Spider",
            mana_cost(3, Mana::Green, 1),
            2,
            4,
            vec![Keyword::Reach],
        ),
        (
            "Windreader Sphinx",
            mana_cost(5, Mana::Blue, 2),
            3,
            7,
            vec![Keyword::Flying],
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost,
                stats: Stats::Fixed { power, toughness },
                keywords: keywords.into_iter().collect(),
                abilities: Default::default(),
            },
        );
    }
    // These fixture companions use the printed characteristics and abilities
    // that can affect the prepared damage and response windows.
    defs.set_targeting_restrictions("Invisible Stalker", vec![TargetingRestriction::Hexproof])
        .unwrap();
    defs.set_targeting_restrictions(
        "Burrenton Forge-Tender",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Red].into(),
        )],
    )
    .unwrap();
    for (name, generic, changes) in [
        ("Jump", 0, vec![Change::Ability("Flying".into())]),
        (
            "Ovinize",
            1,
            vec![Change::RemoveAbilities, Change::BaseStats(0, 1)],
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Instant {
                cost: mana_cost(generic, Mana::Blue, 1),
                effect: Effect::ChangeCharacteristics {
                    target_type: Some(CardType::Creature),
                    changes,
                    duration: Duration::UntilCleanup,
                },
            },
        );
    }
    defs
}

fn mana_cost(generic: u16, color: Mana, amount: u16) -> ManaCost {
    let mut cost = ManaCost {
        generic,
        ..Default::default()
    };
    cost.required[color.index()] = amount;
    cost
}

fn hand(view: &View, card: &str) -> Id {
    view.state
        .own_hand
        .iter()
        .find(|o| o.card == card)
        .unwrap()
        .id
}

fn public(view: &View, card: &str, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == card && o.zone == zone)
        .unwrap()
        .id
}

fn payment(generic: u16) -> [u16; 6] {
    [0, generic, 0, 1, 0, 0]
}

fn announce(spell: Id, half: &str, payment: [u16; 6]) -> Action {
    Action::CastSplit {
        spell,
        half: half.into(),
        payment,
    }
}

fn priority(g: &Fixture<'_>, actor: Player, staged: bool) -> PriorityPrompt {
    let Some(Prompt::Priority(p)) = g.0.observe_for_payment(actor, staged).unwrap().prompt else {
        panic!("expected priority for {actor:?}");
    };
    p
}

fn options(g: &Fixture<'_>, actor: Player, card: Id, staged: bool) -> SplitCastPrompt {
    let Prompt::SplitCast(p) =
        g.0.query_for_payment(g.0.revision, actor, Query::SplitCast(card), staged)
            .unwrap()
    else {
        panic!("expected a split cast prompt");
    };
    p
}

fn sources(view: &View, land: &str, mana: Mana) -> Vec<ManaUse> {
    view.state
        .public_objects
        .iter()
        .filter(|o| o.card == land && o.controller == view.state.actor && o.zone == Battlefield)
        .map(|o| ManaUse { source: o.id, mana })
        .collect()
}

fn assert_characteristics(g: &Fixture<'_>, viewer: Player, object: Id, name: &str, value: u32) {
    let view = g.view(viewer);
    let info = &view.characteristics[&object];
    assert_eq!(info.name, name);
    assert_eq!(info.colors, [Color::Red].into());
    assert_eq!(info.types, [CardType::Sorcery].into());
    assert_eq!(view.mana_values[&object], value);
    let faces = g.game().object_faces(object).unwrap();
    assert_eq!(faces.original, CARD);
    assert_eq!(faces.effective, name);
    assert!(!faces.is_back_face_up());
}

fn stack_state(g: &Fixture<'_>, actor: Player, spell: Id, half: &str, paid: u16) -> Value {
    let view = g.view(actor);
    let entry = view.stack.iter().find(|s| s.object == spell).unwrap();
    let (amount, flying, mana_value) = if half == "Rough" {
        (2, false, 2)
    } else {
        (6, true, 6)
    };
    assert_eq!(
        entry.kind,
        SpellKind::Instructions {
            instructions: vec![Instruction::DamageEachCreatureByFlying { amount, flying }],
            x: None,
        }
    );
    for viewer in SEATS {
        assert_characteristics(g, viewer, spell, half, mana_value);
    }
    json!({"name": half, "mana_value": mana_value, "targets": 0, "mana_paid": paid})
}

fn public_state(view: &View, caster: Player) -> Value {
    let seats = [caster, caster.opponent()];
    let cards = |zone| {
        seats.map(|owner| {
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
    };
    let marked = seats.map(|owner| {
        view.state
            .public_objects
            .iter()
            .filter(|o| o.zone == Battlefield && o.owner == owner)
            .filter_map(|o| {
                let creature = view
                    .creatures
                    .iter()
                    .find(|c| c.object == o.id && c.damage > 0)?;
                Some((o.card.as_str(), creature.damage))
            })
            .collect::<BTreeMap<_, _>>()
    });
    json!({
        "battlefield": cards(Battlefield), "graveyard": cards(Graveyard), "exile": cards(Exile),
        "marked": marked, "life": seats.map(|seat| view.state.life[seat.index()]),
    })
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (view, other) in [(one, two), (two, one)] {
            for card in &other.state.own_hand {
                assert!(!view.characteristics.contains_key(&card.id));
                assert!(!view.mana_values.contains_key(&card.id));
            }
        }
    }
    if let Some(dir) = std::env::var_os("ROUGH_TUMBLE_RECORDINGS") {
        std::fs::write(
            Path::new(&dir).join(format!("{}.json", recording.case.name)),
            bytes,
        )
        .unwrap();
    }
    recording
}

fn permits(
    g: &Fixture<'_>,
    actor: Player,
    card: Id,
    half: &str,
    funding: &[ManaUse],
) -> ManaPaymentPrompt {
    let Prompt::ManaPayment(p) =
        g.0.query_for_payment(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(announce(card, half, [0; 6])),
                abilities: funding.to_vec(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected the locked mana cost");
    };
    p
}

fn native_window(defs: &Definitions, w: &Window, caster: Player) {
    let opponent = caster.opponent();
    let generic = defs[&w.half].mana_cost().unwrap().generic;
    let name = format!("{}-{caster:?}", w.name);
    let mut objects = vec![
        object(CARD, caster, Hand),
        object("Lightning Bolt", opponent, Hand),
        object("Swamp", caster, Library),
        object("Plains", opponent, Library),
        object("Mountain", caster, Battlefield),
    ];
    objects.extend((0..generic).map(|_| object("Island", caster, Battlefield)));
    for (seat, cards) in [
        (caster, &w.caster_battlefield),
        (opponent, &w.opponent_battlefield),
    ] {
        objects.extend(cards.iter().map(|card| object(card, seat, Battlefield)));
    }
    if let Some(reply) = &w.response {
        objects.push(object(&reply.card, opponent, Hand));
        objects.extend((0..reply.mana).map(|_| object("Island", opponent, Battlefield)));
    }
    let mut g = Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "Rough // Tumble windows v1".into(),
            file: WINDOWS.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let view = g.view(caster);
    let card = hand(&view, CARD);
    assert_eq!(view.state.own_hand.len(), 1);
    assert_characteristics(&g, caster, card, CARD, 8);
    let staged_priority = priority(&g, caster, true);
    assert_eq!(staged_priority.split_spells, [card]);
    assert!(!staged_priority.untargeted_spells.contains(&card));
    assert!(priority(&g, caster, false).split_spells.is_empty());

    let before = g.game().snapshot().clone();
    assert!(
        g.0.query_for_payment(g.0.revision + 1, caster, Query::SplitCast(card), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(g.0.revision, opponent, Query::SplitCast(card), true)
            .is_err()
    );
    let choice = options(&g, caster, card, true);
    assert_eq!(
        choice
            .halves
            .iter()
            .map(|half| (half.name.as_str(), &half.cost))
            .collect::<Vec<_>>(),
        [
            ("Rough", &mana_cost(1, Mana::Red, 1)),
            ("Tumble", &mana_cost(5, Mana::Red, 1))
        ]
    );
    let mut funding = sources(&view, "Mountain", Mana::Red);
    funding.extend(sources(&view, "Island", Mana::Blue));
    let locked = permits(&g, caster, card, &w.half, &funding);
    assert_eq!(locked.cost, mana_cost(generic, Mana::Red, 1));
    assert_eq!(locked.available, payment(generic));
    assert_eq!(g.game().snapshot(), &before);
    let revision = g.0.revision;
    for invalid in [
        announce(card, CARD, payment(generic)),
        announce(card, "Rough // Tumble fused", payment(generic)),
        Action::CastSpell {
            spell: card,
            payment: payment(generic),
        },
        announce(card, &w.half, payment(generic)),
        staged(
            announce(card, &w.half, [0, generic + 1, 0, 0, 0, 0]),
            funding.clone(),
        ),
        staged(
            announce(card, &w.half, payment(generic)),
            funding[..funding.len() - 1].to_vec(),
        ),
    ] {
        g.reject(caster, revision, invalid);
    }
    g.act(staged(
        announce(card, &w.half, payment(generic)),
        funding.clone(),
    ));
    let cast = g.view(caster);
    assert_eq!(cast.stack.len(), 1);
    assert_eq!(cast.mana[caster.index()], [0; 6]);
    assert!(cast.state.own_hand.is_empty());
    for mana in funding {
        assert!(
            cast.state
                .public_objects
                .iter()
                .any(|o| o.id == mana.source && o.tapped)
        );
    }
    let spell = cast.stack[0].object;
    assert_ne!(spell, card);
    assert!(g.game().object_faces(card).is_none());
    let mut projection = json!({
        "hand": {"name": CARD, "mana_value": 8, "count": 1},
        "cast": stack_state(&g, caster, spell, &w.half, generic + 1),
    });
    if let Some(reply) = &w.response {
        g.pass();
        let view = g.view(opponent);
        let target = if reply.card == "Counterspell" {
            spell
        } else {
            public(&view, &reply.target, Battlefield)
        };
        let action = cast_action(&view, &reply.card, target, reply.mana);
        g.act(staged(action, sources(&view, "Island", Mana::Blue)));
        g.pair();
        if reply.card != "Counterspell" {
            let fly = g.view(caster).characteristics[&target]
                .abilities
                .contains("Flying");
            assert_eq!(fly, reply.card == "Jump");
            projection["after_response_flying"] = json!(fly);
            g.pair();
        }
    } else {
        g.pair();
    }
    if w.name == "rough-simultaneous" {
        let Some(Prompt::Triggers(p)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("expected two simultaneous deaths to trigger for the opponent");
        };
        assert_eq!(p.abilities.len(), 2);
        g.act(Action::OrderTriggers {
            abilities: p.abilities.iter().map(|s| s.object).collect(),
        });
        let view = g.view(caster);
        assert!(view.stack.iter().all(|s| s.controller == opponent && matches!(
            &s.kind, SpellKind::TriggeredAbility { source_card, .. } if source_card == "Zulaport Cutthroat"
        )));
        projection["after_damage"] =
            json!({"death_triggers": view.stack.len(), "public": public_state(&view, caster)});
        g.pair();
        g.pair();
    }
    let done = g.view(caster);
    assert!(done.stack.is_empty());
    let zone = if w.name == "tumble-exiled" {
        Exile
    } else {
        Graveyard
    };
    let resolved = public(&done, CARD, zone);
    assert_ne!(resolved, spell);
    assert!(g.game().object_faces(spell).is_none());
    for viewer in SEATS {
        assert_characteristics(&g, viewer, resolved, CARD, 8);
    }
    let state = public_state(&done, caster);
    let (graveyard, marks) = match w.name.as_str() {
        "rough" => (
            json!([["Grizzly Bears", CARD], ["Invisible Stalker"]]),
            json!([{"Craw Wurm": 2}, {"Giant Spider": 2}]),
        ),
        "tumble" => (
            json!([[CARD, TAMIYO], ["Murktide Regent"]]),
            json!([{}, {"Windreader Sphinx": 6}]),
        ),
        "rough-gains-flying" => (
            json!([[CARD], ["Invisible Stalker", "Jump"]]),
            json!([{}, {"Giant Spider": 2}]),
        ),
        "tumble-loses-flying" => (
            json!([[CARD], ["Murktide Regent", "Ovinize"]]),
            json!([{}, {}]),
        ),
        "rough-simultaneous" => (
            json!([
                ["Grizzly Bears", CARD],
                ["Grizzly Bears", "Zulaport Cutthroat"]
            ]),
            json!([{}, {}]),
        ),
        "tumble-countered" => (json!([[CARD], ["Counterspell"]]), json!([{}, {}])),
        "tumble-exiled" => (json!([[], []]), json!([{}, {}])),
        _ => panic!("missing assertions for {}", w.name),
    };
    assert_eq!(state["graveyard"], graveyard);
    assert_eq!(state["marked"], marks);
    assert_eq!(
        state["life"],
        if w.name == "rough-simultaneous" {
            json!([18, 22])
        } else {
            json!([20, 20])
        }
    );
    projection["final"] = state;
    projection["departed"] = json!({"name": CARD, "mana_value": 8});
    let record = replay(&g);
    let mut altered = record.clone();
    altered.case.decisions[0].action = staged(
        announce(
            card,
            if w.half == "Rough" { "Tumble" } else { "Rough" },
            payment(generic),
        ),
        sources(&view, "Mountain", Mana::Red)
            .into_iter()
            .chain(sources(&view, "Island", Mana::Blue))
            .collect(),
    );
    assert!(rules::verify(&altered, defs).is_err());
    if let Some(dir) = std::env::var_os("ROUGH_TUMBLE_PROJECTIONS") {
        std::fs::write(
            Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&projection).unwrap(),
        )
        .unwrap();
    }
}

fn cast_action(view: &View, card: &str, target: Id, blue: u16) -> Action {
    cast(
        hand(view, card).0,
        Target::Object(target),
        [0, blue, 0, 0, 0, 0],
    )
}

#[test]
fn authored_native_windows_replay_in_both_seats() {
    let defs = definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/rough-tumble/windows.json"
    ))
    .unwrap();
    for w in windows {
        for caster in SEATS {
            native_window(&defs, &w, caster);
        }
    }
}

#[test]
fn split_bot_funds_the_useful_half_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        for (half, target, generic) in [("Rough", "Grizzly Bears", 1), ("Tumble", TAMIYO, 5)] {
            let opponent = caster.opponent();
            let mut objects = vec![
                object(CARD, caster, Hand),
                object(CARD, opponent, Hand),
                object("Mountain", caster, Battlefield),
                object(target, opponent, Battlefield),
            ];
            objects.extend((0..generic).map(|_| object("Island", caster, Battlefield)));
            let mut g = Fixture::new(
                &defs,
                &format!("rough-tumble-bot-{half}-{caster:?}"),
                caster,
                [20; 2],
                objects,
            );
            let view = g.view(caster);
            let mut uses = sources(&view, "Mountain", Mana::Red);
            uses.extend(sources(&view, "Island", Mana::Blue));
            g.bot(&staged(announce(Id(1), half, payment(generic)), uses));
            let spell = g.top(caster);
            stack_state(&g, caster, spell, half, generic + 1);
            g.pass();
            let revision = g.0.revision;
            let query = |id| {
                g.0.query_for_payment(revision, opponent, Query::SplitCast(id), true)
            };
            assert_eq!(query(Id(2)), Err(Error::Timing.to_string()));
            assert_eq!(query(Id(1)), query(Id(999)));
            g.reject(opponent, revision, announce(Id(2), "Rough", RED_BLUE));
            g.pass();
            let view = g.view(caster);
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.card == target)
                    .unwrap()
                    .zone,
                Graveyard
            );
            replay(&g);
        }
    }
}

#[test]
fn chosen_name_taxes_only_that_half_and_hidden_cards_are_not_queryable() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert_eq!(defs.names(CARD).collect::<Vec<_>>(), ["Rough", "Tumble"]);
    assert!(defs.can_name_card("Rough") && defs.can_name_card("Tumble"));
    assert!(!defs.can_name_card(CARD));
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("rough-tumble-name-tax-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object(CARD, caster, Hand),
                object("Disruptor Flute", caster, Hand),
                object("Island", caster, Battlefield),
                object("Island", caster, Battlefield),
                object("Mountain", caster, Battlefield),
                object("Island", caster, Battlefield),
                object(CARD, opponent, Library),
            ],
        );
        let library = g.game().object_faces(Id(7)).unwrap();
        assert_eq!(library.mana_value(&defs), 8);
        for viewer in SEATS {
            assert!(!g.view(viewer).characteristics.contains_key(&Id(7)));
        }
        g.act(staged(
            Action::CastSpell {
                spell: Id(2),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(3, Mana::Blue), use_mana(4, Mana::Blue)],
        ));
        assert_eq!(
            g.0.query_for_payment(g.0.revision, caster, Query::SplitCast(Id(1)), true),
            Err(Error::Timing.to_string())
        );
        g.pass();
        let query = |id| {
            g.0.query_for_payment(g.0.revision, opponent, Query::SplitCast(id), true)
        };
        assert_eq!(query(Id(1)), Err(Error::IllegalObject.to_string()));
        assert_eq!(query(Id(1)), query(Id(999)));
        g.reject(opponent, g.0.revision, announce(Id(1), "Rough", RED_BLUE));
        g.pass();
        let name = |name: &str| Action::Resolve {
            choice: ResolutionChoice::NameCard { name: name.into() },
        };
        g.reject(caster, g.0.revision, name(CARD));
        g.act(name("Tumble"));
        let p = options(&g, caster, Id(1), true);
        assert_eq!(p.halves[0].cost, mana_cost(1, Mana::Red, 1));
        assert_eq!(p.halves[1].cost, mana_cost(8, Mana::Red, 1));
        let locked = permits(&g, caster, Id(1), "Tumble", &[]);
        assert_eq!(locked.cost, p.halves[1].cost);
        tap(&mut g, 5, Mana::Red);
        tap(&mut g, 6, Mana::Blue);
        let pooled = options(&g, caster, Id(1), false);
        assert_eq!(pooled.halves, p.halves[..1]);
        g.reject(caster, g.0.revision, announce(Id(1), "Tumble", RED_BLUE));
        g.act(announce(Id(1), "Rough", RED_BLUE));
        let spell = g.top(caster);
        stack_state(&g, caster, spell, "Rough", 2);
        g.pair();
        let record = replay(&g);
        assert!(
            record
                .checkpoints
                .iter()
                .any(|c| c.split_cast_prompts == [pooled.clone()])
        );
    }
}

#[test]
fn a_card_copy_offers_both_halves_and_a_spell_copy_keeps_the_chosen_half() {
    let mut defs = definitions();
    const ENABLER: &str = "Copy from graveyard fixture";
    defs.insert(
        ENABLER.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    defs.insert(
        "Twincast".into(),
        Definition::Instant {
            cost: mana_cost(0, Mana::Blue, 2),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("rough-tumble-copies-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object(ENABLER, caster, Hand),
                object(CARD, opponent, Graveyard),
                object("Twincast", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
                object("Windreader Sphinx", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        g.act(cast(1, Target::Object(Id(2)), [0; 6]));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(p))) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected a card copy casting decision");
        };
        let Some(CardCopyOptions::Split(options)) = p.options else {
            panic!("expected both split halves");
        };
        assert_eq!(
            options
                .halves
                .iter()
                .map(|half| (half.name.as_str(), half.cost.is_zero()))
                .collect::<Vec<_>>(),
            [("Rough", true), ("Tumble", true)]
        );
        assert_characteristics(&g, caster, p.copy, CARD, 8);
        let choice = |spell| Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(announce(spell, "Tumble", [0; 6]))),
            },
        };
        g.reject(caster, g.0.revision, choice(p.original));
        g.act(choice(p.copy));
        let spell = g.top(caster);
        stack_state(&g, caster, spell, "Tumble", 0);
        assert_eq!(
            g.view(caster).stack[0].cost_choice,
            Some(CastCostChoice::WithoutManaCost)
        );
        g.pass();
        g.act(staged(
            cast(3, Target::Object(spell), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(4, Mana::Blue), use_mana(5, Mana::Blue)],
        ));
        g.pair();
        let view = g.view(caster);
        let [first, copy] = view.stack.as_slice() else {
            panic!("expected two Tumble spells");
        };
        assert_eq!(first.object, spell);
        assert_eq!(copy.kind, first.kind);
        assert_ne!(copy.object, spell);
        assert_eq!(copy.controller, opponent);
        assert_eq!(view.characteristics[&copy.object].name, "Tumble");
        assert_eq!(view.mana_values[&copy.object], 6);
        assert_eq!(
            g.game().object_faces(copy.object).unwrap().original,
            "Tumble"
        );
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == copy.object && o.spell_copy && !o.card_copy)
        );
        g.pair();
        assert_eq!(
            g.view(caster)
                .creatures
                .iter()
                .find(|o| o.object == Id(6))
                .unwrap()
                .damage,
            6
        );
        g.pair();
        let final_view = g.view(caster);
        assert_eq!(public(&final_view, CARD, Graveyard), Id(2));
        assert_eq!(public(&final_view, "Grizzly Bears", Battlefield), Id(7));
        assert!(public(&final_view, "Windreader Sphinx", Graveyard) != Id(6));
        assert!(
            !final_view
                .state
                .public_objects
                .iter()
                .any(|o| o.spell_copy || o.card_copy)
        );
        replay(&g);
    }
}

#[test]
fn a_half_can_be_named_but_cannot_enter_setup_or_a_development_deck() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    config.setup.decks[0].main.insert("Forest".into(), 55);
    config.setup.decks[0].main.insert(CARD.into(), 1);
    assert!(Session::development(config.clone(), &defs, [Control::Human; 2]).is_ok());
    for half in ["Rough", "Tumble"] {
        let mut bad_deck = config.clone();
        bad_deck.setup.decks[0].main.insert("Forest".into(), 54);
        bad_deck.setup.decks[0].main.insert(half.into(), 1);
        assert!(Session::development(bad_deck, &defs, [Control::Human; 2]).is_err());
        assert!(
            Game::with_turns(
                &defs,
                &Setup {
                    active: Player::One,
                    life: [20; 2],
                    objects: vec![object(half, Player::One, Hand)],
                }
            )
            .is_err()
        );
    }
}

#[test]
fn dauthi_exile_permission_casts_either_half_for_free() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (caster, half, mana_value) in [(Player::One, "Rough", 2), (Player::Two, "Tumble", 6)] {
        let owner = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("rough-tumble-free-play-{half}-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Thoughtseize", caster, Hand),
                object(CARD, owner, Hand),
                object("Dauthi Voidwalker", caster, Battlefield),
                object("Swamp", caster, Battlefield),
            ],
        );
        g.act(staged(
            cast(1, Target::Player(owner), [0, 0, 1, 0, 0, 0]),
            vec![use_mana(4, Mana::Black)],
        ));
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::Discard { card: Some(Id(2)) },
        });
        let exile = public(&g.view(caster), CARD, Exile);
        assert_characteristics(&g, caster, exile, CARD, 8);
        g.reject(caster, g.0.revision, announce(exile, half, [0; 6]));
        g.act(Action::ActivateSacrifice {
            source: Id(3),
            sacrifice: Id(3),
            payment: [0; 6],
        });
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::ExilePlayPermission { card: exile },
        });
        let choices = options(&g, caster, exile, false);
        assert_eq!(choices.halves.len(), 2);
        assert!(choices.halves.iter().all(|half| half.cost.is_zero()));
        g.act(announce(exile, half, [0; 6]));
        let spell = g.top(caster);
        assert_characteristics(&g, owner, spell, half, mana_value);
        let view = g.view(caster);
        assert_eq!(view.stack[0].controller, caster);
        assert_eq!(
            view.stack[0].cost_choice,
            Some(CastCostChoice::WithoutManaCost)
        );
        assert!(view.exile_play_permissions.is_empty());
        g.pair();
        let view = g.view(caster);
        let grave = public(&view, CARD, Graveyard);
        assert_characteristics(&g, owner, grave, CARD, 8);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == grave && o.owner == owner)
        );
        replay(&g);
    }
}
