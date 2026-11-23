//! Project-original ordinary decision cases using the registered counters.
use super::*;
use mtg_core::{ObjectId as Id, Zone, Zone::*};

#[path = "baleful_strix_tests.rs"]
mod baleful_strix;
#[path = "barrowgoyf_tests.rs"]
mod barrowgoyf;
#[path = "bilbo_tests.rs"]
mod bilbo;
#[path = "bitter_triumph_tests.rs"]
mod bitter_triumph;
#[path = "blood_moon_tests.rs"]
mod blood_moon;
#[path = "bloodchiefs_thirst_tests.rs"]
mod bloodchiefs_thirst;
#[path = "bojuka_bog_tests.rs"]
mod bojuka_bog;
#[path = "boseiju_tests.rs"]
mod boseiju;
#[path = "brazen_borrower_tests.rs"]
mod brazen_borrower;
#[path = "brotherhoods_end_tests.rs"]
mod brotherhoods_end;
#[path = "cabal_therapy_tests.rs"]
mod cabal_therapy;
#[path = "chain_lightning_tests.rs"]
mod chain_lightning;
#[path = "chandra_tests.rs"]
mod chandra;
#[path = "consider_tests.rs"]
mod consider;
#[path = "counterbalance_tests.rs"]
mod counterbalance;
#[path = "cursed_totem_tests.rs"]
mod cursed_totem;
#[path = "damping_sphere_tests.rs"]
mod damping_sphere;
#[path = "dark_matter_manipulator_tests.rs"]
mod dark_matter_manipulator;
#[path = "q02_daze_windows.rs"]
mod daze_windows;
#[path = "delver_tests.rs"]
mod delver;
#[path = "dismember_tests.rs"]
mod dismember;
#[path = "dread_of_night_tests.rs"]
mod dread_of_night;
#[path = "dress_down_tests.rs"]
mod dress_down;
#[path = "drown_in_the_loch_tests.rs"]
mod drown_in_the_loch;
#[path = "dryad_arbor_tests.rs"]
mod dryad_arbor;
#[path = "duress_tests.rs"]
mod duress;
#[path = "end_of_the_hunt_tests.rs"]
mod end_of_the_hunt;
#[path = "engineered_explosives_tests.rs"]
mod engineered_explosives;
#[path = "ethereal_forager_tests.rs"]
mod ethereal_forager;
#[path = "q02_falls_tests.rs"]
mod falls;
#[path = "feed_the_swarm_tests.rs"]
mod feed_the_swarm;
#[path = "fire_magic_tests.rs"]
mod fire_magic;
#[path = "flare_of_malice_tests.rs"]
mod flare_of_malice;
#[path = "flusterstorm_tests.rs"]
mod flusterstorm;
#[path = "ghost_vacuum_tests.rs"]
mod ghost_vacuum;
#[path = "glistening_deluge_tests.rs"]
mod glistening_deluge;
#[path = "grafdiggers_cage_tests.rs"]
mod grafdiggers_cage;
#[path = "harbinger_of_the_seas_tests.rs"]
mod harbinger_of_the_seas;
#[path = "hexing_squelcher_tests.rs"]
mod hexing_squelcher;
#[path = "hogaak_tests.rs"]
mod hogaak;
#[path = "hurkyls_recall_tests.rs"]
mod hurkyls_recall;
#[path = "into_the_flood_maw_tests.rs"]
mod into_the_flood_maw;
#[path = "kaito_tests.rs"]
mod kaito;
#[path = "karn_argent_defender_tests.rs"]
mod karn_argent_defender;
#[path = "long_goodbye_tests.rs"]
mod long_goodbye;
#[path = "massacre_tests.rs"]
mod massacre;
#[path = "meltdown_tests.rs"]
mod meltdown;
#[path = "q02_mistrise_originals.rs"]
mod mistrise_originals;
#[path = "mockingbird_tests.rs"]
mod mockingbird;
#[path = "moonshadow_tests.rs"]
mod moonshadow;
#[path = "murktide_regent_tests.rs"]
mod murktide_regent;
#[path = "mystic_sanctuary_tests.rs"]
mod mystic_sanctuary;
#[path = "mystical_dispute_tests.rs"]
mod mystical_dispute;
#[path = "q02_negation_abilities.rs"]
mod negation_abilities;
#[path = "q02_negation_adventure.rs"]
mod negation_adventure;
#[path = "q02_negation_cost_exile.rs"]
mod negation_cost_exile;
#[path = "q02_negation_gates.rs"]
mod negation_gates;
#[path = "q02_negation_pitch_color.rs"]
mod negation_pitch_color;
#[path = "q02_negation_windows.rs"]
mod negation_windows;
#[path = "nethergoyf_tests.rs"]
mod nethergoyf;
#[path = "nihil_spellbomb_tests.rs"]
mod nihil_spellbomb;
#[path = "null_rod_tests.rs"]
mod null_rod;
#[path = "once_upon_a_time_tests.rs"]
mod once_upon_a_time;
#[path = "otawara_tests.rs"]
mod otawara;
#[path = "pithing_needle_tests.rs"]
mod pithing_needle;
#[path = "plague_engineer_tests.rs"]
mod plague_engineer;
#[path = "powder_keg_tests.rs"]
mod powder_keg;
#[path = "preordain_tests.rs"]
mod preordain;
#[path = "prismari_charm_tests.rs"]
mod prismari_charm;
#[path = "prismatic_vista_tests.rs"]
mod prismatic_vista;
#[path = "pyroclasm_tests.rs"]
mod pyroclasm;
#[path = "red_elemental_blast_tests.rs"]
mod red_elemental_blast;
#[path = "q02_replicate_divided_tests.rs"]
mod replicate_divided;
#[path = "reverent_silence_tests.rs"]
mod reverent_silence;
#[path = "rough_tumble_tests.rs"]
mod rough_tumble;
#[path = "search_exile_tests.rs"]
mod search_exile;
#[path = "sheoldreds_edict_tests.rs"]
mod sheoldreds_edict;
#[path = "shoot_the_sheriff_tests.rs"]
mod shoot_the_sheriff;
#[path = "shredders_technique_tests.rs"]
mod shredders_technique;
#[path = "silent_gravestone_tests.rs"]
mod silent_gravestone;
#[path = "sink_into_stupor_tests.rs"]
mod sink_into_stupor;
#[path = "snapcaster_mage_tests.rs"]
mod snapcaster_mage;
#[path = "snuff_out_tests.rs"]
mod snuff_out;
#[path = "soul_guide_lantern_tests.rs"]
mod soul_guide_lantern;
#[path = "spell_pierce_tests.rs"]
mod spell_pierce;
#[path = "sphere_of_annihilation_tests.rs"]
mod sphere_of_annihilation;
#[path = "steam_vents_tests.rs"]
mod steam_vents;
#[path = "strategic_betrayal_tests.rs"]
mod strategic_betrayal;
#[path = "submerge_tests.rs"]
mod submerge;
#[path = "sudden_edict_tests.rs"]
mod sudden_edict;
#[path = "tamiyo_tests.rs"]
mod tamiyo;
#[path = "tormods_crypt_tests.rs"]
mod tormods_crypt;
#[path = "toxic_deluge_tests.rs"]
mod toxic_deluge;
#[path = "unable_to_scream_tests.rs"]
mod unable_to_scream;
#[path = "unlicensed_hearse_tests.rs"]
mod unlicensed_hearse;
#[path = "urzas_bauble_tests.rs"]
mod urzas_bauble;
#[path = "volatile_stormdrake_tests.rs"]
mod volatile_stormdrake;
#[path = "wail_of_the_forgotten_tests.rs"]
mod wail_of_the_forgotten;

