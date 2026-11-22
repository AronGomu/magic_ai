//! Ordinary Session and strict replay windows for both frozen clauses.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};

const CARD: &str = "Silent Gravestone";
const SURGICAL: &str = "Surgical Extraction";
const VACUUM: &str = "Ghost Vacuum";
const WINDOWS: &str = "fixtures/silent-gravestone/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    own: Vec<String>,
    opponent: Vec<String>,
    response: Option<String>,
    #[serde(default)]
    notion_thief: bool,
}

fn blue(n: u16) -> [u16; 6] {
    [0, n, 0, 0, 0, 0]
}

fn find(view: &View, owner: Player, zone: Zone, card: &str) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == card)
        .unwrap_or_else(|| panic!("expected {card} in {owner:?}'s {zone:?}"))
        .id
}

fn mana(view: &View, land: &str, mana: Mana) -> impl Iterator<Item = ManaUse> {
    view.state.public_objects.iter().filter_map(move |o| {
        (o.zone == Battlefield && o.controller == view.state.actor && !o.tapped && o.card == land)
            .then_some(ManaUse { source: o.id, mana })
    })
}

fn activate(source: Id, payment: [u16; 6]) -> Action {
    Action::ActivateTapAbility { source, payment }
}

fn tap_prompt(g: &Fixture<'_>, actor: Player, source: Id, staged: bool) -> TapAbilityPrompt {
    let Prompt::TapActivation(prompt) =
        g.0.query_for_payment(g.0.revision, actor, Query::TapActivation(source), staged)
            .unwrap()
    else {
        panic!("expected tap ability prompt");
    };
    prompt
}

fn board(g: &Fixture<'_>, actor: Player) -> Value {
    let seats = [actor, actor.opponent()];
    let [own, other] = seats.map(|p| g.view(p));
    assert_eq!(own.state.public_objects, other.state.public_objects);
    assert_eq!(own.stack, other.stack);
    for (view, hidden) in [(&own, &other.state.own_hand), (&other, &own.state.own_hand)] {
        assert!(
            view.state
                .own_hand
                .iter()
                .all(|o| o.owner == view.state.actor)
        );
        assert!(view.state.public_objects.iter().all(|o| o.zone != Library));
        assert!(
            hidden
                .iter()
                .all(|o| !view.characteristics.contains_key(&o.id)
                    && !view.mana_values.contains_key(&o.id))
        );
    }
    let cards = |zone| {
        seats.map(|p| {
            let mut names: Vec<_> = own
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == p)
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        })
    };
    let source = own
        .state
        .public_objects
        .iter()
        .find(|o| o.card == CARD && o.zone == Battlefield);
    json!({
        "graveyards": cards(Graveyard),
        "exile": cards(Exile),
        "hands": seats.map(|p| own.state.hand_sizes[p.index()]),
        "libraries": seats.map(|p| own.state.library_sizes[p.index()]),
        "life": seats.map(|p| own.state.life[p.index()]),
        "stack": own.stack.len(),
        "source": source.map(|o| o.tapped),
    })
}

fn targets(g: &Fixture<'_>, actor: Player, prohibited: bool) -> Value {
    let view = g.view(actor);
    let spell = find(&view, actor, Hand, SURGICAL);
    let vacuum = find(&view, actor, Battlefield, VACUUM);
    let cast = g.query_cast(actor, spell);
    let activated = g.game().artifact_activation_prompt(actor, vacuum).unwrap();
    let expected = view
        .state
        .public_objects
        .iter()
        .filter(|o| !prohibited && o.zone == Graveyard);
    let nonbasic =
        |o: &&PublicObject| !matches!(g.0.definitions[&o.card], Definition::BasicLand { .. });
    let ids: Vec<_> = expected.clone().map(|o| o.id).collect();
    let spell_targets: Vec<_> = expected
        .clone()
        .filter(nonbasic)
        .map(|o| Target::Object(o.id))
        .collect();
    assert_eq!(cast.targets, spell_targets);
    assert_eq!(activated.graveyard_targets.as_deref(), Some(ids.as_slice()));
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected priority prompt");
    };
    assert_eq!(prompt.spells.contains(&spell), !spell_targets.is_empty());
    assert_eq!(
        prompt.artifact_ability_sources.contains(&vacuum),
        !ids.is_empty()
    );
    let names = |targets: Vec<&PublicObject>| {
        let mut names: Vec<_> = targets.into_iter().map(|o| o.card.clone()).collect();
        names.sort_unstable();
        names
    };
    json!({
        "spell": names(expected.clone().filter(nonbasic).collect()),
        "ability": names(expected.collect()),
    })
}

