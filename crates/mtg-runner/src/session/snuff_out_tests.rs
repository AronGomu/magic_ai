//! Frozen Snuff Out through ordinary Session choices and strict replay.
use super::*;
use mtg_core::CounterKind;
use mtg_core::game::{continuous::*, layers::Change};
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Snuff Out";
const BEARS: &str = "Grizzly Bears";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/snuff-out/windows.json";
const ZERO: [u16; 6] = [0; 6];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const PRINTED: [u16; 6] = [0, 0, 1, 0, 3, 0];
const TAX: [u16; 6] = [0, 0, 0, 0, 0, 1];

#[derive(Deserialize, PartialEq, Eq)]
enum Payment {
    Mana,
    Life,
    Blocked,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    caster: Vec<(String, Zone)>,
    opponent: Vec<(String, Zone)>,
    target: String,
    payment: Payment,
    alternative: bool,
    targets: Vec<String>,
    ready_targets: Option<Vec<String>>,
    end_zone: Zone,
    life: Option<i32>,
    before: Option<String>,
    response: Option<String>,
    #[serde(default)]
    off_turn: bool,
    #[serde(default)]
    tap_sea: bool,
}

fn auxiliary_definitions() -> Definitions {
    let mut defs = mtg_cards::negation_companion_definitions();
    for (name, mana, effect) in [
        (
            "Moonlace",
            Mana::Blue,
            Effect::ChangeCharacteristics {
                target_type: None,
                changes: vec![Change::Colors(Default::default())],
                duration: Duration::Indefinite,
            },
        ),
        (
            "Deathlace",
            Mana::Black,
            Effect::ChangeCharacteristics {
                target_type: None,
                changes: vec![Change::Colors([Color::Black].into())],
                duration: Duration::Indefinite,
            },
        ),
        ("Mending Touch", Mana::Green, Effect::RegeneratePermanent),
    ] {
        let mut cost = ManaCost::default();
        cost.required[mana.index()] = 1;
        defs.insert(name.into(), Definition::Instant { cost, effect });
    }
    // Only their current color and life-payment prohibition matter here.
    for (name, required, generic, size, static_abilities) in [
        ("Putrid Leech", [0, 0, 1, 0, 1, 0], 0, 2, Default::default()),
        (
            "Angel of Jubilation",
            [3, 0, 0, 0, 0, 0],
            1,
            3,
            [StaticAbility::PlayersCantPayLife].into(),
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost {
                    required,
                    generic,
                    ..Default::default()
                },
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: size,
                    toughness: size,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities,
                    ..Default::default()
                },
            },
        );
    }
    defs
}

fn setup(caster: Player) -> Vec<SetupObject> {
    let other = caster.opponent();
    vec![
        object(CARD, caster, Hand),
        object("Forest", caster, Library),
        object("Mountain", other, Library),
        object("Ponder", other, Hand),
    ]
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    caster: Player,
    active: Player,
    life: i32,
    objects: Vec<SetupObject>,
    file: &str,
) -> Fixture<'a> {
    let mut totals = [20; 2];
    totals[caster.index()] = life;
    Fixture::with_source(
        defs,
        active,
        totals,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Snuff Out v1".into(),
            file: file.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, name: &str, zone: Zone) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.card == name && o.zone == zone)
        .unwrap_or_else(|| panic!("{name} is absent from {zone:?}"))
        .id
}

fn target_names(view: &View, targets: &[Target]) -> Vec<String> {
    let mut names = targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("expected a creature target")
            };
            view.characteristics[id].name.clone()
        })
        .collect::<Vec<_>>();
    names.sort_unstable();
    names
}

fn life_cast(spell: Id, target: Id) -> Action {
    alternative(spell.0, target, AlternativePayment::PayLife)
}

