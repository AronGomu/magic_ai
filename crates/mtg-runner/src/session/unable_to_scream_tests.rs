//! Ordinary cast, live attachment and replay checkpoints for Unable to Scream.
use super::*;
use mtg_core::game::{continuous::Duration, layers::Change};
use serde_json::{Value, json};
use std::path::Path;

const AURA: &str = "Unable to Scream";
const BEARS: &str = "Grizzly Bears";
const VAMPIRE: &str = "Child of Night";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Case {
    Layers,
    Artifact,
    Response,
    Friendly,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    case: Case,
    target: String,
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.set_creature_subtypes(VAMPIRE, ["Vampire".into()])
        .unwrap();
    defs.set_creature_subtypes(BEARS, ["Bear".into()]).unwrap();
    for (name, mana, generic, changes) in [
        (
            "Jump",
            Mana::Blue,
            0,
            vec![Change::Ability("Flying".into())],
        ),
        (
            "Giant Growth",
            Mana::Green,
            0,
            vec![Change::ModifyStats(3, 3)],
        ),
        (
            "Ovinize",
            Mana::Blue,
            1,
            vec![Change::RemoveAbilities, Change::BaseStats(0, 1)],
        ),
    ] {
        let mut cost = ManaCost {
            generic,
            ..ManaCost::default()
        };
        cost.required[mana.index()] = 1;
        defs.insert(
            name.into(),
            Definition::TargetedSpell {
                cost,
                timing: SpellTiming::Instant,
                effect: Effect::ChangeCharacteristics {
                    target_type: Some(CardType::Creature),
                    changes,
                    duration: Duration::UntilCleanup,
                },
            },
        );
    }
    defs.insert(
        "Smelt".into(),
        Definition::Instant {
            cost: ManaCost {
                required: RED,
                ..ManaCost::default()
            },
            effect: Effect::DestroyArtifact,
        },
    );
    defs
}

fn export(directory: &str, name: &str, value: &[u8]) {
    if let Some(dir) = std::env::var_os(directory) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), value).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(record, decoded);
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    assert!(record.case.random_outcomes.is_empty());
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|player| g.view(player))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        for player in SEATS {
            let own = &checkpoint.observations[player.index()];
            let other = &checkpoint.observations[player.opponent().index()];
            assert_eq!(own.state.public_objects, other.state.public_objects);
            for object in &own.state.public_objects {
                assert!(!matches!(object.zone, Hand | Library));
                assert_eq!(
                    own.characteristics[&object.id],
                    other.characteristics[&object.id]
                );
            }
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    export("UNABLE_TO_SCREAM_RECORDINGS", &record.case.name, &bytes);
}

fn battlefield(view: &View, name: &str) -> Id {
    view.state
        .public_objects
        .iter()
        .find(|object| object.zone == Battlefield && object.card == name)
        .unwrap()
        .id
}

fn hand(view: &View, name: &str) -> Id {
    view.state
        .own_hand
        .iter()
        .find(|object| object.card == name)
        .unwrap()
        .id
}

fn funded_cast(
    g: &Fixture<'_>,
    actor: Player,
    name: &str,
    target: Id,
    lands: &[(&str, Mana)],
) -> Action {
    let view = g.view(actor);
    let mut payment = [0; 6];
    let abilities = lands
        .iter()
        .map(|(land, mana)| {
            payment[mana.index()] += 1;
            use_mana(battlefield(&view, land).0, *mana)
        })
        .collect();
    staged(
        cast(hand(&view, name).0, Target::Object(target), payment),
        abilities,
    )
}

fn resolve(g: &mut Fixture<'_>, actor: Player, name: &str, target: Id, lands: &[(&str, Mana)]) {
    g.act(funded_cast(g, actor, name, target, lands));
    g.pair();
}

fn board(view: &View, caster: Player, target: Id) -> Value {
    let creature = view.characteristics.get(&target).map(|v| {
        json!({
            "artifact": v.types.contains(&CardType::Artifact),
            "creature": v.types.contains(&CardType::Creature),
            "legendary": v.supertypes.contains("Legendary"),
            "colors": v.colors,
            "subtypes": v.subtypes,
            "stats": v.stats.unwrap(),
            "flying": v.abilities.contains("Flying"),
            "lifelink": v.abilities.contains("Lifelink"),
        })
    });
    let mut graveyard = [vec![], vec![]];
    for o in &view.state.public_objects {
        if o.zone == Graveyard {
            graveyard[usize::from(o.owner != caster)].push(o.card.as_str());
        }
    }
    graveyard.iter_mut().for_each(|cards| cards.sort_unstable());
    let aura = view
        .state
        .public_objects
        .iter()
        .find(|o| o.zone == Battlefield && o.card == AURA);
    json!({
        "subject": creature,
        "attached_to": aura.map(|o| &view.characteristics[&o.attached_to.unwrap()].name),
        "graveyard": graveyard,
        "stack_size": view.stack.len(),
    })
}

