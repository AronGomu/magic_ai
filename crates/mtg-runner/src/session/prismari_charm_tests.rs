//! Oracle modes through the ordinary Session, funded casts, and both replay views.
use super::*;
use mtg_core::CounterKind;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

const CHARM: &str = "Prismari Charm";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const COST: [u16; 6] = [0, 1, 0, 1, 0, 0];
const LIBRARY: [&str; 3] = ["Ponder", "Mountain", "Forest"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    mode: usize,
    #[serde(default)]
    permanents: Vec<String>,
    #[serde(default)]
    own_permanents: bool,
    #[serde(default)]
    targets: Vec<String>,
    top: Option<Vec<String>>,
    bolt: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    caster: Player,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Prismari Charm windows v1".into(),
            file: file!().into(),
            method: name.into(),
            license: "project".into(),
        },
    )
}

fn core_objects(caster: Player) -> Vec<SetupObject> {
    vec![
        object(CHARM, caster, Hand),
        object("Island", caster, Battlefield),
        object("Mountain", caster, Battlefield),
        object("Brainstorm", caster.opponent(), Hand),
    ]
}

fn query(g: &Fixture<'_>, caster: Player, query: Query) -> Prompt {
    let frames = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let answer =
        g.0.query_for_payment(g.0.revision, caster, query.clone(), true)
            .unwrap();
    assert!(
        g.0.query_for_payment(g.0.revision, caster.opponent(), query, true)
            .is_err()
    );
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        frames
    );
    answer
}

fn mode_prompt(g: &Fixture<'_>, caster: Player, mode: usize) -> CastPrompt {
    let Prompt::ModeCast { cast, .. } = query(g, caster, Query::ModeCast { spell: Id(1), mode })
    else {
        panic!("expected a mode cast prompt");
    };
    assert_eq!(caster, cast.actor);
    cast
}

fn fund(action: Action) -> Action {
    staged(
        action.with_mana_allocation(COST).unwrap(),
        vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Red)],
    )
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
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
    export("PRISMARI_CHARM_RECORDINGS", &recording.case.name, &bytes);
    recording
}

fn target_names(view: &View, caster: Player, targets: &[Target]) -> Vec<String> {
    let mut names: Vec<_> = targets
        .iter()
        .map(|target| match target {
            Target::Player(p) if *p == caster => "Caster".into(),
            Target::Player(_) => "Opponent".into(),
            Target::Object(id) => view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == *id)
                .unwrap()
                .card
                .clone(),
        })
        .collect();
    names.sort_unstable();
    names
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let roles = [caster, caster.opponent()];
    let public = g.view(caster);
    let cards = |zone| {
        roles.map(|seat| {
            let view = g.view(seat);
            let mut names: Vec<_> = if zone == Hand {
                view.state.own_hand.iter().map(|o| o.card.clone()).collect()
            } else {
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == zone && o.owner == seat)
                    .map(|o| o.card.clone())
                    .collect()
            };
            names.sort_unstable();
            names
        })
    };
    let damage = roles.map(|seat| {
        let mut events: Vec<_> = public
            .creatures
            .iter()
            .filter(|c| c.damage > 0)
            .filter_map(|c| {
                let permanent = public
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == c.object && o.owner == seat)?;
                Some((permanent.card.clone(), c.damage))
            })
            .collect();
        events.sort_unstable();
        events
    });
    json!({
        "battlefield": cards(Battlefield), "graveyard": cards(Graveyard), "hands": cards(Hand),
        "library_sizes": roles.map(|p| public.state.library_sizes[p.index()]),
        "life": roles.map(|p| public.state.life[p.index()]), "damage": damage,
        "stack_size": public.stack.len(),
    })
}

