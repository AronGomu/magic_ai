//! Frozen Toxic Deluge through untargeted Session decisions and strict replay.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Toxic Deluge";
const BEARS: &str = "Grizzly Bears";
const WURM: &str = "Craw Wurm";
const BAUBLE: &str = "Mishra's Bauble";
const GARGOYLE: &str = "Darksteel Gargoyle";
const ALARM: &str = "Raise the Alarm";
const LATE: &str = "Ornithopter";
const COUNTER: &str = "Counterspell";
const HAND: Id = Id(1);
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];
const BLACK: [u16; 6] = [0, 0, 3, 0, 0, 0];

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Scenario {
    Zero,
    Temporal,
    Countered,
    ShortMana,
    OffTurn,
}

impl Scenario {
    fn name(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::Temporal => "temporal",
            Self::Countered => "countered",
            Self::ShortMana => "short-mana",
            Self::OffTurn => "off-turn",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: Scenario,
    life: i32,
    x: u16,
    swamps: usize,
}

fn printed_cost() -> ManaCost {
    ManaCost {
        required: [0, 0, 1, 0, 0, 0],
        generic: 2,
        ..Default::default()
    }
}

fn cast_x(spell: Id, x: u16, payment: [u16; 6]) -> Action {
    Action::CastSpellWithX { spell, x, payment }
}

fn fixture<'a>(
    defs: &'a Definitions,
    actor: Player,
    active: Player,
    name: &str,
    life: i32,
    extras: Vec<SetupObject>,
) -> Fixture<'a> {
    let mut objects = vec![object(CARD, actor, Hand)];
    for player in [actor, actor.opponent()] {
        objects.extend([
            object(BEARS, player, Battlefield),
            object(WURM, player, Battlefield),
            object("Forest", player, Library),
        ]);
    }
    objects.extend([
        object(BAUBLE, actor.opponent(), Battlefield),
        object("Ponder", actor.opponent(), Hand),
    ]);
    objects.extend(extras);
    let mut starting_life = [20; 2];
    starting_life[actor.index()] = life;
    Fixture::with_source(
        defs,
        active,
        starting_life,
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Toxic Deluge v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn id(g: &Fixture<'_>, player: Player, zone: Zone, card: &str) -> Id {
    let view = g.view(player);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.zone == zone && o.owner == player && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} in {player:?} {zone:?}"))
        .id
}

fn sources(g: &Fixture<'_>, actor: Player, card: &str, color: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == actor && o.card == card && !o.tapped)
        .map(|o| use_mana(o.id.0, color))
        .collect()
}

fn query(g: &Fixture<'_>, actor: Player, query: Query) -> Result<Prompt, String> {
    let revision = g.0.revision;
    let before = g.game().snapshot().clone();
    let frames = g.0.inspect().unwrap();
    let result = g.0.query_for_payment(revision, actor, query, true);
    assert_eq!(&before, g.game().snapshot());
    assert_eq!(frames, g.0.inspect().unwrap());
    result
}

fn funding(
    g: &Fixture<'_>,
    actor: Player,
    action: Action,
    abilities: Vec<ManaUse>,
) -> Result<ManaPaymentPrompt, String> {
    match query(
        g,
        actor,
        Query::ManaPayment {
            action: Box::new(action),
            abilities,
        },
    )? {
        Prompt::ManaPayment(prompt) => Ok(prompt),
        other => panic!("unexpected funding prompt {other:?}"),
    }
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let creatures = seats.map(|player| {
        let mut names: Vec<_> = view
            .creatures
            .iter()
            .filter_map(|creature| {
                let current = &view.characteristics[&creature.object];
                (current.zone == Battlefield && current.controller == player).then(|| {
                    let name = if current.name == "Soldier Token" {
                        "Soldier token"
                    } else {
                        &current.name
                    };
                    format!(
                        "{name}:{}/{}/{}",
                        creature.power, creature.toughness, creature.damage
                    )
                })
            })
            .collect();
        names.sort();
        names
    });
    let graveyards = seats.map(|player| {
        let mut names: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Graveyard && o.owner == player)
            .map(|o| o.card.as_str())
            .collect();
        names.sort_unstable();
        names
    });
    json!({
        "creatures": creatures,
        "graveyards": graveyards,
        "life": seats.map(|p| view.state.life[p.index()]),
        "bauble": public(&view, BAUBLE, Battlefield),
        "stack_size": view.stack.len(),
    })
}

