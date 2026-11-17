//! Authored M02 host catalogue; no card registration/qualification claims.
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_runner::{
    matches::{self, Config, MatchRecording},
    session::{Frame, Prompt, Response},
};
use std::sync::OnceLock;
pub fn definitions() -> Definitions {
    Definitions::from([
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "M02 grant".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::SpellsCantBeCounteredUntilEndOfTurn],
            },
        ),
        (
            "M02 bolt".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "M02 counter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Counter,
            },
        ),
    ])
}
fn seeded_config(seed: u64) -> Config {
    serde_json::from_value(serde_json::json!({"setup":{"decks":[
 {"main":{"Island":24,"M02 grant":12,"M02 bolt":16,"M02 counter":8},"sideboard":{}},
 {"main":{"Island":24,"M02 grant":12,"M02 bolt":16,"M02 counter":8},"sideboard":{}}],"first_chooser":"One","seed":seed},
 "plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],"max_games":4,"max_decisions":20000,"work_per_decision":100000})).unwrap()
}
pub fn reference() -> &'static MatchRecording {
    static RECORD: OnceLock<MatchRecording> = OnceLock::new();
    RECORD.get_or_init(||{
  for seed in 1..=64 {
   let record=matches::play_development(seeded_config(seed),&definitions()).unwrap();let mut covered=[false;2];
   for event in &record.events {if let matches::Event::Game(game)=event {for (i,d) in game.case.decisions.iter().enumerate() {
    let view=&game.checkpoints[i].observations[d.actor.index()];
    if let Action::Cast{spell,target:Target::Object(target),..}=d.action {
     if view.state.own_hand.iter().any(|o|o.id==spell&&o.card=="M02 counter")&&view.stack.iter().any(|s|s.object==target&&view.uncounterable_players.contains(&s.controller)) {covered[d.actor.index()]=true;}
    }
   }}}
   if covered==[true;2] {matches::verify(&record,&definitions()).unwrap();return record;}
  }
  panic!("64-seed bound did not produce legal counters targeting protected opposing spells for both seats");
 })
}
pub fn config() -> Config {
    reference().config.clone()
}
pub fn responses(human: Player) -> Vec<Response> {
    let mut result = vec![];
    for event in &reference().events {
        match event {
            matches::Event::Decision { actor, action } if *actor == human => {
                result.push(Response::Match(action.clone()))
            }
            matches::Event::Game(game) => result.extend(
                game.case
                    .decisions
                    .iter()
                    .filter(|d| d.actor == human)
                    .map(|d| Response::Game(d.action.clone())),
            ),
            _ => (),
        }
    }
    result
}
pub fn protected_counter(
    frame: &Frame,
    response: &Response,
    human: Player,
) -> Option<(ObjectId, ObjectId)> {
    let Response::Game(Action::Cast {
        spell,
        target: Target::Object(target),
        ..
    }) = response
    else {
        return None;
    };
    let view = frame.game.as_ref()?;
    if !view
        .state
        .own_hand
        .iter()
        .any(|o| o.id == *spell && o.card == "M02 counter")
    {
        return None;
    }
    view.stack.iter().find(|s| {
        s.object == *target
            && s.controller == human.opponent()
            && view.uncounterable_players.contains(&s.controller)
    })?;
    Some((*spell, *target))
}
pub fn invalid_target(response: &Response, _target: ObjectId) -> Response {
    let Response::Game(Action::Cast { spell, payment, .. }) = response else {
        panic!()
    };
    Response::Game(Action::Cast {
        spell: *spell,
        target: Target::Player(Player::One),
        payment: *payment,
    })
}
pub fn assert_legal(prompt: &Prompt, frame: &Frame, target: ObjectId, human: Player) {
    let Prompt::TargetedCast(cast) = prompt else {
        panic!("wrong staged prompt")
    };
    assert!(
        cast.targets.contains(&Target::Object(target)),
        "uncounterability must not remove legal counter targets"
    );
    assert!(!cast.targets.contains(&Target::Player(human.opponent())));
    let view = frame.game.as_ref().unwrap();
    assert!(view.uncounterable_players.contains(&human.opponent()));
    for spell in &view.stack {
        assert!(cast.targets.contains(&Target::Object(spell.object)));
    }
    // The M01 public field is still serialized independently; this catalogue has no targeting grants.
    assert!(view.targeting_restrictions.is_empty());
}
