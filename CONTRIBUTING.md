# Contributing

## Workflow

- Never push to `main`. Work on a branch, open a pull request, and squash-merge it once CI is
  green. The PR title becomes the commit on `main` and must follow
  [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `perf:`,
  `refactor:`, `test:`, `docs:`, `ci:`, `build:`, `chore:`); CI checks it and every commit.
- Versions, tags, the changelog and GitHub releases are produced by release-please from those
  messages. Do not edit `version.txt`, `.release-please-manifest.json` or `CHANGELOG.md` by hand.
- Keep PRs small: one item or a few related items of `docs/plan.md`, ticked in the same PR.

## Language (spec D-12, §2.6)

- Directory and file names, code, comments, test names, error codes, data-format field names,
  cryptographic labels and UI texts are in English.
- UI texts live in the String Catalog, never as literals in views. The core returns text keys
  with parameters (`DisplayLine`), not sentences.
- Only the specification, `spec/` documents and `docs/plan.md` are in Polish.

## Architecture rules (spec §2.4)

- Dependencies point one way: App → `ups-ffi` → core modules → ports. The core imports nothing
  from the platform and performs no I/O itself; `core/arch-tests` enforces the module table.
- Hardware keys are visible in the core only as handles. A software secret crosses the FFI
  boundary only towards the core, in a type zeroed on drop, and never returns to the UI.
- Policy and DBAR are deterministic functions; time and randomness are arguments.
- Every persistent format starts with `format_version` and `profile_id`.
- Secrets never reach logs, error messages or crash reports; clippy forbids printing in the core.
- Only `ups-crypto` calls crypto libraries; nobody builds constructions from primitives elsewhere.
- `unsafe` is forbidden everywhere except where `spec/decisions.md` says otherwise.
- Dependencies are pinned and reviewed (`cargo-deny`, `cargo-vet`).

## Before pushing

```bash
scripts/check-core.sh
scripts/check-supply-chain.sh   # when dependencies change
scripts/check-ffi.sh            # when ups-ffi changes
```

Changes to formats, protocols or policy also need a review of the threat model
(`spec/threat-model/`, spec §10.3).
