# Architecture

**Obligations.** Each obligation is a Markdown file with TOML front matter, stored in
the repo. The core parses it. Adapters get the parsed model as JSON and never re-parse
Markdown.

**Contract hash.** SHA-256 over the canonical JSON of the semantic parts only: id, target,
witness, signature, requires, ensures, raises, modifies, generators, helpers. Prose and
tier are left out, so editing the explanation does not invalidate evidence. The file format
and the exact hash input are specified in `docs/OBLIGATION_FORMAT.md`. JCS is provided by
the `serde_json_canonicalizer` crate, which is tested against the RFC 8785 examples.

**Implementation hash.** The adapter computes it. In Phase 1 it is the SHA-256 of the
source file that defines the target. Known limitation: a change in another imported
module goes undetected.

**Evidence.** Records live at `.covenant/evidence/<obligation-id>/<digest>.json`. The
core computes the digest: SHA-256 over the canonical JSON of the record, timing fields
excluded.

**Ledger.** `.covenant/ledger.jsonl`, append-only and hash-chained. Canonical JSON is
RFC 8785 (JCS). Ledger entries hold no floating-point numbers: durations are integer
milliseconds and rates are integer basis points.

**Keys.** ed25519, kept outside the repo under `$COVENANT_HOME` or
`$XDG_CONFIG_HOME/covenant/keys/`, with file mode 0600.

**Exit codes.** 0 ok · 1 findings (lint errors, failed evidence, unmet gate) · 2 usage
error · 3 refused (a human action from a non-interactive process, or a gate not met) ·
4 internal error.

**Adapters.** Subprocesses that speak CAP, which is JSON-lines over stdio. The spec will
be `docs/CAP.md`, written in a later Phase 1 prompt.

## Crate graph

```
covenant-model  <-  covenant-ledger, covenant-cap, covenant-policy  <-  covenant-engine  <-  covenant-cli
```

`covenant-cli` may also depend on `covenant-model` directly, for `PRODUCT_NAME` and shared
types. The CLI contains no logic: each command calls one engine function and renders its
typed, versioned result (`--json`).

## Allowed dependencies

Any dependency not listed here needs the human's approval first.

**Rust:** clap (derive), serde, serde_json, toml, sha2, hex, ed25519-dalek, rand (or
getrandom) for key generation only, pulldown-cmark, thiserror, anyhow (CLI crate only),
time, tempfile, and one RFC 8785 canonicalization crate. Check that the crate is
maintained; if none is, implement JCS for our own value types and test it against the
RFC's examples.
Dev-only: proptest, assert_cmd, predicates, insta.

**Python:** hypothesis. Dev-only: pytest, ruff. Build-only: uv_build (PEP 517 backend).