fn replay(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    assert_eq!(
        serde_json::from_slice::<rules::Recording>(&bytes).unwrap(),
        recording
    );
    rules::verify(&recording, defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    let Some(projection) = projection else { return };
    for (env, bytes) in [
        ("GRAVESTONE_RECORDINGS", bytes),
        (
            "GRAVESTONE_PROJECTIONS",
            serde_json::to_vec(&projection).unwrap(),
        ),
    ] {
        if let Some(dir) = std::env::var_os(env) {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", recording.case.name));
            std::fs::write(path, bytes).unwrap();
        }
    }
}

fn reply(g: &mut Fixture<'_>, actor: Player, source: Id, response: &str) {
    let b = actor.opponent();
    let view = g.view(b);
    let spell = find(&view, b, Hand, response);
    let (target, mut abilities) = match response {
        "Lightning Bolt" => (
            Target::Player(actor),
            vec![mana(&view, "Mountain", Mana::Red).next().unwrap()],
        ),
        "Stifle" => (
            Target::Object(g.top(b)),
            vec![mana(&view, "Island", Mana::Blue).next().unwrap()],
        ),
        "Sink into Stupor" => (
            Target::Object(source),
            mana(&view, "Island", Mana::Blue).collect(),
        ),
        "Disenchant" => (
            Target::Object(source),
            vec![
                mana(&view, "Plains", Mana::White).next().unwrap(),
                mana(&view, "Island", Mana::Blue).next().unwrap(),
            ],
        ),
        _ => panic!("unknown response {response}"),
    };
    let mut payment = ZERO;
    for use_mana in &abilities {
        payment[use_mana.mana.index()] += 1;
    }
    abilities.sort_by_key(|m| m.source);
    let prompt = g.query_cast(b, spell);
    assert!(prompt.targets.contains(&target));
    g.act(staged(cast(spell.0, target, payment), abilities));
    assert_eq!(g.view(actor).stack.len(), 2);
    g.pair();
}

fn window(defs: &Definitions, a: Player, w: &Window) {
    let b = a.opponent();
    let mut objects = vec![
        object(CARD, a, Hand),
        object(SURGICAL, a, Hand),
        object(SURGICAL, b, Hand),
        object("Swamp", a, Library),
        object("Forest", b, Library),
        object(VACUUM, a, Battlefield),
        object(VACUUM, b, Battlefield),
        object("Mountain", b, Battlefield),
        object("Plains", b, Battlefield),
    ];
    objects.extend((0..5).map(|_| object("Island", a, Battlefield)));
    objects.extend((0..3).map(|_| object("Island", b, Battlefield)));
    objects.extend(w.own.iter().map(|name| object(name, a, Graveyard)));
    objects.extend(w.opponent.iter().map(|name| object(name, b, Graveyard)));
    if let Some(response) = &w.response {
        objects.push(object(response, b, Hand));
    }
    if w.notion_thief {
        objects.push(object("Notion Thief", b, Battlefield));
    }
    let mut g = Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Silent Gravestone v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{a:?}", w.name),
            license: "project".into(),
        },
    );
    let initial = g.view(a);
    let hand = find(&initial, a, Hand, CARD);
    let land = mana(&initial, "Island", Mana::Blue).next().unwrap();
    let before_targets = targets(&g, a, false);
    g.act(staged(
        Action::CastSpell {
            spell: hand,
            payment: blue(1),
        },
        vec![land],
    ));
    let spell = g.top(a);
    assert_ne!(spell, hand);
    assert_eq!(g.view(a).mana_values[&spell], 1);
    let cast_state = json!({"mana_paid": 1, "mana_value": 1, "state": board(&g, a)});
    g.pair();
    let view = g.view(a);
    let source = find(&view, a, Battlefield, CARD);
    assert_ne!(source, spell);
    let entered_targets = targets(&g, a, true);

    let revision = g.0.revision;
    let activation = activate(source, blue(4));
    let funding: Vec<_> = mana(&view, "Island", Mana::Blue).collect();
    let prompt = tap_prompt(&g, a, source, true);
    assert_eq!(prompt.available, ZERO);
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 4,
            ..Default::default()
        }
    );
    assert_eq!(
        prompt.instructions,
        [
            Instruction::ExileSourceAndAllGraveyards,
            Instruction::Draw { count: 1 }
        ]
    );
    assert!(
        g.game()
            .tap_ability_prompt_for_payment(a, source, false)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision, b, Query::TapActivation(source), true)
            .is_err()
    );
    assert!(g.game().artifact_activation_prompt(a, source).is_err());
    for bad in [
        activation.clone(),
        staged(activation.clone(), funding[..3].to_vec()),
        staged(activate(source, blue(3)), funding.clone()),
        staged(activation.clone(), vec![funding[0]; 4]),
    ] {
        g.reject(a, revision, bad);
    }
    g.reject(a, revision - 1, staged(activation.clone(), funding.clone()));
    g.reject(b, revision, staged(activation.clone(), funding.clone()));
    let state = g.game().snapshot().clone();
    let payment = g
        .game()
        .mana_payment_prompt(a, &activate(source, ZERO), &funding)
        .unwrap();
    assert_eq!(payment.available, blue(4));
    assert_eq!(payment.cost, prompt.cost);
    assert_eq!(g.game().snapshot(), &state);
    g.act(staged(activation, funding));
    let view = g.view(a);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == source && o.tapped)
    );
    assert_eq!(view.mana[a.index()], ZERO);
    let ability = &view.stack[0];
    assert_eq!(ability.controller, a);
    assert_eq!(
        ability.kind,
        SpellKind::Ability {
            source,
            source_card: CARD.into(),
            instructions: prompt.instructions,
        }
    );
    assert_ne!(ability.object, source);
    g.reject(a, g.0.revision, activate(source, ZERO));
    let paid = json!({"mana_paid":4, "targets":0, "state":board(&g, a)});

    g.pass();
    let opponent_targets = targets(&g, b, true);
    let response = w.response.as_deref();
    if let Some(response) = response {
        reply(&mut g, a, source, response);
    }
    let after_reply = response.map(|_| board(&g, a));
    let countered = response == Some("Stifle");
    let bounced = response == Some("Sink into Stupor");
    let swept: Vec<PublicObject> = g
        .view(a)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.zone == Graveyard || o.id == source)
        .collect();
    if response.is_none() {
        g.pass(); // The opponent holds the second pass.
    } else if !countered {
        g.pair();
    }
    let final_view = g.view(a);
    assert!(final_view.stack.is_empty());
    if countered {
        assert!(
            final_view
                .state
                .public_objects
                .iter()
                .any(|o| o.id == source && o.tapped)
        );
        assert_eq!(final_view.state.library_sizes[a.index()], 1);
    } else {
        for old in swept {
            let fresh = find(&final_view, old.owner, Exile, &old.card);
            assert_ne!(fresh, old.id);
        }
        assert!(
            final_view
                .state
                .public_objects
                .iter()
                .all(|o| o.zone != Graveyard)
        );
        let drawer = if w.notion_thief { b } else { a };
        let drawn = if w.notion_thief { "Forest" } else { "Swamp" };
        find(&g.view(drawer), drawer, Hand, drawn);
        assert_eq!(final_view.state.library_sizes[drawer.index()], 0);
        assert_eq!(final_view.state.library_sizes[drawer.opponent().index()], 1);
        if bounced {
            assert_ne!(find(&final_view, a, Hand, CARD), source);
        }
    }
    replay(
        &g,
        Some(json!({
            "before_targets": before_targets,
            "cast": cast_state,
            "entered_targets": entered_targets,
            "activation": paid,
            "opponent_targets": opponent_targets,
            "after_reply": after_reply,
            "final": board(&g, a),
        })),
    );
}