const DAZE: &str = "Daze";
const NEGATION: &str = "Force of Negation";
const WILL: &str = "Force of Will";
const BOLT: &str = "Lightning Bolt";
const PITCH: &str = "Ponder";
const ISLANDS: [&str; 2] = ["Volcanic Island", "Thundering Falls"];
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];

struct Fixture<'a>(Session<'a>, Vec<(usize, Decision)>);

impl<'a> Fixture<'a> {
    fn new(
        defs: &'a Definitions,
        name: &str,
        active: Player,
        life: [i32; 2],
        objects: Vec<SetupObject>,
    ) -> Self {
        Self::with_source(
            defs,
            active,
            life,
            objects,
            rules::Source {
                engine: "project-original".into(),
                revision: "Q02 counter decisions v1".into(),
                file: file!().into(),
                method: name.into(),
                license: "project".into(),
            },
        )
    }

    fn with_source(
        defs: &'a Definitions,
        active: Player,
        life: [i32; 2],
        objects: Vec<SetupObject>,
        source: rules::Source,
    ) -> Self {
        let case = rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: source.method.clone(),
            source,
            setup: Some(Setup {
                active,
                life,
                objects,
            }),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        Self::from_case(defs, case)
    }

    fn from_case(defs: &'a Definitions, case: rules::Case) -> Self {
        let config = serde_json::from_str(include_str!(
            "../../../../fixtures/matches/forest-creatures.json"
        ))
        .unwrap();
        Self::from_case_with_config(defs, case, config)
    }

