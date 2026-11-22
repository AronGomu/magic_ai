//! Nethergoyf through ordinary priority, staged costs, both observations and replay.
use super::*;
use serde_json::{Value, json};

const CARD: &str = "Nethergoyf";
const KARN: &str = "Karn, Argent Defender";
const PETAL: &str = "Lotus Petal";
const WINDOWS: &str = "fixtures/nethergoyf/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const RECORDINGS: &str = "NETHERGOYF_RECORDINGS";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    origin: Zone,
    swamps: u16,
    graveyard: Vec<String>,
    exile: Option<Vec<String>>,
    opponent_permanent: Option<String>,
    #[serde(default)]
    counter: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    file: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Nethergoyf v1".into(),
            file: file.into(),
            method: format!("nethergoyf-{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, viewer: Player, owner: Player, zone: Zone, name: &str) -> Id {
    let v = g.view(viewer);
    v.state
        .own_hand
        .iter()
        .chain(&v.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {zone:?} for {owner:?}"))
        .id
}

fn black(amount: u16) -> [u16; 6] {
    [0, 0, amount, 0, 0, 0]
}

fn escape(spell: Id, exile: Vec<Id>, payment: [u16; 6]) -> Action {
    Action::CastCreatureWithEscape {
        spell,
        exile,
        payment,
    }
}

fn staged(action: Action, abilities: &[ManaUse]) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: abilities.to_vec(),
    }
}

fn sources(g: &Fixture<'_>, actor: Player, name: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == actor && o.zone == Battlefield && o.card == name && !o.tapped)
        .map(|o| ManaUse { source: o.id, mana })
        .collect()
}

fn preview(g: &Fixture<'_>, actor: Player, action: &Action, uses: &[ManaUse]) -> ManaPaymentPrompt {
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: uses.to_vec(),
    };
    let before = g.game().snapshot().clone();
    let revision = g.0.revision;
    assert!(
        g.0.query(revision, actor.opponent(), query.clone())
            .is_err()
    );
    assert!(g.0.query(revision + 1, actor, query.clone()).is_err());
    let Prompt::ManaPayment(prompt) = g.0.query(revision, actor, query).unwrap() else {
        panic!("missing payment prompt");
    };
    assert_eq!(g.game().snapshot(), &before);
    assert_eq!(g.0.revision, revision);
    prompt
}

fn projection(g: &Fixture<'_>, actor: Player, id: Id) -> Value {
    let view = g.view(actor);
    let zones = |zone| {
        [actor, actor.opponent()].map(|seat| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == seat && o.zone == zone)
                .map(|o| &o.card)
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "graveyard": zones(Graveyard),
        "exile": zones(Exile),
        "zone": view.characteristics[&id].zone,
        "stats": view.characteristics[&id].stats.unwrap(),
        "mana_value": view.mana_values[&id],
        "stack": view.stack.len(),
        "swamps_tapped": view.state.public_objects.iter().filter(|o|
             o.controller == actor && o.zone == Battlefield && o.card == "Swamp" && o.tapped).count(),
    })
}

