//! Exercise the printed cast, damage batch, and copy semantics through Session.
use super::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

const FIRE_MAGIC: &str = "Fire Magic";
const TWINCAST: &str = "Twincast";
const WINDOWS: &str = "fixtures/fire-magic/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
struct Window {
    name: String,
    mode: usize,
    mountains: u16,
    #[serde(default)]
    twincast: bool,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
}

fn mana(color: Mana, count: u16) -> [u16; 6] {
    let mut pool = [0; 6];
    pool[color.index()] = count;
    pool
}

fn creature(power: i16, toughness: i16, required: [u16; 6], generic: u16) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost {
            required,
            generic,
            ..Default::default()
        },
        stats: Stats::Fixed { power, toughness },
        keywords: Default::default(),
        abilities: Default::default(),
    }
}

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Native companions use only these relevant printed characteristics and clauses.
    let mut electromancer = creature(2, 2, [0, 1, 0, 1, 0, 0], 0);
    let Definition::Creature { abilities, .. } = &mut electromancer else {
        unreachable!()
    };
    abilities
        .static_abilities
        .insert(StaticAbility::ModifySpellCost {
            player: SpellCostPlayer::Controller,
            change: GenericCostChange::Reduce(1),
        });
    let mut myr = creature(0, 1, [0; 6], 3);
    let Definition::Creature {
        additional_types,
        keywords,
        ..
    } = &mut myr
    else {
        unreachable!()
    };
    additional_types.insert(CardType::Artifact);
    keywords.insert(Keyword::Indestructible);
    defs.extend_disjoint(&Definitions::from([
        (
            "Savannah Lions".into(),
            creature(2, 1, mana(Mana::White, 1), 0),
        ),
        (
            "Centaur Courser".into(),
            creature(3, 3, mana(Mana::Green, 1), 2),
        ),
        (
            "Rumbling Baloth".into(),
            creature(4, 4, mana(Mana::Green, 2), 2),
        ),
        (
            "Invisible Stalker".into(),
            creature(1, 1, mana(Mana::Blue, 1), 1),
        ),
        (
            "Burrenton Forge-Tender".into(),
            creature(1, 1, mana(Mana::White, 1), 0),
        ),
        ("Goblin Electromancer".into(), electromancer),
        ("Darksteel Myr".into(), myr),
        (
            TWINCAST.into(),
            Definition::Instant {
                cost: ManaCost {
                    required: mana(Mana::Blue, 2),
                    ..Default::default()
                },
                effect: Effect::CopyInstantOrSorcery {
                    count: 1,
                    may_choose_new_targets: true,
                },
            },
        ),
    ]))
    .unwrap();
    defs.set_targeting_restrictions("Invisible Stalker", vec![TargetingRestriction::Hexproof])
        .unwrap();
    defs.set_targeting_restrictions(
        "Burrenton Forge-Tender",
        vec![TargetingRestriction::ProtectionFromColors(
            [Color::Red].into(),
        )],
    )
    .unwrap();
    defs
}

fn hand(g: &Fixture<'_>, actor: Player, name: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == name)
        .unwrap()
        .id
}

fn land_uses(g: &Fixture<'_>, actor: Player, name: &str, color: Mana) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == name && o.controller == actor && o.zone == Battlefield && !o.tapped)
        .map(|o| use_mana(o.id.0, color))
        .collect()
}

fn announce(spell: Id, mode: usize) -> Action {
    Action::CastTiered {
        spell,
        mode,
        payment: [0; 6],
    }
}

fn funded(action: Action, payment: [u16; 6], abilities: Vec<ManaUse>) -> Action {
    staged(action.with_mana_allocation(payment).unwrap(), abilities)
}

