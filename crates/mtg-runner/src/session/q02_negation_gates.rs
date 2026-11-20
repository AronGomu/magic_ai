//! Ordinary Force of Negation choices and identity checks for the CARD11 native gates.
use super::*;
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "../../tests/support/card11_stack_lens.rs"]
mod stack_lens;

const BAUBLE: &str = "Mishra's Bauble";
const CHANNELER: &str = "Dragon's Rage Channeler";
const CONSIGN: &str = "Consign to Memory";
const DRAKE: &str = "Gilded Drake";
const LENS: &str = "Stack Lens";
const ABRADE: &str = "Abrade";
const HYDROBLAST: &str = "Hydroblast";
const UU: [u16; 6] = [0, 2, 0, 0, 0, 0];
const UUU: [u16; 6] = [0, 3, 0, 0, 0, 0];

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Gate {
    CopyCessation,
    ExcludedTargets,
    LiveStackType,
}

#[derive(Deserialize)]
struct Scenario {
    name: Gate,
    objects: Vec<(String, Role, Zone)>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Active,
    Caster,
}

#[derive(Serialize)]
struct Evidence {
    checkpoints: BTreeMap<&'static str, usize>,
    cast: Option<CastPrompt>,
}

fn exercise(gate: Gate, run: fn(&mut Fixture<'_>, &mut Evidence, Player)) {
    let specs: Vec<Scenario> = serde_json::from_str(include_str!(
        "../../../../fixtures/card11/negation-gates.json"
    ))
    .unwrap();
    let spec = specs.iter().find(|spec| spec.name == gate).unwrap();
    let defs = if gate == Gate::LiveStackType {
        stack_lens::definitions()
    } else {
        mtg_cards::turn_scenario_definitions()
    };
    let name = match gate {
        Gate::CopyCessation => "copy-cessation",
        Gate::ExcludedTargets => "excluded-targets",
        Gate::LiveStackType => "live-stack-type",
    };
    for active in [Player::One, Player::Two] {
        let name = format!("card11-{name}-{active:?}");
        let mut g = Fixture::with_source(
            &defs,
            active,
            [20; 2],
            spec.objects
                .iter()
                .map(|(card, role, zone)| {
                    let owner = match role {
                        Role::Active => active,
                        Role::Caster => active.opponent(),
                    };
                    object(card, owner, *zone)
                })
                .collect(),
            rules::Source {
                engine: "project-original".into(),
                revision: "CARD11 stack targeting and resolution v1".into(),
                file: file!().into(),
                method: name.clone(),
                license: "project".into(),
            },
        );
        let mut evidence = Evidence {
            checkpoints: BTreeMap::from([("initial", 0)]),
            cast: None,
        };
        run(&mut g, &mut evidence, active);
        assert!(evidence.cast.is_some());
        if let Some(dir) = std::env::var_os("CARD11_GATE_STEPS_DIR") {
            let path = std::path::PathBuf::from(dir).join(format!("{name}.json"));
            std::fs::write(path, serde_json::to_vec_pretty(&evidence).unwrap()).unwrap();
        }
        g.replay_to("CARD11_GATE_RECORDINGS_DIR");
    }
}

fn step(g: &Fixture<'_>, evidence: &mut Evidence, label: &'static str) {
    assert!(
        evidence
            .checkpoints
            .insert(label, g.0.game.as_ref().unwrap().log.len())
            .is_none()
    );
}

fn stack_is(g: &Fixture<'_>, ids: &[Id]) {
    for observer in [Player::One, Player::Two] {
        let view = g.view(observer);
        assert_eq!(view.stack.iter().map(|s| s.object).collect::<Vec<_>>(), ids);
        assert!(view.resolving.is_none());
    }
}

fn new_zone_id(g: &Fixture<'_>, card: &str, owner: Player, zone: Zone, previous: Id) -> Id {
    let first = g.view(owner);
    let second = g.view(owner.opponent());
    let find = |view: &View| {
        let mut found = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == card && o.zone == zone);
        let moved = found.next().unwrap();
        assert!(found.next().is_none());
        assert_eq!(moved.owner, owner);
        assert_ne!(moved.id, previous);
        assert_no_private_id(view, previous);
        moved.id
    };
    let id = find(&first);
    assert_eq!(find(&second), id);
    id
}

