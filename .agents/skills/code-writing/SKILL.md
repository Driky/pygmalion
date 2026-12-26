---
name: code-writing
description: Language-agnostic design rules for writing production code in any repo. Use when writing or refactoring functions, modules, or APIs in any language. Covers symmetric shapes for sibling functions at parallel scopes, boundary and state rules (record don't reconstruct, one source for shared values, atomic multi-writes, logged degraded paths, structured inputs), and local readability (narrowest types, simple interpolation slots, hoisted invariant work). Language-specific idioms live in the per-language skills (python-writing, typescript-writing, go-writing, and rust-best-practices for Rust) when they exist.
user_invocable: true
---

# code-writing

Design rules that hold in every language. The per-language skills
(`python-writing`, `typescript-writing`, `go-writing`, and
`rust-best-practices` for Rust) own idiom-specific rules; this skill owns
the shapes that stay the same regardless of syntax.

`rust-best-practices` is a vendored third-party handbook, not a house-written skill, so it does not follow the `<language>-writing` name. Its "House rules" section lists where this skill, `test-writing`, and the `CLAUDE.md` files take precedence over the handbook; when writing Rust, load both skills and read that section first.

## Symmetric APIs for parallel concepts

When a module exposes functions for the same operation at parallel scopes
(workflow vs step, list vs detail, create vs update), give them a symmetric
shape:

- same naming pattern (`build_workflow_metadata` / `build_step_metadata`,
  not `build_workflow_metadata` / `build_step_labels`)
- same parameter style
- same return type, even if one scope's extra dimension is empty today
  (return the full metadata object with empty annotations, not a bare
  label dict)

Call sites can then treat scopes uniformly, and the empty dimension gaining
content later is a body change, not a signature migration.

If you deliberately break symmetry, say why in the docstring; an
undocumented asymmetry reads as an oversight and attracts review comments.

## Boundaries and state

### Record, don't reconstruct

When code A generates a path, key, or identifier that code B will later
need, do not have B re-derive or regex-parse A's format. Either persist the
generated value where B can read it (a column, a metadata field), or make
both sides call one shared builder function that owns the format. A regex
that parses a string your own system composed is a red flag: the format is
now an implicit contract duplicated in two places, and a change to the
writer silently breaks the reader. If persisting is out of scope (for
example the value is only resolved later by an external system), at minimum
centralize composition and parsing in one module and say in the PR why
persistence was deferred.

### One source for shared values

Before typing a distinctive literal (a color triple, a long class string, a
size, a message), search the repo for it. If it already exists, import it,
or move it into one module both call sites read from. A value retyped
verbatim is an unstated contract: a later change to one copy silently
misses the other. When two tables cover the same set of variants (tone
maps, status maps), they use the same key names (`warn` everywhere, not
`warn` in one and `warning` in the other), ideally typed off one exported
key type so a mismatch fails to compile.

### Name with the domain's established terms

Identifiers, comments, and test titles use the term the underlying system or domain already uses for the concept. Take it from, in this order: the API field, the platform's own docs (Kubernetes resource `requests` and `limits`, Argo `steps`), the existing user-facing copy, or the project glossary in the repo's `CLAUDE.md` when it has one. Do not invent a metaphor ("book", "reserve", "claim") for a concept that already has a name.

A term already in the codebase is not proof it is right. Before reusing a word you would not have picked yourself, check it against the source system. If it disagrees, use the established term in your change and flag the old usages for a separate `refactor:` commit, rather than spreading them further.

### Multi-write operations are all-or-nothing

A function that performs several dependent writes (rows, objects, files)
must either run atomically or state in its docstring why partial completion
is safe. Default to the platform's transaction primitive (Django: wrap the
write sequence in `transaction.atomic()`). When a write crosses systems
that share no transaction (database plus object storage), order the steps
so the cheap-to-orphan side goes first, and add compensation on failure.
"It probably won't be interrupted" is not a design.

### Degraded paths get logged

Catching an exception and continuing (skip an item, fall back to a default,
return early) is sometimes right, but never silently. Every swallowed
exception gets a log line at warning level (or info for genuinely expected
races) naming what was skipped and why. In Python, that means a
module-level `logging.getLogger(__name__)` logger; never `print()`. A bare
`continue` or `pass` in an except block is a bug report waiting to be
undiagnosable. In Rust, the same holds for the fallbacks that discard an
`Err` (`.ok()`, `unwrap_or_default()`, `let ... else { continue }`): see
"Fallbacks that swallow an error" in `rust-best-practices`.

### Boundary inputs that encode structure

When a parameter is a decomposed form of something with a canonical joined
syntax (path parts, key segments, header name/value pairs), either accept
the joined form and split it yourself, or validate each part cannot contain
the separator. An unvalidated parts list silently accepts `["a/b"]` and
produces a structure the joined form could never express.

### Errors name the value they refuse

A validation or refusal message names the offending value whenever the
caller cannot see it in their own request: stored or legacy data, partial
updates that only flip a flag (`{"is_active": true}`), bulk or indirect
operations. "This variable's key is invalid" forces the client to look the
key up again; "The key 'MY VAR' is invalid" does not. Quote the value so
surrounding whitespace shows. Put it in a structured field when the error
contract has one, and in the message text regardless. Name identifiers
(keys, names, ids), never secret values: a variable flagged secret shows its
key, not its value. The refusal test asserts the identifying value appears
in the response.

### Subscribe to the narrowest slice

A reactive subscription (store selector, observable, memo dependency list, computed property) depends on the smallest value the consumer actually reads, ideally primitives or ids. Equality checks on derived collections compare element identity, so any upstream update that rebuilds an element, even one unrelated to what is displayed, counts as a change and fires the consumer. Resolve full objects after the subscription, not inside it. The per-language skill holds the library specifics (`typescript-writing` for zustand and ReactFlow).

### Global input handlers name their surface

A window- or document-level input handler (keyboard shortcuts, global pointer handlers) acts only when the event comes from inside the surface it serves: check that the event target is contained in that surface's element, or attach the listener to the surface itself. A skip list ("ignore inputs, textareas, contenteditable") breaks silently every time someone adds another focusable control elsewhere on the page, and a destructive key (Delete, Backspace) then fires from a button or tab. When a new focusable control lands next to a surface with shortcuts, add one test: focus the control, press the destructive keys, assert nothing happened.

## Local readability

### Fully annotated signatures in gradually typed languages

In a language where types are optional (Python), annotate every new or modified signature fully: all parameters and the return. A half-annotated signature reads as finished and attracts the review comment anyway. The per-language skill holds the details (`python-writing`). Languages that already enforce types on signatures (Go, Rust, TypeScript under `noImplicitAny`) need no extra rule.

### Narrowest type that states intent

Give a variable the narrowest type its reads justify. A counter that is
only ever compared to zero is a boolean; a list built only to check
emptiness is a boolean; a dict used only for membership is a set. The type
of a local is documentation of how it will be used.

### Keep interpolation slots simple

Interpolation slots (Python f-strings, TypeScript template literals) hold
plain names or simple attribute access. Function calls, conditionals, or
anything with its own quoting goes into a named local first; the name
documents what the slot means and the string reads left to right.

### Hoist invariant work

Inside a loop, anything whose value depends on less than the full loop
variable gets computed outside the loop, or once per coarser key via a
small dict cache. Database and network calls inside loops get this scrutiny
first: ask "what does this call actually vary on?" If one such value in the
function is already precomputed (an `_x_by_step` map), every sibling value
with the same key granularity gets the same treatment; a half-hoisted
function attracts exactly this review comment.
