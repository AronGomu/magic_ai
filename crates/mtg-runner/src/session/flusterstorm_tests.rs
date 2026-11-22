//! Registered Flusterstorm through the ordinary cast, copy and payment decisions.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const STORM: &str = "Flusterstorm";
const WINDOWS: &str = "fixtures/flusterstorm/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    #[serde(default)]
    daze: bool,
    response: Option<String>,
    copy_targets: Vec<Option<String>>,
    taxes: Vec<bool>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    name: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        caster.opponent(),
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Flusterstorm windows v1".into(),
            file: WINDOWS.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn in_hand(g: &Fixture<'_>, actor: Player, name: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == name)
        .unwrap()
        .id
}

fn funding(g: &Fixture<'_>, actor: Player, mana: Mana, count: u16) -> Vec<ManaUse> {
    let land = match mana {
        Mana::Blue => "Island",
        Mana::Red => "Mountain",
        _ => unreachable!(),
    };
    let sources: Vec<_> = g
        .view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == actor && o.zone == Battlefield && o.card == land && !o.tapped)
        .take(usize::from(count))
        .map(|o| use_mana(o.id.0, mana))
        .collect();
    assert_eq!(sources.len(), usize::from(count));
    sources
}

fn cast_with_lands(
    g: &mut Fixture<'_>,
    actor: Player,
    name: &str,
    target: Target,
    mana: Mana,
    count: u16,
) -> Id {
    let hand = in_hand(g, actor, name);
    let mut payment = [0; 6];
    payment[mana.index()] = count;
    g.act(staged(
        cast(hand.0, target, payment),
        funding(g, actor, mana, count),
    ));
    let view = g.view(actor);
    let result = view
        .stack
        .iter()
        .rev()
        .find(|s| !s.kind.is_ability())
        .unwrap();
    assert_ne!(hand, result.object);
    assert_eq!(result.controller, actor);
    assert_eq!(view.characteristics[&result.object].name, name);
    result.object
}

fn object_target(spell: &Spell) -> Id {
    let SpellKind::Targeted {
        target: Target::Object(id),
        ..
    } = spell.kind
    else {
        panic!("expected a spell targeting a stack object");
    };
    id
}

fn storm_trigger(view: &View, caster: Player, original: Id, count: u32) -> Id {
    let item = view.stack.last().unwrap();
    assert_eq!(item.controller, caster);
    let SpellKind::TriggeredAbility {
        source,
        source_card,
        instructions,
    } = &item.kind
    else {
        panic!("storm must be a triggered ability");
    };
    let [
        Instruction::CopyStormSpell {
            original: template,
            card,
            count: captured,
        },
    ] = &instructions[..]
    else {
        panic!("expected a storm copy instruction");
    };
    assert_eq!(
        (*source, source_card.as_str(), card.as_str(), *captured),
        (original, STORM, STORM, count)
    );
    assert_eq!(view.stack.iter().rev().nth(1).unwrap(), template.as_ref());
    item.object
}

fn copy(target: Option<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CopyTarget {
            target: target.map(Target::Object),
        },
    }
}

fn copy_prompt(
    g: &Fixture<'_>,
    caster: Player,
    original: Id,
    target: Id,
    count: u32,
) -> Vec<Target> {
    let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget {
        actor,
        original: template,
        remaining,
        targets,
        optional,
    })) = g.0.observe(caster).unwrap().prompt
    else {
        panic!("expected a copy target for each earlier cast");
    };
    assert_eq!(
        (
            actor,
            template.object,
            object_target(&template),
            remaining,
            optional
        ),
        (caster, original, target, count, false)
    );
    assert!(g.0.observe(caster.opponent()).unwrap().prompt.is_none());
    targets
}