fn funding(
    g: &Fixture<'_>,
    caster: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> Result<ManaPaymentPrompt, String> {
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: abilities.to_vec(),
    };
    let prompt = g.0.query_for_payment(g.0.revision, caster, query, true);
    assert_eq!(before, g.0.inspect().unwrap());
    assert_eq!(&snapshot, g.game().snapshot());
    prompt.map(|prompt| {
        let Prompt::ManaPayment(prompt) = prompt else {
            panic!("expected a funding prompt")
        };
        prompt
    })
}

fn board(g: &Fixture<'_>, caster: Player, target: Id) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let target = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == target && o.zone == Battlefield);
    let cards = |zone| {
        seats.map(|owner| {
            let mut names = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == zone)
                .map(|o| o.card.clone())
                .collect::<Vec<_>>();
            names.sort_unstable();
            names
        })
    };
    json!({
        "target_present": target.is_some(),
        "target_black": target.is_some_and(|o| view.characteristics[&o.id].colors.contains(&Color::Black)),
        "target_tapped": target.is_some_and(|o| o.tapped),
        "life": seats.map(|p| view.state.life[p.index()]),
        "graveyard": cards(Graveyard),
        "exile": cards(Exile),
        "stack_size": view.stack.len(),
    })
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, fixture_only: bool) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (view, other) in [(one, two), (two, one)] {
            for id in [Id(2), Id(3)]
                .into_iter()
                .chain(other.state.own_hand.iter().map(|o| o.id))
            {
                assert_no_private_id(view, id);
            }
        }
    }
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    let output = if fixture_only {
        "SNUFF_OUT_FIXTURE_RECORDINGS"
    } else {
        "SNUFF_OUT_RECORDINGS"
    };
    write(output, &record.case.name, &bytes);
    record
}

fn support_spell(g: &mut Fixture<'_>, actor: Player, spell: &str, target: Id) {
    let (land, mana) = match spell {
        "Moonlace" => ("Underground Sea", Mana::Blue),
        "Deathlace" => ("Swamp", Mana::Black),
        "Mending Touch" => ("Forest", Mana::Green),
        "Swords to Plowshares" => ("Plains", Mana::White),
        _ => panic!("unexpected support spell {spell}"),
    };
    let view = g.view(actor);
    let source = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == land && o.zone == Battlefield && o.controller == actor && !o.tapped)
        .unwrap();
    let mut payment = ZERO;
    payment[mana.index()] = 1;
    g.act(staged(
        cast(find(&view, spell, Hand).0, Target::Object(target), payment),
        vec![use_mana(source.id.0, mana)],
    ));
    g.pair();
}