fn run_window(defs: &Definitions, w: &Window, caster: Player) {
    let opponent = caster.opponent();
    let owner = if w.own_permanents { caster } else { opponent };
    let name = format!("{}-{caster:?}", w.name);
    let mut objects = core_objects(caster);
    let permanent_ids: Vec<_> = w
        .permanents
        .iter()
        .map(|card| {
            objects.push(object(card, owner, Battlefield));
            Id(objects.len() as u64)
        })
        .collect();
    let bolt = w.bolt.as_ref().map(|_| {
        objects.push(object(BOLT, opponent, Hand));
        let spell = objects.len() as u64;
        objects.push(object("Mountain", opponent, Battlefield));
        (spell, objects.len() as u64)
    });
    let mut add_library = |card, owner| {
        objects.push(object(card, owner, Library));
        Id(objects.len() as u64)
    };
    let library = LIBRARY.map(|card| add_library(card, caster));
    let other_library = ["Swamp", "Plains", "Forest"].map(|card| add_library(card, opponent));
    let mut g = fixture(defs, &name, caster, objects);
    let initial = g.view(caster);
    let spell = Id(1);
    assert_eq!(initial.mana_values[&spell], 2);
    assert_eq!(
        initial.characteristics[&spell].colors,
        [Color::Blue, Color::Red].into()
    );
    assert_eq!(
        initial.characteristics[&spell].types,
        [CardType::Instant].into()
    );
    assert_no_private_id(&initial, Id(4));
    assert_no_private_id(&g.view(opponent), spell);
    assert!(
        !g.game()
            .priority_prompt(caster)
            .unwrap()
            .modal_spells
            .contains(&spell)
    );
    assert!(
        g.game()
            .priority_prompt_for_payment(caster, true)
            .unwrap()
            .modal_spells
            .contains(&spell)
    );
    let Prompt::Modal(modal) = query(&g, caster, Query::Modal(spell)) else {
        panic!("expected a mode prompt")
    };
    let modes: Vec<_> = modal.modes.iter().map(|option| option.index).collect();
    assert_eq!(
        modes,
        if w.permanents.is_empty() {
            vec![0, 1]
        } else {
            vec![0, 1, 2]
        }
    );
    let prompts = [0, 1, 2].map(|mode| mode_prompt(&g, caster, mode));
    assert_eq!(
        prompts
            .each_ref()
            .map(|p| (p.target_count.minimum, p.target_count.maximum)),
        [(0, 0), (1, 2), (1, 1)]
    );
    assert!(
        prompts
            .iter()
            .all(|p| p.cost.required == COST && !p.mana_payable)
    );
    let candidate_names = prompts
        .each_ref()
        .map(|p| target_names(&initial, caster, &p.targets));
    assert!(candidate_names[0].is_empty());
    assert!(
        candidate_names[1].contains(&"Caster".into())
            && candidate_names[1].contains(&"Opponent".into())
    );
    assert!(!candidate_names[1].contains(&"Urza's Bauble".into()));
    assert_eq!(
        candidate_names[2].iter().collect::<BTreeSet<_>>(),
        w.permanents.iter().collect()
    );

    let targets: Vec<_> = w
        .targets
        .iter()
        .map(|s| match s.as_str() {
            "Caster" => Target::Player(caster),
            "Opponent" => Target::Player(opponent),
            _ => Target::Object(
                permanent_ids[w.permanents.iter().position(|name| name == s).unwrap()],
            ),
        })
        .collect();
    let announce = |mode, targets| Action::CastModeWithTargets {
        spell,
        mode,
        targets,
        payment: [0; 6],
    };
    let revision = g.0.revision;
    for (mode, targets) in [
        (3, vec![]),
        (0, vec![Target::Player(caster)]),
        (1, vec![]),
        (1, vec![Target::Player(opponent); 2]),
        (
            1,
            vec![
                Target::Player(caster),
                Target::Player(opponent),
                Target::Object(Id(2)),
            ],
        ),
        (1, vec![Target::Object(Id(3))]),
        (1, vec![Target::Object(Id(4))]),
        (2, vec![Target::Object(Id(2))]),
        (2, vec![Target::Player(opponent)]),
    ] {
        g.reject(caster, revision, fund(announce(mode, targets)));
    }
    let action = prompts[w.mode]
        .mode_action(w.mode, &targets, [0; 6])
        .unwrap();
    let abilities = vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Red)];
    let Prompt::ManaPayment(p) = query(
        &g,
        caster,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: abilities.clone(),
        },
    ) else {
        panic!("expected staged payment")
    };
    assert_eq!(p.cost.required, COST);
    assert_eq!(p.available, COST);
    g.reject(
        caster,
        revision,
        staged(
            action
                .clone()
                .with_mana_allocation([0, 2, 0, 0, 0, 0])
                .unwrap(),
            abilities,
        ),
    );
    g.reject(opponent, revision, fund(action.clone()));
    g.act(fund(action.clone()));
    g.reject(caster, revision, fund(action));

    let cast = g.view(caster);
    let announced = cast.stack.last().unwrap();
    assert_ne!(announced.object, spell);
    assert_eq!(cast.stack.len(), 1);
    assert!(
        cast.state
            .public_objects
            .iter()
            .filter(|o| matches!(o.id, Id(2) | Id(3)))
            .all(|o| o.tapped)
    );
    assert_eq!(cast.mana[caster.index()], [0; 6]);
    assert_eq!(
        cast.cast_colors_this_turn[caster.index()],
        [Color::Blue, Color::Red].into()
    );
    let (selected_mode, selected_targets) = match &announced.kind {
        SpellKind::ModalInstructions { mode, instructions } => {
            assert_eq!(
                instructions,
                &[
                    Instruction::Look {
                        count: 2,
                        choice: LookChoice::Surveil
                    },
                    Instruction::Draw { count: 1 }
                ]
            );
            (*mode, vec![])
        }
        SpellKind::ModalDamage {
            mode,
            targets,
            amount: 1,
        } => (*mode, targets.clone()),
        SpellKind::Modal {
            mode,
            target,
            effect: Effect::ReturnNonlandPermanent,
        } => (*mode, vec![*target]),
        kind => panic!("unexpected announcement {kind:?}"),
    };
    assert_eq!(selected_mode, w.mode);
    assert_eq!(selected_targets, targets);
    let mut result = json!({
        "initial": {"mana_value": initial.mana_values[&spell], "modes": modes, "candidates": candidate_names,
            "target_counts": prompts.each_ref().map(|p| [p.target_count.minimum, p.target_count.maximum])},
        "cast": {"mode": selected_mode, "targets": target_names(&initial, caster, &selected_targets), "mana_paid": 2,
            "stack_size": cast.stack.len()}
    });

    if let Some((bolt, land)) = bolt {
        g.pass();
        let target = permanent_ids[w
            .permanents
            .iter()
            .position(|name| Some(name) == w.bolt.as_ref())
            .unwrap()];
        g.act(staged(
            cast_bolt(bolt, target),
            vec![use_mana(land, Mana::Red)],
        ));
        g.pair();
        assert!(
            !g.view(caster)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == target)
        );
    }
    let before_resolution = g.view(caster);
    let still_legal: Vec<_> = selected_targets
        .iter()
        .copied()
        .filter(|target| match target {
            Target::Player(_) => true,
            Target::Object(id) => before_resolution
                .state
                .public_objects
                .iter()
                .any(|o| o.id == *id),
        })
        .collect();
    result["before_resolution"] = json!({
        "remaining_targets": target_names(&before_resolution, caster, &still_legal),
        "stack_size": before_resolution.stack.len(),
    });
    g.pair();

    if let Some(top) = &w.top {
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil { actor, cards, .. })) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected private surveil prompt")
        };
        assert_eq!(actor, caster);
        assert_eq!(
            cards
                .iter()
                .map(|o| (o.id, o.card.as_str()))
                .collect::<Vec<_>>(),
            [(library[0], LIBRARY[0]), (library[1], LIBRARY[1])]
        );
        assert_eq!(g.view(caster).state.library_sizes[caster.index()], 3);
        assert!(g.view(caster).state.own_hand.is_empty());
        assert!(g.0.observe(opponent).unwrap().prompt.is_none());
        for id in library.iter().chain(&other_library) {
            assert_no_private_id(&g.view(opponent), *id);
        }
        let grave: Vec<_> = cards.iter().filter(|c| !top.contains(&c.card)).collect();
        let surveil = |graveyard, top| Action::Resolve {
            choice: ResolutionChoice::Surveil { graveyard, top },
        };
        g.reject(
            caster,
            g.0.revision,
            surveil(vec![library[0]], vec![library[0]]),
        );
        g.reject(
            caster,
            g.0.revision,
            surveil(vec![library[0]], vec![library[2]]),
        );
        g.reject(
            opponent,
            g.0.revision,
            surveil(vec![], library[..2].to_vec()),
        );
        let top_ids = top
            .iter()
            .map(|name| cards.iter().find(|o| &o.card == name).unwrap().id)
            .collect();
        g.act(surveil(grave.iter().map(|o| o.id).collect(), top_ids));
        let drawn = &g.view(caster).state.own_hand[0];
        assert_eq!(
            &drawn.card,
            top.first().map(String::as_str).unwrap_or(LIBRARY[2])
        );
        assert!(!library.contains(&drawn.id));
        assert_no_private_id(&g.view(opponent), drawn.id);
        result["surveil"] = json!({"looked": &LIBRARY[..2], "top": top,
            "graveyard": grave.iter().map(|o| &o.card).collect::<Vec<_>>()});
    }
    let after = g.view(caster);
    assert!(after.stack.is_empty());
    let charm = after
        .state
        .public_objects
        .iter()
        .find(|o| o.card == CHARM)
        .unwrap();
    assert_eq!(charm.zone, Graveyard);
    assert_ne!(charm.id, announced.object);
    assert_eq!(charm.owner, caster);
    for (role, player) in [("Caster", caster), ("Opponent", opponent)] {
        assert_eq!(
            after.state.life[player.index()],
            20 - i32::from(w.mode == 1 && w.targets.iter().any(|t| t == role))
        );
    }
    let mut remaining_hand = if w.mode == 0 { 1 } else { 0 };
    if w.mode == 2 && !still_legal.is_empty() {
        let bounced = g
            .view(owner)
            .state
            .own_hand
            .into_iter()
            .find(|o| o.card == w.targets[0])
            .unwrap();
        assert!(!permanent_ids.contains(&bounced.id));
        assert_eq!(bounced.controller, owner);
        assert_no_private_id(&g.view(owner.opponent()), bounced.id);
        remaining_hand += usize::from(owner == caster);
    }
    assert_eq!(after.state.own_hand.len(), remaining_hand);
    if w.name == "damage-two-kinds" {
        assert!(
            after
                .creatures
                .iter()
                .any(|c| c.object == permanent_ids[0] && c.damage == 1)
        );
    }
    if w.name == "damage-two-deaths" {
        assert!(
            permanent_ids
                .iter()
                .all(|id| !after.state.public_objects.iter().any(|o| o.id == *id))
        );
        assert!(w.permanents.iter().all(|name| {
            after
                .state
                .public_objects
                .iter()
                .any(|o| &o.card == name && o.zone == Graveyard)
        }));
    }
    result["final"] = board(&g, caster);
    let mut recording = replay(&g);
    let action = recording
        .case
        .decisions
        .iter_mut()
        .find_map(|decision| match &mut decision.action {
            Action::PayWithManaAbilities { action, .. } => match action.as_mut() {
                Action::CastMode { mode, .. } | Action::CastModeWithTargets { mode, .. } => {
                    Some(mode)
                }
                _ => None,
            },
            _ => None,
        })
        .unwrap();
    *action = 3;
    assert!(rules::verify(&recording, defs).is_err());
    export(
        "PRISMARI_CHARM_PROJECTIONS",
        &name,
        &serde_json::to_vec(&result).unwrap(),
    );
}

