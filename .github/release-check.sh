#!/usr/bin/env bash
# Decides whether there is something to publish. Writes `tag` and `go` to $GITHUB_OUTPUT.
# EVENT: push or workflow_dispatch. GIVEN: the tag that was pushed or typed in, or nothing. DRY: true builds without publishing.
# TAGS: the tags there are, one on a line.
set -euo pipefail
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1 | tr -d '\r')
tag="${GIVEN:-$version}"
[[ "$tag" =~ ^v?[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::$tag is not a version"; exit 1; }
v="${tag#v}"
go=true
if [ -n "${GIVEN:-}" ]; then
  # The same version under its other name would be published twice.
  other="v$v"; [ "$tag" = "$v" ] || other="$v"
  if grep -qxF "$other" <<< "$TAGS"; then echo "::error::Version $v is there already, as $other"; exit 1; fi
elif [ "${DRY:-}" != true ] && grep -qxF -e "$v" -e "v$v" <<< "$TAGS"; then
  if [ "$EVENT" = workflow_dispatch ]; then echo "::error::Version $v is published already"; exit 1; fi
  echo "::notice::Version $v is published already, so there is nothing to do"
  go=false
fi
printf 'tag=%s\ngo=%s\n' "$tag" "$go" >> "$GITHUB_OUTPUT"