    fn from_case_with_config(defs: &'a Definitions, case: rules::Case, config: Config) -> Self {
        let mut session = Session::development(config, defs, [Control::Human; 2]).unwrap();
        let setup = case.setup.as_ref().unwrap();
        let game = match case.flow {
            rules::Flow::BeginningTurns => {
                Game::with_beginning_turns(defs, setup, &case.random_outcomes)
            }
            _ => Game::with_turns_and_random(defs, setup, &case.random_outcomes),
        }
        .unwrap();
        session.game = Some(ActiveGame {
            log: GameLog::new(case, &game).unwrap(),
            game,
            policy: GeneralistPolicy::new(defs),
        });
        Self(session, vec![])
    }

    fn game(&self) -> &Game<'a> {
        &self.0.game.as_ref().unwrap().game
    }

    fn view(&self, actor: Player) -> View {
        self.0.observe(actor).unwrap().game.unwrap()
    }

    fn act(&mut self, action: Action) {
        let actor = self.game().decision_actor().unwrap();
        let revision = self.0.revision;
        assert!(self.0.observe(actor.opponent()).unwrap().prompt.is_none());
        self.0
            .submit(revision, actor, Response::Game(action))
            .unwrap();
        assert_eq!(self.0.revision, revision + 1);
    }

    fn reject(&mut self, actor: Player, revision: u64, action: Action) {
        let before = self.0.inspect().unwrap();
        let snapshot = self.game().snapshot().clone();
        assert!(
            self.0
                .submit(revision, actor, Response::Game(action))
                .is_err()
        );
        assert_eq!(self.0.inspect().unwrap(), before);
        assert_eq!(self.game().snapshot(), &snapshot);
    }

    fn bot(&mut self, expected: &Action) {
        let actor = self.game().decision_actor().unwrap();
        let index = self.0.game.as_ref().unwrap().log.len();
        self.1.push((
            index,
            Decision {
                actor,
                action: expected.clone(),
            },
        ));
        self.0.controls[actor.index()] = Control::Bot;
        self.0.advance().unwrap();
        self.0.controls[actor.index()] = Control::Human;
    }

    fn pass(&mut self) {
        self.act(Action::Pass);
    }

    fn pair(&mut self) {
        self.pass();
        self.pass();
    }

    fn top(&self, actor: Player) -> Id {
        self.view(actor).stack.last().unwrap().object
    }

    fn query_cast(&self, actor: Player, spell: Id) -> CastPrompt {
        let query = Query::TargetedCast(spell);
        assert!(
            self.0
                .query_for_payment(self.0.revision, actor.opponent(), query.clone(), true)
                .is_err()
        );
        let Prompt::TargetedCast(prompt) = self
            .0
            .query_for_payment(self.0.revision, actor, query, true)
            .unwrap()
        else {
            panic!("expected a cast prompt");
        };
        prompt
    }

    fn replay(&mut self) {
        self.replay_to("Q02_COUNTER_EVIDENCE_DIR");
    }

    fn replay_to(&mut self, evidence_dir: &str) {
        // Finish the prepared game normally so the Session log can seal it.
        // Use passes outside mandatory choices and let the empty libraries end it.
        for _ in 0..60 {
            let Some(actor) = self.game().decision_actor() else {
                break;
            };
            let action = match self.0.observe(actor).unwrap().prompt {
                Some(Prompt::Priority(_)) => Action::Pass,
                _ => {
                    crate::choose_decision(
                        self.game(),
                        &mut GeneralistPolicy::new(self.0.definitions),
                        &mut WorkBudget { remaining: 10000 },
                    )
                    .unwrap()
                    .action
                }
            };
            self.act(action);
        }
        let active = self.0.game.as_ref().unwrap();
        let defs = self.0.definitions;
        let record = active.log.finish(&active.game, defs, false, true).unwrap();
        for (index, decision) in &self.1 {
            assert_eq!(&record.case.decisions[*index], decision);
        }
        assert_eq!(
            record.checkpoints.last().unwrap().observations,
            [self.view(Player::One), self.view(Player::Two)]
        );
        let serialized = serde_json::to_vec(&record).unwrap();
        rules::verify(&serde_json::from_slice(&serialized).unwrap(), defs).unwrap();
        assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
        if let Some(dir) = std::env::var_os(evidence_dir) {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", record.case.name));
            std::fs::write(path, serialized).unwrap();
        }
    }
}

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