fn export(variable: &str, name: &str, data: &[u8]) {
    if let Some(out) = std::env::var_os(variable) {
        std::fs::write(Path::new(&out).join(format!("{name}.json")), data).unwrap();
    }
}

fn replay(g: &Fixture<'_>, caster: Player, stock_definitions: bool) {
    let defs = g.0.definitions;
    let active = g.0.game.as_ref().unwrap();
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    rules::verify(&decoded, defs).unwrap();
    assert!(record.case.random_outcomes.is_empty());
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (own, opposing) in [(one, two), (two, one)] {
            for hidden in &opposing.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    let mut altered = record.clone();
    altered.checkpoints[0].observations[caster.opponent().index()]
        .state
        .life[caster.index()] += 1;
    assert!(rules::verify(&altered, defs).is_err());
    if let Some(decision) = altered.case.decisions.iter_mut().find(|decision| {
        matches!(&decision.action,
            Action::PayWithManaAbilities { action, .. }
            if matches!(action.as_ref(), Action::CastSpellWithX { .. }))
    }) {
        let Action::PayWithManaAbilities { action, .. } = &mut decision.action else {
            unreachable!();
        };
        let Action::CastSpellWithX { x, .. } = action.as_mut() else {
            unreachable!();
        };
        *x ^= 1;
        // Restore the observation so this assertion tests only changed X.
        altered.checkpoints.clone_from(&record.checkpoints);
        assert!(rules::verify(&altered, defs).is_err());
    }
    let variable = if stock_definitions {
        "DELUGE_RECORDINGS"
    } else {
        "DELUGE_FIXTURE_RECORDINGS"
    };
    export(variable, &record.case.name, &bytes);
}

fn until_cleanup(g: &mut Fixture<'_>, caster: Player) {
    let before = board(g, caster);
    for _ in 0..30 {
        let view = g.view(caster);
        let turn = view.turn.unwrap();
        if turn.number > 1 {
            return;
        }
        if turn.step == Step::End {
            assert_eq!(board(g, caster), before);
        }
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            other => panic!("unexpected cleanup decision: {other:?}"),
        }
    }
    panic!("cleanup did not finish");
}

