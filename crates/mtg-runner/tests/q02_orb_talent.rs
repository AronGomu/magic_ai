//! Project-original interaction scripts for CARD27 and CARD29.
use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    PublicObject, Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const ORB: &str = "Torpor Orb";
const TALENT: &str = "Stormchaser's Talent";
const DRAKE: &str = "Gilded Drake";
const OTTER: &str = "Otter Token";
const COPY: &str = "Echo Lens";
const SWEEP: &str = "Groundglass Sweep";
const MIMIC: &str = "Casting Wax";
const FREE: [u16; 6] = [0; 6];

fn payment(mana: Mana, amount: u16) -> [u16; 6] {
    let mut pool = FREE;
    pool[mana.index()] = amount;
    pool
}

struct Script<'a> {
    game: Game<'a>,
    defs: &'a Definitions,
    case: Case,
    views: Vec<[View; 2]>,
}

impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, name: &str, objects: Vec<(&str, Player, Zone)>) -> Self {
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        };
        let game = Game::with_turns(defs, &setup).unwrap();
        Self {
            views: vec![[game.observe(A), game.observe(B)]],
            game,
            defs,
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.into(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "Q02 CARD27/CARD29".into(),
                    file: file!().into(),
                    method: name.into(),
                    license: "project".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
        }
    }

    fn act(&mut self, action: Action) {
        let actor = self.game.decision_actor().unwrap();
        self.game
            .act(actor, &action)
            .unwrap_or_else(|e| panic!("{actor:?} {action:?}: {e}"));
        self.case.decisions.push(Decision { actor, action });
        self.views
            .push([self.game.observe(A), self.game.observe(B)]);
    }

    fn reject(&mut self, actor: Player, action: Action) {
        let before = self.game.snapshot().clone();
        let tape = self.game.recorded_random_outcomes().to_vec();
        assert!(self.game.act(actor, &action).is_err(), "{action:?}");
        assert_eq!(self.game.snapshot(), &before);
        assert_eq!(self.game.recorded_random_outcomes(), tape);
    }

    fn resolve(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }

    fn fund(&mut self, action: Action, card: &str, mana: Mana, amount: u16) {
        let actor = self.game.decision_actor().unwrap();
        let abilities: Vec<_> = self
            .game
            .observe(actor)
            .state
            .public_objects
            .iter()
            .filter(|o| {
                o.card == card && o.controller == actor && o.zone == Zone::Battlefield && !o.tapped
            })
            .take(amount.into())
            .map(|o| ManaUse { source: o.id, mana })
            .collect();
        assert_eq!(abilities.len(), usize::from(amount));
        let preview = self
            .game
            .mana_payment_prompt(actor, &action, &abilities)
            .unwrap();
        assert_eq!(
            preview.cost.mana_payment(preview.available),
            Some(payment(mana, amount))
        );
        self.act(Action::PayWithManaAbilities {
            action: Box::new(action.with_mana_allocation(payment(mana, amount)).unwrap()),
            abilities,
        });
    }

    fn top(&self) -> Id {
        self.game.observe(A).stack.last().unwrap().object
    }

    fn public(&self, card: &str, zone: Zone) -> PublicObject {
        let find = |p| {
            self.game
                .observe(p)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.card == card && o.zone == zone)
                .unwrap_or_else(|| {
                    panic!(
                        "{card} missing in {zone:?} after {:?}",
                        self.case.decisions.last()
                    )
                })
        };
        let object = find(A);
        assert_eq!(object, find(B));
        object
    }

    fn order(&mut self, count: usize) {
        let prompt = self.game.trigger_prompt(A).unwrap().unwrap();
        assert_eq!(prompt.abilities.len(), count);
        self.act(Action::OrderTriggers {
            abilities: prompt
                .abilities
                .iter()
                .map(|ability| ability.object)
                .collect(),
        });
    }

    fn verify(mut self) {
        let last = &self.views.last().unwrap()[0];
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life: last.state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: Some(last.creatures.clone()),
            hand_sizes: None,
            library_sizes: None,
        });
        let recording = rules::execute(&self.case, self.defs).unwrap();
        assert!(
            recording
                .checkpoints
                .iter()
                .map(|c| &c.observations)
                .eq(&self.views)
        );
        rules::verify(&recording, self.defs).unwrap();
        let bytes = serde_json::to_vec(&recording).unwrap();
        assert_eq!(
            bytes,
            serde_json::to_vec(&rules::execute(&self.case, self.defs).unwrap()).unwrap()
        );
        let mut tampered = recording.clone();
        tampered.checkpoints.last_mut().unwrap().observations[1]
            .state
            .life[0] -= 1;
        assert!(rules::verify(&tampered, self.defs).is_err());
        if let Some(dir) = std::env::var_os("MTG_Q02_ORB_TALENT_RECORDINGS") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join(format!("{}.json", self.case.name)), bytes).unwrap();
            std::fs::write(
                dir.join(format!("{}-definitions.json", self.case.name)),
                serde_json::to_vec(self.defs).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn orb_timing_controls_detection_and_preserves_a_queued_exchange() {
    const FLASH_ORB: &str = "Flash Orb timing fixture";
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Test timing only. Registered Torpor Orb still uses ordinary artifact timing.
    let mut flash_orb = defs[ORB].clone();
    let Definition::Artifact {
        static_abilities, ..
    } = &mut flash_orb
    else {
        unreachable!();
    };
    static_abilities.insert(StaticAbility::Flash);
    defs.insert(FLASH_ORB.into(), flash_orb);
    for before_entry in [true, false] {
        let mut s = Script::new(
            &defs,
            if before_entry {
                "orb-before-drake"
            } else {
                "orb-after-drake"
            },
            vec![
                (DRAKE, A, Zone::Hand),
                (FLASH_ORB, B, Zone::Hand),
                (OTTER, B, Zone::Battlefield),
                ("Abrade", A, Zone::Hand),
                ("Island", A, Zone::Battlefield),
                ("Island", A, Zone::Battlefield),
                ("Island", B, Zone::Battlefield),
                ("Island", B, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
            ],
        );
        s.fund(
            Action::CastCreature {
                spell: Id(1),
                payment: FREE,
            },
            "Island",
            Mana::Blue,
            2,
        );
        let exchange = if before_entry {
            None
        } else {
            s.resolve();
            let prompt = s.game.trigger_target_prompt(A).unwrap().unwrap();
            s.act(Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Object(Id(3))),
            });
            Some(s.game.observe(A).stack)
        };
        s.act(Action::Pass);
        s.fund(
            Action::CastSpell {
                spell: Id(2),
                payment: FREE,
            },
            "Island",
            Mana::Blue,
            2,
        );
        s.resolve();
        // Prowess from the artifact cast resolves above the artifact.
        assert_eq!(
            s.game
                .observe(A)
                .creatures
                .iter()
                .find(|c| c.object == Id(3))
                .unwrap()
                .power,
            2
        );
        s.resolve();
        let orb = s.public(FLASH_ORB, Zone::Battlefield);
        assert_ne!(orb.id, Id(2));
        if let Some(queued) = exchange {
            assert_eq!(s.game.observe(A).stack, queued);
            assert_eq!(s.game.observe(B).stack, queued);
        }
        s.resolve();
        assert!(s.game.observe(A).stack.is_empty());
        assert!(s.game.trigger_target_prompt(A).unwrap().is_none());
        let drake = s.public(DRAKE, Zone::Battlefield);
        assert_eq!(drake.controller, if before_entry { A } else { B });
        assert_eq!(
            s.public(OTTER, Zone::Battlefield).controller,
            if before_entry { B } else { A }
        );
        s.fund(
            Action::CastMode {
                spell: Id(4),
                mode: 1,
                target: Target::Object(orb.id),
                payment: FREE,
            },
            "Mountain",
            Mana::Red,
            2,
        );
        s.resolve();
        if !before_entry {
            // The exchanged Otter is now controlled by the caster of Abrade.
            assert_eq!(s.public(FLASH_ORB, Zone::Battlefield).id, orb.id);
            s.resolve();
        }
        assert_ne!(s.public(FLASH_ORB, Zone::Graveyard).id, orb.id);
        assert!(s.game.observe(A).stack.is_empty());
        assert!(s.game.trigger_target_prompt(A).unwrap().is_none());
        assert_eq!(s.public(DRAKE, Zone::Battlefield), drake);
        s.verify();
    }
}

