//! Announce and fund the registered Meltdown in both Session seats.
use super::*;
use serde_json::{Value, json};

const MELTDOWN: &str = "Meltdown";
const SERVO_EXHIBITION: &str = "Servo Exhibition";
const TWINCAST: &str = "Twincast";
const LATTICE: &str = "Mycosynth Lattice";
const INPUT: &str = "fixtures/meltdown/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
struct Window {
    name: String,
    x: u16,
    mountains: u16,
    #[serde(default)]
    servo_exhibition: bool,
    #[serde(default)]
    twincast: bool,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
}

fn mana(color: Mana, amount: u16) -> [u16; 6] {
    let mut pool = [0; 6];
    pool[color.index()] = amount;
    pool
}

fn artifact(generic: u16) -> Definition {
    Definition::Artifact {
        cost: ManaCost {
            generic,
            ..Default::default()
        },
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities: Default::default(),
        ability: None,
    }
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.extend_disjoint(&Definitions::from([
        (
            "Vault of Whispers".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Black],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        ),
        (
            "Goblin Electromancer".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    required: [0, 1, 0, 1, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    // The only relevant cast in this window is a sorcery.
                    static_abilities: [StaticAbility::ModifySpellCost {
                        player: SpellCostPlayer::Controller,
                        change: GenericCostChange::Reduce(1),
                    }]
                    .into(),
                    ..Default::default()
                },
            },
        ),
        (
            "Darksteel Myr".into(),
            Definition::Creature {
                additional_types: [CardType::Artifact].into(),
                cost: ManaCost {
                    generic: 3,
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 0,
                    toughness: 1,
                },
                keywords: [Keyword::Indestructible].into(),
                abilities: Default::default(),
            },
        ),
        ("Basalt Monolith".into(), artifact(3)),
        ("Thran Dynamo".into(), artifact(4)),
        (LATTICE.into(), artifact(6)),
        (
            SERVO_EXHIBITION.into(),
            Definition::Spell {
                cost: ManaCost {
                    required: mana(Mana::White, 1),
                    generic: 1,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::CreateTokens {
                    token: "Servo Token".into(),
                    count: 2,
                }],
            },
        ),
        (
            "Servo Token".into(),
            Definition::TokenCreature {
                additional_types: [CardType::Artifact].into(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: Default::default(),
                subtypes: ["Servo".into()].into(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
        (
            TWINCAST.into(),
            Definition::Instant {
                cost: ManaCost {
                    required: mana(Mana::Blue, 2),
                    ..Default::default()
                },
                effect: Effect::CopyInstantOrSorcery {
                    count: 1,
                    may_choose_new_targets: true,
                },
            },
        ),
    ]))
    .unwrap();
    defs.set_continuous_effects(
        LATTICE,
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Battlefield,
                card_type: None,
                color: None,
                controller: None,
            },
            changes: vec![layers::Change::Types {
                add: [CardType::Artifact].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    defs.set_continuous_effects(
        "Vault of Whispers",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Source,
            changes: vec![layers::Change::Types {
                add: [CardType::Artifact].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    defs
}

fn hand(g: &Fixture<'_>, actor: Player, name: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == name)
        .unwrap()
        .id
}

fn land_uses(g: &Fixture<'_>, actor: Player, name: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == name && o.controller == actor && o.zone == Battlefield && !o.tapped)
        .map(|o| ManaUse { source: o.id, mana })
        .collect()
}

fn announce(spell: Id, x: u16) -> Action {
    Action::CastSpellWithX {
        spell,
        x,
        payment: [0; 6],
    }
}

fn funded(action: Action, payment: [u16; 6], abilities: Vec<ManaUse>) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action.with_mana_allocation(payment).unwrap()),
        abilities,
    }
}

fn preview(g: &Fixture<'_>, actor: Player, action: &Action, uses: &[ManaUse]) -> ManaPaymentPrompt {
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: uses.to_vec(),
    };
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let revision = g.0.revision;
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    let Prompt::ManaPayment(prompt) = g.0.query_for_payment(revision, actor, query, true).unwrap()
    else {
        panic!("expected payment prompt")
    };
    assert_eq!(prompt.actor, actor);
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        before
    );
    prompt
}

fn role_zones(view: &View, caster: Player) -> Value {
    let names = |zone| {
        [caster, caster.opponent()].map(|owner| {
            let mut names: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == zone)
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        })
    };
    json!({ "battlefield": names(Battlefield), "graveyard": names(Graveyard), "exile": names(Exile) })
}

fn replay(g: &Fixture<'_>, name: &str) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    assert_eq!(record, serde_json::from_slice(&bytes).unwrap());
    rules::verify(&record, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    if let Some(dir) = std::env::var_os("MELTDOWN_RECORDINGS") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            bytes,
        )
        .unwrap();
    }
    record
}