#[test]
fn nethergoyf_paired_hand_escape_threshold_counter_and_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("NETHERGOYF_CATALOGUE") {
        let names: Vec<_> = defs.keys().collect();
        std::fs::write(path, serde_json::to_vec(&names).unwrap()).unwrap();
    }
    let rows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/nethergoyf/windows.json")).unwrap();
    for row in rows {
        for a in SEATS {
            let b = a.opponent();
            let mut objects = vec![
                object(CARD, a, row.origin),
                object("Brainstorm", a, Exile),
                object("Grizzly Bears", b, Graveyard),
                object("Lightning Bolt", b, Graveyard),
            ];
            objects.extend(row.graveyard.iter().map(|c| object(c, a, Graveyard)));
            objects.extend((0..row.swamps).map(|_| object("Swamp", a, Battlefield)));
            if let Some(name) = &row.opponent_permanent {
                objects.push(object(name, b, Battlefield));
            }
            if row.counter {
                objects.push(object("Counterspell", b, Hand));
                objects.extend((0..2).map(|_| object("Island", b, Battlefield)));
            }
            let mut g = fixture(&defs, a, &row.name, WINDOWS, objects);
            let card = find(&g, a, a, row.origin, CARD);
            let c = &g.view(a).characteristics[&card];
            assert_eq!(c.types, [CardType::Creature].into());
            assert_eq!(c.subtypes, ["Lhurgoyf".to_string()].into());
            assert_eq!(c.colors, [Color::Black].into());
            if row.origin == Hand {
                assert!(!g.view(b).characteristics.contains_key(&card));
                assert_eq!(c.stats, Some((2, 3)));
            } else {
                assert_eq!(g.view(b).characteristics[&card], *c);
            }
            let staged_priority = g.game().priority_prompt_for_payment(a, true).unwrap();
            let playable = staged_priority.creature_spells.contains(&card);
            let mut trace = json!({"playable": playable, "before": projection(&g, a, card)});
            assert_eq!(playable, row.exile.is_some());
            let uses = sources(&g, a, "Swamp", Mana::Black);
            let Some(exiles) = &row.exile else {
                let attempted: Vec<_> = g
                    .view(a)
                    .state
                    .public_objects
                    .into_iter()
                    .filter(|o| o.owner == a && o.zone == Graveyard && o.id != card)
                    .map(|o| o.id)
                    .collect();
                g.reject(
                    a,
                    g.0.revision,
                    staged(escape(card, attempted, black(3)), &uses),
                );
                publish(&row.name, a, trace);
                g.replay_to(RECORDINGS);
                continue;
            };

            let selected: Vec<_> = exiles
                .iter()
                .map(|name| find(&g, a, a, Graveyard, name))
                .collect();
            let revision = g.0.revision;
            let query = Query::CreatureCast(card);
            assert!(g.0.query(revision, b, query.clone()).is_err());
            assert!(g.0.query(revision + 1, a, query.clone()).is_err());
            let Prompt::CreatureCast(announcement) = g.0.query(revision, a, query).unwrap() else {
                panic!("expected creature announcement");
            };
            assert_eq!(announcement.cost.required, black(1));
            let cast = if row.origin == Hand {
                assert!(announcement.escape.is_none());
                assert_eq!(announcement.cost.generic, 0);
                g.reject(a, revision, staged(escape(card, vec![], black(1)), &uses));
                Action::CastCreature {
                    spell: card,
                    payment: black(1),
                }
            } else {
                assert_eq!(announcement.cost.generic, 2);
                let payment = preview(&g, a, &escape(card, vec![], [0; 6]), &uses);
                assert_eq!(payment.cost, announcement.cost);
                assert_eq!(payment.available, black(3));
                let prompt = payment.escape.unwrap();
                assert_eq!(prompt, announcement.escape.unwrap());
                assert_eq!(prompt.minimum_card_types, 4);
                assert_eq!(prompt.candidates.len(), row.graveyard.len());
                assert_eq!(prompt.selected_types(&selected).unwrap().len(), 4);
                let ordinary = Action::CastCreature {
                    spell: card,
                    payment: black(1),
                };
                g.reject(a, revision, staged(ordinary, &uses));
                let opponent = find(&g, a, b, Graveyard, "Lightning Bolt");
                let old_exile = find(&g, a, a, Exile, "Brainstorm");
                let mut bad = vec![vec![], vec![selected[0]; 4], selected[..2].to_vec()];
                for id in [card, opponent, old_exile, Id(u64::MAX)] {
                    let mut wrong = selected.clone();
                    wrong.push(id);
                    bad.push(wrong);
                }
                if row.counter {
                    let hidden = find(&g, b, b, Hand, "Counterspell");
                    assert!(!g.view(a).characteristics.contains_key(&hidden));
                    let mut wrong = selected.clone();
                    wrong.push(hidden);
                    bad.push(wrong);
                }
                for wrong in bad {
                    g.reject(a, revision, staged(escape(card, wrong, black(3)), &uses));
                }
                g.reject(
                    a,
                    revision,
                    staged(escape(card, selected.clone(), black(2)), &uses),
                );
                g.reject(
                    a,
                    revision,
                    staged(escape(card, selected.clone(), black(4)), &uses),
                );
                escape(card, selected.clone(), black(3))
            };
            let action = staged(cast, &uses);
            g.reject(b, revision, action.clone());
            g.reject(a, revision + 1, action.clone());
            g.act(action);
            let stacked = g.top(a);
            assert_ne!(stacked, card);
            for viewer in SEATS {
                let v = g.view(viewer);
                assert_eq!(v.stack[0].kind, SpellKind::Creature);
                assert_eq!(v.mana_values[&stacked], 1);
                assert!(!v.characteristics.contains_key(&card));
                assert_eq!(v.turn.unwrap().spells_cast[a.index()], 1);
                if row.origin == Graveyard {
                    let Some(CastCostChoice::Escape { exiled }) = &v.stack[0].cost_choice else {
                        panic!("missing public escape cost");
                    };
                    for ((id, old), name) in exiled.iter().zip(&selected).zip(exiles) {
                        assert_ne!(id, old);
                        assert!(!v.characteristics.contains_key(old));
                        let o = v.state.public_objects.iter().find(|o| o.id == *id).unwrap();
                        assert_eq!((o.zone, o.owner, &o.card), (Exile, a, name));
                    }
                    assert_eq!(exiled.len(), selected.len());
                    assert!(!v.spell_graveyard_exile.contains_key(&stacked));
                } else {
                    assert!(v.stack[0].cost_choice.is_none());
                }
            }
            trace["cast"] = projection(&g, a, stacked);
            if row.counter {
                g.pass();
                let counter = Action::Cast {
                    spell: find(&g, b, b, Hand, "Counterspell"),
                    target: Target::Object(stacked),
                    payment: [0, 2, 0, 0, 0, 0],
                };
                g.act(staged(counter, &sources(&g, b, "Island", Mana::Blue)));
            }
            g.pair();
            let entered = find(
                &g,
                a,
                a,
                if row.counter { Graveyard } else { Battlefield },
                CARD,
            );
            assert_ne!(entered, stacked);
            let expected = match row.name.as_str() {
                "hand" => (2, 3),
                "four-types" | "extra-cards" | "countered" => (1, 2),
                name => panic!("unexpected cast in {name}"),
            };
            assert_eq!(g.view(a).characteristics[&entered].stats, Some(expected));
            if row.counter {
                assert!(
                    !g.game()
                        .priority_prompt_for_payment(a, true)
                        .unwrap()
                        .creature_spells
                        .contains(&entered)
                );
            }
            trace["after"] = projection(&g, a, entered);
            publish(&row.name, a, trace);
            g.replay_to(RECORDINGS);
        }
    }
}

