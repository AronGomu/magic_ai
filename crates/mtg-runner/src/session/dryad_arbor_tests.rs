//! Printed creature-land decisions through Session, with native comparison projections.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};

const INPUT: &str = "fixtures/dryad-arbor/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    land: String,
    second_land: String,
    fetch: String,
    library: Vec<String>,
    attacker: String,
    setters: [String; 2],
    removal: [String; 2],
}

fn input() -> Window {
    serde_json::from_str(include_str!(
        "../../../../fixtures/dryad-arbor/windows.json"
    ))
    .unwrap()
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.extend([
        object("Island", actor.opponent(), Library),
        object("Ponder", actor.opponent(), Hand),
    ]);
    Fixture::from_case(
        defs,
        rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: format!("{name}-{actor:?}"),
            source: rules::Source {
                engine: "project-original".into(),
                revision: "C03 Dryad Arbor v1".into(),
                file: INPUT.into(),
                method: name.into(),
                license: "project".into(),
            },
            setup: Some(Setup {
                active: actor,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes: vec![0; 2],
            decisions: vec![],
            assertions: vec![],
        },
    )
}

fn card<'a>(view: &'a View, owner: Player, zone: Zone, name: &str) -> &'a PublicObject {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|object| object.owner == owner && object.zone == zone && object.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
}

fn query(g: &Fixture<'_>, actor: Player, query: Query) -> Result<Prompt, String> {
    g.0.query_for_payment(g.0.revision, actor, query, true)
}

fn priority(g: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected priority for {actor:?}");
    };
    prompt
}

fn advance(g: &mut Fixture<'_>, turn: u32, step: Step) {
    for _ in 0..100 {
        let actor = g.game().decision_actor().unwrap();
        let frame = g.0.observe(actor).unwrap();
        let now = frame.game.unwrap().turn.unwrap();
        if (now.number, now.step) == (turn, step) {
            return;
        }
        match frame.prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected {prompt:?} at {now:?}"),
        }
    }
    panic!("did not reach turn {turn} {step:?}");
}

fn write_projection(g: &mut Fixture<'_>, window: &str, actor: Player, projection: Value) {
    g.replay_to("DRYAD_RECORDINGS");
    if let Some(dir) = std::env::var_os("DRYAD_PROJECTIONS") {
        let path = std::path::PathBuf::from(dir).join(format!("{window}-{actor:?}.json"));
        std::fs::write(path, serde_json::to_vec_pretty(&projection).unwrap()).unwrap();
    }
}

fn arbor_state(view: &View, id: Id, subtype: &str) -> Value {
    let current = &view.characteristics[&id];
    assert_eq!(current.name, "Dryad Arbor");
    assert_eq!(current.types, [CardType::Creature, CardType::Land].into());
    assert_eq!(current.subtypes, ["Dryad".into(), subtype.into()].into());
    assert!(current.supertypes.is_empty());
    assert_eq!(current.colors, [Color::Green].into());
    assert_eq!(current.stats, Some((1, 1)));
    assert_eq!(view.mana_values[&id], 0);
    json!({
        "types": current.types,
        "subtypes": current.subtypes,
        "green": current.colors.contains(&Color::Green),
        "basic": current.supertypes.contains("Basic"),
        "stats": current.stats,
        "mana_value": view.mana_values[&id],
    })
}

fn mana_choices(g: &Fixture<'_>, actor: Player, id: Id) -> Vec<Mana> {
    let offered = priority(g, actor).mana_sources.contains(&id);
    let mana = query(g, actor, Query::Mana(id));
    assert_eq!(offered, mana.is_ok());
    if let Ok(Prompt::Mana(p)) = mana {
        assert_eq!((p.actor, p.source, p.amount), (actor, id, 1));
        assert_eq!(p.cost, ManaActivationCost::Tap);
        p.choices
    } else {
        assert_eq!(mana, Err(Error::IllegalObject.to_string()));
        vec![]
    }
}

