# ADR 0005: Preconditions never yield negative tests; raises clauses do

Status: accepted

## Context
A `requires` clause states what callers promise. Feeding inputs that violate it and
expecting some behaviour would invent a contract nobody wrote.

## Decision
`requires` only constrains the input space. Negative tests (inputs that must raise) come
only from explicit `raises` clauses.

## Consequences
Out-of-precondition behaviour stays unspecified unless a `raises` clause specifies it.
Generators filter or construct inputs to satisfy `requires`. Probes cannot flag missing
input validation unless a `raises` clause asks for it.