fn publish(name: &str, actor: Player, trace: Value) {
    if let Some(dir) = std::env::var_os("NETHERGOYF_PROJECTIONS") {
        let path = std::path::PathBuf::from(dir).join(format!("{name}-{actor:?}.json"));
        std::fs::write(path, serde_json::to_vec(&trace).unwrap()).unwrap();
    }
}

fn sacrifice_window(a: Player, petal: &str, swamps: usize) -> Vec<SetupObject> {
    let mut objects = vec![
        object(CARD, a, Graveyard),
        object(petal, a, Battlefield),
        object("Grizzly Bears", a, Graveyard),
        object("Forest", a, Graveyard),
        object("Brainstorm", a, Graveyard),
    ];
    objects.extend((0..swamps).map(|_| object("Swamp", a, Battlefield)));
    objects
}

#[test]
fn nethergoyf_bot_can_fund_and_exile_a_sacrificed_petal() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let mut g = fixture(
            &defs,
            a,
            "funding-bot",
            file!(),
            sacrifice_window(a, PETAL, 2),
        );
        let card = find(&g, a, a, Graveyard, CARD);
        let announcement = escape(card, vec![], [0; 6]);
        assert!(!preview(&g, a, &announcement, &[]).escape.unwrap().can_pay());
        let uses = sources(&g, a, PETAL, Mana::Black);
        let prompt = preview(&g, a, &announcement, &uses).escape.unwrap();
        let petal = prompt
            .candidates
            .iter()
            .find(|o| o.card == PETAL)
            .unwrap()
            .object;
        assert_ne!(petal, uses[0].source);
        assert!(prompt.can_pay());
        let mut abilities = uses;
        abilities.extend(sources(&g, a, "Swamp", Mana::Black));
        let wrong = escape(
            card,
            (3..=5).map(Id).chain([abilities[0].source]).collect(),
            black(3),
        );
        g.reject(a, g.0.revision, staged(wrong, &abilities));

        let bot = crate::choose_decision(
            g.game(),
            &mut GeneralistPolicy::new(&defs),
            &mut WorkBudget { remaining: 10_000 },
        )
        .unwrap();
        let Action::PayWithManaAbilities { action, abilities } = &bot.action else {
            panic!("expected staged escape, got {:?}", bot.action);
        };
        let Action::CastCreatureWithEscape {
            spell,
            exile,
            payment,
        } = action.as_ref()
        else {
            panic!("expected escape");
        };
        assert_eq!(*spell, card);
        assert_eq!(exile.len(), 4);
        assert!(exile.contains(&petal));
        assert_eq!(payment.iter().sum::<u16>(), 3);
        assert_eq!(abilities.len(), 3);
        g.bot(&bot.action);
        g.pair();
        let after = find(&g, a, a, Battlefield, CARD);
        assert_eq!(g.view(a).characteristics[&after].stats, Some((0, 1)));
        let exiled = find(&g, a, a, Exile, PETAL);
        assert_ne!(exiled, petal);
        g.replay_to(RECORDINGS);
    }
}

