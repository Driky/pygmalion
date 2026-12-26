---
name: rust-best-practices
description: >
  Rust idioms for writing production code, based on Apollo GraphQL's best practices handbook. The per-language skill for Rust, on top of the language-agnostic rules in the code-writing skill. Use this skill when:
  (1) writing new Rust code or functions,
  (2) reviewing or refactoring existing Rust code,
  (3) deciding between borrowing vs cloning or ownership patterns,
  (4) implementing error handling with Result types,
  (5) optimizing Rust code for performance,
  (6) writing tests or documentation for Rust projects.
license: MIT
compatibility: Rust 1.70+, Cargo
metadata:
  author: apollographql
  version: "1.1.0"
  source: https://github.com/stolinski/s-stack/tree/main/skills/rust-best-practices (commit 92193a25c2)
user_invocable: true
---

# Rust Best Practices

Apply these guidelines when writing or reviewing Rust code. Based on Apollo GraphQL's [Rust Best Practices Handbook](https://github.com/apollographql/rust-best-practices).

This is the per-language skill for Rust, the counterpart of `python-writing` and `typescript-writing`. Read the `code-writing` skill first: it owns the design rules that hold in every language, and this skill only covers what is specific to Rust.

## House rules

Everything below this section, and every file under `references/`, is the vendored handbook, unchanged apart from the `TODO` line of the quick reference. It was not written for these repos, so where it disagrees with a house skill or a `CLAUDE.md`, the house rule wins. The known disagreements:

### Tests

The `tdd` skill owns the cycle and the `test-writing` skill owns the shape of a test. Chapter 5 only adds the Rust mechanics (`#[cfg(test)]` modules, doc tests, `rstest`, `insta`).

- Literals are named values at the top of the test body. The handbook's examples inline them (`Some(-5)`, `"abcd"`); do not copy that.
- Parameterize as soon as two tests exercise the same code path with only data varying. The Rust idiom is `rstest` with a label on every row (`#[case::first_letter("ab")]`), so each case reports under its own name. The handbook treats `rstest` as optional; here it is the default for homogeneous cases.
- Test function names state the behavior in the domain's terms. A nested `mod` named after the unit is fine; the `test_` prefix and "happy path" names are not.
- No `#[ignore]` placeholder tests and no test written ahead of its cycle. One failing test per red commit.

### Comments and TODOs

The handbook asks for an issue reference on every `TODO` (`// TODO(#42): ...`, `// See issue #123`) and links comments to numbered decision records. Do neither. Source and test files carry no ticket IDs, issue numbers, or decision-record numbers, and a commit hook blocks them. Explain the why in plain terms in the comment. If work is left over, file the ticket and leave no `TODO` behind.

`todo!()` and `unimplemented!()` do not get committed: a stub for code that does not exist yet is dead code.

### Fallbacks that swallow an error

`code-writing` says degraded paths get logged. Several idioms the handbook recommends discard an error without a trace: `.ok()`, `unwrap_or_default()`, `unwrap_or_else(|_| ...)`, `let _ = fallible()`, and `let Ok(x) = ... else { continue }`. When the discarded side is an `Err` (not an expected `None`), log it before falling back, naming what was skipped and why:

```rust
let Ok(manifest) = parse_manifest(&raw)
    .inspect_err(|err| tracing::warn!(kit = %kit_name, "skipping kit, manifest unreadable: {err}"))
else {
    continue;
};
```

### Error messages name the refused value

`code-writing` says errors name the value they refuse. In `thiserror` terms: the variant carries the offending identifier as a field and the `#[error("...")]` string interpolates it, quoted (`#[error("the key '{key}' is invalid")]`). A unit variant with a fixed message is only enough when the caller can see the value in their own request. Never put a secret value in the field.

## Best Practices Reference

Before reviewing, familiarize yourself with Apollo's Rust best practices. Read ALL relevant chapters in the same turn in parallel. Reference these files when providing feedback:

- [Chapter 1 - Coding Styles and Idioms](references/chapter_01.md): Borrowing vs cloning, Copy trait, Option/Result handling, iterators, comments
- [Chapter 2 - Clippy and Linting](references/chapter_02.md): Clippy configuration, important lints, workspace lint setup
- [Chapter 3 - Performance Mindset](references/chapter_03.md): Profiling, avoiding redundant clones, stack vs heap, zero-cost abstractions
- [Chapter 4 - Error Handling](references/chapter_04.md): Result vs panic, thiserror vs anyhow, error hierarchies
- [Chapter 5 - Automated Testing](references/chapter_05.md): Test naming, one assertion per test, snapshot testing
- [Chapter 6 - Generics and Dispatch](references/chapter_06.md): Static vs dynamic dispatch, trait objects
- [Chapter 7 - Type State Pattern](references/chapter_07.md): Compile-time state safety, when to use it
- [Chapter 8 - Comments vs Documentation](references/chapter_08.md): When to comment, doc comments, rustdoc
- [Chapter 9 - Understanding Pointers](references/chapter_09.md): Thread safety, Send/Sync, pointer types

## Quick Reference

### Borrowing & Ownership
- Prefer `&T` over `.clone()` unless ownership transfer is required
- Use `&str` over `String`, `&[T]` over `Vec<T>` in function parameters
- Small `Copy` types (≤24 bytes) can be passed by value
- Use `Cow<'_, T>` when ownership is ambiguous

### Error Handling
- Return `Result<T, E>` for fallible operations; avoid `panic!` in production
- Never use `unwrap()`/`expect()` outside tests
- Use `thiserror` for library errors, `anyhow` for binaries only
- Prefer `?` operator over match chains for error propagation

### Performance
- Always benchmark with `--release` flag
- Run `cargo clippy -- -D clippy::perf` for performance hints
- Avoid cloning in loops; use `.iter()` instead of `.into_iter()` for Copy types
- Prefer iterators over manual loops; avoid intermediate `.collect()` calls

### Linting
Run regularly: `cargo clippy --all-targets --all-features --locked -- -D warnings`

Key lints to watch:
- `redundant_clone` - unnecessary cloning
- `large_enum_variant` - oversized variants (consider boxing)
- `needless_collect` - premature collection

Use `#[expect(clippy::lint)]` over `#[allow(...)]` with justification comment.

### Testing
- Name tests descriptively: `process_should_return_error_when_input_empty()`
- One assertion per test when possible
- Use doc tests (`///`) for public API examples
- Consider `cargo insta` for snapshot testing generated output

### Generics & Dispatch
- Prefer generics (static dispatch) for performance-critical code
- Use `dyn Trait` only when heterogeneous collections are needed
- Box at API boundaries, not internally

### Type State Pattern
Encode valid states in the type system to catch invalid operations at compile time:
```rust
struct Connection<State> { /* ... */ _state: PhantomData<State> }
struct Disconnected;
struct Connected;

impl Connection<Connected> {
    fn send(&self, data: &[u8]) { /* only connected can send */ }
}
```

### Documentation
- `//` comments explain *why* (safety, workarounds, design rationale)
- `///` doc comments explain *what* and *how* for public APIs
- For leftover work, see "Comments and TODOs" in the house rules above (the handbook's `// TODO(#42): ...` form is not used here)
- Enable `#![deny(missing_docs)]` for libraries
