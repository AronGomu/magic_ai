//! Project-authored layer 4 cases through real actions and ordinary rules replay.
use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone::{self, Battlefield, Hand, Library},
    game::{
        continuous::{Duration, Selection, StaticEffect},
        layers::Change,
        *,
    },
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

fn set(types: impl IntoIterator<Item = BasicLandType>) -> Change {
    Change::SetBasicLandTypes(types.into_iter().collect())
}

fn targeted(effect: Effect) -> Definition {
    Definition::TargetedSpell {
        cost: Default::default(),
        timing: SpellTiming::Instant,
        effect,
    }
}

fn edit(changes: Vec<Change>, duration: Duration) -> Definition {
    targeted(Effect::ChangeCharacteristics {
        target_type: Some(CardType::Land),
        changes,
        duration,
    })
}

struct Scenario<'a> {
    game: Game<'a>,
    start: Setup,
    decisions: Vec<Decision>,
    observations: Vec<[View; 2]>,
}

impl<'a> Scenario<'a> {
    fn new(defs: &'a Definitions, rows: &[(&str, Player, Zone)], random: &[u64]) -> Self {
        let start = Setup {
            active: A,
            life: [20; 2],
            objects: rows
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        };
        let game = Game::with_turns_and_random(defs, &start, random).unwrap();
        let observations = vec![[game.observe(A), game.observe(B)]];
        Self {
            game,
            start,
            decisions: vec![],
            observations,
        }
    }

    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game
            .act(actor, &action)
            .unwrap_or_else(|err| panic!("{actor:?}: {action:?}: {err:?}"));
        self.decisions.push(Decision { actor, action });
        self.observations
            .push([self.game.observe(A), self.game.observe(B)]);
    }

    fn reject(&mut self, action: Action) {
        let before = self.game.snapshot().clone();
        let actor = self.game.decision_actor().unwrap();
        assert!(
            self.game.act(actor, &action).is_err(),
            "{actor:?}: {action:?}"
        );
        assert_eq!(self.game.snapshot(), &before);
    }

    fn pair(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn cast(&mut self, spell: u64, target: Target) {
        self.act(Action::Cast {
            spell: Id(spell),
            target,
            payment: [0; 6],
        });
        self.pair();
    }

    fn land(&self, id: Id, subtypes: &[&str], basic: bool) {
        for seat in [A, B] {
            let view = self.game.observe(seat);
            let land = &view.characteristics[&id];
            assert!(land.types.contains(&CardType::Land));
            assert_eq!(land.supertypes.contains("Basic"), basic);
            assert_eq!(
                land.subtypes.iter().map(String::as_str).collect::<Vec<_>>(),
                subtypes
            );
        }
    }

    fn island_returns(&self, expected: &[Id]) {
        let prompt = self.game.cast_prompt_for_payment(A, Id(5), true).unwrap();
        assert_eq!(
            prompt.alternative,
            (!expected.is_empty()).then(|| AlternativePrompt::ReturnLand {
                candidates: expected.to_vec(),
            }),
        );
    }

    fn replay(self, defs: &Definitions, name: &str, life: [i32; 2]) {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            setup: Some(self.start),
            opening: None,
            decisions: self.decisions,
            random_outcomes: self.game.recorded_random_outcomes().to_vec(),
            source: Source {
                engine: "official-rules".into(),
                revision: "2026-11-06".into(),
                file: "data/rules/MagicCompRules-20261106.txt".into(),
                method: "205.3i, 305.6–.8, 400.7, 613.1d, 613.7–.8, 614.12".into(),
                license: "Rules referenced; project-owned scenario".into(),
            },
            assertions: vec![Expected {
                checkpoint: 0,
                life: [20; 2],
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
        };
        let record = rules::execute(&case, defs).unwrap();
        assert_eq!(self.observations.last().unwrap()[0].state.life, life);
        assert!(
            record
                .checkpoints
                .iter()
                .map(|c| &c.observations)
                .eq(&self.observations)
        );
        let round_trip = serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
        let definitions = serde_json::from_str(&serde_json::to_string(defs).unwrap()).unwrap();
        rules::verify(&round_trip, &definitions).unwrap();
        let mut changed = round_trip;
        changed.checkpoints.last_mut().unwrap().observations[B.index()]
            .characteristics
            .clear();
        assert!(rules::verify(&changed, defs).is_err());
    }
}

#[test]
fn static_setting_suppresses_land_abilities_and_entry_text_until_its_source_leaves() {
    use BasicLandType::{Island, Mountain};
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Basalt Shroud".into(),
        Definition::Enchantment {
            cost: Default::default(),
            static_abilities: [StaticAbility::Flash].into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.set_continuous_effects(
        "Basalt Shroud",
        vec![StaticEffect {
            selection: Selection::NonbasicLands,
            changes: vec![set([Mountain])],
        }],
    )
    .unwrap();
    defs.insert(
        "Tide Vault".into(),
        Definition::TriggeredLand {
            types: [Island].into(),
            enters_tapped: true,
            enter_triggers: vec![TriggeredAbility {
                instructions: vec![Instruction::EachOpponentLosesLife { amount: 1 }],
            }],
            enters_tapped_unless: None,
            untapped_triggers: vec![],
        },
    );
    defs.insert(
        "Overloaded Beacon".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Blue],
                amount: 2,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 1,
            },
        },
    );
    defs.insert(
        "Dissolve Shroud".into(),
        targeted(Effect::DestroyPermanent {
            can_regenerate: true,
        }),
    );

    let mut s = Scenario::new(
        &defs,
        &[
            ("Scalding Tarn", A, Battlefield),
            ("Scalding Tarn", A, Battlefield),
            ("Wasteland", A, Battlefield),
            ("Island", A, Battlefield),
            ("Daze", A, Hand),
            ("Basalt Shroud", A, Hand),
            ("Tide Vault", A, Library),
            ("Mountain", A, Library),
            ("Wasteland", A, Library),
            ("Overloaded Beacon", A, Battlefield),
            ("Dissolve Shroud", A, Hand),
            ("Island", B, Library),
        ],
        &[0],
    );
    assert_eq!(s.game.mana_prompt(A, Id(10)).unwrap().amount, 2);
    s.act(Action::ActivateFetch { source: Id(1) });
    s.act(Action::CastSpell {
        spell: Id(6),
        payment: [0; 6],
    });
    s.pair();
    let shroud = s
        .game
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Basalt Shroud" && o.zone == Battlefield)
        .unwrap()
        .id;
    s.island_returns(&[Id(4)]);
    for id in [Id(2), Id(3), Id(10)] {
        s.land(id, &["Mountain"], false);
        let mana = s.game.mana_prompt(A, id).unwrap();
        assert_eq!(
            (mana.choices, mana.amount, mana.cost, mana.damage_controller),
            (vec![Mana::Red], 1, ManaActivationCost::Tap, 0)
        );
    }
    let priority = s.game.priority_prompt(A).unwrap();
    assert!(priority.mana_sources.contains(&Id(2)));
    assert!(priority.fetch_sources.is_empty());
    assert!(priority.targeted_ability_sources.is_empty());
    s.reject(Action::ActivateFetch { source: Id(2) });
    s.reject(Action::ActivateLand {
        source: Id(3),
        target: Target::Object(Id(10)),
    });
    s.act(Action::TapLand {
        source: Id(10),
        mana: Mana::Red,
    });
    assert_eq!(s.game.observe(A).mana[A.index()][Mana::Red.index()], 1);
    s.pair();

    // The original fetch ability is independent of the source and performs
    // its ordinary library search; the selected land changes only as it enters.
    let Some(ResolutionPrompt::SearchLand { cards, .. }) = s.game.resolution_prompt(A).unwrap()
    else {
        panic!("expected the stacked fetch to resolve")
    };
    assert_eq!(
        cards.iter().map(|card| card.id).collect::<Vec<_>>(),
        [Id(7), Id(8)]
    );
    assert!(!matches!(s.game.resolution_prompt(B), Ok(Some(_))));
    s.reject(Action::Resolve {
        choice: ResolutionChoice::SearchLand { card: Some(Id(9)) },
    });
    s.act(Action::Resolve {
        choice: ResolutionChoice::SearchLand { card: Some(Id(7)) },
    });
    let view = s.game.observe(A);
    let vault = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Tide Vault")
        .unwrap();
    assert_ne!(vault.id, Id(7));
    assert_eq!(vault.zone, Battlefield);
    assert!(!vault.tapped);
    assert!(view.stack.is_empty());
    let vault = vault.id;
    s.land(vault, &["Mountain"], false);

    s.cast(11, Target::Object(shroud));
    s.land(vault, &["Island"], false);
    s.island_returns(&[Id(4), vault]);
    assert_eq!(s.game.mana_prompt(A, vault).unwrap().choices, [Mana::Blue]);
    assert!(
        s.game
            .priority_prompt(A)
            .unwrap()
            .fetch_sources
            .contains(&Id(2))
    );
    assert!(
        s.game
            .activation_prompt(A, Id(3))
            .unwrap()
            .targets
            .contains(&Target::Object(vault))
    );
    s.replay(&defs, "basalt-shroud-fetch-and-entry", [19, 20]);
}