#[test]
fn dryad_arbor_land_play_readiness_and_immediate_mana_in_both_seats() {
    let w = input();
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs[&w.land].mana_cost().is_none());
    assert!(!defs[&w.land].is_token());
    assert!(defs[&w.land].is_nonbasic_land());
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            actor,
            "play",
            vec![
                object(&w.land, actor, Hand),
                object(&w.second_land, actor, Hand),
                object(&w.second_land, other, Hand),
                object("Island", actor, Library),
            ],
        );
        let view = g.view(actor);
        let hand = card(&view, actor, Hand, &w.land).id;
        let second = card(&view, actor, Hand, &w.second_land).id;
        let opposing = card(&g.view(other), other, Hand, &w.second_land).id;
        let hand_state = arbor_state(&view, hand, "Forest");
        assert!(!g.view(other).characteristics.contains_key(&hand));
        let menu = priority(&g, actor);
        assert_eq!(menu.lands, [hand, second]);
        assert!(!menu.creature_spells.contains(&hand));
        assert!(!menu.untargeted_spells.contains(&hand));
        assert!(!menu.spells.contains(&hand));
        for query_kind in [
            Query::CreatureCast(hand),
            Query::SpellCast(hand),
            Query::TargetedCast(hand),
        ] {
            assert!(query(&g, actor, query_kind).is_err());
        }
        g.reject(
            actor,
            g.0.revision,
            Action::CastCreature {
                spell: hand,
                payment: [0; 6],
            },
        );
        g.reject(
            actor,
            g.0.revision,
            Action::CastSpell {
                spell: hand,
                payment: [0; 6],
            },
        );
        g.reject(other, g.0.revision, Action::PlayLand { land: opposing });
        let play = Action::PlayLand { land: hand };
        g.reject(actor, g.0.revision + 1, play.clone());
        g.bot(&play);

        let entered = g.view(actor);
        let permanent = card(&entered, actor, Battlefield, &w.land);
        let id = permanent.id;
        assert_ne!(id, hand);
        assert_eq!(permanent.controller, actor);
        assert!(!permanent.tapped && entered.stack.is_empty());
        let turn = entered.turn.as_ref().unwrap();
        assert_eq!(turn.lands_played, 1);
        assert_eq!(turn.spells_cast, [0; 2]);
        assert_eq!(
            arbor_state(&entered, id, "Forest"),
            arbor_state(&g.view(other), id, "Forest")
        );
        assert!(priority(&g, actor).lands.is_empty());
        g.reject(actor, g.0.revision, Action::PlayLand { land: second });
        let fresh_mana = mana_choices(&g, actor, id);
        assert!(fresh_mana.is_empty());
        let tap = Action::TapLand {
            source: id,
            mana: Mana::Green,
        };
        g.reject(actor, g.0.revision, tap.clone());

        g.pass();
        assert!(priority(&g, other).lands.is_empty());
        g.reject(other, g.0.revision, Action::PlayLand { land: opposing });
        advance(&mut g, 1, Step::DeclareAttackers);
        let Some(Prompt::Turn(TurnPrompt::Attackers(fresh))) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected first-turn attack declaration");
        };
        assert!(!fresh.candidates.contains(&id));
        g.reject(
            actor,
            g.0.revision,
            Action::DeclareAttackers {
                attackers: vec![id],
            },
        );

        advance(&mut g, 3, Step::DeclareAttackers);
        let Some(Prompt::Turn(TurnPrompt::Attackers(ready))) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected next-own-turn attack declaration");
        };
        assert!(ready.candidates.contains(&id));
        advance(&mut g, 3, Step::PostcombatMain);
        let ready_mana = mana_choices(&g, actor, id);
        assert_eq!(ready_mana, [Mana::Green]);
        g.reject(
            actor,
            g.0.revision,
            Action::TapLand {
                source: id,
                mana: Mana::Red,
            },
        );
        g.act(tap);
        let paid = g.view(actor);
        assert!(card(&paid, actor, Battlefield, &w.land).tapped);
        assert!(paid.stack.is_empty());
        assert_eq!(paid.mana[actor.index()], [0, 0, 0, 0, 1, 0]);
        g.reject(
            actor,
            g.0.revision,
            Action::TapLand {
                source: id,
                mana: Mana::Green,
            },
        );
        write_projection(
            &mut g,
            "play",
            actor,
            json!({
                "hand": hand_state,
                "cast_offered": menu.creature_spells.contains(&hand),
                "entry": arbor_state(&entered, id, "Forest"),
                "lands_played": turn.lands_played,
                "entry_tapped": permanent.tapped,
                "entry_stack": entered.stack.len(),
                "fresh_mana": fresh_mana,
                "fresh_attack": fresh.candidates.contains(&id),
                "ready_attack": ready.candidates.contains(&id),
                "ready_mana": ready_mana,
                "paid_green": paid.mana[actor.index()][Mana::Green.index()],
                "tapped": card(&paid, actor, Battlefield, &w.land).tapped,
                "mana_stack": paid.stack.len(),
            }),
        );
    }
}

