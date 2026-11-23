//! Chain Lightning through the ordinary Session, funding, policy and replay paths.
use super::*;
use serde_json::{Value, json};

const CHAIN: &str = "Chain Lightning";
const BEARS: &str = "Grizzly Bears";
const SWORDS: &str = "Swords to Plowshares";
const WINDOWS: &str = "fixtures/chain-lightning/windows.json";
const TWO_RED: [u16; 6] = [0, 0, 0, 2, 0, 0];

#[derive(Deserialize)]
struct Entry {
    card: String,
    zone: Zone,
    count: Option<usize>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    actor: Vec<Entry>,
    opponent: Vec<Entry>,
}

fn fixture<'a>(defs: &'a Definitions, a: Player, window: &Window) -> Fixture<'a> {
    let objects = [(&window.actor, a), (&window.opponent, a.opponent())]
        .into_iter()
        .flat_map(|(entries, owner)| {
            entries.iter().flat_map(move |entry| {
                (0..entry.count.unwrap_or(1)).map(move |_| object(&entry.card, owner, entry.zone))
            })
        })
        .collect();
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Chain Lightning v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{a:?}", window.name),
            license: "project".into(),
        },
    )
}

fn id(g: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.card == card && o.zone == zone)
        .unwrap_or_else(|| panic!("missing {card} in {zone:?}"))
        .id
}

fn mountains(g: &Fixture<'_>, actor: Player) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.card == "Mountain" && o.zone == Battlefield && o.controller == actor && !o.tapped
        })
        .map(|o| use_mana(o.id.0, Mana::Red))
        .collect()
}

fn cast_chain(g: &mut Fixture<'_>, a: Player, target: Target) -> Id {
    let card = id(g, a, CHAIN, Hand);
    assert_no_private_id(&g.view(a.opponent()), card);
    let prompt = g.query_cast(a, card);
    assert_eq!(prompt.cost.required, RED);
    assert!(prompt.targets.contains(&target));
    for land in mountains(g, a) {
        assert!(!prompt.targets.contains(&Target::Object(land.source)));
    }
    g.act(staged(cast(card.0, target, RED), vec![mountains(g, a)[0]]));
    let spell = g.top(a);
    let view = g.view(a.opponent());
    assert_eq!(view.stack[0].controller, a);
    assert!(matches!(view.stack[0].kind, SpellKind::Targeted { target: t, .. } if t == target));
    assert_ne!(spell, card);
    assert_eq!(view.mana_values[&spell], 1);
    assert_eq!(view.characteristics[&spell].colors, [Color::Red].into());
    assert_eq!(
        view.characteristics[&spell].types,
        [CardType::Sorcery].into()
    );
    spell
}

fn life(g: &Fixture<'_>, a: Player) -> [i32; 2] {
    let totals = g.view(a).state.life;
    [totals[a.index()], totals[a.opponent().index()]]
}

fn side(a: Player, p: Player) -> &'static str {
    if a == p { "actor" } else { "opponent" }
}

fn resolution(g: &Fixture<'_>, actor: Player, spell: Id) -> ResolutionPrompt {
    let own = g.0.observe_for_payment(actor, true).unwrap();
    let other = g.0.observe_for_payment(actor.opponent(), true).unwrap();
    assert!(other.prompt.is_none());
    let own_view = own.game.unwrap();
    let other_view = other.game.unwrap();
    assert_eq!(
        other_view.state.public_objects,
        own_view.state.public_objects
    );
    assert_eq!(other_view.stack, own_view.stack);
    assert_eq!(other_view.resolving, own_view.resolving);
    let view = own_view.resolving.unwrap();
    assert_eq!(view.object, spell);
    assert_eq!(view.decision_actor, actor);
    assert_eq!(view.controller, own_view.stack.last().unwrap().controller);
    let Some(Prompt::Resolution(prompt)) = own.prompt else {
        panic!("expected a resolution prompt for {actor:?}");
    };
    prompt
}

fn payment_checkpoint(
    g: &Fixture<'_>,
    a: Player,
    payer: Player,
    spell: Id,
    bear: Option<Id>,
) -> Value {
    let ResolutionPrompt::PayMana {
        may_copy_spell: true,
        target,
        cost,
        mana_sources,
        ..
    } = resolution(g, payer, spell)
    else {
        panic!("expected the optional copy payment");
    };
    assert_eq!(target, spell);
    assert_eq!(
        cost,
        ManaCost {
            required: TWO_RED,
            ..Default::default()
        }
    );
    let view = g.view(a);
    assert!(mana_sources.iter().all(|source| {
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == source.source && o.controller == payer && !o.tapped)
    }));
    json!({
        "payer": side(a, payer),
        "life": life(g, a),
        "damage_on_target": bear.map(|id| view.creatures.iter().find(|c| c.object == id).unwrap().damage)
    })
}