fn cast_bolt(spell: u64, target: Id) -> Action {
    cast(spell, Target::Object(target), RED)
}

#[test]
fn prismari_charm_native_windows_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/prismari-charm/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, window, caster);
        }
    }
}

#[test]
fn prismari_charm_staged_policy_selects_each_mode_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        for (mode, permanent) in [
            (0, None),
            (1, Some("Orcish Bowmasters")),
            (2, Some("Urza's Bauble")),
        ] {
            let mut objects = core_objects(caster);
            if let Some(card) = permanent {
                objects.push(object(card, opponent, Battlefield));
            }
            // Keeping the only library card is necessary when the chosen mode draws after surveil.
            objects.push(object("Ponder", caster, Library));
            objects.push(object("Island", opponent, Library));
            let mut g = fixture(&defs, &format!("bot-{mode}-{caster:?}"), caster, objects);
            let advance = |g: &mut Fixture<'_>| {
                g.0.controls[caster.index()] = Control::Bot;
                g.0.advance().unwrap();
                g.0.controls[caster.index()] = Control::Human;
            };
            advance(&mut g);
            let stack = g.view(caster).stack;
            assert_eq!(stack.len(), 1);
            match (&stack[0].kind, mode) {
                (SpellKind::ModalInstructions { mode: 0, .. }, 0) => {}
                (
                    SpellKind::ModalDamage {
                        mode: 1, targets, ..
                    },
                    1,
                ) => assert_eq!(targets, &[Target::Object(Id(5)), Target::Player(opponent)]),
                (
                    SpellKind::Modal {
                        mode: 2,
                        target: Target::Object(Id(5)),
                        ..
                    },
                    2,
                ) => {}
                (kind, mode) => panic!("expected mode {mode}, got {kind:?}"),
            }
            g.pair();
            if mode == 0 {
                advance(&mut g);
                assert_eq!(g.view(caster).state.own_hand[0].card, "Ponder");
            }
            let record = replay(&g);
            assert!(matches!(
                record.case.decisions[0].action,
                Action::PayWithManaAbilities { .. }
            ));
        }
    }
}

