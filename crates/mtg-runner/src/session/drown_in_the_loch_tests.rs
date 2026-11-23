//! Frozen Drown in the Loch through ordinary Session choices and strict replay.
use super::*;
use serde_json::json;
use std::path::Path;

const DROWN: &str = "Drown in the Loch";
const DELVER: &str = "Delver of Secrets";
const CRYPT: &str = "Tormod's Crypt";
const COST: [u16; 6] = [0, 1, 1, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    graveyards: [usize; 2],
    #[serde(default)]
    caster_permanents: Vec<String>,
    #[serde(default)]
    opponent_permanents: Vec<String>,
    lead: Option<String>,
    #[serde(default)]
    x: u16,
    candidates: [Vec<String>; 2],
    mode: Option<usize>,
    target: Option<String>,
    target_zone: Option<Zone>,
    #[serde(default)]
    crypt_response: bool,
    caster_life: i32,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    active: Player,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Drown in the Loch windows v1".into(),
            file: file!().into(),
            method: name.into(),
            license: "project".into(),
        },
    )
}

fn basics(caster: Player) -> Vec<SetupObject> {
    vec![
        object(DROWN, caster, Hand),
        object("Island", caster, Battlefield),
        object("Swamp", caster, Battlefield),
        object("Brainstorm", caster.opponent(), Hand),
        object("Island", caster, Library),
        object("Swamp", caster.opponent(), Library),
    ]
}

fn drown(mode: usize, target: Id) -> Action {
    Action::CastMode {
        spell: Id(1),
        mode,
        target: Target::Object(target),
        payment: COST,
    }
}

fn funding() -> Vec<ManaUse> {
    vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Black)]
}

fn query(g: &Fixture<'_>, actor: Player, query: Query) -> Prompt {
    let observe = || SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap());
    let before = observe();
    let revision = g.0.revision;
    let prompt =
        g.0.query_for_payment(revision, actor, query.clone(), true)
            .unwrap();
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query, true)
            .is_err()
    );
    assert_eq!(observe(), before);
    prompt
}

fn cast_prompt(g: &Fixture<'_>, caster: Player, mode: usize) -> CastPrompt {
    let Prompt::ModeCast { cast, .. } = query(g, caster, Query::ModeCast { spell: Id(1), mode })
    else {
        panic!("expected mode target prompt");
    };
    assert_eq!(cast.cost.required, COST);
    assert_eq!(cast.cost.generic, 0);
    assert_eq!(cast.target_count, TargetCount::default());
    cast
}

fn positive_targets(view: &View, targets: &[Target]) -> Vec<String> {
    let mut names: Vec<_> = targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("unexpected player target")
            };
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == *id)
                .unwrap()
                .card
                .clone()
        })
        .collect();
    names.sort_unstable();
    names
}

fn zone_names(view: &View, caster: Player, zone: Zone) -> [Vec<String>; 2] {
    [caster, caster.opponent()].map(|role| {
        let mut names: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == zone && o.owner == role)
            .map(|o| o.card.clone())
            .collect();
        names.sort_unstable();
        names
    })
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, stock: bool) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(recording, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    assert!(recording.case.random_outcomes.is_empty());
    for checkpoint in &recording.checkpoints {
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
        assert_eq!(&recording.case.decisions[*index], expected);
    }
    if stock {
        export("DROWN_RECORDINGS", &recording.case.name, &bytes);
    }
}