fn cast(spell: u64, target: Target, payment: [u16; 6]) -> Action {
    Action::Cast {
        spell: Id(spell),
        target,
        payment,
    }
}

fn alternative(spell: u64, target: Id, alternative: AlternativePayment) -> Action {
    Action::CastAlternative {
        spell: Id(spell),
        target: Target::Object(target),
        alternative,
    }
}

fn pitch(card: u64) -> AlternativePayment {
    AlternativePayment::ExileCard { card: Id(card) }
}

fn use_mana(source: u64, mana: Mana) -> ManaUse {
    ManaUse {
        source: Id(source),
        mana,
    }
}

fn staged(action: Action, abilities: Vec<ManaUse>) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities,
    }
}

fn tap(g: &mut Fixture<'_>, source: u64, mana: Mana) {
    g.act(Action::TapLand {
        source: Id(source),
        mana,
    });
}

fn bolt(g: &mut Fixture<'_>, caster: Player) -> Id {
    g.act(staged(
        cast(2, Target::Player(caster.opponent()), RED),
        vec![use_mana(1, Mana::Red)],
    ));
    g.top(caster)
}

fn public(view: &View, card: &str, zone: Zone) -> usize {
    view.state
        .public_objects
        .iter()
        .filter(|o| o.card == card && o.zone == zone)
        .count()
}

fn assert_no_private_id(view: &View, id: Id) {
    assert!(!view.characteristics.contains_key(&id));
    assert!(!view.state.public_objects.iter().any(|o| o.id == id));
}

