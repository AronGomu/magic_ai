//! Gift announcements and resolution through the ordinary Session boundary.
use super::*;
use mtg_core::{
    PublicObject,
    game::{continuous, layers},
};
use serde_json::json;
use std::path::Path;

const MAW: &str = "Into the Flood Maw";
const FISH: &str = "Fish Token";
const BEARS: &str = "Grizzly Bears";
const CRYPT: &str = "Tormod's Crypt";
const WARDEN: &str = "Essence Warden";
const COUNTER: &str = "Counterspell";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    target: String,
    gift: bool,
    response: Option<String>,
}

fn permanent(view: &View, card: &str, controller: Player) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == card && o.zone == Battlefield && o.controller == controller)
        .unwrap()
        .id
}

fn fish(view: &View) -> Vec<&PublicObject> {
    view.state
        .public_objects
        .iter()
        .filter(|o| o.card == FISH)
        .collect()
}

fn gift(spell: Id, recipient: Player, target: Id, mana: [u16; 6]) -> Action {
    Action::CastWithGift {
        spell,
        recipient,
        target: Target::Object(target),
        payment: CastPayment::Mana(mana),
    }
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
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
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for viewer in SEATS {
            let own = &checkpoint.observations[viewer.index()];
            let other = &checkpoint.observations[viewer.opponent().index()];
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    export("FLOOD_MAW_RECORDINGS", &recording.case.name, &bytes);
}

#[test]
fn paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/into-the-flood-maw/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, caster, window);
        }
    }
}

