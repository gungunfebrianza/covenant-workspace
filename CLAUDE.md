# Covenant — working rules for Claude Code

## What this is
Covenant is a contract-first workspace for agent-assisted software engineering.
The unit of work is the obligation: a contract (requires / ensures / raises / modifies),
an input space (generators), and a pointer to code. Evidence about an obligation is a
vector of independent records, each with a strength (informal, sampled, bounded, proven).
Humans close obligations; every human decision is signed and appended to a
hash-chained ledger.

## Architecture
- Rust core (`crates/`), one binary `covenant`. The core parses, hashes, schedules,
  judges and logs. It never evaluates host-language code.
- Language adapters (`adapters/`) run as subprocesses speaking CAP (Covenant Adapter
  Protocol: JSON-lines over stdio, spec in docs/CAP.md). Python is the first adapter.
- Every CLI command is a thin shell over a service function in `covenant-engine` that
  returns a typed, versioned JSON result (`--json`). Phase 2 wraps the same functions
  as MCP tools, so no logic lives in the CLI layer.

## Invariants (never break these; if a task seems to need it, stop and ask)
1. The core never executes or evaluates host-language expressions.
2. Evidence is never merged into a single boolean, count or score: not in types, JSON
   or CLI output. Status is a vector, one entry per evidence kind.
3. Every evidence record is reproducible: it carries seed, engine settings, engine and
   adapter versions, contract hash and implementation hash.
4. Evidence whose contract hash or implementation hash no longer matches is stale and
   never counts toward a gate.
5. Preconditions (`requires`) never generate negative tests. Only `raises` clauses do.
6. The ledger is append-only. Never rewrite, reorder or delete entries of a real ledger.
7. Every acceptance, waiver and intended-freedom decision names a human and carries a
   non-empty rationale, and is signed with that human's key.
8. Engine settings (max_examples, deadlines, seeds) are owned by the adapter and the
   policy, never by obligation code.
9. There is no environment variable, flag or test hook that lets a non-interactive
   process perform a human action. Test human actions at the service layer with test
   keys, never by bypassing the CLI's TTY check.

## Rules for you, Claude Code
- Never weaken, skip or delete a test or a contract clause to make something pass. If a
  test or clause is wrong, say so in your report and let the human decide.
- Never create, edit or delete anything under `examples/held_out/`.
- Never run `covenant accept`, `covenant waive`, `covenant mark-freedom` or
  `covenant keygen`, and never read files under the human's key directory.
- Do not commit or tag. List the files you changed; the human reviews and commits.
- Stay inside the current phase. Ideas for later phases go to `docs/BACKLOG.md`, one
  line each.
- Ask before adding a dependency that is not listed in docs/ARCHITECTURE.md.
- Run `just check` before every report. Report numbers, not adjectives: tests run,
  passed, failed, skipped; probe counts; durations.
- Prefer small, boring code. No clever macros in the core.

## Commands
- `just setup`, `just check`, `just test-rust`, `just test-py`, `just demo`