#[test]
fn nethergoyf_funding_replacement_and_instant_timing_reject_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = sacrifice_window(a, PETAL, 2);
        objects.push(object("Dauthi Voidwalker", b, Battlefield));
        let mut g = fixture(&defs, a, "funding-replacement", file!(), objects);
        let card = find(&g, a, a, Graveyard, CARD);
        let mut abilities = sources(&g, a, PETAL, Mana::Black);
        abilities.extend(sources(&g, a, "Swamp", Mana::Black));
        let missing = preview(&g, a, &escape(card, vec![], [0; 6]), &abilities)
            .escape
            .unwrap();
        assert!(!missing.can_pay());
        assert!(missing.candidates.iter().all(|c| c.card != PETAL));
        let cards: Vec<_> = missing.candidates.iter().map(|c| c.object).collect();
        g.reject(
            a,
            g.0.revision,
            staged(escape(card, cards, black(3)), &abilities),
        );
        g.replay_to(RECORDINGS);

        let objects = vec![
            object(CARD, b, Graveyard),
            object("Grizzly Bears", b, Graveyard),
            object(PETAL, b, Graveyard),
            object("Forest", b, Graveyard),
            object("Brainstorm", b, Graveyard),
            object("Swamp", b, Battlefield),
            object("Swamp", b, Battlefield),
            object("Swamp", b, Battlefield),
        ];
        let mut g = fixture(&defs, a, "opponent-turn", file!(), objects);
        g.pass();
        let card = find(&g, b, b, Graveyard, CARD);
        let cards = (2..=5).map(Id).collect();
        assert_eq!(
            g.game().creature_cast_prompt_for_payment(b, card, true),
            Err(Error::Timing)
        );
        let uses = sources(&g, b, "Swamp", Mana::Black);
        g.reject(
            b,
            g.0.revision,
            staged(escape(card, cards, black(3)), &uses),
        );
        g.replay_to(RECORDINGS);
    }
}

