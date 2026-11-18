use mtg_core::{
    CounterKind, ObjectId as Id,
    Player::{self, One as A, Two as B},
    PublicObject, Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const FREE: [u16; 6] = [0; 6];
const BOUNCE: &str = "Recall Flare";
const DESTROY: &str = "Crushing Tide";

fn creature(
    triggers: Vec<EntryTrigger>,
    statics: impl IntoIterator<Item = StaticAbility>,
) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: Default::default(),
        stats: Stats::Fixed {
            power: 3,
            toughness: 5,
        },
        keywords: Default::default(),
        abilities: CreatureAbilities {
            enter_triggers: triggers,
            static_abilities: statics.into_iter().collect(),
            ..Default::default()
        },
    }
}

fn instant(effect: Effect) -> Definition {
    Definition::Instant {
        cost: Default::default(),
        effect,
    }
}

fn copy_effect(template_type: CardType) -> Effect {
    Effect::CopyPermanentToSource {
        template_type: Some(template_type),
    }
}

struct Script<'a> {
    game: Game<'a>,
    defs: &'a Definitions,
    setup: Setup,
    decisions: Vec<Decision>,
}

impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Self {
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        };
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            defs,
            setup,
            decisions: vec![],
        }
    }

    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game.act(actor, &action).unwrap();
        self.decisions.push(Decision { actor, action });
    }

    fn resolve(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn permanent(&mut self, hand: u64, creature: bool) {
        let spell = Id(hand);
        self.act(if creature {
            Action::CastCreature {
                spell,
                payment: FREE,
            }
        } else {
            Action::CastSpell {
                spell,
                payment: FREE,
            }
        });
        self.resolve();
    }

    fn cast(&mut self, hand: u64, target: Id) {
        self.act(Action::Cast {
            spell: Id(hand),
            target: Target::Object(target),
            payment: FREE,
        });
    }

    fn target_prompt(&self) -> TriggerTargetPrompt {
        self.game
            .trigger_target_prompt(self.game.decision_actor().unwrap())
            .unwrap()
            .unwrap()
    }

    fn choose_target(&mut self, target: Id) -> Id {
        let ability = self.target_prompt().ability.object;
        self.act(Action::ChooseTriggerTarget {
            ability,
            target: Some(Target::Object(target)),
        });
        ability
    }

    fn public(&self, card: &str, zone: Zone) -> Id {
        self.game
            .observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == card && o.zone == zone)
            .unwrap()
            .id
    }

    fn entry_copy(&mut self, template: Id) -> PermanentCopyEffect {
        let actor = self.game.decision_actor().unwrap();
        let prompt = self.game.replacement_prompt(actor).unwrap().unwrap();
        assert!(
            matches!(prompt.event, ReplacementEvent::EntryCopy { ref entry_copy, .. }
            if entry_copy.contains(&template))
        );
        self.act(Action::ChooseEntryCopy {
            template: Some(template),
        });
        PermanentCopyEffect::Entry(prompt.effects[0].id)
    }

    fn record(self, name: &str, life: [i32; 2]) -> rules::Recording {
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: Source {
                engine: "magic-ai".into(),
                revision: "M09".into(),
                file: "crates/mtg-runner/tests/m09_permanent_copy.rs".into(),
                method: name.into(),
                license: "project-original".into(),
            },
            setup: Some(self.setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: self.decisions.len(),
                life,
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: Some(self.game.observe(A).creatures),
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions: self.decisions,
        };
        let recorded = rules::execute(&case, self.defs).unwrap();
        let bytes = serde_json::to_vec_pretty(&recorded).unwrap();
        let decoded = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(recorded, decoded);
        rules::verify(&decoded, self.defs).unwrap();
        assert_eq!(
            recorded.checkpoints.last().unwrap().observations,
            [self.game.observe(A), self.game.observe(B)]
        );
        if let Some(dir) = std::env::var_os("MTG_M09_PERMANENT_COPY_EVIDENCE") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join(format!("{name}.json")), bytes).unwrap();
            std::fs::write(
                dir.join(format!("{name}-definitions.json")),
                serde_json::to_vec_pretty(self.defs).unwrap(),
            )
            .unwrap();
        }
        recorded
    }
}

