# Working on UPS

- The technical specification (Polish) is the source of truth; the work plan is `docs/plan.md`.
  Tick an item `[x]` in the same change that completes it.
- Code, comments, identifiers, commit messages and UI texts are in English (spec D-12, §2.6).
  Only the specification and `docs/plan.md` are in Polish.
- Workflow: never push to `main` directly. Every change goes to a working branch, then a pull
  request to `main`, and lands only by squash-merging that pull request once CI passes. The
  PR title becomes the commit on `main`, so it must follow Conventional Commits.
- Keep pull requests small: one plan section or a few related plan items per PR.
- Before pushing Rust changes run `scripts/check-core.sh` (fmt, clippy `-D warnings`, tests).
- Commit messages follow Conventional Commits (`feat:`, `fix:`, `perf:`, `refactor:`, `test:`,
  `docs:`, `ci:`, `build:`, `chore:`); CI rejects other messages (`scripts/check-commits.sh`).
- Releases are automatic: release-please keeps a release PR open on `main` with the next
  version (from `feat`/`fix`/breaking commits) and `CHANGELOG.md`. Merging it creates the
  `vX.Y.Z` tag and the GitHub release. Never edit `version.txt` or
  `.release-please-manifest.json` by hand. The release PR runs no CI (it is opened with
  `GITHUB_TOKEN`); it only touches version files and the changelog.
