# Consider validation

Consider supplies the final missing definition for one frozen Hogaak Tempo
variant from base `ef090b3d`. That list runs three main-deck copies. The
compiled registry now covers 153 of 745 selected identities and 337 of
1,595 variants have complete main-deck and sideboard definitions, up from
336. The new variant passed headless development preflight in both deck slots.
[Exact variant and compiled rosters](identity-a01.json) · [Validation receipt](receipt.json)

## Frozen definition and Session checks

The frozen face is an untargeted blue instant with printed cost `{U}` and
mana value 1. Its two paragraphs run the same private surveil and draw
instructions used by Prismari Charm, with the look limited to one card.
The normal instant and staged mana paths handle casting on either turn,
including in response to another spell. A counter stops both instructions.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-4c9bcba6-87b5-4fb3-97ee-6fe5b739337d.md) ·
[Card family](../../../../crates/mtg-cards/src/cantrip_family.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/consider_tests.rs)

The caster may keep the top card and draw it, or send it to the graveyard
and draw the next card. Moving a card to hand, graveyard, or exile gives it
a new object ID. With a one-card library, the caster loses if they send
away the last card and the draw remains unreplaced. An empty library skips
the choice. A failed draw loses at the state-based check after the spell
leaves the stack. Dauthi Voidwalker
routes both the surveilled card and Consider to exile with a void counter
on each. Notion Thief draws from its controller's library even when the
caster's library is empty. The printed instructions use one controller
and create zero targets or additional game objects. The pinned rules
cover ordered resolution, zone identity, draw replacement and deck loss.
[Shared resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned Oracle and rule hashes](identity-a01.json)

Staged Session rejects wrong mana, wrong actors, stale choices, omitted or
duplicate IDs, and cards outside the one-card look without changing either
frame or the game snapshot. Both bot seats fund the spell and use the same
private prompt. The shared surveil policy guard includes ordinary spells, so
it keeps the last card when the following draw needs it.
[Bot decision](../../../../crates/mtg-policy/src/generalist.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/consider_tests.rs)

## Pinned native comparisons

| Window | Observed outcome |
| --- | --- |
| Keep or send the top card to the graveyard | Draw the kept card or the next card in order. |
| Singleton library | Keeping draws the last card. Sending it away loses after the failed draw. |
| Empty library | Resolve without a private choice, then lose after the failed draw. |
| Dauthi Voidwalker | Exile the selected card and the spell with one void counter each, then confirm the draw and library order. |
| Notion Thief | Send the selected card to the graveyard when available, then draw from the replacement player's library. |

Forge and XMage each passed 16 authored comparisons, covering eight windows
in both seats. The unchanged printed spells supplied the cast and
resolution. Each adapter observed the caster's choice before the draw and
checked both seats' resulting zones and the game result against Rust. The
four losing XMage windows recorded Consider in the graveyard and an empty
stack before the loss. XMage clears the eliminated seat's graveyard after
that checkpoint. Both snapshots are retained.
[Shared projections and terminal frames](comparison.json) ·
[Window inputs](../../../../fixtures/consider/windows.json)

Forge's unchanged original covers accepting Consider during the opponent's
end step. XMage passed 19 original tests across the following suites.

| Original suites | Applicability |
| --- | --- |
| `SurveilTest` | Multi-card partitioning, order and variable look count are shared keyword cases. The authored comparison covers Consider's fixed one-card instruction. |
| `DarkbladeAgentTest`, `ValMaroonedSurveyorTest#test_Surveil` | These depend on surveil event observers. Their Rust translation remains with the shared mechanics owner. |
| `EyeOfDuskmantleTest` | These exercise graveyard permissions keyed to cards surveilled this turn, plus their cost and identity boundaries. They remain native evidence for that interaction. |
| `GrandAbolisherTest`, `NeeraWildMageTest` | Native tests cover casting under an opponent's restriction and moving Consider off the stack with a cast trigger. Rust exercised ordinary off-turn casting and stopping resolution with Counterspell. |

The raw archive preserves native test XML, discovered originals, pinned engine
source and toolchain hashes, projections, and earlier Rust harness compile logs.
[Native case list](comparison.json) · [Raw evidence](raw.tar.gz)

## Replay and isolation

Two Rust runs produced byte-identical recordings and comparison projections.
The runner and desktop strict readers verified all 26 recordings. The
desktop reader compared 272 permitted perspectives across 136 checkpoints and
kept the choice and raw action with its actor. Both readers rejected, in
each seat, an outside-window ID and a modified opponent observation.
[Strict replay summary](replays.json) · [Window tests](../../../../crates/mtg-runner/src/session/consider_tests.rs)

Builds used the Git-common `magic-ai-serial-build.lock`. The replay and deck
preflight used headless processes with private runtime directories. Desktop
form tests used application-local events in an in-memory egui context.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

Workspace library tests, targeted integration tests, all-feature Clippy,
and 35 coverage and freeze tests passed. The C03 generator verified all
846 files. The historical coverage check verified 94 archived source
bindings. The frozen pool and prior receipts still match their base bytes.
[Preservation checks and raw logs](receipt.json)

## Open gates

- The C03 owner still needs independent whole-card and integration review.
  The shared library mechanics owner still needs expanded surveil counts,
  event observers, and cards that care about surveilled objects, including
  the applicable native originals above.
- P03 and desktop acceptance still need a live human check. The focused
  validation covered the staged Session, offscreen forms and strict replay.
- A01 and B02 still need production admission and complete paired campaigns
  with sideboarding, worker-count parity and resume equivalence.

[C03 owner ticket](../../../../tickets/parallel-implementation/selected/card-4c9bcba6-87b5-4fb3-97ee-6fe5b739337d.md) ·
[Shared library mechanics](../../../../tickets/parallel-implementation/selected/mechanic-zones-library-and-decisions.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the project and engine commits in the receipt. The native harnesses
default to the pinned clones and offline Maven cache in the primary
checkout's `.tmp`. Historical guard inputs in `artifacts/` and
`.tmp/references/xmage` must be available as read-only inputs in a linked
worktree.

```bash
run=$(mktemp -d /var/tmp/consider-validation.XXXXXX)
tools/consider/run-rust.sh "$run/rust"
tools/consider/run-native.sh forge "$run/forge"
tools/consider/run-native.sh xmage "$run/xmage"
python3 tools/consider/validate.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