#[test]
fn paired_stock_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/silent-gravestone/windows.json"
    ))
    .unwrap();
    for w in &windows {
        for actor in SEATS {
            window(&defs, actor, w);
        }
    }
}

#[test]
fn pending_targets_recheck_and_ability_loss_lifts_the_prohibition() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let Definition::Artifact {
        static_abilities, ..
    } = defs.get_mut(CARD).unwrap()
    else {
        unreachable!();
    };
    static_abilities.insert(StaticAbility::Flash);
    const SUPPRESS: &str = "Suppress printed abilities fixture";
    defs.insert(
        SUPPRESS.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Artifact),
                changes: vec![layers::Change::RemoveAbilities],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    for a in SEATS {
        let b = a.opponent();
        let mut g = Fixture::new(
            &defs,
            "graveyard-target-recheck",
            a,
            [20; 2],
            vec![
                object(VACUUM, a, Battlefield),
                object(SURGICAL, a, Hand),
                object(SURGICAL, a, Hand),
                object(SUPPRESS, a, Hand),
                object("Ponder", a, Graveyard),
                object("Lightning Bolt", b, Graveyard),
                object(CARD, b, Hand),
                object("Island", b, Battlefield),
            ],
        );
        let view = g.view(a);
        let vacuum = find(&view, a, Battlefield, VACUUM);
        let ponder = find(&view, a, Graveyard, "Ponder");
        let bolt = find(&view, b, Graveyard, "Lightning Bolt");
        let surgical = find(&view, a, Hand, SURGICAL);
        let extract = |spell, card| Action::CastPaid {
            spell,
            target: Target::Object(card),
            payment: CastPayment::Phyrexian {
                payment: ZERO,
                life_symbols: [0, 0, 1, 0, 0],
            },
        };
        g.act(Action::ActivateArtifactExile {
            source: vacuum,
            card: ponder,
        });
        g.act(extract(surgical, bolt));
        g.pass();
        let view = g.view(b);
        let hand = find(&view, b, Hand, CARD);
        let land = mana(&view, "Island", Mana::Blue).next().unwrap();
        g.act(staged(
            Action::CastSpell {
                spell: hand,
                payment: blue(1),
            },
            vec![land],
        ));
        g.pair();
        assert_eq!(g.view(a).stack.len(), 2);
        let view = g.view(a);
        let source = find(&view, b, Battlefield, CARD);
        let second = find(&view, a, Hand, SURGICAL);
        assert!(g.query_cast(a, second).targets.is_empty());
        g.reject(a, g.0.revision, extract(second, bolt));
        g.pair();
        g.pair();
        let view = g.view(a);
        assert!(view.stack.is_empty());
        assert_eq!(find(&view, a, Graveyard, "Ponder"), ponder);
        assert_eq!(find(&view, b, Graveyard, "Lightning Bolt"), bolt);
        let suppress = find(&view, a, Hand, SUPPRESS);
        g.act(cast(suppress.0, Target::Object(source), ZERO));
        g.pair();
        let legal = g.query_cast(a, second).targets;
        assert!(legal.contains(&Target::Object(ponder)) && legal.contains(&Target::Object(bolt)));
        g.pass();
        assert!(
            g.game()
                .tap_ability_prompt_for_payment(b, source, true)
                .is_err()
        );
        replay(&g, None);
    }
}

