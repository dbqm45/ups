#!/usr/bin/env bash
# Fails when a commit in BASE..HEAD does not follow Conventional Commits. Versions and the
# changelog are computed from these messages, so a malformed one would be silently dropped.
# Usage: scripts/check-commits.sh <base-ref> [head-ref]
set -euo pipefail
base="${1:?usage: check-commits.sh <base-ref> [head-ref]}"
head="${2:-HEAD}"
pattern='^(feat|fix|perf|refactor|test|docs|ci|build|chore|revert)(\([a-z0-9._/-]+\))?!?: .+'
status=0
while IFS= read -r line; do
  sha="${line%% *}"
  subject="${line#* }"
  case "$subject" in
    "Merge "*) continue ;; # merge commits created by GitHub
  esac
  if ! [[ "$subject" =~ $pattern ]]; then
    echo "::error::${sha} does not follow Conventional Commits: ${subject}"
    status=1
  fi
done < <(git log --no-merges --format='%h %s' "${base}..${head}")
exit "$status"
