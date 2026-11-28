# ADR 0003: Python + Hypothesis is the first adapter

Status: accepted

## Context
Phase 1 needs one adapter that exercises the whole protocol. That needs mature
property-based generation, shrinking and reproducible seeds.

## Decision
The first adapter is Python. It uses Hypothesis for generation and lives in package
`covenant_py`, with console script `covenant-py`.

## Consequences
Generators map naturally onto Hypothesis strategies. Hypothesis owns example generation
and shrinking, under engine settings fixed by the adapter and the policy. The CAP design
can lean toward Python at first; the Phase 6 conformance tests correct for that.
