//! Frozen abilities through Session decisions, with role-relative native projections.
use super::*;
use mtg_core::game::{continuous::Duration, layers::Change};
use serde_json::{Value, json};

const SQUELCHER: &str = "Hexing Squelcher";
const BEARS: &str = "Grizzly Bears";
const COUNTERSPELL: &str = "Counterspell";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const RED_BLUE: [u16; 6] = [0, 1, 0, 1, 0, 0];
const WARD: WardCost = WardCost::Life(2);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    spell: Option<String>,
    target: Option<String>,
    #[serde(default)]
    friendly: bool,
    #[serde(default)]
    caster_board: Vec<String>,
    #[serde(default)]
    opponent_board: Vec<String>,
    #[serde(default)]
    counter: bool,
    #[serde(default)]
    pay: Vec<bool>,
    resolves: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    life: [i32; 2],
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.extend([
        object("Swamp", actor, Library),
        object("Plains", actor.opponent(), Library),
    ]);
    Fixture::with_source(
        defs,
        actor,
        life,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Hexing Squelcher windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, owner: Player, zone: Zone, card: &str) -> Id {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.zone == zone && o.owner == owner && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} owned by {owner:?} in {zone:?}"))
        .id
}

fn lands(g: &Fixture<'_>, actor: Player, mana: Mana, count: usize) -> Vec<ManaUse> {
    let card = match mana {
        Mana::Blue => "Island",
        Mana::Red => "Mountain",
        Mana::White => "Plains",
        Mana::Black => "Swamp",
        _ => unreachable!(),
    };
    let uses: Vec<_> = g
        .view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == actor && o.card == card && !o.tapped)
        .take(count)
        .map(|o| use_mana(o.id.0, mana))
        .collect();
    assert_eq!(uses.len(), count);
    uses
}

fn targeted(
    g: &mut Fixture<'_>,
    actor: Player,
    name: &str,
    target: Target,
    payment: [u16; 6],
    uses: Vec<ManaUse>,
) -> Id {
    let card = find(g, actor, Hand, name);
    assert!(g.query_cast(actor, card).targets.contains(&target));
    let action = cast(card.0, target, payment);
    g.act(if uses.is_empty() {
        action
    } else {
        staged(action, uses)
    });
    let spell = g
        .view(actor)
        .stack
        .iter()
        .find(|item| {
            matches!(item.kind, SpellKind::Targeted { target: chosen, .. } if chosen == target)
                && item.controller == actor
                && g.game()
                    .object_faces(item.object)
                    .is_some_and(|face| face.effective == name)
        })
        .unwrap()
        .object;
    assert_ne!(spell, card);
    spell
}

fn ward_count(view: &View, target: Id) -> usize {
    view.targeting_restrictions
        .iter()
        .filter(|grant| {
            grant.target == Target::Object(target)
                && grant.restriction == TargetingRestriction::WardWithCost(WARD)
        })
        .count()
}

fn assert_ward(item: &Spell, source: Id, controller: Player, spell: Id, payer: Player) {
    assert_eq!(item.controller, controller);
    let SpellKind::TriggeredAbility {
        source: actual,
        instructions,
        ..
    } = &item.kind
    else {
        panic!("expected Ward trigger, got {:?}", item.kind);
    };
    assert_eq!(*actual, source);
    assert_eq!(
        instructions,
        &[Instruction::WardWithCost {
            target: spell,
            payer,
            cost: WARD
        }]
    );
}

fn pay_life(pay: bool) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayLife { pay },
    }
}

fn payment_prompt(g: &Fixture<'_>, payer: Player, target: Id, can_pay: bool) {
    assert_eq!(
        g.0.observe(payer).unwrap().prompt,
        Some(Prompt::Resolution(ResolutionPrompt::PayLife {
            actor: payer,
            target,
            amount: 2,
            can_pay
        }))
    );
    assert!(g.0.observe(payer.opponent()).unwrap().prompt.is_none());
}

