//! Ordinary cast, naming, replacement, and replay decisions for the frozen card.
use super::*;
use serde_json::{Value, json};

const THERAPY: &str = "Cabal Therapy";
const BEARS: &str = "Grizzly Bears";
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/cabal-therapy/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    origin: Zone,
    self_target: bool,
    chosen: Option<String>,
    hand: Vec<String>,
    response: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.extend(
        SEATS
            .into_iter()
            .flat_map(|seat| vec![object("Forest", seat, Library); 5]),
    );
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Cabal Therapy v1".into(),
            file: if name.starts_with("hand-") || name.starts_with("flashback-") {
                WINDOWS.into()
            } else {
                file!().into()
            },
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn objects(g: &Fixture<'_>, owner: Player, zone: Zone) -> Vec<mtg_core::PublicObject> {
    let view = g.view(owner);
    view.state
        .own_hand
        .into_iter()
        .chain(view.state.public_objects)
        .filter(|o| o.owner == owner && o.zone == zone)
        .collect()
}

fn id(g: &Fixture<'_>, owner: Player, zone: Zone, name: &str) -> Id {
    objects(g, owner, zone)
        .into_iter()
        .find(|o| o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
        .id
}

fn names(g: &Fixture<'_>, owner: Player, zone: Zone) -> Vec<String> {
    let mut names: Vec<_> = objects(g, owner, zone)
        .into_iter()
        .map(|o| o.card)
        .collect();
    names.sort();
    names
}

fn therapy(spell: Id, player: Player) -> Action {
    Action::Cast {
        spell,
        target: Target::Player(player),
        payment: BLACK,
    }
}

fn flashback(spell: Id, player: Player, creature: Id) -> Action {
    Action::CastAlternative {
        spell,
        target: Target::Player(player),
        alternative: AlternativePayment::FlashbackSacrificeCreature { creature },
    }
}

fn name_choice(name: &str) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::NameCard { name: name.into() },
    }
}

fn fund(g: &Fixture<'_>, actor: Player, color: Mana, count: usize) -> Vec<ManaUse> {
    let land = if color == Mana::Blue {
        "Island"
    } else {
        "Swamp"
    };
    let abilities: Vec<_> = objects(g, actor, Battlefield)
        .into_iter()
        .filter(|o| o.card == land && !o.tapped)
        .take(count)
        .map(|o| use_mana(o.id.0, color))
        .collect();
    assert_eq!(abilities.len(), count);
    abilities
}

fn assert_no_reveal(g: &Fixture<'_>) {
    for seat in SEATS {
        let view = g.view(seat);
        assert!(view.revealed_hand.is_empty());
        assert!(view.revealed_cards.is_empty());
        assert!(view.named_card.is_none());
    }
}

fn assert_name_prompt(g: &Fixture<'_>, actor: Player, source: Id) {
    assert_eq!(
        g.0.observe(actor).unwrap().prompt,
        Some(Prompt::Resolution(ResolutionPrompt::NameNonlandCard {
            actor,
            source
        },))
    );
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    assert_no_reveal(g);
}

