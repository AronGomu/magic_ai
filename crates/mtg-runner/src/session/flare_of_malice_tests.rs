//! Flare of Malice through ordinary announcements, funding, and resolution.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const FLARE: &str = "Flare of Malice";
const BOWMASTERS: &str = "Orcish Bowmasters";
const HOGAAK: &str = "Hogaak, Arisen Necropolis";
const KAITO: &str = "Kaito, Bane of Nightmares";
const BEARS: &str = "Grizzly Bears";
const DAUTHI: &str = "Dauthi Voidwalker";
const COUNTER: &str = "Counterspell";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/flare-of-malice/windows.json";
const FILTER: SacrificeFilter = SacrificeFilter::GreatestManaValueCreatureOrPlaneswalker;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    payment: String,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
    cost_candidates: Vec<String>,
    candidates: Vec<String>,
    sacrifice: Option<String>,
    response: Option<String>,
    #[serde(default)]
    off_turn: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    source_file: &str,
    caster: Player,
    active: Player,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    let mut setup = vec![
        object(FLARE, caster, Hand),
        object("Ponder", caster.opponent(), Hand),
        object("Swamp", caster, Library),
        object("Island", caster.opponent(), Library),
    ];
    setup.extend(objects);
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        setup,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Flare of Malice v1".into(),
            file: source_file.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn get(g: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} for {owner:?} in {zone:?}"))
        .id
}

fn names(view: &View, ids: &[Id]) -> Vec<String> {
    let mut result: Vec<_> = ids
        .iter()
        .map(|id| view.characteristics[id].name.clone())
        .collect();
    result.sort();
    result
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let other = g.view(caster.opponent());
    assert_eq!(view.state.public_objects, other.state.public_objects);
    assert_eq!(view.stack, other.stack);
    let cards = |zone| {
        [caster, caster.opponent()].map(|owner| {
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
    json!({
        "battlefield": cards(Battlefield),
        "graveyard": cards(Graveyard),
        "exile": cards(Exile),
        "stack_size": view.stack.len(),
    })
}

fn spell_prompt(g: &Fixture<'_>, caster: Player) -> CostPrompt {
    let spell = Query::SpellCast(Id(1));
    let snapshot = g.game().snapshot().clone();
    let revision = g.0.revision;
    assert!(
        g.0.query_for_payment(revision, caster.opponent(), spell.clone(), true)
            .is_err()
    );
    let Prompt::SpellCast(prompt) =
        g.0.query_for_payment(revision, caster, spell, true)
            .unwrap()
    else {
        panic!("expected ordinary untargeted spell announcement");
    };
    assert_eq!(g.game().snapshot(), &snapshot);
    prompt
}

fn sacrifice_cost(creature: Id) -> Action {
    Action::CastSpellPaid {
        spell: Id(1),
        payment: CastPayment::Alternative(AlternativePayment::SacrificeCreature { creature }),
    }
}

fn choose(permanent: Id) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::SacrificePermanent { permanent },
    }
}

fn funding(g: &Fixture<'_>, caster: Player, action: &Action, abilities: &[ManaUse]) -> Action {
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: abilities.to_vec(),
    };
    let revision = g.0.revision;
    let snapshot = g.game().snapshot().clone();
    let Prompt::ManaPayment(prompt) =
        g.0.query_for_payment(revision, caster, query, true)
            .unwrap()
    else {
        panic!("expected staged funding");
    };
    assert_eq!(g.game().snapshot(), &snapshot);
    action
        .clone()
        .with_mana_allocation(prompt.cost.mana_payment(prompt.available).unwrap())
        .unwrap()
}