fn public_state(view: &View, caster: Player) -> Value {
    let players = [caster, caster.opponent()];
    let in_zone = |zone| {
        players.map(|player| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == player && o.zone == zone)
                .map(|o| o.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "battlefield": in_zone(Battlefield),
        "graveyard": in_zone(Graveyard),
        "life": players.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len()
    })
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        let path = std::path::PathBuf::from(dir).join(format!("{name}.json"));
        std::fs::write(path, bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.targeting_restrictions, two.targeting_restrictions);
        assert_eq!(one.uncounterable_players, two.uncounterable_players);
        assert_eq!(one.uncounterable_spells, two.uncounterable_spells);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.uncounterable_spells.contains(&hidden.id));
                assert!(
                    !own.targeting_restrictions
                        .iter()
                        .any(|r| r.target == Target::Object(hidden.id))
                );
            }
        }
    }
    export("HEXING_SQUELCHER_RECORDINGS", &record.case.name, &bytes);
    record
}

fn paired_window(defs: &Definitions, w: &Window, caster: Player) {
    let opponent = caster.opponent();
    let name = w.spell.as_deref().unwrap_or(BOLT);
    let initial_permanents = [(caster, &w.caster_board), (opponent, &w.opponent_board)];
    let mut objects = vec![
        object(name, caster, Hand),
        object("Mountain", caster, Battlefield),
        object("Island", caster, Battlefield),
        object("Island", opponent, Battlefield),
        object("Island", opponent, Battlefield),
        object(
            if w.counter { COUNTERSPELL } else { "Ponder" },
            opponent,
            Hand,
        ),
    ];
    for (owner, cards) in initial_permanents {
        objects.extend(cards.iter().map(|card| object(card, owner, Battlefield)));
    }
    let mut g = fixture(defs, &w.name, caster, [20, 20], objects);
    let hand = find(&g, caster, Hand, name);
    assert_no_private_id(&g.view(opponent), hand);
    let target = w
        .target
        .as_deref()
        .map_or(Target::Player(opponent), |card| {
            let owner = if w.friendly { caster } else { opponent };
            Target::Object(find(&g, owner, Battlefield, card))
        });
    let initial = g.view(caster);
    let creature = name == SQUELCHER;
    let ward_count = match target {
        Target::Object(id) => ward_count(&initial, id),
        _ => 0,
    };
    let red = lands(&g, caster, Mana::Red, 1);
    let payment = if creature { RED_BLUE } else { RED };
    let uses = if creature {
        [red, lands(&g, caster, Mana::Blue, 1)].concat()
    } else {
        red
    };
    let action = if creature {
        let query = Query::CreatureCast(hand);
        let revision = g.0.revision;
        assert!(g.0.query(revision, opponent, query.clone()).is_err());
        assert!(
            g.0.query(
                revision,
                caster,
                Query::CreatureCast(find(&g, opponent, Hand, COUNTERSPELL))
            )
            .is_err()
        );
        let Prompt::CreatureCast(prompt) = g.0.query(revision, caster, query).unwrap() else {
            panic!("creature announcement");
        };
        assert_eq!(
            prompt.cost,
            ManaCost {
                generic: 1,
                required: RED,
                ..Default::default()
            }
        );
        assert!(prompt.adventure.is_none() && prompt.x.is_none() && prompt.delve.is_none());
        Action::CastCreature {
            spell: hand,
            payment,
        }
    } else {
        assert!(g.query_cast(caster, hand).targets.contains(&target));
        cast(hand.0, target, payment)
    };
    g.act(staged(action, uses));
    let after_cast = g.view(caster);
    let original = after_cast.stack.first().unwrap();
    let spell = original.object;
    assert_ne!(hand, spell);
    assert_eq!(original.controller, caster);
    if creature {
        assert_eq!(original.kind, SpellKind::Creature);
        assert!(after_cast.uncounterable_spells.contains(&spell));
        assert!(after_cast.uncounterable_players.is_empty());
        assert_eq!(
            after_cast.characteristics[&spell].subtypes,
            ["Goblin".into(), "Sorcerer".into()].into()
        );
        assert_eq!(
            after_cast.characteristics[&spell].colors,
            [Color::Red].into()
        );
        assert_eq!(after_cast.characteristics[&spell].stats, Some((2, 2)));
        assert_eq!(
            after_cast.characteristics[&spell].types,
            [CardType::Creature].into()
        );
    }
    assert!(!after_cast.characteristics.contains_key(&hand));

    if w.pay.len() > 1 {
        let Some(Prompt::Triggers(p)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("separate Ward triggers need ordering");
        };
        assert_eq!(p.abilities.len(), w.pay.len());
        let Target::Object(source) = target else {
            unreachable!()
        };
        for item in &p.abilities {
            assert_ward(item, source, opponent, spell, caster);
        }
        let order: Vec<_> = p.abilities.iter().map(|item| item.object).collect();
        g.reject(
            opponent,
            g.0.revision,
            Action::OrderTriggers {
                abilities: vec![order[0]; order.len()],
            },
        );
        g.act(Action::OrderTriggers { abilities: order });
    }
    let stacked = g.view(caster);
    assert_eq!(stacked.stack.len(), 1 + w.pay.len());
    for item in &stacked.stack[1..] {
        let Target::Object(source) = target else {
            unreachable!()
        };
        assert_ward(item, source, opponent, spell, caster);
    }

    let mut result = json!({
        "initial_wards": ward_count,
        "cast": {
            "name": name,
            "mana_value": stacked.mana_values[&spell],
            "mana_paid": payment.into_iter().sum::<u16>(),
            "lands_tapped": stacked.state.public_objects.iter().filter(|o| o.controller == caster && o.zone == Battlefield && o.tapped).count(),
            "target": w.target.as_deref().or((!creature).then_some("opponent")),
            "stack_size": stacked.stack.len(),
            "ward_triggers": stacked.stack.iter().filter(|item| item.kind.is_triggered_ability()).count(),
        }
    });

    if w.counter {
        g.pass();
        let uses = lands(&g, opponent, Mana::Blue, 2);
        targeted(
            &mut g,
            opponent,
            COUNTERSPELL,
            Target::Object(spell),
            BLUE_BLUE,
            uses,
        );
        assert_eq!(g.view(caster).stack.len(), 2);
        g.pair();
        let view = g.view(caster);
        assert_eq!(public(&view, COUNTERSPELL, Graveyard), 1);
        assert_eq!(
            view.stack.iter().any(|item| item.object == spell),
            w.resolves
        );
        result["after_counter"] = public_state(&view, caster);
    }

    let mut payments = vec![];
    for &pay in &w.pay {
        assert_eq!(g.game().decision_actor(), Some(caster));
        let before = g.view(caster).state.life[caster.index()];
        g.pair();
        payment_prompt(&g, caster, spell, true);
        g.reject(opponent, g.0.revision, pay_life(true));
        g.reject(caster, g.0.revision - 1, pay_life(true));
        if w.name == "protected-ward-decline" {
            assert!(g.view(caster).spell_is_uncounterable(spell));
            g.bot(&pay_life(false));
        } else {
            g.act(pay_life(pay));
        }
        let after = g.view(caster);
        assert_eq!(
            after.state.life[caster.index()],
            before - if pay { 2 } else { 0 }
        );
        payments.push(json!({
            "amount": 2,
            "payer_life_before": before,
            "payer_life_after": after.state.life[caster.index()],
            "spell_on_stack": after.stack.iter().any(|item| item.object == spell),
            "stack_size": after.stack.len(),
        }));
    }
    result["payments"] = json!(payments);
    let before = g.view(caster);
    assert_eq!(
        before.stack.iter().any(|item| item.object == spell),
        w.resolves
    );
    if w.resolves {
        g.pair();
    }
    let final_view = g.view(caster);
    assert!(final_view.stack.is_empty());
    assert!(!final_view.uncounterable_spells.contains(&spell));
    if creature {
        let permanent = find(&g, caster, Battlefield, name);
        assert_ne!(permanent, spell);
        assert_eq!(final_view.uncounterable_players, [caster].into());
        assert_eq!(final_view.characteristics[&permanent].stats, Some((2, 2)));
    }
    result["final"] = public_state(&final_view, caster);
    let record = replay(&g);
    if !w.pay.is_empty() {
        let mut changed = record.clone();
        let decision = changed
            .case
            .decisions
            .iter_mut()
            .find(|d| {
                matches!(
                    d.action,
                    Action::Resolve {
                        choice: ResolutionChoice::PayLife { .. }
                    }
                )
            })
            .unwrap();
        decision.action = pay_life(!w.pay[0]);
        assert!(rules::verify(&changed, defs).is_err());
    }
    export(
        "HEXING_SQUELCHER_PROJECTIONS",
        &record.case.name,
        &serde_json::to_vec(&result).unwrap(),
    );
}

