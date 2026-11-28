# Obligation format, version 1

This document is the specification for the `covenant-model` parser. If the parser and this
document disagree, the parser has a bug.

## File layout

An obligation file is UTF-8 Markdown (an optional BOM is ignored) and has two parts:

1. **Front matter.** The first line is `+++`. The front matter runs to the next line that is
   exactly `+++`, and everything between the two lines is TOML. Trailing whitespace on
   either delimiter line is ignored.
2. **Body.** Everything after the closing `+++` is CommonMark.

LF, CRLF and CR line endings are all accepted.

## Front matter

| Field | Required | Shape |
|---|---|---|
| `covenant` | yes | integer; must be `1` |
| `id` | yes | dotted lowercase: `^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$`, unique across the project |
| `target` | yes | `<language>:<module path>:<attribute>` (see below) |
| `witness` | no | same shape as `target`: a reference implementation, used by output-mutation probes |
| `tier` | no | `T0`, `T1`, `T2` or `T3`; default `T0` |

Any other field is an error.

A target is three parts separated by `:`:

- **language:** `^[a-z][a-z0-9_]*$`
- **module path:** one or more identifiers joined by `.`
- **attribute:** one or more identifiers joined by `.`

An identifier is `^[A-Za-z_][A-Za-z0-9_]*$`.

## Contract blocks

