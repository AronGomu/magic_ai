use super::*;
use serde_json::{Value, json};
use std::path::Path;

const BILBO: &str = "Bilbo, Thief in the Night";
const ADVENTURER: &str = "Brazen Borrower";
const ADVENTURE: &str = "Petty Theft";
const VICTIM: &str = "Grizzly Bears";
const HEARSE: &str = "Unlicensed Hearse";
const PYROCLASM: &str = "Pyroclasm";
const CAGE: &str = "Grafdigger's Cage";
const COUNTER: &str = "Counterspell";
const SWORDS: &str = "Swords to Plowshares";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
struct Window {
    name: String,
    card: String,
    land: Option<String>,
    #[serde(default)]
    counter: bool,
    #[serde(default)]
    decline: bool,
    #[serde(default)]
    cage: bool,
    #[serde(default)]
    bilbo_replacement: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    bilbo_zone: Zone,
    mut cards: Vec<SetupObject>,
) -> Fixture<'a> {
    cards.insert(0, object(BILBO, actor, bilbo_zone));
    cards.extend((0..16).map(|n| object("Forest", SEATS[n % 2], Library)));
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        cards,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Bilbo windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn get(g: &Fixture<'_>, viewer: Player, owner: Player, name: &str, zone: Zone) -> Id {
    let view = g.view(viewer);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.owner == owner && o.card == name && o.zone == zone)
        .unwrap_or_else(|| panic!("{name} for {owner:?} missing from {zone:?}"))
        .id
}

fn declare(g: &mut Fixture<'_>, actor: Player, attacker: Id) {
    assert_eq!(g.view(actor).turn.unwrap().step, Step::PrecombatMain);
    g.pair();
    g.pair();
    g.act(Action::DeclareAttackers {
        attackers: vec![attacker],
    });
    assert!(matches!(g.view(actor).stack.as_slice(), [trigger]
        if trigger.controller == actor
            && matches!(&trigger.kind, SpellKind::TriggeredAbility { source, instructions, .. }
                if *source == attacker
                    && instructions == &[Instruction::MayCastArtifactInstantOrSorceryFromGraveyard])));
}

fn offers(g: &Fixture<'_>, actor: Player) -> Vec<GraveyardCastOption> {
    let Some(Prompt::Resolution(ResolutionPrompt::CastFromGraveyard {
        actor: chooser,
        spells,
    })) = g.0.observe(actor).unwrap().prompt
    else {
        panic!("missing graveyard cast offer");
    };
    assert_eq!(chooser, actor);
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    spells
}

fn recast(cast: Option<Action>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CastFromGraveyard {
            cast: cast.map(Box::new),
        },
    }
}

fn funded(action: Action, abilities: Vec<ManaUse>) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities,
    }
}

fn payment(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    abilities: Vec<ManaUse>,
) -> ManaPaymentPrompt {
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities,
    };
    let revision = g.0.revision;
    assert!(
        g.0.query(revision, actor.opponent(), query.clone())
            .is_err()
    );
    let Prompt::ManaPayment(p) = g.0.query(revision, actor, query).unwrap() else {
        panic!("missing mana payment prompt");
    };
    p
}

fn capture(g: &Fixture<'_>, actor: Player, row: &Window) -> Value {
    let view = g.view(actor);
    let position = |view: &View, owner, names: &[&str]| {
        view.state
            .public_objects
            .iter()
            .chain(&view.state.own_hand)
            .find(|o| o.owner == owner && names.contains(&o.card.as_str()))
            .map(|o| format!("{:?}", o.zone))
    };
    let card = position(&view, actor, &[&row.card, ADVENTURE]);
    let target = position(&g.view(actor.opponent()), actor.opponent(), &[VICTIM]);
    let lands = view
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.owner == actor
                && o.zone == Battlefield
                && o.tapped
                && row.land.as_deref() == Some(o.card.as_str())
        })
        .count();
    json!({
        "card_zone": card,
        "bilbo_zone": position(&view, actor, &[BILBO]),
        "target_zone": target,
        "stack": view.stack.len(),
        "tapped_lands": lands,
        "opponent_life": view.state.life[actor.opponent().index()],
        "adventure_permission": !view.adventure_permissions.is_empty(),
    })
}