fn run_window(defs: &Definitions, caster: Player, w: &Window, fixture_only: bool) {
    let opponent = caster.opponent();
    let mut objects = setup(caster);
    objects.extend(
        [(caster, &w.caster), (opponent, &w.opponent)]
            .into_iter()
            .flat_map(|(owner, entries)| {
                entries
                    .iter()
                    .map(move |(name, zone)| object(name, owner, *zone))
            }),
    );
    let initial_life = w.life.unwrap_or(20);
    let mut g = fixture(
        defs,
        &w.name,
        caster,
        if w.off_turn { opponent } else { caster },
        initial_life,
        objects,
        WINDOWS,
    );
    if w.off_turn {
        g.pass();
    }
    if w.tap_sea {
        let sea = find(&g.view(caster), "Underground Sea", Battlefield);
        tap(&mut g, sea.0, Mana::Blue);
    }
    let view = g.view(caster);
    let spell = find(&view, CARD, Hand);
    let target = find(&view, &w.target, Battlefield);
    assert_eq!(
        target_names(&view, &g.query_cast(caster, spell).targets),
        w.targets
    );
    let life_action = life_cast(spell, target);
    if let Some(before) = &w.before {
        g.reject(caster, g.0.revision, life_action.clone());
        support_spell(&mut g, caster, before, target);
    }

    let prompt = g.query_cast(caster, spell);
    let view = g.view(caster);
    let ready = target_names(&view, &prompt.targets);
    assert_eq!(&ready, w.ready_targets.as_ref().unwrap_or(&w.targets));
    assert_eq!(
        prompt.alternative,
        w.alternative
            .then_some(AlternativePrompt::PayLife { life: 4 })
    );
    assert_eq!(prompt.target_count, TargetCount::default());
    assert_eq!(prompt.cost.required, BLACK);
    let taxed = w.name == "taxed";
    assert_eq!(prompt.cost.generic, 3 + u16::from(taxed));
    assert_eq!(prompt.alternative_mana.generic, u16::from(taxed));
    assert!(!prompt.mana_payable);
    let mut projection =
        json!({"targets": w.targets, "ready_targets": ready, "alternative": w.alternative});
    let revision = g.0.revision;
    g.reject(
        caster,
        revision,
        alternative(spell.0, target, AlternativePayment::WithoutManaCost),
    );
    if w.payment == Payment::Blocked {
        g.reject(caster, revision, life_action);
        g.reject(
            caster,
            revision,
            cast(spell.0, Target::Object(target), ZERO),
        );
        assert_eq!(find(&g.view(caster), CARD, Hand), spell);
        g.pair();
    } else {
        let mut used = ZERO;
        let action = match w.payment {
            Payment::Mana => {
                let abilities: Vec<_> = view
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.controller == caster && o.zone == Battlefield)
                    .filter_map(|o| match o.card.as_str() {
                        "Swamp" => Some(use_mana(o.id.0, Mana::Black)),
                        "Forest" => Some(use_mana(o.id.0, Mana::Green)),
                        _ => None,
                    })
                    .collect();
                let announce = cast(spell.0, Target::Object(target), ZERO);
                let p = funding(&g, caster, &announce, &abilities).unwrap();
                assert_eq!(p.cost, prompt.cost);
                assert_eq!(p.available, PRINTED);
                used = PRINTED;
                for wrong in [ZERO, [0, 0, 0, 0, 4, 0], BLACK] {
                    g.reject(
                        caster,
                        revision,
                        staged(
                            announce.clone().with_mana_allocation(wrong).unwrap(),
                            abilities.clone(),
                        ),
                    );
                }
                staged(announce.with_mana_allocation(used).unwrap(), abilities)
            }
            Payment::Life if taxed => {
                let abilities = vec![use_mana(find(&view, "Swamp", Battlefield).0, Mana::Black)];
                let p = funding(&g, caster, &life_action, &abilities).unwrap();
                assert_eq!(p.cost, prompt.alternative_mana);
                assert_eq!(p.available, BLACK);
                g.reject(caster, revision, life_action.clone());
                used = BLACK;
                staged(
                    life_action.clone().with_mana_allocation(used).unwrap(),
                    abilities,
                )
            }
            Payment::Life => life_action.clone(),
            Payment::Blocked => unreachable!(),
        };
        g.reject(opponent, revision, action.clone());
        if revision > 0 {
            g.reject(caster, revision - 1, action.clone());
        }
        g.reject(caster, revision, life_cast(spell, Id(2)));
        g.reject(
            caster,
            revision,
            Action::CastAlternative {
                spell,
                target: Target::Player(opponent),
                alternative: AlternativePayment::PayLife,
            },
        );
        for o in
            view.state.public_objects.iter().filter(|o| {
                o.zone == Battlefield && !prompt.targets.contains(&Target::Object(o.id))
            })
        {
            g.reject(caster, revision, life_cast(spell, o.id));
        }
        g.act(action.clone());
        g.reject(caster, g.0.revision, action);
        let after = g.view(caster);
        let [stack] = &after.stack[..] else {
            panic!("expected one spell")
        };
        assert_ne!(stack.object, spell);
        assert_eq!(stack.controller, caster);
        assert_eq!(
            stack.kind,
            SpellKind::Targeted {
                target: Target::Object(target),
                effect: Effect::DestroyCreatureNotOfColor {
                    color: Color::Black,
                    can_regenerate: false
                },
            }
        );
        let paid_life = if w.payment == Payment::Life { 4 } else { 0 };
        assert_eq!(
            stack.cost_choice,
            (paid_life != 0).then_some(CastCostChoice::Alternative {
                payment: AlternativePayment::PayLife,
                life_paid: paid_life,
            })
        );
        for view in [&after, &g.view(opponent)] {
            assert_eq!(view.mana_values[&stack.object], 4);
            assert_eq!(
                view.characteristics[&stack.object].colors,
                [Color::Black].into()
            );
            assert_eq!(
                view.characteristics[&stack.object].types,
                [CardType::Instant].into()
            );
            assert_no_private_id(view, spell);
            assert_eq!(
                view.state.life[caster.index()],
                initial_life - paid_life as i32
            );
            assert_eq!(
                view.turn.as_ref().unwrap().life_lost_this_turn[caster.index()],
                paid_life != 0
            );
        }
        assert_eq!(
            after.mana[caster.index()],
            if w.tap_sea { [0, 1, 0, 0, 0, 0] } else { ZERO }
        );
        projection["cast"] = json!({
            "mana_value": after.mana_values[&stack.object], "mana_paid": used.into_iter().sum::<u16>(),
            "black_paid": used[Mana::Black.index()], "life_paid": initial_life - after.state.life[caster.index()],
            "target_controller": if after.characteristics[&target].controller == caster { "caster" } else { "opponent" },
            "stack_size": after.stack.len(),
        });
        if let Some(response) = &w.response {
            g.pass();
            support_spell(&mut g, opponent, response, target);
            assert_eq!(g.top(caster), stack.object);
            if response == "Mending Touch" {
                assert_eq!(g.view(caster).regeneration_shields[0].target, target);
            }
            projection["after_response"] = board(&g, caster, target);
        }
        g.pair();
        let view = g.view(caster);
        let destination = if w.name == "graveyard-replacement" {
            Exile
        } else {
            Graveyard
        };
        let moved = find(&view, CARD, destination);
        assert_ne!(moved, stack.object);
        if destination == Exile {
            let creature = find(&view, &w.target, Exile);
            for id in [moved, creature] {
                let exiled = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == id)
                    .unwrap();
                assert_eq!(exiled.counters.get(&CounterKind::Void), Some(&1));
            }
        }
    }
    let view = g.view(caster);
    assert!(view.stack.is_empty());
    assert_eq!(
        find(&view, &w.target, w.end_zone) == target,
        w.end_zone == Battlefield
    );
    projection["settled"] = board(&g, caster, target);
    let record = replay(&g, fixture_only);
    write(
        "SNUFF_OUT_PROJECTIONS",
        &record.case.name,
        &serde_json::to_vec(&projection).unwrap(),
    );
    if w.name == "life-off-turn" {
        let mut changed = record;
        let decision = changed
            .case
            .decisions
            .iter_mut()
            .find(|d| d.action == life_cast(spell, target))
            .unwrap();
        decision.action = alternative(spell.0, target, AlternativePayment::WithoutManaCost);
        assert!(rules::verify(&changed, defs).is_err());
    }
}