fn run_window(defs: &Definitions, caster: Player, w: &Window) {
    let opponent = caster.opponent();
    let name = format!("{}-{caster:?}", w.name);
    let mut objects = vec![
        object(MAW, caster, Hand),
        object("Island", caster, Battlefield),
        object(&w.target, opponent, Battlefield),
        object("Island", opponent, Battlefield),
        object("Craw Wurm", caster, Battlefield),
        object("Grafdigger's Cage", caster, Battlefield),
        object("Ponder", opponent, Hand),
    ];
    if w.target != CRYPT {
        objects.push(object(CRYPT, opponent, Battlefield));
    }
    let response_sources = match w.response.as_deref() {
        Some(BOLT) => {
            objects.extend([
                object(BOLT, opponent, Hand),
                object("Mountain", opponent, Battlefield),
            ]);
            vec![use_mana(objects.len() as u64, Mana::Red)]
        }
        Some(COUNTER) => {
            objects.extend([
                object(COUNTER, opponent, Hand),
                object("Island", opponent, Battlefield),
            ]);
            vec![
                use_mana(4, Mana::Blue),
                use_mana(objects.len() as u64, Mana::Blue),
            ]
        }
        None => vec![],
        _ => unreachable!(),
    };
    let mut g = Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Into the Flood Maw windows v1".into(),
            file: "fixtures/into-the-flood-maw/windows.json".into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let spell = Id(1);
    let target = Id(3);
    let cast_prompt = g.query_cast(caster, spell);
    assert_eq!(cast_prompt.cost.required, BLUE);
    assert!(!cast_prompt.mana_payable);
    let promise = cast_prompt.gift.unwrap();
    assert_eq!(promise.recipient, opponent);
    assert_eq!(promise.tapped_token, FISH);
    let expected_ordinary = if w.target == CRYPT {
        vec![]
    } else {
        vec![Target::Object(target)]
    };
    assert_eq!(cast_prompt.targets, expected_ordinary);
    let expected_gift = if w.target == CRYPT {
        vec![Target::Object(target)]
    } else {
        vec![Target::Object(target), Target::Object(Id(8))]
    };
    assert_eq!(promise.targets, expected_gift);
    let Some(Prompt::Priority(priority)) = g.0.observe_for_payment(caster, true).unwrap().prompt
    else {
        panic!("expected staged priority");
    };
    assert!(priority.spells.contains(&spell));

    let announced = if w.gift {
        gift(spell, opponent, target, BLUE)
    } else {
        cast(spell.0, Target::Object(target), BLUE)
    };
    let revision = g.0.revision;
    let source = use_mana(2, Mana::Blue);
    let funding = Query::ManaPayment {
        action: Box::new(announced.clone()),
        abilities: vec![source],
    };
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let Prompt::ManaPayment(paid) =
        g.0.query_for_payment(revision, caster, funding.clone(), true)
            .unwrap()
    else {
        panic!("expected payment");
    };
    assert_eq!(paid.cost.required, BLUE);
    assert_eq!(paid.available, BLUE);
    assert!(
        g.0.query_for_payment(revision, opponent, funding.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision + 1, caster, funding, true)
            .is_err()
    );
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);

    let valid = staged(announced.clone(), vec![source]);
    g.reject(opponent, revision, valid.clone());
    g.reject(caster, revision + 1, valid.clone());
    g.reject(caster, revision, announced);
    g.reject(
        caster,
        revision,
        staged(gift(spell, caster, target, BLUE), vec![source]),
    );
    for illegal in [Id(4), Id(5), Id(6), Id(7)] {
        g.reject(
            caster,
            revision,
            staged(gift(spell, opponent, illegal, BLUE), vec![source]),
        );
    }
    let artifact = permanent(&g.view(caster), CRYPT, opponent);
    g.reject(
        caster,
        revision,
        staged(cast(spell.0, Target::Object(artifact), BLUE), vec![source]),
    );
    g.act(valid);
    let view = g.view(caster);
    let stack = view.stack.last().unwrap();
    assert_eq!(stack.controller, caster);
    let (actual_target, recipient) = match &stack.kind {
        SpellKind::Targeted {
            target,
            effect:
                Effect::ReturnOpponentNonlandPermanentWithGift {
                    recipient,
                    tapped_token,
                },
        } if tapped_token == FISH => (*target, Some(*recipient)),
        SpellKind::Targeted {
            target,
            effect: Effect::ReturnOpponentCreature,
        } => (*target, None),
        _ => panic!("unexpected cast"),
    };
    assert_eq!(actual_target, Target::Object(target));
    assert_eq!(recipient, w.gift.then_some(opponent));
    assert_eq!(view.mana_values[&stack.object], 1);
    let paid_mana =
        paid.available.iter().sum::<u16>() - view.mana[caster.index()].iter().sum::<u16>();
    assert_eq!(paid_mana, 1);
    assert!(
        view.state
            .public_objects
            .iter()
            .find(|o| o.id == Id(2))
            .unwrap()
            .tapped
    );
    assert_eq!(view.mana[caster.index()], ZERO);
    assert!(fish(&view).is_empty());
    assert_eq!(permanent(&view, &w.target, opponent), target);
    let cast_info = json!({
        "target": w.target,
        "gift_recipient": recipient.map(|_| "opponent"),
        "fish_count": fish(&view).len(),
        "caster_island_tapped": true,
        "mana_paid": paid_mana,
    });

    if let Some(response) = w.response.as_deref() {
        g.pass();
        let response_id = g
            .view(opponent)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == response)
            .unwrap()
            .id;
        let action = if response == BOLT {
            cast(response_id.0, Target::Object(target), RED)
        } else {
            cast(
                response_id.0,
                Target::Object(stack.object),
                [0, 2, 0, 0, 0, 0],
            )
        };
        g.act(staged(action, response_sources));
        g.pair();
        let view = g.view(caster);
        assert_eq!(view.stack.len(), usize::from(response != COUNTER));
        assert!(fish(&view).is_empty());
    }
    if w.response.as_deref() != Some(COUNTER) {
        g.pair();
    }
    let creates_fish = w.gift && w.response.is_none();
    let view = g.view(caster);
    if w.target == WARDEN {
        assert_eq!(view.stack.len(), 1);
        assert!(view.stack[0].kind.is_triggered_ability());
        assert_eq!(view.state.life, [20, 20]);
        assert_eq!(fish(&view).len(), 1);
        assert!(fish(&view)[0].tapped);
        assert!(
            g.view(opponent)
                .state
                .own_hand
                .iter()
                .any(|o| o.card == WARDEN)
        );
        g.pair();
    }
    let final_view = g.view(caster);
    assert!(final_view.stack.is_empty());
    assert_eq!(fish(&final_view).len(), usize::from(creates_fish));
    let target_stays = final_view
        .state
        .public_objects
        .iter()
        .any(|o| o.id == target && o.zone == Battlefield);
    let returned = g
        .view(opponent)
        .state
        .own_hand
        .into_iter()
        .find(|o| o.card == w.target);
    assert_eq!(target_stays, w.response.as_deref() == Some(COUNTER));
    assert_eq!(returned.is_some(), w.response.is_none());
    if let Some(o) = &returned {
        assert_ne!(o.id, target);
        assert_no_private_id(&final_view, o.id);
    }
    assert_eq!(
        final_view.state.life[opponent.index()],
        if w.target == WARDEN { 21 } else { 20 }
    );
    let tokens: Vec<_> = fish(&final_view)
        .into_iter()
        .map(|o| {
            let characteristics = &final_view.characteristics[&o.id];
            assert_eq!(o.zone, Battlefield);
            assert!(o.token && o.tapped);
            assert_eq!((o.controller, o.owner), (opponent, opponent));
            assert_eq!(characteristics.colors, [Color::Blue].into());
            assert_eq!(characteristics.types, [CardType::Creature].into());
            assert_eq!(characteristics.subtypes, ["Fish".into()].into());
            assert_eq!(characteristics.stats, Some((1, 1)));
            json!({
                "name": characteristics.name, "owner": "opponent", "controller": "opponent",
                "tapped": o.tapped, "token": o.token,
                "colors": characteristics.colors, "types": characteristics.types,
                "subtypes": characteristics.subtypes, "stats": characteristics.stats,
            })
        })
        .collect();
    let graveyard = |owner| {
        let mut cards: Vec<_> = final_view
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == owner && o.zone == Graveyard)
            .map(|o| &o.card)
            .collect();
        cards.sort();
        cards
    };
    let projection = json!({
        "cast": cast_info,
        "final": {
            "target_on_battlefield": target_stays,
            "target_in_owner_hand": returned.is_some(),
            "fish": tokens,
            "life": ([caster, opponent].map(|p| final_view.state.life[p.index()])),
            "graveyard": ([caster, opponent].map(graveyard)),
            "stack_size": final_view.stack.len(),
        },
    });
    export(
        "FLOOD_MAW_PROJECTIONS",
        &name,
        &serde_json::to_vec(&projection).unwrap(),
    );
    replay(&g);
}