fn record(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.spell_graveyard_exile, two.spell_graveyard_exile);
        assert_eq!(one.adventure_permissions, two.adventure_permissions);
        for (own, opponent) in [(one, two), (two, one)] {
            assert!(own.state.own_hand.iter().all(|card| {
                card.owner == own.state.actor && !opponent.characteristics.contains_key(&card.id)
            }));
        }
    }
    rules::verify(&record, defs).unwrap();
    let output = |var: &str, value: &Value| {
        if let Some(dir) = std::env::var_os(var) {
            let file = Path::new(&dir).join(format!("{}.json", record.case.name));
            std::fs::write(file, serde_json::to_vec_pretty(value).unwrap()).unwrap();
        }
    };
    output("BILBO_RECORDINGS", &serde_json::to_value(&record).unwrap());
    if let Some(projection) = projection {
        output("BILBO_PROJECTIONS", &projection);
    }
}

#[test]
fn bilbo_authored_windows_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let rows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/bilbo/windows.json")).unwrap();
    for row in rows {
        for actor in SEATS {
            let opponent = actor.opponent();
            let mut objects = vec![object(&row.card, actor, Graveyard)];
            if let Some(land) = &row.land {
                objects.push(object(land, actor, Battlefield));
            }
            if row.counter {
                objects.push(object(COUNTER, opponent, Hand));
                objects.extend(vec![object("Island", opponent, Battlefield); 2]);
            }
            if row.cage {
                objects.push(object(CAGE, opponent, Battlefield));
            }
            if matches!(row.card.as_str(), ADVENTURER | PYROCLASM) {
                objects.push(object(VICTIM, opponent, Battlefield));
            }
            let mut g = fixture(&defs, &row.name, actor, Battlefield, objects);
            let card = get(&g, actor, actor, &row.card, Graveyard);
            let bilbo = Id(1);
            g.reject(
                actor,
                g.0.revision,
                Action::CastSpell {
                    spell: card,
                    payment: [0; 6],
                },
            );
            declare(&mut g, actor, bilbo);
            let mut projection = json!({"declared": capture(&g, actor, &row)});
            g.pair();

            if row.cage {
                assert!(matches!(
                    g.0.observe(actor).unwrap().prompt,
                    Some(Prompt::Priority(_))
                ));
            } else {
                let options = offers(&g, actor);
                assert_eq!(options.len(), 1, "{}", row.name);
                assert_eq!(options[0].card, card);
                let announcement = match &options[0].options {
                    ResolutionCastOptions::Targeted(p) => {
                        let target = if row.card == ADVENTURER {
                            assert_eq!(p.adventure.as_deref(), Some(ADVENTURE));
                            Target::Object(get(&g, actor, opponent, VICTIM, Battlefield))
                        } else {
                            Target::Player(opponent)
                        };
                        assert!(p.targets.contains(&target));
                        Action::Cast {
                            spell: card,
                            target,
                            payment: [0; 6],
                        }
                    }
                    ResolutionCastOptions::Untargeted(_) => Action::CastSpell {
                        spell: card,
                        payment: [0; 6],
                    },
                    ResolutionCastOptions::Creature(_) => Action::CastCreature {
                        spell: card,
                        payment: [0; 6],
                    },
                    option => panic!("unexpected cast form {option:?}"),
                };
                g.reject(actor, g.0.revision, announcement.clone());
                g.reject(opponent, g.0.revision, recast(Some(announcement.clone())));
                if row.decline {
                    g.act(recast(None));
                    g.reject(actor, g.0.revision, recast(Some(announcement)));
                } else {
                    let action = recast(Some(announcement));
                    let mana = if row.land.as_deref() == Some("Mountain") {
                        Mana::Red
                    } else {
                        Mana::Blue
                    };
                    let abilities = row
                        .land
                        .as_ref()
                        .map(|land| {
                            vec![ManaUse {
                                source: get(&g, actor, actor, land, Battlefield),
                                mana,
                            }]
                        })
                        .unwrap_or_default();
                    if abilities.is_empty() {
                        g.bot(&action);
                    } else {
                        let p = payment(&g, actor, &action, abilities.clone());
                        assert_eq!(p.cost.generic, u16::from(row.card == HEARSE));
                        let mut expected = [0; 6];
                        expected[mana.index()] = 1;
                        g.reject(actor, g.0.revision, action.clone());
                        g.act(funded(
                            action.with_mana_allocation(expected).unwrap(),
                            abilities,
                        ));
                    }
                    let stack = g.top(actor);
                    let view = g.view(actor);
                    assert_ne!(card, stack);
                    assert_eq!(view.stack.len(), 1);
                    assert!(!view.state.public_objects.iter().any(|o| o.id == card));
                    assert_eq!(
                        view.spell_graveyard_exile.contains_key(&stack),
                        !matches!(row.card.as_str(), HEARSE | "Ornithopter")
                    );
                    projection["cast"] = capture(&g, actor, &row);
                    if row.counter {
                        g.pass();
                        let counter = get(&g, opponent, opponent, COUNTER, Hand);
                        let mana_uses: Vec<_> = g
                            .view(opponent)
                            .state
                            .public_objects
                            .iter()
                            .filter(|o| o.owner == opponent && o.card == "Island")
                            .map(|o| use_mana(o.id.0, Mana::Blue))
                            .collect();
                        g.act(funded(
                            Action::Cast {
                                spell: counter,
                                target: Target::Object(stack),
                                payment: [0, 2, 0, 0, 0, 0],
                            },
                            mana_uses,
                        ));
                    }
                    g.pair();
                    if row.card == ADVENTURER && !row.counter {
                        let Some(Prompt::Replacement(p)) = g.0.observe(actor).unwrap().prompt
                        else {
                            panic!("expected separate Adventure and Bilbo replacements");
                        };
                        assert_eq!(p.effects.len(), 2);
                        assert_eq!(p.effects[0].id.source, stack);
                        assert_eq!(p.effects[1].id.source, bilbo);
                        g.act(Action::ChooseReplacement {
                            effect: p.effects[usize::from(row.bilbo_replacement)].id,
                        });
                    }
                    let view = g.view(actor);
                    assert!(view.spell_graveyard_exile.is_empty());
                    assert!(view.stack.is_empty());
                    let zone = match row.card.as_str() {
                        HEARSE if row.counter => Graveyard,
                        HEARSE | "Ornithopter" => Battlefield,
                        _ => Exile,
                    };
                    let fresh = get(&g, actor, actor, &row.card, zone);
                    assert_ne!(fresh, stack);
                    assert_eq!(
                        view.adventure_permissions.get(&fresh),
                        (row.card == ADVENTURER && !row.counter && !row.bilbo_replacement)
                            .then_some(&actor)
                    );
                    assert_eq!(
                        view.state.life[opponent.index()],
                        if row.card == BOLT && !row.counter {
                            17
                        } else {
                            20
                        }
                    );
                }
            }
            projection["final"] = capture(&g, actor, &row);
            record(&g, Some(projection));
        }
    }
}