fn object(view: &View, id: Id) -> &PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|o| o.id == id)
        .unwrap()
}

fn provenance(template: Id, effect: PermanentCopyEffect) -> Option<PermanentCopyProvenance> {
    Some(PermanentCopyProvenance { template, effect })
}

#[test]
fn in_place_copy_keeps_exchange_control_and_its_own_counters() {
    const FRAME: &str = "Tideglass Surveyor";
    const TEMPLATE: &str = "Reef Colony";
    const FODDER: &str = "Spare Stonefin";
    const OTHER: &str = "Ridge Grazer";
    let mut defs = Definitions::from([
        (
            FRAME.into(),
            creature(
                vec![
                    EntryTrigger::Targeted(copy_effect(CardType::Creature)),
                    EntryTrigger::Targeted(Effect::ExchangeControlOrSacrificeSource),
                ],
                [StaticAbility::Devour { multiplier: 1 }],
            ),
        ),
        (
            TEMPLATE.into(),
            creature(vec![], [StaticAbility::Devour { multiplier: 2 }]),
        ),
        (FODDER.into(), creature(vec![], [])),
        (OTHER.into(), creature(vec![], [])),
        (
            "Blue Tarn".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        (
            BOUNCE.into(),
            instant(Effect::ReturnNonlandPermanentAndDrawIfControlled),
        ),
        (
            DESTROY.into(),
            instant(Effect::DestroyPermanent {
                can_regenerate: false,
            }),
        ),
        (
            "Blooming Current".into(),
            instant(Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![
                    layers::Change::ModifyStats(3, 0),
                    layers::Change::Colors([Color::Red].into()),
                ],
                duration: continuous::Duration::UntilCleanup,
            }),
        ),
    ]);
    defs.set_continuous_effects(
        TEMPLATE,
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Source,
            changes: vec![
                layers::Change::ModifyStats(1, 0),
                layers::Change::Colors([Color::Green].into()),
            ],
        }],
    )
    .unwrap();

    let mut script = Script::new(
        &defs,
        &[
            (FRAME, A, Zone::Hand),
            (TEMPLATE, A, Zone::Hand),
            (FODDER, A, Zone::Battlefield),
            (FODDER, A, Zone::Battlefield),
            (OTHER, B, Zone::Battlefield),
            ("Blue Tarn", A, Zone::Battlefield),
            ("Blooming Current", A, Zone::Hand),
            (DESTROY, A, Zone::Hand),
            (BOUNCE, A, Zone::Hand),
            ("Blooming Current", A, Zone::Hand),
        ],
    );
    for (hand, sacrifice) in [(2, 3), (1, 4)] {
        script.permanent(hand, true);
        script.act(Action::Resolve {
            choice: ResolutionChoice::Devour {
                creatures: vec![Id(sacrifice)],
            },
        });
    }
    let template = script.public(TEMPLATE, Zone::Battlefield);
    let recipient = script.public(FRAME, Zone::Battlefield);
    let ordering = script.game.trigger_prompt(A).unwrap().unwrap();
    let ability = |effect| {
        ordering.abilities.iter().find_map(|spell|
        matches!(&spell.kind, SpellKind::PendingTargetedTrigger { effect: found, .. } if *found == effect)
            .then_some(spell.object)
    ).unwrap()
    };
    let copy = ability(copy_effect(CardType::Creature));
    let exchange = ability(Effect::ExchangeControlOrSacrificeSource);
    script.act(Action::OrderTriggers {
        abilities: vec![copy, exchange],
    });
    let prompt = script.target_prompt();
    assert_eq!(prompt.ability.object, copy);
    assert_eq!(
        prompt.targets,
        [Target::Object(Id(5)), Target::Object(template)]
    );
    assert_eq!(script.choose_target(template), copy);
    assert_eq!(script.choose_target(Id(5)), exchange);
    script.resolve();
    script.cast(7, template);
    script.resolve();
    script.cast(10, recipient);
    script.resolve();
    assert_eq!(
        script.game.observe(A).characteristics[&recipient].colors,
        [Color::Red].into()
    );
    script.resolve();

    let captured = provenance(
        template,
        PermanentCopyEffect::Ability {
            source: recipient,
            ability: copy,
        },
    );
    for viewer in [A, B] {
        let view = script.game.observe(viewer);
        let o = object(&view, recipient);
        assert_eq!((o.card.as_str(), o.owner, o.controller), (TEMPLATE, A, B));
        assert_eq!(o.uncopied_face.as_deref(), Some(FRAME));
        assert_eq!(o.permanent_copy, captured);
        assert_eq!(o.counters[&CounterKind::PlusOnePlusOne], 1);
        assert_eq!(view.characteristics[&recipient].stats, Some((8, 6)));
        assert_eq!(
            view.characteristics[&recipient].colors,
            [Color::Green].into()
        );
        assert_eq!(view.characteristics[&template].colors, [Color::Red].into());
        assert_eq!(view.characteristics[&template].stats, Some((9, 7)));
        assert_eq!(object(&view, Id(5)).controller, A);
        assert!(view.stack.is_empty());
    }
    script.cast(8, template);
    script.resolve();
    assert_eq!(
        object(&script.game.observe(B), recipient).permanent_copy,
        captured
    );
    script.cast(9, recipient);
    script.resolve();
    for viewer in [A, B] {
        let view = script.game.observe(viewer);
        assert!(view.state.public_objects.iter().all(|o| o.id != recipient));
        assert_eq!(object(&view, Id(5)).controller, A);
        assert_eq!(view.state.own_hand.len(), usize::from(viewer == A));
        if viewer == A {
            let fresh = &view.state.own_hand[0];
            assert_ne!(fresh.id, recipient);
            assert_eq!(
                (fresh.card.as_str(), fresh.owner, fresh.controller),
                (FRAME, A, A)
            );
            assert!(fresh.permanent_copy.is_none());
            assert!(fresh.counters.is_empty());
        }
    }
    let record = script.record("exchanged-permanent-copies-in-place", [20; 2]);
    for viewer in [A, B] {
        let mut tampered = record.clone();
        let o = tampered
            .checkpoints
            .iter_mut()
            .find_map(|checkpoint| {
                checkpoint.observations[viewer.index()]
                    .state
                    .public_objects
                    .iter_mut()
                    .find(|o| o.id == recipient && o.permanent_copy.is_some())
            })
            .unwrap();
        o.permanent_copy.as_mut().unwrap().template = Id(5);
        assert_eq!(
            rules::verify(&tampered, &defs),
            Err("rules recording mismatch".into())
        );
    }
}