#[test]
fn paired_printed_clauses_payments_and_bot_decline() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/hexing-squelcher/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for seat in SEATS {
            paired_window(&defs, window, seat);
        }
    }
}

#[test]
fn loss_of_source_or_abilities_changes_counter_permission_at_resolution() {
    const STRIP: &str = "Remove creature abilities";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        STRIP.into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![Change::RemoveAbilities],
                duration: Duration::UntilCleanup,
            },
        },
    );
    for actor in SEATS {
        let other = actor.opponent();
        for remove_source in [false, true] {
            let answer = if remove_source { BOLT } else { STRIP };
            let mut g = fixture(
                &defs,
                &format!("counter-live-source-{remove_source}"),
                actor,
                [20, 20],
                vec![
                    object(SQUELCHER, actor, Battlefield),
                    object(BEARS, actor, Battlefield),
                    object(BOLT, actor, Hand),
                    object(answer, actor, Hand),
                    object("Mountain", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Island", actor, Battlefield),
                    object(COUNTERSPELL, other, Hand),
                    object("Island", other, Battlefield),
                    object("Island", other, Battlefield),
                ],
            );
            let source = find(&g, actor, Battlefield, SQUELCHER);
            let bears = find(&g, actor, Battlefield, BEARS);
            assert_eq!(ward_count(&g.view(other), bears), 1);
            let funding = lands(&g, actor, Mana::Red, 1);
            let original = targeted(&mut g, actor, BOLT, Target::Player(other), RED, funding);
            assert!(g.view(other).spell_is_uncounterable(original));
            g.pass();
            let funding = lands(&g, other, Mana::Blue, 2);
            targeted(
                &mut g,
                other,
                COUNTERSPELL,
                Target::Object(original),
                BLUE_BLUE,
                funding,
            );
            g.pass();
            let (mana, payment) = if remove_source {
                (Mana::Red, RED)
            } else {
                (Mana::Blue, [0, 1, 0, 0, 0, 0])
            };
            let funding = lands(&g, actor, mana, 1);
            targeted(
                &mut g,
                actor,
                answer,
                Target::Object(source),
                payment,
                funding,
            );
            assert_eq!(
                g.view(other).stack.len(),
                3,
                "own target has no Ward trigger"
            );
            g.pair();
            let pending = g.view(other);
            assert!(!pending.spell_is_uncounterable(original));
            assert!(pending.uncounterable_players.is_empty());
            assert_eq!(ward_count(&pending, source), 0);
            assert_eq!(ward_count(&pending, bears), 0);
            assert_eq!(
                pending.characteristics.contains_key(&source),
                !remove_source
            );
            if !remove_source {
                assert_eq!(pending.characteristics[&source].stats, Some((2, 2)));
                assert!(
                    !pending.characteristics[&source]
                        .abilities
                        .contains("printed")
                );
            }
            g.pair();
            assert!(g.view(other).stack.is_empty());
            assert_eq!(g.view(other).state.life, [20, 20]);
            replay(&g);
        }
    }
}

