#!/usr/bin/env bash
# Refreshes .agents/skills/using-csgt-* from the packages' repositories.
# Usage: scripts/sync-skills.sh [dir-with-the-package-checkouts]   (default: ../.. , the meta workspace layout)
# Without checkouts it downloads each skill from the package's `develop` branch on GitHub.
set -euo pipefail
cd "$(dirname "$0")/.."

checkouts="${1:-}"
branch="${CSGT_SKILLS_BRANCH:-develop}"
packages="csgt-auth:ui-rust csgt-cancerbero:cancerbero-rust csgt-crud:crud-rust csgt-menu:menu-rust csgt-utils:utils-rust"

for entry in $packages; do
    package="${entry%%:*}"
    repository="${entry##*:}"
    target=".agents/skills/using-$package/SKILL.md"
    mkdir -p "$(dirname "$target")"
    if [ -n "$checkouts" ] && [ -f "$checkouts/$package/$target" ]; then
        cp "$checkouts/$package/$target" "$target"
    else
        curl -fsSL "https://raw.githubusercontent.com/softlogic-gt/$repository/$branch/$target" -o "$target"
    fi
    echo "refreshed $target"
done
