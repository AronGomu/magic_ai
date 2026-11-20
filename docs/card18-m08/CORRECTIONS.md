# Mishra's Bauble native scheduling corrections

The R01 follow-up corrects both [pinned CARD18/M08 timing differences](VALIDATION.md)
in isolated reference archives. The original comparison, receipt and all 31
raw artifacts still identify the unpatched runs. Fresh unpatched builds
reproduced all eight sealed native traces byte-for-byte.

- **XMage.** Bauble's delayed ability records the turn number when native
  registration calls `init` after the look resolves. It copies that number
  with the ability and accepts `UPKEEP_STEP_PRE` only once a later turn has
  begun. The card-local subclass reuses the native one-shot trigger and draw
  effect. Callers of the shared next-upkeep helper include cards that ask for
  the next upkeep even within the same turn. [XMage patch](../../tools/card18-m08/xmage/next-turn-upkeep.patch).
- **Forge.** The card script uses `UpcomingTurn$ True`. The native cleanup
  callback registers a one-shot delayed trigger at the turn transition. This
  registration survives skipped upkeeps until the next matching phase. The
  pinned `NextTurn$ True` registered an ability that expired at the following
  transition. [Forge patch](../../tools/card18-m08/forge/next-turn-upkeep.patch).

## Exact before and after checkpoints

One controls Bauble. The draw stacks once with Mishra's Bauble as its source
and zero targets. Each correction follows the printed next-turn window and
the first upkeep that actually occurs (CR 500.9, 503.1a, 603.7a–b, 603.7e and
614.10a). [Pinned rules](../../data/rules/MagicCompRules-20261106.txt).

| Native fixture and checkpoint | Pinned trace | Corrected trace |
| --- | --- | --- |
| XMage with Paradox Haze, `turn_2_upkeep_2_begin` | Two active. Bauble is stacked and pending is false. | Two active. Stack empty and pending is true. |
| XMage with Paradox Haze, `turn_2_upkeep_2_end` | One has Mountain in hand and Island on top. | One's hand is empty and Mountain stays on top. |
| XMage with Paradox Haze, `turn_3_upkeep_1_begin` | Stack empty. | One active. Bauble is stacked and pending is false. |
| Forge with Eon Hub, `turn_2_draw` and `turn_2_main` | Two has zero upkeeps. Two draws Forest, then Disenchant puts Eon Hub and Disenchant into their owners' graveyards. | The same draw, removal and zero-upkeep checkpoints. |
| Forge with Eon Hub, `turn_3_upkeep_1_begin` | Stack empty. | One active. Bauble is stacked. |
| Both fixes, `turn_3_upkeep_1_end` and `turn_3_draw` | XMage drew Mountain early. Forge draws Mountain in the ordinary draw step and still has Island on top at `turn_4_main`. | One draws Mountain in upkeep, then Island in the draw step. One's ordered library is `[Forest, Plains, Swamp]` after the draw step. |

The corrected comparator rejects the pinned XMage trace at
`turn_2_upkeep_2_begin` and the pinned Forge trace at `turn_3_upkeep_1_begin`.
The patched engines agree at every recorded common checkpoint through turn
four, including turn order, upkeep ordinal, both hands and ordered libraries,
battlefield and tapped state, graveyards, life and stack. The other six
native scheduling traces are byte-identical to the pinned traces. Time Walk
still fires Bauble in One's extra-turn upkeep. Meditate still fires it in
One's next actual upkeep after Two's skipped turn.
[Corrected comparison](../../fixtures/card18-m08/corrected-comparison.json).

## Regression runs and scope

- Each patched native engine passed four scheduling cases, two joined
  Brainstorm/Ponder/Bauble cases and four direct Bauble cases. All 23 joined
  keep/shuffle checkpoints match the sealed expectations and both Rust seat
  orientations. The opponent look, empty library, Stifle on activation and
  Stifle on the delayed draw reproduce their original native projections.
  [Joined upkeep evidence](../card04-card22/VALIDATION.md#joined-brainstorm-ponder-and-bauble-through-upkeep).
- All 16 focused Rust tests passed, including the M08 scheduler, private
  library, Channeler/Bauble, and simultaneous Bauble draw regressions. The
  eight scheduling traces, recordings and serialized definitions and the
  four joined keep/shuffle traces and recordings match their previous hashes.
- Rust uses Borrowed Morning for the extra-upkeep case and Missed Morning
  for the skipped-upkeep case. Printed Paradox Haze's Aura attachment and
  recurring enchanted-player first-upkeep trigger, and printed Eon Hub's
  continuous skip of both players' upkeeps and removal by Disenchant, remain
  unsupported as complete Rust interactions. The Rust upkeep comparisons
  cover timing, Bauble stack entries and ordered libraries, ending at turn
  three for the Paradox Haze stand-in. Time Walk and Meditate use test-local
  definitions bound to the casting seat. CARD18 remains a controlled slice.

All builds used the common Git serial build lock. Native runs extracted the
same pinned archives into fresh directories and used per-run Java homes and
offline Maven cache copies. The post-run checks covered every archived
regular file and verified the applied Bauble file and test adapters against
their pre-build hashes. Test processes ran with desktop sockets unset and
AWT headless. The harnesses used scripted in-process decisions, with no
desktop workspace or host input. The first corrected Forge build passed
all ten tests, but the runner exited during report collection because TestNG
wrote per-class XML under `junitreports`. The fresh rerun collected those
reports. [Correction receipt](corrected-receipt.json).

## Reproduce

From the repository root, use the same [reference dependencies](VALIDATION.md#reproduce)
as the pinned run. The default runner and comparator commands still select
the pinned variants. The original harness source hashes are available at
`b4725fed`.

```sh
mkdir -p artifacts
out=$(mktemp -d "$PWD/artifacts/card18-m08-corrected-XXXXXX")
tools/card18-m08/run-native.sh --corrected "$out/native" forge xmage
mkdir "$out/rust" "$out/rust-ordinary"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
MTG_BAUBLE_SCHEDULE_EVIDENCE="$out/rust" MTG_PRIVATE_LIBRARY_UPKEEP="$out/rust-ordinary" \
  CARGO_TARGET_DIR="$out/target" flock "$lock" cargo test --locked --offline -j 1 \
  -p mtg-runner -p mtg-cards --test bauble_schedule --test m08_turn_schedule \
  --test private_library --test channeler_bauble --test bauble -- --nocapture
python3 tools/card18-m08/compare.py --corrected "$out/native/forge/traces" \
  "$out/native/xmage/traces" "$out/rust" "$out/comparison.json" \
  --expected fixtures/card18-m08/corrected-comparison.json
python3 tools/card04-card22/compare-bauble-upkeep.py "$out/native" \
  "$out/rust-ordinary" "$out/ordinary-comparison"
```

To compare the captured scheduling traces without building, pass
`docs/card18-m08/corrected-raw/forge`, `docs/card18-m08/corrected-raw/xmage`
and `docs/card18-m08/raw/rust` as the three trace directories. Substitute one
engine's `raw` directory for its `corrected-raw` directory to reproduce its
specific checkpoint failure under `--corrected`.
