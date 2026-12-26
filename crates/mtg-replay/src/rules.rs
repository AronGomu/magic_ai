//! Rules-scenario inputs and source/content-bound deterministic evidence.
use crate::hash;
use mtg_core::{
    Player,
    game::{
        Action, ActivationPrompt, CastPrompt, ChannelActivationPrompt, CostPrompt, CreatureState,
        Definitions, Game, LegendPrompt, NinjutsuPrompt, OpeningPrompt, OpeningSetup,
        PriorityPrompt, Progress, ResolutionPrompt, Setup, SplitCastPrompt, Step, TriggerPrompt,
        TriggerTargetPrompt, TurnPrompt, View,
    },
};
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 60;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub actor: Player,
    pub action: Action,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub engine: String,
    pub revision: String,
    pub file: String,
    pub method: String,
    pub license: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub checkpoint: usize,
    pub life: [i32; 2],
    pub stack_size: usize,
    pub progress: Progress,
    #[serde(default)]
    pub step: Option<Step>,
    #[serde(default)]
    pub creatures: Option<Vec<CreatureState>>,
    #[serde(default)]
    pub hand_sizes: Option<[usize; 2]>,
    #[serde(default)]
    pub library_sizes: Option<[usize; 2]>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub schema: u32,
    #[serde(default)]
    pub flow: Flow,
    pub name: String,
    pub source: Source,
    #[serde(default)]
    pub setup: Option<Setup>,
    #[serde(default)]
    pub opening: Option<OpeningSetup>,
    #[serde(default)]
    pub random_outcomes: Vec<u64>,
    pub decisions: Vec<Decision>,
    pub assertions: Vec<Expected>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flow {
    #[default]
    DamageBoundary,
    Turns,
    BeginningTurns,
    Opening,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub siege_cast_prompt: Option<mtg_core::game::SiegeCastPrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replacement_prompt: Option<mtg_core::game::ReplacementPrompt>,
    pub state_hash: String,
    pub observations: [View; 2],
    pub priority_prompt: Option<PriorityPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cast_prompts: Vec<CastPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adventure_cast_prompts: Vec<CostPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub split_cast_prompts: Vec<SplitCastPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fortify_prompts: Vec<mtg_core::game::FortifyPrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legend_prompt: Option<LegendPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activation_prompts: Vec<ActivationPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sacrifice_activation_prompts: Vec<mtg_core::game::SacrificeActivationPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_activation_prompts: Vec<ChannelActivationPrompt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ninjutsu_prompts: Vec<NinjutsuPrompt>,
    pub turn_prompt: Option<TurnPrompt>,
    pub opening_prompt: Option<OpeningPrompt>,
    pub resolution_prompt: Option<ResolutionPrompt>,
    #[serde(default)]
    pub trigger_prompt: Option<TriggerPrompt>,
    pub trigger_target_prompt: Option<TriggerTargetPrompt>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recording {
    pub schema: u32,
    pub engine_source_hash: String,
    pub content_hash: String,
    pub case: Case,
    pub checkpoints: Vec<Checkpoint>,
}
pub fn engine_source_hash_str() -> &'static str {
    static HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HASH.get_or_init(|| {
        hash(
            &[
                include_str!("../../mtg-core/src/lib.rs"),
                include_str!("../../mtg-core/src/game.rs"),
                include_str!("../../mtg-core/src/game/layers.rs"),
                include_str!("../../mtg-core/src/game/creature_types.rs"),
                include_str!("../../mtg-core/src/game/continuous.rs"),
                include_str!("../../mtg-core/src/game/zones.rs"),
                include_str!("../../mtg-core/src/game/definitions.rs"),
                include_str!("../../mtg-core/src/game/destruction.rs"),
                include_str!("../../mtg-core/src/game/prevention.rs"),
                include_str!("../../mtg-core/src/game/life.rs"),
                include_str!("../../mtg-core/src/game/phase_triggers.rs"),
                include_str!("../../mtg-core/src/game/permissions.rs"),
                include_str!("../../mtg-core/src/game/prohibitions.rs"),
                include_str!("../../mtg-core/src/game/mills.rs"),
                include_str!("../../mtg-core/src/game/radiation.rs"),
                include_str!("../../mtg-core/src/game/combat_triggers.rs"),
                include_str!("../../mtg-core/src/game/legends.rs"),
                include_str!("../../mtg-core/src/game/casting.rs"),
                include_str!("../../mtg-core/src/game/delve.rs"),
                include_str!("../../mtg-core/src/game/escape.rs"),
                include_str!("../../mtg-core/src/game/tiered.rs"),
                include_str!("../../mtg-core/src/game/split.rs"),
                include_str!("../../mtg-core/src/game/targeting.rs"),
                include_str!("../../mtg-core/src/game/countering.rs"),
                include_str!("../../mtg-core/src/game/qualification.rs"),
                include_str!("../../mtg-core/src/game/damageable.rs"),
                include_str!("../../mtg-core/src/game/siege.rs"),
                include_str!("../../mtg-core/src/game/phyrexian.rs"),
                include_str!("../../mtg-core/src/game/payments.rs"),
                include_str!("../../mtg-core/src/game/divided.rs"),
                include_str!("../../mtg-core/src/game/replicate.rs"),
                include_str!("../../mtg-core/src/game/stack_copy.rs"),
                include_str!("../../mtg-core/src/game/card_copy.rs"),
                include_str!("../../mtg-core/src/game/graveyard_cast.rs"),
                include_str!("../../mtg-core/src/game/permanent_copy.rs"),
                include_str!("../../mtg-core/src/game/artifacts.rs"),
                include_str!("../../mtg-core/src/game/channel.rs"),
                include_str!("../../mtg-core/src/game/ninjutsu.rs"),
                include_str!("../../mtg-core/src/game/sacrifice.rs"),
                include_str!("../../mtg-core/src/game/amass.rs"),
                include_str!("../../mtg-core/src/game/equipment.rs"),
                include_str!("../../mtg-core/src/game/attachments.rs"),
                include_str!("../../mtg-core/src/game/entries.rs"),
                include_str!("../../mtg-core/src/game/entries/replacements.rs"),
                include_str!("../../mtg-core/src/game/draws.rs"),
                include_str!("../../mtg-core/src/game/deaths.rs"),
                include_str!("../../mtg-core/src/game/devour.rs"),
                include_str!("../../mtg-core/src/game/classes.rs"),
                include_str!("../../mtg-core/src/game/loyalty.rs"),
                include_str!("../../mtg-core/src/game/triggers.rs"),
                include_str!("../../mtg-core/src/game/characteristics.rs"),
                include_str!("../../mtg-core/src/game/turns.rs"),
                include_str!("../../mtg-core/src/game/combat.rs"),
                include_str!("../../mtg-core/src/game/control.rs"),
                include_str!("../../mtg-core/src/game/lands.rs"),
                include_str!("../../mtg-core/src/game/mana.rs"),
                include_str!("../../mtg-core/src/game/mana_payment.rs"),
                include_str!("../../mtg-core/src/game/spell_costs.rs"),
                include_str!("../../mtg-core/src/game/named.rs"),
                include_str!("../../mtg-core/src/game/named_search.rs"),
                include_str!("../../mtg-core/src/game/library_search.rs"),
                include_str!("../../mtg-core/src/game/opening.rs"),
                include_str!("../../mtg-core/src/game/resolution.rs"),
                include_str!("rules.rs"),
                include_str!("../../../Cargo.lock"),
                include_str!("../../mtg-cards/src/registration.rs"),
                include_str!("../../mtg-cards/src/cantrip_family.rs"),
                include_str!("../../mtg-cards/src/lib.rs"),
                include_str!("../../mtg-cards/src/interaction_family.rs"),
                include_str!("../../mtg-cards/src/veil_family.rs"),
                include_str!("../../mtg-cards/src/veil_companions.rs"),
                include_str!("../../mtg-cards/src/mistrise_companions.rs"),
                include_str!("../../mtg-cards/src/negation_companions.rs"),
                include_str!("../../mtg-cards/src/combat_family.rs"),
                include_str!("../../mtg-cards/src/bilbo_family.rs"),
                include_str!("../../mtg-cards/src/kaito_family.rs"),
                include_str!("../../mtg-cards/src/damage_family.rs"),
                include_str!("../../mtg-cards/src/spells_tokens_family.rs"),
                include_str!("../../mtg-cards/src/graveyard_lands_family.rs"),
                include_str!("../../mtg-cards/src/gust.rs"),
                include_str!("../../mtg-cards/src/dauthi.rs"),
                include_str!("../../mtg-cards/src/mill_watchers.rs"),
                include_str!("../../mtg-cards/src/devour.rs"),
            ]
            .as_slice(),
        )
        .expect("string serialization cannot fail")
    })
    .as_str()
}
pub fn engine_source_hash() -> String {
    engine_source_hash_str().to_owned()
}
fn validate_case(case: &Case) -> Result<(), String> {
    if !matches!(
        (case.schema, case.flow),
        (2, Flow::DamageBoundary) | (3, Flow::DamageBoundary | Flow::Turns) | (4 | 5, _)
    ) {
        return Err("unsupported rules scenario version".into());
    }
    if !case.random_outcomes.is_empty()
        && (case.schema < 5 || !matches!(case.flow, Flow::Turns | Flow::BeginningTurns))
    {
        return Err("prepared random outcomes require a schema-5 Turns scenario".into());
    }
    if case.assertions.is_empty() {
        return Err("rules scenario must assert a result".into());
    }
    if case
        .assertions
        .iter()
        .any(|a| a.checkpoint > case.decisions.len())
    {
        return Err("unreachable assertion".into());
    }
    Ok(())
}
fn start_case_game<'a>(
    case: &Case,
    definitions: &'a Definitions,
    seed: Option<u64>,
) -> Result<Game<'a>, String> {
    match (case.flow, &case.setup, &case.opening, seed) {
        (Flow::DamageBoundary, Some(setup), None, None) => Game::new(definitions, setup),
        (Flow::Turns, Some(setup), None, None) => {
            Game::with_turns_and_random(definitions, setup, &case.random_outcomes)
        }
        (Flow::BeginningTurns, Some(setup), None, None) => {
            Game::with_beginning_turns(definitions, setup, &case.random_outcomes)
        }
        (Flow::Opening, None, Some(setup), None) => Game::start(definitions, setup),
        (Flow::Opening, None, Some(setup), Some(seed)) => {
            Game::start_verifying_seeded(definitions, setup, seed)
        }
        _ => return Err("scenario must have exactly the setup required by its flow".into()),
    }
    .map_err(|e| e.to_string())
}
pub fn execute(case: &Case, definitions: &Definitions) -> Result<Recording, String> {
    execute_with_observer(case, definitions, None, |_, _| Ok(()))
}
/// Execute a rules case once, optionally binding every consumed random draw to
/// `seed` (for `Flow::Opening`) and observing each checkpoint as it is produced.
pub fn execute_with_observer(
    case: &Case,
    definitions: &Definitions,
    seed: Option<u64>,
    mut on_checkpoint: impl FnMut(usize, &Checkpoint) -> Result<(), String>,
) -> Result<Recording, String> {
    validate_case(case)?;
    let mut game = start_case_game(case, definitions, seed)?;
    let mut checkpoints = Vec::with_capacity(case.decisions.len() + 1);
    let initial = checkpoint(&game)?;
    check_view(case, 0, &initial.observations[0])?;
    on_checkpoint(0, &initial)?;
    checkpoints.push(initial);
    for (index, decision) in case.decisions.iter().enumerate() {
        game.act(decision.actor, &decision.action)
            .map_err(|e| format!("decision {index}: {e}"))?;
        let cp = checkpoint(&game)?;
        check_view(case, index + 1, &cp.observations[0])?;
        on_checkpoint(index + 1, &cp)?;
        checkpoints.push(cp);
    }
    if seed.is_some()
        && let Some(opening) = case.opening.as_ref()
        && game.recorded_random_outcomes().len() != opening.random_outcomes.len()
    {
        return Err("seeded random outcomes differ".into());
    }
    Ok(Recording {
        schema: SCHEMA_VERSION,
        engine_source_hash: engine_source_hash(),
        content_hash: definitions
            .content_hash()
            .map_err(|e| e.to_string())?
            .to_owned(),
        case: case.clone(),
        checkpoints,
    })
}
fn checkpoint(game: &Game<'_>) -> Result<Checkpoint, String> {
    let actor = game.decision_actor();
    let trigger_target_prompt = actor
        .map(|p| game.trigger_target_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let trigger_prompt = actor
        .map(|p| game.trigger_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let siege_cast_prompt = actor
        .map(|p| game.siege_cast_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let resolution_prompt = actor
        .map(|p| game.resolution_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let opening_prompt = actor
        .map(|p| game.opening_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let turn_prompt = actor
        .map(|p| game.turn_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let replacement_prompt = actor
        .map(|p| game.replacement_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let legend_prompt = actor
        .map(|p| game.legend_prompt(p))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let priority_prompt = if let Some(actor) = actor.filter(|_| {
        siege_cast_prompt.is_none()
            && replacement_prompt.is_none()
            && legend_prompt.is_none()
            && turn_prompt.is_none()
            && opening_prompt.is_none()
            && resolution_prompt.is_none()
            && trigger_prompt.is_none()
            && trigger_target_prompt.is_none()
    }) {
        Some(game.priority_prompt(actor).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let cast_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.spells
                .iter()
                .map(|spell| game.cast_prompt(p.actor, *spell).map_err(|e| e.to_string()))
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let adventure_cast_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.untargeted_spells
                .iter()
                .filter(|spell| p.adventure_spells.contains_key(spell))
                .map(|spell| {
                    game.spell_cast_prompt(p.actor, *spell)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let fortify_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.fortify_sources
                .iter()
                .map(|source| {
                    game.fortify_prompt(p.actor, *source)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let split_cast_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.split_spells
                .iter()
                .map(|spell| {
                    game.split_prompt_for_payment(p.actor, *spell, false)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let activation_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.targeted_ability_sources
                .iter()
                .map(|source| {
                    game.activation_prompt(p.actor, *source)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let sacrifice_activation_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.sacrifice_ability_sources
                .iter()
                .map(|source| {
                    game.sacrifice_activation_prompt(p.actor, *source)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let channel_activation_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.channel_sources
                .iter()
                .map(|id| {
                    game.channel_prompt_for_payment(p.actor, *id, false)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let ninjutsu_prompts = priority_prompt
        .as_ref()
        .map(|p| {
            p.ninjutsu_sources
                .iter()
                .map(|id| {
                    game.ninjutsu_prompt_for_payment(p.actor, *id, false)
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(Checkpoint {
        siege_cast_prompt,
        sacrifice_activation_prompts,
        channel_activation_prompts,
        ninjutsu_prompts,
        replacement_prompt,
        state_hash: hash(game.snapshot()).map_err(|e| e.to_string())?,
        observations: [game.observe(Player::One), game.observe(Player::Two)],
        priority_prompt,
        cast_prompts,
        adventure_cast_prompts,
        split_cast_prompts,
        fortify_prompts,
        legend_prompt,
        activation_prompts,
        turn_prompt,
        opening_prompt,
        resolution_prompt,
        trigger_prompt,
        trigger_target_prompt,
    })
}
fn check_view(case: &Case, index: usize, view: &View) -> Result<(), String> {
    for expected in case.assertions.iter().filter(|a| a.checkpoint == index) {
        if view.state.life != expected.life
            || view.stack.len() != expected.stack_size
            || view.progress != expected.progress
            || expected
                .step
                .is_some_and(|step| view.turn.as_ref().map(|t| t.step) != Some(step))
            || expected
                .creatures
                .as_ref()
                .is_some_and(|creatures| creatures != &view.creatures)
            || expected
                .hand_sizes
                .is_some_and(|sizes| sizes != view.state.hand_sizes)
            || expected
                .library_sizes
                .is_some_and(|sizes| sizes != view.state.library_sizes)
        {
            return Err(format!("assertion failed at checkpoint {index}"));
        }
    }
    Ok(())
}
fn verify_stream(
    recording: &Recording,
    definitions: &Definitions,
    seed: Option<u64>,
) -> Result<(), String> {
    if recording.schema != SCHEMA_VERSION {
        return Err(format!(
            "incompatible rules recording schema {}; expected {} (schema-42 and earlier evidence requires its frozen verifier)",
            recording.schema, SCHEMA_VERSION
        ));
    }
    if recording.engine_source_hash != engine_source_hash_str()
        || recording.content_hash != definitions.content_hash().map_err(|e| e.to_string())?
    {
        return Err("incompatible rules recording version, engine source, or content".into());
    }
    validate_case(&recording.case)?;
    let mut game = start_case_game(&recording.case, definitions, seed)?;
    let initial = checkpoint(&game)?;
    check_view(&recording.case, 0, &initial.observations[0])?;
    if recording.checkpoints.first() != Some(&initial) {
        return Err("rules recording mismatch".into());
    }
    for (index, decision) in recording.case.decisions.iter().enumerate() {
        game.act(decision.actor, &decision.action)
            .map_err(|e| format!("decision {index}: {e}"))?;
        let cp = checkpoint(&game)?;
        check_view(&recording.case, index + 1, &cp.observations[0])?;
        if recording.checkpoints.get(index + 1) != Some(&cp) {
            return Err("rules recording mismatch".into());
        }
    }
    if recording.checkpoints.len() != recording.case.decisions.len() + 1 {
        return Err("rules recording mismatch".into());
    }
    if seed.is_some()
        && let Some(opening) = recording.case.opening.as_ref()
        && game.recorded_random_outcomes().len() != opening.random_outcomes.len()
    {
        return Err("seeded random outcomes differ".into());
    }
    Ok(())
}
pub fn verify(recording: &Recording, definitions: &Definitions) -> Result<(), String> {
    verify_stream(recording, definitions, None)
}
/// Verify an `Opening` recording AND bind every consumed random outcome to
/// `seed` in a single streaming replay pass (zero duplicate `Recording`).
pub fn verify_opening_seeded(
    recording: &Recording,
    definitions: &Definitions,
    seed: u64,
) -> Result<(), String> {
    verify_stream(recording, definitions, Some(seed))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolution_prompts_and_shuffle_outcomes_are_bound_to_replay() {
        let case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/cantrips/ponderExplicitShuffle.json"
        ))
        .unwrap();
        let defs = mtg_cards::turn_scenario_definitions();
        let mut recording = execute(&case, &defs).unwrap();
        verify(&recording, &defs).unwrap();
        assert!(recording.checkpoints[4].priority_prompt.is_none());
        assert!(
            matches!(&recording.checkpoints[4].resolution_prompt,Some(ResolutionPrompt::OrderTop {cards,..}) if cards.len()==3)
        );
        assert_eq!(
            recording.checkpoints[6].observations[0].state.own_hand[0].card,
            "Mountain"
        );
        assert!(recording.checkpoints[6].resolution_prompt.is_none());
        recording.case.random_outcomes[0] = 1;
        assert!(verify(&recording, &defs).unwrap_err().contains("mismatch"));
        let mut old = case;
        old.schema = 4;
        assert!(execute(&old, &defs).unwrap_err().contains("schema-5"));
    }
    #[test]
    fn opening_replays_shuffles_mulligans_bottom_choices_and_first_turn() {
        let input: Case = serde_json::from_str(include_str!(
            "../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
        ))
        .unwrap();
        let defs = mtg_cards::turn_scenario_definitions();
        let mut record = execute(&input, &defs).unwrap();
        verify(&record, &defs).unwrap();
        assert_eq!(record, execute(&input, &defs).unwrap());
        assert!(matches!(
            record.checkpoints[0].opening_prompt,
            Some(OpeningPrompt::Mulligan {
                actor: Player::One,
                ..
            })
        ));
        assert!(record.checkpoints[0].priority_prompt.is_none());
        assert!(matches!(
            record.checkpoints[2].opening_prompt,
            Some(OpeningPrompt::Bottom { count: 1, .. })
        ));
        assert!(record.checkpoints[4].opening_prompt.is_none());
        assert!(record.checkpoints[4].priority_prompt.is_some());
        record
            .case
            .opening
            .as_mut()
            .unwrap()
            .random_outcomes
            .push(0);
        assert!(verify(&record, &defs).unwrap_err().contains("mismatch"));
        let mut ambiguous = input.clone();
        ambiguous.setup = case().setup;
        assert!(execute(&ambiguous, &defs).unwrap_err().contains("exactly"));
        let mut old = input;
        old.schema = 3;
        assert!(execute(&old, &defs).unwrap_err().contains("version"));
    }
    #[test]
    fn combat_records_decision_actors_damage_steps_and_rejects_tampering() {
        let input: Case = serde_json::from_str(include_str!(
            "../../../fixtures/combat/firstStrikeBoth.json"
        ))
        .unwrap();
        let defs = mtg_cards::turn_scenario_definitions();
        let mut recording = execute(&input, &defs).unwrap();
        verify(&recording, &defs).unwrap();
        assert_eq!(recording, execute(&input, &defs).unwrap());
        assert!(
            matches!(&recording.checkpoints[7].turn_prompt, Some(TurnPrompt::Blockers(p)) if p.actor == Player::Two)
        );
        assert!(recording.checkpoints[7].priority_prompt.is_none());
        assert!(recording.checkpoints[8].turn_prompt.is_none());
        assert_eq!(
            recording.checkpoints[8]
                .priority_prompt
                .as_ref()
                .unwrap()
                .actor,
            Player::One
        );
        recording.checkpoints[11].turn_prompt = None;
        assert!(verify(&recording, &defs).unwrap_err().contains("mismatch"));
        let mut old = input.clone();
        old.schema = 2;
        assert!(execute(&old, &defs).unwrap_err().contains("version"));
        let mut wrong_damage = input;
        wrong_damage.assertions[0].creatures.as_mut().unwrap()[0].damage = 0;
        assert!(
            execute(&wrong_damage, &defs)
                .unwrap_err()
                .contains("assertion failed")
        );
    }
    fn case() -> Case {
        serde_json::from_str(include_str!(
            "../../../fixtures/rules/testDamageOpponent.json"
        ))
        .unwrap()
    }
    #[test]
    fn shared_fixture_reexecutes_and_rejects_evidence_tampering() {
        let defs = mtg_cards::damage_scenario_definitions();
        let mut recording = execute(&case(), &defs).unwrap();
        verify(&recording, &defs).unwrap();
        assert_eq!(recording, execute(&case(), &defs).unwrap());
        recording.checkpoints[4].observations[0].state.life[1] = 18;
        assert!(verify(&recording, &defs).unwrap_err().contains("mismatch"));
    }
    #[test]
    fn content_changes_invalidate_recording() {
        let mut defs = mtg_cards::damage_scenario_definitions();
        let recording = execute(&case(), &defs).unwrap();
        defs.remove("Lightning Bolt");
        assert!(
            verify(&recording, &defs)
                .unwrap_err()
                .contains("incompatible")
        );
    }
    #[test]
    fn wrong_expected_rules_result_fails() {
        let mut input = case();
        input.assertions[1].life = [20, 16];
        assert!(
            execute(&input, &mtg_cards::damage_scenario_definitions())
                .unwrap_err()
                .contains("assertion failed")
        );
    }
    #[test]
    fn replay_checks_priority_prompt_and_boundary_has_no_prompt() {
        let defs = mtg_cards::damage_scenario_definitions();
        let mut recording = execute(&case(), &defs).unwrap();
        assert_eq!(recording.schema, SCHEMA_VERSION);
        assert!(
            recording
                .checkpoints
                .last()
                .unwrap()
                .priority_prompt
                .is_none()
        );
        recording.checkpoints[0]
            .priority_prompt
            .as_mut()
            .unwrap()
            .mana_sources
            .clear();
        assert!(verify(&recording, &defs).unwrap_err().contains("mismatch"));
    }
    #[test]
    fn old_recording_schema_is_explicitly_incompatible() {
        let defs = mtg_cards::damage_scenario_definitions();
        let mut recording = execute(&case(), &defs).unwrap();
        recording.schema = 2;
        assert!(
            verify(&recording, &defs)
                .unwrap_err()
                .contains("incompatible")
        );
    }
}

#[cfg(test)]
mod fetch_tests {
    use super::*;
    #[test]
    fn fetch_failure_and_stifle_shared_inputs_verify() {
        for input in [
            include_str!("../../../fixtures/fetch/floodedStrandFailToFind.json"),
            include_str!("../../../fixtures/fetch/stifleFetchAbility.json"),
        ] {
            let case: Case = serde_json::from_str(input).unwrap();
            let definitions = mtg_cards::turn_scenario_definitions();
            let recording = execute(&case, &definitions).unwrap();
            verify(&recording, &definitions).unwrap();
        }
    }

    #[test]
    fn fetch_ability_private_search_and_shuffle_verify_on_replay() {
        let case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/fetch/floodedStrandToTundra.json"
        ))
        .unwrap();
        let defs = mtg_cards::turn_scenario_definitions();
        let mut recording = execute(&case, &defs).unwrap();
        verify(&recording, &defs).unwrap();
        let check = &recording.checkpoints[3];
        assert!(
            matches!(&check.resolution_prompt,Some(ResolutionPrompt::SearchLand { actor: Player::One, cards, .. }) if cards.len()==2)
        );
        assert!(check.priority_prompt.is_none());
        assert!(
            !check.observations[1]
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Tundra")
        );
        recording.case.random_outcomes[0] = 1;
        assert!(verify(&recording, &defs).is_err());
    }
}

#[cfg(test)]
mod wasteland_tests {
    use super::*;
    use mtg_core::{ObjectId, Zone, game::Target};
    #[test]
    fn targeted_land_ability_and_responses_replay_with_exact_public_zones() {
        let defs = mtg_cards::turn_scenario_definitions();
        for (text, survives) in [
            (
                include_str!("../../../fixtures/lands/wastelandDestroysDual.json"),
                false,
            ),
            (
                include_str!("../../../fixtures/lands/fetchRespondsToWasteland.json"),
                true,
            ),
            (
                include_str!("../../../fixtures/lands/stifleWasteland.json"),
                true,
            ),
        ] {
            let case: Case = serde_json::from_str(text).unwrap();
            let recording = execute(&case, &defs).unwrap();
            verify(&recording, &defs).unwrap();
            assert_eq!(
                recording.checkpoints[0]
                    .priority_prompt
                    .as_ref()
                    .unwrap()
                    .targeted_ability_sources,
                vec![ObjectId(1)]
            );
            let activation = &recording.checkpoints[1].observations[0];
            assert_eq!(activation.stack.len(), 1);
            assert!(
                activation
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Wasteland" && o.zone == Zone::Graveyard)
            );
            let final_view = &recording.checkpoints.last().unwrap().observations[0];
            assert!(
                final_view
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Tundra"
                        && o.zone
                            == if survives {
                                Zone::Battlefield
                            } else {
                                Zone::Graveyard
                            })
            );
            let mut changed = recording.clone();
            let Action::ActivateLand { target, .. } = &mut changed.case.decisions[0].action else {
                panic!()
            };
            *target = Target::Object(ObjectId(1));
            assert!(verify(&changed, &defs).is_err());
            let mut changed = recording.clone();
            changed.checkpoints[0]
                .priority_prompt
                .as_mut()
                .unwrap()
                .targeted_ability_sources
                .clear();
            assert!(verify(&changed, &defs).is_err());
        }
    }
}

#[cfg(test)]
mod removal_tests {
    use super::*;
    use mtg_core::Zone;
    #[test]
    fn targeted_exile_life_gain_and_illegal_target_reexecute() {
        let defs = mtg_cards::turn_scenario_definitions();
        for (text, exiled) in [
            (
                include_str!("../../../fixtures/removal/swordsBears.json"),
                Some("Grizzly Bears"),
            ),
            (
                include_str!("../../../fixtures/removal/swordsOwnWurm.json"),
                Some("Craw Wurm"),
            ),
            (
                include_str!("../../../fixtures/removal/swordsTargetDiesInResponse.json"),
                None,
            ),
        ] {
            let case: Case = serde_json::from_str(text).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let final_view = &record.checkpoints.last().unwrap().observations[0];
            let exile: Vec<_> = final_view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Exile)
                .map(|o| o.card.as_str())
                .collect();
            assert_eq!(exile, exiled.into_iter().collect::<Vec<_>>());
            let mut tampered = record.clone();
            let view = &mut tampered.checkpoints.last_mut().unwrap().observations[0];
            view.state.life[1] += 1;
            assert!(verify(&tampered, &defs).is_err());
            if exiled.is_some() {
                let mut tampered = record.clone();
                let view = &mut tampered.checkpoints.last_mut().unwrap().observations[0];
                view.state
                    .public_objects
                    .iter_mut()
                    .find(|o| o.zone == Zone::Exile)
                    .unwrap()
                    .zone = Zone::Graveyard;
                assert!(verify(&tampered, &defs).is_err());
            }
        }
    }
}

#[cfg(test)]
mod daze_tests {
    use super::*;
    use mtg_core::game::{ResolutionChoice, ResolutionPrompt};
    #[test]
    fn payment_actor_and_in_resolution_mana_are_bound_to_replay() {
        let defs = mtg_cards::turn_scenario_definitions();
        for text in [
            include_str!("../../../fixtures/daze/dazeDeclined.json"),
            include_str!("../../../fixtures/daze/dazePaidWithLandMana.json"),
        ] {
            let case: Case = serde_json::from_str(text).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let check = &record.checkpoints[6];
            assert!(check.priority_prompt.is_none());
            assert!(matches!(
                check.resolution_prompt,
                Some(ResolutionPrompt::PayMana {
                    actor: Player::One,
                    ..
                })
            ));
            assert_eq!(
                check.observations[0].resolving.as_ref().unwrap().controller,
                Player::Two
            );
            assert_eq!(
                check.observations[0]
                    .resolving
                    .as_ref()
                    .unwrap()
                    .decision_actor,
                Player::One
            );
            let mut bad = record.clone();
            bad.case.decisions[6].actor = Player::Two;
            assert!(verify(&bad, &defs).is_err());
            if matches!(
                record.case.decisions[6].action,
                Action::Resolve {
                    choice: ResolutionChoice::TapMana { .. }
                }
            ) {
                assert!(record.checkpoints[7].resolution_prompt.is_some());
                let mut bad = record.clone();
                bad.checkpoints[7].observations[0].mana[0] = [0; 6];
                assert!(verify(&bad, &defs).is_err());
            }
        }
    }
}

#[cfg(test)]
mod force_tests {
    use super::*;
    use mtg_core::Zone;
    #[test]
    fn alternative_life_and_exile_costs_are_recorded_even_if_force_is_countered_or_caster_loses() {
        let defs = mtg_cards::turn_scenario_definitions();
        for text in [
            include_str!("../../../fixtures/force/forceCountersBolt.json"),
            include_str!("../../../fixtures/force/forcePaysLastLife.json"),
            include_str!("../../../fixtures/force/forceIsCountered.json"),
        ] {
            let case: Case = serde_json::from_str(text).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let after = &record.checkpoints[4];
            assert_eq!(
                after.observations[1].state.life[1],
                case.setup.as_ref().unwrap().life[1] - 1
            );
            for view in &after.observations {
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Brainstorm" && o.zone == Zone::Exile)
                );
            }
            let mut changed = record.clone();
            changed.checkpoints[4].observations[1].state.life[1] += 1;
            assert!(verify(&changed, &defs).is_err());
            if record.case.name == "forcePaysLastLife" {
                assert!(after.priority_prompt.is_none());
            }
        }
    }
}

#[cfg(test)]
mod surveil_tests {
    use super::*;
    use mtg_core::{
        ObjectId,
        game::{Definition, Instruction, TriggeredAbility},
    };
    #[test]
    fn surveil_choices_and_trigger_order_are_bound_to_replay() {
        let mut defs = mtg_cards::turn_scenario_definitions();
        let mut order_case = None;
        for json in [
            include_str!("../../../fixtures/surveil/surveilKeepTop.json"),
            include_str!("../../../fixtures/surveil/surveilToGraveyard.json"),
            include_str!("../../../fixtures/surveil/fetchThenSurveil.json"),
            include_str!("../../../fixtures/surveil/stifleSurveil.json"),
        ] {
            let case: Case = serde_json::from_str(json).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let mut altered = record.clone();
            altered.checkpoints[1].observations[0].stack.clear();
            assert!(verify(&altered, &defs).is_err());
            if case.name == "surveilToGraveyard" {
                order_case = Some(case);
            }
        }
        // A second independent entry trigger is a synthetic ordering fixture.
        if let Definition::TriggeredLand { enter_triggers, .. } =
            defs.get_mut("Thundering Falls").unwrap()
        {
            enter_triggers.push(TriggeredAbility {
                instructions: vec![Instruction::Draw { count: 1 }],
            });
        }
        let mut case = order_case.unwrap();
        case.decisions.insert(
            1,
            Decision {
                actor: Player::One,
                action: Action::OrderTriggers {
                    abilities: vec![ObjectId(6), ObjectId(5)],
                },
            },
        );
        // Surveil resolves before the draw trigger; finish the draw as well.
        case.decisions.extend([
            Decision {
                actor: Player::One,
                action: Action::Pass,
            },
            Decision {
                actor: Player::Two,
                action: Action::Pass,
            },
        ]);
        case.assertions[0].checkpoint = case.decisions.len();
        case.assertions[0].library_sizes = Some([0, 0]);
        case.assertions[0].hand_sizes = Some([1, 0]);
        let record = execute(&case, &defs).unwrap();
        verify(&record, &defs).unwrap();
        assert_eq!(record.schema, SCHEMA_VERSION);
        assert_eq!(
            record.checkpoints[1]
                .trigger_prompt
                .as_ref()
                .unwrap()
                .abilities
                .len(),
            2
        );
        assert!(record.checkpoints[1].priority_prompt.is_none());
        let mut altered = record.clone();
        altered.checkpoints[1].trigger_prompt = None;
        assert!(verify(&altered, &defs).is_err());
        altered = record.clone();
        altered.schema = 9;
        assert!(verify(&altered, &defs).is_err());
    }
}

#[cfg(test)]
mod channeler_tests {
    use super::*;
    #[test]
    fn cast_surveil_delirium_and_required_attack_are_recorded_and_verified() {
        let defs = mtg_cards::turn_scenario_definitions();
        for json in [
            include_str!("../../../fixtures/channeler/channelerSurveilDelirium.json"),
            include_str!("../../../fixtures/channeler/channelerStifled.json"),
            include_str!("../../../fixtures/channeler/channelerMustAttack.json"),
        ] {
            let case: Case = serde_json::from_str(json).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let mut changed = record.clone();
            if case.name == "channelerMustAttack" {
                let Some(TurnPrompt::Attackers(prompt)) = &mut changed.checkpoints[4].turn_prompt
                else {
                    panic!()
                };
                assert_eq!(prompt.required, vec![mtg_core::ObjectId(1)]);
                prompt.required.clear();
            } else {
                assert_eq!(record.checkpoints[2].observations[0].stack.len(), 2);
                changed.checkpoints[2].observations[0].stack.pop();
                if case.name == "channelerSurveilDelirium" {
                    assert_eq!(record.checkpoints[5].observations[0].creatures[0].power, 3);
                }
            }
            assert!(verify(&changed, &defs).is_err());
            changed = record.clone();
            changed.schema = 13;
            assert!(verify(&changed, &defs).is_err());
        }
    }
}

#[cfg(test)]
mod heat_tests {
    use super::*;
    #[test]
    fn conditional_damage_and_cast_trigger_scenarios_verify_and_detect_tampering() {
        let defs = mtg_cards::turn_scenario_definitions();
        for json in [
            include_str!("../../../fixtures/heat/heatNoDelirium.json"),
            include_str!("../../../fixtures/heat/heatSurveilDelirium.json"),
            include_str!("../../../fixtures/heat/heatStifled.json"),
        ] {
            let case: Case = serde_json::from_str(json).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let mut changed = record.clone();
            changed.checkpoints.last_mut().unwrap().observations[0].creatures[0].damage += 1;
            assert!(verify(&changed, &defs).is_err());
            if case.name == "heatSurveilDelirium" {
                assert_eq!(record.checkpoints[5].observations[0].stack.len(), 1);
                assert!(
                    record.checkpoints[5].observations[0]
                        .creatures
                        .iter()
                        .any(|c| c.object == mtg_core::ObjectId(3) && c.damage == 0)
                );
                assert!(
                    !record.checkpoints.last().unwrap().observations[0]
                        .creatures
                        .iter()
                        .any(|c| c.object == mtg_core::ObjectId(3))
                );
            }
        }
    }
}

#[cfg(test)]
mod bauble_tests {
    use super::*;
    #[test]
    fn private_look_delayed_trigger_and_counter_scenarios_replay() {
        let defs = mtg_cards::turn_scenario_definitions();
        for json in [
            include_str!("../../../fixtures/bauble/baubleLookOpponent.json"),
            include_str!("../../../fixtures/bauble/baubleEmptyTarget.json"),
            include_str!("../../../fixtures/bauble/baubleStifleActivation.json"),
            include_str!("../../../fixtures/bauble/baubleStifleDelayed.json"),
        ] {
            let case: Case = serde_json::from_str(json).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            assert_eq!(record.schema, SCHEMA_VERSION);
            let mut changed = record.clone();
            changed.schema = 13;
            assert!(verify(&changed, &defs).is_err());
            if case.name != "baubleStifleActivation" {
                let index = record
                    .checkpoints
                    .iter()
                    .position(|c| !c.observations[0].delayed_triggers.is_empty())
                    .unwrap();
                changed = record.clone();
                changed.checkpoints[index].observations[0].delayed_triggers[0].controller =
                    Player::Two;
                assert!(verify(&changed, &defs).is_err());
            }
            if case.name == "baubleLookOpponent" || case.name == "baubleStifleDelayed" {
                let ResolutionPrompt::LookAtLibrary {
                    actor,
                    player,
                    cards,
                } = record.checkpoints[3].resolution_prompt.as_ref().unwrap()
                else {
                    panic!()
                };
                assert_eq!((*actor, *player), (Player::One, Player::Two));
                assert_eq!(cards[0].card, "Lightning Bolt");
                assert!(
                    !serde_json::to_string(&record.checkpoints[3].observations[1])
                        .unwrap()
                        .contains("Lightning Bolt")
                );
                changed = record.clone();
                changed.checkpoints[3].resolution_prompt = None;
                assert!(verify(&changed, &defs).is_err());
            }
        }
    }
}

#[cfg(test)]
mod lesson_tests {
    use super::*;
    #[test]
    fn bounce_and_flow_state_replay_and_bind_private_selection() {
        let defs = mtg_cards::turn_scenario_definitions();
        for json in [
            include_str!("../../../fixtures/lessons/bounceOwn.json"),
            include_str!("../../../fixtures/lessons/bounceOpponent.json"),
            include_str!("../../../fixtures/lessons/bounceGone.json"),
            include_str!("../../../fixtures/lessons/flowOne.json"),
            include_str!("../../../fixtures/lessons/flowTwo.json"),
            include_str!("../../../fixtures/lessons/flowSurveil.json"),
        ] {
            let case: Case = serde_json::from_str(json).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            let mut changed = record.clone();
            changed.checkpoints.last_mut().unwrap().observations[0]
                .state
                .hand_sizes[0] += 1;
            assert!(verify(&changed, &defs).is_err());
            if case.name.starts_with("flow") {
                let index = if case.name == "flowSurveil" { 8 } else { 5 };
                let Some(ResolutionPrompt::Keep {
                    actor,
                    cards,
                    count,
                }) = &record.checkpoints[index].resolution_prompt
                else {
                    panic!()
                };
                assert_eq!(*actor, Player::One);
                assert_eq!(*count, if case.name == "flowOne" { 1 } else { 2 });
                assert_eq!(
                    cards.iter().map(|c| c.card.as_str()).collect::<Vec<_>>(),
                    vec!["Forest", "Mountain", "Grizzly Bears"]
                );
                assert!(
                    !serde_json::to_string(&record.checkpoints[index].observations[1])
                        .unwrap()
                        .contains("Grizzly Bears")
                );
                changed = record.clone();
                changed.checkpoints[index].resolution_prompt = None;
                assert!(verify(&changed, &defs).is_err());
            }
        }
    }
}

#[cfg(test)]
mod cutter_tests {
    use super::*;
    #[test]
    fn flurry_prowess_attachment_and_token_lifecycle_replay() {
        let defs = mtg_cards::turn_scenario_definitions();
        for json in [
            include_str!("../../../fixtures/cutter/cutterAttach.json"),
            include_str!("../../../fixtures/cutter/cutterDecline.json"),
            include_str!("../../../fixtures/cutter/cutterProwess.json"),
            include_str!("../../../fixtures/cutter/cutterBounceToken.json"),
            include_str!("../../../fixtures/cutter/cutterEquip.json"),
            include_str!("../../../fixtures/cutter/cutterStifled.json"),
        ] {
            let case: Case = serde_json::from_str(json).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            assert_eq!(record.schema, SCHEMA_VERSION);
            let mut changed = record.clone();
            changed.checkpoints[6].observations[0]
                .turn
                .as_mut()
                .unwrap()
                .spells_cast[0] = 1;
            assert!(verify(&changed, &defs).is_err());
            if case.name != "cutterStifled" {
                let Some(ResolutionPrompt::Attach {
                    actor,
                    equipment,
                    creature,
                }) = &record.checkpoints[8].resolution_prompt
                else {
                    panic!()
                };
                assert_eq!(*actor, Player::One);
                assert_eq!(*equipment, mtg_core::ObjectId(1));
                let token = record.checkpoints[8].observations[0]
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == *creature)
                    .unwrap();
                assert!(token.token);
                changed = record.clone();
                changed.checkpoints[8].resolution_prompt = None;
                assert!(verify(&changed, &defs).is_err());
                changed = record.clone();
                changed.checkpoints[8].observations[0]
                    .state
                    .public_objects
                    .iter_mut()
                    .find(|o| o.id == *creature)
                    .unwrap()
                    .token = false;
                assert!(verify(&changed, &defs).is_err());
            }
        }
    }
}

#[cfg(test)]
mod talent_tests {
    use super::*;
    #[test]
    fn class_levels_and_target_selection_are_bound_to_replay() {
        let defs = mtg_cards::turn_scenario_definitions();
        for input in [
            include_str!("../../../fixtures/talent/talentEntry.json"),
            include_str!("../../../fixtures/talent/talentEntryStifled.json"),
            include_str!("../../../fixtures/talent/talentReturn.json"),
            include_str!("../../../fixtures/talent/talentLevelStifled.json"),
            include_str!("../../../fixtures/talent/talentReturnStifled.json"),
            include_str!("../../../fixtures/talent/talentLevelThree.json"),
        ] {
            let case: Case = serde_json::from_str(input).unwrap();
            let record = execute(&case, &defs).unwrap();
            verify(&record, &defs).unwrap();
            assert_eq!(record.schema, SCHEMA_VERSION);
            let mut altered = record.clone();
            let last = altered.checkpoints.last_mut().unwrap();
            last.observations[0]
                .state
                .public_objects
                .iter_mut()
                .find(|o| o.card == "Stormchaser's Talent")
                .unwrap()
                .class_level = 99;
            assert!(verify(&altered, &defs).is_err());
            if case.name == "talentReturn" {
                let p = record.checkpoints[7]
                    .trigger_target_prompt
                    .as_ref()
                    .unwrap();
                assert_eq!(p.actor, Player::One);
                assert_eq!(p.targets.len(), 2);
                assert!(record.checkpoints[7].priority_prompt.is_none());
                let mut altered = record.clone();
                altered.checkpoints[7].trigger_target_prompt = None;
                assert!(verify(&altered, &defs).is_err());
                let mut altered = record.clone();
                altered.case.decisions[7].action = Action::ChooseTriggerTarget {
                    ability: p.ability.object,
                    target: Some(mtg_core::game::Target::Object(mtg_core::ObjectId(4))),
                };
                assert!(verify(&altered, &defs).is_err());
            }
        }
    }
}

#[cfg(test)]
mod streaming_verify_tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn streaming_hash_matches_to_vec_sha256() {
        let defs = mtg_cards::turn_scenario_definitions_ref();
        let expected = format!("{:x}", Sha256::digest(serde_json::to_vec(defs).unwrap()));
        assert_eq!(crate::hash(defs).unwrap(), expected);
        assert_eq!(defs.content_hash().unwrap(), expected);
        assert_eq!(engine_source_hash(), engine_source_hash_str());
    }

    #[test]
    fn streaming_verify_rejects_first_middle_final_missing_and_extra_checkpoints() {
        let defs = mtg_cards::turn_scenario_definitions_ref();
        let case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/cantrips/ponderExplicitShuffle.json"
        ))
        .unwrap();
        let recording = execute(&case, defs).unwrap();
        verify(&recording, defs).unwrap();
        assert!(recording.checkpoints.len() >= 5);

        let mid = recording.checkpoints.len() / 2;
        let last = recording.checkpoints.len() - 1;
        for index in [0, mid, last] {
            let mut tampered_hash = recording.clone();
            tampered_hash.checkpoints[index].state_hash = "0".repeat(64);
            assert_eq!(
                verify(&tampered_hash, defs).unwrap_err(),
                "rules recording mismatch",
                "state_hash at checkpoint {index}"
            );

            let mut tampered_obs = recording.clone();
            tampered_obs.checkpoints[index].observations[0].state.life[0] -= 1;
            assert_eq!(
                verify(&tampered_obs, defs).unwrap_err(),
                "rules recording mismatch",
                "observations at checkpoint {index}"
            );
        }

        let mut truncated = recording.clone();
        truncated.checkpoints.pop();
        assert_eq!(
            verify(&truncated, defs).unwrap_err(),
            "rules recording mismatch"
        );

        let mut empty = recording.clone();
        empty.checkpoints.clear();
        assert_eq!(verify(&empty, defs).unwrap_err(), "rules recording mismatch");

        let mut extra = recording.clone();
        extra
            .checkpoints
            .push(extra.checkpoints.last().unwrap().clone());
        assert_eq!(verify(&extra, defs).unwrap_err(), "rules recording mismatch");
    }
}
