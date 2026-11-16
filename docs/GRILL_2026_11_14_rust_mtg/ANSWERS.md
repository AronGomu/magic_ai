# Grill: Rust MTG engine

Target: level 2 — testable acceptance criteria for a concise high-level plan. No implementation requested.

## Already settled in conversation

- Implement a Rust MTG engine optimized for massive local AI game simulation.
- First scope: two-player Legacy, cards from the current top twenty decks.
- Improve bot decision rules, not Magic gameplay rules.
- Adapt and reuse rules tests from XMage and Forge where applicable.
- Eventual human play against the same AI, with hand visibility or replay inspection.

## Round 1 — questionnaire

Eight questions in round-1.html; accepted answers are recorded below.

## Facts

- Both upstream engines use Java; XMage cards are Java classes and Forge cards primarily text definitions.
- Prior source research is in /home/aron/Projects/ascencio/.tmp/RESEARCH_magic_legacy.md.
- Current metagame sources were located; the accepted ranking window and scope are recorded below.

## Assumptions

Interpretations and remaining data-coverage limits are recorded in Shared understanding below.

## Round 1 — accepted answers

1. Card scope: top 20 archetypes, all observed variants; union of main decks and sideboards.
2. Ranking: recent 30 days, MTGO and paper.
3. Version one: engine and gauntlet first; improvement campaign automation follows.
4. Initial AI: legal generalist plus simple deck plans.
5. Manual interface: polished desktop client in version one.
6. Correctness: all applicable rules tests from both projects plus differential checks; disabled cases triaged and official rules resolve conflicts.
7. Reproducibility: same canonical trace across workers and supported platforms for pinned inputs and fixed search-work budgets.
8. Performance: benchmark before agreeing a numerical gate.

## Round 2 — questionnaire

Supported platforms, desktop acceptance, replay scope and deck management; accepted answers are recorded below.

## Round 2 — accepted answers

1. Linux only initially. Cross-platform trace verification is deferred until additional platforms become supported; worker-count determinism remains mandatory.
2. Focused polished solo-play client; no multiplayer, accounts or story mode.
3. Visual replay plus deterministic re-execution. Alternative-policy branching follows with campaign automation.
4. Existing text deck formats only. User selected import/edit and import/select, clarified "use only txt files already existing formats". Interpretation: import/select existing text decklists; edit files externally, no graphical deck editor in version one.

## Shared understanding

- Spec level: 2 for the requested high-level implementation plan.
- Goal: a correct Rust Magic engine optimized for massive local AI simulation.
- Settled: Linux, two-player Legacy, top twenty archetypes ranked over the recent thirty days from MTGO and paper; all observed variants in a declared dataset; main/sideboard union and required generated/reference objects.
- Version one: rules engine, gauntlet, generalist AI with simple deck plans, focused polished desktop play, text deck imports, visible private information for inspection, visual replay and deterministic re-execution.
- Correctness: adapt applicable rules tests from XMage and Forge, audit skipped cases, compare results and resolve disagreements against pinned official rules/Oracle text.
- Performance: benchmark equivalent workloads before setting a numerical gate.
- Assumptions: externally edited deck files are the intended editing workflow; confirm by correction if needed. An observed card corpus is bounded by its named source and access coverage, not every event worldwide.
- Out of scope: other formats/platforms, graphical deck builder, online multiplayer, story mode, alternative-policy branching and automated improvement campaigns in version one.
- Open factual work: acquire auditable current metagame ranking and qualifying lists; derive selected-card inventory without inventing coverage.

## Research closure — 2026-11-14

The interview is closed at level 2. Engine implementation has not started. Card-corpus research remains partially blocked.

The source-defined current top 20 archetypes are recorded in `legacy-scope/archetypes.json`. One published, complete, recent featured deck per archetype was recovered: 20 decklists, 301 distinct published main/sideboard card names. Every featured deck date falls within the intended 2026-10-16–2026-11-14 inclusive window. The ranking page itself uses the source's default 30-day period, whose precise rolling boundary has not been independently verified. The capture date is not a claim that the final calendar day is complete.

**This is not the requested all-variants card union.** Individual deck and export endpoints returned HTTP 403 access challenges. Featured decks are initial fixtures only; no completeness claim is made. See `legacy-scope/coverage-status.json`, `featured-inventory.json`, `provisional-card-names.txt`, `provisional-card-provenance.csv`, and the importable `featured-decks/*.txt`. Names are as published; Oracle identity normalization and token/reference closure remain pending. Archived source HTML and hashes make the captured subset auditable. The collector is research tooling, not engine scaffolding.

Ranking source: https://www.mtggoldfish.com/metagame/legacy/full?format=legacy

## High-level implementation plan

