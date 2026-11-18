//! Q02 project-original regressions through normal priority, funding and replay.
use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    PublicObject, Zone,
    game::{continuous::*, layers::Change, *},
};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const CUTTER: &str = "Cori-Steel Cutter";
const LENS: &str = "Painter's Servant";
const SWORDS: &str = "Swords to Plowshares";
const BAUBLE: &str = "Mishra's Bauble";
const BOLT: &str = "Lightning Bolt";

struct Fixture<'a> {
    game: Game<'a>,
    case: Case,
    views: Vec<[View; 2]>,
}

impl<'a> Fixture<'a> {
    fn new(defs: &'a Definitions, name: String, objects: &[(&str, Player, Zone)]) -> Self {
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
        let game = Game::with_turns(defs, &setup).unwrap();
        Self {
            views: vec![[game.observe(A), game.observe(B)]],
            game,
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.clone(),
                source: Source {
                    engine: "project-original".into(),
                    revision: "Q02 featured modals".into(),
                    file: file!().into(),
                    method: name,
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
            .unwrap_or_else(|error| panic!("{actor:?} {action:?}: {error:?}"));
        self.case.decisions.push(Decision { actor, action });
        self.views
            .push([self.game.observe(A), self.game.observe(B)]);
    }

    fn reject(&mut self, actor: Player, action: &Action, error: Error) {
        let snapshot = self.game.snapshot().clone();
        let tape = self.game.recorded_random_outcomes().to_vec();
        assert_eq!(self.game.act(actor, action), Err(error), "{action:?}");
        assert_eq!(self.game.snapshot(), &snapshot);
        assert_eq!(self.game.recorded_random_outcomes(), tape);
        assert_eq!(
            [self.game.observe(A), self.game.observe(B)],
            *self.views.last().unwrap()
        );
    }

    fn pass(&mut self) {
        self.act(Action::Pass);
    }

    fn resolve(&mut self) {
        self.pass();
        self.pass();
    }

    fn order_triggers(&mut self) {
        let actor = self.game.decision_actor().unwrap();
        if let Some(prompt) = self.game.trigger_prompt(actor).unwrap() {
            self.act(Action::OrderTriggers {
                abilities: prompt.abilities.iter().map(|item| item.object).collect(),
            });
        }
    }

    fn top(&self) -> Id {
        self.game.observe(A).stack.last().unwrap().object
    }

    fn find(&self, card: &str, owner: Player, zone: Zone) -> Option<PublicObject> {
        let find = |p| {
            self.game
                .observe(p)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.card == card && o.owner == owner && o.zone == zone)
        };
        let result = find(A);
        assert_eq!(result, find(B));
        result
    }

    fn verify(mut self, defs: &Definitions, comparison: Option<serde_json::Value>) {
        let last = &self.views.last().unwrap()[0];
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life: last.state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: last.turn.as_ref().map(|turn| turn.step),
            creatures: Some(last.creatures.clone()),
            hand_sizes: None,
            library_sizes: None,
        });
        let record = rules::execute(&self.case, defs).unwrap();
        rules::verify(&record, defs).unwrap();
        assert!(
            record
                .checkpoints
                .iter()
                .map(|c| &c.observations)
                .eq(self.views.iter())
        );
        let bytes = serde_json::to_vec(&record).unwrap();
        assert_eq!(
            bytes,
            serde_json::to_vec(&rules::execute(&self.case, defs).unwrap()).unwrap()
        );
        // Mode, target and payment are part of the replayed action. Corrupt a
        // legal record and retain its original checkpoints.
        let mut tampered = record.clone();
        let announcement = tampered
            .case
            .decisions
            .iter_mut()
            .find_map(|d| match &mut d.action {
                Action::PayWithManaAbilities { action, .. } => match action.as_mut() {
                    Action::CastMode { mode, .. } => Some(mode),
                    _ => None,
                },
                Action::CastMode { mode, .. } => Some(mode),
                _ => None,
            })
            .unwrap();
        *announcement = 1 - *announcement;
        assert!(rules::verify(&tampered, defs).is_err());
        if let Some(dir) = std::env::var_os("MAGIC_AI_FEATURED_MODAL_RECORDINGS") {
            let dir = std::path::Path::new(&dir);
            std::fs::write(dir.join(format!("{}.json", self.case.name)), bytes).unwrap();
            if let Some(comparison) = comparison {
                std::fs::write(
                    dir.join(format!("{}.projection.json", self.case.name)),
                    serde_json::to_vec_pretty(&comparison).unwrap(),
                )
                .unwrap();
            }
        }
    }
}

