# Urza's Bauble validation

The controlled turn registry includes the printed Urza's Bauble, a colorless
artifact with mana cost `{0}` and mana value 0. The frozen Oracle identity
`17dbbca3-ac1c-4d4e-9618-3e66ac3ccd24` has one face and one activated clause.
Alternate faces, keywords, modes, deck-limit exceptions and referenced card
or token definitions are inapplicable to this face.
[Selected ticket](../../../../tickets/parallel-implementation/selected/card-17dbbca3-ac1c-4d4e-9618-3e66ac3ccd24.md) ·
[Frozen C03 record](../backlog.json)

## Rules and implementation

- **Cast and activation.** Ordinary artifact casting uses the stack and
  main-phase timing. A controller with priority can activate the untapped
  noncreature artifact even on the turn it entered or changed control.
  Announcement chooses either legal player, including one with an empty
  hand, before payment. The tap and sacrifice are one transaction. The
  sacrifice moves the card to its owner's graveyard or the applicable
  replacement destination. The resulting ability has a separate stack
  identity. CR 113.7a, 117.1b, 301.1, 302.6, 400.7, 601.2c, 601.2h,
  602.2b and 701.21a.
- **Private look.** Resolution rechecks the player target, then reads the
  target's current hand. The game samples the hand in object-ID order with
  one bounded random outcome when it contains at least two cards. A
  singleton has a fixed outcome and an empty hand skips the look. The
  activator's private acknowledgment prompt carries exactly the selected
  object. Both hands retain their cards and zone identities. A legal empty
  target still produces the delayed trigger. An illegal target prevents
  resolution and consumes zero outcomes. CR 101.3, 402.3, 608.2b–c and
  701.20e.
- **Delayed draw.** The existing upkeep scheduler keeps the original
  source and the controller of the resolved ability. The first upkeep of
  a later turn that actually begins puts one untargeted trigger onto
  the stack. The trigger goes through the shared draw, replacement and
  failed-draw path on resolution. The activated and delayed abilities are
  the generated stack objects. CR 121.1, 121.4, 121.6, 500.6–7, 503.1a,
  603.3, 603.7a–b, 603.7e and 614.10a.