#[test]
fn both_bot_seats_choose_the_gift_only_when_needed_and_fund_it() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        for (card, promise) in [(BEARS, false), (CRYPT, true)] {
            let mut g = Fixture::new(
                &defs,
                &format!("flood-maw-bot-{caster:?}-{promise}"),
                caster,
                [20; 2],
                vec![
                    object(MAW, caster, Hand),
                    object("Island", caster, Battlefield),
                    object(card, opponent, Battlefield),
                ],
            );
            let action = if promise {
                gift(Id(1), opponent, Id(3), BLUE)
            } else {
                cast(1, Target::Object(Id(3)), BLUE)
            };
            g.bot(&staged(action, vec![use_mana(2, Mana::Blue)]));
            g.pair();
            assert_eq!(fish(&g.view(caster)).len(), usize::from(promise));
            assert_eq!(g.view(opponent).state.own_hand[0].card, card);
            replay(&g);
        }
    }
}

#[test]
fn creature_lands_are_only_eligible_without_gift_and_gift_checks_current_types() {
    const ANIMATE: &str = "Animate land fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        ANIMATE.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: None,
                changes: vec![
                    layers::Change::AddTypesAndSubtypes {
                        types: [CardType::Creature, CardType::Land].into(),
                        subtypes: Default::default(),
                    },
                    layers::Change::BaseStats(2, 2),
                ],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("flood-maw-current-types-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object(MAW, caster, Hand),
                object(MAW, caster, Hand),
                object("Island", caster, Battlefield),
                object(CRYPT, opponent, Battlefield),
                object(ANIMATE, opponent, Hand),
                object("Island", caster, Battlefield),
            ],
        );
        g.act(staged(
            gift(Id(1), opponent, Id(4), BLUE),
            vec![use_mana(3, Mana::Blue)],
        ));
        g.pass();
        g.act(cast(5, Target::Object(Id(4)), ZERO));
        g.pair();
        // The artifact is still the same object, but now a creature land.
        let prompt = g.query_cast(caster, Id(2));
        assert_eq!(prompt.targets, [Target::Object(Id(4))]);
        assert!(prompt.gift.unwrap().targets.is_empty());
        g.pair();
        assert!(fish(&g.view(caster)).is_empty());
        assert_eq!(permanent(&g.view(caster), CRYPT, opponent), Id(4));
        g.act(staged(
            cast(2, Target::Object(Id(4)), BLUE),
            vec![use_mana(6, Mana::Blue)],
        ));
        g.pair();
        assert_eq!(g.view(opponent).state.own_hand[0].card, CRYPT);
        replay(&g);
    }
}

