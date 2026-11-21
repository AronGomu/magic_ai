//! Ordinary cast, staged funding, priority and replay for the frozen Oracle card.
use super::*;
use mtg_core::CounterKind;
use serde_json::{Value, json};

const REGENT: &str = "Murktide Regent";
const CRYPT: &str = "Tormod's Crypt";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    graveyard: Vec<String>,
    delve: Vec<String>,
    islands: u16,
    entry_counters: u16,
    cost_effect: Option<String>,
    generic: Option<u16>,
    sweep: Option<String>,
    #[serde(default)]
    sweep_triggers: usize,
    #[serde(default)]
    watcher: bool,
    #[serde(default)]
    torpor_orb: bool,
}

fn blue(n: u16) -> [u16; 6] {
    [0, n, 0, 0, 0, 0]
}

fn mana(source: Id) -> ManaUse {
    ManaUse {
        source,
        mana: Mana::Blue,
    }
}

fn setup(window: &Window, a: Player) -> Vec<SetupObject> {
    let b = a.opponent();
    let mut objects = vec![
        object(REGENT, a, Hand),
        object("Grizzly Bears", b, Hand),
        object("Brainstorm", a, Exile),
        object("Ponder", b, Graveyard),
        object("Forest", b, Graveyard),
    ];
    objects.extend(
        window
            .graveyard
            .iter()
            .map(|card| object(card, a, Graveyard)),
    );
    objects.extend((0..window.islands).map(|_| object("Island", a, Battlefield)));
    if window.watcher {
        objects.push(object(REGENT, a, Battlefield));
    }
    if window.sweep.is_some() {
        objects.push(object(CRYPT, a, Battlefield));
    }
    if let Some(effect) = &window.cost_effect {
        objects.push(object(effect, b, Battlefield));
    }
    if window.torpor_orb {
        objects.push(object("Torpor Orb", b, Battlefield));
    }
    objects
}

fn cost_source(change: GenericCostChange, mana_ability: Option<ManaAbility>) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        static_abilities: [StaticAbility::ModifySpellCost {
            player: SpellCostPlayer::Any,
            change,
        }]
        .into(),
        enter_triggers: vec![],
        ability: None,
        mana_ability,
    }
}

fn preview(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let before = g.game().snapshot().clone();
    let revision = g.0.revision;
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: abilities.into(),
    };
    assert!(
        g.0.query(revision, actor.opponent(), query.clone())
            .is_err()
    );
    assert!(g.0.query(revision + 1, actor, query.clone()).is_err());
    let Prompt::ManaPayment(prompt) = g.0.query_for_payment(revision, actor, query, true).unwrap()
    else {
        panic!("expected staged payment");
    };
    assert_eq!(g.game().snapshot(), &before);
    assert_eq!(g.0.revision, revision);
    prompt
}

fn funded(
    announcement: &Action,
    exile: Vec<Id>,
    payment: [u16; 6],
    abilities: Vec<ManaUse>,
) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(
            announcement
                .clone()
                .with_delve_exiles(exile)
                .unwrap()
                .with_mana_allocation(payment)
                .unwrap(),
        ),
        abilities,
    }
}

fn object_id(view: &View, card: &str, owner: Player, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.card == card && o.owner == owner && o.zone == zone)
        .unwrap()
        .id
}

