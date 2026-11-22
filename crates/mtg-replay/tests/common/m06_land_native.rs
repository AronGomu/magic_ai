use super::*;

// Shared projections with the pinned native adapters. The fixture-only driver
// permanents use fixed selections and zero cost. The observed lands and their
// consumer actions use the registered definitions.
const NATIVE_FIXTURE: &str = include_str!("../../../../fixtures/m06-land-native/checkpoints.json");
const SHROUD: &str = "Basalt Shroud";
const UNMAKE: &str = "Dissolve Shroud";
const DUAL: &str = "Volcanic Island";
const FALLS: &str = "Thundering Falls";
const TARN: &str = "Scalding Tarn";
const WASTE: &str = "Wasteland";

fn fixture_definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    fixture_static(
        &mut defs,
        SHROUD,
        Selection::NonbasicLands,
        vec![set([BasicLandType::Mountain])],
        true,
    );
    defs.insert(
        UNMAKE.into(),
        targeted(Effect::DestroyPermanent {
            can_regenerate: true,
        }),
    );
    defs
}

fn fixture_static(
    defs: &mut Definitions,
    name: &str,
    selection: Selection,
    changes: Vec<Change>,
    flash: bool,
) {
    defs.insert(
        name.into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: flash.then_some(StaticAbility::Flash).into_iter().collect(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.set_continuous_effects(name, vec![StaticEffect { selection, changes }])
        .unwrap();
}

fn fixture_cast(s: &mut Scenario<'_>, spell: u64) {
    s.act(Action::CastSpell {
        spell: Id(spell),
        payment: [0; 6],
    });
    s.pair();
}

fn fixture_permanent(s: &Scenario<'_>, name: &str) -> Id {
    s.game
        .observe(A)
        .state
        .public_objects
        .into_iter()
        .find(|object| object.zone == Battlefield && object.card == name)
        .unwrap()
        .id
}

fn all_lands() -> Selection {
    Selection::Matching {
        zone: Battlefield,
        card_type: Some(CardType::Land),
        color: None,
        controller: None,
    }
}

fn add_subtypes(types: &[&str]) -> Change {
    Change::Subtypes {
        add: types.iter().map(|name| (*name).into()).collect(),
        remove: Default::default(),
    }
}

struct NativeRows {
    name: &'static str,
    rows: serde_json::Map<String, serde_json::Value>,
}

impl NativeRows {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            rows: Default::default(),
        }
    }

    fn record(&mut self, key: &str, value: impl serde::Serialize) {
        assert!(
            self.rows
                .insert(key.into(), serde_json::to_value(value).unwrap())
                .is_none(),
            "{key}"
        );
    }

    fn lands(&mut self, s: &Scenario<'_>, key: &str, ids: &[Id]) {
        let view = s.game.observe(A);
        self.record(
            key,
            ids.iter()
                .map(|&id| {
                    let land = &view.characteristics[&id];
                    if !land.types.contains(&CardType::Land) {
                        return "not-land".into();
                    }
                    let mut mana: Vec<char> = s
                        .game
                        .mana_prompt(A, id)
                        .map(|prompt| {
                            prompt
                                .choices
                                .into_iter()
                                .map(|color| match color {
                                    Mana::White => 'W',
                                    Mana::Blue => 'U',
                                    Mana::Black => 'B',
                                    Mana::Red => 'R',
                                    Mana::Green => 'G',
                                    Mana::Colorless => 'C',
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    mana.sort_unstable();
                    let symbols: String = mana.into_iter().collect();
                    let mut types = land.subtypes.iter().cloned().collect::<Vec<_>>().join(",");
                    if types.is_empty() {
                        types = "-".into();
                    }
                    let text = if land.supertypes.contains("Basic") {
                        "basic"
                    } else if s.game.activation_prompt(A, id).is_ok() {
                        "destroy"
                    } else if land.name == TARN && land.abilities.contains("printed") {
                        "fetch"
                    } else {
                        "-"
                    };
                    let symbols = if symbols.is_empty() { "none" } else { &symbols };
                    format!("{types}|{symbols}|{text}")
                })
                .collect::<Vec<_>>(),
        );
    }

    fn daze(&mut self, s: &Scenario<'_>, key: &str, daze: Id) {
        let prompt = s.game.cast_prompt_for_payment(A, daze, true).unwrap();
        let Some(AlternativePrompt::ReturnLand { candidates }) = prompt.alternative else {
            panic!("missing alternate cost candidates");
        };
        let view = s.game.observe(A);
        let mut names: Vec<_> = candidates
            .iter()
            .map(|id| &view.characteristics[id].name)
            .collect();
        names.sort_unstable();
        self.record(key, names);
    }

    fn finish(self) {
        let actual = serde_json::Value::Object(self.rows);
        if let Some(out) = std::env::var_os("MAGIC_AI_M06_OUTPUT") {
            std::fs::write(
                std::path::Path::new(&out).join(format!("{}.json", self.name)),
                serde_json::to_string_pretty(&actual).unwrap() + "\n",
            )
            .unwrap();
        }
        let fixture: serde_json::Value = serde_json::from_str(NATIVE_FIXTURE).unwrap();
        assert_eq!(actual, fixture["expected"][self.name], "{}", self.name);
    }
}

#[test]
fn native_timestamp_projection() {
    use BasicLandType::{Forest, Island, Mountain, Plains};
    const FIRST: &str = "Clay Mantle";
    const SECOND: &str = "Water Mantle";
    const ADD: &str = "Alluvial Infusion";
    let mut defs = fixture_definitions();
    fixture_static(
        &mut defs,
        FIRST,
        Selection::Object(Id(1)),
        vec![set([Forest, Mountain, Plains])],
        false,
    );
    fixture_static(
        &mut defs,
        SECOND,
        Selection::Object(Id(1)),
        vec![set([Island])],
        false,
    );
    fixture_static(
        &mut defs,
        ADD,
        all_lands(),
        vec![add_subtypes(&[
            "Forest", "Island", "Mountain", "Plains", "Swamp",
        ])],
        false,
    );
    let mut s = Scenario::new(
        &defs,
        &[
            (WASTE, A, Battlefield),
            (DUAL, A, Battlefield),
            ("Island", A, Battlefield),
            ("Mountain", A, Battlefield),
            ("Daze", A, Hand),
            (FIRST, A, Hand),
            (SHROUD, A, Hand),
            (SECOND, A, Hand),
            (ADD, A, Hand),
            (UNMAKE, A, Hand),
            (UNMAKE, A, Hand),
            (UNMAKE, A, Hand),
            (UNMAKE, A, Hand),
        ],
        &[],
    );
    let mut rows = NativeRows::new("timestamps");
    let probe = [Id(1), Id(2), Id(3), Id(4)];
    rows.lands(&s, "initial", &probe);
    fixture_cast(&mut s, 6);
    rows.lands(&s, "multi_set", &probe);
    fixture_cast(&mut s, 7);
    rows.lands(&s, "later_global", &probe);
    rows.daze(&s, "daze_during_global", Id(5));
    fixture_cast(&mut s, 8);
    rows.lands(&s, "later_targeted", &probe);
    rows.daze(&s, "daze_after_targeted", Id(5));
    fixture_cast(&mut s, 9);
    rows.lands(&s, "later_add", &probe);
    for (spell, target, stage) in [
        (10, ADD, "without_add"),
        (11, SECOND, "without_targeted"),
        (12, SHROUD, "without_global"),
        (13, FIRST, "restored"),
    ] {
        let target = fixture_permanent(&s, target);
        s.cast(spell, Target::Object(target));
        rows.lands(&s, stage, &probe);
    }
    rows.daze(&s, "daze_restored", Id(5));
    rows.finish();
    s.replay(&defs, "paired-land-timestamps", [20, 20]);
}

#[test]
fn native_dependency_projection() {
    const CAUSEWAY: &str = "Silt Causeway";
    const RING: &str = "Tarnished Circlet";
    const CONVERT: &str = "Woodland Mantle";
    let mut defs = fixture_definitions();
    defs.insert(
        CAUSEWAY.into(),
        Definition::TypedLand {
            types: Default::default(),
            life_for_untapped: None,
        },
    );
    defs.set_continuous_effects(
        CAUSEWAY,
        vec![StaticEffect {
            selection: all_lands(),
            changes: vec![add_subtypes(&["Swamp"])],
        }],
    )
    .unwrap();
    defs.insert(
        RING.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    fixture_static(
        &mut defs,
        CONVERT,
        Selection::Object(Id(3)),
        vec![
            Change::Types {
                add: [CardType::Land].into(),
                remove: [CardType::Artifact].into(),
            },
            set([BasicLandType::Forest]),
        ],
        false,
    );
    let mut s = Scenario::new(
        &defs,
        &[
            (CAUSEWAY, A, Battlefield),
            ("Island", A, Battlefield),
            (RING, A, Battlefield),
            (SHROUD, A, Hand),
            (CONVERT, A, Hand),
            (UNMAKE, A, Hand),
        ],
        &[],
    );
    let mut rows = NativeRows::new("dependency");
    let probe = [Id(1), Id(2), Id(3)];
    rows.lands(&s, "older_source", &probe);
    fixture_cast(&mut s, 4);
    rows.lands(&s, "source_suppressed", &probe);
    fixture_cast(&mut s, 5);
    rows.lands(&s, "new_land_in_set", &probe);
    let shroud = fixture_permanent(&s, SHROUD);
    s.cast(6, Target::Object(shroud));
    rows.lands(&s, "restored", &probe);
    rows.finish();
    s.replay(&defs, "paired-land-dependency", [20, 20]);
}

#[test]
fn native_consumer_projection() {
    let defs = fixture_definitions();
    let fixture: serde_json::Value = serde_json::from_str(NATIVE_FIXTURE).unwrap();
    let mut setup = vec![
        (TARN, A, Battlefield),
        (TARN, A, Battlefield),
        (WASTE, A, Battlefield),
        (DUAL, A, Battlefield),
        ("Mountain", A, Battlefield),
        (DUAL, B, Battlefield),
        (SHROUD, A, Hand),
        ("Price of Progress", A, Hand),
        (UNMAKE, A, Hand),
    ];
    setup.extend(
        fixture["search_library"]
            .as_array()
            .unwrap()
            .iter()
            .map(|card| (card.as_str().unwrap(), A, Library)),
    );
    let mut s = Scenario::new(&defs, &setup, &[0; 3]);
    let mut rows = NativeRows::new("consumers");
    s.act(Action::ActivateFetch { source: Id(1) });
    let before = s.game.observe(A);
    rows.record(
        "fetch_paid",
        (before.state.life[A.index()], before.stack.len()),
    );
    fixture_cast(&mut s, 7);
    rows.lands(&s, "during_global", &[Id(3), Id(2), Id(4)]);
    s.pair();
    let Some(ResolutionPrompt::SearchLand { cards, .. }) = s.game.resolution_prompt(A).unwrap()
    else {
        panic!("missing already-paid search");
    };
    let mut candidates: Vec<_> = cards.iter().map(|card| card.card.as_str()).collect();
    candidates.sort_unstable();
    rows.record("search_candidates", candidates);
    let choice = fixture["search_choice"].as_str().unwrap();
    let old_falls = cards.iter().find(|card| card.card == choice).unwrap().id;
    s.act(Action::Resolve {
        choice: ResolutionChoice::SearchLand {
            card: Some(old_falls),
        },
    });
    let falls = fixture_permanent(&s, FALLS);
    assert_ne!(falls, old_falls);
    // Four cards remain, so one shuffle consumes three bounded draws.
    assert_eq!(s.game.recorded_random_outcomes(), [0; 3]);
    rows.record("shuffle_calls", [1]);
    let entered = s.game.observe(A);
    let object = entered
        .state
        .public_objects
        .iter()
        .find(|object| object.id == falls)
        .unwrap();
    rows.record("entry", (object.tapped, !entered.stack.is_empty()));
    s.act(Action::PayWithManaAbilities {
        action: Box::new(Action::CastSpell {
            spell: Id(8),
            payment: [0, 0, 0, 2, 0, 0],
        }),
        abilities: [Id(2), Id(5)]
            .into_iter()
            .map(|source| ManaUse {
                source,
                mana: Mana::Red,
            })
            .collect(),
    });
    s.pair();
    rows.record("price_life", s.game.observe(A).state.life);
    let shroud = fixture_permanent(&s, SHROUD);
    s.cast(9, Target::Object(shroud));
    rows.lands(&s, "restored", &[Id(3), Id(2), Id(4), falls]);
    let view = s.game.observe(A);
    let mut targets: Vec<_> = s
        .game
        .activation_prompt(A, Id(3))
        .unwrap()
        .targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("expected land target")
            };
            &view.characteristics[id].name
        })
        .collect();
    targets.sort_unstable();
    rows.record("wasteland_targets", targets);
    s.act(Action::ActivateLand {
        source: Id(3),
        target: Target::Object(Id(6)),
    });
    s.pair();
    let after = s.game.observe(A);
    rows.record(
        "resolved",
        [(A, WASTE), (B, DUAL)].map(|(owner, name)| {
            after.state.public_objects.iter().any(|object| {
                object.zone == Zone::Graveyard && object.owner == owner && object.card == name
            })
        }),
    );
    rows.finish();
    s.replay(&defs, "paired-land-consumers", [11, 18]);
}
