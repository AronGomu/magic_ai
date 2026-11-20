//! Printed cost and move-to-exile comparisons through ordinary Session decisions.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde::Serialize;
use std::collections::BTreeMap;

const THALIA: &str = "Thalia, Guardian of Thraben";
const FAMILIAR: &str = "Stonebinder's Familiar";
const DAUTHI: &str = "Dauthi Voidwalker";
const RIP: &str = "Rest in Peace";
const COUNTER: &str = "Counterspell";
const WHITE: [u16; 6] = [1, 0, 0, 0, 0, 0];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Role {
    Active,
    Caster,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    answer: String,
    pitch: bool,
    objects: Vec<(String, Role, Zone)>,
}

impl Window {
    fn ids(&self, card: &str, role: Role, zone: Zone) -> Vec<u64> {
        self.objects
            .iter()
            .enumerate()
            .filter(|(_, (name, owner, location))| {
                name == card && *owner == role && *location == zone
            })
            .map(|(index, _)| index as u64 + 1)
            .collect()
    }

    fn id(&self, card: &str, role: Role, zone: Zone) -> u64 {
        let [id] = self.ids(card, role, zone)[..] else {
            panic!("expected one {card} in {zone:?}");
        };
        id
    }
}

#[derive(Default, Serialize)]
struct Evidence {
    checkpoints: Vec<(&'static str, usize)>,
    payments: BTreeMap<&'static str, usize>,
    cast: Option<CastPrompt>,
    funding: Option<ManaPaymentPrompt>,
    void_choice: Option<ResolutionPrompt>,
}

impl Evidence {
    fn checkpoint(&mut self, g: &Fixture<'_>, label: &'static str) {
        self.checkpoints
            .push((label, g.0.game.as_ref().unwrap().log.len()));
    }

    fn pay(&mut self, g: &mut Fixture<'_>, label: &'static str, action: Action) {
        assert!(
            self.payments
                .insert(label, g.0.game.as_ref().unwrap().log.len())
                .is_none()
        );
        g.act(action);
    }
}

#[test]
fn printed_negation_cost_and_exile_windows() {
    let cases: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/card11-cost-exile/windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::negation_companion_definitions();
    for case in cases {
        for active in [Player::One, Player::Two] {
            exercise(&defs, &case, active);
        }
    }
}

fn exercise(defs: &Definitions, case: &Window, active: Player) {
    let caster = active.opponent();
    let name = format!("{}-{active:?}", case.name);
    let objects = case
        .objects
        .iter()
        .map(|(card, role, zone)| {
            let owner = if *role == Role::Active {
                active
            } else {
                caster
            };
            object(card, owner, *zone)
        })
        .collect();
    let mut g = Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "CARD11 printed cost and exile windows v1".into(),
            file: "fixtures/card11-cost-exile/windows.json".into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let mut evidence = Evidence::default();

    evidence.checkpoint(&g, "setup");
    if case.pitch {
        assert!(single(&g, THALIA, active, Battlefield).counters.is_empty());
        cast_familiar(case, &mut g, &mut evidence, active);
    }
    let familiar = single(&g, FAMILIAR, active, Battlefield).id;
    let mountains = case.ids("Mountain", Role::Active, Battlefield);
    let mut bolt_payment = RED;
    bolt_payment[Mana::Red.index()] = u16::try_from(mountains.len()).unwrap();
    let bolt_hand = case.id(BOLT, Role::Active, Hand);
    evidence.pay(
        &mut g,
        "bolt",
        staged(
            cast(bolt_hand, Target::Player(caster), bolt_payment),
            mountains
                .into_iter()
                .map(|id| use_mana(id, Mana::Red))
                .collect(),
        ),
    );
    let bolt = g.top(active);
    assert_ne!(bolt, Id(bolt_hand));
    g.pass();
    evidence.checkpoint(&g, "before-answer");

    commit_answer(case, &mut g, &mut evidence, caster, bolt);
    let answer = g.view(caster).stack[1].object;
    assert_ne!(answer, Id(case.id(&case.answer, Role::Caster, Hand)));
    assert_eq!(g.view(caster).stack[0].object, bolt);
    evidence.checkpoint(&g, "after-answer");

    if case.pitch {
        let pitch = Id(case.id(PITCH, Role::Caster, Hand));
        let exiled = single(&g, PITCH, caster, Exile);
        assert_ne!(exiled.id, pitch);
        assert!(exiled.counters.is_empty());
        assert_no_private_id(&g.view(active), pitch);
        assert_no_private_id(&g.view(caster), pitch);
        assert_eq!(
            g.view(caster).stack[1].cost_choice,
            Some(CastCostChoice::Alternative {
                payment: AlternativePayment::ExileCard { card: pitch },
                life_paid: 0,
            })
        );
        assert_familiar_trigger(&g, active, familiar, &[bolt, answer]);
        g.pair();
        assert_eq!(
            counter(
                &single(&g, FAMILIAR, active, Battlefield),
                CounterKind::PlusOnePlusOne
            ),
            1
        );
        assert_eq!(g.top(active), answer);
        evidence.checkpoint(&g, "after-pitch-trigger");
    } else {
        assert_eq!(g.view(caster).stack.len(), 2);
        assert_eq!(g.view(caster).stack[1].cost_choice, None);
    }

    g.pair();
    evidence.checkpoint(&g, "after-counter");
    let replaced = case.answer == COUNTER;
    let bolt_exile = single(&g, BOLT, active, Exile);
    assert_ne!(bolt_exile.id, bolt);
    assert_eq!(counter(&bolt_exile, CounterKind::Void), u16::from(replaced));
    let answer_zone = if case.ids(RIP, Role::Caster, Battlefield).is_empty() {
        Graveyard
    } else {
        Exile
    };
    let answer_destination = single(&g, &case.answer, caster, answer_zone);
    assert_ne!(answer_destination.id, answer);
    assert!(answer_destination.counters.is_empty());
    if !case.pitch {
        assert_familiar_trigger(&g, active, familiar, &[]);
        g.pair();
    }
    for observer in [active, caster] {
        let view = g.view(observer);
        assert!(view.stack.is_empty());
        assert!(view.resolving.is_none());
        assert_eq!(view.state.life, [20, 20]);
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert_no_private_id(&view, bolt);
        assert_no_private_id(&view, answer);
        assert_eq!(public(&view, BOLT, Graveyard), 0);
    }
    let familiar_card = single(&g, FAMILIAR, active, Battlefield);
    assert_eq!(familiar, familiar_card.id);
    assert_eq!(counter(&familiar_card, CounterKind::PlusOnePlusOne), 1);
    if !case.pitch {
        assert!(
            single(&g, FAMILIAR, caster, Battlefield)
                .counters
                .is_empty()
        );
    }
    evidence.checkpoint(&g, "final");

    if !case.pitch {
        exercise_void_choice(&mut g, &mut evidence, caster, bolt_exile.id, replaced);
    }
    g.replay_to("CARD11_COST_EXILE_RECORDINGS");
    if let Some(dir) = std::env::var_os("CARD11_COST_EXILE_STEPS") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&evidence).unwrap(),
        )
        .unwrap();
    }
}

