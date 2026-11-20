# Mishra's Bauble across extra and skipped turns and upkeeps

The pristine runs below are the baseline for the [repo-local native
corrections and regression results](CORRECTIONS.md) and the [printed Eon Hub
comparison in Rust](EON_HUB.md). The [registered Time Walk and Meditate
comparison](TURN_SPELLS.md) exercises the printed turn spells in both Rust seats.

The [four setups](../../fixtures/card18-m08/setup.json) start with the actual
Mishra's Bauble on the battlefield and an ordered library in each seat. The
caster sacrifices Bauble, targets their own library, and privately sees
Mountain. The activation and look change neither player's hand nor library.
The traces follow play through turn four's first main phase. One is the
Bauble caster and Two is the opponent in the comparison.

| Scheduling case | Pinned XMage | Pinned Forge | Rust, both seat orientations |
| --- | --- | --- | --- |
| **Paradox Haze** adds a second upkeep to turn two. One uses Bauble in Two's first upkeep after Haze's trigger resolves. | Draws Mountain in turn two's second upkeep | Draws Mountain in turn three's first upkeep | Draws Mountain in turn three's first upkeep |
| **Eon Hub** skips both players' upkeeps until Two destroys it with **Disenchant** in turn two's main phase. | Draws Mountain in turn three's first upkeep | No Bauble trigger through turn four | Draws Mountain in turn three's first upkeep |
| **Time Walk** gives One an extra turn after One uses Bauble in turn one's main phase. | Draws Mountain in turn two's extra-turn upkeep | Same | Same |
| **Meditate** draws Two four cards in turn one's end step and skips Two's next turn. One has already used Bauble. | Draws Mountain in turn two's regular upkeep with One active | Same | Same |

Time Walk and Meditate agree at every common checkpoint, including the active
player, extra-turn flag, upkeep ordinal, lands and tapped state, both hands,
ordered libraries, graveyards, and stack. Each firing puts one untargeted
trigger controlled by One on the stack with Bauble as its source. Resolving it
moves Mountain from One's library into One's hand before the ordinary draw
step. In the two turn cases, One draws Island in that separate draw step.
[Exact comparisons](../../fixtures/card18-m08/comparison.json).

## Retained native differences

- **Extra upkeep.** XMage's turn-two second upkeep begins with Bauble on the
  stack. Its resolution removes Mountain from One's library while Two is
  still active. Forge and Rust have an empty stack and leave Mountain on top
  at the same checkpoint. They stack the trigger when One's turn-three
  upkeep starts. All three engines have the same hands and libraries after
  One's turn-three ordinary draw. The pinned XMage
  `AtTheBeginOfNextUpkeepDelayedTriggeredAbility` checks `UPKEEP_STEP_PRE`
  without imposing a later-turn condition.
  [XMage trace](raw/xmage/extra-upkeep.json.gz).
- **Skipped upkeep.** Turn two proceeds directly to Two's ordinary draw step
  with Eon Hub still in play. Two draws Forest, then destroys Eon Hub in the
  main phase. XMage and Rust carry the pending trigger to turn three. They
  draw Mountain in upkeep and Island in the draw step. Forge has an empty
  turn-three upkeep stack and draws Mountain in the draw step. Forge still
  has Island on top of One's library at turn four's main phase. Its Bauble
  script sets `NextTurn$ True`, which uses the cleanup callback to register
  a turn-scoped delayed trigger. Forge clears those triggers on the next turn
  transition.
  [Forge trace](raw/forge/skipped-upkeep.json.gz).

The printed timing and the pinned rules give a later turn as the eligible
window. Adding an upkeep leaves the turn intact. Skipped steps and turns
proceed as though absent, and effects scheduled for the next occurrence wait
for an occurrence that actually happens (CR 500.7, 500.9, 500.11, 503.1a,
603.7a–b, 603.7e and 614.10–614.10a).
[Pinned rules](../../data/rules/MagicCompRules-20261106.txt).

## Scope and replay

XMage runs the native priority loop with scripted casts and a private-look
observer. Forge pays and casts the printed cards, drives the native phase
hooks in its AI harness, and resolves the native stack entries. The Forge
harness advances phases directly and supplies controller responses. Its trace
records actual triggers on the stack and the resulting draws. XMage and Rust
also expose whether the delayed draw is pending.

The original Rust traces use the registered Bauble and test-local spell
definitions. Time Walk and Meditate use their printed mana costs and spell
timing. The fixture binds their player instructions to the scripted caster,
and Meditate performs all four draws. Borrowed Morning adds one upkeep in
Two's current upkeep, and Missed Morning skips Two's next upkeep. The
extra-upkeep Rust comparison ends at turn three. The upkeep comparisons
with Rust use timing, Bauble stack entries and both ordered libraries. The
full native card zones and the Rust fixture cards are visible in the raw
traces.

All eight Rust recordings verified from serialized definitions and recording
bytes. Both permitted views agreed with live play at all checkpoints. The
private look prompt was available to the caster, and the other seat's request
returned a priority error. Changing the pending trigger's creation turn in a
serialized view caused strict replay verification to fail. All eight
recordings and their trace projections reproduced byte-for-byte. The two
existing M08 tests, three private-library tests, and the registered
Channeler/Bauble regression passed, along with formatting and strict Clippy
for the new test. The four ordinary keep/shuffle replays
and their traces regenerated at their sealed SHA-256 values.
[Ordinary upkeep comparison](../card04-card22/VALIDATION.md#joined-brainstorm-ponder-and-bauble-through-upkeep).

Four authored tests passed per native engine on the pinned source archives.
Repeat native traces were byte-identical, and the archived sources passed
post-run integrity checks. Each run
used a separate offline Maven cache and Java home. Build and test processes
ran under the common Git build lock with desktop sockets unset and AWT
headless. Forge and XMage tests used no desktop workspace or global input.
The [receipt](receipt.json) binds source, Oracle, rules, outputs and failed
harness attempts. The timing differences, broader scheduling interactions
and CARD18 qualification remain open for review.

## Reproduce

From the repository root, point the harnesses at a fresh directory. The native
runner reads the pins from `data/reference-engines.json` and uses the Git
common repository's sibling `.tmp` with its reference clones, Maven 3.9.11
and offline Maven cache.

```sh
mkdir -p artifacts
out=$(mktemp -d "$PWD/artifacts/card18-m08-XXXXXX")
tools/card18-m08/run-native.sh "$out/native" forge xmage
mkdir "$out/rust"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
MTG_BAUBLE_SCHEDULE_EVIDENCE="$out/rust" CARGO_TARGET_DIR="$out/target" \
  flock "$lock" cargo test --locked --offline -j 1 -p mtg-runner \
  --test bauble_schedule --test m08_turn_schedule --test private_library --test channeler_bauble \
  -- --nocapture
python tools/card18-m08/compare.py "$out/native/forge/traces" "$out/native/xmage/traces" \
  "$out/rust" "$out/comparison.json" --expected fixtures/card18-m08/comparison.json
```

The same comparison accepts the checked-in compressed trace directories
`docs/card18-m08/raw/{forge,xmage,rust}` for review without recompilation.