fn reach_main(g: &mut Fixture<'_>, actor: Player, turn: u32) {
    for _ in 0..180 {
        let player = g.game().decision_actor().unwrap();
        let frame = g.0.observe(player).unwrap();
        let time = frame.game.unwrap().turn.unwrap();
        match frame.prompt.unwrap() {
            Prompt::Priority(_)
                if (time.number, time.active, time.step) == (turn, actor, Step::PrecombatMain) =>
            {
                return;
            }
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            prompt => panic!("unexpected decision {prompt:?}"),
        }
    }
    panic!("did not reach turn {turn}");
}

fn untapped_mana(g: &Fixture<'_>, actor: Player, land: &str, mana: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == actor && o.card == land && !o.tapped)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

#[test]
fn bilbo_ordinary_cast_origin_costs_and_bot_graveyard_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut cards = vec![
            object(ADVENTURER, actor, Hand),
            object(VICTIM, opponent, Battlefield),
            object(HEARSE, actor, Graveyard),
        ];
        cards.extend(vec![object("Island", actor, Battlefield); 4]);
        let mut g = fixture(&defs, "ordinary-and-bot", actor, Hand, cards);
        let make_creature = |spell, payment| Action::CastCreature { spell, payment };
        let lands = untapped_mana(&g, actor, "Island", Mana::Blue);
        let cast = make_creature(Id(1), [0, 2, 0, 0, 0, 0]);
        let p = payment(&g, actor, &cast, lands[..2].to_vec());
        assert_eq!(
            p.cost,
            ManaCost {
                generic: 1,
                required: BLUE,
                ..Default::default()
            }
        );
        g.act(funded(cast, lands[..2].to_vec()));
        g.pair();
        let bilbo = get(&g, actor, actor, BILBO, Battlefield);
        let view = g.view(actor);
        let current = &view.characteristics[&bilbo];
        assert_eq!(current.types, [CardType::Creature].into());
        assert_eq!(current.colors, [Color::Blue].into());
        assert_eq!(current.subtypes, ["Halfling".into(), "Rogue".into()].into());
        assert!(defs.is_legendary(BILBO));
        assert!(
            view.creatures
                .iter()
                .any(|c| c.object == bilbo && (c.power, c.toughness) == (2, 2))
        );
        assert_eq!(view.mana_values[&bilbo], 2);

        let from_hand = Action::Cast {
            spell: get(&g, actor, actor, ADVENTURER, Hand),
            target: Target::Object(get(&g, actor, opponent, VICTIM, Battlefield)),
            payment: [0, 2, 0, 0, 0, 0],
        };
        let p = payment(&g, actor, &from_hand, lands[2..].to_vec());
        assert_eq!(
            p.cost,
            ManaCost {
                generic: 1,
                required: BLUE,
                ..Default::default()
            }
        );
        assert_eq!(p.adventure.as_deref(), Some(ADVENTURE));
        g.reject(
            actor,
            g.0.revision,
            funded(
                from_hand.clone().with_mana_allocation(BLUE).unwrap(),
                lands[2..3].to_vec(),
            ),
        );
        g.act(funded(from_hand, lands[2..].to_vec()));
        g.pair();
        let exiled = get(&g, actor, actor, ADVENTURER, Exile);
        reach_main(&mut g, actor, 3);
        let cast = make_creature(exiled, [0, 2, 0, 0, 0, 0]);
        let p = payment(&g, actor, &cast, lands[..2].to_vec());
        assert_eq!(
            p.cost,
            ManaCost {
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            }
        );
        g.act(funded(cast, lands[..2].to_vec()));
        assert_eq!(g.view(actor).mana_values[&g.top(actor)], 3);
        g.pair();

        let hearse = get(&g, actor, actor, HEARSE, Graveyard);
        declare(&mut g, actor, bilbo);
        g.pair();
        g.bot(&funded(
            recast(Some(Action::CastSpell {
                spell: hearse,
                payment: BLUE,
            })),
            lands[2..3].to_vec(),
        ));
        assert_eq!(g.view(actor).stack.len(), 1);
        g.pair();
        get(&g, actor, actor, HEARSE, Battlefield);
        record(&g, None);
    }
}