fn native_window(defs: &Definitions, window: &Window, a: Player) -> Value {
    let b = a.opponent();
    let name = format!("{}-{a:?}", window.name);
    let mut objects = vec![
        object(MELTDOWN, a, Hand),
        object("Lightning Bolt", b, Hand),
        object("Swamp", a, Library),
        object("Plains", b, Library),
        object("Forest", b, Battlefield),
    ];
    // Keep hidden setup distinct from battlefield and cost sources.
    objects.extend(std::iter::repeat_n(
        object("Mountain", a, Battlefield),
        usize::from(window.mountains),
    ));
    for (owner, cards) in [
        (a, &window.caster_battlefield),
        (b, &window.opponent_battlefield),
    ] {
        objects.extend(cards.iter().map(|card| object(card, owner, Battlefield)));
    }
    if window.servo_exhibition {
        objects.extend([
            object(SERVO_EXHIBITION, a, Hand),
            object("Plains", a, Battlefield),
            object("Plains", a, Battlefield),
        ]);
    }
    if window.twincast {
        objects.extend([
            object(TWINCAST, b, Hand),
            object("Island", b, Battlefield),
            object("Island", b, Battlefield),
        ]);
    }
    let mut g = Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "Meltdown windows v1".into(),
            file: INPUT.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    if window.servo_exhibition {
        let action = Action::CastSpell {
            spell: hand(&g, a, SERVO_EXHIBITION),
            payment: [0; 6],
        };
        let sources = land_uses(&g, a, "Plains", Mana::White);
        g.act(funded(action, mana(Mana::White, 2), sources));
        g.pair();
    }
    let spell = hand(&g, a, MELTDOWN);
    let initial = g.view(a);
    assert_eq!(initial.mana_values[&spell], 1);
    assert_eq!(
        initial.characteristics[&spell].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(initial.characteristics[&spell].colors, [Color::Red].into());
    assert!(!g.view(b).mana_values.contains_key(&spell));
    for viewer in SEATS {
        let other = viewer.opponent();
        let hidden: Vec<_> = g.view(other).state.own_hand.iter().map(|o| o.id).collect();
        assert!(
            hidden
                .iter()
                .all(|id| !g.view(viewer).characteristics.contains_key(id))
        );
    }
    let [ours, theirs] = [a, b].map(|p| g.0.observe_for_payment(p, true).unwrap());
    let Some(Prompt::Priority(priority)) = ours.prompt else {
        panic!("expected priority")
    };
    assert!(priority.untargeted_spells.contains(&spell));
    assert!(!priority.spells.contains(&spell));
    assert!(theirs.prompt.is_none());
    let query = Query::SpellCast(spell);
    let revision = g.0.revision;
    // A guessed opponent hand identity and an absent object give the same error.
    let snapshot = g.game().snapshot().clone();
    for invalid in [hand(&g, b, "Lightning Bolt"), Id(u64::MAX)] {
        assert_eq!(
            g.0.query(revision, a, Query::SpellCast(invalid)),
            Err(Error::IllegalObject.to_string())
        );
        assert_eq!(
            g.0.submit(revision, a, Response::Game(announce(invalid, 0))),
            Err(Error::IllegalObject.to_string())
        );
    }
    assert_eq!(g.game().snapshot(), &snapshot);
    assert_eq!(g.0.revision, revision);
    assert!(
        g.0.query_for_payment(revision, b, query.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision.wrapping_sub(1), a, query.clone(), true)
            .is_err()
    );
    let Prompt::SpellCast(choice) = g.0.query_for_payment(revision, a, query, true).unwrap() else {
        panic!("expected untargeted cast prompt")
    };
    let action = announce(spell, window.x);
    let sources = land_uses(&g, a, "Mountain", Mana::Red);
    let funding = preview(&g, a, &action, &sources);
    assert_eq!(
        choice.x.unwrap().total(&choice.cost, window.x).unwrap(),
        funding.cost
    );
    let payment = mana(Mana::Red, window.mountains);
    assert_eq!(funding.cost.required, mana(Mana::Red, 1));
    assert_eq!(funding.cost.generic + 1, window.mountains);
    assert_eq!(funding.available, payment);
    g.reject(
        a,
        revision,
        Action::CastSpell {
            spell,
            payment: [0; 6],
        },
    );
    g.reject(
        a,
        revision,
        Action::Cast {
            spell,
            target: Target::Player(b),
            payment,
        },
    );
    g.reject(
        a,
        revision,
        funded(
            action.clone(),
            mana(Mana::Red, window.mountains - 1),
            sources.clone(),
        ),
    );
    let cast_action = funded(action, payment, sources);
    g.act(cast_action.clone());
    let cast = g.view(a);
    let [stacked] = cast.stack.as_slice() else {
        panic!("expected one spell")
    };
    assert_ne!(stacked.object, spell);
    let stack_id = stacked.object;
    assert_eq!(stacked.announced_x(), Some(window.x));
    assert_eq!(stacked.controller, a);
    assert_eq!(cast.mana[a.index()], [0; 6]);
    assert_eq!(g.view(b).stack, cast.stack);
    assert_eq!(
        g.view(b).mana_values[&stack_id],
        cast.mana_values[&stack_id]
    );
    assert_eq!(cast.mana_values[&stack_id], 1 + u32::from(window.x));
    let mut projection = json!({
        "cast": {
            "x": stacked.announced_x().unwrap(),
            "targets": 0,
            "mana_value": cast.mana_values[&stack_id],
            "mana_paid": payment.into_iter().sum::<u16>(),
            "zones": role_zones(&cast, a),
        }
    });
    if window.twincast {
        g.pass();
        g.reject(b, g.0.revision, announce(hand(&g, b, TWINCAST), 0));
        let response = Action::Cast {
            spell: hand(&g, b, TWINCAST),
            target: Target::Object(stack_id),
            payment: [0; 6],
        };
        let islands = land_uses(&g, b, "Island", Mana::Blue);
        g.act(funded(response, mana(Mana::Blue, 2), islands));
        g.pair();
        let copy_state = g.view(a);
        let [original, copy] = copy_state.stack.as_slice() else {
            panic!("expected original and copy")
        };
        assert_eq!(original.object, stack_id);
        assert_eq!(copy.controller, b);
        assert_eq!(copy.announced_x(), stacked.announced_x());
        assert_eq!(
            copy_state.mana_values[&copy.object],
            cast.mana_values[&stack_id]
        );
        assert!(
            copy_state
                .state
                .public_objects
                .iter()
                .any(|o| o.id == copy.object && o.spell_copy)
        );
        projection["copy"] = json!({
            "x": copy.announced_x().unwrap(), "targets": 0,
            "mana_value": copy_state.mana_values[&copy.object], "controller": "Opponent",
        });
        g.pair();
        let after_copy = g.view(a);
        assert_eq!(after_copy.stack, vec![stacked.clone()]);
        assert_eq!(
            after_copy.mana_values[&stack_id],
            cast.mana_values[&stack_id]
        );
        assert!(!after_copy.mana_values.contains_key(&copy.object));
        projection["after_copy"] = role_zones(&after_copy, a);
    }
    g.pair();
    let final_view = g.view(a);
    let other_view = g.view(b);
    assert_eq!(
        other_view.state.public_objects,
        final_view.state.public_objects
    );
    assert!(final_view.stack.is_empty() && final_view.resolving.is_none());
    let resolved = final_view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == MELTDOWN && o.zone == Graveyard)
        .unwrap();
    assert_ne!(resolved.id, stack_id);
    assert_eq!(final_view.mana_values[&resolved.id], 1);
    assert!(
        !final_view
            .state
            .public_objects
            .iter()
            .any(|o| o.token || o.spell_copy)
    );
    for o in cast
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield)
    {
        let present = final_view
            .state
            .public_objects
            .iter()
            .any(|after| after.id == o.id);
        let destructible = cast.characteristics[&o.id]
            .types
            .contains(&CardType::Artifact)
            && cast.mana_values[&o.id] <= u32::from(window.x)
            && !cast.characteristics[&o.id]
                .abilities
                .contains("Indestructible");
        assert_eq!(present, !destructible, "{}", o.card);
        if destructible && !o.token {
            let destination = if window.name == "simultaneous" {
                Exile
            } else {
                Graveyard
            };
            assert!(
                final_view
                    .state
                    .public_objects
                    .iter()
                    .any(|after| after.card == o.card
                        && after.owner == o.owner
                        && after.zone == destination)
            );
        }
    }
    projection["final"] = role_zones(&final_view, a);
    let mut forged = replay(&g, &name);
    let decision = forged
        .case
        .decisions
        .iter_mut()
        .find(|d| d.action == cast_action)
        .unwrap();
    let Action::PayWithManaAbilities { action, .. } = &mut decision.action else {
        unreachable!()
    };
    let Action::CastSpellWithX { x, .. } = action.as_mut() else {
        unreachable!()
    };
    *x += 1;
    assert!(rules::verify(&forged, defs).is_err());
    projection
}