#[test]
fn registered_counters_stage_normal_costs_and_replay_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (card, blue) in [(DAZE, 2), (NEGATION, 3), (WILL, 5)] {
        for actor in [Player::One, Player::Two] {
            let other = actor.opponent();
            let mut objects = vec![
                object("Mountain", other, Battlefield),
                object(BOLT, other, Hand),
                object(card, actor, Hand),
                object(PITCH, actor, Hand),
            ];
            objects.extend((0..blue).map(|_| object("Island", actor, Battlefield)));
            // On its controller's own turn, Negation still counters a response.
            let active = if card == NEGATION { actor } else { other };
            let mut g = Fixture::new(
                &defs,
                &format!("normal-{card}-{actor:?}"),
                active,
                [20; 2],
                objects,
            );
            if active == actor {
                g.pass();
            }
            let target = bolt(&mut g, other);
            g.pass();
            let p = g.query_cast(actor, Id(3));
            assert!(!p.mana_payable);
            assert_eq!(p.targets, [Target::Object(target)]);
            assert_eq!(p.alternative.is_some(), card != NEGATION);
            assert_no_private_id(&g.view(other), Id(4));
            let payment = [0, blue as u16, 0, 0, 0, 0];
            let normal = cast(3, Target::Object(target), payment);
            let abilities: Vec<_> = (5..5 + blue).map(|id| use_mana(id, Mana::Blue)).collect();
            let action = staged(normal.clone(), abilities.clone());
            let revision = g.0.revision;
            if card == NEGATION {
                g.reject(actor, revision, alternative(3, target, pitch(4)));
            }
            let duplicate = [abilities.as_slice(), &abilities[..1]].concat();
            g.reject(actor, revision, staged(normal.clone(), duplicate));
            let Prompt::ManaPayment(projected) =
                g.0.query_for_payment(
                    revision,
                    actor,
                    Query::ManaPayment {
                        action: Box::new(normal),
                        abilities,
                    },
                    true,
                )
                .unwrap()
            else {
                panic!("expected staged funding projection");
            };
            assert_eq!(projected.available, payment);
            assert_eq!(g.view(actor).mana[actor.index()], [0; 6]);
            if card == NEGATION {
                g.bot(&action);
            } else {
                g.act(action.clone());
            }
            g.reject(actor, revision, action);
            let view = g.view(actor);
            assert_eq!(view.stack.last().unwrap().cost_choice, None);
            assert_eq!(view.mana[actor.index()], [0; 6]);
            assert_eq!(view.state.life, [20; 2]);
            assert_eq!(
                view.state.own_hand.iter().map(|o| o.id).collect::<Vec<_>>(),
                [Id(4)]
            );
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == "Island" && o.tapped)
                    .count(),
                blue as usize
            );
            g.pair();
            if card == DAZE {
                g.bot(&Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None },
                });
            }
            assert_eq!(
                public(
                    &g.view(actor),
                    BOLT,
                    if card == NEGATION { Exile } else { Graveyard }
                ),
                1
            );
            assert!(g.view(other).stack.is_empty());
            g.replay();
        }
    }
}

