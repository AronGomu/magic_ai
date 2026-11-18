# F01 seat Two funding and Quietglass candidate

At `7a44d9d5`, the original F01 fixture completes for seeds 2–10 with zero
creature casts for seat Two. The [receipt](quietglass-preflight-receipt.json)
counts actions inside staged payments as well as direct casts. Across the nine
games, seat Two produces zero green mana and neither seat makes a nonempty
block declaration.

## Where selection changes

Commit `cbfbf801` routed the Generalist through staged funding. The
[staged search](../../crates/mtg-runner/src/funding.rs) only plans tap abilities
that deal zero damage. The original decks use Sundial Terrace for all mana
and each activation deals one damage to its controller. The
[standalone fallback](../../crates/mtg-policy/src/controlled.rs) excludes
creatures assigned to staged funding from its list of pending costs. Seat Two's
Tallroot Surveyor and Spindle Kite each need one green and one generic mana.
Kiln Draft still supplies a red cost to the fallback, which can float red for
that instant. On seed 2 the only seat Two cast is Kiln Draft at decision 113.
The green-only variant retained the damage and still had no eligible staged
source. On seed 2 its standalone green taps also failed to fund a creature.

In the seed-2 recording, decisions 0–4 agree with the retained trace. At
decision 5, seat One has a Ridgeglass Runner in hand and an untapped Terrace.
The retained decision and the current legacy-control route both tap for red.
The staged Generalist passes with an empty pool. At decision 23 of the current
game, the legacy-control route selects green for seat Two and the staged
Generalist taps for red. Both choices were reproduced from the same state at
each checkpoint.

At decision 171, seat Two has an empty pool, four untapped Terraces, and
Tallroot Surveyor in the staged creature menu. The Generalist passes. A
private payment projection with the same definitions produces one green and
one red. Submitting that exact staged cast through `Game::act` puts the
Surveyor on the stack and reduces seat Two's life from 9 to 7. This establishes
that the engine can fund the creature in the rejected state. The restriction
matches the documented [M07 Generalist funding policy](../m07/STAGED_MANA_PAYMENT.md),
so the continuation leaves engine and policy behavior intact.

## Untimed interaction preflight

[Quietglass](../../fixtures/performance/f01-candidate-quietglass/game.json) keeps
the ordered deck compositions, red/green mana choices, starting seat, seed 2
and budgets. Both decks use the project-authored Quietglass Terrace, which taps
for one mana without dealing damage. The candidate uses its own name and input
hashes.

Run from the checkout root using the shared serial BUILD lock:

```sh
shared=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$shared/magic-ai-serial-build.lock"
target="$(dirname "$shared")/target"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    flock -x "$lock" cargo build --locked --offline --release \
    --target-dir "$target" -p mtg-runner --example f01_preflight
flock -n "$lock" true
env -i LC_ALL=C TZ=UTC "$target/release/examples/f01_preflight" \
    fixtures/performance/f01-candidate-quietglass
```

The [preflight](../../crates/mtg-runner/examples/f01_preflight.rs) runs seeded
Generalist self-play, verifies the serialized replay, and reselects and
applies each decision in a fresh seeded game to record deterministic work. It
requires a winner, a creature cast by each seat, a cast targeting a creature
and a nonempty block. With the candidate, seat Two wins on turn 18. Seats One
and Two cast 8 and 7 creatures, make 2 and 1 creature-targeted casts, and
declare nonempty blocks 5 and 3 times, respectively. Two fresh processes
produce byte-identical preflight outputs. The original seed-2 input fails
the same gate.

The candidate preflight is Rust-only and collects no timing samples. F01
comparison eligibility remains open at the
[pinned native combat boundary](CROSS_ENGINE.md). The historical plans,
receipts, pilots and measured recordings retain their original identities.
