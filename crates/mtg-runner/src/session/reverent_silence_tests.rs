//! Both seats enter the shared Session cast, funding and resolution windows.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Reverent Silence";
const BEANSTALK: &str = "Up the Beanstalk";
const SPELL: Id = Id(1);
const ZERO: [u16; 6] = [0; 6];
const NORMAL: [u16; 6] = [3, 0, 0, 0, 1, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Payment {
    Mana,
    Alternative,
    Blocked,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    caster_lands: Vec<String>,
    #[serde(default)]
    opponent_lands: Vec<String>,
    opponent_enchantment: Option<String>,
    alternative: bool,
    payment: Payment,
    #[serde(default)]
    tapped: bool,
    #[serde(default)]
    off_turn: bool,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    countered: bool,
}

fn ordinary(payment: [u16; 6]) -> Action {
    Action::CastSpell {
        spell: SPELL,
        payment,
    }
}

fn alternative() -> Action {
    Action::CastSpellPaid {
        spell: SPELL,
        payment: CastPayment::Alternative(AlternativePayment::OpponentGainsLife),
    }
}

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    active: Player,
    name: &str,
    life: [i32; 2],
    extras: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let opponent = caster.opponent();
    let objects = [
        object(CARD, caster, Hand),
        object("Ponder", opponent, Hand),
        object("Grizzly Bears", caster, Battlefield),
        object("Mishra's Bauble", opponent, Battlefield),
    ]
    .into_iter()
    .chain(extras)
    .collect();
    Fixture::with_source(
        defs,
        active,
        life,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Reverent Silence v1".into(),
            file: file!().into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn cast_prompt(g: &Fixture<'_>, caster: Player) -> Result<CostPrompt, String> {
    let query = Query::SpellCast(SPELL);
    assert!(
        g.0.query_for_payment(g.0.revision, caster.opponent(), query.clone(), true)
            .is_err()
    );
    match g.0.query_for_payment(g.0.revision, caster, query, true)? {
        Prompt::SpellCast(p) => Ok(p),
        other => panic!("unexpected cast prompt: {other:?}"),
    }
}

fn funding(
    g: &Fixture<'_>,
    caster: Player,
    action: Action,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let before = g.game().snapshot().clone();
    let frames = g.0.inspect().unwrap();
    let Prompt::ManaPayment(p) =
        g.0.query_for_payment(
            g.0.revision,
            caster,
            Query::ManaPayment {
                action: Box::new(action),
                abilities: abilities.to_vec(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected funding prompt");
    };
    assert_eq!(&before, g.game().snapshot());
    assert_eq!(frames, g.0.inspect().unwrap());
    p
}

fn sources(g: &Fixture<'_>, caster: Player, name: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(caster)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == name && o.controller == caster && o.zone == Battlefield && !o.tapped)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let names = |zone| {
        seats.map(|player| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| {
                    o.zone == zone
                        && if zone == Battlefield {
                            o.controller == player
                        } else {
                            o.owner == player
                        }
                })
                .map(|o| o.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "battlefield": names(Battlefield),
        "graveyards": names(Graveyard),
        "exile": names(Zone::Exile),
        "life": seats.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len(),
    })
}

fn export(dir: &str, name: &str, contents: impl Serialize) {
    if let Some(out) = std::env::var_os(dir) {
        std::fs::write(
            Path::new(&out).join(format!("{name}.json")),
            serde_json::to_vec(&contents).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>, stock: bool) {
    let active = g.0.game.as_ref().unwrap();
    let record = active
        .log
        .finish_prepared(&active.game, g.0.definitions)
        .unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    assert_eq!(record, serde_json::from_slice(&bytes).unwrap());
    assert_eq!(
        record,
        rules::execute(&record.case, g.0.definitions).unwrap()
    );
    rules::verify(&record, g.0.definitions).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    for (index, expected) in &g.1 {
        assert_eq!(&record.case.decisions[*index], expected);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.state.life, two.state.life);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    if stock {
        export("SILENCE_RECORDINGS", &record.case.name, &record);
    }
}

fn run_window(defs: &Definitions, caster: Player, w: &Window) {
    let opponent = caster.opponent();
    let active = if w.off_turn { opponent } else { caster };
    let extras = w
        .caster_lands
        .iter()
        .map(|card| object(card, caster, Battlefield))
        .chain(
            w.opponent_lands
                .iter()
                .map(|card| object(card, opponent, Battlefield)),
        )
        .chain((!w.empty).then(|| object(BEANSTALK, caster, Battlefield)))
        .chain((!w.empty).then(|| {
            object(
                w.opponent_enchantment.as_deref().unwrap_or(BEANSTALK),
                opponent,
                Battlefield,
            )
        }))
        .chain(w.countered.then(|| object("Counterspell", opponent, Hand)));
    let mut g = fixture(defs, caster, active, &w.name, [20; 2], extras);
    if w.off_turn {
        g.pass();
    }
    if w.tapped {
        let [use_land] = sources(&g, caster, "Bayou", Mana::Black)[..] else {
            panic!("expected Bayou");
        };
        tap(&mut g, use_land.source.0, use_land.mana);
        assert!(
            g.view(caster)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == use_land.source && o.tapped)
        );
    }
    let view = g.view(caster);
    let characteristics = &view.characteristics[&SPELL];
    assert_eq!(characteristics.types, [CardType::Sorcery].into());
    assert_eq!(characteristics.colors, [Color::Green].into());
    assert_eq!(view.mana_values[&SPELL], 4);
    assert_no_private_id(&g.view(opponent), SPELL);
    let prompt = cast_prompt(&g, caster);
    let priority = g.game().priority_prompt_for_payment(caster, true).unwrap();
    assert!(!priority.spells.contains(&SPELL));
    assert_eq!(priority.untargeted_spells.contains(&SPELL), !w.off_turn);
    if w.off_turn {
        assert!(prompt.is_err());
    } else {
        let p = prompt.as_ref().unwrap();
        assert_eq!(
            p.cost,
            ManaCost {
                required: [0, 0, 0, 0, 1, 0],
                generic: 3,
                ..Default::default()
            }
        );
        assert_eq!(
            p.alternative,
            w.alternative.then_some(AlternativeCastOption {
                choice: AlternativePrompt::OpponentGainsLife { life: 6 },
                cost: ManaCost::default(),
            })
        );
    }

    let before = board(&g, caster);
    let mut projection = json!({"initial": {
        "mana_value": view.mana_values[&SPELL],
        "sorcery": true, "green": true, "alternative": w.alternative,
        "state": before,
    }});
    let revision = g.0.revision;
    g.reject(
        caster,
        revision,
        Action::CastSpellPaid {
            spell: SPELL,
            payment: CastPayment::Alternative(AlternativePayment::WithoutManaCost),
        },
    );
    if !w.alternative {
        g.reject(caster, revision, alternative());
    }
    if w.payment == Payment::Blocked {
        g.reject(caster, revision, ordinary(NORMAL));
        assert_eq!(board(&g, caster), before);
    } else {
        let (action, allocation) = if w.payment == Payment::Mana {
            let sources = [
                sources(&g, caster, "Forest", Mana::Green),
                sources(&g, caster, "Plains", Mana::White),
            ]
            .concat();
            let p = funding(&g, caster, ordinary(ZERO), &sources);
            assert_eq!(p.cost, prompt.unwrap().cost);
            assert_eq!(p.available, NORMAL);
            g.reject(
                caster,
                revision,
                staged(ordinary([2, 0, 0, 0, 1, 0]), sources.clone()),
            );
            (staged(ordinary(NORMAL), sources), p.available)
        } else {
            assert_eq!(
                g.game().mana_payment_prompt(caster, &alternative(), &[]),
                Err(Error::Payment)
            );
            g.reject(caster, revision, ordinary(ZERO));
            (alternative(), view.mana[caster.index()])
        };
        g.reject(opponent, revision, action.clone());
        g.reject(caster, revision + 1, action.clone());
        if w.name == "basic-forest" {
            g.bot(&alternative());
        } else {
            g.act(action);
        }
        let view = g.view(caster);
        let [spell] = view.stack.as_slice() else {
            panic!("expected {CARD} on stack");
        };
        assert_ne!(spell.object, SPELL);
        assert_eq!(spell.controller, caster);
        assert_eq!(view.mana_values[&spell.object], 4);
        assert_eq!(
            view.characteristics[&spell.object].types,
            [CardType::Sorcery].into()
        );
        let alternate = w.payment == Payment::Alternative;
        assert_eq!(
            spell.cost_choice,
            alternate.then_some(CastCostChoice::Alternative {
                payment: AlternativePayment::OpponentGainsLife,
                life_paid: 0,
            })
        );
        assert!(matches!(
            spell.kind,
            SpellKind::Instructions { x: None, .. }
        ));
        assert_eq!(view.state.life[caster.index()], 20);
        assert_eq!(
            view.state.life[opponent.index()],
            if alternate { 26 } else { 20 }
        );
        let mana_paid: u16 = allocation
            .into_iter()
            .zip(view.mana[caster.index()])
            .map(|(pre, post)| pre - post)
            .sum();
        assert_eq!(mana_paid, if alternate { 0 } else { 4 });
        let announced = board(&g, caster);
        assert_eq!(announced["battlefield"], before["battlefield"]);
        projection["cast"] = json!({
            "mana_value": view.mana_values[&spell.object], "mana_paid": mana_paid,
            "alternative": alternate, "targets": 0, "state": announced,
        });
        if w.countered {
            g.pass();
            let counter = g
                .view(opponent)
                .state
                .own_hand
                .iter()
                .find(|o| o.card == "Counterspell")
                .unwrap()
                .id;
            g.act(staged(
                cast(counter.0, Target::Object(spell.object), [0, 2, 0, 0, 0, 0]),
                sources(&g, opponent, "Island", Mana::Blue),
            ));
        }
        g.pair();
        let resolved = g.view(caster);
        assert!(resolved.stack.is_empty());
        assert_eq!(resolved.state.life, view.state.life);
        let grave = resolved
            .state
            .public_objects
            .iter()
            .find(|o| o.card == CARD && o.zone == Graveyard && o.owner == caster)
            .unwrap();
        assert_ne!(grave.id, spell.object);
        assert_ne!(grave.id, SPELL);
        assert_eq!(
            public(&resolved, BEANSTALK, Battlefield),
            if w.countered { 2 } else { 0 }
        );
        assert_eq!(public(&resolved, "Grizzly Bears", Battlefield), 1);
        assert_eq!(public(&resolved, "Mishra's Bauble", Battlefield), 1);
        if let Some(enchantment) = &w.opponent_enchantment {
            assert_eq!(public(&resolved, enchantment, Graveyard), 1);
            if enchantment == "Leyline of the Void" {
                assert_eq!(public(&resolved, BEANSTALK, Zone::Exile), 1);
            }
        }
    }
    projection["resolved"] = board(&g, caster);
    export(
        "SILENCE_PROJECTIONS",
        &format!("{}-{caster:?}", w.name),
        projection,
    );
    replay(&g, true);
}

#[test]
fn printed_cast_and_destruction_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/reverent-silence/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, caster, window);
        }
    }
}

