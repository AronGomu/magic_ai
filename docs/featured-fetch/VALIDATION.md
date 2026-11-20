# Featured fetch validation

This batch starts from local main `117453bc520f854ce7974ea9e36e08dcde43fb84`.
[R02](../r02/REPORT.md) established two controlled Mire-to-Falls branches,
including the search and the keep/mill surveil decisions.
[M05](../m05/EVENT_MECHANICS.md) supplies zone and replacement routing, including
the ordinary fetch entry route. The existing card tests cover basic subtypes,
some dual lands, and Strand failure-to-find and Stifle. The new
[project fixture](../../fixtures/featured-fetch/search.json) exercises all five
names against the same featured-library card mix, including declining while
legal candidates are present. The production prompt and action share the full
activation legality check. Activation taps the source before sacrificing it.

The following evidence applies to each ticket.

| Boundary | Evidence |
| --- | --- |
| Activation | The cost takes one life and moves the source to a new graveyard identity before search. The ability has a distinct stack identity. Rust tests exercise one-life loss and Wasteland's target becoming stale when the fetch resolves first. |
| Search and entry | The private candidate list matches the card's subtype predicate. The two scripted branches choose Falls and keep the surveilled card, or decline with candidates available and shuffle anyway. Rust also checks the generalist's real Volcanic Island decision and untapped entry. |
| Shuffle | Rust consumes the complete zero-valued tape and verifies library order. Forge supplies zeroes to its seeded random provider and asserts the actual draw count. XMage observes the shuffle callback and seeds its own shuffle for the same bounded draws. All compare the resulting library order. This checks one controlled tape per branch. |
| Replacement | In Rust, a choice between two project-original graveyard redirects suspends the sacrifice without granting priority. Both observations show the tapped source and one life already paid. Submitting the controller's choice exiles the source and leaves the independent fetch on the stack with no second life payment. |
| Decisions and replay | Rust exercises both controller seats and both observations through ordinary game actions and rules replay. Wrong-seat, foreign-library and nonland choices leave the snapshot and both observations unchanged. The actor-only search and surveil prompts are obtained separately from the observations. Native adapters exercise seat One and record actual scripted choice callbacks. |

Land play is a special action under CR 305.1. Casting, spell modes, alternate
spell costs, targeting and duration are inapplicable to the printed fetch
ability. The source pays tap, life and sacrifice at activation. The printed
ability uses the stack, is independent of the source, and searches the
controller's library on resolution under CR 113.7a, 602.2 and 701.23–25.
The synthetic ability-removal and summoning-sickness regression covers
priority prompt legality on a newly played fetch.

## Ticket records

### CARD02