fn payment_prompt(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    uses: &[ManaUse],
) -> ManaPaymentPrompt {
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let Prompt::ManaPayment(p) =
        g.0.query_for_payment(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(action.clone()),
                abilities: uses.to_vec(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected mana payment");
    };
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        before
    );
    assert_eq!(p.actor, actor);
    p
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    assert_eq!(
        serde_json::from_slice::<rules::Recording>(&bytes).unwrap(),
        record
    );
    rules::verify(&record, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert!(record.case.random_outcomes.is_empty());
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        for viewer in SEATS {
            let own = &checkpoint.observations[viewer.index()];
            let other = &checkpoint.observations[viewer.opponent().index()];
            assert_eq!(own.state.public_objects, other.state.public_objects);
            assert!(
                own.state
                    .public_objects
                    .iter()
                    .all(|o| o.zone != Library && o.zone != Hand)
            );
            for hidden in &other.state.own_hand {
                assert!(!own.characteristics.contains_key(&hidden.id));
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    if let Some(dir) = std::env::var_os("FIRE_MAGIC_RECORDINGS") {
        std::fs::write(
            PathBuf::from(dir).join(format!("{}.json", record.case.name)),
            bytes,
        )
        .unwrap();
    }
    record
}

fn public_state(view: &View, caster: Player) -> Value {
    let seats = [caster, caster.opponent()];
    let names = |zone| {
        seats.map(|owner| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == zone)
                .map(|o| o.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    let marked = seats.map(|owner| {
        view.state
            .public_objects
            .iter()
            .filter(|o| o.owner == owner && o.zone == Battlefield)
            .filter_map(|o| {
                let creature = view
                    .creatures
                    .iter()
                    .find(|c| c.object == o.id && c.damage != 0)?;
                Some((o.card.as_str(), creature.damage))
            })
            .collect::<BTreeMap<_, _>>()
    });
    json!({
        "battlefield": names(Battlefield), "graveyard": names(Graveyard), "exile": names(Exile),
        "marked": marked, "life": seats.map(|p| view.state.life[p.index()])
    })
}

fn spell_state(view: &View, spell: &Spell) -> Value {
    let SpellKind::Tiered { name, .. } = &spell.kind else {
        panic!("expected the selected tier");
    };
    json!({ "mode": name, "mana_value": view.mana_values[&spell.object], "targets": 0 })
}

fn native_window(defs: &Definitions, window: &Window, a: Player) {
    let b = a.opponent();
    let name = format!("{}-{a:?}", window.name);
    let mut objects = vec![
        object(FIRE_MAGIC, a, Hand),
        object("Lightning Bolt", b, Hand),
        object("Swamp", a, Library),
        object("Plains", b, Library),
        object("Forest", b, Battlefield),
    ];
    objects.extend(std::iter::repeat_n(
        object("Mountain", a, Battlefield),
        usize::from(window.mountains),
    ));
    for (owner, cards) in [
        (a, &window.caster_battlefield),
        (b, &window.opponent_battlefield),
    ] {
        objects.extend(cards.iter().map(|c| object(c, owner, Battlefield)));
    }
    if window.twincast {
        objects.extend([
            object(TWINCAST, b, Hand),
            object("Island", b, Battlefield),
            object("Island", b, Battlefield),
        ]);
    }
    let mut g = Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "Fire Magic windows v1".into(),
            file: WINDOWS.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let spell = hand(&g, a, FIRE_MAGIC);
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let Some(Prompt::Priority(p)) = &before[a.index()].prompt else {
        panic!("expected priority");
    };
    assert_eq!(p.tiered_spells, [spell]);
    assert!(!p.spells.contains(&spell) && !p.untargeted_spells.contains(&spell));
    let initial = g.view(a);
    assert_eq!(initial.mana_values[&spell], 1);
    assert_eq!(initial.characteristics[&spell].colors, [Color::Red].into());
    assert_eq!(
        initial.characteristics[&spell].types,
        [CardType::Instant].into()
    );
    let revision = g.0.revision;
    let query = Query::TieredCast(spell);
    assert_eq!(
        g.0.query(revision, a, query.clone()),
        Err(Error::Payment.to_string())
    );
    assert!(
        g.0.query_for_payment(revision, b, query.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision.wrapping_sub(1), a, query.clone(), true)
            .is_err()
    );
    for illegal in [hand(&g, b, "Lightning Bolt"), Id(u64::MAX)] {
        assert_eq!(
            g.0.query(revision, a, Query::TieredCast(illegal)),
            Err(Error::IllegalObject.to_string())
        );
        assert_eq!(
            g.0.submit(revision, a, Response::Game(announce(illegal, 0))),
            Err(Error::IllegalObject.to_string())
        );
    }
    let Prompt::TieredCast(tiered) = g.0.query_for_payment(revision, a, query, true).unwrap()
    else {
        panic!("expected the tier announcement");
    };
    assert_eq!(
        tiered
            .modes
            .iter()
            .map(|t| (
                t.mode.name.as_str(),
                t.mode.additional_generic,
                t.mode.instructions.as_slice()
            ))
            .collect::<Vec<_>>(),
        [
            (
                "Fire",
                0,
                [Instruction::DamageEachCreature { amount: 1 }].as_slice()
            ),
            (
                "Fira",
                2,
                [Instruction::DamageEachCreature { amount: 2 }].as_slice()
            ),
            (
                "Firaga",
                5,
                [Instruction::DamageEachCreature { amount: 3 }].as_slice()
            ),
        ]
    );
    assert_eq!(
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap()),
        before
    );

    let action = announce(spell, window.mode);
    let sources = land_uses(&g, a, "Mountain", Mana::Red);
    let prompt = payment_prompt(&g, a, &action, &sources);
    let payment = mana(Mana::Red, window.mountains);
    assert_eq!(tiered.modes[window.mode].cost, prompt.cost);
    assert_eq!(prompt.cost.required, RED);
    assert_eq!(prompt.cost.generic + 1, window.mountains);
    assert_eq!(prompt.available, payment);
    g.reject(a, revision, announce(spell, 3));
    g.reject(a, revision, Action::CastSpell { spell, payment });
    g.reject(
        a,
        revision,
        Action::CastMode {
            spell,
            mode: window.mode,
            payment,
            target: Target::Player(b),
        },
    );
    g.reject(
        a,
        revision,
        funded(
            action.clone(),
            mana(Mana::Red, window.mountains - 1),
            sources.clone(),
        ),
    );
    g.act(funded(action, payment, sources));

    let cast_view = g.view(a);
    let [original] = cast_view.stack.as_slice() else {
        panic!("expected one untargeted spell");
    };
    assert_ne!(original.object, spell);
    assert_eq!(original.controller, a);
    assert_eq!(cast_view.mana_values[&original.object], 1);
    assert_eq!(cast_view.mana[a.index()], [0; 6]);
    assert_eq!(g.view(b).stack, cast_view.stack);
    assert_eq!(g.view(b).mana_values[&original.object], 1);
    let mut cast = spell_state(&cast_view, original);
    cast["mana_paid"] = json!(window.mountains);
    cast["public"] = public_state(&cast_view, a);
    let mut projection = json!({ "cast": cast });
    if window.twincast {
        g.pass();
        let response = cast_twincast(&g, b, original.object);
        g.act(response);
        g.pair();
        let copied = g.view(b);
        let [untouched, copy] = copied.stack.as_slice() else {
            panic!("expected the original and its copy");
        };
        assert_eq!(untouched, original);
        assert_eq!(copy.controller, b);
        assert_eq!(copy.kind, original.kind);
        assert_eq!(copy.cost_choice, original.cost_choice);
        assert_ne!(copy.object, original.object);
        assert!(
            copied
                .state
                .public_objects
                .iter()
                .any(|o| o.id == copy.object && o.spell_copy)
        );
        let mut state = spell_state(&copied, copy);
        state["controller"] = json!("Opponent");
        projection["copy"] = state;
        g.pair();
        let after = g.view(a);
        assert_eq!(after.stack.as_slice(), std::slice::from_ref(original));
        assert!(!after.mana_values.contains_key(&copy.object));
        assert_eq!(
            public_state(&after, a)["marked"],
            json!([{}, {"Rumbling Baloth": 3}])
        );
        projection["after_copy"] = public_state(&after, a);
    }
    g.pair();
    let final_view = g.view(a);
    assert!(final_view.stack.is_empty() && final_view.resolving.is_none());
    assert_eq!(final_view.state.life, [20; 2]);
    let resolved = final_view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == FIRE_MAGIC && matches!(o.zone, Graveyard | Exile))
        .unwrap();
    assert_ne!(resolved.id, original.object);
    assert_eq!(final_view.mana_values[&resolved.id], 1);
    projection["final"] = public_state(&final_view, a);
    match window.name.as_str() {
        "fire" => {
            assert_eq!(
                projection["final"]["graveyard"],
                json!([[FIRE_MAGIC, "Savannah Lions"], ["Invisible Stalker"]])
            );
            assert_eq!(
                projection["final"]["marked"],
                json!([{"Grizzly Bears": 1}, {"Darksteel Myr": 1}])
            );
        }
        "fira-reduced" => {
            assert_eq!(
                projection["final"]["graveyard"],
                json!([[FIRE_MAGIC, "Goblin Electromancer"], ["Grizzly Bears"]])
            );
            assert_eq!(
                projection["final"]["marked"],
                json!([{}, {"Centaur Courser": 2}])
            );
        }
        "firaga-twincast" => assert_eq!(
            projection["final"]["graveyard"],
            json!([
                ["Centaur Courser", FIRE_MAGIC],
                ["Grizzly Bears", "Rumbling Baloth", TWINCAST]
            ])
        ),
        "empty" => assert_eq!(projection["final"]["graveyard"], json!([[FIRE_MAGIC], []])),
        "fira-exile" => assert_eq!(
            projection["final"]["exile"],
            json!([[FIRE_MAGIC, "Grizzly Bears"], ["Savannah Lions"]])
        ),
        _ => panic!("missing expected outcome"),
    }

    let record = replay(&g);
    let mut tampered = record.clone();
    let Action::PayWithManaAbilities { action, .. } = &mut tampered.case.decisions[0].action else {
        panic!("expected staged payment");
    };
    let Action::CastTiered { mode, .. } = action.as_mut() else {
        panic!("expected a tier announcement");
    };
    *mode = (*mode + 1) % 3;
    assert!(rules::verify(&tampered, defs).is_err());
    if let Some(dir) = std::env::var_os("FIRE_MAGIC_PROJECTIONS") {
        std::fs::write(
            PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&projection).unwrap(),
        )
        .unwrap();
    }
}

fn cast_twincast(g: &Fixture<'_>, actor: Player, target: Id) -> Action {
    funded(
        cast(hand(g, actor, TWINCAST).0, Target::Object(target), [0; 6]),
        mana(Mana::Blue, 2),
        land_uses(g, actor, "Island", Mana::Blue),
    )
}

#[test]
fn printed_human_tiers_and_copy_verify_in_both_seats() {
    let defs = definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/fire-magic/windows.json")).unwrap();
    for window in windows {
        for actor in SEATS {
            native_window(&defs, &window, actor);
        }
    }
}

#[test]
fn ordinary_bot_funds_fira_on_the_other_players_turn() {
    let defs = definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("bot-off-turn-{actor:?}"),
            opponent,
            [20; 2],
            vec![
                object(FIRE_MAGIC, actor, Hand),
                object("Grizzly Bears", opponent, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
            ],
        );
        g.pass();
        let spell = hand(&g, actor, FIRE_MAGIC);
        let uses = land_uses(&g, actor, "Mountain", Mana::Red);
        let action = funded(announce(spell, 1), mana(Mana::Red, 3), uses);
        g.bot(&action);
        assert_eq!(g.view(opponent).stack[0].controller, actor);
        g.pair();
        assert_eq!(
            public_state(&g.view(actor), actor)["graveyard"],
            json!([[FIRE_MAGIC], ["Grizzly Bears"]])
        );
        replay(&g);
    }
}

#[test]
fn staged_tier_cost_retains_tax_when_its_source_funds_the_cast() {
    let mut defs = definitions();
    let tax = "Sacrificial Tax";
    defs.insert(
        tax.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: Some(ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 1,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 0,
            }),
            enter_triggers: vec![],
            static_abilities: [StaticAbility::IncreaseNoncreatureSpellCost(1)].into(),
            ability: None,
        },
    );
    for actor in SEATS {
        let mut g = Fixture::new(
            &defs,
            &format!("locked-tax-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(FIRE_MAGIC, actor, Hand),
                object(tax, actor, Battlefield),
                object("Ancient Tomb", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Grizzly Bears", actor.opponent(), Battlefield),
            ],
        );
        let spell = hand(&g, actor, FIRE_MAGIC);
        let uses = vec![
            use_mana(2, Mana::Colorless),
            use_mana(3, Mana::Colorless),
            use_mana(4, Mana::Red),
        ];
        let action = announce(spell, 1);
        let prompt = payment_prompt(&g, actor, &action, &uses);
        assert_eq!(prompt.cost.generic, 3);
        assert_eq!(prompt.cost.required, RED);
        assert_eq!(prompt.available, [0, 0, 0, 1, 0, 3]);
        g.reject(
            actor,
            g.0.revision,
            funded(action.clone(), [0, 0, 0, 1, 0, 2], uses.clone()),
        );
        g.act(funded(action, prompt.available, uses));
        g.pair();
        let result = public_state(&g.view(actor), actor);
        assert_eq!(
            result["graveyard"],
            json!([[FIRE_MAGIC, tax], ["Grizzly Bears"]])
        );
        assert_eq!(result["life"], json!([18, 20]));
        replay(&g);
    }
}

