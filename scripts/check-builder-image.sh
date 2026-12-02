#!/usr/bin/env bash
# Fail when the OCCT sources baked into the builder image differ from the occt
# submodule checkout. CI links against the image's prebuilt libs, so a submodule
# bump without a rebuilt image builds the facade against the wrong OCCT.
#
# Run it inside the builder container, from the repository root:
#   scripts/check-builder-image.sh [baked-dir] [checkout-dir]
set -euo pipefail

baked="${1:-/workspace/occt}"
checkout="${2:-occt}"

# The inputs of the library build. The rest of the baked tree holds the build
# directories and whatever else the image's author had checked out.
inputs=(src adm CMakeLists.txt)

report="$(mktemp)"
trap 'rm -f "$report"' EXIT

status=0
for input in "${inputs[@]}"; do
    diff -rq "$baked/$input" "$checkout/$input" >>"$report" 2>&1 || status=1
done

if [ "$status" -eq 0 ]; then
    echo "The builder image holds the same OCCT sources as the occt submodule."
    exit 0
fi

head -n 20 "$report"
echo "::error::The builder image holds different OCCT sources than the occt submodule. Rebuild and push the image with scripts/builder-image.sh, then rerun."
exit 1