#[test]
fn spell_copy_inherits_the_promise_and_retargets_for_its_own_controller() {
    const COPY: &str = "Copy spell fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        COPY.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("flood-maw-copy-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object(MAW, caster, Hand),
                object("Island", caster, Battlefield),
                object(CRYPT, opponent, Battlefield),
                object(COPY, opponent, Hand),
                object(CRYPT, caster, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.act(staged(
            gift(Id(1), opponent, Id(3), BLUE),
            vec![use_mana(2, Mana::Blue)],
        ));
        let original = g.top(caster);
        g.pass();
        g.act(cast(4, Target::Object(original), ZERO));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget { targets, .. })) =
            g.0.observe(opponent).unwrap().prompt
        else {
            panic!("expected a new target decision");
        };
        assert_eq!(targets, [Target::Object(Id(5))]);
        let retarget = |target| Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(target)),
            },
        };
        g.reject(opponent, g.0.revision, retarget(Id(3)));
        g.act(retarget(Id(5)));
        let copy = g.top(opponent);
        assert_ne!(copy, original);
        g.pair();
        let view = g.view(opponent);
        assert_eq!(fish(&view).len(), 1);
        assert!(
            fish(&view)
                .iter()
                .all(|o| o.owner == opponent && o.controller == opponent && o.tapped)
        );
        assert_eq!(g.view(caster).state.own_hand[0].card, CRYPT);
        assert!(!view.characteristics.contains_key(&copy));
        g.pair();
        assert_eq!(fish(&g.view(opponent)).len(), 2);
        assert_eq!(g.view(opponent).state.own_hand[0].card, CRYPT);
        replay(&g);
    }
}

