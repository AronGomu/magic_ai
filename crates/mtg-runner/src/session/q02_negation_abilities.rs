//! Featured-pool spell and ability comparisons for CARD11, CARD06 and CARD27.
use super::*;
use serde::Serialize;
use std::collections::BTreeMap;

const CUTTER: &str = "Cori-Steel Cutter";
const TALENT: &str = "Stormchaser's Talent";
const MONK: &str = "Monk Token";
const OTTER: &str = "Otter Token";
const DRAKE: &str = "Gilded Drake";
const FREE: [u16; 6] = [0; 6];
const U: [u16; 6] = [0, 1, 0, 0, 0, 0];
const UR: [u16; 6] = [0, 1, 0, 1, 0, 0];
const UU: [u16; 6] = [0, 2, 0, 0, 0, 0];
const UUU: [u16; 6] = [0, 3, 0, 0, 0, 0];

#[derive(Deserialize)]
struct Scenario {
    name: String,
    objects: Vec<(String, Role, Zone)>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Active,
    Caster,
}

#[derive(Default, Serialize)]
struct Evidence {
    checkpoints: Vec<(&'static str, usize)>,
    force_probes: BTreeMap<&'static str, CastPrompt>,
    payments: BTreeMap<&'static str, usize>,
    attach: Option<ResolutionPrompt>,
    return_target: Option<TriggerTargetPrompt>,
}

impl Evidence {
    fn checkpoint(&mut self, g: &Fixture<'_>, label: &'static str) {
        self.checkpoints.push((label, decision_index(g)));
    }

    fn pay(&mut self, g: &mut Fixture<'_>, label: &'static str, action: Action) {
        assert!(self.payments.insert(label, decision_index(g)).is_none());
        g.act(action);
    }

