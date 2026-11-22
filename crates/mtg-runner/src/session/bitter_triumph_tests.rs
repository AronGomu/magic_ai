//! Both printed Bitter Triumph costs through normal Session prompts and replay.
use super::*;
use mtg_core::{
    CounterKind,
    game::{continuous::Duration, layers::Change},
};
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Bitter Triumph";
const BEARS: &str = "Grizzly Bears";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];
const PRINTED: [u16; 6] = [0, 0, 1, 0, 1, 0];

#[derive(Deserialize, PartialEq, Eq)]
enum Payment {
    Discard,
    Life,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    #[serde(default)]
    caster: Vec<(String, Zone)>,
    opponent: Vec<(String, Zone)>,
    discard: Option<String>,
    target: String,
    targets: Vec<String>,
    cost_options: Vec<String>,
    pay: Option<Payment>,
    life: Option<i32>,
    #[serde(default)]
    off_turn: bool,
    response: Option<String>,
    end_zone: Zone,
}

fn base_objects(caster: Player) -> Vec<SetupObject> {
    vec![
        object(CARD, caster, Hand),
        object("Island", caster, Library),
        object("Mountain", caster.opponent(), Library),
        object("Brainstorm", caster.opponent(), Hand),
        object("Swamp", caster, Battlefield),
        object("Forest", caster, Battlefield),
    ]
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    caster: Player,
    active: Player,
    life: i32,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    let mut totals = [20; 2];
    totals[caster.index()] = life;
    Fixture::with_source(
        defs,
        active,
        totals,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Bitter Triumph v1".into(),
            file: file!().into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, name: &str, zone: Zone) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.card == name && o.zone == zone)
        .unwrap_or_else(|| panic!("{name} is absent from {zone:?}"))
        .id
}

fn cast_cost(spell: Id, target: Id, additional: AdditionalPayment, payment: [u16; 6]) -> Action {
    Action::CastPaid {
        spell,
        target: Target::Object(target),
        payment: CastPayment::ManaAndAdditional {
            additional,
            payment,
        },
    }
}

fn funding(
    g: &Fixture<'_>,
    caster: Player,
    announcement: &Action,
    abilities: &[ManaUse],
) -> Result<ManaPaymentPrompt, String> {
    let snapshot = g.game().snapshot().clone();
    let before = g.0.inspect().unwrap();
    let query = Query::ManaPayment {
        action: Box::new(announcement.clone()),
        abilities: abilities.to_vec(),
    };
    assert!(
        g.0.query_for_payment(g.0.revision, caster.opponent(), query.clone(), true)
            .is_err()
    );
    let prompt = g.0.query_for_payment(g.0.revision, caster, query, true);
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    prompt.map(|prompt| {
        let Prompt::ManaPayment(prompt) = prompt else {
            panic!("expected a funding prompt")
        };
        prompt
    })
}

fn board(g: &Fixture<'_>, caster: Player, target: Id) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let permanent = view
        .characteristics
        .get(&target)
        .filter(|o| o.zone == Battlefield);
    let names = |zone| {
        seats.map(|owner| {
            let mut names = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.clone())
                .collect::<Vec<_>>();
            names.sort_unstable();
            names
        })
    };
    json!({
        "life": seats.map(|p| view.state.life[p.index()]),
        "hand_sizes": seats.map(|p| view.state.hand_sizes[p.index()]),
        "target_present": permanent.is_some(),
        "target_tapped": view.state.public_objects.iter()
            .any(|o| o.id == target && o.zone == Battlefield && o.tapped),
        "target_creature": permanent.is_some_and(|o| o.types.contains(&CardType::Creature)),
        "target_planeswalker": permanent.is_some_and(|o| o.types.contains(&CardType::Planeswalker)),
        "graveyard": names(Graveyard),
        "exile": names(Exile),
        "stack_size": view.stack.len(),
    })
}

