//! Elemental Blasts through the ordinary Session and its replay boundary.
use super::*;
use mtg_core::game::continuous::{Selection, StaticEffect};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

const PAINTER: &str = "Painter's Servant";
const SWORDS: &str = "Swords to Plowshares";
const TALENT: &str = "Stormchaser's Talent";
const CHANNELER: &str = "Dragon's Rage Channeler";
const COUNTERSPELL: &str = "Counterspell";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const WHITE: [u16; 6] = [1, 0, 0, 0, 0, 0];
const TWO_WHITE: [u16; 6] = [2, 0, 0, 0, 0, 0];
const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];

struct Blast {
    card: &'static str,
    land: &'static str,
    mana: Mana,
    color: Color,
    target_color: Color,
    target_color_field: &'static str,
    evidence_env: &'static str,
}

const RED_BLAST: Blast = Blast {
    card: "Red Elemental Blast",
    land: "Mountain",
    mana: Mana::Red,
    color: Color::Red,
    target_color: Color::Blue,
    target_color_field: "target_blue",
    evidence_env: "RED_ELEMENTAL_BLAST",
};
const BLUE_BLAST: Blast = Blast {
    card: "Blue Elemental Blast",
    land: "Island",
    mana: Mana::Blue,
    color: Color::Blue,
    target_color: Color::Red,
    target_color_field: "target_red",
    evidence_env: "BLUE_ELEMENTAL_BLAST",
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    card: Option<String>,
    mode: usize,
    target: String,
    final_zone: Zone,
    #[serde(default)]
    blocked: bool,
    #[serde(default)]
    own_target: bool,
    #[serde(default)]
    painter: bool,
    #[serde(default)]
    counterspell: bool,
    exile: Option<String>,
    alternate_target: Option<String>,
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn public_state(view: &View, caster: Player) -> Value {
    let roles = [caster, caster.opponent()];
    let names = |zone| {
        roles.map(|owner| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "battlefield": names(Battlefield),
        "graveyard": names(Graveyard),
        "exile": names(Exile),
        "life": roles.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len()
    })
}

fn record(g: &Fixture<'_>, family: &Blast, name: &str, cast_blast: bool) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(recording, decoded);
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert!(recording.case.random_outcomes.is_empty());
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        for seat in SEATS {
            let own = &checkpoint.observations[seat.index()];
            let other = &checkpoint.observations[seat.opponent().index()];
            assert_eq!(own.stack, other.stack);
            assert_eq!(own.state.public_objects, other.state.public_objects);
            assert!(
                own.state
                    .public_objects
                    .iter()
                    .all(|o| !matches!(o.zone, Hand | Library))
            );
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    if cast_blast {
        let mut tampered = recording;
        let mode = tampered
            .case
            .decisions
            .iter_mut()
            .find_map(|decision| match &mut decision.action {
                Action::PayWithManaAbilities { action, .. } => match action.as_mut() {
                    Action::CastMode { mode, .. } => Some(mode),
                    _ => None,
                },
                _ => None,
            })
            .unwrap();
        *mode = 1 - *mode;
        assert!(rules::verify(&tampered, defs).is_err());
    }
    export(&format!("{}_RECORDINGS", family.evidence_env), name, &bytes);
}

fn run_window(defs: &Definitions, family: &Blast, window: &Window, caster: Player, bot: bool) {
    let opponent = caster.opponent();
    let owner = if window.own_target { caster } else { opponent };
    let mode = window.mode;
    let counter = mode == 0;
    let blast = window.card.as_deref().unwrap_or(family.card);
    let name = format!(
        "{}{}-{caster:?}",
        if bot { "bot-" } else { "" },
        window.name
    );
    let mut objects = vec![];
    let mut add = |card, owner, zone| {
        objects.push(object(card, owner, zone));
        Id(objects.len() as u64)
    };
    let spell = add(blast, caster, Hand);
    let mana_land = add(family.land, caster, Battlefield);
    let target = add(
        &window.target,
        owner,
        if counter { Hand } else { Battlefield },
    );
    let target_funding = match (counter, window.target.as_str()) {
        (true, TALENT) => Some(use_mana(add("Island", owner, Battlefield).0, Mana::Blue)),
        (true, CHANNELER) => Some(use_mana(add("Mountain", owner, Battlefield).0, Mana::Red)),
        _ => None,
    };
    let painter = window.painter.then(|| {
        let painter = add(PAINTER, opponent, Hand);
        let plains = [
            add("Plains", opponent, Battlefield),
            add("Plains", opponent, Battlefield),
        ];
        (painter, plains)
    });
    let response = window.exile.as_ref().map(|_| {
        let swords = add(SWORDS, opponent, Hand);
        let plains = add("Plains", opponent, Battlefield);
        (swords, plains)
    });
    let counterspell = window.counterspell.then(|| {
        let spell = add(COUNTERSPELL, opponent, Hand);
        let sources = [
            add("Island", opponent, Battlefield),
            add("Island", opponent, Battlefield),
        ];
        (spell, sources)
    });
    let alternate_target = window
        .alternate_target
        .as_deref()
        .map(|card| add(card, owner, Battlefield));
    let hidden = add("Swamp", opponent, Hand);
    for seat in SEATS {
        add("Plains", seat, Library);
    }
    let mut g = Fixture::with_source(
        defs,
        owner,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: format!("C03 {} windows v1", family.card),
            file: file!().into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let painter = painter.map(|(hand, plains)| {
        g.act(staged(
            Action::CastCreature {
                spell: hand,
                payment: TWO_WHITE,
            },
            plains
                .map(|source| use_mana(source.0, Mana::White))
                .to_vec(),
        ));
        g.pair();
        g.view(caster)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.zone == Battlefield && o.card == PAINTER)
            .unwrap()
            .id
    });
    let target = if counter {
        match target_funding {
            Some(source) => {
                let mut payment = [0; 6];
                payment[source.mana.index()] = 1;
                let action = if window.target == CHANNELER {
                    Action::CastCreature {
                        spell: target,
                        payment,
                    }
                } else {
                    Action::CastSpell {
                        spell: target,
                        payment,
                    }
                };
                g.act(staged(action, vec![source]));
            }
            None => g.act(Action::CastSpell {
                spell: target,
                payment: [0; 6],
            }),
        }
        g.top(caster)
    } else {
        target
    };
    if owner != caster {
        g.pass();
    }

    let revision = g.0.revision;
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let query = |query| g.0.query_for_payment(revision, caster, query, true);
    for (rev, actor) in [(revision + 1, caster), (revision, opponent)] {
        assert!(
            g.0.query_for_payment(rev, actor, Query::Modal(spell), true)
                .is_err()
        );
    }
    let Prompt::Modal(modal) = query(Query::Modal(spell)).unwrap() else {
        panic!("expected modal prompt");
    };
    assert_eq!((modal.actor, modal.spell), (caster, spell));
    let modes: Vec<_> = modal.modes.iter().map(|mode| mode.index).collect();
    assert_eq!(modes.contains(&mode), !window.blocked, "{name}");
    let priority = g.game().priority_prompt_for_payment(caster, true).unwrap();
    assert_eq!(priority.modal_spells.contains(&spell), !modes.is_empty());
    assert!(
        !g.game()
            .priority_prompt(caster)
            .unwrap()
            .modal_spells
            .contains(&spell)
    );

    let view = g.view(caster);
    assert_eq!(view.mana_values[&spell], 1);
    assert_eq!(
        view.characteristics[&spell].types,
        [CardType::Instant].into()
    );
    let mut colors = BTreeSet::from([family.color]);
    if window.painter {
        colors.insert(family.target_color);
    }
    assert_eq!(view.characteristics[&spell].colors, colors);
    assert_no_private_id(&g.view(opponent), spell);
    assert_no_private_id(&view, hidden);
    let has_color = |view: &View| {
        view.characteristics
            .get(&target)
            .is_some_and(|c| c.colors.contains(&family.target_color))
    };
    let printed_color_matches = match family.target_color {
        Color::Blue => matches!(window.target.as_str(), TALENT | "Gilded Drake"),
        Color::Red => matches!(window.target.as_str(), CHANNELER | "Goblin Piker"),
        _ => unreachable!(),
    };
    assert_eq!(has_color(&view), window.painter || printed_color_matches);
    let mut payment = [0; 6];
    payment[family.mana.index()] = 1;
    let cost = ManaCost {
        required: payment,
        ..Default::default()
    };
    let candidates = [0, 1].map(|mode| {
        let Prompt::ModeCast {
            mode: offered,
            cast,
        } = query(Query::ModeCast { spell, mode }).unwrap()
        else {
            panic!("expected mode target prompt");
        };
        assert_eq!((offered, cast.actor, cast.spell), (mode, caster, spell));
        assert_eq!(
            (&cast.cost, cast.available, cast.mana_payable),
            (&cost, [0; 6], false)
        );
        assert!(cast.alternative.is_none());
        cast.targets
    });
    assert_eq!(
        candidates[mode].contains(&Target::Object(target)),
        !window.blocked
    );
    assert!(!candidates[1 - mode].contains(&Target::Object(target)));
    if let Some(other) = alternate_target {
        assert_eq!(
            candidates[1].contains(&Target::Object(other)),
            view.characteristics[&other]
                .colors
                .contains(&family.target_color)
        );
    }
    let targets = candidates.map(|group| {
        let mut names: Vec<_> = group
            .iter()
            .map(|target| {
                let Target::Object(id) = target else {
                    panic!("unexpected player target")
                };
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == *id)
                    .unwrap()
                    .card
                    .as_str()
            })
            .collect();
        names.sort_unstable();
        names
    });
    let mut projection = json!({"initial": {"mana_value": 1, "modes": modes, "targets": targets}});
    let announce = |mode, target, payment| Action::CastMode {
        spell,
        mode,
        target,
        payment,
    };
    let announced = announce(mode, Target::Object(target), [0; 6]);
    let uses = vec![use_mana(mana_land.0, family.mana)];
    let fund = |g: &Fixture<'_>, action: Action, abilities| {
        g.0.query_for_payment(
            revision,
            caster,
            Query::ManaPayment {
                action: Box::new(action),
                abilities,
            },
            true,
        )
    };
    let mut invalid_targets = vec![
        announce(1 - mode, Target::Object(target), payment),
        announce(mode, Target::Player(opponent), payment),
        announce(mode, Target::Object(hidden), payment),
    ];
    if !counter
        && let Some(other) = alternate_target
        && !view.characteristics[&other]
            .colors
            .contains(&family.target_color)
    {
        invalid_targets.push(announce(mode, Target::Object(other), payment));
    }
    for invalid in invalid_targets {
        assert_eq!(
            fund(&g, invalid.clone(), uses.clone()),
            Err(Error::Target.to_string())
        );
        g.reject(caster, revision, staged(invalid, uses.clone()));
    }
    if window.blocked {
        assert_eq!(
            fund(&g, announced.clone(), uses.clone()),
            Err(Error::Target.to_string())
        );
        g.reject(
            caster,
            revision,
            staged(announce(mode, Target::Object(target), payment), uses),
        );
        if bot {
            g.bot(&Action::Pass);
        }
    } else {
        for (abilities, available) in [(vec![], [0; 6]), (uses.clone(), payment)] {
            let Prompt::ManaPayment(prompt) = fund(&g, announced.clone(), abilities).unwrap()
            else {
                panic!("expected payment after a legal announcement");
            };
            assert_eq!(
                (prompt.actor, prompt.cost, prompt.available),
                (caster, cost.clone(), available)
            );
        }
        assert_eq!(g.0.inspect().unwrap(), before);
        assert_eq!(g.game().snapshot(), &snapshot);
        let action = staged(
            announced.clone().with_mana_allocation(payment).unwrap(),
            uses.clone(),
        );
        g.reject(caster, revision + 1, action.clone());
        g.reject(opponent, revision, action.clone());
        let wrong_mana = if family.mana == Mana::Blue { RED } else { BLUE };
        g.reject(
            caster,
            revision,
            staged(
                announce(mode, Target::Object(target), wrong_mana),
                uses.clone(),
            ),
        );
        g.reject(caster, revision, staged(announced, uses));
        if bot {
            g.bot(&action);
        } else {
            g.act(action);
        }
        let after = g.view(caster);
        let cast = after.stack.last().unwrap();
        assert_ne!(cast.object, spell);
        assert_eq!(cast.controller, caster);
        assert!(
            matches!(cast.kind, SpellKind::Modal { mode: chosen, target: Target::Object(id), .. }
            if (chosen, id) == (mode, target))
        );
        assert_eq!(after.stack, g.view(opponent).stack);
        assert_eq!(after.mana[caster.index()], [0; 6]);
        assert!(!after.state.own_hand.iter().any(|o| o.id == spell));
        projection["cast"] = json!({
            "mode": mode,
            "target": window.target,
            (family.target_color_field): has_color(&after),
            "mana_paid": 1 - after.mana[caster.index()][family.mana.index()],
            "stack_size": after.stack.len()
        });
        let blast_id = cast.object;
        if let Some((swords, plains)) = response {
            g.pass();
            let response_target = if window.exile.as_deref() == Some(PAINTER) {
                painter.unwrap()
            } else {
                target
            };
            g.act(staged(
                super::cast(swords.0, Target::Object(response_target), WHITE),
                vec![use_mana(plains.0, Mana::White)],
            ));
            g.pair();
        }
        if let Some((counter, islands)) = counterspell {
            g.pass();
            g.act(staged(
                super::cast(counter.0, Target::Object(target), TWO_BLUE),
                islands
                    .map(|source| use_mana(source.0, Mana::Blue))
                    .to_vec(),
            ));
            g.pair();
        }
        let before_resolution = g.view(caster);
        assert_eq!(before_resolution.stack.last().unwrap().object, blast_id);
        assert_eq!(
            has_color(&before_resolution),
            has_color(&after) && window.exile.is_none() && !window.counterspell
        );
        projection["before_resolution"] = json!({
            (family.target_color_field): has_color(&before_resolution),
            "target_present": before_resolution.state.public_objects.iter().any(|o| o.id == target),
            "stack_size": before_resolution.stack.len()
        });
        g.pair();
        assert!(g.view(caster).state.public_objects.iter().any(|o| {
            o.card == blast && o.owner == caster && o.zone == Graveyard && o.id != blast_id
        }));
    }
    if !g.view(caster).stack.is_empty() {
        g.pair();
    }
    let final_view = g.view(caster);
    assert!(final_view.stack.is_empty());
    let surviving_target = final_view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == window.target && o.owner == owner && o.zone == window.final_zone)
        .unwrap_or_else(|| panic!("unexpected target outcome in {name}"));
    assert_eq!(
        surviving_target.id == target,
        !counter && window.final_zone == Battlefield
    );
    if let Some(alternate_target) = alternate_target {
        assert!(
            final_view
                .state
                .public_objects
                .iter()
                .any(|o| o.id == alternate_target && o.zone == Battlefield)
        );
    }
    assert_eq!(
        final_view.state.own_hand.iter().any(|o| o.id == spell),
        window.blocked
    );
    assert_eq!(
        final_view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == mana_land)
            .unwrap()
            .tapped,
        !window.blocked
    );
    projection["final"] = public_state(&final_view, caster);
    if !bot {
        export(
            &format!("{}_PROJECTIONS", family.evidence_env),
            &name,
            &serde_json::to_vec_pretty(&projection).unwrap(),
        );
    }
    record(&g, family, &name, !window.blocked);
}