#[test]
fn protection_and_ward_follow_controller_and_stifle_can_counter_the_ward_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut objects = vec![
            object("Invoke the Winds", actor, Hand),
            object(BEARS, actor, Battlefield),
            object(SQUELCHER, other, Battlefield),
            object(BEARS, other, Battlefield),
            object(BOLT, other, Hand),
            object("Stifle", other, Hand),
            object("Mountain", other, Battlefield),
            object("Island", other, Battlefield),
        ];
        objects.extend((0..5).map(|_| object("Island", actor, Battlefield)));
        let mut g = fixture(&defs, "control-and-stifle", actor, [20, 20], objects);
        let sque = find(&g, other, Battlefield, SQUELCHER);
        let own_bears = find(&g, actor, Battlefield, BEARS);
        let other_bears = find(&g, other, Battlefield, BEARS);
        let original = g.view(actor);
        assert_eq!(original.uncounterable_players, [other].into());
        assert_eq!(ward_count(&original, own_bears), 0);
        assert_eq!(ward_count(&original, other_bears), 1);
        let funding = lands(&g, actor, Mana::Blue, 5);
        let invoke = targeted(
            &mut g,
            actor,
            "Invoke the Winds",
            Target::Object(sque),
            [0, 5, 0, 0, 0, 0],
            funding,
        );
        assert_ward(
            g.view(actor).stack.last().unwrap(),
            sque,
            other,
            invoke,
            actor,
        );
        g.pair();
        payment_prompt(&g, actor, invoke, true);
        g.bot(&pay_life(true));
        g.pair();
        let stolen = g.view(other);
        assert_eq!(stolen.characteristics[&sque].controller, actor);
        assert_eq!(stolen.uncounterable_players, [actor].into());
        assert_eq!(ward_count(&stolen, own_bears), 1);
        assert_eq!(ward_count(&stolen, other_bears), 0);
        assert_eq!(ward_count(&stolen, sque), 1, "only the intrinsic Ward");
        g.pass();
        let funding = lands(&g, other, Mana::Red, 1);
        let bolt = targeted(&mut g, other, BOLT, Target::Object(sque), RED, funding);
        let view = g.view(other);
        let ward = view.stack.last().unwrap();
        assert_ward(ward, sque, actor, bolt, other);
        assert!(!view.spell_is_uncounterable(ward.object));
        let funding = lands(&g, other, Mana::Blue, 1);
        targeted(
            &mut g,
            other,
            "Stifle",
            Target::Object(ward.object),
            [0, 1, 0, 0, 0, 0],
            funding,
        );
        g.pair();
        assert_eq!(
            g.view(actor)
                .stack
                .iter()
                .map(|item| item.object)
                .collect::<Vec<_>>(),
            [bolt]
        );
        g.pair();
        let dead = g.view(other);
        assert_eq!(dead.state.life[other.index()], 20);
        assert_eq!(dead.state.life[actor.index()], 18);
        assert!(dead.uncounterable_players.is_empty());
        assert_eq!(ward_count(&dead, own_bears), 0);
        assert_ne!(find(&g, other, Graveyard, SQUELCHER), sque);
        replay(&g);
    }
}

