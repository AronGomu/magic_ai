//! Spell Pierce through normal Session announcements, resolution choices and replay.
use super::*;
use mtg_core::game::{continuous, layers};
use serde_json::json;
use std::path::Path;

const PIERCE: &str = "Spell Pierce";
const CRYPT: &str = "Tormod's Crypt";
const VEIL: &str = "Veil of Summer";
const BEARS: &str = "Grizzly Bears";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const GREEN: [u16; 6] = [0, 0, 0, 0, 1, 0];
const WINDOWS: &str = "fixtures/spell-pierce/windows.json";

#[derive(Deserialize)]
struct Window {
    name: String,
    target: String,
    pay: bool,
    #[serde(default)]
    veil: bool,
}

fn in_hand(g: &Fixture<'_>, actor: Player, name: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .into_iter()
        .find(|o| o.card == name)
        .unwrap()
        .id
}

fn lands(g: &Fixture<'_>, actor: Player, name: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == actor && o.card == name && !o.tapped)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

fn pay_tax(payment: Option<[u16; 6]>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayMana { payment },
    }
}

fn cast_pierce(g: &mut Fixture<'_>, caster: Player, target: Id) -> Id {
    let card = in_hand(g, caster, PIERCE);
    let prompt = g.query_cast(caster, card);
    assert_eq!(
        prompt.cost,
        ManaCost {
            required: BLUE,
            ..Default::default()
        }
    );
    assert_eq!(prompt.target_count, TargetCount::default());
    assert!(prompt.targets.contains(&Target::Object(target)));
    g.act(staged(
        cast(card.0, Target::Object(target), BLUE),
        vec![lands(g, caster, "Island", Mana::Blue)[0]],
    ));
    let spell = g.top(caster);
    assert_ne!(card, spell);
    spell
}

fn export(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.resolving, two.resolving);
        assert_eq!(one.state.public_objects, two.state.public_objects);
    }
    export("SPELL_PIERCE_RECORDINGS", &recording.case.name, &bytes);
}

fn graveyard(view: &View, owner: Player) -> Vec<String> {
    let mut cards: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == owner && o.zone == Graveyard)
        .map(|o| o.card.clone())
        .collect();
    cards.sort();
    cards
}

#[test]
fn paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/spell-pierce/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, caster, window);
        }
    }
}

