//! Keep the protocol inventory exhaustive even when the GUI is not built.
//! The anonymous functions are type-checked but never run or linked.
use mtg_runner::session::{Prompt, Query, Response};

macro_rules! contracts {
    ($check:ident, $ty:ident, $($route:literal => [$($variant:ident),+ $(,)?]),+ $(,)?) => {
        #[deny(unreachable_patterns)]
        const _: fn(&$ty) -> &'static str = |value| match value {
            $($($ty::$variant { .. } => $route,)+)+
        };

        #[test]
        fn $check() {
            let expected = [$($(concat!(stringify!($ty), "::", stringify!($variant), " | ", $route),)+)+];
            let rows = include_str!("../../../docs/UI01.md").lines()
                .filter_map(|line| line.strip_prefix("| "))
                .filter(|row| row.starts_with(concat!(stringify!($ty), "::")))
                .collect::<Vec<_>>();
            assert_eq!(rows.len(), expected.len(), "stale or duplicate UI01 rows");
            for entry in expected {
                assert!(rows.iter().any(|row| row.strip_prefix(entry)
                    .is_some_and(|tail| tail.starts_with(" | ") && !tail.trim_matches([' ', '|']).is_empty())),
                    "missing UI01 screen contract for {entry}");
            }
        }
    };
}

contracts!(prompts, Prompt,
    "Match" => [Match],
    "Game" => [Replacement, Legend, Opening, TriggerTarget, Triggers, SiegeCast,
               Resolution, Turn, Priority],
    "Staged" => [Modal, ModeCast, TieredCast, SplitCast, DividedDamage, ClassLevel,
                 Equip, Fortify, ArtifactActivation, ArtifactReturn, Crew,
                 SacrificeActivation, ChannelActivation, Ninjutsu, TapActivation,
                 Activation, Mana, TargetedCast, CreatureCast, SpellCast],
    "Funding" => [ManaPayment],
);

contracts!(queries, Query,
    "Refresh" => [SiegeCast],
    "Source" => [Modal, TieredCast, SplitCast, DividedDamage, ClassLevel, Equip, Fortify,
                 ArtifactActivation, ArtifactReturn, Crew, SacrificeActivation,
                 ChannelActivation, Ninjutsu, TapActivation, Activation, Mana,
                 TargetedCast, CreatureCast, SpellCast],
    "Mode" => [ModeCast],
    "Preview" => [ManaPayment],
);

contracts!(responses, Response, "Between games" => [Match], "In game" => [Game]);