fn publish(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    let bytes = serde_json::to_vec_pretty(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.named_card, two.named_card);
        assert_eq!(one.revealed_cards, two.revealed_cards);
        for (owner, other) in [(one, two), (two, one)] {
            for hidden in &owner.state.own_hand {
                assert_no_private_id(other, hidden.id);
                assert!(!other.mana_values.contains_key(&hidden.id));
            }
        }
    }
    let Some(dir) = std::env::var_os("CABAL_RECORDINGS") else {
        return;
    };
    let name = format!("{}.json", record.case.name);
    std::fs::write(std::path::Path::new(&dir).join(&name), bytes).unwrap();
    if let Some(rows) = projection {
        let dir = std::env::var_os("CABAL_PROJECTIONS").unwrap();
        std::fs::write(
            std::path::Path::new(&dir).join(name),
            serde_json::to_vec_pretty(&rows).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn cabal_therapy_paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/cabal-therapy/windows.json"
    ))
    .unwrap();
    for w in windows {
        for actor in SEATS {
            let other = actor.opponent();
            let target = if w.self_target { actor } else { other };
            let from_graveyard = w.origin == Graveyard;
            let mut setup = vec![
                object(THERAPY, actor, w.origin),
                object("Swamp", actor, Battlefield),
                object(BEARS, actor, Battlefield),
            ];
            setup.extend(vec![object("Island", other, Battlefield); 3]);
            setup.extend(w.hand.iter().map(|name| object(name, target, Hand)));
            if let Some(answer) = &w.response {
                setup.push(object(answer, other, Hand));
            }
            let mut g = fixture(&defs, &w.name, actor, setup);
            let original = id(&g, actor, w.origin, THERAPY);
            let bears = id(&g, actor, Battlefield, BEARS);
            let hand_before: Vec<_> = objects(&g, target, Hand)
                .into_iter()
                .filter(|o| o.id != original)
                .collect();
            let cast = g.query_cast(actor, original);
            assert_eq!(cast.targets, SEATS.map(Target::Player));
            assert_no_reveal(&g);
            let rev = g.0.revision;
            if from_graveyard {
                assert_eq!(
                    cast.alternative,
                    Some(AlternativePrompt::FlashbackSacrificeCreature {
                        candidates: vec![bears],
                        required: true
                    })
                );
                assert!(cast.alternative_mana.is_zero());
                assert!(!cast.mana_payable);
                g.reject(
                    actor,
                    rev,
                    staged(therapy(original, target), fund(&g, actor, Mana::Black, 1)),
                );
                g.reject(
                    actor,
                    rev,
                    flashback(original, target, id(&g, actor, Battlefield, "Swamp")),
                );
                g.reject(other, rev, flashback(original, target, bears));
                g.act(flashback(original, target, bears));
            } else {
                assert!(cast.alternative.is_none());
                assert_eq!(cast.cost.required, BLACK);
                g.reject(actor, rev, flashback(original, target, bears));
                g.reject(
                    actor,
                    rev,
                    Action::Cast {
                        spell: original,
                        target: Target::Object(bears),
                        payment: BLACK,
                    },
                );
                g.act(staged(
                    therapy(original, target),
                    fund(&g, actor, Mana::Black, 1),
                ));
            }
            let stack = g.top(actor);
            let observed = g.view(actor);
            assert_ne!(stack, original);
            assert!(matches!(&observed.stack[0].kind,
                SpellKind::Targeted { target: Target::Player(p), effect: Effect::NameNonlandAndDiscard } if *p == target));
            assert_eq!(
                observed.characteristics[&stack].types,
                [CardType::Sorcery].into()
            );
            assert_eq!(
                observed.characteristics[&stack].colors,
                [Color::Black].into()
            );
            assert_eq!(observed.mana_values[&stack], 1);
            assert_eq!(
                observed.stack[0].cost_choice,
                from_graveyard.then_some(CastCostChoice::Alternative {
                    payment: AlternativePayment::FlashbackSacrificeCreature { creature: bears },
                    life_paid: 0,
                })
            );
            let sacrificed = names(&g, actor, Graveyard).iter().any(|card| card == BEARS);
            assert_eq!(sacrificed, from_graveyard);
            let swamp = id(&g, actor, Battlefield, "Swamp");
            let paid = observed
                .state
                .public_objects
                .iter()
                .any(|o| o.id == swamp && o.tapped);
            assert_ne!(paid, from_graveyard);
            let stack_row = json!({"self_target": w.self_target, "mana_value": observed.mana_values[&stack],
                "mana_paid": u32::from(paid), "sacrificed": sacrificed});
            assert_no_reveal(&g);
            g.reject(actor, g.0.revision, name_choice("Brainstorm"));
            if let Some(answer) = &w.response {
                g.pass();
                let n = if answer == "Counterspell" { 2 } else { 3 };
                let reply = Action::Cast {
                    spell: id(&g, other, Hand, answer),
                    target: Target::Object(stack),
                    payment: [0, n, 0, 0, 0, 0],
                };
                g.act(staged(reply, fund(&g, other, Mana::Blue, usize::from(n))));
                g.pair();
                assert_no_reveal(&g);
            } else {
                g.pair();
                assert_name_prompt(&g, actor, stack);
                let rev = g.0.revision;
                for invalid in [
                    "",
                    "Swamp",
                    "Dryad Arbor",
                    "Soporific Springs",
                    "Command Tower",
                    "Fish Token",
                    "Rough // Tumble",
                    "Unknown Magic card",
                ] {
                    g.reject(actor, rev, name_choice(invalid));
                }
                let name = w.chosen.as_deref().unwrap();
                g.reject(other, rev, name_choice(name));
                g.reject(actor, rev - 1, name_choice(name));
                g.reject(actor, rev, Action::Pass);
                assert_no_reveal(&g);
                g.act(name_choice(name));
            }
            let mut revealed = g.view(actor).revealed_cards;
            revealed.sort();
            let mut expected = w.hand.clone();
            expected.sort();
            if w.response.is_some() {
                assert!(revealed.is_empty());
            } else {
                assert_eq!(revealed, expected);
            }
            for old in hand_before {
                assert_no_private_id(&g.view(target.opponent()), old.id);
                assert!(
                    !g.view(target.opponent())
                        .revealed_hand
                        .iter()
                        .any(|o| o.id == old.id)
                );
            }
            let named = g.view(other).named_card;
            assert_eq!(named, w.chosen);
            assert!(g.view(actor).stack.is_empty());
            let destination = if from_graveyard { Exile } else { Graveyard };
            let finished = id(&g, actor, destination, THERAPY);
            assert_ne!(finished, stack);
            assert_ne!(finished, original);
            let mut discarded = names(&g, target, Graveyard);
            discarded.retain(|name| name != THERAPY && Some(name) != w.response.as_ref());
            let mut expected_discarded: Vec<_> = expected
                .iter()
                .filter(|card| {
                    card.split(" // ")
                        .any(|face| Some(face) == w.chosen.as_deref())
                })
                .cloned()
                .collect();
            expected.retain(|card| !expected_discarded.contains(card));
            expected_discarded.sort();
            assert_eq!(discarded, expected_discarded);
            let hand = names(&g, target, Hand);
            assert_eq!(hand, expected);
            publish(
                &g,
                Some(
                    json!({"stack": stack_row, "destination": format!("{destination:?}").to_uppercase(),
                "named": named, "revealed": revealed, "hand": hand, "discarded": discarded}),
                ),
            );
        }
    }
}

