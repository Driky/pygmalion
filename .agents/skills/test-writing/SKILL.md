---
name: test-writing
description: Test-shape conventions for writing or refactoring tests in any repo. Use when writing new tests, restructuring existing ones, or reviewing test code. Covers testing through the public interface, mocks only at system boundaries, expected values from an independent source, named values at the top, intent-stating titles, when to parameterize (and when not to), Vitest and Django unittest idioms, whole-property distinctness assertions, reachability notes on guard tests, case tables derived from the source of truth, and patterns to avoid.
user_invocable: true
---

# test-writing

Rules for what a single test looks like and what it is allowed to touch. The
`tdd` skill owns the cycle and commit rhythm; this skill owns the shape of
the tests themselves.

## Test through the public interface

A test calls the code the way its real callers do (the HTTP endpoint, the exported function, the rendered component) and asserts on what those callers can observe: the return value, the response, the rendered output, a later read through the same interface. It does not call private helpers, and it does not assert on how the result was produced (which internal function ran, how many times, in what order).

The check: would this test still pass after a refactor that keeps the behavior? If a rename, an extraction, or a different internal data structure would break it, the test is pinned to the implementation. Move it up to the interface, or delete it if an interface-level test already covers the behavior.

Verify effects through the interface too. After a write, read the result back the way a client would. Do not query the table or the store directly:

```python
# Pinned to the schema, and passes even when no client can read the file back.
self.assertTrue(File.objects.filter(name=file_name).exists())

# Observes what the client observes.
response = self.client.get(file_detail_url)
self.assertEqual(response.data["name"], file_name)
```

Two exceptions assert on stored state directly:

- The collision test described in "Assert the whole property": its purpose is to prove two stored things are distinct, so it asserts on storage.
- An effect no interface exposes (an audit row, a task that only writes, an object pushed to storage that no endpoint returns). Assert on the stored state and say so in a one-line comment, so the reader knows the direct query is deliberate:

```python
# No endpoint returns audit entries, so the row is the only observable effect.
self.assertTrue(AuditEntry.objects.filter(action=expected_action, target_id=file_id).exists())
```

Before using the second exception, check that the interface really has no read path. If one exists, use it. Do not add a read path only so a test can use it.

A private helper complex enough to want its own tests is a sign it should be a module with its own public interface. Extract it, then test that interface.

## Mock only at system boundaries

Replace only what the test cannot own: external HTTP APIs, object storage, message brokers, the clock, randomness. Never mock your own modules, classes, or functions, and never patch an internal collaborator to check that it was called. A test that cannot be written without an internal mock is telling you the unit hides a dependency: pass the boundary client in as a parameter, or test one level up.

Use the real test database. Do not mock the ORM or a repository layer.

Asserting on the request sent to a boundary mock is fine, because that request is the behavior at that edge. Asserting on calls between your own functions is not.

A boundary mock returns, raises, and accepts only what the real dependency does. Take its behavior from a source other than your own expectation: a recorded response, the dependency's documentation or type definitions, a contract test. A mock that answers with a shape the real service never sends makes the test pass against behavior that does not exist. When you write a mock's return value from memory, check it against one of those sources before the green commit.

## Expected values come from an independent source

The expected value in an assertion is a literal worked out by hand, a worked example from the spec, or a recorded real output. It is never computed in the test the way the code computes it: no re-implementing the formula, no calling the production helper that builds the value, no formatting it with the same template. Such a test passes by construction and can never disagree with the code.

```python
user_id = 42
file_name = "report.csv"

# Passes whatever build_storage_key does.
expected_key = build_storage_key(user_id, file_name)

# Fails when the key format changes.
expected_key = "users/42/report.csv"

self.assertEqual(upload(user_id, file_name).key, expected_key)
```

This does not contradict "Prefer the production constant" below. Importing a constant as an input, a lookup key, or an identifier is fine, because one contract test pins its raw value. What is ruled out is deriving the expected result from production logic. Likewise, deriving a case table from the real set (see "Derive case tables from the source of truth") decides which cases exist, not what the right answer for each case is.

## Named values at the top

Every literal a test uses (timestamps, ids, expected strings, status codes)
is a named constant at the start of the test body, never inline in calls or
assertions. The reader sees the inputs and expectations at a glance before
the act and assert phases.

```python
first_poll_time = "2025-06-01T10:00:00Z"
expected_code = "SOLUTION_NOT_FOUND"
```

In a parameterized test, the case table plays this role: the row IS the
named data. Do not duplicate row values into extra constants inside the body.

**Prefer the production constant over a retyped literal.** When the code
under test already exposes a public constant for a value (label keys, error
codes, header names, setting names), import and use that constant in the
test; do not retype the raw string. Importing a named constant satisfies the
named-values rule.