fn run_window(defs: &Definitions, caster: Player, window: &Window) {
    let opponent = caster.opponent();
    let temporal = window.name == Scenario::Temporal;
    let countered = window.name == Scenario::Countered;
    let off_turn = window.name == Scenario::OffTurn;
    let mut extras: Vec<_> = (0..window.swamps)
        .map(|_| object("Swamp", caster, Battlefield))
        .collect();
    if temporal {
        extras.extend([
            object(ALARM, opponent, Hand),
            object(LATE, caster, Hand),
            object(GARGOYLE, opponent, Battlefield),
            object("Plains", opponent, Battlefield),
            object("Plains", opponent, Battlefield),
        ]);
    } else if countered {
        extras.extend([
            object(COUNTER, opponent, Hand),
            object("Island", opponent, Battlefield),
            object("Island", opponent, Battlefield),
        ]);
    }
    let name = window.name.name();
    let active = if off_turn { opponent } else { caster };
    let mut g = fixture(defs, caster, active, name, window.life, extras);
    if off_turn {
        g.pass();
    }
    let initial_view = g.view(caster);
    let initial_board = board(&g, caster);
    assert_no_private_id(&g.view(opponent), HAND);
    assert_eq!(initial_view.mana_values[&HAND], 3);
    assert_eq!(
        initial_view.characteristics[&HAND].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(
        initial_view.characteristics[&HAND].colors,
        [Color::Black].into()
    );
    assert!(query(&g, opponent, Query::SpellCast(HAND)).is_err());
    assert!(query(&g, caster, Query::TargetedCast(HAND)).is_err());
    let priority = g.game().priority_prompt_for_payment(caster, true).unwrap();
    assert_eq!(priority.untargeted_spells.contains(&HAND), !off_turn);
    assert!(!priority.spells.contains(&HAND));
    let prompt = match query(&g, caster, Query::SpellCast(HAND)) {
        Ok(Prompt::SpellCast(p)) if !off_turn => {
            let x = p.x.unwrap();
            assert!(x.pay_life && p.alternative.is_none());
            assert_eq!(x.maximum, window.life as u16);
            assert_eq!(p.cost, printed_cost());
            assert_eq!(x.total(&p.cost, window.x), Ok(p.cost.clone()));
            assert_eq!(x.total(&p.cost, x.maximum + 1), Err(Error::Choice));
            Some(x.maximum)
        }
        Err(_) if off_turn => None,
        other => panic!("unexpected cast prompt {other:?}"),
    };
    let uses = sources(&g, caster, "Swamp", Mana::Black);
    let announcement = cast_x(HAND, window.x, ZERO);
    let preview = funding(&g, caster, announcement.clone(), uses.clone());
    let payable = preview
        .as_ref()
        .is_ok_and(|p| p.cost.mana_payment(p.available).is_some());
    let blocked = off_turn || window.name == Scenario::ShortMana;
    assert_eq!(payable, !blocked);
    let mut projection = json!({"initial": {
        "mana_value": initial_view.mana_values[&HAND],
        "sorcery": true,
        "black": true,
        "x_maximum": prompt,
        "mana_payable": payable,
        "state": initial_board,
    }});
    let rev = g.0.revision;
    let paid = staged(cast_x(HAND, window.x, BLACK), uses.clone());
    if blocked {
        g.reject(caster, rev, paid);
        assert_eq!(board(&g, caster), initial_board);
    } else {
        assert_eq!(
            g.game().spell_cast_prompt(caster, HAND),
            Err(Error::Payment)
        );
        let empty = funding(&g, caster, announcement, vec![]).unwrap();
        assert_eq!(empty.cost, printed_cost());
        assert_eq!(empty.available, ZERO);
        assert_eq!(empty.life, Some(window.x));
        let funded = preview.unwrap();
        assert_eq!(funded.cost, empty.cost);
        assert_eq!(funded.life, empty.life);
        assert_eq!(funded.available, BLACK);
        g.reject(
            caster,
            rev,
            Action::CastSpell {
                spell: HAND,
                payment: BLACK,
            },
        );
        g.reject(
            caster,
            rev,
            staged(cast_x(HAND, window.x, ZERO), uses.clone()),
        );
        g.reject(
            caster,
            rev,
            staged(cast_x(HAND, window.life as u16 + 1, BLACK), uses),
        );
        g.reject(opponent, rev, paid.clone());
        g.reject(caster, rev + 1, paid.clone());
        g.act(paid.clone());
        g.reject(caster, g.0.revision, paid);
        g.reject(caster, g.0.revision, cast_x(HAND, window.x, BLACK));
        let view = g.view(caster);
        let [spell] = view.stack.as_slice() else {
            panic!("expected exactly one stack spell");
        };
        assert_ne!(spell.object, HAND);
        assert_eq!(spell.controller, caster);
        assert_eq!(spell.announced_x(), Some(window.x));
        assert_eq!(spell.cost_choice, None);
        assert_eq!(view.mana_values[&spell.object], 3);
        assert_eq!(view.mana, [ZERO; 2]);
        assert_eq!(
            view.state.life[caster.index()],
            window.life - i32::from(window.x)
        );
        assert_eq!(
            view.turn.unwrap().life_lost_this_turn[caster.index()],
            window.x != 0
        );
        let stack_id = spell.object;
        projection["cast"] = json!({
            "mana_value": view.mana_values[&stack_id],
            "mana_paid": BLACK.iter().sum::<u16>(),
            "x": spell.announced_x().unwrap(),
            "targets": 0,
            "state": board(&g, caster),
        });
        assert_eq!(
            projection["cast"]["state"]["creatures"],
            initial_board["creatures"]
        );
        if temporal || countered {
            g.pass();
            if temporal {
                g.act(staged(
                    Action::CastSpell {
                        spell: id(&g, opponent, Hand, ALARM),
                        payment: [2, 0, 0, 0, 0, 0],
                    },
                    sources(&g, opponent, "Plains", Mana::White),
                ));
            } else {
                g.act(staged(
                    cast(
                        id(&g, opponent, Hand, COUNTER).0,
                        Target::Object(stack_id),
                        [0, 2, 0, 0, 0, 0],
                    ),
                    sources(&g, opponent, "Island", Mana::Blue),
                ));
            }
            assert_eq!(g.view(caster).stack.len(), 2);
            g.pair();
        }
        if temporal {
            assert_eq!(public(&g.view(caster), "Soldier Token", Battlefield), 2);
            projection["before_resolution"] = board(&g, caster);
        }
        if !countered {
            g.pair();
        }
        assert_ne!(id(&g, caster, Graveyard, CARD), stack_id);
        assert_eq!(
            g.view(caster).state.life[caster.index()],
            window.life - i32::from(window.x)
        );
    }

    projection["resolved"] = board(&g, caster);
    if temporal {
        assert_eq!(
            projection["resolved"]["creatures"],
            json!([["Craw Wurm:3/1/0"], ["Craw Wurm:3/1/0"]])
        );
        assert_eq!(
            projection["resolved"]["graveyards"],
            json!([[BEARS, CARD], [GARGOYLE, BEARS, ALARM]])
        );
        assert_eq!(public(&g.view(caster), "Soldier Token", Battlefield), 0);
        g.act(Action::CastCreature {
            spell: id(&g, caster, Hand, LATE),
            payment: ZERO,
        });
        g.pair();
        projection["later"] = board(&g, caster);
        assert_eq!(
            projection["later"]["creatures"],
            json!([
                ["Craw Wurm:3/1/0", "Ornithopter:0/2/0"],
                ["Craw Wurm:3/1/0"]
            ])
        );
        until_cleanup(&mut g, caster);
        projection["cleanup"] = board(&g, caster);
        assert_eq!(
            projection["cleanup"]["creatures"],
            json!([
                ["Craw Wurm:6/4/0", "Ornithopter:0/2/0"],
                ["Craw Wurm:6/4/0"]
            ])
        );
    } else {
        assert_eq!(
            projection["resolved"]["creatures"],
            initial_board["creatures"]
        );
    }
    assert_eq!(projection["resolved"]["bauble"], 1);
    assert_eq!(projection["resolved"]["stack_size"], 0);
    replay(&g, caster, true);
    export(
        "DELUGE_PROJECTIONS",
        &format!("{name}-{caster:?}"),
        &serde_json::to_vec(&projection).unwrap(),
    );
}

#[test]
fn paired_toxic_deluge_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("DELUGE_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/toxic-deluge/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, caster, window);
        }
    }
}

