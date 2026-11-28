# ADR 0007: Specification strength is measured by probes, independently of the implementation

Status: accepted

## Context
A passing implementation says nothing about whether the contract is strong. Weak specs
pass wrong code, and an agent can game a weak spec.

## Decision
Probes measure specification strength. Wherever possible they do so independently of the
implementation under test, for example by checking whether the contract rejects plausible
wrong behaviours. Probe results are their own entry in the evidence vector.

## Consequences
G1 is defined by probe accuracy on seeded and held-out weak specs. Probes need their own
seed corpus and a held-out set written only by the human. Probe survivors become a key
review artifact (the Phase 3 UI).