const RED_WINDOWS: &str = include_str!("../../../../fixtures/red-elemental-blast/windows.json");
const BLUE_WINDOWS: &str = include_str!("../../../../fixtures/blue-elemental-blast/windows.json");

fn run_windows(defs: &Definitions, family: &Blast, windows: &str, bot: bool) {
    for window in serde_json::from_str::<Vec<Window>>(windows).unwrap() {
        if bot
            && (window.own_target
                || window.painter
                || window.card.is_some()
                || window.exile.is_some()
                || window.counterspell)
        {
            continue;
        }
        for caster in SEATS {
            run_window(defs, family, &window, caster, bot);
        }
    }
}

#[test]
fn red_elemental_blast_modal_windows_replay_in_both_seats() {
    run_windows(
        &mtg_cards::negation_pitch_color_definitions(),
        &RED_BLAST,
        RED_WINDOWS,
        false,
    );
}

#[test]
fn red_elemental_blast_bot_funds_useful_modes_and_passes_without_blue() {
    run_windows(
        &mtg_cards::turn_scenario_definitions(),
        &RED_BLAST,
        RED_WINDOWS,
        true,
    );
}

#[test]
fn blue_elemental_blast_modal_windows_replay_in_both_seats() {
    let mut defs = mtg_cards::negation_pitch_color_definitions();
    defs.set_continuous_effects(
        PAINTER,
        vec![StaticEffect {
            selection: Selection::AllObjects,
            changes: vec![layers::Change::AddColors([Color::Red].into())],
        }],
    )
    .unwrap();
    run_windows(&defs, &BLUE_BLAST, BLUE_WINDOWS, false);
}

