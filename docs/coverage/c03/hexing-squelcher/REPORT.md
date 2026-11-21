# Hexing Squelcher validation

Hexing Squelcher supplies the final registry definition for one frozen Izzet
Delver variant with a single main-deck copy. The registry covers 108 of 745
selected identities after this change, up from 107 at `b8089c8f`. The count
of variants with complete main-deck and sideboard definitions rises from
118 to 119 of 1,595. The frozen roster includes Squelcher in 241 variants.
[Frozen card ticket](../../../../tickets/parallel-implementation/selected/card-96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b.md) ·
[Identity and roster audit](identity-a01.json)

## Printed abilities

The frozen identity `96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b` is a red 2/2
Goblin Sorcerer with mana cost `{1}{R}` and mana value 2. It uses ordinary
creature timing and a targetless announcement. The face has no modes,
additional casting costs, generated objects or deck-limit exception.

- **This spell can't be countered.** A counterspell can target it and pay
  its costs. The shared counter handler preserves Squelcher on the stack
  when the counterspell resolves.
- **Ward—Pay 2 life.** An opponent may legally target Squelcher. The
  opponent's spell or ability is subject to the Ward trigger. Its controller
  can pay 2 life as Ward resolves, including at exactly 2 life. The shared
  cost check rejects a payment at 1 life atomically.
- **Spells you control can't be countered.** The prohibition applies while
  Squelcher has the ability on the battlefield. The counter handler checks
  current control and ability availability at resolution. Stifle can still
  counter a triggered ability controlled by the protected player.
- **Other creatures you control have “Ward—Pay 2 life.”** Layer 6 uses
  each creature's current type and controller. The source's ability
  removal can prevent the grant. Removing a recipient's abilities follows
  timestamp order. Multiple Squelchers grant separate Ward abilities and
  can grant Ward to one another. A Ward trigger already on the stack
  survives the departure of the granting permanent.

Applicable pinned rules include CR 101.2, 113.6g, 113.7a, 118.12a, 119.4,
302.1, 400.7, 601.2c and 601.2f–i, 603.2e and 603.3a–b, 604.2, 611.3,
613.1f, 613.7–8 and 613.11, 701.6a, 702.21a, and 704.5a.
[Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session and pinned comparisons

The authored windows run in both seats using the ordinary Session queries,
submissions, and one bot Ward choice. The shared projection records the
original spell and target, paid mana and tapped lands, Ward inventory and
trigger count, the state after each counter or Ward decision, and the final
battlefield, graveyard, stack and life totals. The role-relative fixtures
use stock definitions in all three engines.
[Paired inputs](../../../../fixtures/hexing-squelcher/windows.json) ·
[Reference pins](../../../../data/reference-engines.json)

| Paired window | Checked outcome |
| --- | --- |
| Printed counter prohibition | Counterspell targets the Squelcher spell. Squelcher resolves. |
| Controller-wide protection | A Squelcher on the caster's battlefield protects Lightning Bolt from Counterspell. |
| Opponent's spell | A Squelcher controlled by the other player leaves Lightning Bolt counterable. |
| Printed Ward and a decline | Lightning Bolt can target Squelcher. Declining Ward counters the Bolt. |
| Granted Ward and a payment | Paying 2 life for Ward on Grizzly Bears lets the Bolt resolve. |
| Two Ward grants | The caster pays 2 life for the first trigger, then declines the second. Grizzly Bears survives. |
| Protected spell facing Ward | Declining the optional payment leaves the protected Bolt on the stack. |
| Friendly target | Grizzly Bears has a visible Ward grant. Its controller can target it without a Ward trigger. |

The Rust Session windows also exercise wrong-color and short funding, own-turn
and empty-stack timing, stale and wrong-seat responses, hidden hand queries,
and an invalid trigger order. They check source loss and ability stripping in
response to a counterspell, the control transfer from Invoke the Winds, Stifle
targeting the new controller's Ward, a granted trigger outliving its granting
source, and Ward countering a Bowmasters trigger. They also check exact-life
payment, artifact animation, and the removal and regrant of Ward through
Unable to Scream and a later Squelcher. The generalist stages the creature
cast, pays an affordable useful Ward, and declines when payment is unavailable
or the spell is already protected.
[Session tests](../../../../crates/mtg-runner/src/session/hexing_squelcher_tests.rs)

Forge and XMage each passed 16 authored runs with zero failures or skips.
All 32 shared projections matched Rust. Both selected Forge
`StoriedCardsTest` cases passed. They cover the presence and absence of a
static Ward grant. All six original XMage `WardTest` cases passed. They
cover Ward against a triggered ability, extra entry triggers, and pay
or decline choices when recasting an Aura. Forge's three direct name
mentions appear in two deck-list tests. XMage has no direct card mention
in its pinned test tree. The archived adapter attempts preserve the
initial compiler errors, the early XMage sampling before Ward triggers
reached the stack, and the correction to the target alias and prompt text.
[Comparison](comparison.json) · [Raw evidence](raw.tar.gz)

## Replay and preservation

Two Rust runs produced 16 byte-identical projections and 34 byte-identical
recordings. Session verified both permitted observations at 266 checkpoints
and rejected altered Ward choices. The runner CLI verified all 28
recordings prepared with the stock registry. Six recordings with additional
fixture definitions were verified in the Session tests.

The 627 core, cards, policy and replay tests passed, along with 170 runner
library tests and 19 focused runner integration tests. Desktop verification
passed 17 unit tests and 34 in-memory form tests. The 8 ignored desktop
unit tests were outside this run. Formatting, workspace Clippy with
warnings denied, and 29 Python checks passed.

The S02 freeze verified, all 846 generated C03 files matched, and 94
archived runtime sources matched their hashes. The two prior A01 gap
audits and the generated A01 dependency block matched their original bytes.
[Validation receipt](receipt.json)

## Qualification

Independent whole-card and shared-mechanic review, broader upstream
applicability review, and P03 live desktop acceptance remain open. The
prepared control, ability-loss, type-change and life-boundary windows have
Rust evidence. Production deck and sideboard admission remains open for
the newly definition-complete variant. A01 still requires paired full
matches, sideboarding, worker-count parity and resumed campaign equivalence.
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

The forms use a fresh in-memory egui harness and application-local AccessKit
events. Session uses in-process choices and the CLI verifies recorded games.
Native builds use pinned
source archives, separate Java homes and offline Maven repositories with
headless AWT. Cargo and native commands serialize through the Git-common
lock. Verification used no host display or session endpoints.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/hexing-squelcher.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
HEXING_SQUELCHER_PROJECTIONS="$run/rust" HEXING_SQUELCHER_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-runner --lib hexing_squelcher
flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-desktop --features gui-tests --test decision_forms
tools/hexing-squelcher/run-native.sh forge "$run/forge"
tools/hexing-squelcher/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/hexing-squelcher/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/hexing-squelcher/audit.py "$run/identity-a01.json"
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
python3 tools/generate_c03_backlog.py --verify
```

The native scripts use offline dependencies from the primary checkout's
`.tmp` directory. Set `HEXING_SQUELCHER_REFERENCE_DEPS` to select another
dependency directory.