fn pitch_negation(
    g: &mut Fixture<'_>,
    evidence: &mut Evidence,
    caster: Player,
    force: u64,
    paid: (u64, &str),
    target: Id,
    legal: &[Id],
    excluded: &[Id],
) -> (Id, Id) {
    let before = g.0.inspect().unwrap();
    let prompt = g.query_cast(caster, Id(force));
    assert_eq!(
        prompt.targets,
        legal
            .iter()
            .copied()
            .map(Target::Object)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        prompt.alternative,
        Some(AlternativePrompt::ExileCard {
            life: 0,
            candidates: vec![Id(paid.0)],
        })
    );
    assert_eq!(g.0.inspect().unwrap(), before);
    evidence.cast = Some(prompt);
    for &bad in excluded {
        g.reject(caster, g.0.revision, alternative(force, bad, pitch(paid.0)));
    }
    let action = alternative(force, target, pitch(paid.0));
    let revision = g.0.revision;
    g.reject(caster.opponent(), revision, action.clone());
    g.act(action.clone());
    g.reject(caster, revision, action);
    let view = g.view(caster);
    assert_eq!(view.state.life, [20; 2]);
    assert_eq!(view.mana, [[0; 6]; 2]);
    let answer = view.stack.last().unwrap();
    assert!(matches!(answer.kind, SpellKind::Targeted {
        target: Target::Object(id), ..
    } if id == target));
    assert_eq!(
        answer.cost_choice,
        Some(CastCostChoice::Alternative {
            payment: pitch(paid.0),
            life_paid: 0,
        })
    );
    let exiled = new_zone_id(g, paid.1, caster, Exile, Id(paid.0));
    (answer.object, exiled)
}

#[test]
fn negation_counters_the_replicate_copy_and_the_original_resolves() {
    exercise(Gate::CopyCessation, |g, evidence, active| {
        let caster = active.opponent();
        g.act(Action::CastSpell {
            spell: Id(1),
            payment: [0; 6],
        });
        let stack = g.view(active).stack;
        let bauble = stack[0].object;
        let surveil = stack[1].object;
        assert!(matches!(&stack[1].kind, SpellKind::TriggeredAbility {
            source_card, ..
        } if source_card == CHANNELER));
        g.pass();
        g.act(staged(
            Action::CastReplicate {
                spell: Id(3),
                target: Target::Object(bauble),
                times: 1,
                payment: [0, 1, 0, 1, 0, 0],
            },
            vec![use_mana(4, Mana::Blue), use_mana(5, Mana::Red)],
        ));
        let stack = g.view(active).stack;
        let original = stack[2].object;
        let replicate = stack[3].object;
        assert!(stack[3].kind.is_triggered_ability());
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget {
            original: offered,
            remaining: 1,
            targets,
            ..
        })) = g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected the replicate choice");
        };
        assert_eq!(offered.object, original);
        assert!(targets.contains(&Target::Object(surveil)));
        g.act(Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(surveil)),
            },
        });
        let copy = g.top(caster);
        assert_ne!(copy, original);
        assert_ne!(copy, replicate);
        assert!(g.view(caster).state.public_objects.iter().any(|object| {
            object.id == copy && object.spell_copy && object.card == CONSIGN && object.zone == Stack
        }));
        stack_is(g, &[bauble, surveil, original, copy]);
        g.pass();
        step(g, evidence, "before_cast");
        let (force, exiled) = pitch_negation(
            g,
            evidence,
            caster,
            6,
            (7, HYDROBLAST),
            copy,
            &[bauble, original, copy],
            &[surveil],
        );
        stack_is(g, &[bauble, surveil, original, copy, force]);
        step(g, evidence, "after_cast");

        g.pair();
        stack_is(g, &[bauble, surveil, original]);
        for observer in [active, caster] {
            let view = g.view(observer);
            assert_no_private_id(&view, copy);
            assert!(!view.state.public_objects.iter().any(|o| o.spell_copy));
            assert_eq!(public(&view, CONSIGN, Exile), 0);
            assert_eq!(public(&view, CONSIGN, Graveyard), 0);
        }
        new_zone_id(g, NEGATION, caster, Graveyard, force);
        step(g, evidence, "after_negation");

        g.pair();
        stack_is(g, &[surveil]);
        new_zone_id(g, BAUBLE, active, Graveyard, bauble);
        new_zone_id(g, CONSIGN, caster, Graveyard, original);
        step(g, evidence, "after_original");
        g.pair();
        stack_is(g, &[]);
        assert_eq!(new_zone_id(g, HYDROBLAST, caster, Exile, Id(7)), exiled);
        step(g, evidence, "after_stack");
    });
}