#[test]
fn printed_meltdown_stages_resolves_and_replays_native_windows_in_both_seats() {
    let defs = definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/meltdown/windows.json")).unwrap();
    for a in SEATS {
        for window in &windows {
            let projection = native_window(&defs, window, a);
            if let Some(dir) = std::env::var_os("MELTDOWN_PROJECTIONS") {
                std::fs::write(
                    std::path::PathBuf::from(dir).join(format!("{}-{a:?}.json", window.name)),
                    serde_json::to_vec(&projection).unwrap(),
                )
                .unwrap();
            }
        }
    }
}

fn permanent(g: &Fixture<'_>, name: &str) -> Id {
    g.view(SEATS[0])
        .state
        .public_objects
        .into_iter()
        .find(|o| o.card == name && o.zone == Battlefield)
        .unwrap()
        .id
}

fn stage_meltdown(g: &mut Fixture<'_>, a: Player, x: u16) {
    let action = announce(hand(g, a, MELTDOWN), x);
    let sources = land_uses(g, a, "Mountain", Mana::Red);
    let p = preview(g, a, &action, &sources);
    g.act(funded(
        action,
        p.cost.mana_payment(p.available).unwrap(),
        sources,
    ));
}

#[test]
fn meltdown_uses_artifact_type_and_copied_mana_value_after_responses() {
    const COPY: &str = "Copy creature";
    const ADD: &str = "Add artifact type";
    const REMOVE: &str = "Remove artifact type";
    let mut defs = definitions();
    let change = |add, remove| Definition::Instant {
        cost: Default::default(),
        effect: Effect::ChangeCharacteristics {
            target_type: None,
            changes: vec![layers::Change::Types { add, remove }],
            duration: continuous::Duration::UntilCleanup,
        },
    };
    defs.insert(
        ADD.into(),
        change([CardType::Artifact].into(), Default::default()),
    );
    defs.insert(
        REMOVE.into(),
        change(Default::default(), [CardType::Artifact].into()),
    );
    defs.insert(
        COPY.into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                generic: 3,
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: [Keyword::Flash].into(),
            abilities: CreatureAbilities {
                enter_triggers: vec![EntryTrigger::Targeted(Effect::CopyPermanentToSource {
                    template_type: Some(CardType::Artifact),
                })],
                ..Default::default()
            },
        },
    );

    for a in SEATS {
        let b = a.opponent();
        let name = format!("meltdown-changed-characteristics-{a:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            a,
            [20; 2],
            vec![
                object(MELTDOWN, a, Hand),
                object(MELTDOWN, a, Hand),
                object("Mountain", a, Battlefield),
                object("Forest", b, Battlefield),
                object("Tormod's Crypt", b, Battlefield),
                object("Ornithopter", b, Battlefield),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object(ADD, b, Hand),
                object(REMOVE, b, Hand),
                object(COPY, b, Hand),
            ],
        );
        let land = permanent(&g, "Forest");
        let crypt = permanent(&g, "Tormod's Crypt");
        let thopter = permanent(&g, "Ornithopter");
        stage_meltdown(&mut g, a, 0);
        let second = hand(&g, a, MELTDOWN);
        assert_eq!(
            g.game().spell_cast_prompt_for_payment(a, second, true),
            Err(Error::Timing)
        );
        g.reject(a, g.0.revision, announce(second, 0));
        for (spell, target) in [(ADD, land), (REMOVE, crypt)] {
            g.pass();
            g.act(Action::Cast {
                spell: hand(&g, b, spell),
                target: Target::Object(target),
                payment: [0; 6],
            });
            g.pair();
        }
        g.pass();
        let copy_cast = Action::CastCreature {
            spell: hand(&g, b, COPY),
            payment: [0; 6],
        };
        let islands = land_uses(&g, b, "Island", Mana::Blue);
        g.act(funded(copy_cast, mana(Mana::Blue, 3), islands));
        g.pair();
        let copy = permanent(&g, COPY);
        assert_eq!(g.view(a).mana_values[&copy], 3);
        let trigger = g
            .game()
            .trigger_target_prompt(b)
            .unwrap()
            .unwrap()
            .ability
            .object;
        g.act(Action::ChooseTriggerTarget {
            ability: trigger,
            target: Some(Target::Object(thopter)),
        });
        g.pair();

        for viewer in SEATS {
            let view = g.view(viewer);
            assert!(
                view.characteristics[&land]
                    .types
                    .contains(&CardType::Artifact)
            );
            assert!(
                !view.characteristics[&crypt]
                    .types
                    .contains(&CardType::Artifact)
            );
            assert!(
                view.characteristics[&copy]
                    .types
                    .contains(&CardType::Artifact)
            );
            assert_eq!(view.mana_values[&copy], 0);
        }
        g.pair();
        let end = g.view(a);
        assert_eq!(permanent(&g, "Tormod's Crypt"), crypt);
        for (card, old) in [("Forest", land), ("Ornithopter", thopter), (COPY, copy)] {
            let fresh = end
                .state
                .public_objects
                .iter()
                .find(|o| o.card == card && o.owner == b && o.zone == Graveyard)
                .unwrap();
            assert_ne!(fresh.id, old);
            assert!(fresh.permanent_copy.is_none());
        }
        replay(&g, &name);
    }
}

