# Printed Eon Hub and Disenchant in Rust

Rust uses the existing [native skipped-upkeep setup](../../fixtures/card18-m08/setup.json)
and the registered Eon Hub, Disenchant and Mishra's Bauble definitions.
Eon Hub's live battlefield ability skips regular and additional upkeep steps
for both players before upkeep triggers are collected or priority is given.
An upkeep already in progress continues. If a continuous and a one-shot
skip apply to the same upkeep, the active player chooses which effect skips
it. Disenchant costs {1}{W} and uses current artifact or enchantment types at
announcement and resolution. Destruction uses the shared permanent zone
change rules. [Pinned rules, CR 500.11, 611.3, 614.10 and 616.1](../../data/rules/MagicCompRules-20261106.txt).

| Checkpoint | Corrected Forge, corrected XMage, and Rust in both seat orientations |
| --- | --- |
| Turn one, first main | Eon Hub skips One's upkeep. One sacrifices Bauble and privately sees Mountain. The look leaves both ordered libraries and hands as they were. |
| Turn two, draw | Eon Hub skips Two's upkeep. Two draws Forest and Bauble's draw is still pending. |
| Turn two, first main | Two taps Island and Plains and casts Disenchant targeting Eon Hub. Both cards move to their owners' graveyards, and Bauble's draw stays pending. |
| Turn three, first upkeep | One's upkeep begins and the untargeted Bauble draw stacks once under One's control. It draws Mountain. |
| Turn three, draw | One draws Island. One's ordered library is `[Forest, Plains, Swamp]`. |
| Turn four, first main | Two's upkeep and draw step have occurred, with no second Bauble trigger. |

All 16 checkpoints through turn four's first main agree on step, active
player, upkeep ordinal, life, stack, both hands and libraries, battlefield
including tapped state, and graveyards. XMage also reports Bauble's pending
status, which agrees with Rust at every checkpoint. Both Rust recordings
verify every checkpoint and both permitted views from 60 public decisions
each. The private look prompt is available to the activating player and
the other seat gets a priority error. Altering the recorded delayed
trigger's turn fails replay verification. [Exact comparison](../../fixtures/card18-m08/eon-hub-comparison.json).

This follow-up uses the retained corrected native traces and verifies their
receipt hashes. The original pinned comparison, corrected comparison and
receipts retain the Missed Morning evidence for historical reproduction.
Strict replay binds recordings to the source and definitions from their
recording revision. Printed Paradox Haze remains open and CARD18 remains a
controlled slice. [Validation receipt](eon-hub-receipt.json).

## Reproduce

From the repository root, regenerate the Rust traces and recordings with the
serial build lock. The tests use in-process game actions with desktop
session sockets unset.

```sh
mkdir -p artifacts
out=$(mktemp -d "$PWD/artifacts/card18-m08-eon-hub-XXXXXX")
mkdir "$out/rust"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
MTG_BAUBLE_SCHEDULE_EVIDENCE="$out/rust" CARGO_TARGET_DIR="$out/target" \
  flock "$lock" cargo test --locked --offline -j 1 -p mtg-runner \
  --test bauble_schedule printed_eon_hub_and_disenchant -- --nocapture
python3 tools/card18-m08/compare.py --eon-hub docs/card18-m08/corrected-raw/forge \
  docs/card18-m08/corrected-raw/xmage "$out/rust" "$out/comparison.json" \
  --expected fixtures/card18-m08/eon-hub-comparison.json
```

Substitute `docs/card18-m08/eon-hub-raw/rust` for `$out/rust` to compare the
captured traces. The same directory contains the strict Rust recordings for
[Bauble in seat One](eon-hub-raw/rust/eon-hub-One.replay.json.gz) and
[Bauble in seat Two](eon-hub-raw/rust/eon-hub-Two.replay.json.gz).