#[test]
fn toxic_deluge_rechecks_life_after_funding_and_can_use_the_pool() {
    let stock = mtg_cards::turn_scenario_definitions();
    let companions = mtg_cards::negation_companion_definitions();
    for (caster, taxed) in SEATS
        .into_iter()
        .flat_map(|seat| [(seat, false), (seat, true)])
    {
        let mut extras = vec![
            object("Swamp", caster, Battlefield),
            object("Ancient Tomb", caster, Battlefield),
        ];
        let thalia = "Thalia, Guardian of Thraben";
        let (defs, name, tax) = if taxed {
            extras.extend([
                object("Swamp", caster, Battlefield),
                object(thalia, caster.opponent(), Battlefield),
            ]);
            (&companions, "taxed-funding", 1)
        } else {
            (&stock, "after-funding", 0)
        };
        let mut g = fixture(defs, caster, caster, name, 4, extras);
        let black_and_tomb = [
            sources(&g, caster, "Swamp", Mana::Black),
            sources(&g, caster, "Ancient Tomb", Mana::Colorless),
        ]
        .concat();
        let mana = [0, 0, 1 + tax, 0, 0, 2];
        assert_eq!(
            funding(&g, caster, cast_x(HAND, 3, ZERO), vec![])
                .unwrap()
                .life,
            Some(3)
        );
        assert!(funding(&g, caster, cast_x(HAND, 3, ZERO), black_and_tomb.clone()).is_err());
        g.reject(
            caster,
            g.0.revision,
            staged(cast_x(HAND, 3, mana), black_and_tomb.clone()),
        );
        let preview = funding(&g, caster, cast_x(HAND, 1, ZERO), black_and_tomb.clone()).unwrap();
        assert_eq!(preview.available, mana);
        assert_eq!(
            preview.cost,
            ManaCost {
                generic: 2 + tax,
                ..printed_cost()
            }
        );
        for ability in black_and_tomb {
            tap(&mut g, ability.source.0, ability.mana);
        }
        assert_eq!(g.view(caster).state.life[caster.index()], 2);
        let pooled = g.game().spell_cast_prompt(caster, HAND).unwrap();
        assert_eq!(pooled.x.unwrap().maximum, 2);
        assert_eq!(pooled.available, mana);
        g.act(cast_x(HAND, 1, mana));
        assert_eq!(g.view(caster).state.life[caster.index()], 1);
        g.pair();
        assert_eq!(
            board(&g, caster)["creatures"],
            json!([
                ["Craw Wurm:5/3/0", "Grizzly Bears:1/1/0"],
                ["Craw Wurm:5/3/0", "Grizzly Bears:1/1/0"]
            ]),
        );
        assert_eq!(
            public(&g.view(caster), thalia, Graveyard),
            usize::from(taxed)
        );
        replay(&g, caster, !taxed);
    }
}

