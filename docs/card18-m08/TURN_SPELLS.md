# Registered Time Walk and Meditate with Mishra's Bauble

Time Walk ({1}{U}, sorcery) and Meditate ({2}{U}, instant) are registered
in the turn scenario catalogue. Both use the resolving spell's controller
for their turn effect. Time Walk adds an extra turn immediately after the
current turn. Meditate resolves four individual draw events, including each
draw's replacements, then schedules the controller's next turn to be
skipped. The latest extra turn runs first and a skip can consume that extra
turn. [Pinned rules (CR 121.2, 121.6b, 500.7, 608.2c and 614.10–614.10a)](../../data/rules/MagicCompRules-20261106.txt).

The existing [scheduling setups](../../fixtures/card18-m08/setup.json)
now cast both spells from the shared catalogue in both physical seat
orientations. The table uses One for Bauble's controller.

| Case | Registered play and Bauble outcome |
| --- | --- |
| Time Walk | One sacrifices Bauble and casts Time Walk in turn one's first main phase. One takes turn two as an extra turn and Bauble draws Mountain in that upkeep. Two takes the next regular turn. |
| Meditate | Two casts Meditate in One's end step and draws Forest, Mountain, Plains and Swamp in order. Two's next turn is skipped. Bauble draws Mountain in turn two's regular upkeep with One active. |

In both cases One draws Island in the ordinary draw step. The 20 checkpoints
per case and seat agree with retained pinned and corrected Forge and XMage
traces through turn four's first main phase. The comparison checks step,
active player, upkeep ordinal, extra-turn status, both hands and ordered
libraries, life, battlefield and tapped state, graveyards and stack. XMage
also exposes Bauble's pending status, which matches Rust. The CLI verifies
all four Rust recordings against a single registered definition set.
[Exact comparison](../../fixtures/card18-m08/printed-turns-comparison.json).

In the supplemental Rust checks, Meditate presents four separate replacement
choices before scheduling the skip. Accepting a replacement exiles that
draw's top card. The test accepts none, two, or all four of those choices.
Orcish Bowmasters triggers once per unreplaced draw. Its trigger ordering
prompt appears after Meditate finishes. The turn skip is scheduled even
when all four draws are replaced.
A Time Walk copy gives an extra turn to its nonactive controller. When the
original resolves and its controller then resolves Meditate, that controller
skips the newer extra turn, and the copy's extra turn is followed by the
deferred regular turn.

All 362 selected headless Rust tests passed, as did strict workspace Clippy.
The catalogue tests check the current 109-card registry and still verify the
original P02B bytes for the historical projection. The two failing catalogue
assertions reproduced on the Eon Hub base and are recorded in the receipt.

All ten regenerated Rust scheduling projections match their historical
bytes. The four current registered-spell recordings carry the new engine
and definition hashes. The original receipts and traces are retained.
[Pinned comparison](VALIDATION.md), [native corrections](CORRECTIONS.md),
[Eon Hub comparison](EON_HUB.md).

CARD18 remains a controlled slice. Printed Paradox Haze and the broader
CARD18 and M08 acceptance criteria remain open.
[Validation receipt](printed-turns-receipt.json).

## Reproduce

From the repository root, generate headless Rust traces and verify the
recordings with the runner:

```sh
mkdir -p artifacts
out=$(mktemp -d "$PWD/artifacts/card18-m08-printed-turns-XXXXXX")
mkdir "$out/rust"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
MTG_BAUBLE_SCHEDULE_EVIDENCE="$out/rust" CARGO_TARGET_DIR="$out/target" \
  flock "$lock" cargo test --locked --offline -j 1 -p mtg-runner \
  --test bauble_schedule -- --nocapture
python3 tools/card18-m08/compare.py --printed-turns docs/card18-m08/corrected-raw/forge \
  docs/card18-m08/corrected-raw/xmage "$out/rust" "$out/comparison.json" \
  --expected fixtures/card18-m08/printed-turns-comparison.json
for branch in extra-turn skipped-turn; do
  for seat in One Two; do
    "$out/target/debug/mtg-runner" rules-verify "$out/rust/$branch-$seat.replay.json"
  done
done
```

For comparison without a build, use `docs/card18-m08/raw/rust` and the
identical historical projections. The current strict recordings for
[Time Walk in One](printed-turns-raw/rust/extra-turn-One.replay.json.gz),
[Time Walk in Two](printed-turns-raw/rust/extra-turn-Two.replay.json.gz),
[Meditate with Bauble in One](printed-turns-raw/rust/skipped-turn-One.replay.json.gz),
and [Meditate with Bauble in Two](printed-turns-raw/rust/skipped-turn-Two.replay.json.gz)
can also be decompressed and verified by the built runner.
