//! Ordinary Session casting, attacks, and linked exile across both seats.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};

const FORAGER: &str = "Ethereal Forager";
const SINK: &str = "Sink into Stupor";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    graveyard: Vec<String>,
    delve: Vec<String>,
    #[serde(rename = "return")]
    returned: Option<String>,
    #[serde(default)]
    torpor_orb: bool,
    #[serde(default)]
    remove_source: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    mut objects: Vec<SetupObject>,
    islands: usize,
) -> Fixture<'a> {
    objects.insert(0, object(FORAGER, actor, Hand));
    objects.extend((0..islands).map(|_| object("Island", actor, Battlefield)));
    objects.extend(
        SEATS
            .into_iter()
            .flat_map(|seat| vec![object("Swamp", seat, Library); 8]),
    );
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Ethereal Forager windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, viewer: Player, owner: Player, card: &str, zone: Zone) -> Id {
    let view = g.view(viewer);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.owner == owner && o.zone == zone && o.card == card)
        .unwrap_or_else(|| panic!("{card} for {owner:?} missing from {zone:?}"))
        .id
}

fn untapped(g: &Fixture<'_>, actor: Player, land: &str, color: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == actor && o.card == land && o.zone == Battlefield && !o.tapped)
        .map(|o| ManaUse {
            source: o.id,
            mana: color,
        })
        .collect()
}

fn blue(n: u16) -> [u16; 6] {
    [0, n, 0, 0, 0, 0]
}

fn funded(action: &Action, delves: Vec<Id>, mana: u16, sources: &[ManaUse]) -> Action {
    staged(
        action
            .clone()
            .with_delve_exiles(delves)
            .unwrap()
            .with_mana_allocation(blue(mana))
            .unwrap(),
        sources.iter().take(usize::from(mana)).copied().collect(),
    )
}

fn cast_forager(g: &mut Fixture<'_>, actor: Player, names: &[&str]) -> Id {
    let spell = find(g, actor, actor, FORAGER, Hand);
    let cost = 6 - u16::try_from(names.len()).unwrap();
    let announcement = Action::CastCreature {
        spell,
        payment: [0; 6],
    };
    let delves = names
        .iter()
        .map(|name| find(g, actor, actor, name, Graveyard))
        .collect();
    let sources = untapped(g, actor, "Island", Mana::Blue);
    g.act(funded(&announcement, delves, cost, &sources));
    g.top(actor)
}

fn reach(g: &mut Fixture<'_>, number: u32, step: Step) {
    for _ in 0..128 {
        let actor = g.game().decision_actor().unwrap();
        let turn = g.view(actor).turn.unwrap();
        if (turn.number, turn.step) == (number, step) {
            return;
        }
        let action = match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => Action::Pass,
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                Action::DeclareAttackers { attackers: vec![] }
            }
            Some(Prompt::Turn(TurnPrompt::Blockers(_))) => {
                Action::DeclareBlockers { blocks: vec![] }
            }
            _ => {
                crate::choose_decision(
                    g.game(),
                    &mut GeneralistPolicy::new(g.0.definitions),
                    &mut WorkBudget { remaining: 10_000 },
                )
                .unwrap()
                .action
            }
        };
        g.act(action);
    }
    panic!("failed to reach turn {number} {step:?}");
}

fn attack(g: &mut Fixture<'_>, source: Id) {
    g.act(Action::DeclareAttackers {
        attackers: vec![source],
    });
    let actor = g.game().decision_actor().unwrap();
    let view = g.view(actor);
    assert!(matches!(view.stack.as_slice(), [ability]
    if ability.controller == actor && matches!(&ability.kind, SpellKind::TriggeredAbility {
        source: attacker, source_card, instructions,
    } if *attacker == source && source_card == FORAGER && matches!(
        instructions.as_slice(),
        [Instruction::MayReturnLinkedInstantOrSorcery { link: Some(link) }] if link.source == source
    ))));
}