#[test]
fn dryad_arbor_fetch_block_and_graveyard_in_both_seats() {
    let w = input();
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut objects = vec![
            object(&w.fetch, actor, Battlefield),
            object(&w.second_land, actor, Hand),
            object("Nethergoyf", actor, Battlefield),
            object(&w.attacker, other, Battlefield),
        ];
        objects.extend(w.library.iter().map(|name| object(name, actor, Library)));
        let nonforest = Id(1 + objects
            .iter()
            .position(|card| card.card == "Mountain")
            .unwrap() as u64);
        let mut g = fixture(&defs, actor, "fetch", objects);
        let initial = g.view(actor);
        let source = card(&initial, actor, Battlefield, &w.fetch).id;
        let goyf = card(&initial, actor, Battlefield, "Nethergoyf").id;
        assert_eq!(initial.characteristics[&goyf].stats, Some((0, 1)));
        assert!(priority(&g, actor).fetch_sources.contains(&source));
        g.act(Action::ActivateFetch { source });
        let activated = g.view(actor);
        assert_eq!(activated.state.life[actor.index()], 19);
        assert_eq!(activated.stack.len(), 1);
        assert_ne!(card(&activated, actor, Graveyard, &w.fetch).id, source);
        assert_eq!(activated.characteristics[&goyf].stats, Some((1, 2)));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, seen, .. })) =
            g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected the private Forest or Island search");
        };
        assert!(g.0.observe(other).unwrap().prompt.is_none());
        assert!(seen.is_empty());
        assert!(
            cards
                .iter()
                .all(|card| !g.view(other).characteristics.contains_key(&card.id))
        );
        let mut candidates: Vec<_> = cards.iter().map(|card| card.card.as_str()).collect();
        candidates.sort_unstable();
        assert_eq!(candidates, [&w.land, &w.second_land]);
        let selected = cards.iter().find(|card| card.card == w.land).unwrap().id;
        let select = |id| Action::Resolve {
            choice: ResolutionChoice::SearchLand { card: Some(id) },
        };
        assert_eq!(
            g.game().object_faces(nonforest).unwrap().original,
            "Mountain"
        );
        g.reject(actor, g.0.revision, select(nonforest));
        g.reject(other, g.0.revision, select(selected));
        g.act(select(selected));
        let entered = g.view(actor);
        let permanent = card(&entered, actor, Battlefield, &w.land);
        let id = permanent.id;
        assert_ne!(id, selected);
        assert!(!permanent.tapped && entered.stack.is_empty());
        let lands_played = entered.turn.as_ref().unwrap().lands_played;
        assert_eq!(lands_played, 0);
        let fresh_mana = mana_choices(&g, actor, id);
        assert!(fresh_mana.is_empty());
        let land = card(&entered, actor, Hand, &w.second_land).id;
        assert!(priority(&g, actor).lands.contains(&land));
        g.act(Action::PlayLand { land });

        advance(&mut g, 2, Step::DeclareAttackers);
        let attacker = card(&g.view(other), other, Battlefield, &w.attacker).id;
        g.act(Action::DeclareAttackers {
            attackers: vec![attacker],
        });
        advance(&mut g, 2, Step::DeclareBlockers);
        let Some(Prompt::Turn(TurnPrompt::Blockers(blocks))) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected a block declaration");
        };
        let block = Block {
            blocker: id,
            attacker,
        };
        assert!(blocks.legal_pairs.contains(&block));
        g.act(Action::DeclareBlockers {
            blocks: vec![block],
        });
        g.pair();
        for (owner, source, recipient) in [(other, attacker, id), (actor, id, attacker)] {
            let Some(Prompt::Turn(TurnPrompt::CombatDamage(prompt))) =
                g.0.observe(owner).unwrap().prompt
            else {
                panic!("expected combat damage assignment from {owner:?}");
            };
            assert_eq!(prompt.sources[0].power, 1);
            assert_eq!(prompt.sources[0].source, source);
            g.act(Action::AssignCombatDamage {
                assignments: vec![DamageAssignment {
                    source,
                    damage: vec![DamagePortion {
                        recipient: Target::Object(recipient),
                        amount: 1,
                    }],
                }],
            });
        }
        let after = g.view(actor);
        let grave = card(&after, actor, Graveyard, &w.land);
        let opposing_grave = card(&after, other, Graveyard, &w.attacker);
        assert_ne!(id, grave.id);
        assert_ne!(attacker, opposing_grave.id);
        assert!(!grave.tapped);
        assert_eq!(after.state.life[actor.index()], 19);
        assert_eq!(after.characteristics[&goyf].stats, Some((2, 3)));
        assert_eq!(
            arbor_state(&after, grave.id, "Forest"),
            arbor_state(&g.view(other), grave.id, "Forest")
        );
        write_projection(
            &mut g,
            "fetch",
            actor,
            json!({
                "activation_life": activated.state.life[actor.index()],
                "activation_stack": activated.stack.len(),
                "candidates": candidates,
                "selected": permanent.card,
                "entry": arbor_state(&entered, id, "Forest"),
                "entry_tapped": permanent.tapped,
                "entry_stack": entered.stack.len(),
                "lands_played": lands_played,
                "fresh_mana": fresh_mana,
                "block_legal": true,
                "combat_life": after.state.life[actor.index()],
                "graveyard": arbor_state(&after, grave.id, "Forest"),
                "attacker_died": opposing_grave.zone == Graveyard,
                "goyf_stats": after.characteristics[&goyf].stats,
            }),
        );
    }
}