#[test]
fn daze_returns_a_tapped_dual_and_only_the_payer_can_fund_the_tax() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (index, other) in [Player::One, Player::Two].into_iter().enumerate() {
        let actor = other.opponent();
        let land = ISLANDS[index];
        let mut g = Fixture::new(
            &defs,
            &format!("daze-pay-{land}"),
            other,
            [20; 2],
            vec![
                object("Mountain", other, Battlefield),
                object(BOLT, other, Hand),
                object(DAZE, actor, Hand),
                object(land, actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Volcanic Island", other, Battlefield),
            ],
        );
        let target = bolt(&mut g, other);
        g.pass();
        tap(&mut g, 4, Mana::Blue);
        let p = g.query_cast(actor, Id(3));
        assert_eq!(
            p.alternative,
            Some(AlternativePrompt::ReturnLand {
                candidates: vec![Id(4)]
            })
        );
        let daze = |land| alternative(3, target, AlternativePayment::ReturnLand { land: Id(land) });
        g.reject(actor, g.0.revision, daze(5));
        g.bot(&daze(4));
        let returned = g
            .view(actor)
            .state
            .own_hand
            .into_iter()
            .find(|o| o.card == land)
            .unwrap();
        assert_ne!(returned.id, Id(4));
        assert_no_private_id(&g.view(other), returned.id);
        assert_eq!(g.view(actor).mana[actor.index()], [0, 1, 0, 0, 0, 0]);

        g.pair();
        let frame = g.0.observe(other).unwrap();
        let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
            actor: payer,
            cost,
            target: taxed,
            mana_sources,
            ..
        })) = frame.prompt
        else {
            panic!("expected payer-side Daze tax");
        };
        assert_eq!((payer, cost.generic, taxed), (other, 1, target));
        assert_eq!(
            mana_sources
                .iter()
                .map(|source| source.source)
                .collect::<Vec<_>>(),
            [Id(6)]
        );
        let pay = Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: Some(RED) },
        };
        let funded = staged(pay.clone(), vec![use_mana(6, Mana::Red)]);
        g.reject(actor, frame.revision, funded.clone());
        g.reject(other, frame.revision, pay);
        g.reject(
            other,
            frame.revision,
            staged(
                Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some([0; 6]),
                    },
                },
                vec![use_mana(6, Mana::Red)],
            ),
        );
        if index == 0 {
            g.act(funded);
        } else {
            let mana = mana_sources[0].choices[0];
            let mut payment = [0; 6];
            payment[mana.index()] = 1;
            g.bot(&staged(
                Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some(payment),
                    },
                },
                vec![use_mana(6, mana)],
            ));
        }
        assert_eq!(g.view(other).mana[other.index()], [0; 6]);
        assert_eq!(g.view(other).stack[0].object, target);
        g.pair();
        assert_eq!(g.view(actor).state.life[actor.index()], 17);
        assert_eq!(public(&g.view(other), BOLT, Graveyard), 1);
        g.replay();
    }
}

#[test]
fn alternative_costs_survive_an_uncounterable_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in [DAZE, NEGATION, WILL] {
        for other in [Player::One, Player::Two] {
            let actor = other.opponent();
            let mut g = Fixture::new(
                &defs,
                &format!("protected-{card}-{actor:?}"),
                other,
                [20; 2],
                vec![
                    object("Mountain", other, Battlefield),
                    object(BOLT, other, Hand),
                    object(card, actor, Hand),
                    object(PITCH, actor, Hand),
                    object("Mountain", actor, Hand),
                    object("Volcanic Island", actor, Battlefield),
                    object("Forest", other, Battlefield),
                    object("Veil of Summer", other, Hand),
                    object("Mountain", other, Library),
                ],
            );
            let target = bolt(&mut g, other);
            g.act(staged(
                Action::CastSpell {
                    spell: Id(8),
                    payment: [0, 0, 0, 0, 1, 0],
                },
                vec![use_mana(7, Mana::Green)],
            ));
            g.pair();
            assert!(g.view(actor).uncounterable_players.contains(&other));
            g.pass();
            let prompt = g.query_cast(actor, Id(3));
            assert_eq!(prompt.targets, [Target::Object(target)]);
            let due = u16::from(card == WILL);
            let payment = if card == DAZE {
                AlternativePayment::ReturnLand { land: Id(6) }
            } else {
                assert_eq!(
                    prompt.alternative,
                    Some(AlternativePrompt::ExileCard {
                        life: due,
                        candidates: vec![Id(4)],
                    })
                );
                for bad in [3, 5, 9] {
                    g.reject(actor, g.0.revision, alternative(3, target, pitch(bad)));
                }
                pitch(4)
            };
            let cast = alternative(3, target, payment.clone());
            let rev = g.0.revision;
            g.act(cast.clone());
            g.reject(actor, rev + 1, cast);
            let after = g.view(actor);
            assert_eq!(
                after.stack.last().unwrap().cost_choice,
                Some(CastCostChoice::Alternative {
                    payment,
                    life_paid: u32::from(due),
                })
            );
            assert_eq!(after.state.life[actor.index()], 20 - i32::from(due));
            g.pair();
            if card == DAZE {
                assert!(
                    matches!(g.0.observe(other).unwrap().prompt, Some(Prompt::Resolution(ResolutionPrompt::PayMana { target: id, .. })) if id == target)
                );
                g.act(Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None },
                });
            }
            let after = g.view(other);
            assert_eq!(after.stack[0].object, target);
            assert_eq!(after.stack.len(), 1);
            assert_eq!(public(&after, BOLT, Exile), 0);
            assert_eq!(public(&after, PITCH, Exile), usize::from(card != DAZE));
            assert_eq!(public(&after, card, Graveyard), 1);
            g.pair();
            assert_eq!(g.view(actor).state.life[actor.index()], 17 - i32::from(due));
            g.replay();
        }
    }
}

