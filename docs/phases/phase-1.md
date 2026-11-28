# Phase 1 — Kernel

## Goal
A headless kernel. Obligations are parsed and hashed, the signed ledger is hash-chained,
the core runs the Python adapter over CAP, probes measure how strong a specification is,
policy gates are evaluated, and a `covenant` CLI sits over the engine service layer.
No MCP server, no UI, no web server.

## Gate G1 (kill gate)
- Probes flag 6 of 6 seeded weak specs.
- Probes flag at least 2 of 3 held-out weak specs (`examples/held_out/`, written by the human).
- At most 1 false alarm across 6 strong specs.
- Replay reproduces 100% of evidence.
- Any single-byte edit to the ledger is detected.

## Checklist
Titles for 1.2–1.6 are tentative until each prompt arrives.

- [x] 1.0 Bootstrap, invariants and decisions (no product logic)
- [x] 1.1 Obligation model, Markdown parser, contract hashing, `covenant.toml`
- [ ] 1.2 Ledger: hash chain, ed25519 signatures, verification (tentative)
- [ ] 1.3 CAP spec and Python adapter (tentative)
- [ ] 1.4 Probes and the evidence store (tentative)
- [ ] 1.5 Policy gates and engine services: check, probe, status, accept, replay (tentative)
- [ ] 1.6 CLI, demo, G1 evaluation (tentative)

## Human steps
- Create `examples/held_out/` as a Python package (e.g. an empty `__init__.py`) and write
  the held-out weak specs there. Claude Code never touches this directory.

## Toolchain (found at bootstrap, 2026-11-28)
| Tool | Version |
|---|---|
| rustc | 1.99.1 (58cf8f9c3 2026-10-13) |
| cargo | 1.99.1 (5f94df478 2026-08-27) |
| clippy | 0.1.99 |
| rustfmt | 1.10.0-stable |
| uv | 0.12.3 |
| python | 3.15.2 (required: 3.11 or newer) |
| just | 1.58.0 |
