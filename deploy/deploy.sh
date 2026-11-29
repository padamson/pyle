#!/usr/bin/env bash
# Deploy one snapshot of a site to the branch that serves it: check the
# branch's tip out as a worktree, run `pyle add`, commit, and push. The
# composite action beside this script (action.yml) runs it; run it by hand
# from a site's checkout with the same variables.
#
#   PYLE           the pyle binary
#   PYLE_BUILD     the built site, such as crates/site/dist
#   PYLE_SNAPSHOT  `dev`, or a release as MAJOR.MINOR.PATCH with no `v`
#   PYLE_PREFIX    the path the site is served under, such as /cqa-grader
#   PYLE_TITLE     the title of the root redirect page
#   PYLE_BRANCH    the branch that serves the site, such as gh-pages
#
# The branch is created, with no history, if `origin` does not have it. A
# push that another deploy beat to the branch is made again on top of it.
# No local branch is created or moved. The commit is git's usual identity
# (the action sets github-actions[bot]).
set -euo pipefail

: "${PYLE:?}" "${PYLE_BUILD:?}" "${PYLE_SNAPSHOT:?}" "${PYLE_PREFIX:?}" "${PYLE_TITLE:?}" "${PYLE_BRANCH:?}"

ref="refs/heads/$PYLE_BRANCH"
attempts=3
message="Deploy $PYLE_SNAPSHOT from $(git rev-parse HEAD)"

tmp=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/pyle-deploy.XXXXXX")
site="$tmp/site"
remove_worktree() {
  git worktree remove --force "$site" 2>/dev/null || true
}
trap 'remove_worktree; rm -rf "$tmp"' EXIT

# Sets `commit` to the deploy made on the branch's current tip, or to
# nothing when the tip already holds this build.
make_commit() {
  remove_worktree
  local status=0 tip="" tree
  git ls-remote --exit-code origin "$ref" >/dev/null || status=$?
  case $status in
    0)
      # Only the tip: a site's branch gathers every deploy it has had.
      git fetch --depth=1 --no-tags origin "$ref"
      tip=$(git rev-parse FETCH_HEAD)
      git worktree add --detach "$site" "$tip"
      ;;
    2)
      # An empty folder and an empty index, at whatever HEAD is.
      git worktree add --detach --no-checkout "$site"
      ;;
    *) exit "$status" ;;
  esac

  "$PYLE" add "$PYLE_BUILD" --as "$PYLE_SNAPSHOT" --site "$site" \
    --prefix "$PYLE_PREFIX" --title "$PYLE_TITLE"
  # GitHub Pages would otherwise run the branch through Jekyll, which
  # drops any file or folder whose name starts with `_`.
  touch "$site/.nojekyll"

  git -C "$site" add -A
  tree=$(git -C "$site" write-tree)
  if [ -n "$tip" ] && [ "$tree" = "$(git rev-parse "$tip^{tree}")" ]; then
    commit=""
  else
    commit=$(git commit-tree "$tree" ${tip:+-p "$tip"} -m "$message")
  fi
}

"$PYLE" --version
for ((attempt = 1; attempt <= attempts; attempt++)); do
  make_commit
  if [ -z "$commit" ]; then
    echo "$PYLE_BRANCH already holds this build; nothing to push"
    exit 0
  fi
  # From the main checkout, which shares the worktree's objects: it is the
  # one that holds the credentials actions/checkout stored.
  if git push origin "$commit:$ref"; then
    exit 0
  fi
  if ((attempt < attempts)); then
    echo "$PYLE_BRANCH moved while deploying; deploying again on its new tip"
  fi
done
echo "pyle deploy: $PYLE_BRANCH refused $attempts pushes" >&2
exit 1