#[test]
fn spell_target_domains_and_negations_lost_target_preserve_paid_costs() {
    let defs = mtg_cards::turn_scenario_definitions();
    for card in [DAZE, NEGATION, WILL] {
        let actor = Player::Two;
        let other = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("target-domain-{card}"),
            other,
            [20; 2],
            vec![
                object("Mountain", other, Battlefield),
                object(BOLT, other, Hand),
                object(card, actor, Hand),
                object(PITCH, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Mishra's Bauble", other, Battlefield),
                object("Gilded Drake", other, Hand),
                object("Counterspell", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
            ],
        );
        g.act(staged(
            Action::CastCreature {
                spell: Id(9),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(6, Mana::Blue), use_mana(7, Mana::Blue)],
        ));
        let creature = g.top(other);
        g.act(Action::ActivateArtifact {
            source: Id(8),
            target: actor,
        });
        let ability = g.top(other);
        let bolt = bolt(&mut g, other);
        g.pass();
        let mut targets = vec![Target::Object(bolt)];
        if card != NEGATION {
            targets.insert(0, Target::Object(creature));
        }
        let prompt = g.query_cast(actor, Id(3));
        assert_eq!(prompt.targets, targets);
        let payment = if card == DAZE {
            AlternativePayment::ReturnLand { land: Id(5) }
        } else {
            pitch(4)
        };
        g.reject(
            actor,
            g.0.revision,
            alternative(3, ability, payment.clone()),
        );
        if card == NEGATION {
            g.reject(
                actor,
                g.0.revision,
                alternative(3, creature, payment.clone()),
            );
        }
        g.act(alternative(3, bolt, payment));
        g.pass();
        g.act(staged(
            cast(10, Target::Object(bolt), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(11, Mana::Blue), use_mana(12, Mana::Blue)],
        ));
        g.pair();
        g.pair();
        let after = g.view(other);
        assert_eq!(
            after.stack.iter().map(|s| s.object).collect::<Vec<_>>(),
            [creature, ability]
        );
        assert!(after.resolving.is_none());
        assert_eq!(public(&after, BOLT, Graveyard), 1);
        assert_eq!(public(&after, BOLT, Exile), 0);
        assert_eq!(public(&after, PITCH, Exile), usize::from(card != DAZE));
        assert_eq!(
            after.state.life[actor.index()],
            20 - i32::from(card == WILL)
        );
        if card == DAZE {
            assert_eq!(
                g.view(actor)
                    .state
                    .own_hand
                    .iter()
                    .filter(|o| o.card == "Island")
                    .count(),
                1
            );
        }
        g.replay();
    }
}

#[test]
fn last_life_will_is_a_human_option_but_the_bot_uses_mana_or_passes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for islands in [0, 5] {
        let actor = Player::Two;
        let other = actor.opponent();
        let mut objects = vec![
            object("Mountain", other, Battlefield),
            object(BOLT, other, Hand),
            object(WILL, actor, Hand),
            object(PITCH, actor, Hand),
        ];
        objects.extend((0..islands).map(|_| object("Island", actor, Battlefield)));
        let mut g = Fixture::new(
            &defs,
            &format!("last-life-will-{islands}"),
            other,
            [20, 1],
            objects,
        );
        let target = bolt(&mut g, other);
        g.pass();
        assert_eq!(
            g.query_cast(actor, Id(3)).alternative,
            Some(AlternativePrompt::ExileCard {
                life: 1,
                candidates: vec![Id(4)],
            })
        );
        let expected = if islands == 5 {
            staged(
                cast(3, Target::Object(target), [0, 5, 0, 0, 0, 0]),
                (5..10).map(|id| use_mana(id, Mana::Blue)).collect(),
            )
        } else {
            Action::Pass
        };
        g.bot(&expected);
        assert_eq!(public(&g.view(other), PITCH, Exile), 0);
        if islands > 0 {
            assert_eq!(g.view(actor).state.life, [20, 1]);
            g.pair();
        } else {
            assert_eq!(g.view(actor).state.life, [20, -2]);
            assert_eq!(g.view(actor).progress, Progress::Winner(other));
        }
        g.replay();
    }

    let mut g = Fixture::new(
        &defs,
        "human-will-pays-last-life",
        Player::One,
        [20, 1],
        vec![
            object("Mountain", Player::One, Battlefield),
            object(BOLT, Player::One, Hand),
            object(WILL, Player::Two, Hand),
            object(PITCH, Player::Two, Hand),
        ],
    );
    let target = bolt(&mut g, Player::One);
    g.pass();
    g.act(alternative(3, target, pitch(4)));
    let after = g.view(Player::Two);
    assert_eq!(after.state.life, [20, 0]);
    assert_eq!(after.progress, Progress::Winner(Player::One));
    assert_eq!(after.stack.len(), 2);
    assert_eq!(after.stack[0].object, target);
    assert_eq!(public(&after, PITCH, Exile), 1);
    assert!(g.game().decision_actor().is_none());
    g.replay();
}