#[test]
fn prismari_charm_bounce_checks_live_type_and_returns_to_owner() {
    const CONTROL: &str = "Invoke the Winds";
    const MAKE_LAND: &str = "Type change fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        MAKE_LAND.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Artifact),
                changes: vec![layers::Change::Types {
                    add: [CardType::Land].into(),
                    remove: Default::default(),
                }],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        for type_change in [false, true] {
            let mut objects = core_objects(caster);
            objects.extend([
                object("Urza's Bauble", opponent, Battlefield),
                object(CONTROL, caster, Hand),
                object(MAKE_LAND, opponent, Hand),
            ]);
            objects.extend((0..5).map(|_| object("Island", caster, Battlefield)));
            let name = format!("bounce-live-type-{type_change}-{caster:?}");
            let mut g = fixture(&defs, &name, caster, objects);
            let target = Target::Object(Id(5));
            g.act(staged(
                cast(6, target, [0, 5, 0, 0, 0, 0]),
                (8..13).map(|id| use_mana(id, Mana::Blue)).collect(),
            ));
            g.pair();
            let controlled = g
                .view(caster)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.id == Id(5))
                .unwrap();
            assert_eq!(
                (controlled.owner, controlled.controller),
                (opponent, caster)
            );
            let p = mode_prompt(&g, caster, 2);
            assert_eq!(p.targets, [target]);
            g.act(fund(p.mode_action(2, &[target], [0; 6]).unwrap()));
            if type_change {
                g.pass();
                g.act(cast(7, target, [0; 6]));
                g.pair();
                assert!(
                    g.view(caster).characteristics[&Id(5)]
                        .types
                        .contains(&CardType::Land)
                );
            }
            g.pair();
            assert!(g.view(caster).state.own_hand.is_empty());
            let opposing_hand = g.view(opponent).state.own_hand;
            if type_change {
                assert!(g.view(caster).state.public_objects.contains(&controlled));
                assert!(opposing_hand.iter().all(|o| o.card != "Urza's Bauble"));
            } else {
                let returned = opposing_hand
                    .iter()
                    .find(|o| o.card == "Urza's Bauble")
                    .unwrap();
                assert_ne!(returned.id, Id(5));
                assert_eq!(returned.controller, opponent);
                assert_no_private_id(&g.view(caster), returned.id);
            }
            replay(&g);
        }
    }
}

