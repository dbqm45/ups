# Working on UPS

- The technical specification (Polish) is the source of truth; the work plan is `docs/plan.md`.
  Tick an item `[x]` in the same change that completes it.
- Code, comments, identifiers, commit messages and UI texts are in English (spec D-12, §2.6).
  Only the specification and `docs/plan.md` are in Polish.
- Workflow: never push to `main` directly. Every change goes to a working branch, then a pull
  request to `main`, and lands only by merging that pull request once CI passes.
- Keep pull requests small: one plan section or a few related plan items per PR.
- Before pushing Rust changes run `scripts/check-core.sh` (fmt, clippy `-D warnings`, tests).
- Commit messages follow Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`,
  `refactor:`, `test:`); release versioning is derived from them.