fn counters(view: &View, id: Id) -> u16 {
    view.state
        .public_objects
        .iter()
        .find(|o| o.id == id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn zones(view: &View, caster: Player) -> Value {
    let names = |zone| {
        [caster, caster.opponent()].map(|owner| {
            let mut names: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == zone)
                .map(|o| &o.card)
                .collect();
            names.sort_unstable();
            names
        })
    };
    json!({"graveyard": names(Graveyard), "exile": names(Exile)})
}

fn regent_triggers(g: &mut Fixture<'_>, actor: Player, source: Option<Id>) -> usize {
    if let Some(prompt) = g.game().trigger_prompt(actor).unwrap() {
        g.act(Action::OrderTriggers {
            abilities: prompt.abilities.iter().map(|s| s.object).collect(),
        });
    }
    let view = g.view(actor);
    let count = view
        .stack
        .iter()
        .filter(|s| {
            matches!(
                &s.kind,
                SpellKind::TriggeredAbility { source: id, source_card, .. }
                    if Some(*id) == source && source_card == REGENT && s.controller == actor
            )
        })
        .count();
    assert_eq!(
        count,
        view.stack.iter().filter(|s| s.kind.is_ability()).count()
    );
    count
}

fn export(variable: &str, name: &str, value: &impl Serialize) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(value).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>, name: &str) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let wire = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&wire).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(record, decoded);
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for hidden in &one.state.own_hand {
            assert_no_private_id(two, hidden.id);
        }
        for hidden in &two.state.own_hand {
            assert_no_private_id(one, hidden.id);
        }
    }
    export("MURKTIDE_RECORDINGS", name, &record);
    let mut tampered = record;
    if let Some(exile) = tampered.case.decisions.iter_mut().find_map(|d| {
        let Action::PayWithManaAbilities { action, .. } = &mut d.action else {
            return None;
        };
        let Action::CastCreatureWithDelve { exile, .. } = action.as_mut() else {
            return None;
        };
        Some(exile)
    }) {
        exile[0] = Id(u64::MAX);
        assert!(rules::verify(&tampered, defs).is_err());
    }
}

fn window(defs: &Definitions, spec: &Window, a: Player) {
    let name = format!("{}-{a:?}", spec.name);
    let mut g = Fixture::new(defs, &name, a, [20; 2], setup(spec, a));
    let before = g.view(a);
    let spell = object_id(&before, REGENT, a, Hand);
    let old = spec
        .watcher
        .then(|| object_id(&before, REGENT, a, Battlefield));
    assert_eq!(before.mana_values[&spell], 7);
    let Some(Prompt::Priority(priority)) = g.0.observe_for_payment(a, true).unwrap().prompt else {
        panic!("expected priority");
    };
    assert!(priority.creature_spells.contains(&spell));
    let Prompt::CreatureCast(creature) =
        g.0.query(g.0.revision, a, Query::CreatureCast(spell))
            .unwrap()
    else {
        panic!("expected creature announcement");
    };
    assert_eq!(creature.cost.generic, spec.generic.unwrap_or(5));
    assert_eq!(creature.cost.required, blue(2));

    let cast = Action::CastCreature {
        spell,
        payment: [0; 6],
    };
    let abilities: Vec<_> = before
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.card == "Island")
        .map(|o| mana(o.id))
        .collect();
    let pooled = preview(&g, a, &cast, &[]);
    let prompt = preview(&g, a, &cast, &abilities);
    assert_eq!(prompt.cost, creature.cost);
    assert_eq!(prompt.available, blue(spec.islands));
    assert_eq!(pooled.delve, prompt.delve);
    let delve = prompt.delve.unwrap();
    assert_eq!(delve.candidates.len(), spec.graveyard.len());
    let exile: Vec<_> = spec
        .delve
        .iter()
        .map(|name| {
            delve
                .candidates
                .iter()
                .find(|c| c.card == *name)
                .unwrap()
                .object
        })
        .collect();
    let expected_payment = blue(spec.islands);
    assert_eq!(
        delve
            .remaining_cost(&prompt.cost, &exile)
            .unwrap()
            .mana_payment(prompt.available),
        Some(expected_payment)
    );
    g.act(funded(
        &cast,
        exile.clone(),
        expected_payment,
        abilities.clone(),
    ));
    let cast_triggers = regent_triggers(&mut g, a, old);
    let view = g.view(a);
    let stack_id = view.stack.first().unwrap().object;
    assert_ne!(stack_id, spell);
    assert_eq!(view.mana_values[&stack_id], 7);
    assert_eq!(view.mana[a.index()], [0; 6]);
    assert_eq!(
        cast_triggers,
        if spec.watcher {
            usize::from(spec.entry_counters)
        } else {
            0
        }
    );
    if !exile.is_empty() {
        let Some(CastCostChoice::Delve {
            exiled,
            without_mana_cost: false,
        }) = &view.stack[0].cost_choice
        else {
            panic!("missing paid exile identities");
        };
        assert_eq!(exiled.len(), exile.len());
        for ((old, id), name) in exile.iter().zip(exiled.iter()).zip(&spec.delve) {
            assert_ne!(old, id);
            assert_eq!(*id, object_id(&view, name, a, Exile));
            assert!(view.state.public_objects.iter().all(|o| o.id != *old));
        }
    }
    let mut projection = json!({"cast": {
        "zones": zones(&view, a),
        "mana_spent": abilities.iter().filter(|m| view.state.public_objects.iter().any(|o| o.id == m.source && o.tapped)).count(),
        "mana_value": view.mana_values[&stack_id],
        "regent_triggers": cast_triggers
    }});
    for _ in 0..=cast_triggers {
        g.pair();
    }
    let view = g.view(a);
    let entrant = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == REGENT && o.zone == Battlefield && Some(o.id) != old)
        .unwrap()
        .id;
    assert_ne!(entrant, stack_id);
    assert_eq!(counters(&view, entrant), spec.entry_counters);
    assert_eq!(
        old.map(|id| counters(&view, id)),
        old.map(|_| spec.entry_counters)
    );
    let current = &view.characteristics[&entrant];
    assert_eq!(current.types, [CardType::Creature].into());
    assert_eq!(current.subtypes, ["Dragon".into()].into());
    assert_eq!(current.colors, [Color::Blue].into());
    assert!(current.abilities.contains("Flying"));
    let size = 3 + i32::from(spec.entry_counters);
    assert_eq!(current.stats, Some((size, size)));
    assert!(view.stack.is_empty());
    projection["entry"] = json!({
        "counters": counters(&view, entrant),
        "flying": current.abilities.contains("Flying"),
        "size": current.stats,
    });
    if let Some(old) = old {
        projection["entry"]["old_counters"] = json!(counters(&view, old));
    }
    if let Some(sweep) = &spec.sweep {
        let target = if sweep == "caster" { a } else { a.opponent() };
        let source = object_id(&view, CRYPT, a, Battlefield);
        g.act(Action::ActivateArtifact { source, target });
        g.pair();
        let triggers = regent_triggers(&mut g, a, Some(entrant));
        assert_eq!(triggers, spec.sweep_triggers);
        assert_eq!(counters(&g.view(a), entrant), spec.entry_counters);
        for _ in 0..triggers {
            g.pair();
        }
        let view = g.view(a);
        assert_eq!(
            counters(&view, entrant),
            spec.entry_counters + triggers as u16
        );
        projection["sweep"] = json!({
            "triggers": triggers, "counters": counters(&view, entrant), "zones": zones(&view, a)
        });
    }
    export("MURKTIDE_PROJECTIONS", &name, &projection);
    replay(&g, &name);
}

