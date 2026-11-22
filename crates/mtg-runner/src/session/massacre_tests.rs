//! Frozen Massacre through the same untargeted Session choices used by players.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Massacre";
const BEARS: &str = "Grizzly Bears";
const WURM: &str = "Craw Wurm";
const BAUBLE: &str = "Mishra's Bauble";
const ALARM: &str = "Raise the Alarm";
const MOON: &str = "Blood Moon";
const SACRIFICE_LAND: &str = "Sacrifice Swamp fixture";
const HAND: Id = Id(1);
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];
const NORMAL: [u16; 6] = [0, 0, 2, 2, 0, 0];

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Payment {
    Ordinary,
    Waived,
    Blocked,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    caster_lands: Vec<String>,
    opponent_lands: Vec<String>,
    alternative: bool,
    payment: Payment,
    #[serde(default)]
    tapped: bool,
    #[serde(default)]
    blood_moon: bool,
    #[serde(default)]
    off_turn: bool,
    #[serde(default)]
    temporal: bool,
}

fn printed_cost() -> ManaCost {
    ManaCost {
        required: [0, 0, 2, 0, 0, 0],
        generic: 2,
        ..Default::default()
    }
}

fn ordinary(payment: [u16; 6]) -> Action {
    Action::CastSpell {
        spell: HAND,
        payment,
    }
}

fn waived() -> Action {
    Action::CastSpellPaid {
        spell: HAND,
        payment: CastPayment::Alternative(AlternativePayment::WithoutManaCost),
    }
}

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    active: Player,
    name: &str,
    extras: Vec<SetupObject>,
) -> Fixture<'a> {
    let mut objects = vec![object(CARD, caster, Hand)];
    for player in [caster, caster.opponent()] {
        objects.extend([
            object(BEARS, player, Battlefield),
            object(WURM, player, Battlefield),
            object("Forest", player, Library),
        ]);
    }
    objects.extend([
        object(BAUBLE, caster.opponent(), Battlefield),
        object("Ponder", caster.opponent(), Hand),
    ]);
    objects.extend(extras);
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Massacre v1".into(),
            file: file!().into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn id(g: &Fixture<'_>, owner: Player, zone: Zone, name: &str) -> Id {
    let v = g.view(owner);
    v.state
        .own_hand
        .iter()
        .chain(&v.state.public_objects)
        .find(|o| o.card == name && o.zone == zone && o.owner == owner)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
        .id
}

fn sources(g: &Fixture<'_>, actor: Player, name: &str, color: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == name && o.zone == Battlefield && o.controller == actor && !o.tapped)
        .map(|o| use_mana(o.id.0, color))
        .collect()
}

fn prompt(g: &Fixture<'_>, actor: Player) -> Result<CostPrompt, String> {
    let revision = g.0.revision;
    let query = Query::SpellCast(HAND);
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    match g.0.query_for_payment(revision, actor, query, true)? {
        Prompt::SpellCast(prompt) => Ok(prompt),
        other => panic!("unexpected cast prompt: {other:?}"),
    }
}

fn funding(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let snapshot = g.game().snapshot().clone();
    let frames = g.0.inspect().unwrap();
    let Prompt::ManaPayment(p) =
        g.0.query_for_payment(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(action.clone()),
                abilities: abilities.to_vec(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected a funding prompt");
    };
    assert_eq!(&snapshot, g.game().snapshot());
    assert_eq!(frames, g.0.inspect().unwrap());
    p
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let creatures = seats.map(|player| {
        let mut names = view
            .creatures
            .iter()
            .filter_map(|creature| {
                let current = &view.characteristics[&creature.object];
                (current.zone == Battlefield && current.controller == player).then(|| {
                    let name = if current.name == "Soldier Token" {
                        "Soldier token"
                    } else {
                        &current.name
                    };
                    format!(
                        "{name}:{}/{}/{}",
                        creature.power, creature.toughness, creature.damage
                    )
                })
            })
            .collect::<Vec<_>>();
        names.sort();
        names
    });
    let graveyards = seats.map(|player| {
        let mut names = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Graveyard && o.owner == player)
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>();
        names.sort_unstable();
        names
    });
    json!({
        "creatures": creatures,
        "graveyards": graveyards,
        "life": seats.map(|p| view.state.life[p.index()]),
        "bauble": public(&view, BAUBLE, Battlefield),
        "stack_size": view.stack.len(),
    })
}

fn export(variable: &str, name: &str, data: &[u8]) {
    if let Some(out) = std::env::var_os(variable) {
        std::fs::write(Path::new(&out).join(format!("{name}.json")), data).unwrap();
    }
}