#[test]
fn dryad_arbor_keeps_creature_and_indicator_through_land_layers_in_both_seats() {
    let w = input();
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let [moon, harbinger] = &w.setters;
        let [bolt, disenchant] = &w.removal;
        let mut g = fixture(
            &defs,
            actor,
            "layers",
            vec![
                object(&w.land, actor, Battlefield),
                object(moon, actor, Hand),
                object(harbinger, actor, Hand),
                object(bolt, actor, Hand),
                object(disenchant, actor, Hand),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object("Plains", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
            ],
        );
        let view = g.view(actor);
        let id = card(&view, actor, Battlefield, &w.land).id;
        let stage = |g: &Fixture<'_>, land_type, mana| {
            let view = g.view(actor);
            let land = card(&view, actor, Battlefield, &w.land);
            assert_eq!(id, land.id);
            assert!(!land.tapped);
            let choices = mana_choices(g, actor, id);
            assert_eq!(choices, [mana]);
            json!({"arbor": arbor_state(&view, id, land_type), "mana": choices})
        };
        let before = stage(&g, "Forest", Mana::Green);
        let sources = |name: &str| {
            view.state
                .public_objects
                .iter()
                .filter(|c| c.card == name)
                .map(|c| c.id.0)
                .collect::<Vec<_>>()
        };
        let red = sources("Mountain");
        let green = sources("Forest");
        let blue = sources("Island");
        let white = sources("Plains");
        let moon_hand = card(&view, actor, Hand, moon).id;
        g.act(staged(
            Action::CastSpell {
                spell: moon_hand,
                payment: [0, 0, 0, 1, 2, 0],
            },
            vec![
                use_mana(red[0], Mana::Red),
                use_mana(green[0], Mana::Green),
                use_mana(green[1], Mana::Green),
            ],
        ));
        assert_eq!(stage(&g, "Forest", Mana::Green), before);
        g.pair();
        let mountain = stage(&g, "Mountain", Mana::Red);
        let harbinger_hand = card(&view, actor, Hand, harbinger).id;
        g.act(staged(
            Action::CastCreature {
                spell: harbinger_hand,
                payment: [0, 3, 0, 0, 0, 0],
            },
            blue.iter().map(|id| use_mana(*id, Mana::Blue)).collect(),
        ));
        assert_eq!(stage(&g, "Mountain", Mana::Red), mountain);
        g.pair();
        let island = stage(&g, "Island", Mana::Blue);
        let harbinger_id = card(&g.view(actor), actor, Battlefield, harbinger).id;
        let bolt_hand = card(&view, actor, Hand, bolt).id;
        let bolt_menu = g.query_cast(actor, bolt_hand);
        assert!(bolt_menu.targets.contains(&Target::Object(id)));
        g.act(staged(
            cast(bolt_hand.0, Target::Object(harbinger_id), RED),
            vec![use_mana(red[1], Mana::Red)],
        ));
        g.pair();
        let after_bolt = stage(&g, "Mountain", Mana::Red);
        let moon_id = card(&g.view(actor), actor, Battlefield, moon).id;
        let disenchant_hand = card(&view, actor, Hand, disenchant).id;
        g.act(staged(
            cast(
                disenchant_hand.0,
                Target::Object(moon_id),
                [1, 0, 0, 0, 1, 0],
            ),
            vec![
                use_mana(white[0], Mana::White),
                use_mana(green[2], Mana::Green),
            ],
        ));
        g.pair();
        let restored = stage(&g, "Forest", Mana::Green);
        assert_eq!(before, restored);
        write_projection(
            &mut g,
            "layers",
            actor,
            json!({
                "before": before, "mountain": mountain, "island": island,
                "after_bolt": after_bolt, "restored": restored,
            }),
        );
    }
}

#[test]
fn dryad_arbor_counts_as_a_land_in_the_opening_policy() {
    use mtg_policy::opening::{LandCountPolicy, OpeningPolicy};

    let defs = mtg_cards::turn_scenario_definitions();
    for (index, actor) in SEATS.into_iter().enumerate() {
        let mut decks = [
            vec!["Lightning Bolt".into(); 7],
            vec!["Lightning Bolt".into(); 7],
        ];
        decks[index][0] = "Dryad Arbor".into();
        decks[index][1] = "Mountain".into();
        let game = Game::start(
            &defs,
            &OpeningSetup {
                starting_player: actor,
                decks,
                random_outcomes: vec![0; 12],
            },
        )
        .unwrap();
        let Some(prompt @ OpeningPrompt::Mulligan { .. }) = game.opening_prompt(actor).unwrap()
        else {
            panic!("expected an opening keep decision");
        };
        assert_eq!(
            LandCountPolicy::new(&defs)
                .opening(
                    &game.observe(actor),
                    &prompt,
                    &mut WorkBudget { remaining: 20 }
                )
                .unwrap(),
            Action::Mulligan { take: false },
        );
    }
}