fn decisions(g: &Fixture<'_>, caster: Player, spell: Id) -> Vec<Id> {
    let opponent = caster.opponent();
    let mine = g.0.observe(caster).unwrap();
    let theirs = g.0.observe(opponent).unwrap();
    assert_eq!(mine.prompt, None);
    for frame in [&mine, &theirs] {
        assert_eq!(
            frame.status,
            Status::Decision {
                actor: opponent,
                control: Control::Human,
            }
        );
        assert_eq!(
            frame.game.as_ref().unwrap().resolving,
            Some(ResolutionView {
                object: spell,
                controller: caster,
                decision_actor: opponent,
            })
        );
    }
    assert!(g.game().priority_prompt(opponent).is_err());
    let Some(Prompt::Resolution(ResolutionPrompt::SacrificePermanent {
        actor,
        filter: FILTER,
        candidates,
    })) = theirs.prompt
    else {
        panic!("expected the opponent's choice during resolution");
    };
    assert_eq!(actor, opponent);
    candidates
}

fn write(var: &str, name: &str, value: &impl Serialize) {
    if let Some(path) = std::env::var_os(var) {
        std::fs::write(
            Path::new(&path).join(format!("{name}.json")),
            serde_json::to_vec(value).unwrap(),
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    rules::verify(
        &serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap(),
        defs,
    )
    .unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    for (index, expected) in &g.1 {
        assert_eq!(&record.case.decisions[*index], expected);
    }
    write("FLARE_RECORDINGS", &record.case.name, &record);
    record
}

fn run_window(defs: &Definitions, w: &Window, caster: Player) {
    let opponent = caster.opponent();
    let mut objects = vec![];
    if w.response.as_deref() == Some(COUNTER) {
        objects.push(object(COUNTER, opponent, Hand));
    }
    for (owner, cards) in [
        (caster, &w.caster_battlefield),
        (opponent, &w.opponent_battlefield),
    ] {
        objects.extend(cards.iter().map(|card| object(card, owner, Battlefield)));
    }
    let active = if w.off_turn { opponent } else { caster };
    let mut g = fixture(defs, &w.name, WINDOWS, caster, active, objects);
    if w.off_turn {
        g.pass();
    }

    let prompt = spell_prompt(&g, caster);
    assert_eq!(prompt.cost.generic, 2);
    assert_eq!(prompt.cost.required, [0, 0, 2, 0, 0, 0]);
    let cost_ids = match prompt.alternative {
        Some(AlternativeCastOption {
            choice:
                AlternativePrompt::SacrificeNontokenCreature {
                    candidates,
                    color: Color::Black,
                },
            cost,
        }) if cost.is_zero() => candidates,
        None => vec![],
        other => panic!("wrong alternative cost: {other:?}"),
    };
    let view = g.view(caster);
    assert!(view.stack.is_empty());
    assert!(view.revealed_cards.is_empty());
    assert!(!serde_json::to_string(&view).unwrap().contains("Ponder"));
    assert_eq!(view.mana_values[&Id(1)], 4);
    assert_eq!(
        view.characteristics[&Id(1)].types,
        [CardType::Instant].into()
    );
    assert_eq!(view.characteristics[&Id(1)].colors, [Color::Black].into());
    let candidates = names(&view, &cost_ids);
    assert_eq!(candidates, w.cost_candidates);
    let mut trace = json!({
        "initial": {"mana_value": view.mana_values[&Id(1)], "cost_candidates": candidates,
                    "public": board(&g, caster)},
        "cast": null,
        "decision": null,
    });

    let revision = g.0.revision;
    for invalid in view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && !cost_ids.contains(&o.id))
    {
        g.reject(caster, revision, sacrifice_cost(invalid.id));
    }
    let mana = Action::CastSpell {
        spell: Id(1),
        payment: [0; 6],
    };
    g.reject(caster, revision, staged(mana.clone(), vec![]));

    if w.payment != "blocked" {
        let (action, abilities, paid) = if w.payment == "sacrifice" {
            let &[creature] = cost_ids.as_slice() else {
                panic!("expecting exactly one payment candidate");
            };
            let action = sacrifice_cost(creature);
            g.reject(opponent, revision, action.clone());
            (action, vec![], 0)
        } else {
            assert_eq!(w.payment, "mana");
            let abilities: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Battlefield && o.owner == caster)
                .filter_map(|o| match o.card.as_str() {
                    "Swamp" => Some(use_mana(o.id.0, Mana::Black)),
                    "Island" => Some(use_mana(o.id.0, Mana::Blue)),
                    _ => None,
                })
                .collect();
            assert_eq!(abilities.len(), 4);
            (mana, abilities, 4)
        };
        if paid == 0 {
            g.act(action);
        } else {
            let paid_action = funding(&g, caster, &action, &abilities);
            g.act(staged(paid_action, abilities));
        }
        let spell = g.top(caster);
        let cast_view = g.view(caster);
        let item = &cast_view.stack[0];
        assert_eq!((item.object, item.controller), (spell, caster));
        assert_ne!(spell, Id(1));
        assert_eq!(cast_view.mana_values[&spell], 4);
        assert_eq!(cast_view.mana[caster.index()], [0; 6]);
        assert!(
            matches!(&item.kind, SpellKind::Instructions { instructions, x: None }
            if instructions == &[Instruction::EachOpponentSacrifices { filter: FILTER }])
        );
        assert!(cast_view.resolving.is_none());
        if w.payment == "sacrifice" {
            assert_eq!(
                item.cost_choice,
                Some(CastCostChoice::Alternative {
                    payment: AlternativePayment::SacrificeCreature {
                        creature: cost_ids[0]
                    },
                    life_paid: 0,
                })
            );
            let destination = if w.opponent_battlefield.iter().any(|name| name == DAUTHI) {
                Exile
            } else {
                Graveyard
            };
            let moved = get(&g, caster, BOWMASTERS, destination);
            assert_ne!(moved, cost_ids[0]);
            assert!(!cast_view.characteristics.contains_key(&cost_ids[0]));
        } else {
            assert_eq!(item.cost_choice, None);
            assert!(
                cost_ids
                    .iter()
                    .all(|id| cast_view.characteristics[id].zone == Battlefield)
            );
        }
        trace["cast"] = json!({
            "mana_value": cast_view.mana_values[&spell], "mana_paid": paid,
            "payment": w.payment, "targets": 0, "public": board(&g, caster),
        });

        match w.response.as_deref() {
            Some(COUNTER) => {
                g.pass();
                let answer = get(&g, opponent, COUNTER, Hand);
                let abilities = g
                    .view(opponent)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| {
                        o.zone == Battlefield && o.controller == opponent && o.card == "Island"
                    })
                    .map(|o| use_mana(o.id.0, Mana::Blue))
                    .collect();
                g.act(staged(
                    cast(answer.0, Target::Object(spell), [0, 2, 0, 0, 0, 0]),
                    abilities,
                ));
                g.pair();
            }
            Some("Karakas") => {
                g.pass();
                let hogaak = get(&g, opponent, HOGAAK, Battlefield);
                g.act(Action::ActivateLand {
                    source: get(&g, opponent, "Karakas", Battlefield),
                    target: Target::Object(hogaak),
                });
                g.pair();
                assert_no_private_id(&g.view(caster), get(&g, opponent, HOGAAK, Hand));
                let kaito = get(&g, opponent, KAITO, Battlefield);
                assert!(
                    g.view(caster).characteristics[&kaito]
                        .abilities
                        .contains("Hexproof")
                );
                g.pair();
            }
            None => g.pair(),
            Some(other) => panic!("unknown response {other}"),
        }
        assert_eq!(g.view(caster).resolving.is_some(), w.sacrifice.is_some());
        if let Some(card) = &w.sacrifice {
            let candidates = decisions(&g, caster, spell);
            assert_eq!(names(&g.view(opponent), &candidates), w.candidates);
            let selected = get(&g, opponent, card, Battlefield);
            let action = choose(selected);
            let revision = g.0.revision;
            g.reject(caster, revision, action.clone());
            g.reject(opponent, revision - 1, action.clone());
            g.reject(opponent, revision, choose(spell));
            if let Some(bears) = g
                .view(opponent)
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Battlefield && o.owner == opponent && o.card == BEARS)
            {
                assert!(!candidates.contains(&bears.id));
                g.reject(opponent, revision, choose(bears.id));
            }
            trace["decision"] = json!({
                "chooser": "opponent", "candidates": w.candidates,
                "selected": card, "mana_value": g.view(opponent).mana_values[&selected],
            });
            g.act(action);
            assert!(!g.view(opponent).characteristics.contains_key(&selected));
            if card != "Fish Token" {
                assert_ne!(get(&g, opponent, card, Graveyard), selected);
            } else {
                assert_eq!(public(&g.view(opponent), card, Graveyard), 0);
            }
        }
        let destination = if w.opponent_battlefield.iter().any(|name| name == DAUTHI) {
            Exile
        } else {
            Graveyard
        };
        let finished = get(&g, caster, FLARE, destination);
        assert_ne!(finished, spell);
        assert_eq!(g.view(caster).mana_values[&finished], 4);
    }
    assert!(g.view(caster).stack.is_empty());
    trace["final"] = board(&g, caster);
    let record = replay(&g);
    write("FLARE_PROJECTIONS", &record.case.name, &trace);
}

