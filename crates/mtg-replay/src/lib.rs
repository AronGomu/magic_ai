//! Versioned deterministic scenario recordings, not yet full game recordings.
pub mod rules;

use mtg_core::{ObjectId, Player, State, Zone};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA: u32 = 2;
pub const ENGINE: &str = "zone-scenario-v3";
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Insert {
        card: String,
        owner: Player,
        zone: Zone,
    },
    Move {
        object: ObjectId,
        zone: Zone,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "assertion", rename_all = "snake_case", deny_unknown_fields)]
pub enum Assertion {
    ZoneCount {
        owner: Player,
        zone: Zone,
        count: usize,
    },
    ObjectAbsent {
        object: ObjectId,
    },
    ObjectInZone {
        object: ObjectId,
        zone: Zone,
    },
    VisibleHand {
        actor: Player,
        cards: Vec<String>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// Zero is initial state; N is after N actions.
    pub checkpoint: usize,
    pub expected: Assertion,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub schema: u32,
    pub name: String,
    pub actions: Vec<Action>,
    pub checks: Vec<Check>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recording {
    pub schema: u32,
    pub engine: String,
    pub scenario: Scenario,
    pub checkpoints: Vec<String>,
}
struct Sha256Writer {
    hasher: Sha256,
    buf: [u8; 4096],
    len: usize,
}
impl Sha256Writer {
    fn new() -> Self {
        Self {
            hasher: Sha256::new(),
            buf: [0; 4096],
            len: 0,
        }
    }
    #[inline]
    fn push(&mut self, data: &[u8]) {
        if data.len() <= self.buf.len() - self.len {
            self.buf[self.len..self.len + data.len()].copy_from_slice(data);
            self.len += data.len();
        } else {
            self.push_cold(data);
        }
    }
    #[cold]
    #[inline(never)]
    fn push_cold(&mut self, data: &[u8]) {
        if self.len > 0 {
            self.hasher.update(&self.buf[..self.len]);
            self.len = 0;
        }
        if data.len() >= self.buf.len() {
            self.hasher.update(data);
        } else {
            self.buf[..data.len()].copy_from_slice(data);
            self.len = data.len();
        }
    }
    fn finalize(mut self) -> String {
        if self.len > 0 {
            self.hasher.update(&self.buf[..self.len]);
            self.len = 0;
        }
        format!("{:x}", self.hasher.finalize())
    }
}
impl std::io::Write for Sha256Writer {
    #[inline]
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.push(data);
        Ok(data.len())
    }
    #[inline]
    fn write_all(&mut self, data: &[u8]) -> std::io::Result<()> {
        self.push(data);
        Ok(())
    }
    #[inline]
    fn flush(&mut self) -> std::io::Result<()> {
        if self.len > 0 {
            self.hasher.update(&self.buf[..self.len]);
            self.len = 0;
        }
        Ok(())
    }
}

pub fn hash<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let mut writer = Sha256Writer::new();
    serde_json::to_writer(&mut writer, value)?;
    Ok(writer.finalize())
}
pub fn execute(scenario: &Scenario) -> Result<Recording, String> {
    if scenario.schema != SCHEMA {
        return Err("unsupported scenario schema".into());
    }
    if scenario
        .checks
        .iter()
        .any(|check| check.checkpoint > scenario.actions.len())
    {
        return Err("assertion checkpoint is outside scenario".into());
    }
    let mut state = State::default();
    check_assertions(scenario, 0, &state)?;
    let mut checkpoints = vec![hash(&state).map_err(|e| e.to_string())?];
    for (index, action) in scenario.actions.iter().enumerate() {
        apply(&mut state, action).map_err(|e| format!("action {index}: {e}"))?;
        check_assertions(scenario, index + 1, &state)?;
        checkpoints.push(hash(&state).map_err(|e| e.to_string())?);
    }
    Ok(Recording {
        schema: SCHEMA,
        engine: ENGINE.into(),
        scenario: scenario.clone(),
        checkpoints,
    })
}
fn check_assertions(scenario: &Scenario, checkpoint: usize, state: &State) -> Result<(), String> {
    for check in scenario
        .checks
        .iter()
        .filter(|check| check.checkpoint == checkpoint)
    {
        let passed = match &check.expected {
            Assertion::ZoneCount { owner, zone, count } => {
                state
                    .inspect()
                    .iter()
                    .filter(|object| object.owner == *owner && object.zone == *zone)
                    .count()
                    == *count
            }
            Assertion::ObjectAbsent { object } => {
                state.inspect().iter().all(|entry| entry.id != *object)
            }
            Assertion::ObjectInZone { object, zone } => state
                .inspect()
                .iter()
                .any(|entry| entry.id == *object && entry.zone == *zone),
            Assertion::VisibleHand { actor, cards } => {
                let mut actual: Vec<String> = state
                    .observe(*actor)
                    .own_hand
                    .into_iter()
                    .map(|object| object.card)
                    .collect();
                let mut expected = cards.clone();
                actual.sort();
                expected.sort();
                actual == expected
            }
        };
        if !passed {
            return Err(format!(
                "assertion failed at checkpoint {checkpoint}: {:?}",
                check.expected
            ));
        }
    }
    Ok(())
}
fn apply(state: &mut State, action: &Action) -> Result<(), String> {
    match action {
        Action::Insert { card, owner, zone } => state.insert(card.clone(), *owner, *zone),
        Action::Move { object, zone } => state.move_object(*object, *zone),
    }
    .map(|_| ())
    .map_err(|e| e.to_string())
}
pub fn verify(recording: &Recording) -> Result<(), String> {
    if recording.schema != SCHEMA || recording.engine != ENGINE {
        return Err("incompatible recording schema/engine".into());
    }
    let actual = execute(&recording.scenario)?;
    if actual != *recording {
        return Err("recording checkpoint mismatch".into());
    }
    Ok(())
}
/// Verify the entire recording before exposing any playback state.
pub fn playback(recording: &Recording) -> Result<Vec<State>, String> {
    verify(recording)?;
    let mut state = State::default();
    let mut states = vec![state.clone()];
    for action in &recording.scenario.actions {
        apply(&mut state, action)?;
        states.push(state.clone());
    }
    Ok(states)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_zone_recordings_from_before_departure_history() {
        let mut record = execute(&scenario()).unwrap();
        record.engine = "zone-scenario-v2".into();
        assert_eq!(
            verify(&record).unwrap_err(),
            "incompatible recording schema/engine"
        );
        assert!(playback(&record).is_err());
    }
    fn scenario() -> Scenario {
        Scenario {
            schema: SCHEMA,
            name: "zone identity".into(),
            checks: vec![Check {
                checkpoint: 2,
                expected: Assertion::ObjectAbsent {
                    object: ObjectId(1),
                },
            }],
            actions: vec![
                Action::Insert {
                    card: "Island".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
                Action::Move {
                    object: ObjectId(1),
                    zone: Zone::Battlefield,
                },
            ],
        }
    }
    #[test]
    fn replay_reexecutes() {
        let r = execute(&scenario()).unwrap();
        assert_eq!(execute(&scenario()).unwrap(), r);
        verify(&r).unwrap();
        assert_eq!(playback(&r).unwrap().len(), 3);
    }
    #[test]
    fn incorrect_assertion_fails_before_recording() {
        let mut input = scenario();
        input.checks.push(Check {
            checkpoint: 2,
            expected: Assertion::ZoneCount {
                owner: Player::One,
                zone: Zone::Hand,
                count: 1,
            },
        });
        assert!(
            execute(&input)
                .unwrap_err()
                .contains("assertion failed at checkpoint 2")
        );
    }
    #[test]
    fn unreachable_assertion_rejected() {
        let mut input = scenario();
        input.checks[0].checkpoint = 99;
        assert!(execute(&input).unwrap_err().contains("outside scenario"));
    }
    #[test]
    fn tampering_and_truncation_rejected() {
        let mut r = execute(&scenario()).unwrap();
        r.checkpoints.pop();
        assert!(verify(&r).is_err());
        let mut r = execute(&scenario()).unwrap();
        r.engine = "other".into();
        assert!(verify(&r).is_err());
    }
}