fn write(variable: &str, name: &str, data: &impl Serialize) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(
            Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_vec(data).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (view, other) in [(one, two), (two, one)] {
            for id in [Id(2), Id(3)]
                .into_iter()
                .filter(|id| !view.state.own_hand.iter().any(|o| o.id == *id))
                .chain(other.state.own_hand.iter().map(|o| o.id))
            {
                assert_no_private_id(view, id);
            }
        }
    }
    for (index, decision) in &g.1 {
        assert_eq!(record.case.decisions[*index], *decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    write("TRIUMPH_RECORDINGS", &record.case.name, &record);
    record
}

fn fixture_only(defs: &mut Definitions) {
    defs.insert(
        "Angel of Jubilation".into(),
        Definition::Creature {
            cost: ManaCost {
                required: [3, 0, 0, 0, 0, 0],
                generic: 1,
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 3,
                toughness: 3,
            },
            additional_types: Default::default(),
            keywords: [Keyword::Flying].into(),
            abilities: CreatureAbilities {
                static_abilities: [StaticAbility::PlayersCantPayLife].into(),
                ..Default::default()
            },
        },
    );
    let mut green = ManaCost::default();
    green.required[Mana::Green.index()] = 1;
    defs.insert(
        "Mending Touch".into(),
        Definition::Instant {
            cost: green,
            effect: Effect::RegeneratePermanent,
        },
    );
}

fn respond(g: &mut Fixture<'_>, caster: Player, target: Id, response: &str) {
    g.pass();
    let view = g.view(caster);
    let (land, mana) = match response {
        "Swords to Plowshares" => ("Plains", Mana::White),
        "Veil of Summer" | "Mending Touch" => ("Forest", Mana::Green),
        _ => unreachable!(),
    };
    let source = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == land && o.zone == Battlefield && o.controller == caster)
        .unwrap()
        .id;
    let spell = find(&view, response, Hand);
    let mut payment = ZERO;
    payment[mana.index()] = 1;
    let action = if response == "Veil of Summer" {
        Action::CastSpell { spell, payment }
    } else {
        cast(spell.0, Target::Object(target), payment)
    };
    g.act(staged(action, vec![use_mana(source.0, mana)]));
    g.pair();
}

