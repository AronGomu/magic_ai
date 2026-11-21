//! Submerge windows through the ordinary human and bot Session boundary.
use super::*;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

const CARD: &str = "Submerge";
const WINDOWS: &str = "fixtures/submerge/windows.json";
const WURM: &str = "Craw Wurm";
const BEARS: &str = "Grizzly Bears";
const INVOKE: &str = "Invoke the Winds";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const SUBMERGE: u64 = 1;
const WURM_ID: Id = Id(5);
const BEARS_ID: Id = Id(6);
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const FIVE_BLUE: [u16; 6] = [0, 5, 0, 0, 0, 0];

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Payment {
    Ordinary,
    Alternative,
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
    target: String,
    #[serde(default)]
    off_turn: bool,
    #[serde(default)]
    bolt_response: bool,
    #[serde(default)]
    gain_control: bool,
}

fn waived(target: Id) -> Action {
    alternative(SUBMERGE, target, AlternativePayment::WithoutManaCost)
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: String,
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
            revision: "C03 Submerge windows v1".into(),
            file: file!().into(),
            method: name,
            license: "project".into(),
        },
    )
}

fn base_objects(caster: Player) -> Vec<SetupObject> {
    let opponent = caster.opponent();
    vec![
        object(CARD, caster, Hand),
        object(BOLT, opponent, Hand),
        object("Swamp", caster, Library),
        object("Plains", opponent, Library),
        object(WURM, caster, Battlefield),
        object(BEARS, opponent, Battlefield),
    ]
}

fn funding(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let snapshot = g.game().snapshot().clone();
    let Prompt::ManaPayment(payment) =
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
        panic!("expected funding");
    };
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        before
    );
    assert_eq!(g.game().snapshot(), &snapshot);
    payment
}

fn export(variable: &str, name: &str, content: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), content).unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let serialized = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&serialized).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(record, decoded);
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    assert!(record.case.random_outcomes.is_empty());
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        for viewer in SEATS {
            let own = &checkpoint.observations[viewer.index()];
            let opponent = &checkpoint.observations[viewer.opponent().index()];
            assert_eq!(own.state.public_objects, opponent.state.public_objects);
            assert!(
                own.state
                    .public_objects
                    .iter()
                    .all(|o| !matches!(o.zone, Hand | Library))
            );
            for hidden in &opponent.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    export("SUBMERGE_RECORDINGS", &record.case.name, &serialized);
    record
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let sorted = |player, zone| {
        let mut names: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|object| {
                object.zone == zone
                    && if zone == Battlefield {
                        object.controller == player
                            && view.characteristics[&object.id]
                                .types
                                .contains(&CardType::Creature)
                    } else {
                        object.owner == player
                    }
            })
            .map(|object| object.card.as_str())
            .collect();
        names.sort_unstable();
        names
    };
    json!({
        "creatures": seats.map(|p| sorted(p, Battlefield)),
        "graveyard": seats.map(|p| sorted(p, Graveyard)),
        "library_sizes": seats.map(|p| view.state.library_sizes[p.index()]),
        "life": seats.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len(),
    })
}

fn draw_tops(g: &mut Fixture<'_>, caster: Player) -> [(Id, String); 2] {
    let old_hands = SEATS.map(|p| {
        g.view(p)
            .state
            .own_hand
            .into_iter()
            .map(|o| o.id)
            .collect::<BTreeSet<_>>()
    });
    let mut drawn = [None, None];
    for _ in 0..60 {
        for player in SEATS {
            let i = player.index();
            if drawn[i].is_none()
                && let Some(card) = g
                    .view(player)
                    .state
                    .own_hand
                    .into_iter()
                    .find(|o| !old_hands[i].contains(&o.id))
            {
                assert_eq!(card.owner, player);
                assert_no_private_id(&g.view(player.opponent()), card.id);
                drawn[i] = Some((card.id, card.card));
            }
        }
        if drawn.iter().all(Option::is_some) {
            let [one, two] = drawn.map(Option::unwrap);
            return if caster == Player::One {
                [one, two]
            } else {
                [two, one]
            };
        }
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            prompt => panic!("unexpected decision before draws: {prompt:?}"),
        }
    }
    panic!("both players should draw from their library in their next draw step");
}