#[test]
fn pays_locked_tax_and_life_after_sacrificing_the_qualifying_forest() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let land = "Sacrifice Forest fixture";
    defs.insert(
        land.into(),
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
        land,
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![Change::Subtypes {
                add: ["Forest".into()].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    for caster in SEATS {
        let opponent = caster.opponent();
        let zero_action = alternative();
        for opponent_life in [20, i32::MAX] {
            let mut life = [20; 2];
            life[opponent.index()] = opponent_life;
            let mut g = fixture(
                &defs,
                caster,
                caster,
                "staged-tax",
                life,
                [
                    object("Lotus Petal", caster, Hand),
                    object(land, caster, Battlefield),
                    object("Damping Sphere", opponent, Battlefield),
                    object(BEANSTALK, opponent, Battlefield),
                ],
            );
            let petal = g
                .view(caster)
                .state
                .own_hand
                .iter()
                .find(|o| o.card == "Lotus Petal")
                .unwrap()
                .id;
            g.act(Action::CastSpell {
                spell: petal,
                payment: ZERO,
            });
            g.pair();
            let cost = ManaCost {
                generic: 1,
                ..Default::default()
            };
            assert_eq!(
                cast_prompt(&g, caster).unwrap().alternative.unwrap().cost,
                cost
            );
            let abilities = sources(&g, caster, land, Mana::Colorless);
            let p = funding(&g, caster, zero_action.clone(), &abilities);
            assert_eq!(p.cost, cost);
            assert_eq!(p.available, [0, 0, 0, 0, 0, 1]);
            g.reject(
                caster,
                g.0.revision,
                staged(zero_action.clone(), abilities.clone()),
            );
            let paid = staged(
                zero_action
                    .clone()
                    .with_mana_allocation(p.available)
                    .unwrap(),
                abilities,
            );
            if opponent_life == i32::MAX {
                g.reject(caster, g.0.revision, paid);
            } else {
                g.act(paid);
                assert_eq!(g.view(opponent).state.life[opponent.index()], 26);
                assert_eq!(public(&g.view(caster), land, Graveyard), 1);
                g.pair();
                assert_eq!(public(&g.view(caster), BEANSTALK, Graveyard), 1);
                assert_eq!(public(&g.view(caster), "Damping Sphere", Battlefield), 1);
            }
            replay(&g, false);
        }
    }
}

#[test]
fn free_card_copy_preserves_cost_exclusivity_and_sweeps_current_types() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let copier = "Free card copy fixture";
    let fragile = "Hexproof enchantment creature fixture";
    let durable = "Indestructible enchantment creature fixture";
    defs.insert(
        copier.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for (name, keyword) in [
        (fragile, Keyword::Hexproof),
        (durable, Keyword::Indestructible),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                additional_types: [CardType::Enchantment].into(),
                keywords: [keyword].into(),
                abilities: Default::default(),
            },
        );
    }
    defs.set_continuous_effects(
        "Mishra's Bauble",
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![Change::Types {
                add: [CardType::Enchantment].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "free-copy-current-types",
            [20; 2],
            [
                object(copier, caster, Hand),
                object(CARD, caster, Graveyard),
                object("Forest", caster, Battlefield),
                object(fragile, opponent, Battlefield),
                object(durable, opponent, Battlefield),
            ],
        );
        let view = g.view(caster);
        let copy_spell = view
            .state
            .own_hand
            .iter()
            .find(|o| o.card == copier)
            .unwrap()
            .id;
        let original = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == CARD && o.zone == Graveyard)
            .unwrap()
            .id;
        g.act(cast(copy_spell.0, Target::Object(original), ZERO));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(p))) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected a card-copy cast permission");
        };
        assert_eq!(p.original, original);
        assert!(p.without_mana_cost);
        let Some(ResolutionCastOptions::Untargeted(cast)) = &p.options else {
            panic!("expected untargeted sorcery");
        };
        assert!(cast.cost.is_zero());
        assert!(cast.alternative.is_none());
        let choose = |cast| Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(cast)),
            },
        };
        g.reject(
            caster,
            g.0.revision,
            choose(Action::CastSpellPaid {
                spell: p.copy,
                payment: CastPayment::Alternative(AlternativePayment::OpponentGainsLife),
            }),
        );
        g.act(choose(Action::CastSpell {
            spell: p.copy,
            payment: ZERO,
        }));
        let view = g.view(caster);
        assert_eq!(
            view.stack[0].cost_choice,
            Some(CastCostChoice::WithoutManaCost)
        );
        g.pair();
        let view = g.view(caster);
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(public(&view, durable, Battlefield), 1);
        assert_eq!(public(&view, fragile, Graveyard), 1);
        assert_eq!(public(&view, "Mishra's Bauble", Graveyard), 1);
        assert_eq!(public(&view, "Grizzly Bears", Battlefield), 1);
        assert_eq!(public(&view, CARD, Graveyard), 1);
        replay(&g, false);
    }
}
