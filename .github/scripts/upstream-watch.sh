#!/usr/bin/env bash
# Watches the two reference SDKs, the upstream Python SDK and the TypeScript
# SDK, for a release this port has not caught up with, for
# .github/workflows/upstream-watch.yml.
#
#   upstream-watch.sh detect
#       Resolves the newest release tag of the upstream repository and
#       compares it with the version of the submodule pin. When the release
#       is newer, runs `cargo xtask upstream-diff <tag>` and writes the body
#       of a tracking issue: its verdict (`cli-only` when only versions
#       moved, `needs-port` otherwise), the `cargo xtask upstream-sync <tag>`
#       command that starts the port, that output, and the matching section
#       of the upstream changelog. Writes `tag` (empty when nothing is newer) and
#       `body` to $GITHUB_OUTPUT when it is set, and the body to
#       $WATCH_BODY_FILE when that is set.
#   upstream-watch.sh report <tag> <body-file> [--dry-run]
#       Opens one issue titled after the tag in $GITHUB_REPOSITORY, unless
#       an issue with that title already exists, open or closed. With
#       --dry-run, prints the issue instead of opening it.
#   upstream-watch.sh detect-typescript
#       Lists the stable releases of @anthropic-ai/claude-agent-sdk on the
#       npm registry newer than the version pinned in
#       parity/drivers/package.json, oldest first, and writes the body of a
#       tracking issue for each: the version, the pin, the CLI 2.1.N that
#       0.3.N bundles, the section of the TypeScript changelog read through
#       `gh api`, and the `cargo xtask cli-sync` move. Writes
#       `typescript` (a JSON array of {version, body}, empty when nothing is
#       newer) to $GITHUB_OUTPUT when it is set, and each body to
#       $WATCH_TS_BODY_DIR/<version>.md when that is set.
#   upstream-watch.sh report-typescript <version> <body-file> [--dry-run]
#       As report, for the issue titled `Port TypeScript release <version>`.
#
# Every lookup fails closed: when the release, the pin, the diff, or the
# issue search cannot be read, the script exits non-zero and never reports
# "up to date". It makes no commit and opens no pull request.
#
# Environment: UPSTREAM_REPO (default anthropics/claude-agent-sdk-python),
# UPSTREAM_DIR (default upstream/claude-agent-sdk-python), TS_REPO (default
# anthropics/claude-agent-sdk-typescript), TS_PACKAGE_JSON (default
# parity/drivers/package.json), GH_TOKEN for gh. Needs git, jq and npm.
#
# Tested offline by upstream-watch.test.sh.
set -euo pipefail

upstream_repo="${UPSTREAM_REPO:-anthropics/claude-agent-sdk-python}"
upstream_dir="${UPSTREAM_DIR:-upstream/claude-agent-sdk-python}"
tag_pattern='^v[0-9]+\.[0-9]+\.[0-9]+$'
ts_repo="${TS_REPO:-anthropics/claude-agent-sdk-typescript}"
ts_package_json="${TS_PACKAGE_JSON:-parity/drivers/package.json}"
ts_package='@anthropic-ai/claude-agent-sdk'
version_pattern='^[0-9]+\.[0-9]+\.[0-9]+$'
body_limit=60000

fail() {
  echo "upstream-watch: $*" >&2
  exit 1
}

title_of() {
  printf 'Port upstream release %s' "$1"
}

ts_title_of() {
  printf 'Port TypeScript release %s' "$1"
}

# The version of the pinned upstream package, from its pyproject.toml.
pinned_version() {
  local manifest="$upstream_dir/pyproject.toml" version
  [ -f "$manifest" ] || fail "$manifest is missing; check out the submodule"
  version="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$manifest" | head -n 1)"
  [[ "v$version" =~ $tag_pattern ]] || fail "no release version in $manifest (read '$version')"
  printf '%s' "$version"
}

# Whether version $1 is strictly newer than version $2.
newer() {
  [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n 1)" = "$1" ]
}

# The section of CHANGELOG.md at revision $1 whose heading is version $2.
changelog_section() {
  local changelog
  changelog="$(git -C "$upstream_dir" show "$1:CHANGELOG.md")" ||
    fail "cannot read CHANGELOG.md at $1"
  printf '%s\n' "$changelog" | section_of "$2"
}

# The section of the changelog on stdin whose heading is `## $1`.
section_of() {
  awk -v heading="## $1" '
    $0 == heading { inside = 1; next }
    inside && /^## / { exit }
    inside { print }
  '
}

output() {
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    printf '%s\n' "$1" >> "$GITHUB_OUTPUT"
  fi
}

