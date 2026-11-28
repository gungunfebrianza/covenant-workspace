# ADR 0006: Evidence is a vector; status is never merged

Status: accepted

## Context
Collapsing evidence of different strengths (informal, sampled, bounded, proven) into one
pass/fail or score hides which guarantees actually exist.

## Decision
Status is a vector with one entry per evidence kind. No type, JSON output or CLI output
merges evidence into a single boolean, count or score.

## Consequences
Gates are written over the individual entries. UIs and reports must show several values
at once. There is no single "green" to game.