#[test]
fn cabal_therapy_revalidates_target_and_respects_graveyard_permission() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "cage-timing-and-hexproof",
            actor,
            vec![
                object(THERAPY, actor, Graveyard),
                object(THERAPY, actor, Hand),
                object(THERAPY, other, Graveyard),
                object("Grafdigger's Cage", other, Battlefield),
                object("Lazotep Plating", other, Hand),
                object(BEARS, actor, Battlefield),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Swamp", actor, Battlefield),
                object("Swamp", actor, Battlefield),
            ],
        );
        let grave = id(&g, actor, Graveyard, THERAPY);
        let hand = id(&g, actor, Hand, THERAPY);
        let bears = id(&g, actor, Battlefield, BEARS);
        assert!(
            g.game()
                .cast_prompt_for_payment(actor, grave, true)
                .is_err()
        );
        g.reject(actor, g.0.revision, flashback(grave, other, bears));
        g.act(staged(
            therapy(hand, other),
            fund(&g, actor, Mana::Black, 1),
        ));
        g.reject(
            actor,
            g.0.revision,
            flashback(id(&g, other, Graveyard, THERAPY), other, bears),
        );
        g.pass();
        let plating = Action::CastSpell {
            spell: id(&g, other, Hand, "Lazotep Plating"),
            payment: [0, 2, 0, 0, 0, 0],
        };
        g.act(staged(plating, fund(&g, other, Mana::Blue, 2)));
        g.pair();
        assert_eq!(g.view(actor).stack.len(), 1);
        g.pair();
        assert!(g.view(actor).stack.is_empty());
        assert_eq!(names(&g, actor, Graveyard), [THERAPY, THERAPY]);
        assert_no_reveal(&g);
        publish(&g, None);
    }
}