#[test]
fn copies_a_leveled_class_and_preserves_the_recipients_level_when_recopied() {
    const SCHOOL: &str = "Stormglass School";
    const LATER: &str = "Cloudscript School";
    const FRAME: &str = "Script Lantern";
    const ENTRANT: &str = "Casting Wax";
    let level = |on_gain| ClassLevel {
        cost: Default::default(),
        on_gain,
        cast_triggers: vec![],
    };
    let defs = Definitions::from([
        (
            SCHOOL.into(),
            Definition::Class {
                cost: Default::default(),
                enter_triggers: vec![TriggeredAbility {
                    instructions: vec![Instruction::GainLife { amount: 2 }],
                }],
                levels: vec![level(Some(copy_effect(CardType::Enchantment)))],
            },
        ),
        (
            LATER.into(),
            Definition::Class {
                cost: Default::default(),
                enter_triggers: vec![],
                levels: vec![level(None), level(None)],
            },
        ),
        (
            FRAME.into(),
            creature(
                vec![EntryTrigger::Targeted(copy_effect(CardType::Enchantment))],
                [],
            ),
        ),
        (
            ENTRANT.into(),
            creature(
                vec![],
                [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Enchantment,
                }],
            ),
        ),
    ]);
    let mut script = Script::new(
        &defs,
        &[
            (SCHOOL, A, Zone::Battlefield),
            (FRAME, A, Zone::Hand),
            (LATER, A, Zone::Hand),
            (ENTRANT, A, Zone::Hand),
        ],
    );
    script.act(Action::GainClassLevel {
        source: Id(1),
        payment: FREE,
    });
    script.resolve();
    script.permanent(2, true);
    let recipient = script.public(FRAME, Zone::Battlefield);
    let ability = script.choose_target(Id(1));
    script.resolve();
    for viewer in [A, B] {
        let view = script.game.observe(viewer);
        let o = object(&view, recipient);
        assert_eq!(object(&view, Id(1)).class_level, 2);
        assert_eq!(o.class_level, 1);
        assert_eq!(
            o.permanent_copy,
            provenance(
                Id(1),
                PermanentCopyEffect::Ability {
                    source: recipient,
                    ability
                }
            )
        );
        assert_eq!(view.state.life, [20; 2]);
    }
    assert_eq!(
        script.game.class_level_prompt(A, recipient).unwrap().level,
        2
    );
    script.permanent(4, true);
    let effect = script.entry_copy(recipient);
    let entrant = script
        .game
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.uncopied_face.as_deref() == Some(ENTRANT))
        .unwrap()
        .id;
    script.resolve(); // The copied printed entry ability triggers on entry.
    for viewer in [A, B] {
        let view = script.game.observe(viewer);
        let o = object(&view, entrant);
        assert_eq!(o.class_level, 1);
        assert_eq!(o.permanent_copy, provenance(recipient, effect));
        assert_eq!(view.state.life, [22, 20]);
    }

    script.permanent(3, false);
    let later = script.public(LATER, Zone::Battlefield);
    script.act(Action::GainClassLevel {
        source: recipient,
        payment: FREE,
    });
    script.resolve();
    let recopy = script.choose_target(later);
    script.resolve();
    for viewer in [A, B] {
        let view = script.game.observe(viewer);
        let o = object(&view, recipient);
        assert_eq!(
            (o.card.as_str(), o.uncopied_face.as_deref(), o.class_level),
            (LATER, Some(FRAME), 2)
        );
        assert_eq!(
            o.permanent_copy,
            provenance(
                later,
                PermanentCopyEffect::Ability {
                    source: recipient,
                    ability: recopy
                }
            )
        );
        assert_eq!(object(&view, entrant).card, SCHOOL);
    }
    assert_eq!(
        script.game.class_level_prompt(A, recipient).unwrap().level,
        3
    );
    script.record("class-copy-and-recopy", [22, 20]);
}