fn offer(g: &Fixture<'_>, actor: Player) -> Vec<PublicObject> {
    let prompt = g.0.observe(actor).unwrap().prompt;
    if let Some(Prompt::Resolution(ResolutionPrompt::ReturnLinkedCardToHand {
        actor: chooser,
        cards,
    })) = prompt
    {
        assert_eq!(chooser, actor);
        assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
        assert!(g.game().resolution_prompt(actor.opponent()).is_err());
        assert!(!cards.is_empty());
        return cards;
    }
    assert!(g.game().resolution_prompt(actor).unwrap().is_none());
    vec![]
}

fn returns(card: Option<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::ReturnLinkedCardToHand { card },
    }
}

fn linked(g: &Fixture<'_>, viewer: Player, source: Id) -> Vec<PublicObject> {
    g.view(viewer)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.zone == Exile && o.exiled_with == Some(ExileLink { source, copy: None }))
        .collect()
}

fn zones(g: &Fixture<'_>, actor: Player) -> Value {
    let view = g.view(actor);
    let names = |zone| {
        [actor, actor.opponent()].map(|owner| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| &o.card)
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({"graveyard": names(Graveyard), "exile": names(Exile)})
}

fn replay(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &own.state.own_hand {
                assert_eq!(hidden.owner, own.state.actor);
                assert!(!other.characteristics.contains_key(&hidden.id));
                assert!(!other.mana_values.contains_key(&hidden.id));
            }
        }
    }
    let save = |dir: &str, value: &Value| {
        if let Some(dir) = std::env::var_os(dir) {
            let file = std::path::Path::new(&dir).join(format!("{}.json", record.case.name));
            std::fs::write(file, serde_json::to_vec_pretty(value).unwrap()).unwrap();
        }
    };
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    rules::verify(&record, defs).unwrap();
    save(
        "FORAGER_RECORDINGS",
        &serde_json::to_value(&record).unwrap(),
    );
    if let Some(projection) = projection {
        save("FORAGER_PROJECTIONS", &projection);
    }
    let mut edited = record;
    if let Some(card) = edited
        .case
        .decisions
        .iter_mut()
        .find_map(|d| match &mut d.action {
            Action::Resolve {
                choice: ResolutionChoice::ReturnLinkedCardToHand { card },
            } => Some(card),
            _ => None,
        })
    {
        *card = Some(Id(u64::MAX));
        assert!(rules::verify(&edited, defs).is_err());
    }
}

