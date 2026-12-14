#!/usr/bin/env bash
# Tags, in the andymai/OCCT fork, the OCCT commit that an occt-wasm release
# pins, so that commit stays reachable when a wasm-patches branch is rebased
# or deleted. A pin that no occt-wasm-* tag names yet gets one named after the
# release, such as occt-wasm-v5.7.1; releases that share a pin share its tag.
#
#   scripts/tag-occt-pin.sh v5.7.1 crate-v3.2.3   tag these releases
#   scripts/tag-occt-pin.sh --all                 tag every v* and crate-v* release
#   scripts/tag-occt-pin.sh --check v5.7.1        only check, never tag
#
# Tagging needs a token that can write to andymai/OCCT, in GH_TOKEN (CI uses
# the OCCT_FORK_TOKEN secret) or from a signed-in gh. A tag named after the
# release that names another commit is an error.
set -euo pipefail

FORK="${OCCT_FORK:-andymai/OCCT}"
check_only=0
releases=()

for arg in "$@"; do
  case "$arg" in
    --check) check_only=1 ;;
    --all) mapfile -t -O "${#releases[@]}" releases < <(git tag -l 'v*' 'crate-v*' --sort=v:refname) ;;
    *) releases+=("$arg") ;;
  esac
done

if [ "${#releases[@]}" -eq 0 ]; then
  echo "usage: $0 [--check] [--all] [release tag ...]" >&2
  exit 2
fi

# Every occt-wasm-* tag in the fork, as "<commit sha> <name>" lines. An
# annotated tag is listed twice, and its "^{}" line holds the commit it names.
fork_tags=$(git ls-remote --tags "https://github.com/${FORK}.git" 'refs/tags/occt-wasm-*' |
  awk '{ sub("refs/tags/", "", $2)
         if (sub(/\^\{\}$/, "", $2)) { peeled[$2] = $1 } else { sha[$2] = $1 } }
       END { for (n in sha) print (n in peeled ? peeled[n] : sha[n]), n }')

status=0
for release in "${releases[@]}"; do
  pin=$(git ls-tree "refs/tags/${release}^{commit}" occt 2>/dev/null | awk '$2 == "commit" { print $3 }')
  if [ -z "$pin" ]; then
    echo "::error::${release}: no occt submodule commit found at that tag"
    status=1
    continue
  fi
  name="occt-wasm-${release}"
  existing=$(awk -v n="$name" '$2 == n { print $1 }' <<<"$fork_tags")

  # One tag per commit is enough: releases that share a pin share its tag.
  tagged_as=$(awk -v s="$pin" '$1 == s { print $2; exit }' <<<"$fork_tags")

  if [ -n "$existing" ] && [ "$existing" != "$pin" ]; then
    echo "::error::${name} in ${FORK} names ${existing}, but ${release} pins ${pin}"
    status=1
  elif [ -n "$tagged_as" ]; then
    echo "${release} -> ${pin}: tagged as ${tagged_as}"
  elif [ "$check_only" -eq 1 ]; then
    echo "::error::${release} pins ${pin}, which no occt-wasm-* tag in ${FORK} names"
    status=1
  else
    gh api -X POST "repos/${FORK}/git/refs" -f "ref=refs/tags/${name}" -f "sha=${pin}" --silent
    echo "${name} -> ${pin}: tagged"
  fi
done

exit "$status"