fn cast_familiar(case: &Window, g: &mut Fixture<'_>, evidence: &mut Evidence, active: Player) {
    let familiar_hand = case.id(FAMILIAR, Role::Active, Hand);
    let plains = case.id("Plains", Role::Active, Battlefield);
    let action = Action::CastCreature {
        spell: Id(familiar_hand),
        payment: WHITE,
    };
    let sources = vec![use_mana(plains, Mana::White)];
    assert_eq!(
        funding(g, active, action.clone(), sources.clone()).cost,
        mana_cost(0, WHITE)
    );
    evidence.pay(g, "familiar", staged(action, sources));
    g.pair();
    assert_ne!(
        single(g, FAMILIAR, active, Battlefield).id,
        Id(familiar_hand)
    );
    evidence.checkpoint(g, "familiar-resolved");
}

fn commit_answer(
    case: &Window,
    g: &mut Fixture<'_>,
    evidence: &mut Evidence,
    caster: Player,
    bolt: Id,
) {
    let answer = case.id(&case.answer, Role::Caster, Hand);
    let rev = g.0.revision;
    let prompt = g.query_cast(caster, Id(answer));
    assert_eq!(prompt.targets, [Target::Object(bolt)]);
    assert_eq!(
        prompt.cost,
        mana_cost(
            u16::from(case.answer == NEGATION) + u16::from(case.pitch),
            [0, 2, 0, 0, 0, 0],
        )
    );
    let pitch_card = case.id(PITCH, Role::Caster, Hand);
    if case.answer == NEGATION {
        assert_eq!(
            prompt.alternative_mana,
            mana_cost(u16::from(case.pitch), [0; 6])
        );
        assert_eq!(
            prompt.alternative,
            Some(AlternativePrompt::ExileCard {
                life: 0,
                candidates: vec![Id(pitch_card)],
            })
        );
    } else {
        assert!(prompt.alternative.is_none());
    }
    assert_eq!(prompt.available, [0; 6]);
    evidence.cast = Some(prompt);

    let islands = case.ids("Island", Role::Caster, Battlefield);
    let mana = [0, u16::try_from(islands.len()).unwrap(), 0, 0, 0, 0];
    let sources = islands
        .into_iter()
        .map(|id| use_mana(id, Mana::Blue))
        .collect::<Vec<_>>();
    let action = if case.pitch {
        let choose = |id| alternative(answer, bolt, pitch(id));
        g.reject(caster, rev, choose(pitch_card)); // No mana for the increase.
        g.reject(caster, rev, staged(choose(pitch_card), sources.clone())); // No allocation.
        for ineligible in [answer, case.id("Mountain", Role::Caster, Hand)] {
            g.reject(
                caster,
                rev,
                staged(
                    choose(ineligible).with_mana_allocation(BLUE).unwrap(),
                    sources.clone(),
                ),
            );
        }
        choose(pitch_card).with_mana_allocation(mana).unwrap()
    } else {
        cast(answer, Target::Object(bolt), mana)
    };
    let funding = funding(g, caster, action.clone(), sources.clone());
    assert_eq!(funding.available, mana);
    let prompt = evidence.cast.as_ref().unwrap();
    assert_eq!(
        funding.cost,
        if case.pitch {
            &prompt.alternative_mana
        } else {
            &prompt.cost
        }
        .clone()
    );
    evidence.funding = Some(funding);
    let action = staged(action, sources);
    g.reject(caster.opponent(), rev, action.clone());
    evidence.pay(g, "answer", action.clone());
    g.reject(caster, rev, action);
}

