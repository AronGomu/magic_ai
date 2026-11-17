# M03B — Route Siege casts through shared host decisions

Status: accepted after parent source/evidence review and merged to main. Full M03 remains gated on M03C/D. Owner: P03 with M03.

## Required implementation

Core now exposes `Game::siege_cast_prompt(actor)`, public `View::siege_cast`,
`SiegeCastPrompt { actor, card, front_face, back_face, cost, available,
mana_sources }`, and `Action::ResolveSiege { cast, payment }`. This is a momentary
cast permission while the defeat ability resolves; it must not become an
until-cleanup exile permission. Mana activation uses the existing
`Action::Resolve { choice: ResolutionChoice::TapMana { .. } }` during the choice.

Implement the shared decision type and query/submit routing in runner/session,
match recording, bounded bot decisions and the human form. Currently runner's
root prompt falls through to priority and errors at this core choice; it is not
host-ready. Preserve observer privacy and keep both views consistent. Do not
reinterpret the new choice as an unrelated existing resolution form.

## Acceptance

- Ordinary human/bot play reaches decline and cast through the same validator;
  stale revision, wrong actor, invalid/extra payment and illegal mana choices
  reject atomically. Neither player receives priority inside the choice.
- Taxes/additional costs remain payable, declining leaves the front in exile,
  cast uses the back face on stack and fresh identity, countering the back spell
  returns the front to owner graveyard, reentry/reset and source death replay.
- Both observations, deterministic replay/export, cancellation and recoverable
  session boundaries verify. UI checks follow `docs/TEST_FOCUS_POLICY.md` on an
  empty isolated surface; never take host focus or switch workspaces.
- Parent review and full host/native comparison receipts are required. Do not
  qualify any card or accept full M03 from a core-only test.

## Blocked by

- [M03A](m03a-validate-spell-damage-target-state-domain.md)
- [P03](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

- [M03](m03-support-planeswalker-and-battle-damage-targets.md)

## Implementation handoff

Shared Siege root/staged prompt, bounded bot and human form routing are prepared,
with focused Session/replay/identity/forms assertions. See [M03B report](../../docs/M03B.md)
and [non-native receipt](../../docs/m03b-validation.json) for exact executed checks
and explicit remaining test/acceptance gaps. No native build or acceptance claim:
VEIL retains exclusive BUILD. No main merge or remote PR. No unapplied retro.

## Parent-review continuation

Added complete seeded, admitted Siege Session vs actual U02 Worker/export tests
for both human seats, invalid/stale/inspection parity, cancellation and fresh
recovery, real source-destruction/front-return/transformed-return reentry replay,
and actual PlayApp paid-cast mana refresh. The original private-checkpoint tests
remain focused supplements. Required assertions are now written; none of these
new Rust tests has executed while VEIL owns BUILD. Source review may still expose
compile/runtime defects. Exact pending commands and provenance are in the
[M03B continuation report](../../docs/M03B.md#parent-review-continuation-concrete-host-coverage);
[new non-native evidence](../../docs/m03b-host-validation.json) preserves the
formatting failure and later passing checks without overwriting prior receipts.

## Executed native handoff

The prepared Siege tests now execute successfully, including complete seeded
Session/actual U02 Worker/export parity for both seats, invalid/stale/inspection,
cancellation/recovery, real source death/reentry replay and actual paid-form
refresh. Accepted VEIL main `a7aa911c` was merged as `d3a198f9`; both Siege and
loyalty/private-choice paths pass integrated host tests and all-feature Clippy.
See [native report](../../docs/M03B_NATIVE.md),
[integrated receipt](../../docs/m03b-native-validation.json) and the preserved
[pre-VEIL receipt](../../docs/m03b-native-pre-veil.json). All failed attempts remain
retained. Matched helper/clients/test executables are frozen. BUILD released;
no main merge, remote PR, whole-card/deck promotion or unapplied retro.

## Parent acceptance — 2026-11-17

Reviewed shared prompt ordering, bounded policy routing, paid human forms, replay presentation and actual Worker/Session parity coverage against accepted VEIL/U02. Independently verified receipt/log/export hashes and reran the frozen lifecycle tests (2), both-seat complete Session test (1), and host-parser tests (5), all passing. No compilation or host graphical input was used for parent checks. Preserved the complete worker evidence at `artifacts/m03b-completed-20261117/`. Accepted M03B only; M03C/D and whole-card/deck qualification remain open. Earlier handoff sections retain their historical pending states.