detect() {
  local latest pinned version diff verdict section body delimiter
  latest="$(gh api "repos/$upstream_repo/releases/latest" --jq .tag_name)" ||
    fail "cannot read the latest release of $upstream_repo"
  [[ "$latest" =~ $tag_pattern ]] ||
    fail "the latest release of $upstream_repo has tag '$latest', not vX.Y.Z"
  pinned="$(pinned_version)"
  version="${latest#v}"

  if ! newer "$version" "$pinned"; then
    echo "up to date: the newest upstream release is $latest and the pin is v$pinned"
    output "tag="
    return 0
  fi

  echo "upstream released $latest; the pin is v$pinned"
  diff="$(cargo xtask upstream-diff "$latest")" ||
    fail "cargo xtask upstream-diff $latest failed"
  verdict="$(printf '%s\n' "$diff" | sed -n 's/^verdict: \(cli-only\|needs-port\)$/\1/p' | head -n 1)"
  [ -n "$verdict" ] || fail "cargo xtask upstream-diff $latest printed no verdict"
  section="$(changelog_section "$latest" "$version")"
  if [ -z "$section" ]; then
    section="CHANGELOG.md at $latest has no section for $version."
  fi
  body="$(
    printf 'Upstream published [%s](https://github.com/%s/releases/tag/%s); the submodule is pinned to v%s.\n\n' \
      "$latest" "$upstream_repo" "$latest" "$pinned"
    printf 'Verdict: `%s`\n\n' "$verdict"
    printf 'Start the port with:\n\n```sh\ncargo xtask upstream-sync %s\n```\n\n' "$latest"
    if [ "$verdict" = cli-only ]; then
      printf 'Only versions moved upstream: the command moves every copy, and `cargo xtask release prepare patch` follows.\n\n'
    else
      printf 'The release changes more than versions: after the command, port the changes and complete the ledgers until `cargo xtask parity-check --deny-pending` passes.\n\n'
    fi
    printf '## `cargo xtask upstream-diff %s`\n\n```text\n%s\n```\n\n' "$latest" "$diff"
    printf '## Changelog of %s\n\n%s\n\n' "$version" "$section"
  )"
  if [ "${#body}" -gt "$body_limit" ]; then
    body="${body:0:$body_limit}