A fenced code block, using backticks or tildes, is a **contract block** when the first
whitespace-separated word of its info string is one of the keywords below. Every other
fenced block (for example ```` ```python ```` used as an illustration), every indented
code block and all other Markdown is **prose**. Prose is ignored by the parser and excluded
from the contract hash.

| Info string | Arguments | Content | Meaning |
|---|---|---|---|
| `signature` | none | `name(p: T, ...) -> R` | Parameter names and type strings, and the return type string. Type strings are opaque to the core. Exactly one per obligation. |
| `requires` | none | one expression | The domain. Several blocks are conjoined. Never produces negative tests. |
| `ensures [name]` | 0 or 1 | one expression | Must hold on every non-exceptional input. `result` and `old.<param>` are in scope. |
| `raises <Exception> [name]` | 1 or 2 | one expression (the condition) | For inputs in the domain where the condition holds, the call must raise `<Exception>` or a subclass. |
| `modifies` | none | `nothing`, or comma-separated parameter names | The frame. Parameters outside it must be unchanged after the call. At most one per obligation. |
| `generate <param>` | exactly 1 | one strategy expression | The input space for one parameter. At most one per parameter. |
| `helpers` | none | host-language code | Imports and helper functions available to every other block. Several blocks are kept in order. |

The core never evaluates any of these expressions. It stores each one as an opaque string.

**Argument syntax:**

- A clause name (for `ensures` and `raises`) and a parameter name (for `generate`) are
  identifiers.
- An exception name is one or more identifiers joined by `.`.

**Names:**

- Every `ensures` and `raises` block has a name, and the names are unique per obligation.
  Both kinds share one namespace.
- An unnamed `ensures` block gets the name `ensures_<n>`, and an unnamed `raises` block gets
  `raises_<n>`. `<n>` is the 1-based position of that block among all blocks of its kind, in
  document order.
- The name `call` is reserved for unexpected exceptions (Prompt 1.3).

### Signature grammar

```
signature  := name "(" [ param ( "," param )* ] ")" "->" type
param      := name ":" type
```

- `name` is an identifier.
- `type` is any non-empty text, with leading and trailing whitespace trimmed.
- A `,` or `:` counts as a separator only at bracket depth 0, so `dict[str, int]` is a
  single type. The brackets counted are `()`, `[]` and `{}`.
- Whitespace, including newlines, is allowed between tokens.
- Parameter names are unique.

The canonical rendering is `name(a: T, b: U) -> R`.

## Normalization

Before anything is parsed, the whole file has its line endings converted to LF and the
trailing spaces and tabs stripped from every line. Line numbers do not change, and neither
do the columns of the text that remains. Then every block's content is normalized before it
is stored in the model or hashed:

1. Line endings become LF.
2. Trailing whitespace (spaces and tabs) is stripped from every line.
3. Leading and trailing blank lines are stripped.

Leading indentation is kept, because it is significant in host languages.

## Contract hash

The contract hash is the lowercase hex SHA-256 of the RFC 8785 (JCS) canonical JSON of this
object. All strings in it are normalized as described above:

```json
{
  "id": "<id>",
  "target": "<target as written>",
  "witness": "<witness as written>" | null,
  "signature": { "name": "...", "params": [{ "name": "...", "type": "..." }], "returns": "..." },
  "requires": ["<expr>", ...],
  "ensures": [{ "name": "...", "expr": "..." }, ...],
  "raises": [{ "exception": "...", "name": "...", "expr": "..." }, ...],
  "modifies": ["<param>", ...],
  "generators": { "<param>": "<strategy>", ... },
  "helpers": ["<code>", ...]
}
```

- Lists keep document order.
- `modifies` is `[]` when the block says `nothing` or is missing.
- Prose, `tier`, `covenant`, line numbers and the file path are excluded.

## Lint

Lint is structural only; semantic checks are probes (Prompt 1.4). Each diagnostic has a
file, a line and a column (both 1-based) and a stable code. Errors exit 1. Warnings alone
exit 0.

### Errors

| Code | When |
|---|---|
| `front-matter` | Missing or unclosed `+++`, unparsable TOML, a missing or unknown field, a malformed `id`, or a bad `tier` |
| `format-version` | `covenant` is not `1` |
| `target` | Malformed `target` or `witness` |
| `missing-signature` | No `signature` block |
| `signature` | The signature does not match the grammar |
| `no-ensures` | No `ensures` block |
| `missing-generator` | A parameter has no `generate` block |
| `unknown-generator` | A `generate` block names a parameter that is not in the signature |
| `duplicate-name` | Two `ensures`/`raises` blocks share a name, explicit or generated |
| `reserved-name` | An `ensures` or `raises` block is named `call` |
| `modifies-unknown` | `modifies` names something that is not a parameter (including `nothing` mixed with names) |
| `block-header` | A contract block has the wrong number of arguments, or a malformed name |
| `empty-block` | A contract block is empty after normalization |
| `duplicate-block` | A second `signature` or `modifies` block, or a second `generate` for the same parameter |
| `duplicate-id` | Two files declare the same `id` (project-level) |

### Warnings

| Code | When |
|---|---|
| `unnamed-ensures` | An `ensures` block has no name |
| `unnamed-raises` | A `raises` block has no name |
| `no-modifies` | No `modifies` block; it is treated as `nothing` |
| `no-witness` | No `witness`; output-mutation probes will be unavailable |

If the front matter fails (`front-matter`, `format-version`), no further checks run on that
file. If the signature fails to parse, the checks that need its parameters
(`missing-generator`, `unknown-generator`, `modifies-unknown`) are skipped.

## Project config: `covenant.toml`

```toml
[project]
obligations = ["examples/seed/obligations"]   # directories searched recursively for *.md

[adapters.python]
command = ["covenant-py"]   # resolved from the project venv
paths = ["."]               # added to sys.path before importing targets
```

Unknown fields are errors. Every `*.md` file under an obligations directory is an
obligation file.

## Open questions

Each item below records the behaviour implemented now. All of it is provisional until the
human decides.

1. **`ensures_<n>` numbering.** Is `<n>` the position among all `ensures` blocks or among
   the unnamed ones only? Implemented: among all. A collision with an explicit name is a
   `duplicate-name` error.
2. **Unnamed `raises` blocks.** The source gave no generated name. Implemented:
   `raises_<n>`, numbered the same way as `ensures_<n>`.
3. **Name namespace.** Do `ensures` and `raises` names share one namespace? Implemented:
   yes, so that evidence records can be keyed by clause name.
4. **Order and the hash.** Reordering `requires`, `ensures`, `raises` or `helpers` blocks
   changes the hash, even though `requires` is a conjunction. Implemented: document order is
   hashed.
5. **Signature features.** Defaults, `*args`, `**kwargs`, `/` and `*` markers, unannotated
   parameters, a trailing comma, and quoted strings containing `,` or `:` inside a type
   (`Literal["a,b"]`) are not covered by the grammar. Implemented: all rejected as
   `signature`, except that quotes are not understood, so a quoted `,` at depth 0 splits
   the parameter.
6. **Signature name vs target attribute.** Must the signature name equal the last segment
   of the target attribute? Implemented: no check.
7. **Errors added beyond the source list.** `missing-signature`, `block-header`,
   `empty-block` and `duplicate-block` were not in the prompt's list. They were added
   because the model cannot be built without them.
8. **Several `helpers` blocks.** Implemented: allowed, and kept as an ordered list.
9. **Unknown front-matter fields.** Implemented: an error (`front-matter`) rather than a
   warning.
10. **Target shape.**
    - Implemented: a dotted attribute (`Class.method`) is allowed.
    - The language is not checked against `[adapters]`.
    - The witness language is not required to equal the target language.
11. **Which files are obligations.** Implemented: every `*.md` under an obligations
    directory, so a `README.md` placed there fails lint.
12. **`covenant init` defaults.** Implemented: the obligations directory is `obligations/`,
    and `policy.toml` is written at the project root.
13. **`modifies` details.**
    - Implemented: `nothing` mixed with names is `modifies-unknown`.
    - Duplicate names are deduplicated, keeping first-occurrence order.
14. **Signature hashing.** The hash covers the parsed signature, not its text, so
    `f(x:int)->int` and `f(x: int) -> int` hash the same. Whitespace inside a type string
    (`list[ int ]`) is not normalized and does change the hash.
15. **Placeholders.** `covenant new` writes TODO placeholders, which lint does not flag.
16. **Missing `requires`.** A missing `requires` block means the domain is every generated
    input. Implemented: no warning.
17. **Multi-line types.** A type string may span lines, and the return type is everything
    after `->`. So `f() -> int` followed by a stray second line of text parses, with that
    line included in the return type. Should a type be limited to one line? Implemented:
    no limit.
18. **Whole-file whitespace stripping.** Trailing whitespace is stripped from every line of
    the file before parsing, which includes the TOML front matter. A multi-line TOML string
    would lose its trailing whitespace. No front-matter field is multi-line today.