#[test]
fn untargeted_costs_and_player_targets_work_but_graveyard_entry_targets_are_unavailable() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = Fixture::new(
            &defs,
            "graveyard-target-domains",
            a,
            [20; 2],
            vec![
                object(CARD, b, Battlefield),
                object("Soul-Guide Lantern", a, Hand),
                object("Tormod's Crypt", a, Battlefield),
                object("Unlicensed Hearse", a, Battlefield),
                object("Murktide Regent", a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Ponder", a, Graveyard),
                object("Counterspell", a, Graveyard),
                object("Lightning Bolt", a, Graveyard),
                object("Disenchant", a, Graveyard),
                object("Forest", a, Graveyard),
                object("Mountain", b, Graveyard),
            ],
        );
        let view = g.view(a);
        let hearse = find(&view, a, Battlefield, "Unlicensed Hearse");
        let mountain = find(&view, b, Graveyard, "Mountain");
        let crypt = find(&view, a, Battlefield, "Tormod's Crypt");
        let hearse_prompt = g.game().artifact_activation_prompt(a, hearse).unwrap();
        assert_eq!(
            hearse_prompt.same_graveyard.unwrap().cards,
            [vec![], vec![]]
        );
        g.reject(
            a,
            g.0.revision,
            Action::ActivateArtifactExileCards {
                source: hearse,
                cards: vec![mountain],
            },
        );
        let crypt_prompt = g.game().artifact_activation_prompt(a, crypt).unwrap();
        assert_eq!(crypt_prompt.targets, SEATS);
        let lantern = find(&view, a, Hand, "Soul-Guide Lantern");
        let first = mana(&view, "Island", Mana::Blue).next().unwrap();
        g.act(staged(
            Action::CastSpell {
                spell: lantern,
                payment: blue(1),
            },
            vec![first],
        ));
        g.pair();
        assert!(
            g.view(a).stack.is_empty(),
            "unchoosable entry target must not be requested"
        );
        g.act(Action::ActivateArtifact {
            source: crypt,
            target: b,
        });
        g.pair();
        assert_ne!(find(&g.view(a), b, Exile, "Mountain"), mountain);
        // Funding an untargeted delve cast still sees every eligible card.
        let view = g.view(a);
        let spell = find(&view, a, Hand, "Murktide Regent");
        let Prompt::CreatureCast(prompt) =
            g.0.query_for_payment(g.0.revision, a, Query::CreatureCast(spell), true)
                .unwrap()
        else {
            panic!("expected a delve cast");
        };
        let candidates = prompt.delve.unwrap().candidates;
        assert_eq!(candidates.len(), 6); // Includes the Crypt sacrificed above.
        let exile: Vec<_> = candidates.iter().take(5).map(|c| c.object).collect();
        let lands = mana(&view, "Island", Mana::Blue).collect();
        g.act(staged(
            Action::CastCreatureWithDelve {
                spell,
                exile: exile.clone(),
                payment: blue(2),
            },
            lands,
        ));
        let view = g.view(a);
        assert!(
            exile
                .iter()
                .all(|id| !view.state.public_objects.iter().any(|o| o.id == *id))
        );
        g.pair();
        find(&g.view(a), a, Battlefield, "Murktide Regent");
        replay(&g, None);
    }
}