#[test]
fn murktide_shared_windows_in_both_seats() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, change) in [
        ("Sphere of Resistance", GenericCostChange::Increase(1)),
        ("Helm of Awakening", GenericCostChange::Reduce(1)),
    ] {
        defs.insert(name.into(), cost_source(change, None));
    }
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/murktide-regent/windows.json"
    ))
    .unwrap();
    for spec in &windows {
        for a in SEATS {
            window(&defs, spec, a);
        }
    }
}

#[test]
fn murktide_stages_the_bot_and_rejects_illegal_human_payments_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let name = format!("bot-and-invalid-{actor:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            actor,
            [20; 2],
            vec![
                object(REGENT, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Graveyard),
                object("Lightning Bolt", actor, Graveyard),
                object("Ponder", actor, Graveyard),
                object("Daze", actor, Graveyard),
                object("Forest", actor, Graveyard),
                object("Swamp", actor, Graveyard),
                object("Brainstorm", other, Graveyard),
                object("Pyroclasm", other, Hand),
                object("Island", other, Library),
            ],
        );
        let action = Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        };
        let abilities = vec![mana(Id(2)), mana(Id(3))];
        let chosen = vec![Id(5), Id(6), Id(7), Id(4), Id(8)];
        let legal = funded(&action, chosen.clone(), blue(2), abilities.clone());
        let revision = g.0.revision;
        g.reject(other, revision, legal.clone());
        g.reject(actor, revision + 1, legal.clone());
        g.reject(
            actor,
            revision,
            funded(&action, chosen.clone(), blue(1), vec![mana(Id(2))]),
        );
        for forbidden in [Id(4), Id(10), Id(11), Id(12), Id(u64::MAX)] {
            let mut invalid = chosen.clone();
            invalid[4] = forbidden;
            g.reject(
                actor,
                revision,
                funded(&action, invalid, blue(2), abilities.clone()),
            );
        }
        let mut too_many = chosen.clone();
        too_many.push(Id(9));
        g.reject(
            actor,
            revision,
            funded(&action, too_many, blue(2), abilities.clone()),
        );
        g.reject(
            actor,
            revision,
            funded(&action, chosen.clone(), blue(3), abilities.clone()),
        );
        let snapshot = g.game().snapshot().clone();
        let invalid_query = |id| {
            g.0.query(
                revision,
                actor,
                Query::ManaPayment {
                    action: Box::new(action.clone().with_delve_exiles(vec![id]).unwrap()),
                    abilities: abilities.clone(),
                },
            )
            .unwrap_err()
        };
        assert_eq!(invalid_query(Id(11)), invalid_query(Id(u64::MAX)));
        assert_eq!(&snapshot, g.game().snapshot());

        g.bot(&legal);
        g.pair();
        let view = g.view(actor);
        assert_eq!(
            counters(&view, object_id(&view, REGENT, actor, Battlefield)),
            3
        );
        assert_eq!(object_id(&view, "Brainstorm", other, Graveyard), Id(10));
        assert_eq!(object_id(&view, "Swamp", actor, Graveyard), Id(9));
        replay(&g, &name);
    }
}