fn tax(g: &mut Fixture<'_>, caster: Player, pay: bool) -> Value {
    let payer = g.game().decision_actor().unwrap();
    let frame = g.0.observe(payer).unwrap();
    let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
        actor,
        target,
        cost,
        available,
        mana_sources,
        may_copy_spell,
        may_pay_for_effect: false,
    })) = frame.prompt
    else {
        panic!("expected Flusterstorm's payer-side tax");
    };
    let view = frame.game.unwrap();
    let resolving = view.resolving.unwrap();
    assert_eq!(resolving.controller, caster);
    assert_eq!(actor, payer);
    assert_eq!(
        cost,
        ManaCost {
            generic: 1,
            ..Default::default()
        }
    );
    assert_eq!(available, [0; 6]);
    assert!(!may_copy_spell);
    assert!(g.0.observe(payer.opponent()).unwrap().prompt.is_none());
    let source = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == resolving.object)
        .unwrap();
    assert_eq!(source.card, STORM);
    let taxed = view.stack.iter().find(|s| s.object == target).unwrap();
    assert_eq!(taxed.controller, payer);
    let action = Action::Resolve {
        choice: ResolutionChoice::PayMana {
            payment: pay.then_some(BLUE),
        },
    };
    if pay {
        let uses = funding(g, actor, Mana::Blue, 1);
        assert!(
            mana_sources
                .iter()
                .any(|source| source.source == uses[0].source)
        );
        let before = g.game().snapshot().clone();
        let query = Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: uses.clone(),
        };
        let Prompt::ManaPayment(preview) = g.0.query(frame.revision, payer, query).unwrap() else {
            panic!("expected a staged resolution payment");
        };
        assert_eq!(
            (preview.actor, preview.cost, preview.available),
            (payer, cost, BLUE)
        );
        assert_eq!(&before, g.game().snapshot());
        g.reject(payer, frame.revision, action.clone());
        let funded = staged(action, uses.clone());
        g.reject(payer.opponent(), frame.revision, funded.clone());
        g.act(funded);
        let after = g.view(payer);
        assert_eq!(after.mana[payer.index()], [0; 6]);
        assert!(
            after
                .state
                .public_objects
                .iter()
                .any(|o| o.id == uses[0].source && o.tapped)
        );
        assert!(after.stack.iter().any(|s| s.object == target));
    } else {
        g.act(action);
        assert!(!g.view(payer).stack.iter().any(|s| s.object == target));
    }
    json!({
        "payer": if payer == caster { "caster" } else { "opponent" },
        "target": view.characteristics[&target].name,
        "generic": 1,
        "copy": source.spell_copy,
        "paid": pay,
    })
}

fn export(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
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
        assert_eq!(one.turn, two.turn);
    }
    export("FLUSTERSTORM_RECORDINGS", &recording.case.name, &bytes);
}

fn graveyards(view: &View, caster: Player) -> [Vec<String>; 2] {
    [caster, caster.opponent()].map(|seat| {
        let mut cards: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == seat && o.zone == Graveyard)
            .map(|o| o.card.clone())
            .collect();
        cards.sort();
        cards
    })
}

#[test]
fn paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/flusterstorm/windows.json"
    ))
    .unwrap();
    for w in windows {
        for caster in SEATS {
            run_window(&defs, caster, &w);
        }
    }
}