fn run_window(defs: &Definitions, window: &Window, caster: Player) {
    let opponent = caster.opponent();
    let active = if window.off_turn { opponent } else { caster };
    let name = format!("{}-{caster:?}", window.name);
    let mut objects = base_objects(caster);
    for (player, lands) in [
        (caster, &window.caster_lands),
        (opponent, &window.opponent_lands),
    ] {
        objects.extend(lands.iter().map(|land| object(land, player, Battlefield)));
    }
    if window.gain_control {
        objects.push(object(INVOKE, caster, Hand));
    }
    let mut g = fixture(defs, name.clone(), active, objects);
    let blue_uses: Vec<_> = g
        .view(caster)
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == caster && o.card == "Island")
        .map(|o| use_mana(o.id.0, Mana::Blue))
        .collect();
    if window.gain_control {
        let invoke = g
            .view(caster)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == INVOKE)
            .unwrap()
            .id;
        g.act(staged(
            cast(invoke.0, Target::Object(BEARS_ID), FIVE_BLUE),
            blue_uses.clone(),
        ));
        g.pair();
        let view = g.view(caster);
        assert_eq!(view.characteristics[&BEARS_ID].controller, caster);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == BEARS_ID && o.owner == opponent)
        );
    }
    if window.off_turn {
        g.pass();
    }
    let spell = Id(SUBMERGE);
    let target = if window.target == WURM {
        WURM_ID
    } else {
        BEARS_ID
    };
    let prompt = g.query_cast(caster, spell);
    let view = g.view(caster);
    assert_eq!(
        view.characteristics[&spell].types,
        [CardType::Instant].into()
    );
    assert_eq!(view.characteristics[&spell].colors, [Color::Blue].into());
    assert_eq!(view.mana_values[&spell], 5);
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 4,
            required: BLUE,
            ..Default::default()
        }
    );
    assert_eq!(
        prompt.alternative,
        window
            .alternative
            .then_some(AlternativePrompt::WithoutManaCost)
    );
    assert_eq!(
        prompt.targets,
        [Target::Object(WURM_ID), Target::Object(BEARS_ID)]
    );
    let mut targets: Vec<_> = prompt
        .targets
        .iter()
        .map(|t| {
            let Target::Object(id) = t else {
                panic!("noncreature target")
            };
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == *id)
                .unwrap()
                .card
                .as_str()
        })
        .collect();
    targets.sort_unstable();
    let mut projection = json!({ "initial": {
        "mana_value": view.mana_values[&spell],
        "alternative": prompt.alternative.is_some(),
        "targets": targets,
    }});
    let rev = g.0.revision;
    assert!(
        g.game()
            .priority_prompt_for_payment(caster, true)
            .unwrap()
            .spells
            .contains(&spell)
    );
    assert_eq!(
        g.game()
            .priority_prompt(caster)
            .unwrap()
            .spells
            .contains(&spell),
        window.alternative
    );
    if !window.alternative {
        assert!(g.game().cast_prompt(caster, spell).is_err());
        g.reject(caster, rev, waived(target));
    }

    if window.payment == Payment::Blocked {
        g.reject(caster, rev, cast(SUBMERGE, Target::Object(target), [0; 6]));
        let sources = g.game().priority_prompt(caster).unwrap().mana_sources;
        let source = sources[0];
        g.reject(
            caster,
            rev,
            staged(
                cast(SUBMERGE, Target::Object(target), BLUE),
                vec![use_mana(
                    source.0,
                    g.game().mana_prompt(caster, source).unwrap().choices[0],
                )],
            ),
        );
        assert!(g.view(caster).state.own_hand.iter().any(|o| o.id == spell));
    } else {
        g.reject(caster, rev + 1, waived(target));
        g.reject(opponent, rev, waived(target));
        g.reject(
            caster,
            rev,
            cast(SUBMERGE, Target::Object(Id(4)), FIVE_BLUE),
        );
        let (action, available) = if window.payment == Payment::Ordinary {
            let announcement = cast(SUBMERGE, Target::Object(target), [0; 6]);
            let before = funding(&g, caster, &announcement, &[]);
            assert_eq!(before.cost, prompt.cost);
            assert_eq!(before.available, [0; 6]);
            let funded = funding(&g, caster, &announcement, &blue_uses);
            assert_eq!(funded.cost, prompt.cost);
            assert_eq!(funded.available, FIVE_BLUE);
            let short = cast(SUBMERGE, Target::Object(target), [0, 4, 0, 0, 0, 0]);
            g.reject(caster, rev, staged(short, blue_uses.clone()));
            (
                staged(
                    announcement.with_mana_allocation(FIVE_BLUE).unwrap(),
                    blue_uses,
                ),
                funded.available,
            )
        } else {
            let action = waived(target);
            let permitted = funding(&g, caster, &action, &[]);
            assert!(permitted.cost.is_zero());
            (action, permitted.available)
        };
        g.act(action);
        let cast_view = g.view(caster);
        let [stacked] = cast_view.stack.as_slice() else {
            panic!("expected Submerge on stack")
        };
        assert_ne!(stacked.object, spell);
        assert_eq!(stacked.controller, caster);
        assert_eq!(
            stacked.kind,
            SpellKind::Targeted {
                target: Target::Object(target),
                effect: Effect::PutCreatureOnLibraryTop
            }
        );
        assert_eq!(
            stacked.cost_choice,
            (window.payment == Payment::Alternative).then_some(CastCostChoice::Alternative {
                payment: AlternativePayment::WithoutManaCost,
                life_paid: 0
            })
        );
        let spent: u16 = available
            .into_iter()
            .zip(cast_view.mana[caster.index()])
            .map(|(before, after)| before - after)
            .sum();
        projection["cast"] = json!({
            "target": window.target,
            "target_controller": if cast_view.characteristics[&target].controller == caster { "caster" } else { "opponent" },
            "mana_value": cast_view.mana_values[&stacked.object],
            "mana_paid": spent,
            "alternative": stacked.cost_choice.is_some(),
            "stack_size": cast_view.stack.len(),
        });
        if window.bolt_response {
            g.pass();
            let mountain = g
                .view(opponent)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.controller == opponent && o.card == "Mountain")
                .unwrap()
                .id;
            g.act(staged(
                cast(2, Target::Object(target), RED),
                vec![use_mana(mountain.0, Mana::Red)],
            ));
            assert_eq!(g.view(caster).stack.len(), 2);
            g.pair();
            assert_eq!(g.view(caster).stack, cast_view.stack);
            assert_eq!(public(&g.view(caster), BEARS, Graveyard), 1);
            projection["after_response"] = board(&g, caster);
        }
        g.pair();
        assert!(g.view(caster).stack.is_empty());
        assert_eq!(public(&g.view(caster), CARD, Graveyard), 1);
        for viewer in SEATS {
            assert_no_private_id(&g.view(viewer), target);
        }
    }
    projection["final"] = board(&g, caster);
    let tops = draw_tops(&mut g, caster);
    let expected_tops = if window.bolt_response || window.payment == Payment::Blocked {
        ["Swamp", "Plains"]
    } else if target == WURM_ID {
        [WURM, "Plains"]
    } else {
        ["Swamp", BEARS]
    };
    assert_eq!(
        tops.each_ref().map(|(id, name)| {
            assert_ne!(*id, target);
            name.as_str()
        }),
        expected_tops
    );
    projection["library_top"] = json!(tops.each_ref().map(|(_, name)| name));
    export(
        "SUBMERGE_PROJECTIONS",
        &name,
        &serde_json::to_vec(&projection).unwrap(),
    );
    let record = replay(&g);
    if window.payment == Payment::Alternative {
        let mut tampered = record.clone();
        let cast = tampered
            .case
            .decisions
            .iter_mut()
            .find(|d| d.action == waived(target))
            .unwrap();
        cast.action = super::cast(SUBMERGE, Target::Object(target), [0; 6]);
        assert!(rules::verify(&tampered, defs).is_err());
    }
}