(Truncated: run \`cargo xtask upstream-diff $latest\` for the full list.)"
  fi

  if [ -n "${WATCH_BODY_FILE:-}" ]; then
    printf '%s\n' "$body" > "$WATCH_BODY_FILE"
  fi
  output "tag=$latest"
  delimiter="body_$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
  output "body<<$delimiter"
  output "$body"
  output "$delimiter"
}

report() {
  local tag="${1:-}" body_file="${2:-}" dry_run="${3:-}"
  [[ "$tag" =~ $tag_pattern ]] || fail "report needs a tag of the form vX.Y.Z, got '$tag'"
  open_issue "$(title_of "$tag")" "$tag" "$body_file" "$dry_run"
}

report_typescript() {
  local version="${1:-}" body_file="${2:-}" dry_run="${3:-}"
  [[ "$version" =~ $version_pattern ]] ||
    fail "report-typescript needs a version of the form X.Y.Z, got '$version'"
  open_issue "$(ts_title_of "$version")" "$version" "$body_file" "$dry_run"
}

# Opens the issue titled $1 for release $2 with the body in file $3, unless an
# issue with that title exists, open or closed; $4 is empty or --dry-run.
open_issue() {
  local title="$1" release="$2" body_file="$3" dry_run="$4" existing
  [ -f "$body_file" ] || fail "report needs the body file, got '$body_file'"
  [ -z "$dry_run" ] || [ "$dry_run" = --dry-run ] || fail "unknown option $dry_run"
  [ -n "${GITHUB_REPOSITORY:-}" ] || fail "GITHUB_REPOSITORY is not set"

  existing="$(gh issue list --repo "$GITHUB_REPOSITORY" --state all --limit 100 \
    --search "\"$title\" in:title" --json number,title \
    --jq ".[] | select(.title == \"$title\") | .number")" ||
    fail "cannot search the issues of $GITHUB_REPOSITORY"
  if [ -n "$existing" ]; then
    echo "issue #${existing%%$'\n'*} already tracks $release; opening none"
    return 0
  fi

  if [ "$dry_run" = --dry-run ]; then
    echo "dry run: would open the issue \"$title\" in $GITHUB_REPOSITORY with this body:"
    echo
    cat "$body_file"
    return 0
  fi
  gh issue create --repo "$GITHUB_REPOSITORY" --title "$title" --body-file "$body_file"
}

# The TypeScript SDK version pinned in parity/drivers/package.json.
ts_pinned_version() {
  local version
  [ -f "$ts_package_json" ] || fail "$ts_package_json is missing"
  version="$(jq -r --arg name "$ts_package" '.dependencies[$name] // empty' "$ts_package_json")" ||
    fail "cannot read $ts_package_json"
  [[ "$version" =~ $version_pattern ]] ||
    fail "$ts_package_json names no $ts_package version (read '$version')"
  printf '%s' "$version"
}

# The CLI release the TypeScript SDK $1 bundles: 0.3.N bundles 2.1.N.
ts_bundled_cli() {
  if [[ "$1" =~ ^0\.3\.([0-9]+)$ ]]; then
    printf 'CLI 2.1.%s' "${BASH_REMATCH[1]}"
  else
    printf 'the CLI its `claudeCodeVersion` names (%s is not a 0.3.N release, so it is not derived)' "$1"
  fi
}

detect_typescript() {
  local pinned listing versions version changelog section body entries delimiter cli
  pinned="$(ts_pinned_version)"
  listing="$(npm view "$ts_package" versions --json)" ||
    fail "cannot read the versions of $ts_package from the npm registry (npm view failed)"
  versions="$(printf '%s' "$listing" |
    jq -r 'if type == "array" then .[] elif type == "string" then . else error("not a list") end')" ||
    fail "cannot read the versions of $ts_package from the npm registry (npm view printed no list)"
  versions="$(printf '%s\n' "$versions" | { grep -E "$version_pattern" || true; } | sort -V |
    while read -r version; do
      if newer "$version" "$pinned"; then printf '%s\n' "$version"; fi
    done)"

  if [ -z "$versions" ]; then
    echo "up to date: the newest TypeScript SDK release is the pinned $pinned"
    output "typescript=[]"
    return 0
  fi

  changelog="$(gh api -H 'Accept: application/vnd.github.raw' "repos/$ts_repo/contents/CHANGELOG.md")" ||
    fail "cannot read CHANGELOG.md of $ts_repo"
  entries='[]'
  while read -r version; do
    echo "the TypeScript SDK released $version; the pin is $pinned"
    section="$(printf '%s\n' "$changelog" | section_of "$version")"
    if [ -z "$section" ]; then
      section="CHANGELOG.md of $ts_repo has no section for $version."
    fi
    body="$(
      printf 'The TypeScript SDK published [%s](https://www.npmjs.com/package/%s/v/%s); the differential harness pins %s (`parity/drivers/package.json`).\n\n' \
        "$version" "$ts_package" "$version" "$pinned"
      printf 'It bundles %s.\n\n' "$(ts_bundled_cli "$version")"
      cli=""
      if [[ "$version" =~ ^0\.3\.([0-9]+)$ ]]; then cli="2.1.${BASH_REMATCH[1]}"; fi
      if [ -n "$cli" ]; then
        printf 'Move the tested CLI and the TypeScript reference together with:\n\n```sh\ncargo xtask cli-sync %s\n```\n\n' "$cli"
      else
        printf 'Move the tested CLI and the TypeScript reference together with `cargo xtask cli-sync <version>`.\n\n'
      fi
      printf 'Read the changelog below for behavior changes, and match each to a row of `parity/behaviors.toml`.\n\n'
      printf '## Changelog of %s\n\n%s\n' "$version" "$section"
    )"
    if [ "${#body}" -gt "$body_limit" ]; then
      body="${body:0:$body_limit}

(Truncated: read the full section in CHANGELOG.md of $ts_repo.)"
    fi
    if [ -n "${WATCH_TS_BODY_DIR:-}" ]; then
      printf '%s\n' "$body" > "$WATCH_TS_BODY_DIR/$version.md"
    fi
    entries="$(jq -c --arg version "$version" --arg body "$body" '. + [{version: $version, body: $body}]' <<< "$entries")"
  done <<< "$versions"

  delimiter="typescript_$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
  output "typescript<<$delimiter"
  output "$entries"
  output "$delimiter"
}

case "${1:-}" in
  detect) detect ;;
  report)
    shift
    report "$@"
    ;;
  detect-typescript) detect_typescript ;;
  report-typescript)
    shift
    report_typescript "$@"
    ;;
  *) fail "usage: upstream-watch.sh detect | report <tag> <body-file> [--dry-run] | detect-typescript | report-typescript <version> <body-file> [--dry-run]" ;;
esac