fn replay(g: &Fixture<'_>, caster: Player) {
    let defs = g.0.definitions;
    let active = g.0.game.as_ref().unwrap();
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    assert_eq!(record, serde_json::from_slice(&bytes).unwrap());
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    rules::verify(&record, defs).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    for (idx, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*idx], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (own, opposing) in [(one, two), (two, one)] {
            for hidden in &opposing.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    let mut tampered = record.clone();
    tampered.checkpoints[0].observations[caster.opponent().index()]
        .state
        .life[caster.index()] -= 1;
    assert!(rules::verify(&tampered, defs).is_err());
    if let Some(index) = record
        .case
        .decisions
        .iter()
        .position(|d| d.action == waived())
    {
        let mut tampered = record.clone();
        tampered.case.decisions[index].action = ordinary(ZERO);
        assert!(rules::verify(&tampered, defs).is_err());
    }
    export("MASSACRE_RECORDINGS", &record.case.name, &bytes);
}

fn temporal(g: &mut Fixture<'_>, caster: Player, projection: &mut Value) {
    let opponent = caster.opponent();
    g.pass();
    let mana = [
        sources(g, opponent, "Plains", Mana::White),
        sources(g, opponent, "Mountain", Mana::Red),
    ]
    .concat();
    g.act(staged(
        Action::CastSpell {
            spell: id(g, opponent, Hand, ALARM),
            payment: [1, 0, 0, 1, 0, 0],
        },
        mana,
    ));
    assert_eq!(g.view(caster).stack.len(), 2);
    g.pair();
    assert_eq!(public(&g.view(caster), "Soldier Token", Battlefield), 2);
    projection["before_resolution"] = board(g, caster);
}

fn finish_temporal(g: &mut Fixture<'_>, caster: Player, projection: &mut Value) {
    assert_eq!(public(&g.view(caster), "Soldier Token", Battlefield), 0);
    let mana = [
        sources(g, caster, "Swamp", Mana::Black),
        sources(g, caster, "Forest", Mana::Green),
    ]
    .concat();
    g.act(staged(
        Action::CastCreature {
            spell: id(g, caster, Hand, BEARS),
            payment: [0, 0, 1, 0, 1, 0],
        },
        mana,
    ));
    g.pair();
    let expected = json!([
        ["Craw Wurm:4/2/0", "Grizzly Bears:2/2/0"],
        ["Craw Wurm:4/2/0"]
    ]);
    projection["later"] = board(g, caster);
    assert_eq!(projection["later"]["creatures"], expected);
    while g.view(caster).turn.unwrap().number == 1 {
        let actor = g.game().decision_actor().unwrap();
        let view = g.view(caster);
        if view.turn.unwrap().step == Step::End {
            assert_eq!(board(g, caster)["creatures"], expected);
        }
        match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            other => panic!("unexpected cleanup decision: {other:?}"),
        }
    }
    projection["cleanup"] = board(g, caster);
    assert_eq!(
        projection["cleanup"]["creatures"],
        json!([
            ["Craw Wurm:6/4/0", "Grizzly Bears:2/2/0"],
            ["Craw Wurm:6/4/0"]
        ])
    );
}