fn run_window(defs: &Definitions, window: &Window, caster: Player) {
    let opponent = caster.opponent();
    let friendly = window.case == Case::Friendly;
    let mut objects = vec![
        object(
            &window.target,
            if friendly { caster } else { opponent },
            Battlefield,
        ),
        object(
            if friendly { VAMPIRE } else { BEARS },
            if friendly { opponent } else { caster },
            Battlefield,
        ),
        object(AURA, caster, Hand),
        object("Island", caster, Battlefield),
        object("Swamp", caster, Library),
        object("Plains", opponent, Library),
    ];
    match window.case {
        Case::Layers => objects.extend([
            object("Jump", caster, Hand),
            object("Jump", caster, Hand),
            object("Giant Growth", caster, Hand),
            object("Disenchant", caster, Hand),
            object("Forest", caster, Battlefield),
            object("Snow-Covered Island", caster, Battlefield),
            object("Volcanic Island", caster, Battlefield),
            object("Plains", caster, Battlefield),
            object("Mountain", caster, Battlefield),
        ]),
        Case::Artifact => objects.extend([
            object("Smelt", caster, Hand),
            object("Mountain", caster, Battlefield),
        ]),
        Case::Response => objects.extend([
            object(BOLT, opponent, Hand),
            object("Mountain", opponent, Battlefield),
        ]),
        Case::Friendly => objects.extend([
            object("Ovinize", caster, Hand),
            object("Snow-Covered Island", caster, Battlefield),
            object("Plains", caster, Battlefield),
        ]),
    }
    let name = format!("{}-{caster:?}", window.name);
    let mut g = Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Unable to Scream windows v1".into(),
            file: file!().into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let view = g.view(caster);
    let creature = battlefield(&view, &window.target);
    let bystander = battlefield(&view, if friendly { VAMPIRE } else { BEARS });
    let island = battlefield(&view, "Island");
    let aura = hand(&view, AURA);
    let prompt = g.query_cast(caster, aura);
    assert_eq!(prompt.cost.required, BLUE);
    assert_eq!(prompt.cost.generic, 0);
    assert!(prompt.alternative.is_none());
    assert_eq!(
        prompt.targets,
        [Target::Object(creature), Target::Object(bystander)]
    );
    let mut targets = [
        window.target.as_str(),
        if friendly { VAMPIRE } else { BEARS },
    ];
    targets.sort_unstable();
    let mut result = json!({
        "initial_targets": targets,
        "initial": board(&view, caster, creature),
    });
    assert!(
        !view.characteristics[&creature]
            .types
            .contains(&CardType::Artifact)
    );
    assert_no_private_id(&g.view(opponent), aura);

    if window.case == Case::Layers {
        resolve(
            &mut g,
            caster,
            "Giant Growth",
            creature,
            &[("Forest", Mana::Green)],
        );
        resolve(
            &mut g,
            caster,
            "Jump",
            creature,
            &[("Snow-Covered Island", Mana::Blue)],
        );
        result["before_aura"] = board(&g.view(caster), caster, creature);
        assert_eq!(result["before_aura"]["subject"]["stats"], json!([5, 4]));
        assert_eq!(result["before_aura"]["subject"]["flying"], true);
    }
    if window.case == Case::Artifact {
        let prompt = g.query_cast(caster, hand(&view, "Smelt"));
        assert!(!prompt.targets.contains(&Target::Object(creature)));
    }

    let action = funded_cast(&g, caster, AURA, creature, &[("Island", Mana::Blue)]);
    let revision = g.0.revision;
    g.reject(caster, revision + 1, action.clone());
    g.reject(opponent, revision, action.clone());
    g.reject(
        caster,
        revision,
        staged(
            cast(aura.0, Target::Object(island), BLUE),
            vec![use_mana(island.0, Mana::Blue)],
        ),
    );
    g.reject(
        caster,
        revision,
        cast(aura.0, Target::Object(creature), [0; 6]),
    );
    if window.case == Case::Artifact {
        g.bot(&action);
    } else {
        g.act(action);
    }
    let stack_id = g.top(caster);
    assert_ne!(stack_id, aura);
    for player in SEATS {
        let view = g.view(player);
        assert_eq!(view.mana_values[&stack_id], 1);
        assert_eq!(
            view.stack.last().unwrap().kind,
            SpellKind::Targeted {
                target: Target::Object(creature),
                effect: Effect::Enchant,
            }
        );
        assert!(
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == island)
                .unwrap()
                .tapped
        );
        assert_no_private_id(&view, aura);
    }
    let view = g.view(caster);
    result["cast"] = json!({
        "target": view.characteristics[&creature].name,
        "controller": if view.characteristics[&creature].controller == caster {"caster"} else {"opponent"},
        "mana_value": view.mana_values[&stack_id],
        "mana_paid": 1,
        "stack_size": view.stack.len(),
    });

    if window.case == Case::Response {
        g.pass();
        resolve(&mut g, opponent, BOLT, creature, &[("Mountain", Mana::Red)]);
        result["after_response"] = board(&g.view(caster), caster, creature);
        assert_eq!(g.top(caster), stack_id);
    }
    g.pair();
    let view = g.view(caster);
    assert!(view.stack.is_empty());
    assert!(!view.characteristics.contains_key(&stack_id));
    if window.case != Case::Response {
        let aura = battlefield(&view, AURA);
        assert_ne!(aura, stack_id);
        let before = g.view(opponent);
        let actual = &view.characteristics[&creature];
        assert_eq!(actual, &before.characteristics[&creature]);
        let mut types = result["initial"]["subject"].clone();
        types["artifact"] = json!(true);
        types["subtypes"].as_array_mut().unwrap().push(json!("Toy"));
        types["subtypes"]
            .as_array_mut()
            .unwrap()
            .sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        types["lifelink"] = json!(false);
        types["stats"] = if window.case == Case::Layers {
            json!([3, 5])
        } else {
            json!([0, 2])
        };
        assert!(actual.abilities.is_empty());
        result["attached"] = board(&view, caster, creature);
        assert_eq!(result["attached"]["subject"], types);
        assert_eq!(result["attached"]["attached_to"], window.target);
        assert!(!view.characteristics[&bystander].subtypes.contains("Toy"));
        match window.case {
            Case::Layers => {
                resolve(
                    &mut g,
                    caster,
                    "Jump",
                    creature,
                    &[("Volcanic Island", Mana::Blue)],
                );
                result["later_grant"] = board(&g.view(caster), caster, creature);
                assert_eq!(result["later_grant"]["subject"]["flying"], true);
                assert_eq!(result["later_grant"]["subject"]["lifelink"], false);
                resolve(
                    &mut g,
                    caster,
                    "Disenchant",
                    aura,
                    &[("Plains", Mana::White), ("Mountain", Mana::Red)],
                );
            }
            Case::Artifact => {
                let prompt = g.query_cast(caster, hand(&view, "Smelt"));
                assert_eq!(prompt.targets, [Target::Object(creature)]);
                resolve(
                    &mut g,
                    caster,
                    "Smelt",
                    creature,
                    &[("Mountain", Mana::Red)],
                );
            }
            Case::Friendly => {
                resolve(
                    &mut g,
                    caster,
                    "Ovinize",
                    creature,
                    &[("Snow-Covered Island", Mana::Blue), ("Plains", Mana::White)],
                );
            }
            Case::Response => unreachable!(),
        }
    }
    let final_board = board(&g.view(caster), caster, creature);
    assert_eq!(final_board["stack_size"], 0);
    match window.case {
        Case::Layers => {
            assert!(final_board["attached_to"].is_null());
            assert_eq!(final_board["subject"], result["before_aura"]["subject"]);
            assert_eq!(
                final_board["graveyard"][0],
                json!(["Disenchant", "Giant Growth", "Jump", "Jump", AURA])
            );
        }
        Case::Artifact | Case::Response => {
            assert!(final_board["subject"].is_null());
            assert!(final_board["attached_to"].is_null());
            assert_eq!(public(&g.view(caster), AURA, Graveyard), 1);
            assert_eq!(public(&g.view(caster), &window.target, Graveyard), 1);
        }
        Case::Friendly => {
            assert_eq!(final_board["subject"]["stats"], json!([0, 1]));
            assert_eq!(final_board["subject"]["artifact"], true);
            assert_eq!(final_board["attached_to"], window.target);
        }
    }
    result["final"] = final_board;
    replay(&g);
    export(
        "UNABLE_TO_SCREAM_PROJECTIONS",
        &name,
        &serde_json::to_vec(&result).unwrap(),
    );
}