#[test]
fn bilbo_trigger_survives_source_departure_and_exiles_an_illegal_target_spell() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = fixture(
            &defs,
            "removed-source-illegal-target",
            actor,
            Battlefield,
            vec![
                object(ADVENTURER, actor, Graveyard),
                object("Delver of Secrets", actor, Graveyard),
                object(BOLT, opponent, Graveyard),
                object("Mountain", actor, Graveyard),
                object(VICTIM, opponent, Battlefield),
                object(SWORDS, opponent, Hand),
                object(SWORDS, opponent, Hand),
                object("Plains", opponent, Battlefield),
                object("Plains", opponent, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
            ],
        );
        let cast_swords = |g: &mut Fixture<'_>, target| {
            g.pass();
            let spell = get(g, opponent, opponent, SWORDS, Hand);
            let mana = untapped_mana(g, opponent, "Plains", Mana::White)[0];
            g.act(funded(
                Action::Cast {
                    spell,
                    target: Target::Object(target),
                    payment: [1, 0, 0, 0, 0, 0],
                },
                vec![mana],
            ));
            g.pair();
        };
        declare(&mut g, actor, Id(1));
        cast_swords(&mut g, Id(1));
        get(&g, actor, actor, BILBO, Exile);
        assert_eq!(g.view(actor).stack.len(), 1);
        g.pair();
        let offered = offers(&g, actor);
        let borrower = get(&g, actor, actor, ADVENTURER, Graveyard);
        assert_eq!(
            offered.iter().map(|o| o.card).collect::<Vec<_>>(),
            [borrower]
        );
        let rev = g.0.revision;
        for (owner, card) in [
            (actor, ADVENTURER),
            (actor, "Delver of Secrets"),
            (opponent, BOLT),
            (actor, "Mountain"),
        ] {
            let spell = get(&g, actor, owner, card, Graveyard);
            g.reject(
                actor,
                rev,
                recast(Some(Action::CastCreature {
                    spell,
                    payment: [0; 6],
                })),
            );
        }
        let victim = get(&g, actor, opponent, VICTIM, Battlefield);
        let action = recast(Some(Action::Cast {
            spell: borrower,
            target: Target::Object(victim),
            payment: [0, 2, 0, 0, 0, 0],
        }));
        let lands = untapped_mana(&g, actor, "Island", Mana::Blue);
        let p = payment(&g, actor, &action, lands.clone());
        assert_eq!(p.cost.generic, 1);
        g.reject(
            actor,
            rev,
            funded(
                action.clone().with_mana_allocation(BLUE).unwrap(),
                lands[..1].to_vec(),
            ),
        );
        g.act(funded(action, lands));
        let spell = g.top(actor);
        assert_eq!(g.view(actor).spell_graveyard_exile[&spell].source, Id(1));
        cast_swords(&mut g, victim);
        g.pair();
        get(&g, actor, actor, ADVENTURER, Exile);
        assert!(g.view(actor).adventure_permissions.is_empty());
        assert!(g.view(actor).spell_graveyard_exile.is_empty());
        record(&g, None);
    }
}