#[test]
fn promised_token_uses_recipient_replacements_before_bounce_and_ceases_in_hand() {
    const DOUBLE: &str = "Double tokens fixture";
    const ADD: &str = "Add a token fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, replacement) in [
        (DOUBLE, TokenCreationReplacement::Double),
        (ADD, TokenCreationReplacement::Add { count: 1 }),
    ] {
        defs.insert(
            name.into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: [StaticAbility::ReplaceTokenCreation {
                    controller: EntryController::You,
                    replacement,
                }]
                .into(),
            },
        );
    }
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("flood-maw-replacement-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object(MAW, caster, Hand),
                object(MAW, caster, Hand),
                object("Island", caster, Battlefield),
                object("Island", caster, Battlefield),
                object(DOUBLE, opponent, Battlefield),
                object(ADD, opponent, Battlefield),
            ],
        );
        g.act(staged(
            gift(Id(1), opponent, Id(5), BLUE),
            vec![use_mana(3, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::Replacement(p)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("expected token replacement choice");
        };
        assert_eq!(p.actor, opponent);
        assert_eq!(
            p.event,
            ReplacementEvent::TokenCreation {
                token_creation: FISH.into(),
                count: 1
            }
        );
        assert_eq!(permanent(&g.view(caster), DOUBLE, opponent), Id(5));
        assert!(fish(&g.view(opponent)).is_empty());
        let choose = Action::ChooseReplacement {
            effect: p.effects.iter().find(|e| e.id.source == Id(5)).unwrap().id,
        };
        g.reject(caster, g.0.revision, choose.clone());
        g.act(choose);
        let view = g.view(opponent);
        let tokens = fish(&view);
        assert_eq!(tokens.len(), 3);
        assert!(
            tokens
                .iter()
                .all(|o| o.owner == opponent && o.controller == opponent && o.tapped)
        );
        assert_eq!(view.state.own_hand[0].card, DOUBLE);
        g.act(staged(
            cast(2, Target::Object(tokens[0].id), BLUE),
            vec![use_mana(4, Mana::Blue)],
        ));
        g.pair();
        assert_eq!(fish(&g.view(caster)).len(), 2);
        assert_eq!(g.view(opponent).state.own_hand.len(), 1);
        replay(&g);
    }
}

#[test]
fn gift_target_uses_control_and_returns_the_card_to_its_owner() {
    const STEAL: &str = "Gain artifact control fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        STEAL.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::GainControlOfPermanent {
                types: [CardType::Artifact].into(),
                untap: false,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        for steal_back in [false, true] {
            let mut g = Fixture::new(
                &defs,
                &format!("flood-maw-control-{caster:?}-{steal_back}"),
                opponent,
                [20; 2],
                vec![
                    object(MAW, caster, Hand),
                    object("Island", caster, Battlefield),
                    object(CRYPT, caster, Battlefield),
                    object(STEAL, opponent, Hand),
                    object(STEAL, caster, Hand),
                ],
            );
            g.act(cast(4, Target::Object(Id(3)), ZERO));
            g.pair();
            assert_eq!(permanent(&g.view(caster), CRYPT, opponent), Id(3));
            g.pass();
            g.act(staged(
                gift(Id(1), opponent, Id(3), BLUE),
                vec![use_mana(2, Mana::Blue)],
            ));
            if steal_back {
                g.act(cast(5, Target::Object(Id(3)), ZERO));
                g.pair();
                assert_eq!(permanent(&g.view(caster), CRYPT, caster), Id(3));
            }
            g.pair();
            assert_eq!(fish(&g.view(opponent)).len(), usize::from(!steal_back));
            assert_eq!(
                g.view(caster)
                    .state
                    .own_hand
                    .iter()
                    .any(|o| o.card == CRYPT),
                !steal_back
            );
            assert!(g.view(opponent).state.own_hand.is_empty());
            replay(&g);
        }
    }
}

#[test]
fn a_card_copy_makes_a_fresh_gift_choice_when_cast_for_free() {
    const COPY_CARD: &str = "Cast a card copy fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        COPY_CARD.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("flood-maw-card-copy-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object(COPY_CARD, caster, Hand),
                object(MAW, opponent, Graveyard),
                object(CRYPT, opponent, Battlefield),
            ],
        );
        g.act(cast(1, Target::Object(Id(2)), ZERO));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(p))) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected a card copy cast window");
        };
        let Some(CardCopyOptions::Targeted(prompt)) = p.options else {
            panic!("expected Gift cast choices");
        };
        assert!(prompt.cost.is_zero() && prompt.targets.is_empty());
        assert_eq!(prompt.gift.unwrap().targets, [Target::Object(Id(3))]);
        g.act(Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(gift(p.copy, opponent, Id(3), ZERO))),
            },
        });
        g.pair();
        assert_eq!(fish(&g.view(opponent)).len(), 1);
        assert_eq!(g.view(opponent).state.own_hand[0].card, CRYPT);
        assert_eq!(public(&g.view(opponent), MAW, Graveyard), 1);
        replay(&g);
    }
}

#[test]
fn gifted_fish_is_a_token_definition_and_excluded_from_deck_lists() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs[FISH].is_token());
    assert!(!defs.can_name_card(FISH));
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    config.setup.decks[0].main.insert(FISH.into(), 1);
    assert!(
        matches!(Session::development(config, &defs, [Control::Human; 2]), Err(error) if error == "Fish Token: no supported game definition")
    );
}
