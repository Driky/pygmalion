---
name: hooks-setup
description: Install the lefthook git hooks (Claude attribution strip, typographic dash guard) in a repo that lacks them, then commit that setup. Use from branch-setup once a worktree exists, when onboarding a repo, or when asked to set up git hooks.
user_invocable: true
---

# hooks-setup

Makes a repo enforce, for every committer, the rules the writing skills only state: no Claude attribution in commit messages, no em or en dashes in staged lines. Uses lefthook (https://lefthook.dev), a single Go binary with a `lefthook.yml` config, so the same setup works in any language.

Templates live in this skill's `templates/` directory. Copy them; do not retype them.

## Preconditions

Run inside a worktree on the feature branch, with the working tree clean of unrelated changes. This skill commits what it installs.

## 1. Detect

Check, in the repo root:

- `command -v lefthook`. If the binary is missing, install it with `brew install lefthook` on macOS; elsewhere follow the install page and say which method was used. Ask before installing when no package manager is available.
- `git config core.hooksPath`. If it is set to anything other than empty or `.lefthook`, another hook manager (husky, a `.githooks/` dir) already owns this repo. Stop and ask the user whether to migrate to lefthook or leave the repo alone. Never let `lefthook install` silently take over.
- `lefthook.yml` and the three scripts under `.lefthook/`.

If everything is present, run `lefthook install` (idempotent) so this clone is activated, and stop. Nothing to commit.

## 2. Install what is missing

- No `lefthook.yml`: copy `templates/lefthook.yml`.
- `lefthook.yml` exists but lacks either of the two commands (`strip-claude-attribution`, `typographic-dashes`): add the missing command blocks under the right hook key. Keep every existing command untouched.
- Copy the missing files from `templates/.lefthook/`, and `chmod +x` every `.sh`.
- Run `lefthook install`.

Wire activation for future clones:

- `package.json` present: add `lefthook install` to the `prepare` script (append with `&&` if one exists).
- Otherwise add one line to the repo's setup section in README or CONTRIBUTING: run `lefthook install` after cloning.

## 3. Verify each hook

All from the repo root, with nothing else staged:

1. `lefthook run pre-commit` exits 0 with an empty index.
2. Write a scratch file containing a line with an em dash, stage it, and confirm `lefthook run pre-commit` fails naming the file and line. Unstage and delete the scratch file.
3. Write a scratch message file ending in a `Co-Authored-By: Claude <noreply@anthropic.com>` trailer, run `.lefthook/strip-claude-attribution.sh <file>`, and confirm the trailer is gone. Delete the scratch file.

A hook that does not fail its negative test is not installed. Fix it before committing.

## 4. Commit

One commit containing only the files this skill created or modified:

    chore: add lefthook git hooks

The commit itself runs through the freshly installed hooks, which is the last verification.

## 5. Report

- Which hooks were already present and which were added.
- Whether the lefthook binary was installed on this machine.
- How activation was wired for future clones.
- The commit SHA, or "nothing to commit".