#[test]
fn ordinary_cast_and_resolution_windows_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/flare-of-malice/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, window, caster);
        }
    }
}

#[test]
fn alternative_keeps_the_locked_tax_and_funds_it_with_a_mana_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "taxed-sacrifice",
            file!(),
            caster,
            caster,
            vec![
                object("Damping Sphere", opponent, Battlefield),
                object("Tormod's Crypt", caster, Hand),
                object(BOWMASTERS, caster, Battlefield),
                object("Lotus Petal", caster, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        let crypt = get(&g, caster, "Tormod's Crypt", Hand);
        g.act(Action::CastSpell {
            spell: crypt,
            payment: [0; 6],
        });
        g.pair();
        let prompt = spell_prompt(&g, caster);
        assert_eq!(prompt.cost.generic, 3);
        assert_eq!(prompt.alternative.unwrap().cost.generic, 1);
        let creature = get(&g, caster, BOWMASTERS, Battlefield);
        let spell = sacrifice_cost(creature);
        let petal = get(&g, caster, "Lotus Petal", Battlefield);
        // Funding may sacrifice a different permanent, and the cast still owes the tax.
        let abilities = vec![use_mana(petal.0, Mana::Black)];
        let revision = g.0.revision;
        g.reject(caster, revision, staged(spell.clone(), vec![]));
        g.reject(caster, revision, staged(spell.clone(), abilities.clone()));
        g.reject(
            caster,
            revision,
            staged(sacrifice_cost(petal), abilities.clone()),
        );
        let paid = funding(&g, caster, &spell, &abilities);
        assert_eq!(
            paid,
            spell.with_mana_allocation([0, 0, 1, 0, 0, 0]).unwrap()
        );
        g.act(staged(paid, abilities));
        let stack_id = g.top(caster);
        assert_eq!(g.view(caster).mana_values[&stack_id], 4);
        assert_eq!(public(&g.view(caster), "Lotus Petal", Graveyard), 1);
        assert_eq!(public(&g.view(caster), BOWMASTERS, Graveyard), 1);
        g.pair();
        let bears = get(&g, opponent, BEARS, Battlefield);
        assert_eq!(decisions(&g, caster, stack_id), vec![bears]);
        g.act(choose(bears));
        replay(&g);
    }
}