1. **Freeze the Legacy contract and benchmark fixtures.** Complete acquisition of every qualifying observed list for the 20 selected source archetypes; deduplicate event entries while retaining all distinct main/sideboard variants. Normalize Oracle identities and faces, include required tokens/emblems/reference objects, and freeze rules, legality, source revisions and hashes. Build a card-to-mechanics-to-tests inventory. Reject unsupported imported cards explicitly. Benchmark representative warm in-process Java workloads on the target machine before setting the numerical Rust gate; measure engine, policy and recording costs separately. Acceptance: complete auditable scope, no silently dropped variants, reproducible baseline.

2. **Build the correctness harness before substantial card implementation.** Pin XMage and Forge source revisions; preserve test provenance and applicable license requirements. Extract language-neutral setup/actions/random choices/assertions from applicable card and shared-rules tests, using adapters for Java and Rust. Audit disabled/ignored tests and coverage gaps; Java test source cannot run unchanged as Rust. Differentially compare legal choices and canonical rules state at controlled checkpoints, with matched inputs and randomness. Do not compare built-in bots or raw event formats. Resolve disagreement against pinned official rules and Oracle text; neither engine nor their agreement is proof. Add invariant/property tests, generated interaction cases and minimized regression scenarios. Acceptance: every applicable test is mapped and its status justified; no unresolved required failure or ignored case.

3. **Implement a deterministic Rust rules library.** Keep UI, I/O and scheduling outside the core. Use immutable shared card definitions, compact IDs/state, match-local seeded randomness and stable ordering. Implement the required rules machinery before card-specific shortcuts: zones/identity, turns/priority/stack, costs and mana, targets, triggers, replacement/prevention effects, continuous-effect layers, state-based actions, combat, hidden information and match setup. Use typed incremental choices rather than eagerly enumerating every target/payment combination. Add cards by shared mechanics and difficult interactions, growing from complete matchups to the full corpus. Acceptance: selected cards pass applicable rules and differential tests; illegal choices cannot mutate state; unsupported behavior fails clearly.

4. **Integrate the bot and headless gauntlet in Rust.** Link engine and compiled policy into each persistent worker; keep calls in-process. Reuse Ascencio's scheduling, immutable fixtures, paired seats/seeds, cancellation/resume and evidence-accounting principles. Start with a legal generalist plus simple deck plans, mulligans and sideboarding. Support complete best-of-three matches and diagnostic single games. Policies see only permitted observations; inspector hand visibility cannot alter their input. Use fixed work budgets for policy search, external watchdogs for faults, and classify technical failures separately from rules draws/results. Acceptance: all scoped matchups run, resume correctly and produce identical per-game canonical traces across worker counts.

5. **Add replay and the focused Linux desktop client.** Record versioned inputs, choices, random outcomes, policy/configuration hashes and canonical state checkpoints from the first playable milestone. Exclude timings and worker metadata from deterministic trace comparison. Offer both visual playback with privileged hand inspection and deterministic re-execution; reject incompatible versions clearly. Build a polished solo-play board, stack/priority display, targeting/payment controls, card inspection and text-deck import/selection. Use the identical engine/policy artifacts as the gauntlet. Text files are edited externally; no graphical deck builder. Acceptance: a human can finish matches, inspect decisions, step through a replay and reproduce its canonical trace without granting the bot extra knowledge.

6. **Profile, optimize and qualify the release.** Run correctness-qualified fixed workloads across aggro, interactive, graveyard, permanent-heavy and combo matchups. Measure warm games/matches per second, p95 decision time, memory, trace cost and full gauntlet wall time; compare equivalent policy work and output settings. Tune allocation, state copying, dependency updates, worker count and evidence buffering where measurements justify it. Parallelize independent games first; add reversible search state only if profiling and rollback tests justify it. Acceptance: full selected corpus and test matrix pass, replay/determinism pass, no unexplained failures, and the numerical throughput gate agreed after baseline measurement is met. No Rust speedup is promised in advance.

After version one: automated bot-improvement campaigns, policy-branch replay, stronger search and additional platforms/formats. Preserve these extension points without making them launch requirements.

## Acceptance examples

- Given a valid text deck using the frozen card pool, import preserves card counts and sideboard; an unsupported or illegal list produces a clear validation error before play.
- Given a frozen match, seed, engine and policy, changing worker count preserves the canonical per-game trace. Wall-clock telemetry may differ.
- Given an AI-only or human-versus-AI recording, visual playback exposes decision context and optional private information; re-execution reproduces checkpoints and outcome.
- Given a policy-visible observation, enabling the human inspector does not expose additional hidden information to the policy.
- Given an interrupted gauntlet, resume retains verified completed results and accounts separately for failures and unfinished work.
- Given a selected card or shared mechanic, implementation status requires all applicable tests and resolved differential checks; test counts alone do not establish correctness.