fn run_window(defs: &Definitions, w: &Window, caster: Player) {
    let opponent = caster.opponent();
    let name = format!("{}-{caster:?}", w.name);
    let mut objects = basics(caster);
    for (index, (owner, permanents)) in [
        (caster, &w.caster_permanents),
        (opponent, &w.opponent_permanents),
    ]
    .into_iter()
    .enumerate()
    {
        objects.extend(
            permanents
                .iter()
                .map(|card| object(card, owner, Battlefield)),
        );
        for i in 0..w.graveyards[index] {
            objects.push(object(
                if i % 2 == 0 { "Forest" } else { "Ponder" },
                owner,
                Graveyard,
            ));
        }
    }
    let lead = w.lead.as_deref().map(|card| {
        objects.push(object(card, opponent, Hand));
        let hand = objects.len() as u64;
        let sources = (0..w.x.max(1))
            .map(|_| {
                objects.push(object("Mountain", opponent, Battlefield));
                use_mana(objects.len() as u64, Mana::Red)
            })
            .collect();
        (hand, sources)
    });
    let mut g = fixture(defs, &name, opponent, objects);
    let print = g.view(caster);
    assert_eq!(print.mana_values[&Id(1)], 2);
    assert_eq!(
        print.characteristics[&Id(1)].colors,
        [Color::Blue, Color::Black].into()
    );
    assert_eq!(
        print.characteristics[&Id(1)].types,
        [CardType::Instant].into()
    );
    let lead_stack = lead.map(|(hand, sources)| {
        let action = if w.x == 0 {
            cast(hand, Target::Player(caster), RED)
        } else {
            Action::CastSpellWithX {
                spell: Id(hand),
                x: w.x,
                payment: [0, 0, 0, w.x, 0, 0],
            }
        };
        g.act(staged(action, sources));
        g.top(opponent)
    });
    g.pass();
    let initial = g.view(caster);
    let lead_value = lead_stack.map(|id| initial.mana_values[&id]);
    assert_eq!(lead_value, w.lead.as_ref().map(|_| u32::from(w.x.max(1))));
    let Prompt::Modal(modal) = query(&g, caster, Query::Modal(Id(1))) else {
        panic!("expected modal prompt");
    };
    assert!(modal.multiple.is_none());
    let modes: Vec<_> = modal.modes.iter().map(|m| m.index).collect();
    let casts = [0, 1].map(|i| cast_prompt(&g, caster, i));
    let candidates = casts
        .each_ref()
        .map(|p| positive_targets(&initial, &p.targets));
    assert_eq!(candidates, w.candidates);
    assert_eq!(
        modes,
        (0..2)
            .filter(|&m| !w.candidates[m].is_empty())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        g.game()
            .priority_prompt_for_payment(caster, true)
            .unwrap()
            .modal_spells
            .contains(&Id(1)),
        !modes.is_empty()
    );
    assert!(
        !g.game()
            .priority_prompt(caster)
            .unwrap()
            .modal_spells
            .contains(&Id(1))
    );

    let mut result = json!({
        "initial": { "modes": modes, "candidates": candidates, "mana_value": 2 }
    });
    if let Some(value) = lead_value {
        result["initial"]["lead_value"] = json!(value);
    }
    let revision = g.0.revision;
    for (mode, prompt) in casts.iter().enumerate() {
        for object in &initial.state.public_objects {
            let target = Target::Object(object.id);
            if !prompt.targets.contains(&target) {
                g.reject(caster, revision, staged(drown(mode, object.id), funding()));
            }
        }
        for targets in [
            vec![],
            vec![Target::Player(opponent)],
            vec![Target::Object(Id(1)); 2],
        ] {
            g.reject(
                caster,
                revision,
                staged(
                    Action::CastModeWithTargets {
                        spell: Id(1),
                        mode,
                        targets,
                        payment: COST,
                    },
                    funding(),
                ),
            );
        }
    }
    if modes.len() == 2 {
        g.reject(
            caster,
            revision,
            staged(
                Action::CastModes {
                    spell: Id(1),
                    modes: casts
                        .iter()
                        .enumerate()
                        .map(|(index, prompt)| ModeSelection {
                            index,
                            targets: vec![prompt.targets[0]],
                        })
                        .collect(),
                    payment: COST,
                },
                funding(),
            ),
        );
    }

    if let Some(mode) = w.mode {
        let target_name = w.target.as_ref().unwrap();
        let target = initial
            .state
            .public_objects
            .iter()
            .find(|o| &o.card == target_name)
            .unwrap()
            .id;
        let action = casts[mode]
            .mode_action(mode, &[Target::Object(target)], [0; 6])
            .unwrap();
        let Prompt::ManaPayment(payment) = query(
            &g,
            caster,
            Query::ManaPayment {
                action: Box::new(action.clone()),
                abilities: funding(),
            },
        ) else {
            panic!("expected a staged payment prompt");
        };
        assert_eq!(payment.cost.required, COST);
        assert_eq!(payment.available, COST);
        let funded = staged(action.with_mana_allocation(COST).unwrap(), funding());
        g.reject(
            caster,
            revision,
            staged(drown(mode, target), vec![use_mana(2, Mana::Blue)]),
        );
        g.reject(opponent, revision, funded.clone());
        g.act(funded.clone());
        g.reject(caster, revision, funded);

        let announced = g.view(caster);
        let stack_drown = announced.stack.last().unwrap();
        let effect = [
            Effect::CounterSpellByControllerGraveyardSize,
            Effect::DestroyCreatureByControllerGraveyardSize,
        ][mode]
            .clone();
        assert_eq!(
            stack_drown.kind,
            SpellKind::Modal {
                mode,
                target: Target::Object(target),
                effect
            }
        );
        assert_eq!(stack_drown.controller, caster);
        assert_ne!(stack_drown.object, Id(1));
        assert_eq!(announced.mana[caster.index()], [0; 6]);
        assert!([Id(2), Id(3)].into_iter().all(|id| {
            announced
                .state
                .public_objects
                .iter()
                .any(|o| o.id == id && o.tapped)
        }));
        result["cast"] = json!({
            "mode": mode, "targets": [target_name], "mana_paid": 2, "stack_size": announced.stack.len()
        });
        if w.crypt_response {
            let crypt = announced
                .state
                .public_objects
                .iter()
                .find(|o| o.card == CRYPT)
                .unwrap()
                .id;
            g.pass();
            g.act(Action::ActivateArtifact {
                source: crypt,
                target: opponent,
            });
            let response = g.view(caster);
            assert!(response.stack.last().unwrap().kind.is_ability());
            assert!(!response.stack.iter().any(|spell| spell.object == crypt));
            g.pair();
        }
        let before = g.view(caster);
        result["before_resolution"] = json!({
            "graveyard_sizes": zone_names(&before, caster, Graveyard).map(|cards| cards.len()),
            "stack_size": before.stack.len()
        });
        g.pair();
        let resolved = g.view(caster);
        assert!(
            resolved
                .stack
                .iter()
                .all(|spell| spell.object != stack_drown.object)
        );
        assert_eq!(public(&resolved, DROWN, Graveyard), 1);
    }
    while !g.view(caster).stack.is_empty() {
        // In uncast windows the opponent's first pass has already given us priority.
        g.pass();
    }
    let final_view = g.view(caster);
    assert_eq!(final_view.state.life[caster.index()], w.caster_life);
    if let Some(target) = &w.target {
        assert_eq!(public(&final_view, target, w.target_zone.unwrap()), 1);
    }
    if w.crypt_response {
        assert_eq!(public(&final_view, CRYPT, Exile), 1);
    }
    result["final"] = json!({
        "battlefield": zone_names(&final_view, caster, Battlefield),
        "graveyard": zone_names(&final_view, caster, Graveyard),
        "exile": zone_names(&final_view, caster, Exile),
        "life": ([caster, opponent].map(|p| final_view.state.life[p.index()])),
        "stack_size": final_view.stack.len(),
    });
    export(
        "DROWN_PROJECTIONS",
        &name,
        &serde_json::to_vec_pretty(&result).unwrap(),
    );
    replay(&g, true);
}