    fn probe(&mut self, g: &mut Fixture<'_>, label: &'static str, force: u64, legal: &[Id]) {
        let actor = g.game().decision_actor().unwrap();
        assert_ne!(actor, g.view(actor).turn.unwrap().active);
        let before = g.0.inspect().unwrap();
        let prompt = g.query_cast(actor, Id(force));
        assert_eq!(g.0.inspect().unwrap(), before);
        assert_eq!(prompt.cost, cost(1, UU));
        assert_eq!(
            prompt.targets,
            legal
                .iter()
                .copied()
                .map(Target::Object)
                .collect::<Vec<_>>()
        );
        assert!(self.force_probes.insert(label, prompt).is_none());
        for spell in g.view(actor).stack {
            if spell.kind.is_ability() {
                let Some(AlternativePrompt::ExileCard { ref candidates, .. }) =
                    self.force_probes[label].alternative
                else {
                    panic!("expected a privately offered pitch card");
                };
                g.reject(
                    actor,
                    g.0.revision,
                    alternative(
                        force,
                        spell.object,
                        AlternativePayment::ExileCard {
                            card: candidates[0],
                        },
                    ),
                );
            }
        }
    }
}

fn decision_index(g: &Fixture<'_>) -> usize {
    g.0.game.as_ref().unwrap().log.len()
}

fn cost(generic: u16, required: [u16; 6]) -> ManaCost {
    ManaCost {
        generic,
        required,
        ..ManaCost::default()
    }
}

fn matching_objects(
    g: &Fixture<'_>,
    card: &str,
    owner: Player,
    zone: Zone,
) -> Vec<mtg_core::PublicObject> {
    let find = |viewer| {
        g.view(viewer)
            .state
            .public_objects
            .into_iter()
            .filter(|object| object.card == card && object.owner == owner && object.zone == zone)
            .collect::<Vec<_>>()
    };
    let objects = find(owner);
    assert_eq!(objects, find(owner.opponent()));
    objects
}

fn single(g: &Fixture<'_>, card: &str, owner: Player, zone: Zone) -> mtg_core::PublicObject {
    let objects = matching_objects(g, card, owner, zone);
    assert_eq!(objects.len(), 1, "{card} in {zone:?}");
    objects.into_iter().next().unwrap()
}

fn zone_transfer(g: &Fixture<'_>, card: &str, owner: Player, zone: Zone, old: Id) -> Id {
    let new = single(g, card, owner, zone).id;
    assert_ne!(new, old);
    for observer in [owner, owner.opponent()] {
        assert_no_private_id(&g.view(observer), old);
    }
    new
}

fn stack_is(g: &Fixture<'_>, ids: &[Id]) {
    for viewer in [Player::One, Player::Two] {
        let view = g.view(viewer);
        assert!(view.resolving.is_none());
        assert_eq!(
            view.stack
                .iter()
                .map(|item| item.object)
                .collect::<Vec<_>>(),
            ids
        );
    }
}

fn funded_spell(spell: u64, payment: [u16; 6], sources: Vec<ManaUse>) -> Action {
    staged(
        Action::CastSpell {
            spell: Id(spell),
            payment,
        },
        sources,
    )
}

fn cutter_flurry(g: &mut Fixture<'_>, e: &mut Evidence, active: Player) {
    let caster = active.opponent();
    e.pay(
        g,
        "bauble",
        Action::CastSpell {
            spell: Id(2),
            payment: FREE,
        },
    );
    g.pair();
    e.pay(
        g,
        "cutter",
        funded_spell(3, UR, vec![use_mana(4, Mana::Blue), use_mana(5, Mana::Red)]),
    );
    let cutter = single(g, CUTTER, active, Stack).id;
    let flurry = g.top(active);
    assert!(
        matches!(&g.view(active).stack[1].kind, SpellKind::TriggeredAbility {
        source, source_card, ..
    } if *source == Id(1) && source_card == CUTTER)
    );
    stack_is(g, &[cutter, flurry]);
    assert!(matching_objects(g, MONK, active, Battlefield).is_empty());
    g.pass();
    e.checkpoint(g, "cutter-and-flurry");
    e.probe(g, "cutter-and-flurry", 6, &[cutter]);
    e.pay(g, "force", alternative(6, cutter, pitch(7)));
    let force = g.top(caster);
    stack_is(g, &[cutter, flurry, force]);
    zone_transfer(g, PITCH, caster, Exile, Id(7));
    e.checkpoint(g, "force-cast");
    g.pair();
    stack_is(g, &[flurry]);
    zone_transfer(g, CUTTER, active, Exile, cutter);
    zone_transfer(g, NEGATION, caster, Graveyard, force);
    assert!(matching_objects(g, MONK, active, Battlefield).is_empty());
    e.checkpoint(g, "force-resolved");

    g.pair();
    let frame = g.0.observe(active).unwrap();
    let Some(Prompt::Resolution(
        prompt @ ResolutionPrompt::Attach {
            actor,
            equipment,
            creature,
        },
    )) = frame.prompt
    else {
        panic!("expected flurry attachment");
    };
    assert_eq!((actor, equipment), (active, Id(1)));
    e.attach = Some(prompt);
    g.reject(
        caster,
        frame.revision,
        Action::Resolve {
            choice: ResolutionChoice::Attach { attach: true },
        },
    );
    g.act(Action::Resolve {
        choice: ResolutionChoice::Attach { attach: true },
    });
    stack_is(g, &[]);
    let monk = single(g, MONK, active, Battlefield);
    assert_eq!(monk.id, creature);
    assert_eq!(
        single(g, CUTTER, active, Battlefield).attached_to,
        Some(monk.id)
    );
    let chars = &g.view(active).characteristics[&monk.id];
    assert_eq!(chars.stats, Some((2, 2)));
    assert_eq!(chars.colors, [Color::White].into());
    assert_eq!(chars.subtypes, ["Monk".into()].into());
    assert_eq!(g.view(active).turn.unwrap().spells_cast[active.index()], 2);
    e.checkpoint(g, "flurry-resolved");
}

fn cast_talent(g: &mut Fixture<'_>, e: &mut Evidence, active: Player) -> Id {
    e.pay(
        g,
        "talent",
        funded_spell(1, U, vec![use_mana(2, Mana::Blue)]),
    );
    let talent = single(g, TALENT, active, Stack).id;
    stack_is(g, &[talent]);
    assert!(matching_objects(g, TALENT, active, Battlefield).is_empty());
    assert!(matching_objects(g, OTTER, active, Battlefield).is_empty());
    talent
}

fn talent_spell(g: &mut Fixture<'_>, e: &mut Evidence, active: Player) {
    let caster = active.opponent();
    let talent = cast_talent(g, e, active);
    g.pass();
    e.checkpoint(g, "talent-spell");
    e.probe(g, "talent-spell", 3, &[talent]);
    assert_eq!(
        e.force_probes["talent-spell"].alternative,
        Some(AlternativePrompt::ExileCard {
            life: 0,
            candidates: vec![Id(4)]
        })
    );
    e.pay(
        g,
        "force",
        staged(
            cast(3, Target::Object(talent), UUU),
            [5, 6, 7].map(|id| use_mana(id, Mana::Blue)).to_vec(),
        ),
    );
    let force = g.top(caster);
    assert!(g.view(caster).stack[1].cost_choice.is_none());
    assert_eq!(g.view(caster).state.own_hand[0].id, Id(4));
    e.checkpoint(g, "force-cast");
    g.pair();
    stack_is(g, &[]);
    zone_transfer(g, TALENT, active, Exile, talent);
    zone_transfer(g, NEGATION, caster, Graveyard, force);
    assert!(matching_objects(g, OTTER, active, Battlefield).is_empty());
    assert!(matching_objects(g, TALENT, active, Battlefield).is_empty());
    assert!(matching_objects(g, PITCH, caster, Exile).is_empty());
    e.checkpoint(g, "force-resolved");
}

fn cutter_equip(g: &mut Fixture<'_>, e: &mut Evidence, active: Player) {
    let Prompt::Equip(prompt) =
        g.0.query(g.0.revision, active, Query::Equip(Id(1)))
            .unwrap()
    else {
        panic!("expected Equip prompt");
    };
    assert_eq!(prompt.targets, [Id(2)]);
    assert_eq!(prompt.cost, cost(1, RED));
    e.pay(
        g,
        "equip",
        staged(
            Action::Equip {
                source: Id(1),
                target: Id(2),
                payment: UR,
            },
            vec![use_mana(3, Mana::Blue), use_mana(4, Mana::Red)],
        ),
    );
    assert_eq!(single(g, CUTTER, active, Battlefield).attached_to, None);
    assert!(
        matches!(&g.view(active).stack[0].kind, SpellKind::TargetedAbility {
        source, source_card, target: Target::Object(target), effect: Effect::Equip
    } if *source == Id(1) && source_card == CUTTER && *target == Id(2))
    );
    g.pass();
    e.checkpoint(g, "equip");
    e.probe(g, "equip", 5, &[]);
    g.pass();
    stack_is(g, &[]);
    assert_eq!(
        single(g, CUTTER, active, Battlefield).attached_to,
        Some(Id(2))
    );
    assert_eq!(g.view(active).characteristics[&Id(2)].stats, Some((4, 4)));
    assert_eq!(g.view(active).turn.unwrap().spells_cast, [0, 0]);
    assert_eq!(g.view(active).state.life, [20, 20]);
    assert_eq!(single(g, DRAKE, active, Battlefield).id, Id(2));
    e.checkpoint(g, "equip-resolved");
}

fn talent_levels(g: &mut Fixture<'_>, e: &mut Evidence, active: Player) {
    let caster = active.opponent();
    let spell = cast_talent(g, e, active);
    e.checkpoint(g, "talent-spell");
    g.pair();
    let talent = zone_transfer(g, TALENT, active, Battlefield, spell);
    assert_eq!(single(g, TALENT, active, Battlefield).class_level, 1);
    let entry = g.top(active);
    assert!(g.view(active).stack[0].kind.is_triggered_ability());
    assert!(matching_objects(g, OTTER, active, Battlefield).is_empty());
    g.pass();
    e.checkpoint(g, "entry-trigger");
    e.probe(g, "entry-trigger", 6, &[]);
    g.pass();
    stack_is(g, &[]);
    let otter = single(g, OTTER, active, Battlefield);
    let chars = &g.view(active).characteristics[&otter.id];
    assert!(otter.token);
    assert_eq!(chars.stats, Some((1, 1)));
    assert_eq!(chars.colors, [Color::Blue, Color::Red].into());
    assert_eq!(chars.subtypes, ["Otter".into()].into());
    assert_no_private_id(&g.view(active), entry);
    e.checkpoint(g, "entry-resolved");
    assert_eq!(g.view(active).turn.unwrap().spells_cast[active.index()], 1);

    let level = |payment| Action::GainClassLevel {
        source: talent,
        payment,
    };
    assert_level(g, active, talent, 2, cost(3, U));
    e.pay(
        g,
        "level-two",
        staged(
            level([0, 1, 0, 1, 0, 2]),
            vec![
                use_mana(8, Mana::Blue),
                use_mana(9, Mana::Red),
                use_mana(10, Mana::Colorless),
                use_mana(11, Mana::Colorless),
            ],
        ),
    );
    assert!(
        matches!(&g.view(active).stack[0].kind, SpellKind::Ability { source, .. } if *source == talent)
    );
    assert_eq!(single(g, TALENT, active, Battlefield).class_level, 1);
    g.pass();
    e.checkpoint(g, "level-two");
    e.probe(g, "level-two", 6, &[]);
    g.pass();
    assert_eq!(single(g, TALENT, active, Battlefield).class_level, 2);
    let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(active).unwrap().prompt else {
        panic!("expected the level-two return target");
    };
    assert_eq!(prompt.targets, [Target::Object(Id(3))]);
    assert_eq!((prompt.actor, prompt.minimum), (active, 1));
    let target = |id| Action::ChooseTriggerTarget {
        ability: prompt.ability.object,
        target: Some(Target::Object(Id(id))),
    };
    g.reject(active, g.0.revision, target(4));
    g.reject(active, g.0.revision, target(5));
    g.act(target(3));
    e.return_target = Some(prompt);
    g.pass();
    e.checkpoint(g, "return-trigger");
    e.probe(g, "return-trigger", 6, &[]);
    g.pass();
    stack_is(g, &[]);
    let own_hand = g.view(active).state.own_hand;
    let daze = own_hand.iter().find(|card| card.card == DAZE).unwrap().id;
    assert_ne!(daze, Id(3));
    let other_view = g.view(caster);
    assert_no_private_id(&other_view, daze);
    assert!(matching_objects(g, DAZE, active, Graveyard).is_empty());
    e.checkpoint(g, "return-resolved");

    assert_level(g, active, talent, 3, cost(5, U));
    e.pay(
        g,
        "level-three",
        staged(
            level([0, 4, 0, 0, 0, 2]),
            [12, 13, 14, 15]
                .map(|id| use_mana(id, Mana::Blue))
                .into_iter()
                .chain([16, 17].map(|id| use_mana(id, Mana::Colorless)))
                .collect(),
        ),
    );
    assert_eq!(single(g, TALENT, active, Battlefield).class_level, 2);
    g.pass();
    e.checkpoint(g, "level-three");
    e.probe(g, "level-three", 6, &[]);
    g.pass();
    stack_is(g, &[]);
    assert_eq!(single(g, TALENT, active, Battlefield).class_level, 3);
    assert!(
        g.0.query(g.0.revision, active, Query::ClassLevel(talent))
            .is_err()
    );
    assert_eq!(g.view(active).turn.unwrap().spells_cast[active.index()], 1);
    e.checkpoint(g, "level-three-resolved");

    g.pass();
    e.pay(
        g,
        "bolt",
        staged(
            cast(18, Target::Player(active), RED),
            vec![use_mana(19, Mana::Red)],
        ),
    );
    let bolt = g.top(caster);
    g.pass();
    e.checkpoint(g, "bolt-cast");
    e.pay(
        g,
        "daze",
        Action::CastAlternative {
            spell: daze,
            target: Target::Object(bolt),
            alternative: AlternativePayment::ReturnLand { land: Id(2) },
        },
    );
    let daze = single(g, DAZE, active, Stack).id;
    let Some(Prompt::Triggers(prompt)) = g.0.observe(active).unwrap().prompt else {
        panic!("expected simultaneous prowess and Class cast triggers");
    };
    let sourced = |card: &str| {
        prompt
            .abilities
            .iter()
            .find_map(|ability| match &ability.kind {
                SpellKind::TriggeredAbility { source_card, .. } if source_card == card => {
                    Some(ability.object)
                }
                _ => None,
            })
            .unwrap()
    };
    let prowess = sourced(OTTER);
    let cast_trigger = sourced(TALENT);
    g.act(Action::OrderTriggers {
        abilities: vec![prowess, cast_trigger],
    });
    stack_is(g, &[bolt, daze, prowess, cast_trigger]);
    g.pass();
    e.checkpoint(g, "daze-and-triggers");
    e.probe(g, "daze-and-triggers", 6, &[bolt, daze]);
    e.pay(g, "force", alternative(6, daze, pitch(7)));
    let force = g.top(caster);
    e.checkpoint(g, "force-cast");
    g.pair();
    stack_is(g, &[bolt, prowess, cast_trigger]);
    zone_transfer(g, DAZE, active, Exile, daze);
    zone_transfer(g, NEGATION, caster, Graveyard, force);
    zone_transfer(g, PITCH, caster, Exile, Id(7));
    e.checkpoint(g, "force-resolved");
    g.pair();
    stack_is(g, &[bolt, prowess]);
    assert_eq!(matching_objects(g, OTTER, active, Battlefield).len(), 2);
    e.checkpoint(g, "cast-trigger-resolved");
    g.pair();
    stack_is(g, &[bolt]);
    let view = g.view(active);
    assert_eq!(view.characteristics[&otter.id].stats, Some((2, 2)));
    let fresh = matching_objects(g, OTTER, active, Battlefield)
        .into_iter()
        .find(|new| new.id != otter.id)
        .unwrap();
    assert_eq!(view.characteristics[&fresh.id].stats, Some((1, 1)));
    e.checkpoint(g, "prowess-resolved");
    g.pair();
    stack_is(g, &[]);
    assert_eq!(g.view(active).state.life[active.index()], 17);
    assert_eq!(matching_objects(g, BOLT, caster, Graveyard).len(), 2);
    assert!(
        g.view(active)
            .state
            .own_hand
            .iter()
            .any(|card| card.card == "Island" && card.id != Id(2))
    );
    e.checkpoint(g, "bolt-resolved");
}

fn assert_level(g: &Fixture<'_>, active: Player, talent: Id, level: u8, cost: ManaCost) {
    let Prompt::ClassLevel(prompt) =
        g.0.query(g.0.revision, active, Query::ClassLevel(talent))
            .unwrap()
    else {
        panic!("expected Class level prompt");
    };
    assert_eq!((prompt.level, prompt.cost), (level, cost));
}

fn featured_config(objects: &[SetupObject]) -> Config {
    let config: Config = serde_json::from_str(include_str!(
        "../../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    for player in [Player::One, Player::Two] {
        let deck = &config.setup.decks[player.index()];
        let mut main = deck.main.clone();
        for card in [NEGATION, DRAKE] {
            if objects
                .iter()
                .any(|object| object.owner == player && object.card == card)
            {
                *main.get_mut(WILL).unwrap() -= 1;
                assert!(main.insert(card.into(), 1).is_none());
            }
        }
        let postboard = deck.sideboarded(main).unwrap();
        let mut used = BTreeMap::new();
        for object in objects.iter().filter(|object| object.owner == player) {
            let count = used.entry(&object.card).or_insert(0);
            *count += 1;
            assert!(*count <= postboard.main[&object.card], "{object:?}");
        }
    }
    config
}

#[test]
fn featured_negation_separates_spells_from_abilities_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let specs: Vec<Scenario> = serde_json::from_str(include_str!(
        "../../../../fixtures/card11-abilities/windows.json"
    ))
    .unwrap();
    for spec in specs {
        for active in [Player::One, Player::Two] {
            let name = format!("{}-{active:?}", spec.name);
            let objects: Vec<_> = spec
                .objects
                .iter()
                .map(|(card, role, zone)| {
                    let owner = match role {
                        Role::Active => active,
                        Role::Caster => active.opponent(),
                    };
                    object(card, owner, *zone)
                })
                .collect();
            let config = featured_config(&objects);
            let case = rules::Case {
                schema: 5,
                flow: rules::Flow::Turns,
                name: name.clone(),
                source: rules::Source {
                    engine: "project-original".into(),
                    revision: "Q02 CARD11/CARD06/CARD27 spell and ability windows v1".into(),
                    file: file!().into(),
                    method: name.clone(),
                    license: "Project-owned scenario".into(),
                },
                setup: Some(Setup {
                    active,
                    life: [20; 2],
                    objects,
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            };
            let mut g = Fixture::from_case_with_config(&defs, case, config);
            let mut e = Evidence::default();
            e.checkpoint(&g, "setup");
            match spec.name.as_str() {
                "cutter-flurry" => cutter_flurry(&mut g, &mut e, active),
                "cutter-equip" => cutter_equip(&mut g, &mut e, active),
                "talent-spell" => talent_spell(&mut g, &mut e, active),
                "talent-levels" => talent_levels(&mut g, &mut e, active),
                _ => panic!("unknown case {name}"),
            }
            let game = g.0.game.as_ref().unwrap();
            let recording = game.log.finish_prepared(&game.game, &defs).unwrap();
            let bytes = serde_json::to_vec(&recording).unwrap();
            assert_eq!(
                bytes,
                serde_json::to_vec(&rules::execute(&recording.case, &defs).unwrap()).unwrap()
            );
            let mut tampered = recording.clone();
            tampered.checkpoints.last_mut().unwrap().observations[active.opponent().index()]
                .state
                .life[0] += 1;
            assert!(rules::verify(&tampered, &defs).is_err());
            if let Some(out) = std::env::var_os("CARD11_ABILITY_OUT") {
                let out = std::path::PathBuf::from(out);
                std::fs::write(out.join("recordings").join(format!("{name}.json")), bytes).unwrap();
                std::fs::write(
                    out.join("steps").join(format!("{name}.json")),
                    serde_json::to_vec_pretty(&e).unwrap(),
                )
                .unwrap();
            }
        }
    }
}
