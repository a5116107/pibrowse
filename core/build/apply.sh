#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright 2026 Bogdan Shapovalov and the Fury authors

# Apply the patch series to the Chromium tree.
#
# Usage:
#   core/build/apply.sh                   apply all
#   core/build/apply.sh --check           dry run, report which patches would fail
#   core/build/apply.sh --allow-missing   proceed even if a listed patch is absent
#   core/build/apply.sh --v8-only          apply/check only the DEPS-pinned V8 patch
#   core/build/apply.sh --v8-only --check dry run the DEPS-pinned V8 patch
#   core/build/apply.sh --dawn-only       apply/check only the DEPS-pinned Dawn patch
#
# On the first failure it stops and tells you exactly which patch to fix.
# That is the point of a series over a merge branch.
set -euo pipefail

CORE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SRC="$CORE_DIR/src"
PATCHES="$CORE_DIR/patches"
CHECK_ONLY=0
ALLOW_MISSING=0
V8_ONLY=0
DAWN_ONLY=0
for arg in "$@"; do
  case "$arg" in
    --check) CHECK_ONLY=1 ;;
    --allow-missing) ALLOW_MISSING=1 ;;
    --v8-only) V8_ONLY=1 ;;
    --dawn-only) DAWN_ONLY=1 ;;
    *) echo "!! unknown argument: $arg" >&2; exit 2 ;;
  esac
done

[ "$V8_ONLY" -eq 0 ] || [ "$DAWN_ONLY" -eq 0 ] || {
  echo "!! --v8-only and --dawn-only are separate dependency checks" >&2
  exit 2
}

[ -d "$SRC" ] || { echo "!! No source tree. Run fetch.sh first." >&2; exit 1; }

# V8 and Dawn are nested gclient checkouts, not files in Chromium's root
# Git tree. Apply each against the exact revision pinned in Chromium DEPS.
apply_pinned_dependency_patch() {
  local dependency="$1"
  local revision_key="$2"
  local patch="$3"
  local name="$4"
  local dependency_src="$SRC/$dependency"
  local pinned_revision dependency_revision

  [ -d "$dependency_src" ] || {
    echo "!! No $name checkout at $dependency_src. Run gclient sync first." >&2
    return 1
  }
  [ -f "$patch" ] || {
    echo "!! Missing $name patch $patch" >&2
    return 1
  }

  pinned_revision=$(sed -nE \
    "s/^[[:space:]]*'${revision_key}':[[:space:]]*'([0-9a-f]{40})'.*/\\1/p" \
    "$SRC/DEPS")
  [ -n "$pinned_revision" ] || {
    echo "!! Could not read the $name revision from $SRC/DEPS" >&2
    return 1
  }
  [ "$(printf '%s\n' "$pinned_revision" | wc -l | tr -d ' ')" = 1 ] || {
    echo "!! Expected exactly one $name revision in $SRC/DEPS" >&2
    return 1
  }

  dependency_revision=$(git -C "$dependency_src" rev-parse HEAD)
  if [ "$dependency_revision" != "$pinned_revision" ]; then
    echo "!! $name checkout is $dependency_revision, but Chromium DEPS pins $pinned_revision" >&2
    echo "!! Run gclient sync before applying the $name patch." >&2
    return 1
  fi
  echo "==> $name revision matches Chromium DEPS: $dependency_revision"

  if git -C "$dependency_src" apply --check "$patch" 2>/dev/null; then
    if [ "$CHECK_ONLY" -eq 1 ]; then
      echo "   ok $(basename "$patch") (dry run)"
    else
      git -C "$dependency_src" apply "$patch"
      echo "   ok $(basename "$patch")"
    fi
  elif git -C "$dependency_src" apply --reverse --check "$patch" 2>/dev/null; then
    echo "   ok $(basename "$patch") (already applied)"
  else
    echo "   !! $(basename "$patch") does not apply to the pinned $name checkout" >&2
    echo "!! Rebase the $name patch against $pinned_revision before building." >&2
    return 1
  fi
}

apply_v8_patch() {
  apply_pinned_dependency_patch \
    v8 v8_revision "$PATCHES/v8/0301-no-page-stack-formatter.patch" V8
}

apply_dawn_patch() {
  apply_pinned_dependency_patch \
    third_party/dawn dawn_revision \
    "$PATCHES/dawn/0912-windows-subst-paths-in-dawn-generator.patch" Dawn
}

