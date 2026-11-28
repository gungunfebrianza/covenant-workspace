# ADR 0001: The obligation is the unit of work

Status: accepted

## Context
Agent-assisted work needs a unit that a human can review, an agent can be handed, and
evidence can attach to. Tickets and files are too coarse, and tests alone carry no intent.

## Decision
The unit of work is the obligation: a contract (requires / ensures / raises / modifies),
an input space (generators), and a pointer to code. Each obligation is one Markdown file
with TOML front matter, kept in the repo next to the code it describes.

## Consequences
Obligations are versioned, diffed and reviewed with ordinary git tooling. The core needs a
Markdown + TOML parser. Contract identity has to come from the semantic parts only, so that
prose edits do not churn hashes.