**Bloodstained Mire** · Swamp or Mountain · Oracle
`fc0707c7-d504-4ccf-a0d2-3eb6e26e7a57`.
The scenario exposes Volcanic Island, Thundering Falls and Mountain.
R02 remains the source for the earlier Mire keep and mill evidence.
[Q01 pins and upstream discovery](../coverage/q01/CARDS.md#card02--bloodstained-mire).

### CARD09

**Flooded Strand** · Plains or Island · Oracle
`f3c7af78-a77d-4134-82a2-a5ce84285a84`.
The scenario exposes Volcanic Island, Island and Thundering Falls.
R02 previously executed XMage's `cantPayLifeToActivate` with Strand and Yasharn.
That original covers a life-payment restriction. Its outcome is separate from
the search and shuffle comparison. The control/sacrifice originals and Forge
Needle simulation candidate still require applicability review.
[Q01 pins and upstream discovery](../coverage/q01/CARDS.md#card09--flooded-strand).

### CARD19

**Misty Rainforest** · Forest or Island · Oracle
`09dd85aa-47bc-4713-a9b9-8b52ff2285ed`.
The scenario exposes Volcanic Island, Island and Thundering Falls using Misty's
own implementation. Forge's deck mana base candidate concerns deck construction.
[Q01 pins and upstream discovery](../coverage/q01/CARDS.md#card19--misty-rainforest).

### CARD21

**Polluted Delta** · Island or Swamp · Oracle
`ef86989d-ce80-4e55-aece-7d11710eeffa`.
The scenario exposes Volcanic Island, Island and Thundering Falls.
R02 previously ran Forge's graveyard/lands originals, including the Delta
keep-rule test. That test covers opening-hand evaluation.
[Q01 pins and upstream discovery](../coverage/q01/CARDS.md#card21--polluted-delta).

### CARD26

**Scalding Tarn** · Island or Mountain · Oracle
`cb027150-848c-4a66-88ad-e20222304dd8`.
The scenario exposes Island and Mountain plus one instance of each dual.
The XMage Tunnel Ignus original is a relevant land-entry watcher candidate
and remains pending for this ticket.
[Q01 pins and upstream discovery](../coverage/q01/CARDS.md#card26--scalding-tarn).

The disabled booster test and deck import cases concern card inventory or
import. The discovered AI combo, Dredge and keep-rule cases exercise decisions
in their original contexts. They receive no new execution or translation
credit here. The [R02 original-source manifest](../../data/r02/originals/manifest.json)
and [completion receipt](../../data/r02/completion-receipt.json) retain their
original attribution and scope. Further mechanic-level original discovery and
review remain open for all five tickets.

## Qualification limits

All five tickets remain open. The new native matrix covers unconstrained
search, decline and Falls keep. Native search restriction comparisons, search
replacements, native sacrifice redirection and Wasteland/counter responses,
broader entry/trigger interactions, and whole-card original dispositions still
need evidence.
Rust exercises one replacement choice and the Wasteland response through the
ordinary game path. The controlled bot choice and ordinary headless replay
cover the cases described above. The graphical human form, manual acceptance
and whole featured-match qualification remain pending. P02A registration and
the global production gate retain their existing qualification requirements.

## M05 library search prohibition

The [shared search check](../../crates/mtg-core/src/game/library_search.rs)
applies CR 101.2 and 609.3 at resolution using the source's current controller
and printed abilities. A prohibited fetch has no private search prompt or card
entry. Its activation costs stay paid and its shuffle runs. Search followed by
shuffle and placement on top shuffles the entire library when prohibited. A
named search of several zones can still offer cards from hand and graveyard
and shuffle the affected owner's library.

The [project-original regression scenarios](../../crates/mtg-runner/tests/common/library_search.rs)
cover prohibited activation and resolution for all five fetch names in both
seats. They check both observations, rejected choices, exact shuffle draws and
order, rollback on an exhausted tape, and serialized replay. Removing the
source, removing its abilities, or changing its controller before resolution
restores the normal fetch prompt, including its subtype filter and explicit
decline. The other library search consumers have scoped headless cases.

Search replacements, including searching a restricted portion of a library or
changing who controls the search decision and sees the cards, remain open.
The [pinned prohibition comparison](search-prohibition-native/REPORT.md)
adds fresh cross-engine evidence for all five prohibited fetches and one
removal response.
The native comparison and qualification evidence below retain their original
scope.

## Verification

The [receipt](receipt.json) binds the source commit, pinned tools and card
identities, local artifact hashes and lock release check. The headless test
matrix contains ten exact three-engine comparisons and twenty verified Rust
recordings covering both controller seats. All 27 focused Rust tests and the
headless session atomicity test passed. The comparator rejects a deliberately
changed decline shuffle result. Formatting and scoped Clippy passed.

The broader self-play run passed 26 tests and failed the Unholy Heat policy
assertion at `crates/mtg-runner/tests/self_play.rs:609`. A fresh build of the
untouched base reproduced the same assertion. That failure remains outside
this ticket batch.

## Reproduction

Run from the project root. Native attempts use fresh archives of the pinned
reference revisions and a private Maven cache copied from the local cache.
Java runs with `-Djava.awt.headless=true`. The native and Rust commands remove
the display, compositor, Xauthority and session bus endpoints. Rust requires
no GUI features. No graphical display, workspace switching or input is used.

```bash
out=$(mktemp -d)
shared=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$shared/magic-ai-serial-build.lock"
tools/featured-fetch/run-native.sh "$out/native-xmage" xmage
tools/featured-fetch/run-native.sh "$out/native-forge" forge
mkdir "$out/rust" "$out/recordings"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    CARGO_TARGET_DIR="$out/rust-target" CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
    MAGIC_AI_FEATURED_FETCH_PROJECTIONS="$out/rust" \
    MAGIC_AI_FEATURED_FETCH_RECORDINGS="$out/recordings" \
    flock -x "$lock" cargo test --locked --offline \
        -p mtg-runner --test featured_fetch --test r02 --test m05_mechanics \
        -p mtg-cards --test fetchlands --test wasteland --test surveil_lands
python3 tools/featured-fetch/compare.py "$out/rust" "$out/native-xmage" "$out/native-forge"
flock -n "$lock" true
```

The [main integration receipt](search-prohibition-integration.json) records
31 passing focused tests across the featured fetch, runner and replay targets.
Formatting and strict Cutter test Clippy passed after removing an unnecessary
clone in that test fixture. The original delegated logs and integration logs
are retained together.

## Partial library search

An active source can limit affected players to the top cards of a library.
The tightest live restriction sets the window. Explicit prohibitions still
skip the search. Fetch, search-then-top and named exile share the limit.
Named exile continues to offer matching hand and graveyard cards. The
shuffle covers the entire remaining library, including the unsearched cards.

The new Flooded Strand fixture checks two competing limits, rejects an
eligible land below the window, and exercises selection and decline in both
seats. It verifies the paid cost, the complete post-search shuffle, actor-only
prompts and serialized replay. The [headless test log](../../artifacts/m05-search-window-8a3a9M/test.log)
covers this fixture and the existing forbidden-search and Surgical
regressions. The [pinned finite-window comparison](search-window-native/REPORT.md)
covers selection, decline and deep-only eligibility for all five fetches.

The search-then-top regression also checks a two-card window, mandatory
selection and a whole-library shuffle before the selected card goes on top.
The multi-zone regression offers the hand, graveyard and top library cards
to the caster, rejects a matching card below the window, and shuffles only
the library owner’s remaining cards. Both cases verify serialized replay
from either caster seat. Fourteen headless tests and strict Clippy passed.
The [run log](../../artifacts/m05-search-window-continuations-347fSN/test.log)
retains the results.

The desktop regression passes the actual restricted Strand prompt to the
offscreen form. It verifies that Island and decline are usable, that
Volcanic Island and Ponder from below the window are absent, and that the
engine accepts both submitted branches. All 12 form tests and strict Clippy
passed. The [run log](../../artifacts/m05-search-window-forms-PuaEII/test.log)
records execution with host display and session environment removed and
application-local AccessKit input.

## Transferred search decisions

The engine can route a fetch or search-then-top decision to the opponent
while preserving the original player's search limit, library, shuffle and
destination. Headless fixtures verify both seats, reject submissions by the
original player and picks outside the permitted window, and replay the
accepted decisions. Named exile also transfers its combined choice when
the library search is allowed. If the library search is prohibited, the
original caster still chooses from the hand and graveyard. Both-seat
replay checks cover these branches.

The offscreen form also accepts the transferred prompt and submits either
the visible Island or decline as the designated chooser. The host display and
session bus were disconnected. The [joined log](../../artifacts/m05-joined-search-LLrbpD/test.log)
records 17 runner tests, 12 form tests and workspace Clippy. The
[follow-up log](../../artifacts/m05-joined-search-LLrbpD/transferred-form.log)
records the expanded form test and scoped strict Clippy.

The [transferred fetch comparison](search-transfer-native/REPORT.md) joins
both-seat Rust replay with pinned XMage and Forge's native search-control
paths. It covers selection, decline and deep-only eligibility for each of the
five fetches. Search-then-top and multi-zone transfer retain their Rust scope.

The [merged-source regression](../../artifacts/m05-merged-transfer-RFrHOx/test.log)
at `6e4bb502` passed 42 headless tests spanning fetch, Surgical, replacement
and prevention, plus formatting and strict featured-fetch Clippy.