fn run_window(defs: &Definitions, caster: Player, w: &Window) {
    let opponent = caster.opponent();
    let active = if w.off_turn { opponent } else { caster };
    let mut extras = Vec::new();
    for (player, lands) in [(caster, &w.caster_lands), (opponent, &w.opponent_lands)] {
        extras.extend(lands.iter().map(|name| object(name, player, Battlefield)));
    }
    if w.blood_moon {
        extras.push(object(MOON, opponent, Battlefield));
    }
    if w.temporal {
        extras.extend([object(BEARS, caster, Hand), object(ALARM, opponent, Hand)]);
    }
    let mut g = fixture(defs, caster, active, &w.name, extras);
    if w.off_turn {
        g.pass();
    }
    if w.tapped {
        let swamp = id(&g, caster, Battlefield, "Underground Sea");
        let plains = id(&g, opponent, Battlefield, "Tundra");
        tap(&mut g, swamp.0, Mana::Blue);
        g.pass();
        tap(&mut g, plains.0, Mana::Blue);
        g.pass();
    }
    let view = g.view(caster);
    let spell = &view.characteristics[&HAND];
    assert_eq!(spell.types, [CardType::Sorcery].into());
    assert_eq!(spell.colors, [Color::Black].into());
    assert_eq!(view.mana_values[&HAND], 4);
    assert_no_private_id(&g.view(opponent), HAND);
    if w.blood_moon {
        for (player, name) in [(caster, "Underground Sea"), (opponent, "Tundra")] {
            let land = &view.characteristics[&id(&g, player, Battlefield, name)];
            assert_eq!(land.subtypes, ["Mountain".into()].into());
        }
    }
    let cast_prompt = prompt(&g, caster);
    let pooled = g.game().spell_cast_prompt(caster, HAND);
    if w.off_turn {
        assert_eq!(
            g.game().spell_cast_prompt_for_payment(caster, HAND, true),
            Err(Error::Timing)
        );
        assert!(cast_prompt.is_err());
    } else {
        let p = cast_prompt.as_ref().unwrap();
        assert_eq!(p.cost, printed_cost());
        assert!(p.x.is_none() && p.delve.is_none() && p.adventure.is_none());
        assert_eq!(
            p.alternative,
            w.alternative.then_some(AlternativeCastOption {
                choice: AlternativePrompt::WithoutManaCost,
                cost: ManaCost::default(),
            })
        );
    }
    let away = g.game().priority_prompt_for_payment(caster, true).unwrap();
    assert_eq!(away.untargeted_spells.contains(&HAND), !w.off_turn);
    assert!(!away.spells.contains(&HAND));
    assert!(
        g.game()
            .cast_prompt_for_payment(caster, HAND, true)
            .is_err()
    );
    let revision = g.0.revision;
    let mut projection = json!({"initial": {
        "mana_value": view.mana_values[&HAND],
        "alternative": cast_prompt.as_ref().is_ok_and(|p| p.alternative.is_some()),
        "sorcery": true,
        "black": true,
        "state": board(&g, caster),
    }});
    if !w.alternative {
        g.reject(caster, revision, waived());
    }
    if w.payment == Payment::Blocked {
        g.reject(caster, revision, ordinary(NORMAL));
        assert!(pooled.is_err());
        projection["resolved"] = board(&g, caster);
        assert_eq!(projection["initial"]["state"], projection["resolved"]);
    } else {
        assert_eq!(pooled.is_ok(), w.alternative);
        let (action, funded) = if w.payment == Payment::Ordinary {
            let abilities = [
                sources(&g, caster, "Swamp", Mana::Black),
                sources(&g, caster, "Mountain", Mana::Red),
            ]
            .concat();
            let empty = funding(&g, caster, &ordinary(ZERO), &[]);
            assert_eq!(empty.cost, printed_cost());
            assert_eq!(empty.available, ZERO);
            let funded = funding(&g, caster, &ordinary(ZERO), &abilities);
            assert_eq!(funded.cost, printed_cost());
            assert_eq!(funded.available, NORMAL);
            g.reject(
                caster,
                revision,
                staged(ordinary([0, 0, 1, 2, 0, 0]), abilities.clone()),
            );
            (staged(ordinary(NORMAL), abilities), funded.available)
        } else {
            g.reject(caster, revision, ordinary(ZERO));
            (waived(), view.mana[caster.index()])
        };
        g.reject(opponent, revision, action.clone());
        g.reject(caster, revision + 1, action.clone());
        if w.tapped {
            g.bot(&action);
        } else {
            g.act(action.clone());
        }
        g.reject(caster, g.0.revision, action);
        let stacked = g.view(caster);
        let [spell] = stacked.stack.as_slice() else {
            panic!("expected Massacre on stack")
        };
        assert_ne!(spell.object, HAND);
        assert_eq!(spell.controller, caster);
        assert_eq!(stacked.mana_values[&spell.object], 4);
        assert_eq!(
            stacked.characteristics[&spell.object].types,
            [CardType::Sorcery].into()
        );
        assert!(matches!(
            spell.kind,
            SpellKind::Instructions { x: None, .. }
        ));
        assert_eq!(
            spell.cost_choice,
            (w.payment == Payment::Waived).then_some(CastCostChoice::Alternative {
                payment: AlternativePayment::WithoutManaCost,
                life_paid: 0
            })
        );
        let mana_paid = funded
            .into_iter()
            .zip(stacked.mana[caster.index()])
            .map(|(before, after)| before - after)
            .sum::<u16>();
        assert_eq!(
            mana_paid,
            if w.payment == Payment::Ordinary { 4 } else { 0 }
        );
        projection["cast"] = json!({
            "mana_value": stacked.mana_values[&spell.object], "mana_paid": mana_paid,
            "alternative": spell.cost_choice.is_some(), "targets": 0,
        });
        if w.temporal {
            temporal(&mut g, caster, &mut projection);
        }
        g.pair();
        let grave = id(&g, caster, Graveyard, CARD);
        assert_ne!(grave, spell.object);
        assert_ne!(grave, HAND);
        projection["resolved"] = board(&g, caster);
        assert_eq!(
            projection["resolved"]["creatures"],
            json!([["Craw Wurm:4/2/0"], ["Craw Wurm:4/2/0"]])
        );
        assert_eq!(projection["resolved"]["bauble"], 1);
        assert_eq!(public(&g.view(caster), BEARS, Graveyard), 2);
        if w.temporal {
            finish_temporal(&mut g, caster, &mut projection);
        }
    }
    export(
        "MASSACRE_PROJECTIONS",
        &format!("{}-{caster:?}", w.name),
        &serde_json::to_vec(&projection).unwrap(),
    );
    replay(&g, caster);
}