fn mana(color: Mana, count: u16) -> [u16; 6] {
    let mut result = [0; 6];
    result[color.index()] = count;
    result
}

fn staged(action: Action, abilities: &[(u64, Mana)]) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: abilities
            .iter()
            .map(|&(source, mana)| ManaUse {
                source: Id(source),
                mana,
            })
            .collect(),
    }
}

fn modal(mode: usize, target: Id, payment: [u16; 6]) -> Action {
    Action::CastMode {
        spell: Id(1),
        mode,
        target: Target::Object(target),
        payment,
    }
}

fn cast(spell: u64, target: Target, payment: [u16; 6]) -> Action {
    Action::Cast {
        spell: Id(spell),
        target,
        payment,
    }
}

#[test]
fn abrade_mixed_payment_and_mode_atomicity_use_current_types() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Turn a noncreature, nonartifact into an artifact using the normal layer
    // evaluator. Its printed type would make the bot discard the sole mode.
    defs.set_continuous_effects(
        "Torpor Orb",
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Enchantment),
                color: None,
                controller: Some(B),
            },
            changes: vec![Change::Types {
                add: [CardType::Artifact].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    let mut f = Fixture::new(
        &defs,
        "abrade-current-artifact".into(),
        &[
            ("Abrade", A, Zone::Hand),
            ("Mountain", A, Zone::Battlefield),
            ("Wasteland", A, Zone::Battlefield),
            ("Stormchaser's Talent", B, Zone::Battlefield),
            ("Torpor Orb", A, Zone::Battlefield),
            ("Island", B, Zone::Hand),
        ],
    );
    assert_eq!(f.game.modal_prompt(A, Id(1)), Err(Error::Payment));
    let prompt = f.game.modal_prompt_for_payment(A, Id(1), true).unwrap();
    assert_eq!(
        prompt.modes.iter().map(|m| m.index).collect::<Vec<_>>(),
        [1]
    );
    let targets = f
        .game
        .mode_cast_prompt_for_payment(A, Id(1), 1, true)
        .unwrap();
    assert_eq!(
        targets.targets,
        [Target::Object(Id(4)), Target::Object(Id(5))]
    );
    assert_eq!(
        (targets.cost.generic, targets.cost.required),
        (1, mana(Mana::Red, 1))
    );
    let payment = {
        let mut p = mana(Mana::Red, 1);
        p[Mana::Colorless.index()] = 1;
        p
    };
    let abilities = [(2, Mana::Red), (3, Mana::Colorless)];
    let good = staged(modal(1, Id(4), payment), &abilities);
    f.reject(B, &good, Error::Priority);
    for (mode, target, allocation, error) in [
        (2, Id(4), payment, Error::Mode),
        (0, Id(4), payment, Error::Target),
        (1, Id(2), payment, Error::Target),
        (1, Id(4), mana(Mana::Colorless, 2), Error::Payment),
    ] {
        f.reject(
            A,
            &staged(modal(mode, target, allocation), &abilities),
            error,
        );
    }
    let select = |g| {
        let mut budget = WorkBudget { remaining: 10_000 };
        let decision =
            mtg_runner::choose_decision(g, &mut GeneralistPolicy::new(&defs), &mut budget).unwrap();
        (decision, budget.remaining)
    };
    let (decision, work_left) = select(&f.game);
    assert_eq!(
        decision,
        Decision {
            actor: A,
            action: good
        }
    );
    let mut alternative = f.case.setup.clone().unwrap();
    alternative.objects[5].card = "Hydroblast".into();
    let alternative = Game::with_turns(&defs, &alternative).unwrap();
    assert_eq!(f.game.observe(A), alternative.observe(A));
    assert_eq!(select(&alternative), (decision.clone(), work_left));
    f.act(decision.action);
    assert_eq!(f.game.observe(A).mana[A.index()], [0; 6]);
    for source in ["Mountain", "Wasteland"] {
        assert!(f.find(source, A, Zone::Battlefield).unwrap().tapped);
    }
    f.resolve();
    let destroyed = f.find("Stormchaser's Talent", B, Zone::Graveyard).unwrap();
    assert_eq!(destroyed.controller, B);
    assert_ne!(destroyed.id, Id(4));
    f.verify(&defs, None);
}

#[test]
fn abrade_uses_current_toughness_and_destroying_cutter_detaches_it() {
    let defs = mtg_cards::turn_scenario_definitions();
    for mode in 0..=1 {
        let mut f = Fixture::new(
            &defs,
            format!("abrade-equipped-monk-{mode}"),
            &[
                ("Abrade", B, Zone::Hand),
                (CUTTER, A, Zone::Battlefield),
                ("Monk Token", A, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
                (BOLT, A, Zone::Hand),
                ("Mountain", B, Zone::Battlefield),
                ("Mountain", B, Zone::Battlefield),
                ("Mountain", A, Zone::Battlefield),
                (BOLT, A, Zone::Hand),
            ],
        );
        f.act(staged(
            Action::Equip {
                source: Id(2),
                target: Id(3),
                payment: mana(Mana::Red, 2),
            },
            &[(4, Mana::Red), (5, Mana::Red)],
        ));
        f.resolve();
        assert_eq!(
            f.find(CUTTER, A, Zone::Battlefield).unwrap().attached_to,
            Some(Id(3))
        );
        f.pass();
        let chosen = if mode == 0 { Id(3) } else { Id(2) };
        f.act(staged(
            modal(mode, chosen, mana(Mana::Red, 2)),
            &[(8, Mana::Red), (9, Mana::Red)],
        ));
        f.pass();
        f.act(staged(
            cast(7, Target::Player(B), mana(Mana::Red, 1)),
            &[(6, Mana::Red)],
        ));
        f.resolve(); // Prowess
        f.resolve(); // Bolt
        let monk = |f: &Fixture<'_>| {
            f.game
                .observe(A)
                .creatures
                .into_iter()
                .find(|c| c.object == Id(3))
                .unwrap()
        };
        assert_eq!((monk(&f).toughness, monk(&f).damage), (3, 0));
        if mode == 0 {
            f.act(staged(
                cast(11, Target::Player(B), mana(Mana::Red, 1)),
                &[(10, Mana::Red)],
            ));
            f.order_triggers();
            while f.game.observe(A).stack.len() > 1 {
                f.resolve();
                if matches!(
                    f.game.resolution_prompt(A).unwrap(),
                    Some(ResolutionPrompt::Attach { .. })
                ) {
                    f.act(Action::Resolve {
                        choice: ResolutionChoice::Attach { attach: false },
                    });
                }
            }
            assert_eq!((monk(&f).toughness, monk(&f).damage), (4, 0));
            f.resolve();
            assert_eq!((monk(&f).toughness, monk(&f).damage), (4, 3));
            assert_eq!(
                f.find(CUTTER, A, Zone::Battlefield).unwrap().attached_to,
                Some(Id(3))
            );
        } else {
            f.resolve();
            assert_eq!((monk(&f).toughness, monk(&f).damage), (2, 0));
            assert_eq!(
                f.find(CUTTER, A, Zone::Graveyard).unwrap().attached_to,
                None
            );
        }
        assert!(f.find("Abrade", B, Zone::Graveyard).is_some());
        f.verify(&defs, None);
    }
}

#[test]
fn blasts_check_live_color_after_the_source_leaves() {
    let native: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/featured-modals/xmage-color-projections.json"
    ))
    .unwrap();
    for (blast, color, funding, land) in [
        ("Hydroblast", Color::Red, Mana::Blue, "Island"),
        ("Pyroblast", Color::Blue, Mana::Red, "Mountain"),
    ] {
        for mode in 0..=1 {
            for remove in [false, true] {
                let mut defs = mtg_cards::turn_scenario_definitions();
                // Bounded Painter surrogate. Only originally colorless
                // objects in these zones are observed by the comparison.
                defs.insert(
                    LENS.into(),
                    Definition::Creature {
                        cost: ManaCost {
                            generic: 2,
                            ..Default::default()
                        },
                        additional_types: [CardType::Artifact].into(),
                        stats: Stats::Fixed {
                            power: 1,
                            toughness: 3,
                        },
                        abilities: Default::default(),
                        keywords: Default::default(),
                    },
                );
                let zone = if mode == 0 {
                    Zone::Stack
                } else {
                    Zone::Battlefield
                };
                defs.set_continuous_effects(
                    LENS,
                    vec![StaticEffect {
                        selection: Selection::Matching {
                            zone,
                            card_type: Some(if mode == 0 {
                                CardType::Artifact
                            } else {
                                CardType::Land
                            }),
                            color: None,
                            controller: Some(A),
                        },
                        changes: vec![Change::Colors([color].into())],
                    }],
                )
                .unwrap();
                let name = format!(
                    "{}-{mode}-{}",
                    blast.to_lowercase(),
                    if remove { "lose-color" } else { "keep-color" }
                );
                let target_card = if mode == 0 { BAUBLE } else { "Forest" };
                let mut f = Fixture::new(
                    &defs,
                    name,
                    &[
                        (blast, B, Zone::Hand),
                        (land, B, Zone::Battlefield),
                        (LENS, A, Zone::Hand),
                        ("Plains", A, Zone::Battlefield),
                        ("Plains", A, Zone::Battlefield),
                        ("Plains", A, Zone::Battlefield),
                        (SWORDS, A, Zone::Hand),
                        (
                            target_card,
                            A,
                            if mode == 0 {
                                Zone::Hand
                            } else {
                                Zone::Battlefield
                            },
                        ),
                    ],
                );
                f.act(staged(
                    Action::CastCreature {
                        spell: Id(3),
                        payment: mana(Mana::White, 2),
                    },
                    &[(4, Mana::White), (5, Mana::White)],
                ));
                f.resolve();
                let painter = f.find(LENS, A, Zone::Battlefield).unwrap().id;
                let target = if mode == 0 {
                    f.act(Action::CastSpell {
                        spell: Id(8),
                        payment: [0; 6],
                    });
                    f.top()
                } else {
                    Id(8)
                };
                f.pass();
                assert_eq!(
                    f.game.observe(B).characteristics[&target].colors,
                    [color].into()
                );
                let options = f
                    .game
                    .mode_cast_prompt_for_payment(B, Id(1), mode, true)
                    .unwrap();
                assert!(options.targets.contains(&Target::Object(target)));
                f.act(staged(
                    modal(mode, target, mana(funding, 1)),
                    &[(2, funding)],
                ));
                let blast_id = f.top();
                assert!(matches!(f.game.observe(A).stack.last().unwrap().kind,
                    SpellKind::Modal {mode: m, target: Target::Object(t), ..} if (m, t) == (mode, target)));
                f.pass(); // A gets a response window.
                if remove {
                    f.act(staged(
                        cast(7, Target::Object(painter), mana(Mana::White, 1)),
                        &[(6, Mana::White)],
                    ));
                    f.resolve();
                    assert!(f.game.observe(A).characteristics[&target].colors.is_empty());
                    f.resolve();
                } else {
                    f.pass();
                }
                assert_eq!(
                    f.game.observe(A).stack.len(),
                    usize::from(remove && mode == 0)
                );
                if remove && mode == 0 {
                    f.resolve();
                }
                let final_zone = if remove {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                };
                let result = f.find(target_card, A, final_zone).unwrap();
                assert_eq!(result.id == target, remove && mode == 1);
                assert_eq!(result.controller, A);
                assert_ne!(f.find(blast, B, Zone::Graveyard).unwrap().id, blast_id);
                let result = serde_json::json!({
                    "actor": "Two", "mode": mode, "target": target_card,
                    "matched_at_cast": true, "matched_at_resolution": !remove,
                    "target_zone": format!("{final_zone:?}"),
                    "painter_exiled": f.find(LENS, A, Zone::Exile).is_some(),
                    "blast_in_graveyard": true,
                    "life": f.game.observe(A).state.life,
                });
                assert_eq!(result, native[&f.case.name], "{}", f.case.name);
                f.verify(&defs, Some(result));
            }
        }
    }
}

