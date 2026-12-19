#!/usr/bin/env bash
set -euo pipefail
bin="$(cd "$(dirname "$0")/.." && pwd)/target/local/oclunex"
if report=$(git diff --no-ext-diff --no-textconv --numstat -z --cached -- 2>/dev/null | "$bin" --json git 2>/dev/null); then
    printf '%s\n' "$report"
else
    echo 'Unable to summarize staged changes.' >&2
    exit 1
fi
