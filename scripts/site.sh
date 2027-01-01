#!/usr/bin/env bash
# Build pyle's landing page: the snapshots the browser tests deploy, or the
# one build that is about to be deployed for real.
#
#   ./scripts/site.sh             # target/site/dev, target/site/v0.1.0, target/site/v0.2.0
#   ./scripts/site.sh ship dev    # target/site/ship/dev
#   ./scripts/site.sh ship 0.3.0  # target/site/ship/v0.3.0
#
# 0.1.0 and 0.2.0 are fixtures, whatever pyle has released: two releases,
# so that one is older than the other. Each build is made for the folder it is
# deployed to under `/pyle/` (GitHub project Pages), and `SITE_VERSION` names
# the snapshot the page says it is. Needs Trunk and the
# wasm32-unknown-unknown target.
#
# `ship` makes a release build and copies in the receipts the walk in
# crates/pyle-e2e/tests/site.rs left in target/site/dev, so it comes after
# the browser tests, from the same commit. It replaces the last one.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD

# build <snapshot> <dist, under target/site> <its folder on the site> [trunk's flags]
build() {
  local version=$1 dist=$2 folder=$3
  shift 3
  (
    cd crates/site
    SITE_VERSION="$version" trunk build "$@" \
      --dist "$root/target/site/$dist" \
      --public-url "/pyle/$folder/"
  )
}

ship() {
  local folder=$1
  [ "$1" = dev ] || folder=v$1
  rm -rf "$root/target/site/ship"
  build "$1" "ship/$folder" "$folder" --release
  cp -R "$root/target/site/dev/receipts" "$root/target/site/ship/$folder/"
}

case ${1-} in
  "")
    build dev dev dev
    build 0.1.0 v0.1.0 v0.1.0
    build 0.2.0 v0.2.0 v0.2.0
    ;;
  ship) ship "${2:?the snapshot to ship: dev, or a version such as 0.3.0}" ;;
  *)
    echo "usage: $0 [ship <snapshot>]" >&2
    exit 2
    ;;
esac