fn run_window(defs: &Definitions, caster: Player, w: &Window) {
    let payer = caster.opponent();
    let name = format!("{}-{caster:?}", w.name);
    let mut objects = vec![
        object(PIERCE, caster, Hand),
        object(&w.target, payer, Hand),
        object("Island", caster, Battlefield),
        object("Island", payer, Battlefield),
        object("Island", payer, Battlefield),
        object("Ponder", payer, Hand),
        object("Ponder", caster, Library),
        object("Ponder", payer, Library),
    ];
    match w.target.as_str() {
        BOLT => objects.push(object("Mountain", payer, Battlefield)),
        CRYPT => {}
        _ => panic!("unrecognized native target"),
    }
    if w.veil {
        objects.extend([
            object(VEIL, payer, Hand),
            object("Forest", payer, Battlefield),
        ]);
    }
    let mut g = Fixture::with_source(
        defs,
        payer,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Spell Pierce windows v1".into(),
            file: WINDOWS.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let card = in_hand(&g, payer, &w.target);
    if w.target == BOLT {
        g.act(staged(
            cast(card.0, Target::Player(caster), RED),
            lands(&g, payer, "Mountain", Mana::Red),
        ));
    } else {
        g.act(Action::CastSpell {
            spell: card,
            payment: ZERO,
        });
    }
    let target = g.top(payer);
    g.pass();
    let hand = in_hand(&g, caster, PIERCE);
    let cast_prompt = g.query_cast(caster, hand);
    assert_eq!(cast_prompt.targets, [Target::Object(target)]);
    assert!(!cast_prompt.mana_payable);
    g.reject(
        caster,
        g.0.revision,
        cast(hand.0, Target::Object(target), BLUE),
    );
    let pierce = cast_pierce(&mut g, caster, target);
    let cast_view = g.view(caster);
    let announcement = cast_view.stack.last().unwrap();
    assert_eq!(announcement.controller, caster);
    assert_eq!(
        announcement.kind,
        SpellKind::Targeted {
            target: Target::Object(target),
            effect: Effect::CounterNoncreatureUnlessPay { amount: 2 },
        }
    );
    assert_eq!(
        cast_view.characteristics[&pierce].types,
        [CardType::Instant].into()
    );
    assert_eq!(
        cast_view.characteristics[&pierce].colors,
        [Color::Blue].into()
    );
    assert_eq!(cast_view.mana_values[&pierce], 1);
    assert_eq!(cast_view.mana[caster.index()], ZERO);
    let cast_sources_tapped = cast_view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == caster && o.tapped)
        .count();
    assert_eq!(cast_sources_tapped, 1);

    if w.veil {
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: in_hand(&g, payer, VEIL),
                payment: GREEN,
            },
            lands(&g, payer, "Forest", Mana::Green),
        ));
        g.pair();
    }
    let tax_sources = lands(&g, payer, "Island", Mana::Blue);
    assert_eq!(tax_sources.len(), 2);
    g.pair();
    let frame = g.0.observe(payer).unwrap();
    let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
        actor,
        target: taxed,
        cost,
        available,
        mana_sources,
        may_copy_spell,
        may_pay_for_effect: false,
    })) = frame.prompt
    else {
        panic!("expected the target's controller to receive the tax");
    };
    assert_eq!(
        (actor, taxed, available, may_copy_spell),
        (payer, target, ZERO, false)
    );
    assert_eq!(
        cost,
        ManaCost {
            generic: 2,
            ..Default::default()
        }
    );
    assert_eq!(
        mana_sources.iter().map(|s| s.source).collect::<Vec<_>>(),
        tax_sources.iter().map(|s| s.source).collect::<Vec<_>>()
    );
    let payer_view = frame.game.unwrap();
    assert_eq!(payer_view.resolving.unwrap().object, pierce);
    assert_eq!(payer_view.uncounterable_players.contains(&payer), w.veil);
    let other = g.0.observe(caster).unwrap();
    assert!(other.prompt.is_none());
    let other_view = other.game.unwrap();
    let private = in_hand(&g, payer, "Ponder");
    assert!(!other_view.characteristics.contains_key(&private));
    assert!(other_view.state.own_hand.is_empty());

    let action = pay_tax(Some(TWO_BLUE));
    let funded = staged(action.clone(), tax_sources.clone());
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: tax_sources.clone(),
    };
    let snapshot = g.game().snapshot().clone();
    assert!(g.0.query(frame.revision, caster, query.clone()).is_err());
    assert!(g.0.query(frame.revision - 1, payer, query.clone()).is_err());
    let Prompt::ManaPayment(preview) = g.0.query(frame.revision, payer, query).unwrap() else {
        panic!("expected a payment preview");
    };
    assert_eq!(
        (preview.actor, preview.cost, preview.available),
        (payer, cost.clone(), TWO_BLUE)
    );
    assert_eq!(g.game().snapshot(), &snapshot);
    g.reject(caster, frame.revision, funded.clone());
    g.reject(payer, frame.revision - 1, funded.clone());
    g.reject(payer, frame.revision, action);
    g.reject(
        payer,
        frame.revision,
        staged(pay_tax(Some(BLUE)), tax_sources.clone()),
    );
    g.reject(
        payer,
        frame.revision,
        staged(pay_tax(Some(TWO_BLUE)), vec![tax_sources[0]; 2]),
    );
    g.act(if w.pay { funded } else { pay_tax(None) });
    let after_tax = g.view(payer);
    let target_survived = after_tax.stack.iter().any(|s| s.object == target);
    assert_eq!(target_survived, w.pay || w.veil);
    assert_eq!(after_tax.mana[payer.index()], ZERO);
    assert_eq!(public(&after_tax, PIERCE, Graveyard), 1);
    let islands_tapped = after_tax
        .state
        .public_objects
        .iter()
        .filter(|o| tax_sources.iter().any(|s| s.source == o.id) && o.tapped)
        .count();
    assert_eq!(islands_tapped, if w.pay { 2 } else { 0 });
    if target_survived {
        g.pair();
    }
    let end = g.view(payer);
    let life = [
        end.state.life[caster.index()],
        end.state.life[payer.index()],
    ];
    assert_eq!(
        life,
        [
            if target_survived && w.target == BOLT {
                17
            } else {
                20
            },
            20
        ]
    );
    assert_eq!(public(&end, &w.target, Graveyard), 1);
    assert_eq!(public(&end, &w.target, Exile), 0);
    assert!(end.stack.is_empty());

    let projection = json!({
        "cast": {
            "target": w.target,
            "mana_value": cast_view.mana_values[&pierce],
            "mana_paid": cast_sources_tapped,
        },
        "tax": {
            "payer": "target controller",
            "target": payer_view.characteristics[&taxed].name,
            "generic": cost.generic,
            "protected": payer_view.uncounterable_players.contains(&payer),
            "paid": w.pay,
        },
        "after_tax": {
            "target_survived": target_survived,
            "tax_sources_tapped": islands_tapped,
        },
        "final": {
            "life": life,
            "graveyard": [graveyard(&end, caster), graveyard(&end, payer)],
            "stack_size": end.stack.len(),
        },
    });
    export(
        "SPELL_PIERCE_PROJECTIONS",
        &name,
        &serde_json::to_vec(&projection).unwrap(),
    );
    replay(&g);
}

