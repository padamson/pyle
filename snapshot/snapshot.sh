#!/usr/bin/env bash
# Names the snapshot a workflow run builds, from the ref it runs on. The
# composite action beside this script (action.yml) runs it and says what
# each output is.
#
#   PYLE_PREFIX  the path the site is served under; empty for /<repo>
#   PYLE_BRANCH  the branch deployed as `dev`
#
# crates/pyle-cli/tests/snapshot.rs holds its rules to pyle-core's.
set -euo pipefail
# So that a range in a pattern is ASCII's.
export LC_ALL=C

: "${PYLE_BRANCH:?}" "${GITHUB_EVENT_NAME:?}" "${GITHUB_REF_TYPE:?}" "${GITHUB_REF_NAME:?}"

fail() {
  echo "::error::$1"
  exit 1
}

prefix=${PYLE_PREFIX:-${GITHUB_REPOSITORY#*/}}
while [[ $prefix == /* ]]; do prefix=${prefix#/}; done
while [[ $prefix == */ ]]; do prefix=${prefix%/}; done
prefix=${prefix:+/$prefix}
if ! [[ $prefix =~ ^(/[A-Za-z0-9._~-]+)*$ ]] || [[ $prefix/ =~ /\.\.?/ ]]; then
  fail "the prefix \`$PYLE_PREFIX\` is not a path a site can be served under, such as /docs"
fi

version=dev
folder=dev
deploy=false
if [[ $GITHUB_REF_TYPE == tag ]]; then
  number='(0|[1-9][0-9]*)'
  if ! [[ $GITHUB_REF_NAME =~ ^v$number\.$number\.$number$ ]]; then
    fail "the tag \`$GITHUB_REF_NAME\` is not a release: expected v and three numbers, such as v0.15.0"
  fi
  version=${GITHUB_REF_NAME#v}
  folder=$GITHUB_REF_NAME
  deploy=true
elif [[ $GITHUB_REF_NAME == "$PYLE_BRANCH" && $GITHUB_EVENT_NAME != pull_request* ]]; then
  # `pull_request_target` runs on the base branch, for code not merged yet.
  deploy=true
fi

{
  echo "version=$version"
  echo "folder=$folder"
  echo "public-url=$prefix/$folder/"
  echo "deploy=$deploy"
} >> "$GITHUB_OUTPUT"