fn run_window(defs: &Definitions, caster: Player, w: &Window) {
    let other = caster.opponent();
    let mut objects = base_objects(caster);
    for (seat, entries) in [(caster, &w.caster), (other, &w.opponent)] {
        objects.extend(entries.iter().map(|(name, zone)| object(name, seat, *zone)));
    }
    if let Some(name) = &w.discard {
        objects.push(object(name, caster, Hand));
    }
    if let Some(response) = &w.response {
        objects.push(object(response, other, Hand));
    }
    let initial_life = w.life.unwrap_or(20);
    let mut g = fixture(
        defs,
        &w.name,
        caster,
        if w.off_turn { other } else { caster },
        initial_life,
        objects,
    );
    if w.off_turn {
        g.pass();
    }
    let view = g.view(caster);
    let spell = find(&view, CARD, Hand);
    let target = find(&view, &w.target, Battlefield);
    let discard = w.discard.as_ref().map(|name| find(&view, name, Hand));
    let wrong_hand = find(&g.view(other), "Brainstorm", Hand);
    let revision = g.0.revision;
    let mut projection = json!({ "initial": board(&g, caster, target) });
    let priority = g.game().priority_prompt_for_payment(caster, true).unwrap();
    assert_eq!(priority.spells.contains(&spell), w.pay.is_some());
    let single = cast_cost(spell, target, AdditionalPayment::PayLife, PRINTED);
    for action in [
        cast(spell.0, Target::Object(target), PRINTED),
        alternative(spell.0, target, AlternativePayment::PayLife),
        cast_cost(
            spell,
            target,
            AdditionalPayment::Discard { card: spell },
            PRINTED,
        ),
        cast_cost(
            spell,
            target,
            AdditionalPayment::Discard { card: wrong_hand },
            PRINTED,
        ),
        cast_cost(
            spell,
            target,
            AdditionalPayment::Discard { card: Id(2) },
            PRINTED,
        ),
        cast_cost(
            spell,
            target,
            AdditionalPayment::Discard { card: Id(u64::MAX) },
            PRINTED,
        ),
    ] {
        g.reject(caster, revision, action);
    }

    if let Some(pay) = &w.pay {
        let prompt = g.query_cast(caster, spell);
        let options = prompt.discard_or_life.as_ref().unwrap();
        assert_eq!(
            options.discard_candidates,
            discard.into_iter().collect::<Vec<_>>()
        );
        let offered: Vec<_> = [
            (!options.discard_candidates.is_empty(), "Discard"),
            (options.life.is_some(), "Life"),
        ]
        .into_iter()
        .filter_map(|(can_pay, name)| can_pay.then_some(name))
        .collect();
        assert_eq!(offered, w.cost_options);
        assert_eq!(options.life, offered.contains(&"Life").then_some(3));
        assert!(prompt.alternative.is_none() && !prompt.mana_payable);
        assert_eq!(prompt.target_count, TargetCount::default());
        let mut targets = prompt
            .targets
            .iter()
            .map(|target| {
                let Target::Object(id) = target else {
                    panic!("expected a permanent target")
                };
                view.characteristics[id].name.clone()
            })
            .collect::<Vec<_>>();
        targets.sort_unstable();
        assert_eq!(targets, w.targets);
        projection["targets"] = json!(targets);
        projection["cost_options"] = json!(offered);

        let additional = match pay {
            Payment::Discard => AdditionalPayment::Discard {
                card: discard.unwrap(),
            },
            Payment::Life => AdditionalPayment::PayLife,
        };
        let announcement = cast_cost(spell, target, additional, ZERO);
        let life_paid = (*pay == Payment::Life).then_some(3);
        let mut abilities = vec![use_mana(find(&view, "Swamp", Battlefield).0, Mana::Black)];
        let caster_forest = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Forest" && o.zone == Battlefield && o.controller == caster)
            .unwrap();
        abilities.push(use_mana(caster_forest.id.0, Mana::Green));
        let mut payment = PRINTED;
        let taxed = w.name == "mana-tax";
        if taxed {
            abilities.push(use_mana(find(&view, "Mountain", Battlefield).0, Mana::Red));
            payment[Mana::Red.index()] = 1;
        }
        assert_eq!(prompt.cost.generic, if taxed { 2 } else { 1 });
        let preview = funding(&g, caster, &announcement, &abilities).unwrap();
        assert_eq!(preview.available, payment);
        assert_eq!(preview.cost, prompt.cost);
        assert_eq!(preview.life, life_paid);
        if options.life.is_none() {
            assert!(funding(&g, caster, &single, &abilities).is_err());
            g.reject(caster, revision, staged(single.clone(), abilities.clone()));
        }
        let funded = staged(
            announcement.clone().with_mana_allocation(payment).unwrap(),
            abilities.clone(),
        );
        g.reject(other, revision, funded.clone());
        if revision > 0 {
            g.reject(caster, revision - 1, funded.clone());
        }
        g.reject(
            caster,
            revision,
            announcement.clone().with_mana_allocation(payment).unwrap(),
        );
        g.reject(
            caster,
            revision,
            staged(announcement.clone(), abilities.clone()),
        );
        g.reject(
            caster,
            revision,
            staged(
                announcement.clone().with_mana_allocation(payment).unwrap(),
                abilities[..abilities.len() - 1].to_vec(),
            ),
        );
        g.reject(
            caster,
            revision,
            staged(
                cast_cost(spell, abilities[0].source, additional, payment),
                abilities,
            ),
        );
        g.act(funded.clone());
        g.reject(caster, g.0.revision, funded);

        let after = g.view(caster);
        let [stack] = &after.stack[..] else {
            panic!("expected Bitter Triumph on stack")
        };
        assert_eq!(stack.controller, caster);
        assert_ne!(stack.object, spell);
        assert_eq!(
            stack.cost_choice,
            Some(CastCostChoice::DiscardOrLife {
                life_paid,
                without_mana_cost: false,
            })
        );
        assert!(matches!(stack.kind, SpellKind::Targeted {
            target: Target::Object(chosen), effect: Effect::DestroyPermanentWithTypes { .. }
        } if chosen == target));
        assert_eq!(after.mana[caster.index()], ZERO);
        for after in [&after, &g.view(other)] {
            assert_eq!(after.mana_values[&stack.object], 2);
            assert_eq!(
                after.characteristics[&stack.object].types,
                [CardType::Instant].into()
            );
            assert_eq!(
                after.characteristics[&stack.object].colors,
                [Color::Black].into()
            );
            assert_eq!(
                after.state.life[caster.index()],
                initial_life - i32::from(life_paid.unwrap_or(0))
            );
            assert_no_private_id(after, spell);
            if let Some(id) = discard
                && (*pay == Payment::Discard || after.state.actor == other)
            {
                assert_no_private_id(after, id);
            }
        }
        if *pay == Payment::Discard {
            let zone = if w.end_zone == Exile && w.response.is_none() {
                Exile
            } else {
                Graveyard
            };
            assert_ne!(
                find(&after, w.discard.as_ref().unwrap(), zone),
                discard.unwrap()
            );
        }
        projection["cast"] = json!({
            "board": board(&g, caster, target),
            "mana_value": after.mana_values[&stack.object],
            "mana_paid": payment.into_iter().sum::<u16>(),
            "black_paid": payment[Mana::Black.index()],
            "life_paid": initial_life - after.state.life[caster.index()],
            "target_controller": if after.characteristics[&target].controller == caster { "caster" } else { "opponent" },
        });
        if let Some(response) = &w.response {
            respond(&mut g, other, target, response);
            assert_eq!(g.top(caster), stack.object);
            projection["after_response"] = board(&g, caster, target);
        }
        g.pair();
        let view = g.view(caster);
        let replacement = w.name == "discard-and-destroy-into-exile";
        let spell_zone = if replacement { Exile } else { Graveyard };
        assert_ne!(find(&view, CARD, spell_zone), stack.object);
        if replacement {
            for name in [CARD, BEARS, w.discard.as_ref().unwrap()] {
                let id = find(&view, name, Exile);
                assert_eq!(
                    view.state
                        .public_objects
                        .iter()
                        .find(|o| o.id == id)
                        .unwrap()
                        .counters
                        .get(&CounterKind::Void),
                    Some(&1)
                );
            }
        }
    } else {
        let query = Query::TargetedCast(spell);
        assert!(
            g.0.query_for_payment(revision, caster, query, true)
                .is_err()
        );
        g.reject(caster, revision, single);
        assert_eq!(find(&g.view(caster), CARD, Hand), spell);
        projection["cast_offered"] = json!(priority.spells.contains(&spell));
        projection["cost_options"] = json!([]);
    }

    let view = g.view(caster);
    assert!(view.stack.is_empty());
    assert_eq!(
        find(&view, &w.target, w.end_zone) == target,
        w.end_zone == Battlefield
    );
    projection["settled"] = board(&g, caster, target);
    let record = replay(&g);
    write("TRIUMPH_PROJECTIONS", &record.case.name, &projection);
    if w.name == "discard-creature" && caster == Player::One {
        let index = record
            .case
            .decisions
            .iter()
            .position(|d| matches!(d.action, Action::PayWithManaAbilities { .. }))
            .unwrap();
        let Action::PayWithManaAbilities { abilities, .. } = &record.case.decisions[index].action
        else {
            unreachable!()
        };
        for (name, target, additional) in [
            (
                "opponent-discard",
                target,
                AdditionalPayment::Discard { card: wrong_hand },
            ),
            ("switched-cost", target, AdditionalPayment::PayLife),
            (
                "wrong-target",
                find(&view, "Swamp", Battlefield),
                AdditionalPayment::PayLife,
            ),
        ] {
            let mut tampered = record.clone();
            tampered.case.decisions[index].action = staged(
                cast_cost(spell, target, additional, PRINTED),
                abilities.clone(),
            );
            write("TRIUMPH_REJECTED", name, &tampered);
            assert!(rules::verify(&tampered, defs).is_err());
        }
        let mut tampered = record;
        tampered.checkpoints[index + 1].observations[other.index()]
            .state
            .life[caster.index()] -= 3;
        write("TRIUMPH_REJECTED", "second-seat-life", &tampered);
        assert!(rules::verify(&tampered, defs).is_err());
    }
}