#[test]
fn printed_cast_and_effect_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("MASSACRE_CATALOGUE") {
        let names = defs.keys().collect::<Vec<_>>();
        std::fs::write(path, serde_json::to_vec(&names).unwrap()).unwrap();
    }
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/massacre/windows.json")).unwrap();
    for w in &windows {
        for caster in SEATS {
            run_window(&defs, caster, w);
        }
    }
}

#[test]
fn staged_waiver_locks_a_tax_before_the_qualifying_swamp_is_sacrificed() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        SACRIFICE_LAND.into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 1,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 0,
            },
        },
    );
    defs.set_continuous_effects(
        SACRIFICE_LAND,
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![Change::Subtypes {
                add: ["Swamp".into()].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    for caster in SEATS {
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "tax-then-sacrifice",
            vec![
                object(BAUBLE, caster, Hand),
                object(SACRIFICE_LAND, caster, Battlefield),
                object("Plains", caster.opponent(), Battlefield),
                object("Damping Sphere", caster.opponent(), Battlefield),
            ],
        );
        g.act(Action::CastSpell {
            spell: id(&g, caster, Hand, BAUBLE),
            payment: ZERO,
        });
        g.pair();
        let cost = ManaCost {
            generic: 1,
            ..Default::default()
        };
        let option = prompt(&g, caster).unwrap().alternative.unwrap();
        assert_eq!(option.choice, AlternativePrompt::WithoutManaCost);
        assert_eq!(option.cost, cost);
        assert_eq!(
            g.game().spell_cast_prompt(caster, HAND),
            Err(Error::Payment)
        );
        let abilities = sources(&g, caster, SACRIFICE_LAND, Mana::Colorless);
        let funded = funding(&g, caster, &waived(), &abilities);
        assert_eq!(funded.cost, cost);
        assert_eq!(funded.available, [0, 0, 0, 0, 0, 1]);
        g.reject(caster, g.0.revision, waived());
        g.reject(caster, g.0.revision, staged(waived(), abilities.clone()));
        g.act(staged(
            waived().with_mana_allocation(funded.available).unwrap(),
            abilities,
        ));
        assert_eq!(public(&g.view(caster), SACRIFICE_LAND, Graveyard), 1);
        assert_eq!(g.view(caster).mana[caster.index()], ZERO);
        g.pair();
        assert_eq!(public(&g.view(caster), BEARS, Graveyard), 2);
        replay(&g, caster);
    }
}

#[test]
fn sorcery_stack_gate_and_counter_leave_the_creatures_unchanged() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "stack-and-counter",
            vec![
                object(BOLT, caster, Hand),
                object("Counterspell", opponent, Hand),
                object("Badlands", caster, Battlefield),
                object("Tundra", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.act(staged(
            cast(id(&g, caster, Hand, BOLT).0, Target::Player(opponent), RED),
            sources(&g, caster, "Badlands", Mana::Red),
        ));
        assert_eq!(
            g.game().spell_cast_prompt_for_payment(caster, HAND, true),
            Err(Error::Timing)
        );
        g.reject(caster, g.0.revision, waived());
        g.pair();
        let before = board(&g, caster);
        g.act(waived());
        g.pass();
        let sources = [
            sources(&g, opponent, "Tundra", Mana::Blue),
            sources(&g, opponent, "Island", Mana::Blue),
        ]
        .concat();
        g.act(staged(
            cast(
                id(&g, opponent, Hand, "Counterspell").0,
                Target::Object(g.top(caster)),
                [0, 2, 0, 0, 0, 0],
            ),
            sources,
        ));
        g.pair();
        assert_eq!(before["creatures"], board(&g, caster)["creatures"]);
        assert_eq!(public(&g.view(caster), CARD, Graveyard), 1);
        assert!(g.view(caster).stack.is_empty());
        replay(&g, caster);
    }
}