#[test]
fn nethergoyf_uses_current_types_after_funding_but_keeps_the_locked_tax() {
    use continuous::{Selection, StaticEffect};
    use layers::Change;

    const LENS: &str = "Graveyard type and tax fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut lens = defs[PETAL].clone();
    let Definition::Artifact {
        static_abilities, ..
    } = &mut lens
    else {
        panic!("expected an artifact");
    };
    static_abilities.insert(StaticAbility::ModifySpellCost {
        player: SpellCostPlayer::Any,
        change: GenericCostChange::Increase(1),
    });
    defs.insert(LENS.into(), lens);
    defs.set_continuous_effects(
        LENS,
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Graveyard,
                card_type: Some(CardType::Creature),
                color: None,
                controller: None,
            },
            changes: vec![Change::Types {
                add: [CardType::Kindred].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    for a in SEATS {
        for extra_type in [false, true] {
            let mut objects = vec![
                object(CARD, a, Graveyard),
                object(KARN, a, Graveyard),
                object("Forest", a, Graveyard),
                object(LENS, a, Hand),
            ];
            objects.extend((0..4).map(|_| object("Swamp", a, Battlefield)));
            if extra_type {
                objects.push(object("Brainstorm", a, Graveyard));
            }
            let mut g = fixture(
                &defs,
                a,
                &format!("layer-funding-{extra_type}"),
                file!(),
                objects,
            );
            let card = Id(1);
            let before = 3 + i32::from(extra_type);
            assert_eq!(
                g.view(a).characteristics[&card].stats,
                Some((before, before + 1))
            );
            let prompt = g.game().creature_cast_prompt_for_payment(a, card, true);
            assert_eq!(prompt.is_ok(), extra_type);
            g.act(Action::CastSpell {
                spell: Id(4),
                payment: [0; 6],
            });
            g.pair();
            assert_eq!(
                g.view(a).characteristics[&card].stats,
                Some((before + 1, before + 2))
            );

            let announcement = escape(card, vec![], [0; 6]);
            let stages = sources(&g, a, "Swamp", Mana::Black);
            let unspent_lens = preview(&g, a, &announcement, &stages);
            assert_eq!(unspent_lens.cost.generic, 3);
            assert!(unspent_lens.escape.as_ref().unwrap().can_pay());
            assert!(
                unspent_lens
                    .escape
                    .unwrap()
                    .candidates
                    .iter()
                    .find(|c| c.card == KARN)
                    .unwrap()
                    .types
                    .contains(&CardType::Kindred)
            );

            let mut uses = sources(&g, a, LENS, Mana::Black);
            uses.extend_from_slice(&stages[..3]);
            let spent_lens = preview(&g, a, &announcement, &uses);
            assert_eq!(spent_lens.available, black(4));
            assert_eq!(spent_lens.cost.generic, 3);
            let choice = spent_lens.escape.unwrap();
            assert_eq!(choice.can_pay(), extra_type);
            let actual: Vec<_> = choice
                .candidates
                .iter()
                .filter(|c| c.card != LENS)
                .map(|c| c.object)
                .collect();
            assert_eq!(
                choice.selected_types(&actual).unwrap().len(),
                before as usize
            );
            if extra_type {
                g.reject(
                    a,
                    g.0.revision,
                    staged(escape(card, actual.clone(), black(3)), &uses),
                );
                g.act(staged(escape(card, actual, black(4)), &uses));
            } else {
                g.reject(
                    a,
                    g.0.revision,
                    staged(escape(card, actual.clone(), black(4)), &uses),
                );
                g.act(staged(escape(card, actual, black(4)), &stages));
            }
            g.pair();
            let entered = find(&g, a, a, Battlefield, CARD);
            let expected = i32::from(extra_type);
            assert_eq!(
                g.view(a).characteristics[&entered].stats,
                Some((expected, expected + 1))
            );
            // The receipt's CLI recordings all use the compiled catalogue.
            g.replay_to("NETHERGOYF_TYPE_FIXTURE_RECORDINGS");
        }
    }
}

#[test]
fn nethergoyf_follows_control_and_graveyard_changes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = vec![
            object(CARD, b, Battlefield),
            object("Invoke the Winds", a, Hand),
            object("Tormod's Crypt", a, Battlefield),
            object(PETAL, b, Graveyard),
            object(KARN, a, Graveyard),
            object("Swamp", a, Graveyard),
        ];
        objects.extend((0..5).map(|_| object("Island", a, Battlefield)));
        let mut g = fixture(&defs, a, "controller", file!(), objects);
        let card = Id(1);
        assert_eq!(g.view(a).characteristics[&card].stats, Some((1, 2)));
        let gain = Action::Cast {
            spell: Id(2),
            target: Target::Object(card),
            payment: [0, 5, 0, 0, 0, 0],
        };
        g.act(staged(gain, &sources(&g, a, "Island", Mana::Blue)));
        g.pair();
        for viewer in SEATS {
            let v = g.view(viewer);
            assert_eq!(v.characteristics[&card].controller, a);
            assert_eq!(v.characteristics[&card].stats, Some((4, 5)));
        }
        g.act(Action::ActivateArtifact {
            source: Id(3),
            target: a,
        });
        g.pair();
        let view = g.view(a);
        assert_eq!(view.characteristics[&card].stats, Some((0, 1)));
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == card)
                .unwrap()
                .owner,
            b
        );
        g.replay_to(RECORDINGS);
    }
}