#[test]
fn bilbo_discount_follows_cost_increases_and_tier_selection() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let mut g = fixture(
            &defs,
            "tier-additional-cost",
            actor,
            Battlefield,
            vec![
                object("Damping Sphere", actor.opponent(), Battlefield),
                object("Ornithopter", actor, Hand),
                object("Fire Magic", actor, Graveyard),
                object("Mountain", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object(VICTIM, actor.opponent(), Battlefield),
            ],
        );
        let ornithopter = get(&g, actor, actor, "Ornithopter", Hand);
        g.act(Action::CastCreature {
            spell: ornithopter,
            payment: [0; 6],
        });
        g.pair();
        declare(&mut g, actor, Id(1));
        g.pair();
        let offer = offers(&g, actor).pop().unwrap();
        let ResolutionCastOptions::Tiered(p) = offer.options else {
            panic!("Fire Magic needs a tier choice");
        };
        let mode = &p.modes[1];
        assert_eq!(mode.cost.generic, mode.mode.additional_generic);
        assert_eq!(mode.cost.required, RED);
        let action = recast(Some(Action::CastTiered {
            spell: offer.card,
            mode: mode.index,
            payment: [0; 6],
        }));
        let lands = [("Mountain", Mana::Red), ("Island", Mana::Blue)]
            .into_iter()
            .flat_map(|(name, mana)| untapped_mana(&g, actor, name, mana))
            .collect::<Vec<_>>();
        let funding = payment(&g, actor, &action, lands.clone());
        assert_eq!(funding.cost, mode.cost);
        let paid = funding.cost.mana_payment(funding.available).unwrap();
        g.act(funded(action.with_mana_allocation(paid).unwrap(), lands));
        g.pair();
        get(&g, actor, actor, "Fire Magic", Exile);
        get(&g, actor, actor.opponent(), VICTIM, Graveyard);
        record(&g, None);
    }
}