#[test]
fn prismari_charm_damage_reaches_planeswalkers_and_battles() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Walker fixture".into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost::default(),
            loyalty: 2,
            static_abilities: Default::default(),
        },
    );
    defs.insert(
        "Battle fixture".into(),
        Definition::NonSiegeBattle {
            cost: ManaCost::default(),
            defense: 2,
        },
    );
    defs.set_targeting_restrictions(
        "Ornithopter",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Blue].into(),
        )],
    )
    .unwrap();
    for caster in SEATS {
        let other = caster.opponent();
        let mut objects = core_objects(caster);
        objects.extend([
            object("Walker fixture", caster, Battlefield),
            object("Battle fixture", other, Battlefield),
            object("Ornithopter", other, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            &format!("damage-counters-{caster:?}"),
            caster,
            objects,
        );
        let targets = [Target::Object(Id(5)), Target::Object(Id(6))];
        let p = mode_prompt(&g, caster, 1);
        assert!(targets.iter().all(|target| p.targets.contains(target)));
        assert!(!p.targets.contains(&Target::Object(Id(7))));
        g.reject(
            caster,
            g.0.revision,
            fund(p.mode_action(1, &[Target::Object(Id(7))], [0; 6]).unwrap()),
        );
        g.act(fund(p.mode_action(1, &targets, [0; 6]).unwrap()));
        g.pair();
        let after = g.view(caster);
        for (id, kind) in [(Id(5), CounterKind::Loyalty), (Id(6), CounterKind::Defense)] {
            let permanent = after
                .state
                .public_objects
                .iter()
                .find(|o| o.id == id)
                .unwrap();
            assert_eq!(permanent.counters[&kind], 1);
        }
        assert_eq!(after.state.life, [20; 2]);
        replay(&g);
    }
}

#[test]
fn prismari_charm_copies_keep_mode_and_target_count() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    const TWINCAST: &str = "Twincast";
    defs.insert(
        TWINCAST.into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for caster in SEATS {
        let other = caster.opponent();
        for mode in [0, 1] {
            let mut objects = core_objects(caster);
            objects.extend([
                object("Gilded Drake", other, Battlefield),
                object(TWINCAST, other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Ponder", caster, Library),
                object("Mountain", other, Library),
            ]);
            let mut g = fixture(
                &defs,
                &format!("copy-mode-{mode}-{caster:?}"),
                caster,
                objects,
            );
            let p = mode_prompt(&g, caster, mode);
            let drake = Target::Object(Id(5));
            let targets = if mode == 0 {
                vec![]
            } else {
                vec![Target::Player(caster), drake]
            };
            g.act(fund(p.mode_action(mode, &targets, [0; 6]).unwrap()));
            let original = g.view(caster).stack[0].clone();
            g.pass();
            g.act(staged(
                cast(6, Target::Object(original.object), [0, 2, 0, 0, 0, 0]),
                vec![use_mana(7, Mana::Blue), use_mana(8, Mana::Blue)],
            ));
            g.pair();
            if mode == 1 {
                let Some(Prompt::Resolution(ResolutionPrompt::CopyModalTargets {
                    original: offered,
                    candidates,
                    ..
                })) = g.0.observe(other).unwrap().prompt
                else {
                    panic!("expected a two-target copy prompt");
                };
                assert_eq!(*offered, original);
                assert!(candidates.contains(&Target::Player(other)) && candidates.contains(&drake));
                let choose = |targets| Action::Resolve {
                    choice: ResolutionChoice::CopyModalTargets { targets },
                };
                g.reject(other, g.0.revision, choose(vec![None]));
                g.reject(other, g.0.revision, choose(vec![Some(drake), None]));
                g.reject(
                    other,
                    g.0.revision,
                    choose(vec![Some(Target::Object(Id(2))), None]),
                );
                g.act(choose(vec![Some(Target::Player(other)), None]));
            }
            let stack = g.view(caster).stack;
            assert_eq!(stack.len(), 2);
            assert_eq!(stack[0], original);
            assert_eq!(stack[1].controller, other);
            if mode == 1 {
                assert_eq!(
                    stack[1].kind,
                    SpellKind::ModalDamage {
                        mode,
                        amount: 1,
                        targets: vec![Target::Player(other), drake]
                    }
                );
            } else {
                assert_eq!(stack[1].kind, original.kind);
            }
            for (actor, next) in [(other, Id(10)), (caster, Id(9))] {
                g.pair();
                if mode == 0 {
                    let Some(Prompt::Resolution(ResolutionPrompt::Surveil {
                        actor: choosing,
                        cards,
                        ..
                    })) = g.0.observe(actor).unwrap().prompt
                    else {
                        panic!("expected copied or original surveil");
                    };
                    assert_eq!(choosing, actor);
                    assert_eq!(cards[0].id, next);
                    g.act(Action::Resolve {
                        choice: ResolutionChoice::Surveil {
                            graveyard: vec![],
                            top: vec![next],
                        },
                    });
                }
            }
            let final_view = g.view(caster);
            assert!(final_view.stack.is_empty());
            assert!(!final_view.state.public_objects.iter().any(|o| o.spell_copy));
            assert_eq!(
                final_view
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == CHARM && o.zone == Graveyard)
                    .count(),
                1
            );
            if mode == 1 {
                assert_eq!(final_view.state.life, [19; 2]);
                assert_eq!(final_view.creatures[0].damage, 2);
            } else {
                assert_eq!(final_view.state.own_hand[0].card, "Ponder");
                assert!(
                    g.view(other)
                        .state
                        .own_hand
                        .iter()
                        .any(|o| o.card == "Mountain")
                );
            }
            replay(&g);
        }
    }
}

#[test]
fn prismari_charm_surveils_empty_library_then_attempts_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let name = format!("surveil-empty-library-{caster:?}");
        let mut g = fixture(&defs, &name, caster, core_objects(caster));
        let p = mode_prompt(&g, caster, 0);
        g.act(fund(p.mode_action(0, &[], [0; 6]).unwrap()));
        g.pair();
        let after = g.view(caster);
        assert_eq!(after.progress, Progress::Winner(caster.opponent()));
        assert!(after.resolving.is_none() && after.stack.is_empty());
        replay(&g);
    }
}