fn pay_mana(payment: Option<[u16; 6]>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayMana { payment },
    }
}

fn copy_to(target: Option<Target>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CopyTarget { target },
    }
}

fn copy_prompt(g: &Fixture<'_>, payer: Player, spell: Id) -> Vec<Target> {
    let ResolutionPrompt::CopyTarget {
        optional: true,
        original,
        targets,
        remaining: 1,
        ..
    } = resolution(g, payer, spell)
    else {
        panic!("expected the optional copy choice");
    };
    assert_eq!(original.object, spell);
    targets
}

fn copy_checkpoint(
    g: &Fixture<'_>,
    a: Player,
    controller: Player,
    target: Target,
    old: Id,
) -> Value {
    let view = g.view(a);
    let [copy] = view.stack.as_slice() else {
        panic!("expected exactly one copy");
    };
    let object = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == copy.object)
        .unwrap();
    assert_ne!(copy.object, old);
    assert!(object.spell_copy);
    assert_eq!(object.owner, controller);
    assert_eq!(copy.controller, controller);
    assert!(matches!(copy.kind, SpellKind::Targeted { target: t, .. } if t == target));
    assert_eq!(view.mana_values[&copy.object], 1);
    assert!(view.cast_colors_this_turn[a.opponent().index()].is_empty());
    json!({
        "controller": side(a, controller),
        "target": match target { Target::Player(p) => side(a, p), Target::Object(_) => BEARS },
        "life": life(g, a),
    })
}

