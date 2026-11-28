# ADR 0008: Gates are policy (TOML); every override is a signed, logged waiver

Status: accepted

## Context
What counts as "done" differs between projects and obligation tiers. Hard-coding it, or
allowing silent overrides, either blocks work or erodes trust.

## Decision
Gates are defined in policy TOML and evaluated by the core. A gate is bypassed only
through a waiver: a human action that names the human, carries a non-empty rationale, is
signed with that human's key, and is appended to the ledger.

## Consequences
Policy can be reviewed and diffed like code. Every exception is attributable and
auditable. No flag, environment variable or test hook can bypass a gate.
