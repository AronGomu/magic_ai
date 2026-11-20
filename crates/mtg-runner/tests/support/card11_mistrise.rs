use mtg_core::{
    Player, Zone,
    game::{Progress, Step},
};
use mtg_replay::rules::{Recording, Source};

pub const REVISION: &str = "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8";
pub const FILE: &str =
    "Mage.Tests/src/test/java/org/mage/test/cards/single/tdm/MistriseVillageTest.java";
pub const NARSET: &str = "Narset, Parter of Veils";
pub const SPELLBOMB: &str = "Aether Spellbomb";
pub const NEGATION: &str = "Force of Negation";
pub const STOCK_UP: &str = "Stock Up";
pub const COUNTERSPELL: &str = "Counterspell";
pub const BEAR: &str = "Bear Cub";
pub const SECOND_BEAR: &str = "Balduvian Bears";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Original {
    Counter,
    AfterCasting,
    Multiple,
    NonConsecutive,
    MultipleSpells,
}

impl Original {
    pub fn method(self) -> &'static str {
        match self {
            Self::Counter => "testCounter",
            Self::AfterCasting => "testCastCounterAfterCastingSpell",
            Self::Multiple => "testMultipleMistrise",
            Self::NonConsecutive => "testMultipleMistriseNotConsecutive",
            Self::MultipleSpells => "testCastingMultipleSpells",
        }
    }

    pub fn source(self) -> Source {
        Source {
            engine: "XMage".into(),
            revision: REVISION.into(),
            file: FILE.into(),
            method: self.method().into(),
            license: "MIT".into(),
        }
    }

    pub fn end_turn(self) -> u32 {
        match self {
            Self::Multiple | Self::MultipleSpells => 2,
            _ => 1,
        }
    }
}

pub fn verify_assertions(recording: &Recording) -> Result<(), String> {
    use Zone::{Battlefield, Exile, Graveyard};
    let original = [
        Original::Counter,
        Original::AfterCasting,
        Original::Multiple,
        Original::NonConsecutive,
        Original::MultipleSpells,
    ]
    .into_iter()
    .find(|original| recording.case.source == original.source())
    .ok_or("expected a pinned Mistrise Village original")?;
    let seat_a = recording.case.setup.as_ref().ok_or("no setup")?.active;
    let seat_b = seat_a.opponent();
    let expect: &[(&str, Player, Zone, usize)] = match original {
        Original::Counter => &[
            (BEAR, seat_a, Battlefield, 1),
            (SECOND_BEAR, seat_a, Graveyard, 1),
            (COUNTERSPELL, seat_b, Graveyard, 2),
        ],
        Original::AfterCasting => &[
            (NARSET, seat_a, Battlefield, 1),
            (SPELLBOMB, seat_a, Battlefield, 1),
            (NEGATION, seat_b, Graveyard, 1),
            (STOCK_UP, seat_a, Exile, 1),
        ],
        Original::Multiple | Original::MultipleSpells => &[
            (NARSET, seat_a, Battlefield, 1),
            (NEGATION, seat_b, Graveyard, 2),
            (SPELLBOMB, seat_a, Exile, 1),
        ],
        Original::NonConsecutive => &[
            (NARSET, seat_a, Battlefield, 1),
            (NEGATION, seat_b, Graveyard, 2),
            (SPELLBOMB, seat_a, Battlefield, 1),
        ],
    };
    let checkpoint = recording.checkpoints.last().ok_or("no checkpoints")?;
    for view in &checkpoint.observations {
        let turn = view.turn.as_ref().ok_or("no turn")?;
        if turn.number != original.end_turn()
            || turn.step != Step::End
            || turn.active != if turn.number == 1 { seat_a } else { seat_b }
            || view.progress != Progress::Active
            || !view.stack.is_empty()
        {
            return Err("original stop checkpoint differs".into());
        }
        for &(card, owner, zone, count) in expect {
            let actual = view
                .state
                .public_objects
                .iter()
                .filter(|object| {
                    object.card == card
                        && object.zone == zone
                        && object.owner == owner
                        && (zone != Battlefield || object.controller == owner)
                })
                .count();
            if actual != count {
                return Err(format!(
                    "{}: {owner:?} has {actual} {card} in {zone:?}, expected {count}",
                    original.method()
                ));
            }
        }
    }
    Ok(())
}