#[test]
fn current_stack_type_controls_announcement_and_resolution() {
    const CHANGE: &str = "Change stack type fixture";
    for caster in SEATS {
        let payer = caster.opponent();
        for add_creature in [false, true] {
            let changer = if add_creature { payer } else { caster };
            let mut defs = mtg_cards::turn_scenario_definitions();
            let selection = if add_creature {
                CardType::Artifact
            } else {
                CardType::Creature
            };
            defs.insert(
                CHANGE.into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![Instruction::ContinuousEffect {
                        selection: continuous::Selection::Matching {
                            zone: Stack,
                            card_type: Some(selection),
                            color: None,
                            controller: None,
                        },
                        changes: vec![layers::Change::Types {
                            add: if add_creature {
                                [CardType::Creature].into()
                            } else {
                                Default::default()
                            },
                            remove: if add_creature {
                                Default::default()
                            } else {
                                [CardType::Creature].into()
                            },
                        }],
                        duration: continuous::Duration::UntilCleanup,
                    }],
                },
            );
            let mut g = Fixture::new(
                &defs,
                &format!("spell-pierce-type-change-{add_creature}-{caster:?}"),
                payer,
                [20; 2],
                vec![
                    object(PIERCE, caster, Hand),
                    object(PIERCE, caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Island", caster, Battlefield),
                    object(CRYPT, payer, Hand),
                    object(BEARS, payer, Hand),
                    object(CHANGE, changer, Hand),
                    object("Forest", payer, Battlefield),
                    object("Forest", payer, Battlefield),
                ],
            );
            let card = if add_creature {
                g.act(Action::CastSpell {
                    spell: in_hand(&g, payer, CRYPT),
                    payment: ZERO,
                });
                CRYPT
            } else {
                g.act(staged(
                    Action::CastCreature {
                        spell: in_hand(&g, payer, BEARS),
                        payment: [0, 0, 0, 0, 2, 0],
                    },
                    lands(&g, payer, "Forest", Mana::Green),
                ));
                BEARS
            };
            let target = g.top(payer);
            g.pass();
            if add_creature {
                cast_pierce(&mut g, caster, target);
                g.pass();
            } else {
                reject_target(&mut g, caster, target);
            }
            g.act(Action::CastSpell {
                spell: in_hand(&g, changer, CHANGE),
                payment: ZERO,
            });
            g.pair();
            for seat in SEATS {
                assert_eq!(
                    g.view(seat).characteristics[&target]
                        .types
                        .contains(&CardType::Creature),
                    add_creature
                );
            }
            g.pass();
            if add_creature {
                reject_target(&mut g, caster, target);
                g.pass();
                assert!(g.view(payer).resolving.is_none());
                assert_eq!(g.top(payer), target);
                assert_eq!(public(&g.view(payer), PIERCE, Graveyard), 1);
                g.pair();
                assert_eq!(public(&g.view(payer), card, Battlefield), 1);
            } else {
                cast_pierce(&mut g, caster, target);
                g.pair();
                assert!(matches!(
                    g.0.observe(payer).unwrap().prompt,
                    Some(Prompt::Resolution(ResolutionPrompt::PayMana { target: id, .. })) if id == target
                ));
                g.act(pay_tax(None));
                assert!(g.view(payer).stack.is_empty());
                assert_eq!(public(&g.view(payer), card, Graveyard), 1);
            }
            replay(&g);
        }
    }
}

fn reject_target(g: &mut Fixture<'_>, caster: Player, target: Id) {
    let card = in_hand(g, caster, PIERCE);
    assert!(
        !g.query_cast(caster, card)
            .targets
            .contains(&Target::Object(target))
    );
    let action = staged(
        cast(card.0, Target::Object(target), BLUE),
        lands(g, caster, "Island", Mana::Blue),
    );
    g.reject(caster, g.0.revision, action);
}