#[test]
fn the_damage_journal_replays_both_creature_packets_before_applying_either() {
    let mut defs = definitions();
    let safeguard = "Redirect and shield fixture";
    let from = Target::Object(Id(4));
    let to = Target::Object(Id(5));
    defs.insert(
        safeguard.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![
                Instruction::ReplaceDamageUntilEndOfTurn {
                    target: from,
                    kind: DamageReplacementKind::Redirect { to },
                },
                Instruction::ReplaceDamageUntilEndOfTurn {
                    target: to,
                    kind: DamageReplacementKind::Shield {
                        remaining: 1,
                        from_colors: None,
                    },
                },
            ],
        },
    );
    defs.set_targeting_restrictions(
        "Savannah Lions",
        vec![TargetingRestriction::Ward { amount: 2 }],
    )
    .unwrap();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("journal-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(FIRE_MAGIC, actor, Hand),
                object(safeguard, actor, Hand),
                object("Mountain", actor, Battlefield),
                object("Savannah Lions", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        g.act(Action::CastSpell {
            spell: Id(2),
            payment: [0; 6],
        });
        g.pair();
        // The ordinary pooled path advertises only Fire after one red mana.
        g.act(Action::TapLand {
            source: Id(3),
            mana: Mana::Red,
        });
        let Prompt::TieredCast(p) =
            g.0.query(g.0.revision, actor, Query::TieredCast(Id(1)))
                .unwrap()
        else {
            panic!("expected Fire to be payable");
        };
        assert_eq!(p.modes.iter().map(|o| o.index).collect::<Vec<_>>(), [0]);
        g.reject(
            actor,
            g.0.revision,
            announce(Id(1), 1).with_mana_allocation(RED).unwrap(),
        );
        g.act(announce(Id(1), 0).with_mana_allocation(RED).unwrap());
        let original = g.top(actor);
        assert_eq!(g.view(actor).stack.len(), 1);
        g.pair();

        let Some(Prompt::Replacement(order)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("expected a choice between redirection and prevention");
        };
        let ReplacementEvent::DamageBatch { damage_batch } = &order.event else {
            panic!("creature damage must be planned together");
        };
        assert_eq!(
            damage_batch,
            &[
                DamageEvent {
                    source: original,
                    target: from,
                    amount: 1
                },
                DamageEvent {
                    source: original,
                    target: to,
                    amount: 1
                },
            ]
        );
        assert!(g.0.observe(actor).unwrap().prompt.is_none());
        for player in SEATS {
            assert_eq!(
                public_state(&g.view(player), actor)["marked"],
                json!([{}, {}])
            );
        }
        let redirect = order
            .effects
            .iter()
            .find(|e| e.damage.is_some_and(|d| d.target == from))
            .unwrap();
        g.act(Action::ChooseReplacement {
            effect: redirect.id,
        });
        let Some(Prompt::Replacement(shield)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("expected a shield allocation over both packets");
        };
        let ReplacementEvent::DamageShield { damage_shield } = shield.event else {
            panic!("expected a shared shield");
        };
        assert_eq!(damage_shield.amount, 1);
        assert_eq!(
            damage_shield.packets,
            [DamageEvent {
                source: original,
                target: to,
                amount: 1
            }; 2]
        );
        g.reject(
            opponent,
            g.0.revision,
            Action::AllocateDamageShield {
                amounts: vec![1, 1],
            },
        );
        assert_eq!(
            public_state(&g.view(actor), actor)["marked"],
            json!([{}, {}])
        );
        g.act(Action::AllocateDamageShield {
            amounts: vec![1, 0],
        });
        assert_eq!(
            public_state(&g.view(actor), actor)["marked"],
            json!([{}, {"Grizzly Bears": 1}])
        );
        assert!(
            g.view(actor)
                .damage_replacements
                .iter()
                .all(|r| !matches!(r.kind, DamageReplacementKind::Shield { .. }))
        );
        replay(&g);
    }
}