#[test]
fn pyroblast_can_target_own_nonblue_spell_and_still_triggers_flurry_and_prowess() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut f = Fixture::new(
        &defs,
        "pyroblast-own-bolt".into(),
        &[
            ("Pyroblast", A, Zone::Hand),
            (BOLT, A, Zone::Hand),
            ("Mountain", A, Zone::Battlefield),
            ("Mountain", A, Zone::Battlefield),
            (CUTTER, A, Zone::Battlefield),
            ("Monk Token", A, Zone::Battlefield),
        ],
    );
    f.act(staged(
        cast(2, Target::Player(B), mana(Mana::Red, 1)),
        &[(3, Mana::Red)],
    ));
    let bolt = f.game.observe(A).stack[0].object;
    assert!(
        f.game
            .modal_prompt_for_payment(A, Id(1), true)
            .unwrap()
            .modes
            .iter()
            .any(|m| m.index == 0)
    );
    let prompt = f
        .game
        .mode_cast_prompt_for_payment(A, Id(1), 0, true)
        .unwrap();
    assert_eq!(prompt.targets, [Target::Object(bolt)]);
    f.reject(
        A,
        &staged(modal(0, f.top(), mana(Mana::Red, 1)), &[(4, Mana::Red)]),
        Error::Target,
    );
    f.act(staged(
        modal(0, bolt, mana(Mana::Red, 1)),
        &[(4, Mana::Red)],
    ));
    f.order_triggers();
    let view = f.game.observe(A);
    assert_eq!(view.stack.len(), 5);
    let sources = view.stack[3..]
        .iter()
        .map(|s| match &s.kind {
            SpellKind::TriggeredAbility { source, .. } => *source,
            _ => panic!("expected prowess and flurry"),
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(sources, [Id(5), Id(6)].into());
    while !f.game.observe(A).stack.is_empty() {
        if f.game.resolution_prompt(A).unwrap().is_some() {
            f.act(Action::Resolve {
                choice: ResolutionChoice::Attach { attach: true },
            });
        } else {
            f.resolve();
        }
    }
    assert_eq!(f.game.observe(A).state.life, [20, 17]);
    assert_eq!(f.game.observe(A).creatures.len(), 2);
    assert!(
        f.find(CUTTER, A, Zone::Battlefield)
            .unwrap()
            .attached_to
            .is_some()
    );
    f.verify(&defs, None);
}

#[test]
fn losing_the_announced_target_keeps_other_candidates_untouched() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (spell, mode, card, land, funding) in [
        ("Abrade", 0, "Grizzly Bears", "Mountain", Mana::Red),
        ("Hydroblast", 1, "Otter Token", "Island", Mana::Blue),
        ("Pyroblast", 1, "Gilded Drake", "Mountain", Mana::Red),
    ] {
        let mut f = Fixture::new(
            &defs,
            format!("{}-lost-permanent", spell.to_lowercase()),
            &[
                (spell, B, Zone::Hand),
                (land, B, Zone::Battlefield),
                (land, B, Zone::Battlefield),
                (card, A, Zone::Battlefield),
                (card, A, Zone::Battlefield),
                (SWORDS, A, Zone::Hand),
                ("Plains", A, Zone::Battlefield),
                (BAUBLE, A, Zone::Battlefield),
            ],
        );
        f.pass();
        let count = if spell == "Abrade" { 2 } else { 1 };
        let sources = [(2, funding), (3, funding)];
        f.act(staged(
            modal(mode, Id(4), mana(funding, count)),
            &sources[..usize::from(count)],
        ));
        f.pass();
        f.act(staged(
            cast(6, Target::Object(Id(4)), mana(Mana::White, 1)),
            &[(7, Mana::White)],
        ));
        f.order_triggers();
        while f.game.observe(A).stack.len() > 1 {
            f.resolve();
        }
        assert!(!f.game.observe(A).characteristics.contains_key(&Id(4)));
        assert!(matches!(f.game.observe(A).stack[0].kind, SpellKind::Modal {
            target: Target::Object(Id(4)), mode: m, ..
        } if m == mode));
        let survivor = f
            .game
            .observe(A)
            .creatures
            .into_iter()
            .find(|c| c.object == Id(5))
            .unwrap();
        f.resolve();
        assert_eq!(f.game.observe(A).creatures, [survivor]);
        assert_eq!(f.find(BAUBLE, A, Zone::Battlefield).unwrap().id, Id(8));
        assert!(f.find(spell, B, Zone::Graveyard).is_some());
        f.verify(&defs, None);
    }

    for (spell, card, land, funding) in [
        ("Hydroblast", BOLT, "Island", Mana::Blue),
        ("Pyroblast", "Gilded Drake", "Mountain", Mana::Red),
    ] {
        let mut f = Fixture::new(
            &defs,
            format!("{}-lost-spell", spell.to_lowercase()),
            &[
                (spell, B, Zone::Hand),
                (land, B, Zone::Battlefield),
                (card, A, Zone::Hand),
                ("Volcanic Island", A, Zone::Battlefield),
                ("Island", A, Zone::Battlefield),
                ("Island", A, Zone::Battlefield),
                ("Island", A, Zone::Battlefield),
                ("Counterspell", A, Zone::Hand),
                ("Counterspell", A, Zone::Hand),
            ],
        );
        f.act(if card == BOLT {
            staged(
                cast(3, Target::Player(B), mana(Mana::Red, 1)),
                &[(4, Mana::Red)],
            )
        } else {
            staged(
                Action::CastCreature {
                    spell: Id(3),
                    payment: mana(Mana::Blue, 2),
                },
                &[(4, Mana::Blue), (5, Mana::Blue)],
            )
        });
        let target = f.top();
        f.pass();
        f.act(staged(modal(0, target, mana(funding, 1)), &[(2, funding)]));
        f.pass();
        f.act(staged(
            cast(8, Target::Object(target), mana(Mana::Blue, 2)),
            &[(6, Mana::Blue), (7, Mana::Blue)],
        ));
        f.resolve();
        assert_eq!(f.game.observe(A).stack.len(), 1);
        assert!(!f.game.observe(A).characteristics.contains_key(&target));
        assert_ne!(f.find(card, A, Zone::Graveyard).unwrap().id, target);
        f.resolve();
        assert_eq!(f.game.observe(A).state.life, [20, 20]);
        assert!(f.find(spell, B, Zone::Graveyard).is_some());
        f.verify(&defs, None);
    }
}