#[test]
fn in_place_copy_of_a_back_face_restores_the_recipients_physical_front() {
    const FRONT: &str = "Sealed Observatory";
    const BACK: &str = "Meridian Surveyor";
    const TEMPLATE_FRONT: &str = "Chalk Rampart";
    const TEMPLATE_BACK: &str = "Azure Navigator";
    let siege = |back: &str| Definition::Siege {
        cost: Default::default(),
        defense: 4,
        back_face: back.into(),
        enter_triggers: vec![],
    };
    let mut defs = Definitions::from([
        (FRONT.into(), siege(BACK)),
        (
            BACK.into(),
            creature(
                vec![EntryTrigger::Targeted(copy_effect(CardType::Creature))],
                [],
            ),
        ),
        (TEMPLATE_FRONT.into(), siege(TEMPLATE_BACK)),
        (TEMPLATE_BACK.into(), creature(vec![], [])),
        (
            "Hinge Lantern".into(),
            Definition::Enchantment {
                static_abilities: [StaticAbility::PermanentsEnterBackFaceUp {
                    controller: EntryController::Any,
                }]
                .into(),
                cost: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        (
            BOUNCE.into(),
            instant(Effect::ReturnNonlandPermanentAndDrawIfControlled),
        ),
        (
            DESTROY.into(),
            instant(Effect::DestroyPermanent {
                can_regenerate: false,
            }),
        ),
    ]);
    defs.set_color_indicator(TEMPLATE_BACK, [Color::Blue].into())
        .unwrap();
    let mut script = Script::new(
        &defs,
        &[
            ("Hinge Lantern", A, Zone::Battlefield),
            (FRONT, A, Zone::Hand),
            (TEMPLATE_FRONT, A, Zone::Hand),
            (DESTROY, A, Zone::Hand),
            (BOUNCE, B, Zone::Hand),
        ],
    );
    script.permanent(3, false);
    let template = script.public(TEMPLATE_BACK, Zone::Battlefield);
    script.permanent(2, false);
    let recipient = script.public(BACK, Zone::Battlefield);
    let ability = script.choose_target(template);
    script.resolve();
    let faces = script.game.object_faces(recipient).unwrap();
    assert_eq!(
        (faces.original, faces.underlying, faces.effective),
        (FRONT, BACK, TEMPLATE_BACK)
    );
    let captured = provenance(
        template,
        PermanentCopyEffect::Ability {
            source: recipient,
            ability,
        },
    );
    assert_eq!(faces.permanent_copy, captured);
    for viewer in [A, B] {
        let view = script.game.observe(viewer);
        assert_eq!(object(&view, recipient).permanent_copy, captured);
        assert!(object(&view, recipient).copies_back_face);
        assert_eq!(view.transformed_fronts[&recipient], FRONT);
        assert_eq!(view.mana_values[&recipient], 0);
        assert_eq!(
            view.characteristics[&recipient].colors,
            [Color::Blue].into()
        );
    }
    script.cast(4, template);
    script.resolve();
    script.act(Action::Pass);
    script.cast(5, recipient);
    script.resolve();
    let view = script.game.observe(A);
    assert!(view.transformed_fronts.is_empty());
    let fresh = &view.state.own_hand[0];
    assert_ne!(fresh.id, recipient);
    assert_eq!(fresh.card, FRONT);
    assert!(fresh.permanent_copy.is_none() && !fresh.copies_back_face);
    script.record("in-place-copy-of-back-face", [20; 2]);
}

#[test]
fn a_departed_source_or_template_does_not_bind_to_its_new_identity() {
    const FRAME: &str = "Alabaster Kite";
    const TEMPLATE: &str = "Grove Sentry";
    let defs = Definitions::from([
        (
            FRAME.into(),
            creature(
                vec![EntryTrigger::Targeted(copy_effect(CardType::Creature))],
                [],
            ),
        ),
        (TEMPLATE.into(), creature(vec![], [])),
        (
            BOUNCE.into(),
            instant(Effect::ReturnNonlandPermanentAndDrawIfControlled),
        ),
    ]);
    for (remove_source, name) in [
        (true, "copy-source-departs"),
        (false, "copy-template-departs"),
    ] {
        let mut script = Script::new(
            &defs,
            &[
                (FRAME, A, Zone::Hand),
                (TEMPLATE, A, Zone::Battlefield),
                (BOUNCE, B, Zone::Hand),
            ],
        );
        script.permanent(1, true);
        let recipient = script.public(FRAME, Zone::Battlefield);
        script.choose_target(Id(2));
        script.act(Action::Pass);
        script.cast(3, if remove_source { recipient } else { Id(2) });
        script.resolve();
        script.resolve();
        for viewer in [A, B] {
            let view = script.game.observe(viewer);
            let survivor = object(&view, if remove_source { Id(2) } else { recipient });
            assert_eq!(survivor.card, if remove_source { TEMPLATE } else { FRAME });
            assert!(survivor.permanent_copy.is_none());
        }
        script.record(name, [20; 2]);
    }
}