#[test]
fn ethereal_forager_authored_windows_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let rows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/ethereal-forager/windows.json"
    ))
    .unwrap();
    for row in rows {
        for actor in SEATS {
            let opponent = actor.opponent();
            let mut objects = vec![
                object("Ponder", actor, Exile),
                object("Brainstorm", opponent, Exile),
                object("Ponder", opponent, Graveyard),
                object("Grizzly Bears", opponent, Hand),
            ];
            objects.extend(
                row.graveyard
                    .iter()
                    .map(|name| object(name, actor, Graveyard)),
            );
            if row.torpor_orb {
                objects.push(object("Torpor Orb", opponent, Battlefield));
            }
            if row.remove_source {
                objects.extend([
                    object(BOLT, opponent, Hand),
                    object("Mountain", opponent, Battlefield),
                ]);
            }
            let mana = 6 - u16::try_from(row.delve.len()).unwrap();
            let mut g = fixture(&defs, &row.name, actor, objects, usize::from(mana));
            let spell = find(&g, actor, actor, FORAGER, Hand);
            let unrelated = find(&g, actor, actor, "Ponder", Exile);
            let wrong_graveyard = find(&g, actor, opponent, "Ponder", Graveyard);
            let Prompt::CreatureCast(printed) =
                g.0.query(g.0.revision, actor, Query::CreatureCast(spell))
                    .unwrap()
            else {
                panic!("Forager missing from ordinary cast query");
            };
            assert_eq!(printed.cost.generic, 4);
            assert_eq!(printed.cost.required, blue(2));
            let announcement = Action::CastCreature {
                spell,
                payment: [0; 6],
            };
            let islands = untapped(&g, actor, "Island", Mana::Blue);
            let query = Query::ManaPayment {
                action: Box::new(announcement.clone()),
                abilities: islands.clone(),
            };
            let snapshot = g.game().snapshot().clone();
            let revision = g.0.revision;
            assert!(g.0.query(revision, opponent, query.clone()).is_err());
            assert!(g.0.query(revision + 1, actor, query.clone()).is_err());
            let Prompt::ManaPayment(payment) = g.0.query(revision, actor, query).unwrap() else {
                panic!("expected delve and mana payment");
            };
            assert_eq!(payment.available, blue(mana));
            assert_eq!(g.game().snapshot(), &snapshot);
            let delve = payment.delve.unwrap();
            assert_eq!(delve.candidates.len(), row.graveyard.len());
            let chosen: Vec<_> = row
                .delve
                .iter()
                .map(|name| {
                    delve
                        .candidates
                        .iter()
                        .find(|card| card.card == *name)
                        .unwrap()
                        .object
                })
                .collect();
            assert_eq!(
                delve
                    .remaining_cost(&payment.cost, &chosen)
                    .unwrap()
                    .mana_payment(blue(mana)),
                Some(blue(mana))
            );
            for invalid in [
                vec![unrelated],
                vec![wrong_graveyard],
                vec![Id(u64::MAX)],
                vec![delve.candidates[0].object; 2],
                vec![delve.candidates[0].object; 5],
            ] {
                g.reject(
                    actor,
                    revision,
                    funded(&announcement, invalid, mana, &islands),
                );
            }
            g.reject(
                actor,
                revision,
                funded(&announcement, chosen.clone(), 1, &islands),
            );
            g.act(funded(&announcement, chosen.clone(), mana, &islands));
            let view = g.view(actor);
            let stack = view.stack.last().unwrap();
            assert_ne!(stack.object, spell);
            assert_eq!(view.mana[actor.index()], [0; 6]);
            let exiled = match &stack.cost_choice {
                Some(CastCostChoice::Delve {
                    exiled,
                    without_mana_cost: false,
                }) => exiled.clone(),
                None if chosen.is_empty() => vec![],
                _ => panic!("invalid shared delve cost choice"),
            };
            for (&old, &new) in chosen.iter().zip(&exiled) {
                assert_ne!(old, new);
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|o| o.id == new && o.zone == Exile && o.exiled_with.is_none())
                );
            }
            let mut trace = json!({"cast": {
                "zones": zones(&g, actor),
                "mana_spent": view.state.public_objects.iter()
                    .filter(|o| o.card == "Island" && o.controller == actor && o.tapped).count(),
                "mana_value": view.mana_values[&stack.object],
            }});
            g.pair();
            let entered = find(&g, actor, actor, FORAGER, Battlefield);
            assert_ne!(entered, stack.object);
            let view = g.view(actor);
            let stats = view.creatures.iter().find(|c| c.object == entered).unwrap();
            let current = &view.characteristics[&entered];
            assert_eq!(
                current.subtypes,
                ["Elemental".into(), "Whale".into()].into()
            );
            assert_eq!(current.colors, [Color::Blue].into());
            assert_eq!(current.types, [CardType::Creature].into());
            assert_eq!(view.mana_values[&entered], 6);
            assert_eq!(
                linked(&g, actor, entered)
                    .iter()
                    .map(|o| o.id)
                    .collect::<Vec<_>>(),
                exiled
            );
            trace["entry"] = json!({
                "size": [stats.power, stats.toughness],
                "flying": current.abilities.contains("Flying"),
            });
            reach(&mut g, 1, Step::DeclareAttackers);
            g.reject(
                actor,
                g.0.revision,
                Action::DeclareAttackers {
                    attackers: vec![entered],
                },
            );
            reach(&mut g, 3, Step::DeclareAttackers);
            attack(&mut g, entered);
            trace["attack_triggers"] = json!(g.view(actor).stack.len());
            if row.remove_source {
                g.pass();
                let bolt = find(&g, opponent, opponent, BOLT, Hand);
                g.act(staged(
                    cast(bolt.0, Target::Object(entered), RED),
                    untapped(&g, opponent, "Mountain", Mana::Red),
                ));
                g.pair();
                assert_ne!(find(&g, actor, actor, FORAGER, Graveyard), entered);
                assert_eq!(g.view(actor).stack.len(), 1);
            }
            g.pair();
            let cards = offer(&g, actor);
            let mut offered: Vec<_> = cards.iter().map(|o| o.card.as_str()).collect();
            offered.sort_unstable();
            let mut expected: Vec<_> = row
                .delve
                .iter()
                .map(String::as_str)
                .filter(|name| matches!(*name, "Lightning Bolt" | "Ponder"))
                .collect();
            expected.sort_unstable();
            assert_eq!(offered, expected);
            trace["offered"] = json!(offered);
            if !cards.is_empty() {
                let revision = g.0.revision;
                for id in [unrelated, wrong_graveyard, entered, Id(u64::MAX)] {
                    g.reject(actor, revision, returns(Some(id)));
                }
                for land in linked(&g, actor, entered)
                    .into_iter()
                    .filter(|o| matches!(o.card.as_str(), "Forest" | "Mountain"))
                {
                    g.reject(actor, revision, returns(Some(land.id)));
                }
                g.reject(opponent, revision, returns(None));
                g.reject(actor, revision - 1, returns(None));
                g.reject(actor, revision, Action::Pass);
                let chosen = row
                    .returned
                    .as_deref()
                    .map(|name| cards.iter().find(|o| o.card == name).unwrap());
                let choice = returns(chosen.map(|card| card.id));
                if row.name == "return-instant" {
                    g.bot(&choice);
                } else {
                    g.act(choice);
                }
                if let Some(card) = chosen {
                    let in_hand = find(&g, actor, actor, &card.card, Hand);
                    assert_ne!(in_hand, card.id);
                    assert!(
                        g.view(opponent)
                            .state
                            .public_objects
                            .iter()
                            .all(|o| o.id != in_hand)
                    );
                    assert!(linked(&g, actor, entered).iter().all(|o| o.id != card.id));
                }
            }
            let view = g.view(actor);
            assert!(view.stack.is_empty());
            trace["final"] = json!({
                "zones": zones(&g, actor),
                "forager_zone": if row.remove_source { "Graveyard" } else { "Battlefield" },
                "returned": view.state.own_hand.iter().filter(|o| row.delve.contains(&o.card))
                    .map(|o| o.card.as_str()).collect::<Vec<_>>(),
            });
            replay(&g, Some(trace));
        }
    }
}

