# Rust MTG implementation plan

Build a deterministic Rust Magic engine for high-throughput local AI games, with a Legacy gauntlet and a polished Linux solo-play client. Implement the engine and runner together as Rust libraries and executables; use XMage and Forge as sources of test scenarios and differential references.

This is the implementation roadmap. Milestones below are not started; the completed work is research and scope definition. No numerical speedup or delivery date is assumed before the corpus and baseline measurements are complete.

## Release scope

- Two-player Legacy, covering every main-deck and sideboard card in all observed variants of the selected top 20 archetypes over a frozen recent 30-day window combining paper and MTGO events.
- A legal generalist bot with simple deck plans, mulligans and sideboarding; single-game experiments and best-of-three matches.
- A resumable local gauntlet, deterministic execution, visual replay and manual play against the same bot artifact.
- Linux desktop, optional AI-hand inspection, and import/selection of established text deck formats. Deck editing happens externally in those files.
- Actual Magic rules remain fixed. Automated policy-improvement campaigns, alternative-policy replay branches, other formats/platforms, multiplayer and a graphical deck builder follow version one.

## Current card-scope evidence

The [captured ranking](./GRILL_2026_11_14_rust_mtg/legacy-scope/archetypes.json) identifies these source-defined archetypes, in order: Izzet Delver; Hogaak Tempo; Dimir Tempo; Doomsday; Boros Energy; Lands; Beanstalk Control (Non-Yorion); Aluren; Sneak and Show; Eldrazi; Mystic Forge Combo; Sewer-Cam Combo; Death and Taxes (Yorion) — Black/White; Rakdos Reanimator; Tron; The EPIC Storm; Elves; Mardu Energy; Jeskai Control; Azorius Tempo.

The recovered [20 featured lists](./GRILL_2026_11_14_rust_mtg/legacy-scope/featured-inventory.json) contain [301 distinct published card names](./GRILL_2026_11_14_rust_mtg/legacy-scope/provisional-card-names.txt). They are initial fixtures, **not the complete selected pool**. Individual deck exports returned access challenges. Oracle identity normalization and token/reference dependencies are also unfinished; see the [coverage status](./GRILL_2026_11_14_rust_mtg/legacy-scope/coverage-status.json).

The intended corpus dates are October 16–November 14, 2026, inclusive, as available at capture. The ranking uses its source's default 30-day period; reconcile the exact boundary and inclusion method before freezing the final ranking. Preserve the snapshot during implementation instead of allowing the target to change daily.

## Architecture

Use a separate Rust workspace with these responsibilities; names below are proposed module boundaries:

| Module | Responsibility |
| --- | --- |
| `mtg-core` | Authoritative game state, rules, validated choices and player observations; no UI, filesystem or network dependencies. |
| `mtg-cards` | Immutable card definitions and implementations backed by reusable rule mechanics. |
| `mtg-policy` | Compiled bots consuming permitted observations and decision prompts. |
| `mtg-runner` | Persistent workers, match scheduling, budgets, cancellation, results and resume. |
| `mtg-replay` | Versioned recordings, checkpoints, deterministic verification and playback data. |
| `mtg-desktop` | Linux presentation and human decisions using the same engine and policy builds. |

Each worker links the engine and policy directly. Cross-process messages carry match jobs and results; individual decisions stay in-process. Java adapters belong in development/test tooling and are absent from production simulation.

## Milestones and dependencies

| ID | Deliverable | Depends on | Completion gate |
| --- | --- | --- | --- |
| M1 | Frozen corpus and source inventory | Existing research | Every qualifying list accounted for; normalized cards, dependencies, rules and provenance pinned. |
| M2 | Shared test harness and benchmark baseline | Verified initial fixtures; final coverage uses M1 | Controlled scenarios run through reference adapters; measurements and coverage inventory are reproducible. |
| M3 | First complete deterministic headless matchup | Initial M2 harness | Real scoped decks finish games with legal decisions and verified replay. |
| M4 | Complete selected-card implementation | M1, M3; expanding M2 | Every selected card/mechanic meets its rules-test and differential acceptance criteria. |
| M5 | Generalist bot and reliable gauntlet | M3; full roster uses M4 | Match play, sideboarding, scheduling, failure accounting and resume work across the corpus. |
| M6 | Linux solo-play client and visual replay | M3 and replay contracts; release uses M4–M5 | Human matches and replay inspection work with the same engine and policy artifacts. |
| M7 | Performance qualification and release | M1–M6 | Correctness, reproducibility, client acceptance and the measured performance gate pass together. |

M1 acquisition and initial M2 work can proceed together. After M3, card implementation, gauntlet development and desktop development can proceed independently against stable contracts. Collect performance data throughout; M7 is final qualification, not the first profiling pass.

### M1 — Freeze the corpus and implementation inventory

Acquire all qualifying lists from an accessible export or declared dataset. Deduplicate event submissions while retaining every distinct main/sideboard variant. Record event date, platform, archetype assignment and source for each list; reconcile ranking boundaries and ties explicitly.

Normalize Oracle identities and faces; include generated tokens, emblems and other referenced objects. Where a rule permits naming cards outside the playable pool, supply the necessary catalog metadata without claiming those cards are playable. Pin rules text, Oracle text, Legacy legality, source hashes and the reference-engine revisions.

Produce a card-to-mechanic-to-test matrix and a fixture manifest. Preserve the existing source lists as provenance, and reject unsupported or illegal deck imports before play. The 301-name subset must never silently become the release scope.

### M2 — Establish correctness and performance evidence

Run the relevant original Java tests first and record existing failures. Inventory applicable card tests and shared-rules tests from both projects, including disabled cases. Preserve provenance and applicable licenses when adapting them.