#[test]
fn printed_windows_verify_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/drown-in-the-loch/windows.json"
    ))
    .unwrap();
    for caster in SEATS {
        for window in &windows {
            run_window(&defs, window, caster);
        }
    }
}

#[test]
fn bot_uses_both_modes_with_staged_mana_and_ignores_owned_creatures() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        for counter in [false, true] {
            let opponent = caster.opponent();
            let mut objects = basics(caster);
            objects.extend([
                object(DELVER, opponent, Battlefield),
                object("Forest", opponent, Graveyard),
                object("Grizzly Bears", caster, Battlefield),
                object("Forest", caster, Graveyard),
                object("Ponder", caster, Graveyard),
                object(BOLT, opponent, Hand),
                object("Mountain", opponent, Battlefield),
            ]);
            let mut g = fixture(
                &defs,
                &format!("drown-bot-{counter}-{caster:?}"),
                opponent,
                objects,
            );
            let (mode, target) = if counter {
                g.act(staged(
                    cast(12, Target::Player(caster), RED),
                    vec![use_mana(13, Mana::Red)],
                ));
                (0, g.top(opponent))
            } else {
                (1, Id(7))
            };
            g.pass();
            g.bot(&staged(drown(mode, target), funding()));
            g.pair();
            let view = g.view(caster);
            assert!(view.stack.is_empty() && view.state.life == [20; 2]);
            assert_eq!(public(&view, "Grizzly Bears", Battlefield), 1);
            assert_eq!(
                public(&view, if counter { BOLT } else { DELVER }, Graveyard),
                1
            );
            replay(&g, true);
        }
    }
}