#[test]
fn negation_excludes_an_activated_ability_and_a_creature_spell() {
    exercise(Gate::ExcludedTargets, |g, evidence, active| {
        let caster = active.opponent();
        g.act(staged(
            Action::CastCreature {
                spell: Id(1),
                payment: UU,
            },
            vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Blue)],
        ));
        let drake = g.top(active);
        g.act(Action::ActivateArtifact {
            source: Id(4),
            target: caster,
        });
        let ability = g.top(active);
        new_zone_id(g, BAUBLE, active, Graveyard, Id(4));
        g.act(staged(
            cast(6, Target::Player(caster), RED),
            vec![use_mana(5, Mana::Red)],
        ));
        let bolt = g.top(active);
        g.pass();
        stack_is(g, &[drake, ability, bolt]);
        step(g, evidence, "before_cast");
        let (force, exiled) = pitch_negation(
            g,
            evidence,
            caster,
            7,
            (8, PITCH),
            bolt,
            &[bolt],
            &[drake, ability],
        );
        stack_is(g, &[drake, ability, bolt, force]);
        step(g, evidence, "after_cast");

        g.pair();
        stack_is(g, &[drake, ability]);
        new_zone_id(g, NEGATION, caster, Graveyard, force);
        new_zone_id(g, BOLT, active, Exile, bolt);
        assert_eq!(new_zone_id(g, PITCH, caster, Exile, Id(8)), exiled);
        step(g, evidence, "after_negation");
    });
}

#[test]
fn negation_rechecks_current_spell_type_after_the_layer_source_leaves() {
    exercise(Gate::LiveStackType, |g, evidence, active| {
        let caster = active.opponent();
        g.act(staged(
            Action::CastCreature {
                spell: Id(1),
                payment: UU,
            },
            [3, 4].map(|id| use_mana(id, Mana::Blue)).to_vec(),
        ));
        let drake = g.top(active);
        g.pass();
        let prompt = g.query_cast(caster, Id(8));
        assert_eq!(prompt.targets, [Target::Object(drake)]);
        assert_eq!(prompt.alternative, None);
        evidence.cast = Some(prompt);
        assert_eq!(
            g.view(caster).characteristics[&drake].types,
            [CardType::Artifact].into()
        );
        // The pending-mana heuristic also reads the current type.
        let decision = crate::choose_decision(
            g.game(),
            &mut mtg_policy::controlled::ControlledPolicy::new(g.0.definitions),
            &mut WorkBudget { remaining: 10000 },
        )
        .unwrap();
        assert_eq!(
            decision.action,
            Action::TapLand {
                source: Id(9),
                mana: Mana::Blue,
            }
        );
        step(g, evidence, "before_cast");
        g.bot(&staged(
            cast(8, Target::Object(drake), UUU),
            [9, 10, 11].map(|id| use_mana(id, Mana::Blue)).to_vec(),
        ));
        let force = g.top(caster);
        stack_is(g, &[drake, force]);
        step(g, evidence, "after_cast");
        g.pass();
        g.act(staged(
            Action::CastMode {
                spell: Id(2),
                mode: 1,
                target: Target::Object(Id(7)),
                payment: [0, 0, 0, 2, 0, 0],
            },
            [5, 6].map(|id| use_mana(id, Mana::Red)).to_vec(),
        ));
        let abrade = g.top(active);
        step(g, evidence, "after_reply");
        g.pair();
        stack_is(g, &[drake, force]);
        new_zone_id(g, LENS, caster, Graveyard, Id(7));
        new_zone_id(g, ABRADE, active, Graveyard, abrade);
        assert_eq!(
            g.view(caster).characteristics[&drake].types,
            [CardType::Creature].into()
        );
        step(g, evidence, "after_type_change");
        g.pair();

        stack_is(g, &[drake]);
        new_zone_id(g, NEGATION, caster, Graveyard, force);
        let after = g.view(caster);
        assert_eq!(after.state.life, [20; 2]);
        assert_eq!(public(&after, DRAKE, Exile), 0);
        assert_eq!(after.mana[caster.index()], [0; 6]);
        step(g, evidence, "after_negation");
    });
}