Define language-neutral scenarios containing initial state, scripted choices, controlled randomness and expected assertions. Build Java adapters and a Rust scenario runner around that contract. Translate test intent and assertions; Java test code cannot run unchanged in Rust.

Compare legal decisions and normalized game state at meaningful checkpoints. Control random outcomes explicitly: giving different engines the same seed is insufficient. Investigate mismatches against pinned official rules and Oracle text; agreement between two implementations is evidence, not proof.

Add invariant/property tests, generated interactions and minimized regressions. Every applicable upstream case needs a tracked disposition; an unexplained failure or skipped required case blocks completion.

Capture warm Java baselines on representative workloads and target hardware. Separate engine execution, policy work and recording costs. Define the eventual Rust numerical gate after those measurements, using equivalent workloads rather than different built-in bots.

### M3 — Deliver a complete deterministic headless matchup

Implement the smallest rules slice that can run a complete, fully supported matchup from the scoped decks. Include the real decisions those decks require: opening hands and mulligans, priority and stack, costs and mana, targets, combat, zone changes, triggers and state-based actions. Do not approximate an interaction to make a deck appear supported.

Use compact identities, immutable shared definitions, stable ordering and separate game/policy random streams. Expose typed incremental decisions so target and payment combinations need not be eagerly enumerated. Validate responses before changing state; bots receive actor-specific observations rather than unrestricted engine state.

Record versioned inputs, choices and canonical state checkpoints from this first playable slice. Re-execution must reproduce the trace and result. Use fixed policy-work budgets; keep timestamps and worker metadata outside canonical hashes.

Acceptance includes legal game completion, rejection of illegal choices without mutation, deterministic re-execution and a test proving inspector visibility does not change bot observations.

### M4 — Expand mechanics and cards to the full scope

Prioritize reusable mechanics and complete matchups, guided by M1's matrix. Bring difficult interactions forward: alternate/additional costs, replacement and prevention effects, continuous-effect layers and dependencies, simultaneous triggers, copies, identity across zone changes, hidden information, graveyard interactions and combo loops where required by the corpus.

For each batch: adapt or write failing scenarios, implement the mechanics/cards, run differential checks, then add interaction regressions. Maintain explicit implementation and validation status per card. Tests needing out-of-pool cards require a justified fixture strategy; never silently drop their relevant rule coverage.

Distinguish rules-defined draws and loop handling from computational limits. A watchdog termination is a technical failure, not a Magic draw. Completion requires all selected cards, applicable shared mechanics and unresolved differential cases to pass their gates.

### M5 — Deliver bots and a resumable gauntlet

Add a legal generalist policy and simple deck plans for the frozen archetypes. Cover mulligans, payment/target choices, combat and sideboarding using permitted information. Run the identical compiled policy/configuration in headless and human play.

Reuse Ascencio's principles: persistent workers, immutable fixtures, paired seats/seeds, frozen opponents, atomic completion receipts, cancellation and verified resume. Keep game and match results separate; record technical incidents separately from legitimate outcomes. The same seed does not imply identical trajectories after policies choose different actions.

Validate the same per-game canonical traces across worker counts, interrupted/resumed runs and repeated executions. A completed receipt must neither be duplicated nor accepted against different input hashes. Use an external watchdog to contain hangs without making normal policy choices depend on elapsed time.

### M6 — Deliver the focused Linux client and replay

Build a readable board, zones, stack/priority display, card inspection, targeting/payment controls and text-deck import/selection. Check complete human matches, including mulligans and sideboarding, through the same decision interfaces used by bots. Choose the presentation toolkit after a small board/interaction spike; it must not shape the headless engine.

Provide visual playback with stepping, decision context and optional private-hand inspection. Keep privileged inspection separate from policy observations. Verify deterministic re-execution as a distinct capability; recorded animation or a text log alone does not satisfy it. Pin recording versions and build/content hashes, and report incompatible recordings clearly.

Polish and package the Linux application only after the complete match flow works. All scoped deck imports must either validate and load or produce actionable errors.

### M7 — Optimize and qualify the release

Measure warm games/matches per second, full-gauntlet wall time, decision latency, memory and evidence volume under pinned workloads. Include interactive, graveyard, permanent-heavy and combo fixtures, plus the full release roster. Compare release builds with equivalent policy budgets and required recording enabled.

Profile before changing representation. Target demonstrated costs in allocation, state copying, dependency recalculation, choice construction, worker count and buffered recording. Parallelize independent games first. Add undo-based search state only if measurements justify it and rollback equivalence tests cover it.

Release only when all of the following hold:

- The all-variants corpus is complete and every selected card/mechanic passes its applicable validation matrix.
- Differential disagreements are resolved; no required failure or disabled case is unexplained.
- Canonical traces reproduce across supported Linux configurations, worker counts and resume/re-execution paths.
- Manual play and visual replay pass the focused desktop acceptance flow without hidden-information leakage to bots.
- The gauntlet accounts for every job and technical incident, and meets the numerical throughput gate established from the baseline.

## Inputs and follow-on work

The [accepted interview answers](./GRILL_2026_11_14_rust_mtg/ANSWERS.md) govern product scope. The [engine and Ascencio research](/home/aron/Projects/ascencio/.tmp/RESEARCH_magic_legacy.md) supplies source references and reusable runner principles; its earlier recommendation to integrate a Java engine is superseded by the user's decision to build Rust. The [card provenance table](./GRILL_2026_11_14_rust_mtg/legacy-scope/provisional-card-provenance.csv) documents the initial fixtures.

After version one, add automated policy-improvement campaigns, verified alternative-policy replay, stronger search and additional platforms/formats. Keep engine correctness and content revisions pinned while evaluating policy changes.
