# S02 recovery implementation — parent review still pending

**Historical stage.** Current selected membership, completed semantic/matrix
review, acceptance boundary and reproduction are in [FREEZE.md](FREEZE.md).
Earlier outputs and failures described below remain preserved.

This supersedes the initial S02 findings in `VALIDATION.md` and the original
`data/selected-pool/proposed/` outputs. Those original outputs and failure bodies
remain unchanged. Current output is **`data/selected-pool/recovered-proposal/`**.
S02 is not merged or accepted. No shared engine/decision/registration code,
CARD/mechanic ticket, featured audit or global matrix/review was edited.

## Corrected transport and recovered references

All 23 original HTTP 400 bodies say `rule: generic_user_agent`, explicitly
requesting an identifying User-Agent. They were **request failures**, not evidence
that the references were unavailable. The earlier report's unavailable-reference
interpretation was incorrect. A fresh exact-UUID probe with an identifying
User-Agent and `Accept: application/json` returned 200 for the same Rhino UUID.
The probe body, exact request headers, URL, timestamp and hash are retained in
`data/selected-pool/recovery/probe*`.

`tools/recover_selected_pool.py` now makes identified, rate-limited requests,
retains every response before interpreting it, follows returned `next_page` URLs,
checks exact Oracle identities, and refuses an existing output directory. Reuse
copies only hash-verified successful receipts into a **new** output directory.
A failed request stops acquisition after retaining the body and receipt. There
is no HTTP-error-as-missing-card conversion.

The final reference acquisition has 40 successful captured responses. Every
previously requested UUID was recovered. The Ring and Undercity are faces of
`double_faced_token` objects; whole-name-only matching was another implementation
gap, now corrected with exact face/parent identity handling. Token/emblem/dungeon
room effects can themselves generate tokens. Those forward generated-object
references are followed, while shared producer backlinks are suppressed. An
Oracle name/type predicate or library search does not add a playable definition:
for example, Galactus's Silver Surfer predicate is naming metadata, not an excuse
to expand the playable pool. Unknown mentioned UUIDs still fail closed.

Current dependency discovery: **169 edges, 92 additional objects, 110 faces, zero
unresolved discovered references**. The original 31 records are resolved or
explicitly dispositioned as metadata; no same-name token substitution was used.
Rules-defined Ring/monarch definitions remain pinned independently of physical
helper printings. Every additional object is non-admissible as a deck entry.

## Inclusion rule and actual contract

The authoritative accepted scope in `docs/GRILL_2026_11_14_rust_mtg/ANSWERS.md`
(Round 1 and Shared understanding) is the recent 30-day top 20, paper and MTGO,
**all observed variants in a declared dataset**, main and sideboard union. It
explicitly bounds the observed corpus by named sources/access coverage rather
than every worldwide event. It does not require an independently proven
publication timestamp for each list relative to the precise ranking HTTP fetch.

The evidence-backed implementation rule is therefore:

1. Keep the November 14 captured source-defined top-20 DOM order and exact source
   archetype paths. Do not rerank using later roster counts or merge equal display
   names with different source IDs.
2. Declare the observed event window October 16–November 14 inclusive and bind
   the actual captured dataset, including the November 15 roster acquisitions.
   Do not claim it is a perfect reconstruction of a past source rolling instant.
3. A captured observation is eligible for the observed selected scope when it has
   exact top-20 source membership, an in-window event date, a verified paper/MTGO
   platform and a structurally valid published main/sideboard size. Legality and
   engine support remain separate gates.
4. Cross-source event identity is needed for deduplication/provenance, not for
   admitting an otherwise exact observed variant. Unresolved event aliases remain
   distinct; identical normalized variants retain all original provenance.

This resolves the over-strict inferred timestamp gate without dropping the
original scope. Exact ranking capture time/source rolling cutoff remain stated
provenance limits. We neither backdate the November 15 acquisitions nor claim
availability at an unknown November 14 instant. S01 observations and dispositions
are preserved verbatim in the new review rather than rewriting S01's evidence.

The result is **2,365 eligible observations / 1,584 distinct variants**. The full
conservative envelope still preserves all 4,778 observations, 2,577 variants and
1,309 identities. It is not silently replaced by the smaller eligible subset.
There remain **2,413 unresolved observations**: 2,233 lack exact top-20 source
membership and 180 lack a verified platform. One published size anomaly is also
flagged within the unresolved set. Content-only taxonomy signatures are still
not source membership proof; no provisional exclusion is promoted.

## Event-date legality and platform releases

A reviewed dated ban ledger reconciles the February MTR §6.6 explicit named bans
with captured official announcements:

- March 23: no Legacy changes.
- May 18: Undercity Informer banned.
- June 29: Candelabra of Tawnos banned.
- August 10: The Fantasticar banned.
- October 12: no Legacy changes.

The exact named list equals the February baseline plus these announced changes
and the captured current official list. March/May pages provide dated
announcement titles rather than explicit effective-time statements; the ledger
records that distinction with null initial enforcement dates. Those named bans
match no scoped candidate and precede the reviewed interval. The November 14 bulk snapshot's Legacy
flags provide the identity/category-ban cross-check; no candidate matches a
named ban. The reviewed interval is October 16–November 14. This is evidence
from the published announcement chain and pinned snapshot, not a theorem that an
unarchived emergency/platform change could never have occurred. We do not require
impossible negative proof of hypothetical changes as an extra acceptance gate.

