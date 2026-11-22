# Kaito, Bane of Nightmares validation

Kaito is registered as a legendary blue and black planeswalker with mana cost
`{2}{U}{B}` and four starting loyalty counters. During its controller's turn,
positive loyalty makes it a 3/4 Ninja creature with hexproof. The layer tests
check that the planeswalker type and Kaito subtype return on the other turn.
Loyalty abilities remain available at sorcery timing while Kaito is a creature.
Damage marks the creature on its controller's turn and reduces loyalty when a
planeswalker is attacked on the other turn.
[Frozen C03 owner](../../../../tickets/parallel-implementation/selected/card-fa43077b-5d8b-4fb1-8dda-2a9185e6715e.md) ·
[Identity and rule pins](identity-a01.json) ·
[Definition](../../../../crates/mtg-cards/src/kaito_family.rs) ·
[Duskmourn release notes](https://magic.wizards.com/en/news/feature/duskmourn-house-of-horror-release-notes)

Ninjutsu uses an ordinary hand-source choice, an unblocked attacker return
cost and a `{1}{U}{B}` payment. The original activation reveals only its
source while that specific hand identity remains in hand and the ability is
on the stack. Entry creates a fresh identity. It enters tapped and inherits
the returned attacker's destination when it can still be attacked. The
entry path runs the normal replacements and observers. It adds an attacker
without generating a declare-attackers event.
[Ninjutsu engine](../../../../crates/mtg-core/src/game/ninjutsu.rs) ·
[Combat and entry rules](../../../../data/rules/MagicCompRules-20261106.txt)

The +1 adds a command-zone emblem with a continuous +1/+1 bonus for the
controller's Ninjas. Emblems stack and affect a recast Kaito after the original
permanent leaves. The 0 offers an actor-only surveil before reading life-loss
history. Life payment counts and later life gain does not erase the event.
The bot preserves the final library card when the draw is due. The −2 takes
a creature target, taps it, and adds two stun counters even if already
tapped. After the last loyalty counters are paid, the pending ability still
resolves. Two untap attempts consume the counters before the permanent can
untap on the third.
[Paired Session cases](../../../../crates/mtg-runner/src/session/kaito_tests.rs)

## Pinned native comparisons

All 28 comparisons across seven windows, two seats and two reference engines
matched Rust at four intermediate checkpoints. The native adapters use printed
cards and engine costs, targets, stack, layers and combat. Forge prepares phases
through its test harness. XMage runs production turn and priority transitions.
[Fixture](../../../../fixtures/kaito/windows.json) ·
[Comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json)

| Window | Observed result |
| --- | --- |
| Ninjutsu at blockers | Grizzly Bears returns to hand as a cost. Kaito enters tapped and deals three damage to the defending player. |
| Ninjutsu against a planeswalker | Kaito inherits the declared planeswalker destination and removes its three loyalty counters. |
| Late ninjutsu | The original attacker deals two damage first. Kaito enters tapped and attacking during damage-step priority. |
| +1 | Loyalty rises to five and the new emblem makes animated Kaito 4/5. |
| 0 after life loss | Swamp goes to the graveyard. The remaining top card, Island, is drawn. |
| 0 without life loss | Swamp goes to the graveyard and Island stays on top. |
| −2 | Grizzly Bears gets two stun counters. Its first untap attempt consumes one. |

The pinned source census found zero tests naming the exact Kaito card.
Forge's `ninjutsuIsATrickForAfterTheBlocks` passed unchanged and classifies
Ninja of the Deep Hours as a combat trick. Rust separately checks that Kaito
cannot announce ninjutsu at main-phase or pre-blocker priority. XMage's
`NinjutsuTest.testMultipleUsage` and `FirstStrikeTest.ninjutsuTwice` passed
unchanged. Rust exercises repeated activation, a fresh hand identity, and
entry between first strike and regular damage with Kaito. The upstream
creatures and their separate creature, token and entry triggers belong to
those original tests. `TributeTest.testPharagaxGiant` and the three Fallen
Shinobi cases in `PlayFromNonHandZoneTest` start their Ninja on the battlefield
and exercise other printed abilities.
[Original census and logs](raw.tar.gz)

## Replay and roster

Ordinary Session decisions verified 32 recordings with 918 checkpoints and
both permitted observations. The run checks stale actions and queries, wrong
actors, underpayment, blocked attackers, counters on the stack, a departed
combat destination, replacement of uncast creature entry, private surveil and
the public hand reveal. A repeat run produced identical bytes for all 32
recordings and 14 comparison files. The runner CLI verified 26 recordings
against the compiled catalogue. The other six recordings used scenario-specific
definitions and were verified in Session tests. The desktop CLI matched 12
perspectives covering the pooled ninjutsu prompt, the hand reveal and the
private surveil. Both readers rejected tampered payment, attacker candidates
and the second seat's reveal. The paired desktop form checks the attacker
choice and funded announcement with an in-memory egui surface and
application-local AccessKit input.
[Replay and reader logs](raw.tar.gz)

Each build used Git's common `magic-ai-serial-build.lock`. The JVMs and Rust
processes ran with host display and session-bus variables unset and private
XDG directories. The workspace library suite passed 639 tests with eight
ignored. The card and replay suites passed 258 tests, and the historical
runner cases passed 15. The headless desktop replay suite passed 11 tests
and the in-memory form suite passed 45. Formatting and all-target,
all-feature Clippy passed. The S02 freeze, 846 generated C03 files and
94 historical source pins verified. All 23 coverage checks passed.
[Validation receipt](receipt.json) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

At `c93762ec`, Kaito raises the compiled frozen-playable count from 124 to
125 of 745 identities. It accounts for 398 copies across 221 variants, with
340 in main decks and 58 in sideboards. The number of definition-complete
variants stays at 129 of 1,595. Dimir Tempo variant
`7e2cdaee448a1df442f485214a78c3b38059668e196f86a7d89590fe777e76ba` contains
two Kaito and four Nethergoyf in its main deck. These are the final two
definition gaps at that base. The isolated compiled catalogues differ only
by their respective new entries. Their union produces a projected total of
130 definition-complete variants.
[Catalogue audit](identity-a01.json) ·
[Dimir Tempo owner](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[Nethergoyf owner](../../../../tickets/parallel-implementation/selected/card-040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9.md)

## Remaining acceptance

Independent whole-card and combined integration review, manual live desktop
acceptance, production admission, and full A01 match, sideboard, worker-count
and resume qualification remain open. The engine and evidence exercise ordinary
two-player ninjutsu from hand. Commander ninjutsu and multiplayer timing and
opponent counts are outside the supported game model. Kaito-specific native
comparisons for battle destinations, copied activations and interactive
replacement ordering remain open.
[A01 owner](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

Read-only merge previews against `8dac6276` and Nethergoyf's `e22a3506`
both require reconciliation of the live definition count and membership hash
in the coverage index test. The receipts are pinned to the isolated Kaito
implementation.
[Merge previews](raw.tar.gz) · [Live coverage guard](../../../../tools/test_coverage_index.py)

## Reproduce

Run the commands from the validated Rust checkout. The receipt identifies
the tested commits, logs, and artifacts. The native runner uses disposable
archives of the pinned reference clones and offline Maven copies.

```bash
run=$(mktemp -d /var/tmp/kaito.XXXXXX)
tar -xf docs/coverage/c03/kaito/raw.tar.gz -C "$run" checks.sh cli/verify.py
bash "$run/checks.sh" "$run"
tools/kaito/run-native.sh forge "$run/forge"
tools/kaito/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/kaito/windows.json \
  "$run/projections" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/kaito/audit.py "$run/catalogue.json" "$run/identity-a01.json"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
  -u DBUS_SESSION_BUS_ADDRESS -u SWAYSOCK -u HYPRLAND_INSTANCE_SIGNATURE \
  XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config" \
  XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data" TMPDIR="$run/tmp" \
  python3 "$run/cli/verify.py" "$run" target/debug "$run/recordings"
```