#[test]
fn ethereal_forager_bounced_after_declaration_and_recast_has_fresh_links() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "bounce-and-recast",
            actor,
            vec![
                object(BOLT, actor, Graveyard),
                object("Ponder", actor, Graveyard),
                object(SINK, actor, Graveyard),
                object("Brazen Borrower", actor, Graveyard),
                object(SINK, other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
            ],
            6,
        );
        cast_forager(&mut g, actor, &[BOLT, "Ponder"]);
        g.pair();
        let first = find(&g, actor, actor, FORAGER, Battlefield);
        reach(&mut g, 3, Step::DeclareAttackers);
        attack(&mut g, first);
        g.pass();
        let answer = find(&g, other, other, SINK, Hand);
        g.act(staged(
            cast(answer.0, Target::Object(first), blue(3)),
            untapped(&g, other, "Island", Mana::Blue),
        ));
        g.pair();
        assert_ne!(first, find(&g, actor, actor, FORAGER, Hand));
        g.pair();
        let old = offer(&g, actor);
        assert_eq!(
            old.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
            [BOLT, "Ponder"]
        );
        g.act(returns(None));
        reach(&mut g, 3, Step::PostcombatMain);
        cast_forager(&mut g, actor, &[SINK, "Brazen Borrower"]);
        g.pair();
        let fresh = find(&g, actor, actor, FORAGER, Battlefield);
        assert_ne!(fresh, first);
        assert_eq!(linked(&g, actor, first).len(), 2);
        assert_eq!(linked(&g, actor, fresh).len(), 2);
        reach(&mut g, 5, Step::DeclareAttackers);
        attack(&mut g, fresh);
        g.pair();
        let cards = offer(&g, actor);
        assert_eq!(
            cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
            [SINK]
        );
        for invalid in old
            .iter()
            .chain(linked(&g, actor, fresh).iter().filter(|o| o.card != SINK))
        {
            g.reject(actor, g.0.revision, returns(Some(invalid.id)));
        }
        g.act(returns(Some(cards[0].id)));
        find(&g, actor, actor, SINK, Hand);
        replay(&g, None);
    }
}