#[test]
fn murktide_locks_a_tax_before_sacrificing_the_source_and_can_delve_that_card() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Tax battery".into(),
        cost_source(
            GenericCostChange::Increase(1),
            Some(ManaAbility {
                choices: vec![Mana::Blue],
                amount: 2,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 0,
            }),
        ),
    );
    for a in SEATS {
        let name = format!("sacrifice-funding-{a:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            a,
            [20; 2],
            vec![
                object(REGENT, a, Hand),
                object("Tax battery", a, Battlefield),
                object("Lightning Bolt", a, Graveyard),
                object("Ponder", a, Graveyard),
                object("Daze", a, Graveyard),
                object("Forest", a, Graveyard),
                object("Swamp", a, Graveyard),
            ],
        );
        let cast = Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        };
        let abilities = vec![mana(Id(2))];
        let first = preview(&g, a, &cast, &[]);
        let staged = preview(&g, a, &cast, &abilities);
        assert_eq!(first.cost, staged.cost);
        assert_eq!(staged.cost.generic, 6);
        assert_eq!(staged.available, blue(2));
        let delve = staged.delve.unwrap();
        let battery = delve
            .candidates
            .iter()
            .find(|c| c.card == "Tax battery")
            .unwrap()
            .object;
        assert_ne!(battery, Id(2));
        let ids = (3..=7).map(Id).chain([battery]).collect::<Vec<_>>();
        g.reject(
            a,
            g.0.revision,
            funded(&cast, ids[..5].to_vec(), blue(2), abilities.clone()),
        );
        g.reject(a, g.0.revision, funded(&cast, ids.clone(), blue(2), vec![]));
        g.act(funded(&cast, ids, blue(2), abilities));
        g.pair();
        let view = g.view(a);
        assert_eq!(counters(&view, object_id(&view, REGENT, a, Battlefield)), 3);
        assert_ne!(object_id(&view, "Tax battery", a, Exile), battery);
        replay(&g, &name);
    }
}

#[test]
fn murktide_flying_rejects_a_ground_block_and_accepts_a_flyer() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let other = a.opponent();
        let name = format!("flying-combat-{a:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            a,
            [20; 2],
            vec![
                object(REGENT, a, Battlefield),
                object("Grizzly Bears", other, Battlefield),
                object("Gilded Drake", other, Battlefield),
            ],
        );
        while g.game().turn_prompt(a).unwrap().is_none() {
            g.pair();
        }
        g.act(Action::DeclareAttackers {
            attackers: vec![Id(1)],
        });
        g.pair();
        let Some(TurnPrompt::Blockers(block)) = g.game().turn_prompt(other).unwrap() else {
            panic!("expected blockers");
        };
        assert!(block.legal_pairs.iter().all(|pair| pair.blocker != Id(2)));
        let ground = Block {
            attacker: Id(1),
            blocker: Id(2),
        };
        g.reject(
            other,
            g.0.revision,
            Action::DeclareBlockers {
                blocks: vec![ground],
            },
        );
        let flying = Block {
            attacker: Id(1),
            blocker: Id(3),
        };
        assert!(block.legal_pairs.contains(&flying));
        g.act(Action::DeclareBlockers {
            blocks: vec![flying],
        });
        replay(&g, &name);
    }
}
