# Dismember validation

Base revision `fdab474f`. Frozen Oracle identity
`fd74f8eb-0253-42dd-8277-186d4934da38`.

Dismember uses the shared targeted instant, Phyrexian payment, and continuous
effect rules. It costs one generic mana and two black Phyrexian symbols, and
gives a target creature −5/−5 until end of turn.

Both seat orders verified all three splits between black mana and life. The
invalid land target left the Session unchanged before the legal cast. Staged
funding charged the expected 0, 2, or 4 life, and Hogaak's 8/8 stats became
3/3 on resolution and returned to 8/8 at cleanup. All six recordings
verified with both player observations and exact replay re-execution.

Run `cargo test --locked --offline -p mtg-runner --lib dismember` under the
shared build lock. Set `DISMEMBER_EVIDENCE_DIR` to an existing output
directory to export the recordings.

The source audit counts **160 of 745 selected definitions** and
**348 of 1,595 variants with complete definitions**. The newly complete
variant is
`6be7eecb03fec656af3b46a4fdeeb86ac0820dcf47d876a99d718210cee9f8e3`.

The pinned test trees contain Dismember references in XMage's
`PhyrexianManaTest` and `CommanderColorIdentityTest` and Forge's
`FlatMonteCarloVintageMetaTest`. Original-case applicability and execution,
authored native comparisons, independent whole-card review, live desktop
acceptance, production admission, and A01 campaign qualification remain open.