fn run_window(defs: &Definitions, caster: Player, w: &Window) {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(STORM, caster, Hand),
        object(BOLT, opponent, Hand),
        object("Mountain", opponent, Battlefield),
        object("Ponder", caster, Library),
        object("Ponder", opponent, Library),
    ];
    for seat in SEATS {
        objects.extend((0..4).map(|_| object("Island", seat, Battlefield)));
    }
    if w.daze {
        objects.push(object(DAZE, caster, Hand));
    }
    if let Some(response) = &w.response {
        objects.push(object(response, opponent, Hand));
    }
    let mut g = fixture(defs, caster, &w.name, objects);
    let bolt = cast_with_lands(&mut g, opponent, BOLT, Target::Player(caster), Mana::Red, 1);
    g.pass();
    let daze = w
        .daze
        .then(|| cast_with_lands(&mut g, caster, DAZE, Target::Object(bolt), Mana::Blue, 2));
    let storm = in_hand(&g, caster, STORM);
    let prompt = g.query_cast(caster, storm);
    assert_eq!(
        prompt.targets,
        std::iter::once(Target::Object(bolt))
            .chain(daze.map(Target::Object))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        prompt.cost,
        ManaCost {
            required: BLUE,
            ..Default::default()
        }
    );
    assert!(!prompt.mana_payable);
    g.reject(
        caster,
        g.0.revision,
        cast(storm.0, Target::Object(bolt), BLUE),
    );

    let original = cast_with_lands(&mut g, caster, STORM, Target::Object(bolt), Mana::Blue, 1);
    let view = g.view(caster);
    let count = 1 + u32::from(w.daze);
    let trigger = storm_trigger(&view, caster, original, count);
    assert_eq!(
        view.characteristics[&original].types,
        [CardType::Instant].into()
    );
    assert_eq!(view.characteristics[&original].colors, [Color::Blue].into());
    assert_eq!(view.mana_values[&original], 1);
    assert_eq!(
        view.stack
            .iter()
            .filter(|s| s.kind.is_triggered_ability())
            .count(),
        1
    );

    if let Some(response) = &w.response {
        g.pass();
        let (target, mana) = if response == "Stifle" {
            (trigger, 1)
        } else {
            (original, 2)
        };
        cast_with_lands(
            &mut g,
            opponent,
            response,
            Target::Object(target),
            Mana::Blue,
            mana,
        );
        g.pair();
        let view = g.view(caster);
        assert!(view.stack.iter().all(|s| s.object != target));
    }
    let before_copies = g.view(caster);
    let counts = before_copies.turn.unwrap().spells_cast;
    assert_eq!(counts[caster.index()], 1 + u32::from(w.daze));
    assert_eq!(
        counts[opponent.index()],
        1 + u32::from(w.response.is_some())
    );
    let original_on_stack = before_copies.stack.iter().any(|s| s.object == original);
    let mut copies = vec![];
    if !w.copy_targets.is_empty() {
        assert_eq!(g.top(caster), trigger);
        g.pair();
        for (index, target) in w.copy_targets.iter().enumerate() {
            let targets = copy_prompt(&g, caster, original, bolt, count - index as u32);
            assert!(targets.contains(&Target::Object(bolt)));
            assert_eq!(
                targets.contains(&Target::Object(original)),
                original_on_stack
            );
            let new_target = target.as_ref().map(|name| {
                assert_eq!(name, DAZE);
                daze.unwrap()
            });
            if index == 0 {
                let revision = g.0.revision;
                g.reject(caster.opponent(), revision, copy(new_target));
                g.reject(caster, revision - 1, copy(new_target));
                g.reject(caster, revision, copy(Some(trigger)));
                g.reject(
                    caster,
                    revision,
                    Action::Resolve {
                        choice: ResolutionChoice::DeclineCopy,
                    },
                );
            }
            if new_target.is_none() && index == 1 {
                g.bot(&copy(None));
            } else {
                g.act(copy(new_target));
            }
            let after = g.view(caster);
            let item = after.stack.last().unwrap();
            let copy = after
                .state
                .public_objects
                .iter()
                .find(|o| o.id == item.object)
                .unwrap();
            assert_eq!(
                (copy.card.as_str(), copy.controller, copy.spell_copy),
                (STORM, caster, true)
            );
            assert_eq!(object_target(item), new_target.unwrap_or(bolt));
            assert_eq!(after.turn.unwrap().spells_cast, counts);
            assert!(after.stack.iter().all(|s| {
                !s.kind.is_triggered_ability()
                    || (s.object == trigger && index + 1 < w.copy_targets.len())
            }));
            copies.push(after.characteristics[&object_target(item)].name.clone());
        }
    }
    let mut taxes = vec![];
    for &pay in &w.taxes {
        g.pair();
        taxes.push(tax(&mut g, caster, pay));
    }
    while !g.view(caster).stack.is_empty() {
        assert!(g.view(caster).resolving.is_none());
        g.pair();
    }
    let final_view = g.view(caster);
    assert!(final_view.resolving.is_none());
    assert!(!final_view.state.public_objects.iter().any(|o| o.spell_copy));
    assert_eq!(
        final_view.state.life[caster.index()],
        if w.taxes.iter().all(|p| *p) { 17 } else { 20 }
    );
    assert_eq!(public(&final_view, STORM, Graveyard), 1);
    assert_eq!(public(&final_view, BOLT, Graveyard), 1);
    let result = json!({
        "cast": {"mana_paid": 1, "mana_value": view.mana_values[&original], "target": BOLT, "trigger_count": 1},
        "original_on_stack": original_on_stack,
        "copies": copies,
        "taxes": taxes,
        "final": {
            "life": ([caster, opponent].map(|seat| final_view.state.life[seat.index()])),
            "graveyard": graveyards(&final_view, caster),
            "stack_size": final_view.stack.len(),
        }
    });
    export(
        "FLUSTERSTORM_PROJECTIONS",
        &format!("{}-{caster:?}", w.name),
        &serde_json::to_vec_pretty(&result).unwrap(),
    );
    replay(&g);
}