fn funding(
    g: &Fixture<'_>,
    actor: Player,
    action: Action,
    abilities: Vec<ManaUse>,
) -> ManaPaymentPrompt {
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let Prompt::ManaPayment(prompt) =
        g.0.query_for_payment(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(action),
                abilities,
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected a staged mana cost");
    };
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    prompt
}

fn mana_cost(generic: u16, required: [u16; 6]) -> ManaCost {
    ManaCost {
        generic,
        required,
        ..Default::default()
    }
}

fn assert_familiar_trigger(g: &Fixture<'_>, active: Player, familiar: Id, spells: &[Id]) {
    for observer in [active, active.opponent()] {
        let view = g.view(observer);
        let (trigger, below) = view.stack.split_last().unwrap();
        assert_eq!(
            below.iter().map(|item| item.object).collect::<Vec<_>>(),
            spells
        );
        assert_eq!(trigger.controller, active);
        assert!(
            matches!(&trigger.kind, SpellKind::TriggeredAbility { source, source_card, .. }
            if *source == familiar && source_card == FAMILIAR)
        );
        assert_eq!(
            counter(
                &single(g, FAMILIAR, active, Battlefield),
                CounterKind::PlusOnePlusOne
            ),
            0
        );
    }
}

fn exercise_void_choice(
    g: &mut Fixture<'_>,
    evidence: &mut Evidence,
    caster: Player,
    exiled_bolt: Id,
    replaced: bool,
) {
    let source = single(g, DAUTHI, caster, Battlefield).id;
    g.pass();
    g.act(Action::ActivateSacrifice {
        source,
        sacrifice: source,
        payment: [0; 6],
    });
    g.pair();
    if replaced {
        let Some(Prompt::Resolution(prompt)) = g.0.observe(caster).unwrap().prompt else {
            panic!("expected Dauthi's void-counter choice");
        };
        let ResolutionPrompt::ExilePlayPermission { cards, .. } = &prompt else {
            panic!("expected Dauthi's void-counter choice");
        };
        assert_eq!(
            cards.iter().map(|card| card.id).collect::<Vec<_>>(),
            [exiled_bolt]
        );
        evidence.void_choice = Some(prompt);
        let choose = Action::Resolve {
            choice: ResolutionChoice::ExilePlayPermission { card: exiled_bolt },
        };
        g.reject(caster.opponent(), g.0.revision, choose.clone());
        g.reject(
            caster,
            g.0.revision,
            Action::Resolve {
                choice: ResolutionChoice::ExilePlayPermission { card: source },
            },
        );
        g.act(choose);
    }
    assert_eq!(
        g.view(caster)
            .exile_play_permissions
            .iter()
            .map(|p| p.card)
            .collect::<Vec<_>>(),
        if replaced { vec![exiled_bolt] } else { vec![] }
    );
}

fn single(g: &Fixture<'_>, card: &str, owner: Player, zone: Zone) -> PublicObject {
    let find = |viewer| {
        let objects = g
            .view(viewer)
            .state
            .public_objects
            .into_iter()
            .filter(|o| o.card == card && o.owner == owner && o.zone == zone)
            .collect::<Vec<_>>();
        let [object] = objects.try_into().unwrap();
        object
    };
    let result = find(owner);
    assert_eq!(result, find(owner.opponent()));
    result
}

fn counter(object: &PublicObject, kind: CounterKind) -> u16 {
    object.counters.get(&kind).copied().unwrap_or(0)
}