#[test]
fn a_mana_ability_cannot_make_an_announcement_legal_retroactively() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let mut objects = basics(caster);
        objects.extend([
            object(DELVER, caster, Battlefield),
            object("Lotus Petal", caster, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            &format!("drown-before-funding-{caster:?}"),
            caster,
            objects,
        );
        let target = Target::Object(Id(7));
        let action = drown(1, Id(7));
        let mana = vec![use_mana(2, Mana::Blue), use_mana(8, Mana::Black)];
        assert!(cast_prompt(&g, caster, 1).targets.is_empty());
        let preview = Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: mana.clone(),
        };
        assert!(
            g.0.query_for_payment(g.0.revision, caster, preview, true)
                .is_err()
        );
        g.reject(caster, g.0.revision, staged(action.clone(), mana));
        g.act(Action::TapLand {
            source: Id(8),
            mana: Mana::Black,
        });
        assert_eq!(cast_prompt(&g, caster, 1).targets, [target]);
        g.act(staged(action, vec![use_mana(2, Mana::Blue)]));
        g.pair();
        let view = g.view(caster);
        for card in [DROWN, DELVER, "Lotus Petal"] {
            assert_eq!(public(&view, card, Graveyard), 1);
        }
        replay(&g, true);
    }
}

#[test]
fn rechecks_current_creature_control_instead_of_owner_or_announced_controller() {
    const CONTROL: &str = "Control Fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        CONTROL.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::GainControlOfPermanent {
                types: [CardType::Creature].into(),
                untap: false,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = basics(caster);
        objects.extend([
            object("Grizzly Bears", opponent, Battlefield),
            object("Forest", caster, Graveyard),
            object(CONTROL, caster, Hand),
            object(CONTROL, opponent, Hand),
        ]);
        let mut g = fixture(
            &defs,
            &format!("drown-control-change-{caster:?}"),
            caster,
            objects,
        );
        let target = Target::Object(Id(7));
        assert!(cast_prompt(&g, caster, 1).targets.is_empty());
        g.act(cast(9, target, [0; 6]));
        g.pair();
        assert_eq!(g.view(caster).characteristics[&Id(7)].controller, caster);
        assert_eq!(cast_prompt(&g, caster, 1).targets, [target]);
        g.act(staged(drown(1, Id(7)), funding()));
        g.pass();
        g.act(cast(10, target, [0; 6]));
        g.pair();
        assert_eq!(g.view(caster).characteristics[&Id(7)].controller, opponent);
        g.pair();
        let resolved = g.view(caster);
        assert_eq!(resolved.characteristics[&Id(7)].zone, Battlefield);
        assert_eq!(zone_names(&resolved, caster, Graveyard)[1], [CONTROL]);
        assert_eq!(public(&resolved, DROWN, Graveyard), 1);
        replay(&g, false);
    }
}

#[test]
fn rechecks_mana_value_after_a_creature_copies_another_permanent() {
    const COPIER: &str = "Copying Creature Fixture";
    const TOKEN_MAKER: &str = "Flash Token Fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut creature = defs["Ornithopter"].clone();
    let Definition::Creature { abilities, .. } = &mut creature else {
        unreachable!()
    };
    abilities.entry_watchers.push(EntryWatcher {
        types: [CardType::Creature].into(),
        controller: EntryController::You,
        another: true,
        ability: EntryTrigger::Targeted(Effect::CopyPermanentToSource {
            template_type: Some(CardType::Creature),
        }),
    });
    defs.insert(COPIER.into(), creature);
    defs.insert(
        TOKEN_MAKER.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::CreateToken {
                token: "Fish Token".into(),
                may_attach_source: false,
            }],
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = basics(caster);
        objects.extend([
            object(COPIER, opponent, Battlefield),
            object("Grizzly Bears", opponent, Battlefield),
            object(TOKEN_MAKER, opponent, Hand),
        ]);
        let mut g = fixture(
            &defs,
            &format!("drown-copy-value-{caster:?}"),
            caster,
            objects,
        );
        assert_eq!(cast_prompt(&g, caster, 1).targets, [Target::Object(Id(7))]);
        g.act(staged(drown(1, Id(7)), funding()));
        g.pass();
        g.act(Action::CastSpell {
            spell: Id(9),
            payment: [0; 6],
        });
        g.pair();
        let Prompt::TriggerTarget(p) = g.0.observe(opponent).unwrap().prompt.unwrap() else {
            panic!("expected the creature's copy trigger");
        };
        g.act(Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: Some(Target::Object(Id(8))),
        });
        g.pair();
        let copied = g.view(caster);
        assert_eq!(copied.characteristics[&Id(7)].name, "Grizzly Bears");
        assert_eq!(copied.mana_values[&Id(7)], 2);
        assert_eq!(zone_names(&copied, caster, Graveyard)[1], [TOKEN_MAKER]);
        g.pair();
        assert_eq!(g.view(caster).characteristics[&Id(7)].zone, Battlefield);
        assert_eq!(public(&g.view(caster), DROWN, Graveyard), 1);
        replay(&g, false);
    }
}