#[test]
fn printed_cast_target_and_owner_windows_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/submerge/windows.json")).unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, window, caster);
        }
    }
}

#[test]
fn payment_lock_keeps_waiver_when_the_qualifying_island_funds_a_tax_and_leaves() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Sacrifice land fixture".into(),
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
        "Sacrifice land fixture",
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![Change::Subtypes {
                add: ["Island".into()].into(),
                remove: BTreeSet::new(),
            }],
        }],
    )
    .unwrap();
    defs.insert(
        "Tax fixture".into(),
        Definition::Enchantment {
            static_abilities: [StaticAbility::ModifySpellCost {
                player: SpellCostPlayer::Any,
                change: GenericCostChange::Increase(1),
            }]
            .into(),
            cost: ManaCost::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = base_objects(caster);
        objects.extend([
            object("Sacrifice land fixture", caster, Battlefield),
            object("Taiga", opponent, Battlefield),
            object("Tax fixture", opponent, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            format!("tax-funding-removes-island-{caster:?}"),
            caster,
            objects,
        );
        assert_eq!(
            g.query_cast(caster, Id(SUBMERGE)).alternative,
            Some(AlternativePrompt::WithoutManaCost)
        );
        let announcement = waived(BEARS_ID);
        let abilities = vec![use_mana(7, Mana::Colorless)];
        let p = funding(&g, caster, &announcement, &abilities);
        assert_eq!(
            p.cost,
            ManaCost {
                generic: 1,
                ..Default::default()
            }
        );
        assert_eq!(p.available, [0, 0, 0, 0, 0, 1]);
        g.reject(caster, g.0.revision, announcement.clone());
        g.act(staged(
            announcement.with_mana_allocation(p.available).unwrap(),
            abilities,
        ));
        assert_eq!(
            public(&g.view(caster), "Sacrifice land fixture", Graveyard),
            1
        );
        g.pair();
        assert_eq!(draw_tops(&mut g, caster)[1].1, BEARS);
        replay(&g);
    }
}

#[test]
fn bot_casts_off_turn_with_a_tapped_island_and_token_leaves_no_library_entry() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = base_objects(caster);
        objects[5] = object("Monk Token", opponent, Battlefield);
        objects.extend([
            object("Island", caster, Battlefield),
            object("Forest", opponent, Battlefield),
        ]);
        let mut g = fixture(
            &defs,
            format!("bot-tapped-island-token-{caster:?}"),
            opponent,
            objects,
        );
        g.pass();
        tap(&mut g, 7, Mana::Blue);
        g.bot(&waived(BEARS_ID));
        assert_eq!(g.view(caster).mana[caster.index()], BLUE);
        g.pair();
        assert_eq!(g.view(caster).state.library_sizes, [1, 1]);
        assert_eq!(public(&g.view(caster), "Monk Token", Battlefield), 0);
        assert_eq!(
            draw_tops(&mut g, caster).map(|(_, name)| name),
            ["Swamp", "Plains"]
        );
        replay(&g);
    }
}