#[path = "lilianas_defeat_tests.rs"]
mod lilianas_defeat;

#[path = "stern_scolding_tests.rs"]
mod stern_scolding;

#[path = "ashiok_dream_render_tests.rs"]
mod ashiok_dream_render;

#[path = "dark_ritual_tests.rs"]
mod dark_ritual;

#[path = "cabal_ritual_tests.rs"]
mod cabal_ritual;

#[path = "personal_tutor_tests.rs"]
mod personal_tutor;

#[path = "unmask_tests.rs"]
mod unmask;

#[path = "spell_snare_tests.rs"]
mod spell_snare;

#[path = "thought_scour_tests.rs"]
mod thought_scour;

#[path = "swan_song_tests.rs"]
mod swan_song;

#[path = "ashes_to_ashes_tests.rs"]
mod ashes_to_ashes;

#[path = "supreme_verdict_tests.rs"]
mod supreme_verdict;

#[path = "ruination_tests.rs"]
mod ruination;

#[path = "selected_basics_tests.rs"]
mod selected_basics;

#[path = "cycling_lands_tests.rs"]
mod cycling_lands;

#[path = "pest_control_tests.rs"]
mod pest_control;

#[path = "chart_a_course_tests.rs"]
mod chart_a_course;

#[path = "izzet_charm_tests.rs"]
mod izzet_charm;

#[path = "rip_apart_tests.rs"]
mod rip_apart;

#[path = "natures_claim_tests.rs"]
mod natures_claim;

#[path = "exorcise_tests.rs"]
mod exorcise;

#[path = "unearth_tests.rs"]
mod unearth;

#[path = "hooting_mandrills_tests.rs"]
mod hooting_mandrills;

#[path = "abrupt_decay_tests.rs"]
mod abrupt_decay;

#[path = "artifact_lands_tests.rs"]
mod artifact_lands;

#[path = "elvish_visionary_tests.rs"]
mod elvish_visionary;

#[path = "artifact_activation_locks_tests.rs"]
mod artifact_activation_locks;

#[path = "artifact_spell_taxes_tests.rs"]
mod artifact_spell_taxes;

#[path = "tune_the_narrative_tests.rs"]
mod tune_the_narrative;

#[path = "witch_enchanter_tests.rs"]
mod witch_enchanter;

#[path = "land_untap_locks_tests.rs"]
mod land_untap_locks;