#[test]
fn ethereal_forager_control_change_keeps_owner_and_bot_may_decline() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut objects = vec![
            object(BOLT, actor, Graveyard),
            object("Ponder", actor, Graveyard),
        ];
        objects.push(object("Invoke the Winds", other, Hand));
        objects.extend((0..5).map(|_| object("Island", other, Battlefield)));
        let mut g = fixture(&defs, "control-change", actor, objects, 4);
        cast_forager(&mut g, actor, &[BOLT, "Ponder"]);
        g.pair();
        let source = find(&g, actor, actor, FORAGER, Battlefield);
        reach(&mut g, 2, Step::PrecombatMain);
        let take = find(&g, other, other, "Invoke the Winds", Hand);
        g.act(staged(
            cast(take.0, Target::Object(source), blue(5)),
            untapped(&g, other, "Island", Mana::Blue),
        ));
        g.pair();
        assert_eq!(find(&g, other, actor, FORAGER, Battlefield), source);
        reach(&mut g, 4, Step::DeclareAttackers);
        attack(&mut g, source);
        g.pair();
        let options = offer(&g, other);
        assert_eq!(options.len(), 2);
        assert!(options.iter().all(|card| card.owner == actor));
        g.bot(&returns(None));
        assert_eq!(linked(&g, other, source), options);
        reach(&mut g, 6, Step::DeclareAttackers);
        attack(&mut g, source);
        g.pair();
        assert_eq!(offer(&g, other), options);
        g.act(returns(Some(options[1].id)));
        find(&g, actor, actor, "Ponder", Hand);
        assert!(
            g.view(other)
                .state
                .own_hand
                .iter()
                .all(|o| o.card != "Ponder")
        );
        replay(&g, None);
    }
}

#[test]
fn ethereal_forager_countered_cast_has_no_links_and_flying_uses_combat_legality() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "countered-and-flying",
            actor,
            vec![
                object(FORAGER, actor, Battlefield),
                object(BOLT, actor, Graveyard),
                object("Counterspell", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Grizzly Bears", other, Battlefield),
                object("Gilded Drake", other, Battlefield),
            ],
            5,
        );
        let old = find(&g, actor, actor, FORAGER, Battlefield);
        let spell = cast_forager(&mut g, actor, &[BOLT]);
        g.pass();
        let counter = find(&g, other, other, "Counterspell", Hand);
        g.act(staged(
            cast(counter.0, Target::Object(spell), blue(2)),
            untapped(&g, other, "Island", Mana::Blue),
        ));
        g.pair();
        assert!(g.view(actor).stack.is_empty());
        find(&g, actor, actor, FORAGER, Graveyard);
        let bolt = find(&g, actor, actor, BOLT, Exile);
        assert!(
            g.view(actor)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == bolt && o.exiled_with.is_none())
        );
        reach(&mut g, 1, Step::DeclareAttackers);
        attack(&mut g, old);
        g.pair();
        assert!(offer(&g, actor).is_empty());
        g.pair();
        let Some(TurnPrompt::Blockers(blockers)) = g.game().turn_prompt(other).unwrap() else {
            panic!("missing flying block prompt");
        };
        let ground = Block {
            attacker: old,
            blocker: find(&g, actor, other, "Grizzly Bears", Battlefield),
        };
        let flying = Block {
            attacker: old,
            blocker: find(&g, actor, other, "Gilded Drake", Battlefield),
        };
        assert!(!blockers.legal_pairs.contains(&ground));
        assert!(blockers.legal_pairs.contains(&flying));
        g.reject(
            other,
            g.0.revision,
            Action::DeclareBlockers {
                blocks: vec![ground],
            },
        );
        g.act(Action::DeclareBlockers {
            blocks: vec![flying],
        });
        replay(&g, None);
    }
}