#[test]
fn a_copy_can_retarget_a_noncreature_spell_even_with_the_same_controller() {
    const COPY: &str = "Copy spell fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        COPY.into(),
        Definition::TargetedSpell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            effect: Effect::CopyInstantOrSorcery {
                count: 2,
                may_choose_new_targets: true,
            },
        },
    );
    for caster in SEATS {
        let payer = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("spell-pierce-copy-{caster:?}"),
            payer,
            [20; 2],
            vec![
                object(PIERCE, caster, Hand),
                object(COPY, caster, Hand),
                object("Island", caster, Battlefield),
                object(CRYPT, payer, Battlefield),
                object(BEARS, payer, Hand),
                object(BOLT, payer, Hand),
                object("Mountain", payer, Battlefield),
                object("Forest", payer, Battlefield),
                object("Forest", payer, Battlefield),
            ],
        );
        g.act(staged(
            Action::CastCreature {
                spell: in_hand(&g, payer, BEARS),
                payment: [0, 0, 0, 0, 2, 0],
            },
            lands(&g, payer, "Forest", Mana::Green),
        ));
        let creature = g.top(payer);
        g.act(Action::ActivateArtifact {
            source: Id(4),
            target: caster,
        });
        let ability = g.top(payer);
        g.act(staged(
            cast(in_hand(&g, payer, BOLT).0, Target::Player(caster), RED),
            lands(&g, payer, "Mountain", Mana::Red),
        ));
        let bolt = g.top(payer);
        g.pass();
        reject_target(&mut g, caster, creature);
        reject_target(&mut g, caster, ability);
        let original = cast_pierce(&mut g, caster, bolt);
        g.act(cast(
            in_hand(&g, caster, COPY).0,
            Target::Object(original),
            ZERO,
        ));
        let copier = g.top(caster);
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget { targets, .. })) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected a new target for the copy");
        };
        assert_eq!(
            targets,
            [
                Target::Object(bolt),
                Target::Object(original),
                Target::Object(copier)
            ]
        );
        let retarget = |target| Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(target)),
            },
        };
        for excluded in [creature, ability] {
            g.reject(caster, g.0.revision, retarget(excluded));
        }
        g.act(retarget(original));
        let copy = g.top(caster);
        // The spell creating the copies is still on the stack while targets
        // are chosen. It will have left before the second copy resolves.
        g.act(retarget(copier));
        let copy_with_departed_target = g.top(caster);
        g.pair();
        let view = g.view(caster);
        assert!(view.resolving.is_none());
        assert!(
            !view
                .characteristics
                .contains_key(&copy_with_departed_target)
        );
        assert_eq!(g.top(caster), copy);
        g.pair();
        assert!(matches!(
            g.0.observe(caster).unwrap().prompt,
            Some(Prompt::Resolution(ResolutionPrompt::PayMana { actor, target, .. }))
                if actor == caster && target == original
        ));
        g.act(pay_tax(None));
        let view = g.view(caster);
        assert!(!view.characteristics.contains_key(&copy));
        assert!(!view.characteristics.contains_key(&original));
        assert_eq!(public(&view, PIERCE, Graveyard), 1);
        assert_eq!(g.top(caster), bolt);
        replay(&g);
    }
}

#[test]
fn generalist_uses_staged_cast_and_pays_or_declines_with_the_target_controller() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let payer = caster.opponent();
        for tax_lands in [1, 2] {
            let mut objects = vec![
                object(PIERCE, caster, Hand),
                object("Island", caster, Battlefield),
                object(CRYPT, payer, Hand),
            ];
            objects.extend((0..tax_lands).map(|_| object("Island", payer, Battlefield)));
            let mut g = Fixture::new(
                &defs,
                &format!("spell-pierce-bot-{tax_lands}-{caster:?}"),
                payer,
                [20; 2],
                objects,
            );
            g.act(Action::CastSpell {
                spell: in_hand(&g, payer, CRYPT),
                payment: ZERO,
            });
            let target = g.top(payer);
            g.pass();
            g.bot(&staged(
                cast(in_hand(&g, caster, PIERCE).0, Target::Object(target), BLUE),
                lands(&g, caster, "Island", Mana::Blue),
            ));
            g.pair();
            let funded = tax_lands == 2;
            g.bot(&if funded {
                staged(
                    pay_tax(Some(TWO_BLUE)),
                    lands(&g, payer, "Island", Mana::Blue),
                )
            } else {
                pay_tax(None)
            });
            assert_eq!(
                g.view(payer).stack.iter().any(|s| s.object == target),
                funded
            );
            assert_eq!(
                lands(&g, payer, "Island", Mana::Blue).len(),
                if funded { 0 } else { 1 }
            );
            if funded {
                g.pair();
            }
            assert_eq!(
                public(
                    &g.view(payer),
                    CRYPT,
                    if funded { Battlefield } else { Graveyard }
                ),
                1
            );
            replay(&g);
        }
    }
}