#[test]
fn toxic_deluge_exact_life_is_legal_and_loses_before_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "exact-life",
            2,
            vec![object("Swamp", caster, Battlefield); 3],
        );
        let creatures = board(&g, caster)["creatures"].clone();
        let mana = sources(&g, caster, "Swamp", Mana::Black);
        assert_eq!(
            funding(&g, caster, cast_x(HAND, 2, ZERO), mana.clone())
                .unwrap()
                .life,
            Some(2)
        );
        g.act(staged(cast_x(HAND, 2, BLACK), mana));
        let view = g.view(caster);
        assert_eq!(view.state.life[caster.index()], 0);
        assert_eq!(view.progress, Progress::Winner(caster.opponent()));
        assert_eq!(view.stack[0].announced_x(), Some(2));
        assert_eq!(g.game().decision_actor(), None);
        assert_eq!(board(&g, caster)["creatures"], creatures);
        replay(&g, caster, true);
    }
}

#[test]
fn toxic_deluge_bot_stages_a_useful_nonlethal_sweep() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let mut extras = vec![object("Swamp", caster, Battlefield); 3];
        extras.push(object(GARGOYLE, caster.opponent(), Battlefield));
        let mut g = fixture(&defs, caster, caster, "bot", 6, extras);
        let mana = sources(&g, caster, "Swamp", Mana::Black);
        g.bot(&staged(cast_x(HAND, 3, BLACK), mana));
        g.pair();
        assert_eq!(g.view(caster).state.life[caster.index()], 3);
        assert_eq!(public(&g.view(caster), GARGOYLE, Graveyard), 1);
        replay(&g, caster, true);
    }
}