#[test]
fn paired_native_windows_and_strict_replays() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut extended = mtg_cards::negation_companion_definitions();
    fixture_only(&mut extended);
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/bitter-triumph/windows.json"
    ))
    .unwrap();
    for window in &windows {
        let catalogue = if matches!(
            window.name.as_str(),
            "mana-tax" | "life-prohibited" | "regeneration"
        ) {
            &extended
        } else {
            &defs
        };
        for caster in SEATS {
            run_window(catalogue, caster, window);
        }
    }
}

#[test]
fn ordinary_bot_can_fund_both_costs_and_avoids_lethal_payment() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        for (name, life, has_discard) in [
            ("bot-discard", 2, true),
            ("bot-life", 20, false),
            ("bot-lethal-avoided", 3, false),
        ] {
            let mut objects = base_objects(caster);
            objects.push(object(BEARS, caster.opponent(), Battlefield));
            if has_discard {
                objects.push(object("Ponder", caster, Hand));
                objects.push(object("Counterspell", caster, Hand));
            }
            let mut g = fixture(&defs, name, caster, caster, life, objects);
            let view = g.view(caster);
            let target = find(&view, BEARS, Battlefield);
            let spell = find(&view, CARD, Hand);
            let abilities = vec![
                use_mana(find(&view, "Swamp", Battlefield).0, Mana::Black),
                use_mana(find(&view, "Forest", Battlefield).0, Mana::Green),
            ];
            if life == 3 {
                for ability in abilities {
                    tap(&mut g, ability.source.0, ability.mana);
                }
                assert!(g.game().cast_prompt(caster, spell).unwrap().mana_payable);
                g.bot(&Action::Pass);
                assert!(g.view(caster).stack.is_empty());
            } else {
                let additional = if has_discard {
                    AdditionalPayment::Discard {
                        card: find(&view, "Ponder", Hand),
                    }
                } else {
                    AdditionalPayment::PayLife
                };
                g.bot(&staged(
                    cast_cost(spell, target, additional, PRINTED),
                    abilities,
                ));
                g.pair();
                assert_ne!(find(&g.view(caster), BEARS, Graveyard), target);
            }
            replay(&g);
        }
    }
}

