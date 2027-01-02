#!/usr/bin/env bash
# Puts the packs of the styles on GitHub. Run it before a new version of Resona is released.
# What is already there stays: older versions of the app still ask for their own packs.
set -euo pipefail
cd "$(dirname "$0")/../.."

python3 tools/styles/pack.py
if ! git diff --quiet -- assets/styles.json 2>/dev/null; then
    echo "Note: assets/styles.json has changes that are not committed. Build the release from this state."
fi

if ! gh release view styles >/dev/null 2>&1; then
    # A pre-release never counts as the latest version, so nobody is offered it as an update.
    gh release create styles --prerelease --latest=false --title "Style files" \
        --notes "Files for the styles of Resona. The app downloads them by itself when a style is chosen, there is nothing to install here."
fi

there="$(gh release view styles --json assets --jq '.assets[].name')"
for pack in target/styles/*.pack; do
    name="$(basename "${pack}")"
    if grep -qxF "${name}" <<<"${there}"; then
        echo "already there  ${name}"
    else
        gh release upload styles "${pack}"
        echo "uploaded       ${name}"
    fi
done