#[test]
fn granted_ward_keeps_its_decision_after_the_granting_source_leaves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "ward-after-granter-leaves",
            actor,
            [20, 20],
            vec![
                object(SQUELCHER, other, Battlefield),
                object(BEARS, other, Battlefield),
                object("Mountain", other, Battlefield),
                object("Mountain", actor, Battlefield),
                object(BOLT, actor, Hand),
                object(BOLT, other, Hand),
            ],
        );
        let source = find(&g, other, Battlefield, SQUELCHER);
        let recipient = find(&g, other, Battlefield, BEARS);
        let funding = lands(&g, actor, Mana::Red, 1);
        let bolt = targeted(&mut g, actor, BOLT, Target::Object(recipient), RED, funding);
        g.pass();
        let funding = lands(&g, other, Mana::Red, 1);
        targeted(&mut g, other, BOLT, Target::Object(source), RED, funding);
        g.pair();
        let view = g.view(actor);
        assert_eq!(ward_count(&view, recipient), 0);
        assert!(view.uncounterable_players.is_empty());
        assert_ward(view.stack.last().unwrap(), recipient, other, bolt, actor);
        g.pair();
        payment_prompt(&g, actor, bolt, true);
        g.act(pay_life(false));
        assert!(g.view(actor).stack.is_empty());
        assert_eq!(find(&g, other, Battlefield, BEARS), recipient);
        replay(&g);
    }
}