Then, **only for values that cross a boundary** (query parameters, response fields and values, header names, label or metadata keys read by another system, values in stored data), write exactly ONE contract test that pins the raw literal. Every other test imports the constant, so it would keep passing if the constant changed; this one test is what fails when a change would silently break a client.

Prefer pinning through behaviour at the boundary: one test sends the raw value and asserts the raw result, so it reads as an API test rather than a test of a constant:

```python
response = self.client.get(url, {"include": "path"})
self.assertEqual(response.data[0]["path"], "/")
```

When a direct constant assertion is clearer (no single endpoint exercises the value, such as a Kubernetes label key), give the test a comment or docstring stating the contract, or reviewers read it as tautological:

```python
# Clients read pods by this label, so a rename must fail here before it breaks them.
self.assertEqual(LABEL_USER_ID, "app.example.com/user-id")
```

Internal-only constants need no pinning test; importing them is enough.

## Titles state intent

Test titles describe the behavior ("rejects empty pipeline name"), never
process references (ticket IDs, acceptance-criteria numbers, sequence
markers). Same rule as the `tdd` skill's commit rules.

Titles and case-table row labels use the domain's terms for the behavior, the same words the production code should use (see "Name with the domain's established terms" in the `code-writing` skill).

## Parameterize homogeneous cases

As soon as 2 tests exercise the same code path with only data varying, merge
them into one parameterized test over a case table.

Vitest:

```typescript
it.each([
  { wireStatus: 'COMPLETED', tone: 'success', labelKey: 'succeeded' },
  { wireStatus: 'FAILED', tone: 'error', labelKey: 'failed' },
])('maps a $wireStatus status to the $tone tone', ({ wireStatus, tone, labelKey }) => {
  expect(runStatusView(wireStatus)).toEqual({ tone, labelKey, fallbackLabel: null })
})
```

Rows are objects, and the title interpolates row fields (`$field`) so every
case reports under its own readable name. When the raw values do not make a
readable title, give each row a `label` field and use it in the title.

Django (stdlib unittest via `manage.py test`, not pytest):

```python
cases = [
    ("completed run", "COMPLETED", "success"),
    ("failed run", "FAILED", "error"),
]
for label, wire_status, expected_tone in cases:
    with self.subTest(label):
        self.assertEqual(run_status_view(wire_status).tone, expected_tone)
```

`subTest` keeps each row independently reported: one failing row does not
hide the others.

## When NOT to parameterize

Keep a case as its own named test when:

- it needs distinct setup or teardown from its siblings
- it documents a distinct quirk or edge semantic, not another row of the
  same mapping (a prototype-collision input, a deleted-resource fallback)
- the row would need a comment to be understood

A table where you cannot name each row is a smell: split it back into
standalone tests.

## Assert the whole property

When a test exists to prove two things coexist without colliding, assert
distinctness on every axis that must differ: not just the visible one
(display name) but the underlying ones too (storage key, primary key,
target row). Asserting a proxy for the property (the names differ) while
the substance (the stored objects) could still collide is the most common
shape of a hollow green test.

This is one of the two kinds of test that assert on stored state directly; the other covers an effect no interface exposes. Every other test verifies through the interface (see "Test through the public interface").

## Guard tests state reachability

A test that exercises a defensive guard (early return on a "shouldn't
happen" state) must say how that state arises in production: in the test
docstring or a one-line comment ("submission can fail after the row is
created, leaving no workflow name"). If you cannot articulate a real path
to the state, question the guard itself instead of testing it; the `tdd`
skill's honest-scoping rules own that decision.

A guard test must also actually reach the guard. When an earlier layer (a serializer default, a validator) already handles the easy bad input, pick an input that gets past that layer, such as a non-string dict key in a JSON payload.

## Derive case tables from the source of truth

When a test guards "every X has a Y" (every locale has every key, every
error code has a message), build the case table from the real set, not a
hand-kept list. For locale parity, flatten each catalogue to its leaf key
paths and assert the sets are equal, for the whole file or per namespace.
A hand-kept list only protects the keys someone remembered to add, so it
decays with every feature. Keep hand-kept lists only for claims the source
cannot express (keys that must be removed, wording invariants).

## Patterns to avoid

- No `if` or branching in a test body: a test asserts one path, always.
- No loops except the parameterization idioms above.
- No shared mutable state between cases; each test builds what it needs.
- No inline magic literals (see named values above).
- One behavior per test: if the title needs "and", split it, or turn the
  variants into table rows.
- No test of a private helper, and no assertion on calls between your own functions.
- No mock of your own modules; mocks stand in for system boundaries only.
- No expected value computed by production code or by a copy of its logic.
- No direct query of the table or store to verify a write, except in a collision test or for an effect no interface exposes (with a comment saying so).