#[test]
fn black_token_cannot_pay_and_a_sacrifice_can_be_replaced_by_exile() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "token-ineligible",
            file!(),
            caster,
            caster,
            vec![
                object("Lazotep Reaver", caster, Hand),
                object("Swamp", caster, Battlefield),
                object("Island", caster, Battlefield),
                object(DAUTHI, caster, Battlefield),
                object(BEARS, opponent, Battlefield),
            ],
        );
        let reaver = get(&g, caster, "Lazotep Reaver", Hand);
        g.act(staged(
            Action::CastCreature {
                spell: reaver,
                payment: [0, 1, 1, 0, 0, 0],
            },
            vec![
                use_mana(get(&g, caster, "Swamp", Battlefield).0, Mana::Black),
                use_mana(get(&g, caster, "Island", Battlefield).0, Mana::Blue),
            ],
        ));
        g.pair();
        g.pair();
        let token = get(&g, caster, "Zombie Army Token", Battlefield);
        let reaver = get(&g, caster, "Lazotep Reaver", Battlefield);
        let dauthi = get(&g, caster, DAUTHI, Battlefield);
        let view = g.view(caster);
        assert_eq!(view.characteristics[&token].colors, [Color::Black].into());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == token && o.token)
        );
        let cost = spell_prompt(&g, caster).alternative.unwrap();
        assert_eq!(
            cost.choice,
            AlternativePrompt::SacrificeNontokenCreature {
                color: Color::Black,
                candidates: vec![dauthi, reaver],
            }
        );
        g.reject(caster, g.0.revision, sacrifice_cost(token));
        g.act(sacrifice_cost(reaver));
        let spell = g.top(caster);
        g.pair();
        let bears = get(&g, opponent, BEARS, Battlefield);
        assert_eq!(decisions(&g, caster, spell), vec![bears]);
        g.act(choose(bears));
        let fresh = get(&g, opponent, BEARS, Exile);
        assert_ne!(fresh, bears);
        assert!(g.view(opponent).state.public_objects.iter().any(|o| {
            o.id == fresh && o.counters.get(&mtg_core::CounterKind::Void) == Some(&1)
        }));
        assert_eq!(public(&g.view(opponent), BEARS, Graveyard), 0);
        replay(&g);
    }
}