#[test]
fn ward_counters_targeting_ability_even_when_its_controller_has_spell_protection() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "ward-targeting-ability",
            actor,
            [20, 20],
            vec![
                object(SQUELCHER, actor, Battlefield),
                object(SQUELCHER, other, Battlefield),
                object("Orcish Bowmasters", actor, Hand),
                object("Island", actor, Battlefield),
                object("Swamp", actor, Battlefield),
            ],
        );
        let source = find(&g, other, Battlefield, SQUELCHER);
        let bowmasters = find(&g, actor, Hand, "Orcish Bowmasters");
        let funding = [
            lands(&g, actor, Mana::Blue, 1),
            lands(&g, actor, Mana::Black, 1),
        ]
        .concat();
        g.act(staged(
            Action::CastCreature {
                spell: bowmasters,
                payment: [0, 1, 1, 0, 0, 0],
            },
            funding,
        ));
        g.pair();
        let Some(Prompt::TriggerTarget(trigger)) = g.0.observe(actor).unwrap().prompt else {
            panic!("Bowmasters target choice");
        };
        assert!(trigger.targets.contains(&Target::Object(source)));
        let ability = trigger.ability.object;
        g.act(Action::ChooseTriggerTarget {
            ability,
            target: Some(Target::Object(source)),
        });
        let view = g.view(other);
        assert_eq!(view.uncounterable_players, SEATS.into());
        assert!(!view.spell_is_uncounterable(ability));
        assert_ward(view.stack.last().unwrap(), source, other, ability, actor);
        g.pair();
        payment_prompt(&g, actor, ability, true);
        g.act(pay_life(false));
        assert!(g.view(actor).stack.is_empty());
        assert_eq!(
            g.view(actor)
                .creatures
                .iter()
                .find(|c| c.object == source)
                .unwrap()
                .damage,
            0
        );
        assert!(!g.view(actor).state.public_objects.iter().any(|o| o.token));
        replay(&g);
    }
}

#[test]
fn ward_life_payment_at_and_below_the_available_amount() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        for available in [1, 2] {
            let mut life = [20, 20];
            life[actor.index()] = available;
            let mut g = fixture(
                &defs,
                &format!("ward-life-{available}"),
                actor,
                life,
                vec![
                    object(SQUELCHER, other, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object(BOLT, actor, Hand),
                ],
            );
            let sque = find(&g, other, Battlefield, SQUELCHER);
            let funding = lands(&g, actor, Mana::Red, 1);
            let spell = targeted(&mut g, actor, BOLT, Target::Object(sque), RED, funding);
            g.pair();
            payment_prompt(&g, actor, spell, available == 2);
            if available == 1 {
                g.reject(actor, g.0.revision, pay_life(true));
                g.bot(&pay_life(false));
                assert!(g.view(other).stack.is_empty());
                assert_eq!(g.view(other).state.life[actor.index()], 1);
            } else {
                g.act(pay_life(true));
                assert_eq!(g.view(other).state.life[actor.index()], 0);
                assert_eq!(g.view(other).progress, Progress::Winner(other));
            }
            assert_eq!(find(&g, other, Battlefield, SQUELCHER), sque);
            replay(&g);
        }
    }
}