#[test]
fn prismari_charm_surveils_on_the_opponents_turn_with_graveyard_replacement() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = core_objects(caster);
        objects.extend([
            object("Dauthi Voidwalker", opponent, Battlefield),
            object("Ponder", caster, Library),
            object("Forest", caster, Library),
        ]);
        let name = format!("surveil-replace-graveyard-{caster:?}");
        let mut g = fixture(&defs, &name, opponent, objects);
        g.pass();
        tap(&mut g, 2, Mana::Blue);
        tap(&mut g, 3, Mana::Red);
        let p = mode_prompt(&g, caster, 0);
        assert!(p.mana_payable);
        g.act(p.mode_action(0, &[], COST).unwrap());
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::Surveil { actor, cards, .. })) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected off-turn surveil");
        };
        assert_eq!(actor, caster);
        assert_eq!(
            cards.iter().map(|card| card.id).collect::<Vec<_>>(),
            [Id(6), Id(7)]
        );
        g.act(Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![Id(6)],
                top: vec![Id(7)],
            },
        });
        let after = g.view(caster);
        let exiled = after
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Ponder")
            .unwrap();
        assert_eq!(exiled.zone, Exile);
        assert_eq!(exiled.counters[&CounterKind::Void], 1);
        assert_eq!(after.state.own_hand[0].card, "Forest");
        replay(&g);
    }
}
