#!/usr/bin/env bash
# Fails if a commit in the given range is authored by, or credits, a bot or an
# AI tool. Usage: scripts/check-commit-credits.sh origin/main..HEAD
set -euo pipefail

range=${1:?usage: $0 <commit range>}
names='claude|anthropic|copilot|codex|openai|chatgpt|gemini|dependabot|\[bot\]'

commits=$(git rev-list "$range")
status=0
for commit in $commits; do
    people=$(git log -1 --format='%an <%ae>%n%cn <%ce>' "$commit")
    credits=$(git log -1 --format=%B "$commit" |
        grep -iE '^[[:space:]]*(co-authored-by:|assisted-by:)|generated (with|by)' || true)
    if found=$(printf '%s\n%s\n' "$people" "$credits" | grep -iE "$names"); then
        echo "$(git log -1 --format='%h %s' "$commit")"
        echo "  $found"
        status=1
    fi
done
if [ "$status" -ne 0 ]; then
    echo "error: reword these commits so that only people are credited" >&2
fi
exit "$status"