#[test]
fn timestamps_cleanup_and_layer_six_recompute_the_land_mana_and_targeting() {
    use BasicLandType::{Forest, Island, Mountain, Swamp};
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Clay Cut".into(),
        edit(vec![set([Mountain, Island])], Duration::Indefinite),
    );
    defs.insert(
        "Bog Cut".into(),
        edit(vec![set([Swamp])], Duration::UntilCleanup),
    );
    defs.insert(
        "Graft a Grove".into(),
        edit(
            vec![Change::Subtypes {
                add: ["Forest".into()].into(),
                remove: Default::default(),
            }],
            Duration::UntilCleanup,
        ),
    );
    defs.insert(
        "Quiet the Ground".into(),
        edit(vec![Change::RemoveAbilities], Duration::UntilCleanup),
    );
    defs.insert("Field Ping".into(), targeted(Effect::Damage { amount: 1 }));
    defs.insert(
        "Lift the Ground".into(),
        edit(vec![Change::Ability("Flying".into())], Duration::Indefinite),
    );
    let mut s = Scenario::new(
        &defs,
        &[
            ("Wasteland", A, Battlefield),
            ("Island", A, Battlefield),
            ("Tundra", A, Battlefield),
            ("Volcanic Island", B, Battlefield),
            ("Daze", A, Hand),
            ("Clay Cut", A, Hand),
            ("Bog Cut", A, Hand),
            ("Graft a Grove", A, Hand),
            ("Quiet the Ground", A, Hand),
            ("Lift the Ground", A, Hand),
            ("Price of Progress", A, Hand),
            ("Clay Cut", A, Hand),
            ("Field Ping", B, Hand),
            ("Island", A, Library),
            ("Island", B, Library),
        ],
        &[],
    );
    s.cast(6, Target::Object(Id(3)));
    s.cast(12, Target::Object(Id(2)));
    s.island_returns(&[Id(2), Id(3)]);
    s.cast(7, Target::Object(Id(3)));
    s.land(Id(3), &["Swamp"], false);
    s.island_returns(&[Id(2)]);
    s.cast(8, Target::Object(Id(3)));
    s.land(Id(3), &["Forest", "Swamp"], false);
    assert_eq!(
        s.game.mana_prompt(A, Id(3)).unwrap().choices,
        [Swamp.mana(), Forest.mana()]
    );
    s.cast(9, Target::Object(Id(3)));
    s.cast(10, Target::Object(Id(3)));
    assert_eq!(s.game.mana_prompt(A, Id(3)), Err(Error::IllegalObject));
    assert!(
        !s.game
            .priority_prompt(A)
            .unwrap()
            .mana_sources
            .contains(&Id(3))
    );
    assert_eq!(
        s.game.observe(A).characteristics[&Id(3)].abilities,
        ["Flying".into()].into()
    );
    s.reject(Action::TapLand {
        source: Id(3),
        mana: Mana::Green,
    });

    let targets = s.game.activation_prompt(A, Id(1)).unwrap().targets;
    assert!(targets.contains(&Target::Object(Id(3))));
    assert!(!targets.contains(&Target::Object(Id(2))));
    s.reject(Action::ActivateLand {
        source: Id(1),
        target: Target::Object(Id(2)),
    });

    // Fund Price from the set basic and Wasteland. Price sees both current
    // nonbasics on A's side and one on B's side through the changed subtypes.
    s.act(Action::PayWithManaAbilities {
        action: Box::new(Action::CastSpell {
            spell: Id(11),
            payment: [0, 0, 0, 1, 0, 1],
        }),
        abilities: vec![
            ManaUse {
                source: Id(2),
                mana: Mana::Red,
            },
            ManaUse {
                source: Id(1),
                mana: Mana::Colorless,
            },
        ],
    });
    s.pair();
    assert_eq!(s.game.observe(A).state.life, [16, 18]);

    // Pass through cleanup, which ends the newer setter, additive effect and
    // ability loss together and leaves the old setter and the grant in place.
    for _ in 0..16 {
        if s.game.observe(A).turn.unwrap().number == 2 {
            break;
        }
        match s.game.turn_prompt(A).unwrap() {
            Some(TurnPrompt::Attackers(_)) => s.act(Action::DeclareAttackers { attackers: vec![] }),
            _ => s.pair(),
        }
    }
    assert_eq!(s.game.observe(A).turn.unwrap().number, 2);
    s.land(Id(2), &["Island", "Mountain"], true);
    s.land(Id(3), &["Island", "Mountain"], false);
    assert_eq!(
        s.game.observe(B).characteristics[&Id(3)].abilities,
        [
            "Flying".into(),
            "{T}: Add {U}".into(),
            "{T}: Add {R}".into()
        ]
        .into(),
    );
    s.act(Action::Cast {
        spell: Id(13),
        target: Target::Player(A),
        payment: [0; 6],
    });
    let spell = s.game.observe(B).stack[0].object;
    s.act(Action::Pass);
    assert_eq!(
        s.game.mana_prompt(A, Id(3)).unwrap().choices,
        [Mana::Blue, Mana::Red]
    );
    s.island_returns(&[Id(2), Id(3)]);
    s.act(Action::CastAlternative {
        spell: Id(5),
        target: Target::Object(spell),
        alternative: AlternativePayment::ReturnLand { land: Id(3) },
    });
    let view = s.game.observe(A);
    let returned = view
        .state
        .own_hand
        .iter()
        .find(|o| o.card == "Tundra")
        .unwrap();
    assert_ne!(returned.id, Id(3));
    assert!(!view.characteristics.contains_key(&Id(3)));
    assert_eq!(
        view.characteristics[&returned.id].subtypes,
        ["Island".into(), "Plains".into()].into()
    );
    s.pair();
    s.act(Action::Resolve {
        choice: ResolutionChoice::PayMana { payment: None },
    });
    s.replay(&defs, "land-timestamp-and-layer-six-cleanup", [16, 18]);
}

