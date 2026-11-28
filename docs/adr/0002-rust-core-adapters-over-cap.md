# ADR 0002: Rust core, language adapters as subprocesses over CAP

Status: accepted

## Context
Covenant must eventually support Python, TypeScript, Rust and Kotlin. The core that
hashes, judges and logs must be trustworthy, and it must not run the code it is judging.

## Decision
The core is Rust and ships as one binary, `covenant`. Each language adapter runs as a
subprocess and speaks CAP (Covenant Adapter Protocol: JSON-lines over stdio). The core
never executes or evaluates host-language code.

## Consequences
Process isolation separates judging from running. A new language means a new adapter, not
a core change. CAP becomes a versioned contract with its own conformance tests. Every call
crosses a process boundary, which costs latency.
