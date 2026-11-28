# Roadmap

| Phase | Builds | Gate |
|---|---|---|
| P1 Kernel | Obligations, ledger, CAP, Python adapter, probes, policy, CLI | Probes flag 6/6 seeded weak specs and ≥2 of 3 held-out weak specs; ≤1 false alarm on 6 strong specs; replay reproduces 100% of evidence; any single-byte ledger edit detected (kill gate) |
| P2 Delegation loop | MCP server, contract pinning, review-companion notes, Claude Code hooks | 10/10 scripted spec-gaming attempts detected or blocked; full delegate-to-accept loop on 3 obligations |
| P3 Notebook UI | Local web UI: obligation graph, evidence strip, probe survivors, ledger view, input distributions | 4 of 5 users explain a probe survivor unaided (kill gate) |
| P4 Deeper spectrum | CrossHair (bounded), mutmut (code mutation), state-machine invariants, static evidence | Each evidence level catches a seeded bug the level below misses |
| P5 Classroom | Re-executing grader, ledger anchoring, assignment packs, judgment rubric | Ledger grades agree with blind expert review on ≥80% of ≥15 learners' submissions (kill gate) |
| P6 Platform adapters | TypeScript, Rust, Kotlin adapters | Each passes CAP conformance and the ported seed corpus |
| P7 Formal tier | Proof promotion for one clause | One obligation per language proven on ≥1 clause |

## Phase 1: the headless kernel

Phase 1 builds the core with nothing on top. It parses obligation Markdown files and
hashes their contracts, keeps the signed, hash-chained ledger, speaks CAP to the Python
adapter (Hypothesis-backed), runs probes that measure how strong a specification is,
evaluates gates from policy TOML, and exposes it all through the `covenant` CLI as thin
shells over `covenant-engine` service functions. There is no MCP server, no UI and no web
server. Gate G1 is a kill gate: if the probes cannot tell weak specs from strong ones, if
replay cannot reproduce the evidence, or if the ledger misses a single-byte edit, the
project stops or changes course before Phase 2.