#[test]
fn type_dependencies_include_new_lands_and_disable_a_land_static_ability_before_it_starts() {
    use BasicLandType::{Forest, Mountain};
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Old Causeway".into(),
        Definition::TypedLand {
            types: [Forest].into(),
            life_for_untapped: None,
        },
    );
    defs.insert(
        "Basalt Shroud".into(),
        Definition::Enchantment {
            cost: Default::default(),
            static_abilities: Default::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.insert(
        "Shale Sentinel".into(),
        Definition::Creature {
            cost: Default::default(),
            additional_types: [CardType::Artifact].into(),
            keywords: [Keyword::Haste].into(),
            abilities: Default::default(),
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
        },
    );
    defs.set_creature_subtypes("Shale Sentinel", ["Golem".into()])
        .unwrap();
    defs.set_continuous_effects(
        "Old Causeway",
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Battlefield,
                card_type: Some(CardType::Land),
                color: None,
                controller: None,
            },
            changes: vec![
                Change::Subtypes {
                    add: ["Gate".into()].into(),
                    remove: Default::default(),
                },
                Change::Colors([Color::Green].into()),
            ],
        }],
    )
    .unwrap();
    defs.set_continuous_effects(
        "Basalt Shroud",
        vec![StaticEffect {
            selection: Selection::NonbasicLands,
            changes: vec![set([Mountain])],
        }],
    )
    .unwrap();
    defs.insert(
        "Raise the Terrace".into(),
        targeted(Effect::ChangeCharacteristics {
            target_type: Some(CardType::Creature),
            changes: vec![Change::AddTypesAndSubtypes {
                types: [CardType::Land].into(),
                subtypes: ["Desert".into()].into(),
            }],
            duration: Duration::Indefinite,
        }),
    );
    defs.insert(
        "Windwork".into(),
        targeted(Effect::ChangeCharacteristics {
            target_type: Some(CardType::Creature),
            changes: vec![Change::Ability("Flying".into())],
            duration: Duration::Indefinite,
        }),
    );
    defs.insert(
        "Dissolve Shroud".into(),
        targeted(Effect::DestroyPermanent {
            can_regenerate: true,
        }),
    );

    let mut s = Scenario::new(
        &defs,
        &[
            ("Old Causeway", A, Battlefield),
            ("Island", A, Battlefield),
            ("Shale Sentinel", A, Battlefield),
            ("Basalt Shroud", A, Hand),
            ("Raise the Terrace", A, Hand),
            ("Dissolve Shroud", A, Hand),
            ("Windwork", A, Hand),
        ],
        &[],
    );
    s.land(Id(2), &["Gate", "Island"], true);
    s.cast(7, Target::Object(Id(3)));
    s.act(Action::CastSpell {
        spell: Id(4),
        payment: [0; 6],
    });
    s.pair();
    s.land(Id(1), &["Mountain"], false);
    s.land(Id(2), &["Island"], true);
    assert!(s.game.observe(B).characteristics[&Id(2)].colors.is_empty());

    // The older Shroud must wait for the newer type effect to add a land to
    // its affected set, then replace Desert while preserving Golem and card types.
    s.cast(5, Target::Object(Id(3)));
    s.land(Id(3), &["Golem", "Mountain"], false);
    let changed = &s.game.observe(A).characteristics[&Id(3)];
    assert_eq!(
        changed.types,
        [CardType::Artifact, CardType::Creature, CardType::Land].into()
    );
    assert_eq!(changed.stats, Some((2, 2)));
    assert_eq!(
        changed.abilities,
        ["{T}: Add {R}".into(), "Flying".into()].into()
    );
    assert!(
        s.game
            .priority_prompt(A)
            .unwrap()
            .mana_sources
            .contains(&Id(3))
    );

    let shroud = s
        .game
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Basalt Shroud" && o.zone == Battlefield)
        .unwrap()
        .id;
    s.cast(6, Target::Object(shroud));
    s.land(Id(3), &["Desert", "Gate", "Golem"], false);
    s.land(Id(1), &["Forest", "Gate"], false);
    assert_eq!(s.game.mana_prompt(A, Id(1)).unwrap().choices, [Mana::Green]);
    assert_eq!(
        s.game.observe(A).characteristics[&Id(2)].colors,
        [Color::Green].into()
    );
    assert!(
        s.game.observe(A).characteristics[&Id(3)]
            .abilities
            .contains("Haste")
    );
    s.replay(&defs, "land-type-dependency-and-restoration", [20, 20]);
}

#[path = "common/m06_land_native.rs"]
mod native;