#[test]
fn both_blasts_allow_own_permanents_and_recheck_token_colors() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (spell, land, funding) in [
        ("Hydroblast", "Island", Mana::Blue),
        ("Pyroblast", "Mountain", Mana::Red),
    ] {
        for (token, survives) in [("Monk Token", true), ("Otter Token", false)] {
            let mut f = Fixture::new(
                &defs,
                format!("{}-own-{token}", spell.to_lowercase()),
                &[
                    (spell, A, Zone::Hand),
                    (land, A, Zone::Battlefield),
                    (token, A, Zone::Battlefield),
                ],
            );
            let options = f
                .game
                .mode_cast_prompt_for_payment(A, Id(1), 1, true)
                .unwrap();
            assert_eq!(
                options.targets,
                [Target::Object(Id(2)), Target::Object(Id(3))]
            );
            f.act(staged(modal(1, Id(3), mana(funding, 1)), &[(2, funding)]));
            f.resolve(); // Prowess
            assert_eq!(f.game.observe(A).creatures[0].toughness, 2);
            f.resolve();
            assert_eq!(f.find(token, A, Zone::Battlefield).is_some(), survives);
            assert!(f.find(token, A, Zone::Graveyard).is_none());
            f.verify(&defs, None);
        }
    }
}

#[test]
fn featured_development_session_checks_human_modal_queries_against_bot_replay() {
    use mtg_runner::{
        matches::{self, Config, Event, MatchRecording},
        session::{Control, Prompt, Query, Response, Session, Status},
    };

    let defs = mtg_cards::turn_scenario_definitions();
    let config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    let mut witnessed = std::collections::BTreeSet::new();
    let [seed7, seed17] = [7, 17].map(|seed| {
        let mut input = config.clone();
        input.setup.seed = seed;
        matches::play_development(input, &defs).unwrap()
    });
    for (reference, human) in [(&seed7, A), (&seed17, A), (&seed17, B)] {
        let seed = reference.config.setup.seed;
        let mut controls = [Control::Bot; 2];
        controls[human.index()] = Control::Human;
        let mut session = Session::development(reference.config.clone(), &defs, controls).unwrap();
        for event in &reference.events {
            match event {
                Event::Decision { actor, action } if *actor == human => {
                    let rev = session.observe(human).unwrap().revision;
                    session
                        .submit(rev, human, Response::Match(action.clone()))
                        .unwrap();
                }
                Event::Decision { .. } => {
                    session.advance().unwrap();
                }
                Event::Game(game) => {
                    session.advance().unwrap();
                    for decision in &game.case.decisions {
                        if decision.actor != human {
                            session.advance().unwrap();
                            continue;
                        }
                        let revision = session.observe(human).unwrap().revision;
                        let (announcement, funding) = match &decision.action {
                            Action::PayWithManaAbilities { action, abilities } => {
                                (action.as_ref(), Some(abilities))
                            }
                            action => (action, None),
                        };
                        if let &Action::CastMode {
                            spell,
                            target,
                            mode,
                            payment,
                        } = announcement
                        {
                            let staged = funding.is_some();
                            let before = session.inspect().unwrap();
                            let name = before[human.index()]
                                .game
                                .as_ref()
                                .unwrap()
                                .state
                                .own_hand
                                .iter()
                                .find(|o| o.id == spell)
                                .unwrap()
                                .card
                                .clone();
                            witnessed.insert((name, mode));
                            assert!(before[human.opponent().index()].prompt.is_none());
                            let Prompt::Modal(modal) = session
                                .query_for_payment(revision, human, Query::Modal(spell), staged)
                                .unwrap()
                            else {
                                panic!("missing modal prompt")
                            };
                            assert_eq!((modal.actor, modal.spell), (human, spell));
                            assert!(modal.modes.iter().any(|m| m.index == mode));
                            let query = Query::ModeCast { spell, mode };
                            let Prompt::ModeCast {
                                mode: selected,
                                cast,
                            } = session
                                .query_for_payment(revision, human, query.clone(), staged)
                                .unwrap()
                            else {
                                panic!("missing mode target prompt")
                            };
                            assert_eq!(selected, mode);
                            assert!(cast.targets.contains(&target));
                            assert!(
                                session
                                    .query_for_payment(
                                        revision,
                                        human.opponent(),
                                        query.clone(),
                                        staged
                                    )
                                    .is_err()
                            );
                            assert!(
                                session
                                    .query_for_payment(revision - 1, human, query, staged)
                                    .is_err()
                            );
                            if let Some(abilities) = funding {
                                let Prompt::ManaPayment(mana) = session
                                    .query_for_payment(
                                        revision,
                                        human,
                                        Query::ManaPayment {
                                            action: Box::new(announcement.clone()),
                                            abilities: abilities.clone(),
                                        },
                                        staged,
                                    )
                                    .unwrap()
                                else {
                                    panic!("missing funding prompt")
                                };
                                assert_eq!((mana.actor, mana.cost), (human, cast.cost));
                            }
                            let invalid = Action::CastMode {
                                spell,
                                mode,
                                target: Target::Player(human),
                                payment,
                            };
                            let invalid = funding.map_or_else(
                                || invalid.clone(),
                                |abilities| Action::PayWithManaAbilities {
                                    action: Box::new(invalid.clone()),
                                    abilities: abilities.clone(),
                                },
                            );
                            assert!(
                                session
                                    .submit(revision, human, Response::Game(invalid))
                                    .is_err()
                            );
                            assert!(
                                session
                                    .submit(
                                        revision - 1,
                                        human,
                                        Response::Game(decision.action.clone())
                                    )
                                    .is_err()
                            );
                            assert_eq!(session.inspect().unwrap(), before);
                        }
                        session
                            .submit(revision, human, Response::Game(decision.action.clone()))
                            .unwrap();
                    }
                    session.advance().unwrap();
                }
            }
        }
        session.advance().unwrap();
        assert_eq!(session.status(), Status::Finished(reference.result.clone()));
        let bytes = serde_json::to_vec(session.recording().unwrap()).unwrap();
        let mut reopened: MatchRecording = serde_json::from_slice(&bytes).unwrap();
        matches::verify(&reopened, &defs).unwrap();
        for (actual, expected) in reopened.events.iter_mut().zip(&reference.events) {
            if let (Event::Game(a), Event::Game(b)) = (actual, expected) {
                assert!(a.case.source.engine.contains("human/bot"));
                a.case.source = b.case.source.clone();
                a.case.name = b.case.name.clone();
            }
        }
        assert_eq!(&reopened, reference);
        if let Some(dir) = std::env::var_os("MAGIC_AI_FEATURED_MODAL_RECORDINGS") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("session-{seed}-{human:?}.json")),
                bytes,
            )
            .unwrap();
        }
    }
    for (card, mode) in [
        ("Abrade", 0),
        ("Abrade", 1),
        ("Hydroblast", 1),
        ("Pyroblast", 1),
    ] {
        assert!(
            witnessed.contains(&(card.to_string(), mode)),
            "missing {card} mode {mode}: {witnessed:?}"
        );
    }
}