Release evidence is **Oracle-identity first, platform-specific**. A recent or
future selected reprint never makes an older identity unavailable. Every captured
printing can establish an upper bound on identity availability on a platform;
we label this an upper bound, not an unsupported claim of first-ever release.
For the 139 identities whose existing captures were insufficient, the corrected
API queried every printing and followed all returned pagination: **164 pages**.
An offline verifier independently rechecks query identity, every `next_page`,
page accounting and the computed earliest paper/MTGO dates. Reversible art
printings with identical Oracle IDs on both faces are checked explicitly; mixed
or unknown identities are rejected. Art-series objects without an Oracle identity
are excluded as metadata, with an explicit acquisition disposition if present.

Three secondary November 11 MTGO observations initially appeared earlier than
Scryfall's November 13 tabletop date: Test of Courage, Anthropological Mission,
and Balance of Terror. The official MTGO launch notice
`https://www.mtgo.com/news/startrek-on-mtgo-110426` states the main set launches
November 10 at 18:00 UTC and the TRC Commander decks go on sale the same Tuesday.
Its full captured body supports a platform-specific November 10 release for
those cards; the tabletop date stays November 13. Transwarp Hub also receives
this platform-specific evidence. The reviewed platform correction is restricted
to TRK/TRC printings whose records actually support MTGO.

**4,598 observations now pass the reviewed event-date legality check.** The
remaining 180 have unverified platforms; none is relabeled illegal. Every one
of the 2,365 eligible observations passes the reviewed legality check. This is
format/release evidence, not whole-deck construction, companion, or engine
qualification. The offline admission diagnostic still rejects the entire
unaccepted proposal and every unsupported/illegal/unknown input.

## Semantic review and exact remaining blockers

`dependencies.semantic_review_matrix` inventories exact Oracle effect evidence
for every root and records reviewed category policies. The review inspected token
constructors (105 matching roots), dynamic copies (57), outside-game effects
(12), named references (7), emblems (10), dungeons/initiative (8), face-down
mechanisms (6 matches, including the explicitly identified Cloak and Dagger name
false positive), and keyword-generated tokens (9). Category sets overlap.
Symbolic inline token/emblem/copy definitions preserve the exact effect text,
parameters, source identity, rules and hash instead of inventing a finite list
of every possible copied object or admitting global naming metadata.

The pinned CR supplies predefined tokens, copy/face-down semantics, Ring and
monarch state; Oracle text supplies custom token/emblem characteristics. Dungeon
rooms and generated-object effects are traversed. Under pinned MTR §3.16,
outside-game choices in tournament play are the registered sideboard, already
in the variant union. No unlimited collection is added to playable scope.

**Semantic closure is still not certified.** Exact discovered metadata/reference
closure is complete; the lexical scan and reviewed category policy are not a
substitute for an exhaustive per-card semantic/mechanic/test matrix review. The
artifact explicitly retains per-card semantic review as pending, including rows
with no detected external constructor. Existing 68 bounded mechanic reviews
remain bounded; 1,241 matrix rows have pending mechanic review. Whole-card support
and production admission are not promoted. These are remaining review/qualification
work, not unavailable-source claims and not a new card-ticket assignment.

`recovered-proposal/blockers.json` contains the exact source/variant/reason rows
for inclusion and legality exceptions, pending semantic Oracle IDs, pending
mechanic IDs, and an empty discovered-reference-missing list. Accepting the final
pool still requires resolving the secondary membership/platform/size exceptions
or reviewing explicit exclusions, completing semantic/matrix review, and parent
acceptance of the declared observed scope. There is no empty/incomplete accepted
freeze. No global status or other owner's ticket was changed.

## Validation, reproduction and preserved failures

```sh
python3 tools/build_selected_pool.py --output /absolute/fresh-directory
python3 tools/build_selected_pool.py --verify data/selected-pool/recovered-proposal
PYTHONPATH=tools python3 -m unittest test_selected_pool test_selected_pool_recovery test_captured_inventory test_card_matrix test_bulk_oracle test_oracle
python3 tools/reconcile_captured_inventory.py --verify data/corpus/s01-reconciliation
```

The final focused suite runs **56 tests**, including transport headers, HTTP 400
body preservation, exact identities, returned pagination, missing-page failure,
reversible faces, generated dungeon tokens, naming-metadata separation,
identity-first releases, platform corrections, declared-scope inclusion and
all-variant exact identity/quantity round trips. Deterministic S02 verification
and original S01 byte verification pass. No Cargo/rustc/Maven/Qt/native build,
shared engine change, subagent, additional checkout, remote PR or merge was run.
Historical artifacts and `.tmp` were read only.

Fresh ignored run evidence is `artifacts/s02-recovery/` in this checkout. Tracked
logs are `docs/s02-selected-pool/recovery-logs/`. All original HTTP 400 bodies,
prior proposal outputs, partial captures and parser/test failures remain. The
first printing parser rejected reversible-face identity storage; a failed retry
and its receipts remain in `printings/` and `printings-complete/`. The final
`printings-final/` reused only hash-verified successful responses and completed
the queries. A new naming-predicate test caught a `creat*` regex that matched
“creature”; it now matches only create/creates/created/creating. Earlier logs
retain that failure. A later date guard initially assumed every announcement
contains an explicit effective-date sentence; March and May do not. Its failures
remain in `dated-check.log` and the checked-attempt logs. The corrected guard
validates either the explicit effective date or the dated official title and
records which evidence exists. A pre-dungeon/platform generated proposal is retained under
`artifacts/s02-recovery/proposal-before-dungeon-platform/`.

Builders/verifiers are offline. Only the acquisition command contacts primary
sources. New receipts record exact URL, headers, timestamp, status and body hash.
Raw source bytes retain upstream whitespace; whitespace checks exclude immutable
captured source directories rather than rewriting evidence. Saved test evidence
still resolves locally or read-only through `/home/aron/Projects/Magic_AI`; other
machines need those historical files for identical evidence bindings.
