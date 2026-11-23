# Opposition Agent validation

Base revision `d2bfacaa`. Frozen Oracle identity
`1f438b8f-fe23-4f3b-ab2e-f6c33676c462`.

The registered Human Rogue is a 3/2 with flash and costs `{2}{B}`. The
search controller receives the search decision and the searcher's hand
during the supported own-library search window. Cards found in the library
receive the existing identity-bound exile play permission. Normal cast and
land timing apply.

Casting from that permission can spend actual mana on colored symbols
regardless of the mana's color. The payment engine keeps the printed cost
and cost adjustments, reserves explicit colorless requirements, and still
supports hybrid and Phyrexian choices. The paid pool allocation reflects
the mana actually spent.

Both seat orientations flashed the Agent in before a fetch or tutor
resolved, checked the private hand and search observations, removed the
Agent, and advanced to the next turn. The beneficiary then played the
exiled Island or cast the exiled Lightning Bolt using blue mana. All four
strict recordings verified. The payment unit test covers hybrid and
Phyrexian symbols and rejects missing colorless mana.

Run `cargo test --locked --offline -p mtg-runner --lib search_exile` under
the shared build lock. Set `SEARCH_EXILE_EVIDENCE_DIR` to an existing
directory to export the recordings.

The source audit counts 169 of 745 selected identities and 355 of 1,595
variants with complete definitions. The new definition completes the
variant shared with Bojuka Bog and Otawara,
`e143f2905c12bb016a9db5f98bed339311ed4b07980a96298b9a99a118765a03`.

The pinned test trees include XMage's `OppositionAgentTest` and
`TakeControlWhileSearchingLibraryTest`, and a Forge Monte Carlo deck
reference. Exact native execution, separate control boundaries in combined
zone searches, indirect original applicability, independent whole-card
review, live desktop acceptance, production admission, and A01 campaign
qualification remain open.