#[test]
fn ordinary_aura_layers_and_removal_replay_in_both_seats() {
    let defs = definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/unable-to-scream/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, window, caster);
        }
    }
}

#[test]
fn aura_requires_own_main_phase_and_empty_stack() {
    let defs = definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            "aura-off-turn",
            opponent,
            [20; 2],
            vec![
                object(AURA, caster, Hand),
                object(BEARS, opponent, Battlefield),
                object("Island", caster, Battlefield),
            ],
        );
        g.pass();
        let action = funded_cast(&g, caster, AURA, Id(2), &[("Island", Mana::Blue)]);
        g.reject(caster, g.0.revision, action);

        let mut g = Fixture::new(
            &defs,
            "aura-stack-occupied",
            caster,
            [20; 2],
            vec![
                object(AURA, caster, Hand),
                object(BEARS, opponent, Battlefield),
                object("Island", caster, Battlefield),
                object("Smelt", caster, Hand),
                object("Mountain", caster, Battlefield),
                object("Tormod's Crypt", opponent, Battlefield),
            ],
        );
        g.act(funded_cast(
            &g,
            caster,
            "Smelt",
            Id(6),
            &[("Mountain", Mana::Red)],
        ));
        let action = funded_cast(&g, caster, AURA, Id(2), &[("Island", Mana::Blue)]);
        g.reject(caster, g.0.revision, action);
    }
}