#[test]
fn paired_native_windows_and_replays() {
    let defs = mtg_cards::turn_scenario_definitions();
    let extended = auxiliary_definitions();
    if let Some(path) = std::env::var_os("SNUFF_OUT_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/snuff-out/windows.json")).unwrap();
    for w in &windows {
        let fixture_only = w
            .caster
            .iter()
            .chain(&w.opponent)
            .any(|(card, _)| !defs.contains_key(card));
        for caster in SEATS {
            run_window(
                if fixture_only { &extended } else { &defs },
                caster,
                w,
                fixture_only,
            );
        }
    }
}

#[test]
fn qualifying_swamp_can_fund_the_tax_but_life_is_still_checked_after_funding() {
    let mut defs = mtg_cards::negation_companion_definitions();
    let land = "Sacrificial pain land fixture";
    defs.insert(
        land.into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 1,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 1,
            },
        },
    );
    defs.set_continuous_effects(
        land,
        vec![StaticEffect {
            selection: Selection::Source,
            changes: vec![Change::Subtypes {
                add: ["Swamp".into()].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    for caster in SEATS {
        for life in [4, 20] {
            let opponent = caster.opponent();
            let mut objects = setup(caster);
            objects.extend([
                object(land, caster, Battlefield),
                object(BEARS, opponent, Battlefield),
                object("Thalia, Guardian of Thraben", opponent, Battlefield),
            ]);
            let mut g = fixture(
                &defs,
                &format!("tax-lock-from-{life}"),
                caster,
                caster,
                life,
                objects,
                file!(),
            );
            let view = g.view(caster);
            let spell = find(&view, CARD, Hand);
            let target = find(&view, BEARS, Battlefield);
            assert_eq!(
                g.query_cast(caster, spell).alternative,
                Some(AlternativePrompt::PayLife { life: 4 })
            );
            let action = life_cast(spell, target);
            let abilities = vec![use_mana(find(&view, land, Battlefield).0, Mana::Colorless)];
            let preview = funding(&g, caster, &action, &abilities);
            let staged = staged(action.with_mana_allocation(TAX).unwrap(), abilities);
            if life == 4 {
                assert!(preview.is_err());
                g.reject(caster, g.0.revision, staged);
                g.pair();
            } else {
                let preview = preview.unwrap();
                assert_eq!(preview.cost.generic, 1);
                assert_eq!(preview.available, TAX);
                g.act(staged);
                let paid = g.view(caster);
                assert_eq!(paid.state.life[caster.index()], 15);
                find(&paid, land, Graveyard);
                assert_eq!(
                    paid.stack[0].cost_choice,
                    Some(CastCostChoice::Alternative {
                        payment: AlternativePayment::PayLife,
                        life_paid: 4,
                    })
                );
                g.pair();
                find(&g.view(caster), BEARS, Graveyard);
            }
            replay(&g, true);
        }
    }
}

#[test]
fn spending_the_last_four_life_is_legal_for_a_human() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut objects = setup(caster);
        objects.extend([
            object("Swamp", caster, Battlefield),
            object(BEARS, opponent, Battlefield),
        ]);
        let mut g = fixture(&defs, "last-four-life", caster, caster, 4, objects, file!());
        let view = g.view(caster);
        let hand = find(&view, CARD, Hand);
        let target = find(&view, BEARS, Battlefield);
        assert_eq!(
            g.query_cast(caster, hand).alternative,
            Some(AlternativePrompt::PayLife { life: 4 })
        );
        g.act(life_cast(hand, target));
        assert_eq!(g.view(caster).progress, Progress::Winner(opponent));
        assert_eq!(g.view(caster).state.life[caster.index()], 0);
        assert_eq!(find(&g.view(caster), BEARS, Battlefield), target);
        assert_eq!(g.view(caster).stack.len(), 1);
        replay(&g, false);
    }
}

#[test]
fn ordinary_bot_uses_life_off_turn_and_passes_at_lethal_life_or_without_targets() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        for (name, life, creature, can_cast) in [
            ("bot-life", 20, BEARS, true),
            ("bot-lethal-life", 4, BEARS, false),
            ("bot-black-target", 20, "Child of Night", false),
        ] {
            let mut objects = setup(caster);
            objects.extend([
                object("Underground Sea", caster, Battlefield),
                object(creature, opponent, Battlefield),
            ]);
            let mut g = fixture(&defs, name, caster, opponent, life, objects, file!());
            g.pass();
            let view = g.view(caster);
            tap(
                &mut g,
                find(&view, "Underground Sea", Battlefield).0,
                Mana::Blue,
            );
            let hand = find(&view, CARD, Hand);
            let target = find(&view, creature, Battlefield);
            if can_cast {
                g.bot(&life_cast(hand, target));
                assert_eq!(g.view(caster).state.life[caster.index()], 16);
                g.pair();
                find(&g.view(caster), creature, Graveyard);
            } else {
                g.bot(&Action::Pass);
                assert_eq!(g.view(caster).state.life[caster.index()], life);
                assert_eq!(find(&g.view(caster), CARD, Hand), hand);
            }
            replay(&g, false);
        }
    }
}