#[test]
fn a_later_cast_counts_spells_and_can_target_a_copy() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            "later-cast",
            vec![
                object(STORM, caster, Hand),
                object(STORM, caster, Hand),
                object("Island", caster, Battlefield),
                object("Island", caster, Battlefield),
                object("Island", opponent, Hand),
                object("Mountain", opponent, Battlefield),
                object("Tormod's Crypt", opponent, Hand),
                object("Lotus Petal", opponent, Hand),
                object(BOLT, opponent, Hand),
                object("Mishra's Bauble", opponent, Battlefield),
            ],
        );
        g.act(Action::PlayLand {
            land: in_hand(&g, opponent, "Island"),
        });
        g.act(Action::CastSpell {
            spell: in_hand(&g, opponent, "Tormod's Crypt"),
            payment: [0; 6],
        });
        g.pair();
        assert_eq!(public(&g.view(caster), "Tormod's Crypt", Battlefield), 1);
        g.act(Action::CastSpell {
            spell: in_hand(&g, opponent, "Lotus Petal"),
            payment: [0; 6],
        });
        let petal = g.top(opponent);
        let bolt = cast_with_lands(&mut g, opponent, BOLT, Target::Player(caster), Mana::Red, 1);
        let bauble = g
            .view(opponent)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Mishra's Bauble")
            .unwrap()
            .id;
        g.act(Action::ActivateArtifact {
            source: bauble,
            target: caster,
        });
        let ability = g.top(opponent);
        g.pass();
        let first = in_hand(&g, caster, STORM);
        assert_eq!(g.query_cast(caster, first).targets, [Target::Object(bolt)]);
        for illegal in [
            Target::Object(petal),
            Target::Object(ability),
            Target::Player(opponent),
        ] {
            g.reject(
                caster,
                g.0.revision,
                staged(
                    cast(first.0, illegal, BLUE),
                    funding(&g, caster, Mana::Blue, 1),
                ),
            );
        }
        let first = cast_with_lands(&mut g, caster, STORM, Target::Object(bolt), Mana::Blue, 1);
        storm_trigger(&g.view(caster), caster, first, 3);
        g.pair();
        for remaining in (1..=3).rev() {
            let targets = copy_prompt(&g, caster, first, bolt, remaining);
            assert!(targets.contains(&Target::Object(first)));
            assert!(!targets.contains(&Target::Object(petal)));
            assert!(!targets.contains(&Target::Object(ability)));
            g.act(copy(None));
        }
        let first_copy = g.top(caster);
        assert_ne!(first_copy, first);
        assert_eq!(
            g.view(caster).turn.unwrap().spells_cast[opponent.index()],
            3
        );

        g.pass();
        let second = in_hand(&g, caster, STORM);
        assert!(
            g.query_cast(caster, second)
                .targets
                .contains(&Target::Object(first_copy))
        );
        let second = cast_with_lands(
            &mut g,
            caster,
            STORM,
            Target::Object(first_copy),
            Mana::Blue,
            1,
        );
        // Crypt, Petal, Bolt and the first Flusterstorm count. The land,
        // mana, activated ability and spell copies leave the count alone.
        storm_trigger(&g.view(caster), caster, second, 4);
        g.pair();
        copy_prompt(&g, caster, second, first_copy, 4);
        g.act(copy(None));
        g.act(copy(Some(bolt)));
        g.act(copy(Some(first)));
        g.act(copy(None));
        replay(&g);
    }
}

#[test]
fn xmage_original_spark_spray_and_flusterstorm_go_to_their_owners_graveyards() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // The upstream test uses the cast half of Spark Spray. Cycling is outside
    // this prepared setup, and the companion stays outside the live catalogue.
    defs.insert(
        "Spark Spray".into(),
        Definition::Instant {
            cost: ManaCost {
                required: RED,
                ..Default::default()
            },
            effect: Effect::Damage { amount: 1 },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::with_source(
            &defs,
            opponent,
            [20; 2],
            vec![
                object("Spark Spray", opponent, Hand),
                object("Mountain", opponent, Battlefield),
                object(STORM, caster, Hand),
                object("Island", caster, Battlefield),
            ],
            rules::Source {
                engine: "xmage".into(),
                revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
                file:
                    "Mage.Tests/src/test/java/org/mage/test/cards/single/cmd/FlusterstormTest.java"
                        .into(),
                method: format!("testThatFlusterstormGoesToGraveyard-{caster:?}"),
                license: "MIT".into(),
            },
        );
        let spray = cast_with_lands(
            &mut g,
            opponent,
            "Spark Spray",
            Target::Player(caster),
            Mana::Red,
            1,
        );
        g.pass();
        let original = cast_with_lands(&mut g, caster, STORM, Target::Object(spray), Mana::Blue, 1);
        storm_trigger(&g.view(caster), caster, original, 1);
        g.pair();
        g.act(copy(None));
        g.pair();
        assert!(matches!(g.0.observe(opponent).unwrap().prompt,
            Some(Prompt::Resolution(ResolutionPrompt::PayMana { mana_sources, .. }))
                if mana_sources.is_empty()));
        tax(&mut g, caster, false);
        g.pair();
        let result = g.view(caster);
        assert_eq!(result.state.life, [20; 2]);
        assert_eq!(
            graveyards(&result, caster),
            [[STORM.to_owned()], ["Spark Spray".into()]]
        );
        assert!(result.stack.is_empty());
        replay(&g);
    }
}