#[test]
fn funding_rechecks_life_and_resolution_rechecks_current_types() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Pain source".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Black],
                amount: 1,
                cost: ManaActivationCost::Tap,
                damage_controller: 1,
            },
        },
    );
    let mut red = ManaCost::default();
    red.required[Mana::Red.index()] = 1;
    defs.insert(
        "Type change".into(),
        Definition::Instant {
            cost: red,
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![Change::Types {
                    add: [CardType::Artifact].into(),
                    remove: [CardType::Creature].into(),
                }],
                duration: Duration::UntilCleanup,
            },
        },
    );
    for caster in SEATS {
        let other = caster.opponent();
        let mut objects = base_objects(caster);
        objects.extend([
            object("Pain source", caster, Battlefield),
            object("Ponder", caster, Hand),
            object(BEARS, other, Battlefield),
            object("Type change", other, Hand),
            object("Mountain", other, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            "funding-life-and-type-recheck",
            caster,
            caster,
            3,
            objects,
        );
        let view = g.view(caster);
        let spell = find(&view, CARD, Hand);
        let target = find(&view, BEARS, Battlefield);
        let discard = find(&view, "Ponder", Hand);
        let announcement = cast_cost(spell, target, AdditionalPayment::PayLife, PRINTED);
        assert_eq!(
            g.query_cast(caster, spell).discard_or_life.unwrap().life,
            Some(3)
        );
        let abilities = vec![
            use_mana(find(&view, "Pain source", Battlefield).0, Mana::Black),
            use_mana(find(&view, "Forest", Battlefield).0, Mana::Green),
        ];
        assert!(funding(&g, caster, &announcement, &abilities).is_err());
        g.reject(
            caster,
            g.0.revision,
            staged(announcement, abilities.clone()),
        );
        let action = cast_cost(
            spell,
            target,
            AdditionalPayment::Discard { card: discard },
            PRINTED,
        );
        g.act(staged(action, abilities));
        assert_eq!(g.view(caster).state.life[caster.index()], 2);

        g.pass();
        let view = g.view(other);
        g.act(staged(
            cast(
                find(&view, "Type change", Hand).0,
                Target::Object(target),
                [0, 0, 0, 1, 0, 0],
            ),
            vec![use_mana(find(&view, "Mountain", Battlefield).0, Mana::Red)],
        ));
        g.pair();
        assert_eq!(
            g.view(caster).characteristics[&target].types,
            [CardType::Artifact].into()
        );
        g.pair();
        let end = g.view(caster);
        assert_eq!(find(&end, BEARS, Battlefield), target);
        assert_eq!(public(&end, CARD, Graveyard), 1);
        assert_eq!(public(&end, "Ponder", Graveyard), 1);
        replay(&g);
    }
}

#[test]
fn exactly_three_life_is_payable_and_prevents_the_spell_from_resolving() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let mut objects = base_objects(caster);
        objects.push(object(BEARS, caster.opponent(), Battlefield));
        let mut g = fixture(&defs, "lethal-life", caster, caster, 3, objects);
        let view = g.view(caster);
        let target = find(&view, BEARS, Battlefield);
        let spell = find(&view, CARD, Hand);
        assert_eq!(
            g.query_cast(caster, spell).discard_or_life.unwrap().life,
            Some(3)
        );
        g.act(staged(
            cast_cost(spell, target, AdditionalPayment::PayLife, PRINTED),
            vec![
                use_mana(find(&view, "Swamp", Battlefield).0, Mana::Black),
                use_mana(find(&view, "Forest", Battlefield).0, Mana::Green),
            ],
        ));
        let end = g.view(caster);
        assert_eq!(end.state.life[caster.index()], 0);
        assert_eq!(end.progress, Progress::Winner(caster.opponent()));
        assert_eq!(find(&end, BEARS, Battlefield), target);
        replay(&g);
    }
}