#[test]
fn bilbo_replacement_tracks_only_the_graveyard_cast_stack_identity() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut cards = vec![
            object(BOLT, actor, Graveyard),
            object("Mountain", actor, Battlefield),
            object("Mountain", actor, Battlefield),
            object("Sink into Stupor", opponent, Hand),
        ];
        cards.extend(vec![object("Island", opponent, Battlefield); 3]);
        let mut g = fixture(&defs, "return-to-hand", actor, Battlefield, cards);
        declare(&mut g, actor, Id(1));
        g.pair();
        let bolt = offers(&g, actor)[0].card;
        let cast_bolt = |spell| Action::Cast {
            spell,
            target: Target::Player(opponent),
            payment: RED,
        };
        let sources = untapped_mana(&g, actor, "Mountain", Mana::Red);
        g.act(funded(recast(Some(cast_bolt(bolt))), sources[..1].to_vec()));
        let original = g.top(actor);
        g.pass();
        let sink = get(&g, opponent, opponent, "Sink into Stupor", Hand);
        let blue = untapped_mana(&g, opponent, "Island", Mana::Blue);
        g.act(funded(
            Action::Cast {
                spell: sink,
                target: Target::Object(original),
                payment: [0, 3, 0, 0, 0, 0],
            },
            blue,
        ));
        g.pair();
        let hand = get(&g, actor, actor, BOLT, Hand);
        assert_ne!(hand, original);
        assert!(g.view(actor).spell_graveyard_exile.is_empty());
        g.act(funded(cast_bolt(hand), sources[1..].to_vec()));
        g.pair();
        get(&g, actor, actor, BOLT, Graveyard);
        assert_eq!(g.view(actor).state.life[opponent.index()], 17);
        record(&g, None);
    }
}

#[test]
fn bilbo_graveyard_exile_can_compete_with_dauthi_and_leaves_the_chosen_provenance() {
    use mtg_core::CounterKind;
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        for use_dauthi in [false, true] {
            let opponent = actor.opponent();
            let mut g = fixture(
                &defs,
                &format!("dauthi-replacement-{use_dauthi}"),
                actor,
                Battlefield,
                vec![
                    object(BOLT, actor, Graveyard),
                    object("Dauthi Voidwalker", opponent, Battlefield),
                    object("Mountain", actor, Battlefield),
                ],
            );
            declare(&mut g, actor, Id(1));
            g.pair();
            let spell = offers(&g, actor)[0].card;
            let lands = untapped_mana(&g, actor, "Mountain", Mana::Red);
            g.act(funded(
                recast(Some(Action::Cast {
                    spell,
                    target: Target::Player(opponent),
                    payment: RED,
                })),
                lands,
            ));
            g.pair();
            let Some(Prompt::Replacement(p)) = g.0.observe(actor).unwrap().prompt else {
                panic!("expected the two graveyard replacements");
            };
            assert_eq!(p.effects.len(), 2);
            let selected = p
                .effects
                .iter()
                .find(|effect| effect.id.temporary != use_dauthi)
                .unwrap();
            g.act(Action::ChooseReplacement {
                effect: selected.id,
            });
            let exiled = get(&g, actor, actor, BOLT, Exile);
            let view = g.view(opponent);
            let card = view
                .state
                .public_objects
                .iter()
                .find(|object| object.id == exiled)
                .unwrap();
            assert_eq!(
                card.counters.get(&CounterKind::Void).copied(),
                use_dauthi.then_some(1)
            );
            assert_eq!(view.state.life[opponent.index()], 17);
            record(&g, None);
        }
    }
}