if [ "$V8_ONLY" -eq 1 ]; then
  apply_v8_patch
  exit $?
fi

if [ "$DAWN_ONLY" -eq 1 ]; then
  apply_dawn_patch
  exit $?
fi

# Read the series file: strip comments, blank lines and the '!' hot-file marker.
# while-read, not mapfile: macOS ships bash 3.2 and has no mapfile/readarray.
#
# Order matters and used not to be right. Stripping '!' before the trailing
# whitespace left a name like "0001-fp-config-plumbing.patch!" for every entry
# that carried both a marker and a comment, no such file existed, and those five
# — 0001 among them, the one every other patch depends on — were reported as
# "not written yet, skipping" before the script announced success.
series=()
while IFS= read -r line; do
  [ -n "$line" ] && series+=("$line")
done < <(
  sed -e 's/#.*$//' -e 's/[[:space:]]*$//' -e 's/!$//' "$PATCHES/series" \
    | grep -v '^$'
)

echo "==> ${#series[@]} patches in series"

failed=()
missing=()
CHECK_INDEX_DIR=""
if [ "$CHECK_ONLY" -eq 1 ]; then
  # Model a clean application in patch order without touching the checkout or
  # its real index. Testing each patch against the same tree rejects valid
  # patches that depend on files created or changed earlier in this series.
  CHECK_INDEX_DIR="$(mktemp -d "${TMPDIR:-/tmp}/pibrowse-apply-check.XXXXXX")"
  trap 'rm -rf "$CHECK_INDEX_DIR"' EXIT
  GIT_INDEX_FILE="$CHECK_INDEX_DIR/index" git -C "$SRC" read-tree HEAD
fi

for patch in "${series[@]}"; do
  file="$PATCHES/$patch"
  if [ ! -f "$file" ]; then
    echo "   -- $patch LISTED BUT NOT WRITTEN"
    missing+=("$patch")
    continue
  fi

  if [ "$CHECK_ONLY" -eq 1 ]; then
    if GIT_INDEX_FILE="$CHECK_INDEX_DIR/index" \
      git -C "$SRC" apply --cached --check "$file" 2>/dev/null; then
      GIT_INDEX_FILE="$CHECK_INDEX_DIR/index" git -C "$SRC" apply --cached "$file"
      echo "   ok $patch (dry run)"
    else
      echo "   !! $patch DOES NOT APPLY"
      failed+=("$patch")
    fi
  elif git -C "$SRC" apply --check "$file" 2>/dev/null; then
    git -C "$SRC" apply "$file"
    echo "   ok $patch"
  else
    echo "   !! $patch DOES NOT APPLY"
    failed+=("$patch")
    echo
    echo "Fix it with:"
    echo "  cd $SRC"
    echo "  git apply --3way $file      # leaves conflict markers"
    echo "  # ...resolve, then:"
    echo "  $CORE_DIR/build/refresh.sh ${patch%.patch}"
    exit 1
  fi
done

if [ ${#failed[@]} -gt 0 ]; then
  echo
  echo "==> ${#failed[@]} patches need rebasing: ${failed[*]}"
  exit 1
fi

# A patch named in the series and not on disk is a vector the built browser does
# not have. Skipping it and then reporting success is how a build shipped
# without branding, without the de-Googling, and without the DevTools lock while
# this script said the series was clean.
#
# The series file already has a convention for work that is planned and not
# written: comment the line out, with the reason. An uncommented name is a
# promise, so a broken one stops the build. --allow-missing exists for the one
# case that is not a mistake — checking whether the patches that DO exist still
# apply after a Chromium bump.
if [ ${#missing[@]} -gt 0 ]; then
  echo
  echo "==> ${#missing[@]} patches are listed in the series and do not exist:"
  for patch in "${missing[@]}"; do echo "      $patch"; done
  echo
  echo "The browser this produces is missing those vectors. Either write them,"
  echo "or comment the lines out in $PATCHES/series with the reason — the file"
  echo "already does that for 0013 and 0100."
  if [ "$ALLOW_MISSING" -eq 0 ]; then
    exit 1
  fi
  echo "Continuing anyway: --allow-missing was passed."
fi

echo "==> Series applied cleanly (${#series[@]} patches, ${#missing[@]} missing)"
apply_v8_patch
apply_dawn_patch
