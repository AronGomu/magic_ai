# VEIL — Implement and qualify Veil of Summer

## What to build

Make the complete pinned card work in normal play using shared targeting and uncounterability primitives, preserving the active owner's work.

Execution lane: Card. Status: proposed parent acceptance in the pinned supported model; two exact originals plus one explicit harness disposition. Whole-card qualification and ticket completion remain open pending parent review.

## Acceptance criteria

- [x] Read the active owner's investigation and reuse completed changes rather than starting a competing implementation.
- [x] Cover the conditional draw, affected spells, player/permanent restrictions and exact until-end-of-turn duration.
- [x] Applicable original and authored interaction cases pass with pinned native comparisons or explicit justified dispositions (proposed parent acceptance; exact credit remains two).
- [x] Bot decisions, any human choices, hidden-information boundaries, ordinary replay and illegal-choice atomicity verify.
- [x] Whole-card qualification and remaining interactions are recorded separately from provisional release membership.

## Blocked by

- [P01 — Reconcile card implementation and qualification coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [M01 — Enforce color-based targeting restrictions through decisions and resolution](m01-enforce-color-based-targeting-restrictions-through-decisions-and-resolution.md)
- [M02 — Enforce turn-scoped uncounterability in ordinary spell resolution](m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution.md)

## Investigation handed off - 2026-11-16

Oracle identity `002965be-a36f-4a09-9ce0-c6535bca1703`; Oracle evidence hash `526248e7843f769d7a443876f4845762b0113403283101d215f3764f1737d7cd`. Present in 220 candidate variants; final membership/qualification remains unconfirmed. No Veil card definition, runtime primitive, Rust fixture or native adapter has been added.

M01 owns source-aware targeting and fixed-object temporary hexproof; M02 owns turn-scoped uncounterability for existing/future spells. VEIL also needs history of caster and spell color at **cast time**, retained if the spell is countered or changes zones. `game/triggers.rs::spell_cast` currently tracks counts only. Reset history at the turn boundary. Check draw on resolution; apply the other effects regardless of drawing. Test blue/black/multicolor, other colors, own spells, prior turns and countered spells.

Inspected pinned sources: XMage `Mage.Sets/src/mage/cards/v/VeilOfSummer.java`, `GainAbilityControlledEffect.java`, `CantBeCounteredControlledEffect.java`; Forge `forge-gui/res/cardsfolder/v/veil_of_summer.txt` and counter/pump/effect handlers. Fifteen original passes are recorded in `artifacts/veil-inspection/original-tests.json`; all Rust translations/shared comparisons remain pending. Forge deck/AI mentions are not direct Veil tests. Read [the resume checkpoint](RESUME_2026_11_16.md); do not rerun completed Maven executions for context. No whole-card support is claimed.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `002965be-a36f-4a09-9ce0-c6535bca1703`. Definition hash: `f3833572144d5d1e89d5af98d6b57d0a97ea3b3209e22fb26248fbdfff792cd5`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.002965be-a36f-4a09-9ce0-c6535bca1703`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m01-enforce-color-based-targeting-restrictions-through-decisions-and-resolution](m01-enforce-color-based-targeting-restrictions-through-decisions-and-resolution.md)
- [m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution](m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-continuous-replacement-and-prohibition](selected/mechanic-continuous-replacement-and-prohibition.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
- [mechanic-turn-control-random-and-game-end](selected/mechanic-turn-control-random-and-game-end.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->

## Implementation handoff — 2026-11-17

Concrete family/registration, cast-time per-caster color history, resolution-time
conditional draw and shared M01/M02 effects are implemented on accepted main
`449a527d` / schema42. Dedicated core/card/replay/Session/Worker tests, authored
native contracts/adapters and serial native runner are prepared. See
[VEIL report](../../docs/VEIL.md) for exact scope, executable commands, evidence,
original companion dispositions and unapplied retro proposals.

Status: **executable validation pending, not qualified**. U02 exclusively owns
BUILD; this lane invoked no Cargo/rustc/Maven/Qt compilation. Fourteen non-native
Python tests pass; historical fifteen-original passes were revalidated read-only,
with zero translation credit. Rust/host/native runs and full Rust native projection/
provenance adapter closure remain pending. All original-method translations and
three Veil-specific Liliana/companion/AI closures remain explicit open obligations
in `data/references/veil-implementation-dispositions.json`. No main merge, remote
PR, original evidence rewrite, qualification or release membership promotion.

## Follow-up implementation readiness — 2026-11-17

The missing actual Rust exporter and full three-engine provenance checker are now
implemented, still **uncompiled/unexecuted under U02's exclusive BUILD ownership**.
The feature-gated exporter executes the registered family and shared primitives,
writes raw snapshots/results before its independent oracle assertion, and binds
compile-time sources. Frozen Cargo artifact/feature/build receipts are mandatory;
native outputs bind actual JVM-loaded classes as well as archive/source/JUnit/run
receipts. Twelve authored printed-Veil cases prepare 84 checkpoints and 204
candidate sets, including both seats, countered-cast history, no-draw independent
effects, future objects/spells, control/zone identity, black response, own-only
history and cleanup expiry. No expected input is exported as Rust execution.

Current non-native focused checks pass 23 Python tests, syntax/CLI import checks,
standalone formatting and diff checks. [Current report](../../docs/VEIL.md) and
[slot-readiness receipt](../../docs/veil-native-readiness.json) contain commands
and evidence. Prior receipts are preserved and receive no new execution credit.

All fifteen original methods now have individually justified applicability and
pinned source/method hashes. The **three direct Veil originals require exact
translations**; [original companion seam](../../docs/VEIL_ORIGINAL_CLOSURE.md)
specifies the real planeswalker/loyalty, target-player discard and private search
work still needed. Those companions are not implemented or waived. The native AI
method's loyalty3/-2 assertion is preserved despite its misleading comment. Other
originals have related-owner or justified unrelated dispositions, not silent
translation credit. The ticket and whole-card qualification **remain open**.
No Cargo/rustc/Maven/Qt compilation, graphical input, focus/workspace change,
subagent, main merge or remote PR occurred.

## M03-coordinated exact-original preparation — 2026-11-17

M03 exclusively owns the foundational planeswalker/battle target/state/loyalty-SBA
seam. VEIL companion runtime implementation waits for stable parent integration;
this follow-up edits no Rust/core/card code, native adapters, Cargo manifests or
the retained 12-case authored scenario inputs. No build or subagent was started.

Three exact-original preparation contracts now preserve original source helper
calls, setup, timing and assertions with pinned method/class/framework/companion
and historical receipt/JUnit hashes. AI attribution separates a historical
loyalty3 assertion from the unobserved but expected -2 action; a new native action
trace is required before native-choice replay in Rust can receive exactness credit.
A scripted -2, local bot policy or authored grant fixture cannot substitute.
Preparation/semantic gates always report zero original translation credit and
execution unverified. Six post-M03 companion test contracts cover the future
signed activation/discard/private-search seam without racing foundation work.

All three required originals remain blockers; no original scope was narrowed and
no completion/qualification was claimed. Current coordination, validation commands
and evidence are in [the report](../../docs/VEIL_ORIGINAL_CLOSURE.md) and
[contract readiness receipt](../../docs/veil-original-contract-readiness.json).

Stable M03 cost API receipt: `8b8b2ee9d48cc3f54db7b7522dce2dc259d450b8`
is present locally but not integrated into this VEIL checkout. Independent test
contracts bind `pay_loyalty_cost` in `game/damageable.rs`, its exact atomic/error
semantics and validate-pay-stack-SBA ordering. No M03 definition/state/counter
code was copied, no runtime edits/merge/build were started. Parent integration
remains the boundary before VEIL activation/discard/search/companion work.


## Executed implementation handoff — 2026-11-17

Merged accepted main `73d32a9a` (U02 process helper boundary and M03A) into this
isolated branch, preserving both streams. Real signed loyalty activation, +1
unrestricted targeted discard, -2 private search/shuffle/top and bounded genuine
Liliana/Memnite/Matter Reshaper companions are implemented with ordinary shared
rules/Session/Worker/replay paths. No fake Liliana, direct fixture mutation or
native expected-oracle export is credited.

The twelve authored printed-Veil native cases execute in Rust, Forge and XMage.
Actual pinned original methods run through observer-only unchanged `super`
methods. Self-target discard and observed native AI -2/search match their complete
normalized stage sequences. The opponent original remains a required blocker:
its native scripted helper pays loyalty and stacks a target excluded by its own
legal-target enumeration; Rust rejects it atomically. Final hand-count equality
cannot substitute for that missing exact closure.

The [current execution report](../../docs/VEIL_EXECUTION.md) and execution receipt
record all final checks, immutable output paths, current provenance and preserved
failures. Existing preparation contracts/dispositions are historical; current
execution dispositions supersede their execution status without changing the
required original set. Ticket and whole-card qualification remain **open**.
BUILD release is recorded in the final handoff. No host input/focus/workspace
changes, subagents, merge into main, remote or PR occurred. Parent independent
acceptance remains pending.


Final receipt: [veil-execution-receipt.json](../../docs/veil-execution-receipt.json).
Full non-desktop regression: 666 passes on identical runtime; strict changed
Session fixtures rerun, 18 desktop tests and 41 Python checks pass. Twelve native
cases /84 checkpoints /204 candidate sets match all engines with full provenance.
All three unchanged original native assertion suites pass; two exact Rust/native
translations match and the required opponent-original discrepancy stays blocked.
The bad triggered-ability host witness was caught, retained and superseded by
fresh actual spell witnesses for **both** Session/Worker seats. No completion or
whole-card qualification is claimed. BUILD released; no build remains running.


## Narrow harness adjudication — proposed parent acceptance

Parent investigated and authorized a narrow applicability/harness disposition for
`veilOfSummerOpponentCantTargetTest`: **original assertion passes but scripted
illegal announcement is not a valid legal-play translation**. Its exact
translation credit remains **zero**. The original method, raw 19/17-stage mismatch,
production Rust and compiled binaries are unchanged. Native legal candidates and
Rust's actual prompt both reject protected One; Rust rejects atomically before
publishing costs. The original final graveyard assertion agrees in both traces.

The checker pins nine native helper source/class files, frozen rules, the exact
injection/cost/fizzle signature and complete native/Rust projection digests. It
rejects any new difference. Both exact translations retain their credit; the
third method is resolved by this explicit non-legal-trajectory disposition, not a
waived valid rules behavior or fabricated translation. Parent acceptance remains
pending, bounded to the documented supported model and genuine remaining limits.

See [adjudication](../../docs/VEIL_HARNESS_ADJUDICATION.md) and
[precise receipt](../../docs/veil-harness-adjudication-receipt.json). Read-only
provenance rechecks and focused Python negative gates pass. No native rebuild,
Rust execution, full suite or graphical action occurred. BUILD belongs to M03B;
no merge into main, remote PR or subagent.