#[test]
fn blue_elemental_blast_bot_funds_useful_modes_and_passes_without_red() {
    run_windows(
        &mtg_cards::turn_scenario_definitions(),
        &BLUE_BLAST,
        BLUE_WINDOWS,
        true,
    );
}

#[test]
fn blue_elemental_blast_excludes_abilities_from_red_sources() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let name = format!("red-source-ability-{caster:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            opponent,
            [20; 2],
            vec![
                object(BLUE_BLAST.card, caster, Hand),
                object("Island", caster, Battlefield),
                object(CHANNELER, opponent, Battlefield),
                object("Mishra's Bauble", opponent, Hand),
                object("Forest", opponent, Library),
            ],
        );
        g.act(Action::CastSpell {
            spell: Id(4),
            payment: [0; 6],
        });
        g.pass();
        let view = g.view(caster);
        let trigger = view.stack.last().unwrap();
        assert!(trigger.kind.is_ability());
        assert_eq!(view.characteristics[&Id(3)].colors, [Color::Red].into());
        let revision = g.0.revision;
        let Prompt::Modal(prompt) =
            g.0.query_for_payment(revision, caster, Query::Modal(Id(1)), true)
                .unwrap()
        else {
            panic!("expected modal prompt");
        };
        assert_eq!(
            prompt
                .modes
                .iter()
                .map(|mode| mode.index)
                .collect::<Vec<_>>(),
            [1]
        );
        g.reject(
            caster,
            revision,
            staged(
                Action::CastMode {
                    spell: Id(1),
                    mode: 0,
                    target: Target::Object(trigger.object),
                    payment: BLUE,
                },
                vec![use_mana(2, Mana::Blue)],
            ),
        );
        record(&g, &BLUE_BLAST, &name, false);
    }
}