#[test]
fn toxic_deluge_zero_life_payment_remains_available_under_a_prohibition() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let restriction = "Life payment prohibition fixture";
    defs.insert(
        restriction.into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::PlayersCantPayLife].into(),
            cast_triggers: vec![],
            enter_triggers: vec![],
        },
    );
    for caster in SEATS {
        let mut extras = vec![object("Swamp", caster, Battlefield); 3];
        extras.push(object(restriction, caster.opponent(), Battlefield));
        let mut g = fixture(&defs, caster, caster, "life-prohibited", 6, extras);
        let Prompt::SpellCast(p) = query(&g, caster, Query::SpellCast(HAND)).unwrap() else {
            panic!("expected spell cast prompt");
        };
        assert_eq!(p.x.unwrap().maximum, 0);
        let mana = sources(&g, caster, "Swamp", Mana::Black);
        assert!(funding(&g, caster, cast_x(HAND, 1, ZERO), mana.clone()).is_err());
        g.reject(
            caster,
            g.0.revision,
            staged(cast_x(HAND, 1, BLACK), mana.clone()),
        );
        let before = board(&g, caster);
        g.act(staged(cast_x(HAND, 0, BLACK), mana));
        g.pair();
        assert_eq!(board(&g, caster)["creatures"], before["creatures"]);
        assert_eq!(board(&g, caster)["life"], before["life"]);
        replay(&g, caster, false);
    }
}

#[test]
fn toxic_deluge_keeps_nonzero_x_when_cast_without_paying_mana() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let producer = "Free card copy fixture";
    defs.insert(
        producer.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for caster in SEATS {
        let mut g = fixture(
            &defs,
            caster,
            caster.opponent(),
            "free-copy-cast",
            6,
            vec![
                object(producer, caster, Hand),
                object(CARD, caster, Graveyard),
            ],
        );
        let original = id(&g, caster, Graveyard, CARD);
        g.pass();
        g.act(cast(
            id(&g, caster, Hand, producer).0,
            Target::Object(original),
            ZERO,
        ));
        g.pair();
        let Some(ResolutionPrompt::CastCardCopy(p)) = g.game().resolution_prompt(caster).unwrap()
        else {
            panic!("expected free cast permission");
        };
        let Some(ResolutionCastOptions::Untargeted(cost)) = p.options.as_ref() else {
            panic!("expected untargeted casting option");
        };
        let x = cost.x.unwrap();
        assert!(p.without_mana_cost && x.pay_life && cost.cost.is_zero());
        assert_eq!(x.maximum, 6);
        let choose = |x| Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(cast_x(p.copy, x, ZERO))),
            },
        };
        g.reject(caster, g.0.revision, choose(7));
        g.act(choose(2));
        let view = g.view(caster);
        let spell = &view.stack[0];
        assert_eq!(spell.cost_choice, Some(CastCostChoice::WithoutManaCost));
        assert_eq!(spell.announced_x(), Some(2));
        assert_eq!(view.mana_values[&spell.object], 3);
        assert_eq!(view.state.life[caster.index()], 4);
        g.pair();
        assert_eq!(id(&g, caster, Graveyard, CARD), original);
        assert_eq!(public(&g.view(caster), BEARS, Graveyard), 2);
        replay(&g, caster, false);
    }
}

#[test]
fn toxic_deluge_uses_current_creatures_at_resolution() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let vehicle = "Crew vehicle fixture";
    defs.insert(
        vehicle.into(),
        Definition::Vehicle {
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 4,
                toughness: 4,
            },
            crew: 2,
            ability: None,
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut extras = vec![object("Swamp", caster, Battlefield); 3];
        extras.extend([
            object(vehicle, caster, Battlefield),
            object(vehicle, opponent, Battlefield),
        ]);
        let mut g = fixture(&defs, caster, caster, "current-types", 6, extras);
        let early = id(&g, caster, Battlefield, vehicle);
        let late = id(&g, opponent, Battlefield, vehicle);
        g.act(staged(
            cast_x(HAND, 2, BLACK),
            sources(&g, caster, "Swamp", Mana::Black),
        ));
        g.act(Action::Crew {
            source: early,
            creatures: vec![id(&g, caster, Battlefield, WURM)],
        });
        g.pair();
        assert_eq!(g.view(caster).characteristics[&early].stats, Some((4, 4)));
        g.pair();
        let view = g.view(caster);
        assert_eq!(view.characteristics[&early].stats, Some((2, 2)));
        assert!(
            !view.characteristics[&late]
                .types
                .contains(&CardType::Creature)
        );
        g.pass();
        g.act(Action::Crew {
            source: late,
            creatures: vec![id(&g, opponent, Battlefield, WURM)],
        });
        g.pair();
        let view = g.view(caster);
        assert_eq!(view.characteristics[&early].stats, Some((2, 2)));
        assert_eq!(view.characteristics[&late].stats, Some((4, 4)));
        replay(&g, caster, false);
    }
}