#[test]
fn meltdown_bot_funds_a_useful_x_from_partial_mana_in_both_seats() {
    let defs = definitions();
    for a in SEATS {
        let name = format!("meltdown-bot-{a:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            a,
            [20; 2],
            vec![
                object(MELTDOWN, a, Hand),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Torpor Orb", a.opponent(), Battlefield),
            ],
        );
        let first = land_uses(&g, a, "Mountain", Mana::Red)[0];
        g.act(Action::TapLand {
            source: first.source,
            mana: first.mana,
        });
        let sources = land_uses(&g, a, "Mountain", Mana::Red);
        let expected = funded(
            announce(hand(&g, a, MELTDOWN), 2),
            mana(Mana::Red, 3),
            sources,
        );
        g.bot(&expected);
        assert_eq!(g.view(a).stack[0].announced_x(), Some(2));
        g.pair();
        assert!(
            g.view(a)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Torpor Orb" && o.zone == Graveyard)
        );
        replay(&g, &name);
    }
}

#[test]
fn meltdown_keeps_a_tax_locked_while_funding_sacrifices_its_source() {
    const TAX: &str = "Sacrificed taxing artifact";
    let mut defs = definitions();
    defs.insert(
        TAX.into(),
        Definition::Artifact {
            cost: ManaCost {
                generic: 1,
                ..Default::default()
            },
            mana_ability: Some(ManaAbility {
                choices: vec![Mana::Red],
                amount: 5,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 0,
            }),
            enter_triggers: vec![],
            static_abilities: [StaticAbility::IncreaseNoncreatureSpellCost(1)].into(),
            ability: None,
        },
    );
    for a in SEATS {
        let name = format!("meltdown-locked-cost-{a:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            a,
            [20; 2],
            vec![
                object(MELTDOWN, a, Hand),
                object(TAX, a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Up the Beanstalk", a, Battlefield),
                object("Plains", a, Library),
                object("Thran Dynamo", a.opponent(), Battlefield),
            ],
        );
        let tax = permanent(&g, TAX);
        let action = announce(hand(&g, a, MELTDOWN), 4);
        let mut sources = vec![ManaUse {
            source: tax,
            mana: Mana::Red,
        }];
        sources.extend(land_uses(&g, a, "Mountain", Mana::Red));
        let cost = preview(&g, a, &action, &sources).cost;
        assert_eq!(cost.generic, 5);
        assert_eq!(cost.required, mana(Mana::Red, 1));
        g.reject(
            a,
            g.0.revision,
            funded(action.clone(), mana(Mana::Red, 5), sources.clone()),
        );
        g.act(funded(action, mana(Mana::Red, 6), sources));
        let view = g.view(a);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id != tax && o.card == TAX && o.zone == Graveyard)
        );
        let [spell, trigger] = view.stack.as_slice() else {
            panic!("expected cast and mana-value trigger")
        };
        assert_eq!(view.mana_values[&spell.object], 5);
        assert!(trigger.kind.is_ability());
        g.pair();
        assert_eq!(g.view(a).stack[0].announced_x(), Some(4));
        assert!(g.view(a).state.own_hand.iter().any(|o| o.card == "Plains"));
        g.pair();
        assert!(
            g.view(a)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Thran Dynamo" && o.zone == Graveyard)
        );
        replay(&g, &name);
    }
}

