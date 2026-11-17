# C03 — Publish the full selected-card dependency backlog

## What to build

Turn the reconciled selected pool into an executable one-card-per-Oracle backlog for parallel implementation and qualification.

Execution lane: Corpus and card. Status: backlog publication implemented; parent review pending. No card, mechanic or deck qualification granted.

## Acceptance criteria

- [x] Create or reuse exactly one Markdown card ticket per selected Oracle identity, including implemented cards awaiting qualification.
- [x] Include pinned abilities, source-list usage, existing evidence, explicit mechanic/token dependencies and end-to-end acceptance.
- [x] Create missing reusable mechanic tickets and real linked blocker edges; record provisional candidates separately.
- [x] Prioritize nearest complete matchups and high-fan-out primitives; choose the next matchup and link its qualification ticket.
- [x] Add every required card/mechanic/deck prerequisite to A01 before it becomes ready; generating the backlog does not certify the cards.

## Blocked by

- [P01 — Reconcile card implementation and qualification coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [S02 — Freeze the selected card pool and its legality dependencies](s02-freeze-the-selected-card-pool-and-its-legality-dependencies.md)

## Delivery and acceptance evidence

The [full selected index](selected/README.md), [dependency report](../../docs/coverage/c03/REPORT.md)
and [validation receipt](../../docs/coverage/c03/VALIDATION.md) publish 745 exact playable
Oracle owners (33 reused, 712 new), 67 semantic object definitions, eight residual
family mechanic gates and 20 deck/plan gates covering all 1,595 frozen variants.
Every frozen row, exact ability/face, exception, source-list usage, rule/keyword
binding, bounded evidence and missing per-ability test obligation is retained in
[the machine-readable graph](../../docs/coverage/c03/backlog.json).

A01 receives every card/object/mechanic/deck prerequisite. F02 receives explicit
interactive, graveyard, permanent-heavy and combo deck qualifications and A01;
Q02 remains the next matchup under the preserved Q01 findings. Definition
references are distinguished from blocker edges to avoid semantic self/meld
cycles. The 1,111 unresolved observations retain source-specific expansion
prerequisites outside release membership.

Eighteen C03/Q01 Python tests pass; 846 publication files reproduce byte-for-byte.
The broader 80-test run has one S02 setup error caused by 11 recovery-source hash
mismatches already present in committed main, with no C03 runtime changes. The
failure, expected/actual hashes and unchanged-from-baseline proof are preserved
in the validation receipt. This does not reopen frozen membership or repair
historical evidence; parent must resolve the independent freeze-integrity issue.
No native build/test, runtime edit, qualification promotion, subagent, merge,
remote or PR was performed. M01 retains the native BUILD slot.