#[test]
fn toxic_deluge_stack_copy_keeps_x_without_paying_life_again() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let copier = "Stack copy fixture";
    defs.insert(
        copier.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut extras = vec![object("Swamp", caster, Battlefield); 3];
        extras.push(object(copier, opponent, Hand));
        let mut g = fixture(&defs, caster, caster, "stack-copy", 6, extras);
        g.act(staged(
            cast_x(HAND, 1, BLACK),
            sources(&g, caster, "Swamp", Mana::Black),
        ));
        let original = g.top(caster);
        g.pass();
        g.act(cast(
            id(&g, opponent, Hand, copier).0,
            Target::Object(original),
            ZERO,
        ));
        g.pair();
        let view = g.view(opponent);
        let [printed, copy] = view.stack.as_slice() else {
            panic!("expected original and copy");
        };
        assert_eq!(printed.object, original);
        assert_ne!(copy.object, original);
        assert_eq!(copy.controller, opponent);
        assert_eq!(copy.announced_x(), Some(1));
        assert_eq!(view.mana_values[&copy.object], 3);
        assert_eq!(view.state.life[opponent.index()], 20);
        g.pair();
        assert_eq!(public(&g.view(caster), BEARS, Battlefield), 2);
        g.pair();
        assert_eq!(public(&g.view(caster), BEARS, Graveyard), 2);
        assert_eq!(g.view(caster).state.life[caster.index()], 5);
        replay(&g, caster, false);
    }
}

#[test]
fn toxic_deluge_preserves_the_full_announced_range_in_the_stat_modifier() {
    use mtg_core::game::{continuous::StaticEffect, layers::Change};

    let mut defs = mtg_cards::turn_scenario_definitions();
    let big = "Large creature fixture";
    let large = i16::MAX;
    defs.insert(
        big.into(),
        Definition::Creature {
            additional_types: Default::default(),
            abilities: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: large,
                toughness: large,
            },
            keywords: Default::default(),
        },
    );
    defs.set_continuous_effects(
        big,
        vec![StaticEffect {
            selection: continuous::Selection::Source,
            changes: vec![Change::ModifyStats(large, large)],
        }],
    )
    .unwrap();
    for caster in SEATS {
        let mut extras = vec![object("Swamp", caster, Battlefield); 3];
        extras.push(object(big, caster.opponent(), Battlefield));
        let mut g = fixture(&defs, caster, caster, "wide-x", 70_000, extras);
        let big_id = id(&g, caster.opponent(), Battlefield, big);
        assert_eq!(
            g.view(caster).characteristics[&big_id].stats,
            Some((65_534, 65_534))
        );
        let Prompt::SpellCast(prompt) = query(&g, caster, Query::SpellCast(HAND)).unwrap() else {
            panic!("expected spell cast prompt");
        };
        assert_eq!(prompt.x.unwrap().maximum, u16::MAX);
        g.act(staged(
            cast_x(HAND, u16::MAX, BLACK),
            sources(&g, caster, "Swamp", Mana::Black),
        ));
        g.pair();
        assert_eq!(public(&g.view(caster), big, Graveyard), 1);
        assert_eq!(g.view(caster).state.life[caster.index()], 4_465);
        replay(&g, caster, false);
    }
}