#[test]
fn ranking_uses_live_copiable_mana_value() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = vec![
            object(BOWMASTERS, caster, Battlefield),
            object("Craw Wurm", caster, Battlefield),
            object(BEARS, opponent, Battlefield),
            object("Mockingbird", opponent, Hand),
        ];
        objects.extend((0..6).map(|_| object("Island", opponent, Battlefield)));
        let mut g = fixture(&defs, "live-copy-value", file!(), caster, opponent, objects);
        let bird = get(&g, opponent, "Mockingbird", Hand);
        let sources = g
            .view(opponent)
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Battlefield && o.controller == opponent && o.card == "Island")
            .map(|o| use_mana(o.id.0, Mana::Blue))
            .collect();
        g.act(staged(
            Action::CastSpellWithX {
                spell: bird,
                x: 5,
                payment: [0, 6, 0, 0, 0, 0],
            },
            sources,
        ));
        g.pair();
        g.act(Action::ChooseEntryCopy {
            template: Some(get(&g, caster, "Craw Wurm", Battlefield)),
        });
        let copy = get(&g, opponent, "Craw Wurm", Battlefield);
        assert_eq!(g.view(caster).mana_values[&copy], 6);
        g.pass();
        g.act(sacrifice_cost(get(&g, caster, BOWMASTERS, Battlefield)));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(decisions(&g, caster, spell), vec![copy]);
        g.act(choose(copy));
        get(&g, opponent, "Mockingbird", Graveyard);
        replay(&g);
    }
}

#[test]
fn development_bot_pays_sacrifice_and_chooses_a_current_maximum() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "bot-sacrifice",
            file!(),
            caster,
            caster,
            vec![
                object(BOWMASTERS, caster, Battlefield),
                object(BEARS, opponent, Battlefield),
                object("Brazen Borrower", opponent, Battlefield),
            ],
        );
        g.bot(&sacrifice_cost(get(&g, caster, BOWMASTERS, Battlefield)));
        let spell = g.top(caster);
        g.pair();
        let borrower = get(&g, opponent, "Brazen Borrower", Battlefield);
        assert_eq!(decisions(&g, caster, spell), vec![borrower]);
        g.bot(&choose(borrower));
        replay(&g);

        let mut empty = fixture(
            &defs,
            "bot-empty",
            file!(),
            caster,
            caster,
            vec![object(BOWMASTERS, caster, Battlefield)],
        );
        empty.bot(&Action::Pass);
        assert_eq!(get(&empty, caster, FLARE, Hand), Id(1));
        replay(&empty);
    }
}
