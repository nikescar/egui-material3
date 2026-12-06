#!/usr/bin/env bash
# Usage: ./scripts/release.sh <version>  e.g. 0.38.0
set -euo pipefail

VERSION="${1:?Usage: $0 <version>}"
TAG="v$VERSION"

# Require clean working tree
if ! git diff --quiet || ! git diff --cached --quiet; then
  echo "error: uncommitted changes — stash or commit first" >&2
  exit 1
fi

# Require git-cliff
if ! command -v git-cliff &>/dev/null; then
  echo "error: git-cliff not found — install with: cargo install git-cliff" >&2
  exit 1
fi

# Generate CHANGELOG.md
git cliff --tag "$TAG" -o CHANGELOG.md

git add CHANGELOG.md
git commit -m "chore(release): update CHANGELOG for $TAG"

git tag -a "$TAG" -m "Release $TAG"

echo ""
echo "Tagged $TAG. Push with:"
echo "  git push origin main --tags"