#[test]
fn native_windows_use_actual_session_actions_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/chain-lightning/windows.json"
    ))
    .unwrap();
    for w in &windows {
        for a in [Player::One, Player::Two] {
            let b = a.opponent();
            let mut g = fixture(&defs, a, w);
            let initial_bear = matches!(w.name.as_str(), "lethal-permanent" | "illegal-original");
            let bear = initial_bear.then(|| id(&g, b, BEARS, Battlefield));
            let spell = cast_chain(&mut g, a, bear.map_or(Target::Player(b), Target::Object));
            let mut payments = vec![];
            let mut copies = vec![];

            if w.name == "illegal-original" {
                g.pass();
                let swords = id(&g, b, SWORDS, Hand);
                let plains = id(&g, b, "Plains", Battlefield);
                g.act(staged(
                    cast(swords.0, Target::Object(bear.unwrap()), [1, 0, 0, 0, 0, 0]),
                    vec![use_mana(plains.0, Mana::White)],
                ));
                g.pair();
                assert_eq!(g.view(a).stack[0].object, spell);
                assert_ne!(id(&g, b, BEARS, Exile), bear.unwrap());
                g.pair();
            } else {
                g.pair();
                payments.push(payment_checkpoint(&g, a, b, spell, bear));
                if w.name == "decline" {
                    if std::env::var_os("CHAIN_LIGHTNING_PAID_DECLINE").is_some() {
                        g.act(staged(pay_mana(Some(TWO_RED)), mountains(&g, b)));
                        copy_prompt(&g, b, spell);
                        g.act(Action::Resolve {
                            choice: ResolutionChoice::DeclineCopy,
                        });
                    } else {
                        g.act(pay_mana(None));
                    }
                } else {
                    let funding = mountains(&g, b);
                    let pay = pay_mana(Some(TWO_RED));
                    let mutation = staged(pay.clone(), funding[..1].to_vec());
                    g.reject(b, g.0.revision, mutation);
                    g.reject(a, g.0.revision, staged(pay.clone(), funding.clone()));
                    if w.name == "chain" {
                        let island = id(&g, b, "Island", Battlefield);
                        g.reject(
                            b,
                            g.0.revision,
                            staged(
                                pay.clone(),
                                vec![funding[0], use_mana(island.0, Mana::Blue)],
                            ),
                        );
                        let before = g.0.inspect().unwrap();
                        let preview =
                            g.0.query_for_payment(
                                g.0.revision,
                                b,
                                Query::ManaPayment {
                                    action: Box::new(pay.clone()),
                                    abilities: funding.clone(),
                                },
                                true,
                            )
                            .unwrap();
                        assert!(
                            matches!(preview, Prompt::ManaPayment(p) if p.available == TWO_RED)
                        );
                        assert_eq!(g.0.inspect().unwrap(), before);
                        let old_revision = g.0.revision;
                        g.bot(&staged(pay.clone(), funding));
                        assert!(copy_prompt(&g, b, spell).contains(&Target::Player(a)));
                        assert_eq!(g.view(b).mana[b.index()], [0; 6]);
                        g.reject(b, old_revision, copy_to(Some(Target::Player(a))));
                        g.reject(b, g.0.revision, copy_to(Some(Target::Object(island))));
                        g.reject(a, g.0.revision, copy_to(Some(Target::Player(a))));
                        g.reject(b, g.0.revision, Action::Pass);
                        g.bot(&copy_to(Some(Target::Player(a))));
                        copies.push(copy_checkpoint(&g, a, b, Target::Player(a), spell));

                        let first = g.top(a);
                        g.pair();
                        payments.push(payment_checkpoint(&g, a, a, first, None));
                        g.act(staged(pay, mountains(&g, a)));
                        assert!(copy_prompt(&g, a, first).contains(&Target::Player(b)));
                        g.act(copy_to(Some(Target::Player(b))));
                        copies.push(copy_checkpoint(&g, a, a, Target::Player(b), first));

                        let second = g.top(a);
                        assert_ne!(spell, second);
                        g.pair();
                        payments.push(payment_checkpoint(&g, a, b, second, None));
                        g.bot(&pay_mana(None));
                    } else {
                        let target = Target::Object(bear.unwrap());
                        g.act(staged(pay, funding));
                        assert!(copy_prompt(&g, b, spell).contains(&target));
                        g.act(copy_to(None));
                        copies.push(copy_checkpoint(&g, a, b, target, spell));
                        assert_eq!(
                            g.view(a)
                                .creatures
                                .iter()
                                .filter(|c| c.object == bear.unwrap())
                                .count(),
                            0
                        );
                        g.pair();
                    }
                }
            }
            let view = g.view(a);
            assert!(view.stack.is_empty() && view.resolving.is_none());
            assert!(matches!(
                g.0.observe(a).unwrap().prompt,
                Some(Prompt::Priority(_))
            ));
            assert_eq!(public(&view, CHAIN, Graveyard), 1);
            let expected = match w.name.as_str() {
                "decline" => [20, 17],
                "chain" => [17, 14],
                "lethal-permanent" => [20, 20],
                "illegal-original" => [20, 22],
                _ => unreachable!(),
            };
            assert_eq!(life(&g, a), expected);
            let tapped = |actor| {
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| {
                        o.card == "Mountain"
                            && o.zone == Battlefield
                            && o.controller == actor
                            && o.tapped
                    })
                    .count()
            };
            let result = json!({
                "payments": payments,
                "copies": copies,
                "final": {
                    "life": life(&g, a),
                    "tapped_mountains": [tapped(a), tapped(b)],
                    "original_graveyard": public(&view, CHAIN, Graveyard),
                    "bear_graveyard": public(&view, BEARS, Graveyard),
                    "bear_exile": public(&view, BEARS, Exile),
                    "stack_size": view.stack.len(),
                }
            });
            if let Some(dir) = std::env::var_os("CHAIN_LIGHTNING_PROJECTIONS") {
                std::fs::write(
                    std::path::PathBuf::from(dir).join(format!("{}-{a:?}.json", w.name)),
                    serde_json::to_vec_pretty(&result).unwrap(),
                )
                .unwrap();
            }
            g.replay_to("CHAIN_LIGHTNING_RECORDINGS");
        }
    }
}