#[test]
fn casting_a_meltdown_card_copy_for_free_forces_x_zero_and_keeps_additional_mana() {
    const OFFER: &str = "Copy and cast from graveyard";
    const TAX: &str = "Spell tax";
    let mut defs = definitions();
    defs.insert(
        OFFER.into(),
        Definition::Instant {
            cost: Default::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    defs.insert(
        TAX.into(),
        Definition::Artifact {
            cost: Default::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: [StaticAbility::IncreaseNoncreatureSpellCost(1)].into(),
            ability: None,
        },
    );
    let nested = |action| Action::Resolve {
        choice: ResolutionChoice::CastCardCopy {
            cast: Some(Box::new(action)),
        },
    };
    for a in SEATS {
        let name = format!("meltdown-free-card-copy-{a:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            a,
            [20; 2],
            vec![
                object(OFFER, a, Hand),
                object(MELTDOWN, a, Graveyard),
                object(TAX, a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Torpor Orb", a.opponent(), Battlefield),
            ],
        );
        let original = Id(2);
        let source = land_uses(&g, a, "Mountain", Mana::Red)[0];
        g.act(funded(
            Action::Cast {
                spell: hand(&g, a, OFFER),
                target: Target::Object(original),
                payment: [0; 6],
            },
            mana(Mana::Red, 1),
            vec![source],
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(offer))) =
            g.0.observe(a).unwrap().prompt
        else {
            panic!("expected card copy cast")
        };
        let Some(CardCopyOptions::Untargeted(prompt)) = offer.options else {
            panic!("expected untargeted copy cast")
        };
        assert_eq!(prompt.x.unwrap().maximum, 0);
        assert_eq!(prompt.cost.generic, 1);
        assert_eq!(prompt.cost.required, [0; 6]);
        assert_ne!(offer.copy, original);
        let sources = land_uses(&g, a, "Mountain", Mana::Red);
        g.reject(
            a,
            g.0.revision,
            funded(
                nested(announce(offer.copy, 1)),
                mana(Mana::Red, 1),
                sources.clone(),
            ),
        );
        g.reject(a, g.0.revision, nested(announce(original, 0)));
        let action = nested(announce(offer.copy, 0));
        let locked = preview(&g, a, &action, &sources);
        assert_eq!(locked.cost, prompt.cost);
        g.act(funded(action, mana(Mana::Red, 1), sources));
        let stack = g.view(a).stack;
        assert_eq!(stack[0].announced_x(), Some(0));
        assert_eq!(stack[0].cost_choice, Some(CastCostChoice::WithoutManaCost));
        g.pair();
        assert_eq!(permanent(&g, "Torpor Orb"), Id(6));
        assert!(
            g.view(a)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == original && o.zone == Graveyard)
        );
        assert!(!g.view(a).state.public_objects.iter().any(|o| o.card_copy));
        replay(&g, &name);
    }
}