#[test]
fn a_free_card_copy_announces_a_fresh_tier_and_still_pays_its_additional_cost() {
    let mut defs = definitions();
    let enabler = "Copy from graveyard fixture";
    defs.insert(
        enabler.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("free-card-copy-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(enabler, actor, Hand),
                object(FIRE_MAGIC, opponent, Graveyard),
                object("Forest", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        g.act(cast(1, Target::Object(Id(2)), [0; 6]));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(p))) =
            g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected a card copy permission");
        };
        assert_eq!(p.original, Id(2));
        assert_ne!(p.copy, p.original);
        assert!(p.without_mana_cost);
        let Some(CardCopyOptions::Tiered(tiered)) = p.options else {
            panic!("expected a new tier choice");
        };
        assert_eq!(
            tiered
                .modes
                .iter()
                .map(|m| (m.cost.required, m.cost.generic))
                .collect::<Vec<_>>(),
            [([0; 6], 0), ([0; 6], 2), ([0; 6], 5),]
        );
        let choice = |action| Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(action)),
            },
        };
        g.reject(actor, g.0.revision, choice(announce(p.original, 1)));
        g.reject(actor, g.0.revision, choice(announce(p.copy, 1)));
        let action = choice(announce(p.copy, 1));
        let uses = land_uses(&g, actor, "Forest", Mana::Green);
        let prompt = payment_prompt(&g, actor, &action, &uses);
        assert_eq!(prompt.cost, tiered.modes[1].cost);
        g.act(funded(action, mana(Mana::Green, 2), uses));
        let view = g.view(opponent);
        let copied = &view.stack[0];
        assert_ne!(copied.object, p.copy);
        assert_eq!(copied.cost_choice, Some(CastCostChoice::WithoutManaCost));
        assert!(matches!(copied.kind, SpellKind::Tiered { mode: 1, .. }));
        assert_eq!(view.mana_values[&copied.object], 1);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == copied.object && o.card_copy && !o.spell_copy)
        );
        g.pair();
        assert_eq!(
            public_state(&g.view(actor), actor)["graveyard"],
            json!([[enabler], [FIRE_MAGIC, "Grizzly Bears"]])
        );
        replay(&g);
    }
}

#[test]
fn creatures_entering_in_response_are_in_the_damage_event() {
    let defs = definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("new-creatures-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(FIRE_MAGIC, actor, Hand),
                object("Mountain", actor, Battlefield),
                object("Raise the Alarm", opponent, Hand),
                object("Plains", opponent, Battlefield),
                object("Plains", opponent, Battlefield),
            ],
        );
        g.act(funded(
            announce(Id(1), 0),
            RED,
            vec![use_mana(2, Mana::Red)],
        ));
        g.pass();
        g.act(funded(
            Action::CastSpell {
                spell: Id(3),
                payment: [0; 6],
            },
            mana(Mana::White, 2),
            land_uses(&g, opponent, "Plains", Mana::White),
        ));
        g.pair();
        assert_eq!(
            g.view(actor)
                .state
                .public_objects
                .iter()
                .filter(|o| o.token && o.zone == Battlefield)
                .count(),
            2
        );
        g.pair();
        assert_eq!(
            public_state(&g.view(actor), actor)["graveyard"],
            json!([[FIRE_MAGIC], ["Raise the Alarm"]])
        );
        assert!(g.view(actor).state.public_objects.iter().all(|o| !o.token));
        replay(&g);
    }
}