#[test]
fn cabal_therapy_staged_flashback_locks_tax_and_uses_a_creature_land() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "taxed-creature-land",
            actor,
            vec![
                object(THERAPY, actor, Graveyard),
                object("Tormod's Crypt", actor, Hand),
                object("Damping Sphere", other, Battlefield),
                object("Dryad Arbor", actor, Battlefield),
                object(BEARS, other, Battlefield),
                object("Swamp", actor, Battlefield),
            ],
        );
        let spell = id(&g, actor, Graveyard, THERAPY);
        let creature = id(&g, actor, Battlefield, "Dryad Arbor");
        g.act(Action::CastSpell {
            spell: id(&g, actor, Hand, "Tormod's Crypt"),
            payment: [0; 6],
        });
        assert!(
            g.game()
                .cast_prompt_for_payment(actor, spell, true)
                .is_err()
        );
        g.reject(actor, g.0.revision, flashback(spell, other, creature));
        g.pair();
        let cast = g.query_cast(actor, spell);
        assert_eq!(
            cast.alternative,
            Some(AlternativePrompt::FlashbackSacrificeCreature {
                candidates: vec![creature],
                required: true
            })
        );
        assert_eq!(cast.alternative_mana.generic, 1);
        assert!(g.game().cast_prompt(actor, spell).is_err());
        let draft = flashback(spell, other, creature);
        g.reject(actor, g.0.revision, draft.clone());
        g.reject(
            actor,
            g.0.revision,
            flashback(spell, other, id(&g, other, Battlefield, BEARS)),
        );
        let abilities = fund(&g, actor, Mana::Black, 1);
        let preview =
            g.0.query_for_payment(
                g.0.revision,
                actor,
                Query::ManaPayment {
                    action: Box::new(draft.clone()),
                    abilities: abilities.clone(),
                },
                true,
            )
            .unwrap();
        let Prompt::ManaPayment(preview) = preview else {
            panic!("expected mana payment")
        };
        assert_eq!(preview.cost, cast.alternative_mana);
        assert_eq!(preview.available, BLACK);
        g.act(staged(
            draft.with_mana_allocation(BLACK).unwrap(),
            abilities,
        ));
        assert_eq!(names(&g, actor, Graveyard), ["Dryad Arbor"]);
        let stacked = g.top(actor);
        g.pair();
        assert_name_prompt(&g, actor, stacked);
        g.bot(&name_choice(THERAPY));
        assert_eq!(g.view(other).named_card.as_deref(), Some(THERAPY));
        assert!(g.view(other).revealed_cards.is_empty());
        assert_eq!(names(&g, actor, Exile), [THERAPY]);
        publish(&g, None);
    }
}

