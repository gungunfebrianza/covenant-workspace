# ADR 0004: Evidence is reproducible rather than signed; only human decisions are signed

Status: accepted

## Context
Signing machine-produced evidence proves only who ran a tool, not that the result is true.
Human decisions are what need accountability.

## Decision
Every evidence record carries everything needed to reproduce it: seed, engine settings,
engine and adapter versions, contract hash and implementation hash. Replay checks a record
by re-running it. Only human decisions (accept, waive, mark-freedom) are signed with
ed25519 and appended to the hash-chained ledger.

## Consequences
Evidence has no key management. Replay is a first-class command and a G1 criterion.
Nondeterministic engines must be pinned down, or their evidence cannot count.