#[test]
fn bot_stages_funding_and_draw_replacement_follows_the_exile_batch() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = vec![
            object(CARD, a, Battlefield),
            object("Obstinate Familiar", a, Battlefield),
            object("Forest", a, Library),
            object("Ponder", a, Graveyard),
            object("Mountain", b, Graveyard),
        ];
        objects.extend((0..4).map(|_| object("Island", a, Battlefield)));
        let mut g = Fixture::new(
            &defs,
            "gravestone-bot-draw-replacement",
            a,
            [20; 2],
            objects,
        );
        let view = g.view(a);
        let source = find(&view, a, Battlefield, CARD);
        let funding = mana(&view, "Island", Mana::Blue).collect();
        g.bot(&staged(activate(source, blue(4)), funding));
        g.pair();
        let Some(Prompt::Replacement(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected to be asked whether to skip the draw");
        };
        assert_eq!(prompt.event, ReplacementEvent::Draw { draw: a });
        assert!(prompt.confirm);
        let view = g.view(a);
        assert!(
            view.state
                .public_objects
                .iter()
                .all(|o| o.zone != Graveyard)
        );
        for (owner, name) in [(a, CARD), (a, "Ponder"), (b, "Mountain")] {
            find(&view, owner, Exile, name);
        }
        assert_eq!(view.state.library_sizes[a.index()], 1);
        g.act(Action::ConfirmReplacement {
            effect: prompt.effects[0].id,
            accept: false,
        });
        find(&g.view(a), a, Hand, "Forest");
        assert!(g.view(a).stack.is_empty());
        replay(&g, None);
    }
}

#[test]
fn null_rod_stops_the_activation_but_leaves_graveyard_cards_protected() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = Fixture::new(
            &defs,
            "gravestone-under-null-rod",
            a,
            [20; 2],
            vec![
                object(CARD, a, Battlefield),
                object("Null Rod", b, Battlefield),
                object("Ponder", b, Graveyard),
                object(SURGICAL, a, Hand),
            ],
        );
        let source = find(&g.view(a), a, Battlefield, CARD);
        let surgical = find(&g.view(a), a, Hand, SURGICAL);
        assert!(g.query_cast(a, surgical).targets.is_empty());
        assert!(
            g.game()
                .priority_prompt_for_payment(a, true)
                .unwrap()
                .tap_ability_sources
                .is_empty()
        );
        assert_eq!(
            g.game().tap_ability_prompt_for_payment(a, source, true),
            Err(Error::IllegalObject)
        );
        g.reject(a, g.0.revision, activate(source, ZERO));
    }
}