#[test]
fn copied_drake_uses_entrant_characteristics_and_falls_keeps_its_entry_replacement() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(MIMIC.into(), mimic(CardType::Creature));
    for orb in [false, true] {
        let mut objects = vec![
            (MIMIC, A, Zone::Hand),
            (DRAKE, A, Zone::Battlefield),
            (OTTER, B, Zone::Battlefield),
            ("Thundering Falls", A, Zone::Hand),
            ("Island", A, Zone::Library),
        ];
        if orb {
            objects.push((ORB, B, Zone::Battlefield));
        }
        let mut s = Script::new(
            &defs,
            if orb {
                "orb-copied-drake"
            } else {
                "control-copied-drake"
            },
            objects,
        );
        s.act(Action::CastCreature {
            spell: Id(1),
            payment: FREE,
        });
        s.resolve();
        s.act(Action::ChooseEntryCopy {
            template: Some(Id(2)),
        });
        let copy = s
            .game
            .observe(A)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.uncopied_face.as_deref() == Some(MIMIC))
            .unwrap();
        assert_eq!(copy.card, DRAKE);
        assert_eq!(copy.permanent_copy.unwrap().template, Id(2));
        let prompt = s.game.trigger_target_prompt(A).unwrap();
        assert_eq!(prompt.is_none(), orb);
        if let Some(prompt) = prompt {
            s.act(Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Object(Id(3))),
            });
            s.resolve();
        }
        assert_eq!(
            s.public(OTTER, Zone::Battlefield).controller,
            if orb { B } else { A }
        );
        s.act(Action::PlayLand { land: Id(4) });
        let falls = s.public("Thundering Falls", Zone::Battlefield);
        assert!(falls.tapped);
        assert_ne!(falls.id, Id(4));
        assert_eq!(s.game.observe(A).stack.len(), 1);
        s.resolve();
        let Some(ResolutionPrompt::Surveil { cards, .. }) = s.game.resolution_prompt(A).unwrap()
        else {
            panic!("Falls surveil missing")
        };
        s.act(Action::Resolve {
            choice: ResolutionChoice::Surveil {
                top: vec![cards[0].id],
                graveyard: vec![],
            },
        });
        s.verify();
    }
}