#[test]
fn free_cast_permission_waives_only_the_printed_mana_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let owner = caster.opponent();
        for (name, life, additional) in [
            ("free-cast-blocked", 2, None),
            ("free-cast-life", 20, Some(AdditionalPayment::PayLife)),
        ] {
            let mut objects = base_objects(owner);
            objects.remove(3); // Give the eventual free caster no discard candidate.
            objects.extend([
                object("Dauthi Voidwalker", caster, Battlefield),
                object(BEARS, owner, Battlefield),
                object("Chandra, Chill of Compliance", owner, Battlefield),
            ]);
            let mut g = fixture(&defs, name, caster, owner, life, objects);
            let view = g.view(owner);
            let spell = find(&view, CARD, Hand);
            let bears = find(&view, BEARS, Battlefield);
            let planeswalker = find(&view, "Chandra, Chill of Compliance", Battlefield);
            g.act(staged(
                cast_cost(spell, bears, AdditionalPayment::PayLife, PRINTED),
                vec![
                    use_mana(find(&view, "Swamp", Battlefield).0, Mana::Black),
                    use_mana(find(&view, "Forest", Battlefield).0, Mana::Green),
                ],
            ));
            g.pair();
            g.pass();
            let view = g.view(caster);
            let exiled = find(&view, CARD, Exile);
            let source = find(&view, "Dauthi Voidwalker", Battlefield);
            g.act(Action::ActivateSacrifice {
                source,
                sacrifice: source,
                payment: ZERO,
            });
            g.pair();
            g.act(Action::Resolve {
                choice: ResolutionChoice::ExilePlayPermission { card: exiled },
            });
            if g.game().decision_actor() == Some(owner) {
                g.pass();
            }
            let revision = g.0.revision;
            g.reject(
                caster,
                revision,
                cast(exiled.0, Target::Object(planeswalker), ZERO),
            );
            if let Some(additional) = additional {
                let prompt = g.query_cast(caster, exiled);
                assert!(prompt.cost.is_zero());
                assert_eq!(prompt.discard_or_life.unwrap().life, Some(3));
                g.act(cast_cost(exiled, planeswalker, additional, ZERO));
                assert_eq!(
                    g.view(caster).stack[0].cost_choice,
                    Some(CastCostChoice::DiscardOrLife {
                        life_paid: Some(3),
                        without_mana_cost: true,
                    })
                );
                g.pair();
                assert_eq!(
                    public(&g.view(caster), "Chandra, Chill of Compliance", Graveyard),
                    1
                );
            } else {
                let priority = g.game().priority_prompt_for_payment(caster, true).unwrap();
                assert!(!priority.spells.contains(&exiled));
                g.reject(
                    caster,
                    revision,
                    cast_cost(exiled, planeswalker, AdditionalPayment::PayLife, ZERO),
                );
                assert_eq!(find(&g.view(caster), CARD, Exile), exiled);
            }
            replay(&g);
        }
    }
}