[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Rust decisions and replay

Both seats work through the ordinary Session cast and activation paths.
The authored windows cover opponent, self and empty targets, then compare
activation, completed look, upkeep before and after the draw, and the
following upkeep. The bot chooses an opponent through the artifact
target prompt and acknowledges the private look. The human acknowledgment
and replay perspectives also pass through the headless desktop form.

The additional Rust windows spend the targeted player's last card or
reduce the hand to a singleton in response. They cover hexproof before
activation and gained in response, Stifle on the activation and on the
delayed trigger, a replaced sacrifice and draw, and use of a stolen source
whose draw fires in its activator's Time Walk upkeep. A seeded opening
exports the same shuffle and hand-look tape on repeat and reaches the
expected loss from an empty-library upkeep draw. Exhausted and out-of-range
tapes roll back the resolution attempt. Wrong-seat, stale and mismatched
responses preserve the Session revision and exact engine state.

Strict re-execution checks both normal observations and binds the
activator's private prompt. Altering the bounded outcome or removing
the private prompt fails verification. The recorded action
acknowledges the look without supplying the selected identity.
The 24 recordings cover 588 checkpoints and 1,176 seat observations.
[Session tests](../../../../crates/mtg-runner/src/session/urzas_bauble_tests.rs) ·
[Desktop form and replay check](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned native comparison

The printed card ran in both seats in Forge and XMage. All six seat-specific
windows match the Rust checkpoints for the available targets, activation
target and costs, sacrifice destination, both hand sizes, next-turn upkeep
trigger controller, card drawn and one-shot trigger consumption. Both
native adapters also check the tap event, source zone changes and the
looked-at object's membership in the target's hand. The multi-card windows
use each engine's actual random selection and compare cardinality and
membership. Self-targeting uses a singleton to compare the exact card.
[Authored windows](../../../../fixtures/urzas-bauble/windows.json) · [Comparison](comparison.json)

| Window | Information delivery |
| --- | --- |
| Opponent, three cards | Rust delivers one card to the activator's prompt. Forge calls both controllers with the same card. XMage calls the activator's look callback and sends the hand owner a personal message identifying the selected card. |
| Self, one card | Rust and XMage show Mountain to the activator. XMage also sends that same player a personal message. Forge sends the hidden Mountain to the opponent's controller as well. |
| Empty opponent | All three resolve without a look and retain the next upkeep draw. |

CR 701.20e limits the look to the specified player. The Forge callback
and XMage's notice to the targeted opponent remain R01 discrepancies.
Forge's printed script uses the generic random-reveal path, which sends
the card to both controllers. The XMage card explicitly sends the selected
card name to the hand owner. Both behaviors are present in the pristine
pinned runs. [Raw evidence](raw.tar.gz)

### Original native inventory

The pinned test-source search found five textual occurrences, all in
Forge's `FlatMonteCarloVintageMetaTest`. All 15 unmodified methods in that
class passed. Two methods check Bauble's AI deck metadata and whether
rollouts consider the cast. Two deck entries use it as setup for the
non-combo classifier. Those assertions cover Forge-specific AI
classification and discovery. The authored adapters exercise the printed
rules directly. The pinned XMage test sources have zero Urza's Bauble
matches.

The earlier Mishra's Bauble runs exercise the shared scheduler with extra
and skipped turns and upkeeps. They also retain native timing
disagreements on additional and skipped upkeeps. The current tests
exercise the shared path through Urza's Bauble in ordinary and extra
turns. Exact Urza's Bauble native reruns of the other scheduling cases
remain open. [Mishra's Bauble scheduler evidence](../../../card18-m08/VALIDATION.md)

## Validation and isolation

The [receipt](receipt.json) binds the source tree, toolchains, build locks,
replay outputs, rules, Oracle record and pinned native source and adapter
hashes. The scoped Rust run passed 694 tests, and the headless desktop form
suite passed 16. Formatting, workspace Clippy with warnings denied and
CLI verification of all 24 recordings passed. C03 reproduced all 846
generated files and passed 13 tests. The live registry guard verified
Urza's Bauble as the sole added definition and passed four tests.

The first XMage adapter compile failed because its Java 8 target
doesn't support local variable type inference. The retry used explicit
types. The archive includes that failed adapter and log.

The wider Rust sweep stopped in `bounce_and_flow` because its fixture
asserts that registering Notion Thief inserted a new definition. The
same test fails at that assertion on an isolated archive of the base
revision. The scoped Bauble run uses the shared registered definition.
The wide sweep and both base reproduction attempts are in the archive.

Rust used in-process engine and Session calls. The desktop form used
in-memory egui and AccessKit events. Native tests used AWT headless,
isolated Java profiles and pristine source archives. All builds used the
Git-common `magic-ai-serial-build.lock` with display and session sockets
unset. No host display, workspace, or input device was involved.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Reproduce

Run from the repository root. The native runner locates the pinned Git
clones and offline Maven cache beside the common checkout. The
`URZAS_BAUBLE_REFERENCE_DEPS` variable can override that location.

```sh
run=$(mktemp -d /tmp/urzas-bauble.XXXXXX)
tools/urzas-bauble/run-rust.sh "$run/rust"
tools/urzas-bauble/run-native.sh forge "$run/forge"
tools/urzas-bauble/run-native.sh xmage "$run/xmage"
python3 tools/urzas-bauble/compare.py fixtures/urzas-bauble/windows.json \
  "$run/rust/projection" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

The compared checkpoints and delivery dispositions reproduce across
independent native samples. A multi-card native sample can differ by card
name.

## Remaining acceptance

- R01 still needs review of the native information differences. Shared
  mechanic owners still need broader card-specific evidence for copied
  abilities, continuous activation restrictions, concurrent triggers and
  added or skipped upkeeps.
- P03 still needs a live worker-to-desktop run in both seat orders. The
  in-memory form and replay checks establish the bounded observation
  contract.
- The A01 parent owns independent integration review. Selected deck
  admission, sideboard and full-match qualification, worker parity and
  resumed campaigns remain open. The live registry gained the definition
  while whole-card qualification remains pending.