#[test]
fn payment_can_be_spent_without_copying_even_when_damage_was_redirected_or_prevented() {
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        for (name, replacement, expected) in [
            (
                "shield",
                DamageReplacementKind::Shield {
                    remaining: 3,
                    from_colors: None,
                },
                [20, 20],
            ),
            (
                "redirect",
                DamageReplacementKind::Redirect {
                    to: Target::Player(a),
                },
                [17, 20],
            ),
        ] {
            let mut defs = mtg_cards::turn_scenario_definitions();
            defs.insert(
                "Damage fixture".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Sorcery,
                    instructions: vec![Instruction::ReplaceDamageUntilEndOfTurn {
                        target: Target::Player(b),
                        kind: replacement,
                    }],
                },
            );
            let mut g = Fixture::new(
                &defs,
                &format!("chain-{name}-{a:?}"),
                a,
                [20; 2],
                vec![
                    object(CHAIN, a, Hand),
                    object("Mountain", a, Battlefield),
                    object("Damage fixture", a, Hand),
                    object("Mountain", b, Battlefield),
                    object("Mountain", b, Battlefield),
                    object("Ponder", b, Hand),
                ],
            );
            assert_no_private_id(&g.view(a), Id(6));
            g.act(Action::CastSpell {
                spell: Id(3),
                payment: [0; 6],
            });
            g.pair();
            let spell = cast_chain(&mut g, a, Target::Player(b));
            g.pair();
            assert_eq!(life(&g, a), expected);
            payment_checkpoint(&g, a, b, spell, None);
            for source in mountains(&g, b) {
                g.act(Action::Resolve {
                    choice: ResolutionChoice::TapMana {
                        source: source.source,
                        mana: source.mana,
                    },
                });
            }
            assert_eq!(g.view(b).mana[b.index()], TWO_RED);
            g.act(pay_mana(Some(TWO_RED)));
            let targets = copy_prompt(&g, b, spell);
            assert!(!targets.contains(&Target::Object(Id(6))));
            g.reject(b, g.0.revision, copy_to(Some(Target::Object(Id(6)))));
            g.act(Action::Resolve {
                choice: ResolutionChoice::DeclineCopy,
            });
            assert_eq!(life(&g, a), expected);
            assert!(g.view(a).stack.is_empty());
            assert_eq!(g.view(b).mana[b.index()], [0; 6]);
            assert!(mountains(&g, b).is_empty());
            g.replay_to("CHAIN_LIGHTNING_RECORDINGS");
        }
    }
}

#[test]
fn the_current_controller_pays_for_an_opponent_owned_permanent() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("chain-stolen-{a:?}"),
            a,
            [20; 2],
            vec![
                object(CHAIN, a, Hand),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Gilded Drake", a, Hand),
                object(BEARS, b, Battlefield),
                object("Mountain", b, Battlefield),
                object("Mountain", b, Battlefield),
            ],
        );
        let bear = id(&g, b, BEARS, Battlefield);
        g.act(staged(
            Action::CastCreature {
                spell: Id(7),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::TriggerTarget(trigger)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected the control exchange trigger");
        };
        g.act(Action::ChooseTriggerTarget {
            ability: trigger.ability.object,
            target: Some(Target::Object(bear)),
        });
        g.pair();
        let stolen = g
            .view(a)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.id == bear)
            .unwrap();
        assert_eq!((stolen.owner, stolen.controller), (b, a));
        let spell = cast_chain(&mut g, a, Target::Object(bear));
        g.pair();
        payment_checkpoint(&g, a, a, spell, Some(bear));
        let pay = pay_mana(Some(TWO_RED));
        g.reject(b, g.0.revision, staged(pay.clone(), mountains(&g, b)));
        g.act(staged(pay, mountains(&g, a)));
        g.act(copy_to(Some(Target::Player(b))));
        copy_checkpoint(&g, a, a, Target::Player(b), spell);
        assert_ne!(id(&g, b, BEARS, Graveyard), bear);
        g.pair();
        assert_eq!(life(&g, a), [20, 17]);
        g.act(pay_mana(None));
        g.replay_to("CHAIN_LIGHTNING_RECORDINGS");
    }
}

#[test]
fn planeswalker_and_battle_damage_offer_the_permanents_controller_payment() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Walker fixture".into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost::default(),
            loyalty: 4,
            static_abilities: Default::default(),
        },
    );
    defs.insert(
        "Battle fixture".into(),
        Definition::NonSiegeBattle {
            cost: ManaCost::default(),
            defense: 4,
        },
    );
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        for (name, counter) in [
            ("Walker fixture", mtg_core::CounterKind::Loyalty),
            ("Battle fixture", mtg_core::CounterKind::Defense),
        ] {
            let mut g = Fixture::new(
                &defs,
                &format!("chain-{name}-{a:?}"),
                a,
                [20; 2],
                vec![
                    object(CHAIN, a, Hand),
                    object("Mountain", a, Battlefield),
                    object(name, b, Battlefield),
                ],
            );
            let permanent = id(&g, b, name, Battlefield);
            let spell = cast_chain(&mut g, a, Target::Object(permanent));
            g.pair();
            let public = g
                .view(b)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.id == permanent)
                .unwrap();
            assert_eq!(public.counters[&counter], 1);
            payment_checkpoint(&g, a, b, spell, None);
            g.act(pay_mana(None));
            assert_eq!(life(&g, a), [20, 20]);
            g.replay_to("CHAIN_LIGHTNING_RECORDINGS");
        }
    }
}