fn mimic(template_type: CardType) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: Default::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 1,
        },
        keywords: Default::default(),
        abilities: CreatureAbilities {
            static_abilities: [StaticAbility::MayEnterAsCopy { template_type }].into(),
            ..Default::default()
        },
    }
}

#[test]
fn talent_keeps_levels_through_counter_and_target_loss_and_resets_after_zone_change() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(MIMIC.into(), mimic(CardType::Enchantment));
    defs.insert(
        SWEEP.into(),
        Definition::Spell {
            cost: Default::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::ExileAllGraveyards],
        },
    );
    defs.insert(
        COPY.into(),
        Definition::Instant {
            cost: Default::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: false,
            },
        },
    );
    for answer in ["Consign to Memory", SWEEP] {
        let mut objects = vec![
            (TALENT, A, Zone::Hand),
            (ORB, B, Zone::Battlefield),
            ("Ponder", A, Zone::Graveyard),
            ("Lightning Bolt", B, Zone::Graveyard),
            ("Mishra's Bauble", A, Zone::Graveyard),
            (answer, B, Zone::Hand),
            ("Island", B, Zone::Battlefield),
            ("Lightning Bolt", A, Zone::Hand),
            (COPY, A, Zone::Hand),
            (MIMIC, A, Zone::Hand),
            ("Boomerang Basics", A, Zone::Hand),
            ("Island", A, Zone::Library),
            ("Mountain", A, Zone::Battlefield),
        ];
        objects.extend(std::iter::repeat_n(("Island", A, Zone::Battlefield), 14));
        let mut s = Script::new(
            &defs,
            if answer == SWEEP {
                "talent-target-loss-copy-reset"
            } else {
                "talent-consign-copy-reset"
            },
            objects,
        );
        s.fund(
            Action::CastSpell {
                spell: Id(1),
                payment: FREE,
            },
            "Island",
            Mana::Blue,
            1,
        );
        s.resolve();
        let talent = s.public(TALENT, Zone::Battlefield);
        assert_ne!(talent.id, Id(1));
        assert_eq!(talent.class_level, 1);
        assert!(s.game.observe(A).creatures.is_empty());
        s.resolve();
        let otter = s.public(OTTER, Zone::Battlefield);
        assert!(otter.token);
        for actor in [A, B] {
            let view = s.game.observe(actor);
            let c = &view.characteristics[&otter.id];
            assert_eq!(c.colors, [Color::Blue, Color::Red].into());
            assert_eq!(c.subtypes, ["Otter".into()].into());
            assert_eq!(c.stats, Some((1, 1)));
        }

        let level = || Action::GainClassLevel {
            source: talent.id,
            payment: FREE,
        };
        s.reject(A, level());
        s.fund(level(), "Island", Mana::Blue, 4);
        assert_eq!(s.public(TALENT, Zone::Battlefield).class_level, 1);
        s.reject(A, level());
        s.resolve();
        assert_eq!(s.public(TALENT, Zone::Battlefield).class_level, 2);
        let prompt = s.game.trigger_target_prompt(A).unwrap().unwrap();
        assert_eq!(prompt.targets, [Target::Object(Id(3))]);
        let choose = |target| Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(Id(target))),
        };
        s.reject(A, choose(4));
        s.reject(A, choose(5));
        s.act(choose(3));
        s.act(Action::Pass);
        if answer == SWEEP {
            s.act(Action::CastSpell {
                spell: Id(6),
                payment: FREE,
            });
        } else {
            s.fund(
                Action::Cast {
                    spell: Id(6),
                    target: Target::Object(s.top()),
                    payment: FREE,
                },
                "Island",
                Mana::Blue,
                1,
            );
        }
        s.resolve();
        if answer == SWEEP {
            assert_ne!(s.public("Ponder", Zone::Exile).id, Id(3));
            s.resolve();
        } else {
            assert_eq!(s.public("Ponder", Zone::Graveyard).id, Id(3));
        }
        assert!(
            s.game
                .observe(A)
                .state
                .own_hand
                .iter()
                .all(|o| o.card != "Ponder")
        );
        assert_eq!(s.public(TALENT, Zone::Battlefield).class_level, 2);
        s.fund(level(), "Island", Mana::Blue, 6);
        s.resolve();
        assert_eq!(s.public(TALENT, Zone::Battlefield).class_level, 3);
        assert!(
            s.game
                .class_level_prompt_for_payment(A, talent.id, true)
                .is_err()
        );

        s.fund(
            Action::Cast {
                spell: Id(8),
                target: Target::Player(B),
                payment: FREE,
            },
            "Mountain",
            Mana::Red,
            1,
        );
        let bolt = s.top();
        s.order(2);
        s.resolve();
        s.resolve();
        s.act(Action::Cast {
            spell: Id(9),
            target: Target::Object(bolt),
            payment: FREE,
        });
        s.order(3);
        s.resolve();
        s.resolve();
        s.resolve();
        let before = s.game.observe(A);
        assert_eq!(before.creatures.len(), 3);
        assert_eq!(
            before
                .creatures
                .iter()
                .find(|c| c.object == otter.id)
                .unwrap()
                .power,
            3
        );
        s.resolve(); // The copy spell creates a Bolt on the stack.
        let after = s.game.observe(A);
        assert_eq!(after.stack.len(), 2);
        assert_eq!(
            after.turn.unwrap().spells_cast,
            before.turn.unwrap().spells_cast
        );
        assert_eq!(after.creatures, before.creatures);
        assert!(
            after
                .state
                .public_objects
                .iter()
                .any(|o| o.id == s.top() && o.spell_copy)
        );
        s.resolve();
        s.resolve();
        assert_eq!(s.game.observe(A).state.life, [20, 14]);

        s.act(Action::CastCreature {
            spell: Id(10),
            payment: FREE,
        });
        s.resolve();
        s.act(Action::ChooseEntryCopy {
            template: Some(talent.id),
        });
        let entry = s.game.observe(A);
        let copy = entry
            .state
            .public_objects
            .iter()
            .find(|o| o.uncopied_face.as_deref() == Some(MIMIC))
            .unwrap();
        assert_ne!(copy.id, talent.id);
        assert_eq!(copy.card, TALENT);
        assert_eq!(copy.class_level, 1);
        assert_eq!(copy.permanent_copy.as_ref().unwrap().template, talent.id);
        assert_eq!(s.public(ORB, Zone::Battlefield).controller, B);
        s.resolve(); // The entrant is an enchantment, so its copied entry trigger survives Orb.
        assert_eq!(s.game.observe(A).creatures.len(), 4);

        let bounce = Action::Cast {
            spell: Id(11),
            target: Target::Object(talent.id),
            payment: FREE,
        };
        s.fund(bounce, "Island", Mana::Blue, 1);
        s.order(5);
        for _ in 0..6 {
            s.resolve();
        }
        let returned = s
            .game
            .observe(A)
            .state
            .own_hand
            .into_iter()
            .find(|o| o.card == TALENT)
            .unwrap();
        assert_ne!(returned.id, talent.id);
        assert_eq!(returned.class_level, 1);
        assert!(
            !s.game
                .observe(B)
                .state
                .own_hand
                .iter()
                .any(|o| o.id == returned.id)
        );
        s.reject(A, level());
        s.fund(
            Action::CastSpell {
                spell: returned.id,
                payment: FREE,
            },
            "Island",
            Mana::Blue,
            1,
        );
        // Four previously existing Otters plus the level-three Otter.
        s.order(5);
        for _ in 0..7 {
            s.resolve();
        }
        let final_view = s.game.observe(A);
        let replayed = final_view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == TALENT && o.permanent_copy.is_none() && o.zone == Zone::Battlefield)
            .unwrap();
        assert_eq!(replayed.class_level, 1);
        assert_ne!(replayed.id, returned.id);
        assert_eq!(final_view.creatures.len(), 6);
        s.verify();
    }
}