#[test]
fn cabal_therapy_bot_uses_a_controlled_token_and_never_names_from_hidden_cards() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut no_cost = fixture(
            &defs,
            "no-controlled-creature",
            actor,
            vec![
                object(THERAPY, actor, Graveyard),
                object(BEARS, other, Battlefield),
            ],
        );
        let spell = id(&no_cost, actor, Graveyard, THERAPY);
        assert!(
            no_cost
                .game()
                .cast_prompt_for_payment(actor, spell, true)
                .is_err()
        );
        no_cost.reject(
            actor,
            no_cost.0.revision,
            flashback(spell, other, id(&no_cost, other, Battlefield, BEARS)),
        );

        let mut observations = vec![];
        for enemy_card in ["Brainstorm", "Ponder"] {
            let mut g = fixture(
                &defs,
                &format!("bot-flashback-{}", enemy_card.to_ascii_lowercase()),
                actor,
                vec![
                    object(THERAPY, actor, Graveyard),
                    object("Fish Token", actor, Battlefield),
                    object(enemy_card, other, Hand),
                ],
            );
            let spell = id(&g, actor, Graveyard, THERAPY);
            let token = id(&g, actor, Battlefield, "Fish Token");
            let cast = flashback(spell, other, token)
                .with_mana_allocation([0; 6])
                .unwrap();
            g.bot(&staged(cast, vec![]));
            assert_eq!(g.view(actor).stack.len(), 1);
            assert!(names(&g, actor, Battlefield).is_empty());
            assert!(names(&g, actor, Graveyard).is_empty());
            g.pair();
            assert_name_prompt(&g, actor, g.top(actor));
            observations.push(g.view(actor));
            g.bot(&name_choice(THERAPY));
            assert_eq!(g.view(actor).revealed_cards, [enemy_card]);
            assert_eq!(names(&g, actor, Exile), [THERAPY]);
            publish(&g, None);
        }
        assert_eq!(observations[0], observations[1]);
    }
}

#[test]
fn cabal_therapy_reveals_before_discard_replacements_and_honors_competing_stack_exile() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "replaced-discard",
            actor,
            vec![
                object(THERAPY, actor, Hand),
                object("Swamp", actor, Battlefield),
                object("Rest in Peace", actor, Battlefield),
                object("Dauthi Voidwalker", actor, Battlefield),
                object("Brainstorm", other, Hand),
                object("Brainstorm", other, Hand),
                object("Ponder", other, Hand),
            ],
        );
        g.act(staged(
            therapy(id(&g, actor, Hand, THERAPY), other),
            fund(&g, actor, Mana::Black, 1),
        ));
        g.pair();
        g.act(name_choice("Brainstorm"));
        for _ in 0..2 {
            assert_eq!(
                g.view(actor).revealed_cards,
                ["Brainstorm", "Brainstorm", "Ponder"]
            );
            let prompt = g.0.observe(other).unwrap().prompt.unwrap();
            let Prompt::Replacement(p) = prompt else {
                panic!("expected discard replacement")
            };
            assert_eq!(p.actor, other);
            let dauthi = p
                .effects
                .iter()
                .find(|e| e.source_card == "Dauthi Voidwalker")
                .unwrap();
            g.act(Action::ChooseReplacement { effect: dauthi.id });
        }
        assert_eq!(names(&g, other, Exile), ["Brainstorm", "Brainstorm"]);
        for card in objects(&g, other, Exile) {
            assert_eq!(card.counters.get(&mtg_core::CounterKind::Void), Some(&1));
        }
        assert_eq!(names(&g, other, Hand), ["Ponder"]);
        assert_eq!(names(&g, actor, Exile), [THERAPY]);
        publish(&g, None);

        let mut g = fixture(
            &defs,
            "competing-flashback-replacement",
            actor,
            vec![
                object(THERAPY, actor, Graveyard),
                object(BEARS, actor, Battlefield),
                object("Dauthi Voidwalker", other, Battlefield),
                object("Ponder", other, Hand),
            ],
        );
        g.act(flashback(
            id(&g, actor, Graveyard, THERAPY),
            other,
            id(&g, actor, Battlefield, BEARS),
        ));
        assert_eq!(names(&g, actor, Exile), [BEARS]);
        g.pair();
        g.act(name_choice("Brainstorm"));
        let Prompt::Replacement(p) = g.0.observe(actor).unwrap().prompt.unwrap() else {
            panic!("expected stack replacement")
        };
        assert_eq!(p.effects.len(), 2);
        let dauthi = p
            .effects
            .iter()
            .find(|e| e.source_card == "Dauthi Voidwalker")
            .unwrap();
        g.act(Action::ChooseReplacement { effect: dauthi.id });
        let card = objects(&g, actor, Exile)
            .into_iter()
            .find(|o| o.card == THERAPY)
            .unwrap();
        assert_eq!(card.counters.get(&mtg_core::CounterKind::Void), Some(&1));
        publish(&g, None);
    }
}