#[test]
fn counter_mode_distinguishes_a_copy_from_its_original_spell() {
    const COPY: &str = "Copy Spell Fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        COPY.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: false,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = basics(caster);
        objects.extend([
            object(COPY, caster, Hand),
            object(BOLT, opponent, Hand),
            object("Mountain", opponent, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            &format!("drown-copy-controller-{caster:?}"),
            opponent,
            objects,
        );
        g.act(staged(
            cast(8, Target::Player(caster), RED),
            vec![use_mana(9, Mana::Red)],
        ));
        let original = g.top(opponent);
        g.pass();
        g.act(cast(7, Target::Object(original), [0; 6]));
        g.pair();
        let copied = g.top(caster);
        assert_ne!(copied, original);
        assert_eq!(g.view(caster).stack.last().unwrap().controller, caster);
        g.pass();
        assert_eq!(cast_prompt(&g, caster, 0).targets, [Target::Object(copied)]);
        g.act(staged(drown(0, copied), funding()));
        g.pair();
        let view = g.view(caster);
        assert_eq!(
            view.stack.iter().map(|s| s.object).collect::<Vec<_>>(),
            [original]
        );
        assert_eq!(public(&view, BOLT, Graveyard), 0);
        g.pair();
        assert_eq!(public(&g.view(caster), BOLT, Graveyard), 1);
        assert_eq!(g.view(caster).state.life[caster.index()], 17);
        replay(&g, false);
    }
}

#[test]
fn casting_from_graveyard_excludes_drown_itself_from_target_selection() {
    const PERMISSION: &str = "Graveyard Permission Fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        PERMISSION.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::MayCastArtifactInstantOrSorceryFromGraveyard],
        },
    );
    for caster in SEATS {
        for enough in [false, true] {
            let mut objects = basics(caster);
            objects[0].zone = Graveyard;
            objects.extend([
                object(DELVER, caster, Battlefield),
                object(PERMISSION, caster, Hand),
            ]);
            if enough {
                objects.push(object("Forest", caster, Graveyard));
            }
            let mut g = fixture(
                &defs,
                &format!("drown-graveyard-source-{enough}-{caster:?}"),
                caster,
                objects,
            );
            g.act(Action::CastSpell {
                spell: Id(8),
                payment: [0; 6],
            });
            g.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::CastFromGraveyard { spells, .. })) =
                g.0.observe_for_payment(caster, true).unwrap().prompt
            else {
                panic!("expected a graveyard-cast prompt")
            };
            let choices = |cast| Action::Resolve {
                choice: ResolutionChoice::CastFromGraveyard { cast },
            };
            let attempt = choices(Some(Box::new(drown(1, Id(7)))));
            let option = spells.iter().find(|spell| spell.card == Id(1)).unwrap();
            let ResolutionCastOptions::Modal(modes) = &option.options else {
                panic!("expected modal graveyard cast options")
            };
            let destroy = modes.iter().find(|(mode, _)| mode.index == 1);
            if enough {
                assert_eq!(destroy.unwrap().1.targets, [Target::Object(Id(7))]);
                g.act(staged(attempt, funding()));
                g.pair();
                assert_eq!(public(&g.view(caster), DROWN, Exile), 1);
                assert_eq!(public(&g.view(caster), DELVER, Graveyard), 1);
            } else {
                assert!(destroy.is_none(), "{modes:?}");
                g.reject(caster, g.0.revision, staged(attempt, funding()));
                g.act(choices(None));
                assert_eq!(public(&g.view(caster), DROWN, Graveyard), 1);
                assert_eq!(public(&g.view(caster), DELVER, Battlefield), 1);
            }
            replay(&g, false);
        }
    }
}