#[test]
fn grants_use_live_types_and_timestamp_order_when_a_creature_loses_abilities() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Animate Artifact".into(),
        Definition::TargetedSpell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Artifact),
                changes: vec![
                    Change::Types {
                        add: [CardType::Creature].into(),
                        remove: Default::default(),
                    },
                    Change::BaseStats(3, 3),
                ],
                duration: Duration::Indefinite,
            },
        },
    );
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "ward-type-and-timestamp",
            actor,
            [20, 20],
            vec![
                object(SQUELCHER, actor, Battlefield),
                object(BEARS, actor, Battlefield),
                object("Torpor Orb", actor, Battlefield),
                object("Animate Artifact", actor, Hand),
                object("Unable to Scream", actor, Hand),
                object(SQUELCHER, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
            ],
        );
        let first = find(&g, actor, Battlefield, SQUELCHER);
        let bears = find(&g, actor, Battlefield, BEARS);
        let orb = find(&g, actor, Battlefield, "Torpor Orb");
        let before = g.view(other);
        assert_eq!(ward_count(&before, orb), 0);
        assert_eq!(ward_count(&before, bears), 1);
        targeted(
            &mut g,
            actor,
            "Animate Artifact",
            Target::Object(orb),
            [0; 6],
            vec![],
        );
        g.pair();
        assert_eq!(ward_count(&g.view(other), orb), 1);
        let funding = lands(&g, actor, Mana::Blue, 1);
        targeted(
            &mut g,
            actor,
            "Unable to Scream",
            Target::Object(bears),
            [0, 1, 0, 0, 0, 0],
            funding,
        );
        g.pair();
        assert_eq!(ward_count(&g.view(other), bears), 0);
        let fresh = find(&g, actor, Hand, SQUELCHER);
        let funding = [
            lands(&g, actor, Mana::Red, 1),
            lands(&g, actor, Mana::Blue, 1),
        ]
        .concat();
        g.act(staged(
            Action::CastCreature {
                spell: fresh,
                payment: RED_BLUE,
            },
            funding,
        ));
        g.pair();
        let renewed = g.view(other);
        assert_eq!(ward_count(&renewed, orb), 2);
        assert_eq!(ward_count(&renewed, bears), 1);
        assert!(
            !renewed.characteristics[&bears]
                .abilities
                .contains("printed")
        );
        let squelchers: Vec<_> = renewed
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Battlefield && o.card == SQUELCHER)
            .collect();
        assert_eq!(squelchers.len(), 2);
        assert!(squelchers.iter().any(|o| o.id == first));
        assert!(squelchers.iter().all(|o| ward_count(&renewed, o.id) == 2));
        replay(&g);
    }
}

#[test]
fn creature_timing_and_staged_cost_reject_atomically_before_bot_casts() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "creature-timing",
            actor,
            [20, 20],
            vec![
                object(SQUELCHER, actor, Hand),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object(SQUELCHER, other, Hand),
                object(BOLT, other, Hand),
                object("Mountain", other, Battlefield),
                object("Mountain", other, Battlefield),
                object("Island", other, Battlefield),
            ],
        );
        let hand = find(&g, actor, Hand, SQUELCHER);
        let opposing_hand = find(&g, other, Hand, SQUELCHER);
        let announce = |spell, payment| Action::CastCreature { spell, payment };
        let initial = g.view(actor);
        assert!(initial.uncounterable_spells.is_empty());
        assert!(initial.uncounterable_players.is_empty());
        assert!(initial.targeting_restrictions.is_empty());
        let isle = lands(&g, actor, Mana::Blue, 1);
        let mountain = lands(&g, actor, Mana::Red, 1);
        g.reject(
            actor,
            g.0.revision,
            staged(announce(hand, [0, 1, 0, 0, 0, 0]), isle.clone()),
        );
        g.reject(
            actor,
            g.0.revision,
            staged(announce(hand, RED), mountain.clone()),
        );
        g.pass();
        let opposing_funding = [
            lands(&g, other, Mana::Red, 1),
            lands(&g, other, Mana::Blue, 1),
        ]
        .concat();
        g.reject(
            other,
            g.0.revision,
            staged(announce(opposing_hand, RED_BLUE), opposing_funding),
        );
        let funding = lands(&g, other, Mana::Red, 1);
        targeted(&mut g, other, BOLT, Target::Player(actor), RED, funding);
        g.pass();
        assert!(
            g.0.query(g.0.revision, actor, Query::CreatureCast(hand))
                .is_err()
        );
        let uses = [mountain, isle].concat();
        g.reject(
            actor,
            g.0.revision,
            staged(announce(hand, RED_BLUE), uses.clone()),
        );
        g.pass();
        g.bot(&staged(announce(hand, RED_BLUE), uses));
        let spell = g.top(actor);
        assert!(g.view(other).spell_is_uncounterable(spell));
        g.pair();
        assert_eq!(g.view(other).state.life[actor.index()], 17);
        replay(&g);
    }
}