#[test]
fn nethergoyf_can_escape_again_after_countering_with_a_fresh_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = vec![
            object(CARD, a, Graveyard),
            object(CARD, a, Graveyard),
            object(KARN, a, Graveyard),
            object(PETAL, a, Graveyard),
            object("Swamp", a, Graveyard),
            object("Brainstorm", a, Graveyard),
            object("Forest", a, Graveyard),
            object("Lightning Bolt", a, Graveyard),
            object("Counterspell", b, Hand),
            object("Island", b, Battlefield),
            object("Island", b, Battlefield),
        ];
        objects.extend((0..6).map(|_| object("Swamp", a, Battlefield)));
        let mut g = fixture(&defs, a, "retry", file!(), objects);
        let first = vec![Id(3), Id(5), Id(6)];
        let second = vec![Id(2), Id(4), Id(7), Id(8)];
        let uses = sources(&g, a, "Swamp", Mana::Black);
        g.act(staged(escape(Id(1), first.clone(), black(3)), &uses[..3]));
        let stack = g.top(a);
        assert_eq!(
            g.game().creature_cast_prompt_for_payment(a, Id(2), true),
            Err(Error::Timing)
        );
        g.pass();
        g.act(staged(
            Action::Cast {
                spell: Id(9),
                target: Target::Object(stack),
                payment: [0, 2, 0, 0, 0, 0],
            },
            &sources(&g, b, "Island", Mana::Blue),
        ));
        g.pair();
        let returned = g
            .view(a)
            .state
            .public_objects
            .iter()
            .find(|o| o.owner == a && o.zone == Graveyard && o.card == CARD && o.id != Id(2))
            .unwrap()
            .id;
        assert_ne!(returned, stack);
        assert_ne!(returned, Id(1));
        g.reject(
            a,
            g.0.revision,
            staged(escape(Id(1), second.clone(), black(3)), &uses[3..]),
        );
        g.reject(
            a,
            g.0.revision,
            staged(escape(returned, first, black(3)), &uses[3..]),
        );
        // In the pooled path the other Nethergoyf is eligible and supplies creature.
        for mana in &uses[3..] {
            g.act(Action::TapForMana {
                source: mana.source,
            });
        }
        let pooled = g.game().creature_cast_prompt(a, returned).unwrap();
        assert_eq!(
            pooled
                .escape
                .unwrap()
                .selected_types(&second)
                .unwrap()
                .len(),
            4
        );
        g.act(escape(returned, second, black(3)));
        g.pair();
        let entered = find(&g, a, a, Battlefield, CARD);
        assert_eq!(g.view(a).characteristics[&entered].stats, Some((0, 1)));
        g.replay_to(RECORDINGS);
    }
}
