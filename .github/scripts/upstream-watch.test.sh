#!/usr/bin/env bash
# Tests upstream-watch.sh against stand-ins for `gh`, `cargo` and `npm`, so
# every case runs offline and gives the same verdict each time. The upstream
# checkout is a git repository built by the test, with the pinned version
# and a tagged newer release; the TypeScript pin is a package.json the test
# writes. Needs git and jq.
#
# Run it with `bash .github/scripts/upstream-watch.test.sh`.
set -uo pipefail

script="$(cd "$(dirname "$0")" && pwd)/upstream-watch.sh"
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT

mkdir "$root/bin"
cat > "$root/bin/gh" << 'EOF'
#!/usr/bin/env bash
set -euo pipefail
echo "gh $*" >> "$FAKE/calls"
case "$1 ${2:-}" in
  "api repos/anthropics/claude-agent-sdk-python/releases/latest"*)
    if [ -e "$FAKE/api-fails" ]; then
      echo "gh: HTTP 502" >&2
      exit 1
    fi
    cat "$FAKE/latest"
    ;;
  "api -H")
    if [ "$*" != "api -H Accept: application/vnd.github.raw repos/anthropics/claude-agent-sdk-typescript/contents/CHANGELOG.md" ]; then
      echo "gh stand-in: unexpected call: $*" >&2
      exit 2
    fi
    if [ -e "$FAKE/changelog-fails" ]; then
      echo "gh: HTTP 404" >&2
      exit 1
    fi
    cat "$FAKE/ts-changelog"
    ;;
  "issue list")
    if [ -e "$FAKE/list-fails" ]; then
      echo "gh: HTTP 401" >&2
      exit 1
    fi
    cat "$FAKE/existing" 2> /dev/null || true
    ;;
  "issue create")
    echo "https://github.com/owner/repo/issues/12"
    ;;
  *)
    echo "gh stand-in: unexpected call: $*" >&2
    exit 2
    ;;
esac
EOF
cat > "$root/bin/cargo" << 'EOF'
#!/usr/bin/env bash
set -euo pipefail
echo "cargo $*" >> "$FAKE/calls"
if [ -e "$FAKE/diff-fails" ]; then
  echo "xtask: cannot fetch tags" >&2
  exit 1
fi
if [ -e "$FAKE/no-verdict" ]; then
  printf 'upstream-diff: 4720d36 (pinned) -> %s\n\nExported names: +1 -0\n' "$3"
  exit 0
fi
printf 'upstream-diff: 4720d36 (pinned) -> %s\nverdict: %s\n\nExported names: +1 -0\n  + NewExport\n' \
  "$3" "$(cat "$FAKE/verdict" 2> /dev/null || echo needs-port)"
EOF
cat > "$root/bin/npm" << 'EOF'
#!/usr/bin/env bash
set -euo pipefail
echo "npm $*" >> "$FAKE/calls"
if [ "$*" != "view @anthropic-ai/claude-agent-sdk versions --json" ]; then
  echo "npm stand-in: unexpected call: $*" >&2
  exit 2
fi
if [ -e "$FAKE/npm-fails" ]; then
  echo "npm error code ECONNREFUSED" >&2
  exit 1
fi
cat "$FAKE/npm-versions"
EOF
chmod +x "$root/bin/gh" "$root/bin/cargo" "$root/bin/npm"

# The upstream checkout: the pin at 0.2.182, and a tag v0.2.183 whose
# changelog has a section for it.
upstream="$root/upstream"
mkdir "$upstream"
git_upstream() {
  git -C "$upstream" -c user.name=Test -c user.email=test@example.invalid \
    -c commit.gpgsign=false -c tag.gpgsign=false "$@" > /dev/null
}
git_upstream init --quiet
printf '[project]\nname = "claude-agent-sdk"\nversion = "0.2.182"\n' > "$upstream/pyproject.toml"
printf '# Changelog\n\n## 0.2.182\n\n- Old change\n' > "$upstream/CHANGELOG.md"
git_upstream add --all
git_upstream commit --quiet --message "Release 0.2.182"
git_upstream tag v0.2.182
printf '# Changelog\n\n## 0.2.183\n\n### New Features\n\n- A new option\n\n## 0.2.182\n\n- Old change\n' \
  > "$upstream/CHANGELOG.md"
git_upstream commit --quiet --all --message "Release 0.2.183"
git_upstream tag v0.2.183
git_upstream checkout --quiet v0.2.182

passed=0
failed=0

# Each case gets a fresh directory for the stand-ins and the outputs.
new_case() {
  FAKE="$(mktemp -d "$root/case.XXXXXX")"
  export FAKE
  : > "$FAKE/calls"
  mkdir "$FAKE/bodies"
  printf '{"dependencies":{"@anthropic-ai/claude-agent-sdk":"0.3.335","zod":"4.6.7"}}\n' > "$FAKE/package.json"
  printf '# Changelog\n\n## 0.3.337\n\n- Changed the default of an option\n\n## 0.3.336\n\n- Updated to parity with Claude Code v2.1.336\n\n## 0.3.335\n\n- Pinned change\n' \
    > "$FAKE/ts-changelog"
  printf '["0.3.333","0.3.334","0.3.335","0.3.336","0.3.337","0.3.338-beta.1"]\n' > "$FAKE/npm-versions"
}

run() {
  PATH="$root/bin:$PATH" UPSTREAM_DIR="$upstream" GITHUB_REPOSITORY=owner/repo \
    GITHUB_OUTPUT="$FAKE/output" WATCH_BODY_FILE="$FAKE/body.md" \
    TS_PACKAGE_JSON="$FAKE/package.json" WATCH_TS_BODY_DIR="$FAKE/bodies" \
    bash "$script" "$@" > "$FAKE/stdout" 2> "$FAKE/stderr"
  echo $? > "$FAKE/status"
}

check() {
  local name="$1"
  shift
  if "$@"; then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "FAIL: $name"
    for file in status stdout stderr calls output; do
      echo "--- $file"
      cat "$FAKE/$file" 2> /dev/null
    done
  fi
}

status_is() { [ "$(cat "$FAKE/status")" = "$1" ]; }
contains() { grep -qF -- "$2" "$FAKE/$1"; }
lacks() { ! grep -qF -- "$2" "$FAKE/$1" 2> /dev/null; }

# --- No new tag: the newest release is the pin ----------------------------
new_case
echo v0.2.182 > "$FAKE/latest"
run detect
check "no new tag: green" status_is 0
check "no new tag: says up to date" contains stdout "up to date: the newest upstream release is v0.2.182"
check "no new tag: empty tag output" contains output "tag="
check "no new tag: no diff" lacks calls "cargo"
check "no new tag: no body" test ! -e "$FAKE/body.md"

# --- An older release than the pin counts as up to date --------------------
new_case
echo v0.2.181 > "$FAKE/latest"
run detect
check "older release: green" status_is 0
check "older release: no diff" lacks calls "cargo"

# --- New tag: the diff and the changelog section make the body ------------
new_case
echo v0.2.183 > "$FAKE/latest"
run detect
check "new tag: green" status_is 0
check "new tag: runs the diff" contains calls "cargo xtask upstream-diff v0.2.183"
check "new tag: tag output" contains output "tag=v0.2.183"
check "new tag: body holds the diff" contains body.md "  + NewExport"
check "new tag: body holds the changelog section" contains body.md "- A new option"
check "new tag: body stops at the next section" lacks body.md "- Old change"
check "new tag: body names the pin" contains body.md "the submodule is pinned to v0.2.182"
check "new tag: body in the output" contains output "Exported names: +1 -0"
check "new tag: body carries the verdict" contains body.md 'Verdict: `needs-port`'
check "new tag: body gives the sync command" contains body.md "cargo xtask upstream-sync v0.2.183"
check "new tag: body says the ledgers need work" contains body.md "complete the ledgers"
check "new tag: does not say up to date" lacks stdout "up to date"
cp "$FAKE/body.md" "$root/body.md"

new_case
run report v0.2.183 "$root/body.md"
check "new tag: report green" status_is 0
check "new tag: searches every issue by title" \
  contains calls 'gh issue list --repo owner/repo --state all --limit 100 --search "Port upstream release v0.2.183" in:title'
check "new tag: opens one issue titled with the tag" \
  contains calls "gh issue create --repo owner/repo --title Port upstream release v0.2.183 --body-file $root/body.md"
check "new tag: one creation only" test "$(grep -c 'issue create' "$FAKE/calls")" = 1

# --- A CLI-only release: the body says so ------------------------------------
new_case
echo v0.2.183 > "$FAKE/latest"
echo cli-only > "$FAKE/verdict"
run detect
check "cli-only: green" status_is 0
check "cli-only: body carries the verdict" contains body.md 'Verdict: `cli-only`'
check "cli-only: body gives the sync command" contains body.md "cargo xtask upstream-sync v0.2.183"
check "cli-only: body names the next release step" contains body.md "cargo xtask release prepare patch"
check "cli-only: no ledger work" lacks body.md "complete the ledgers"

# --- A diff without a verdict fails the run ------------------------------------
new_case
echo v0.2.183 > "$FAKE/latest"
touch "$FAKE/no-verdict"
run detect
check "no verdict: fails" status_is 1
check "no verdict: says so" contains stderr "printed no verdict"
check "no verdict: no tag output" lacks output "tag=v0.2.183"

# --- A release whose changelog has no section yet -------------------------
new_case
git_upstream tag v0.2.184 v0.2.182
echo v0.2.184 > "$FAKE/latest"
run detect
check "missing section: green" status_is 0
check "missing section: says so" contains body.md "CHANGELOG.md at v0.2.184 has no section for 0.2.184."

# --- An issue for that tag already exists ---------------------------------
new_case
echo 7 > "$FAKE/existing"
run report v0.2.183 "$root/body.md"
check "existing issue: green" status_is 0
check "existing issue: names it" contains stdout "issue #7 already tracks v0.2.183"
check "existing issue: opens none" lacks calls "issue create"

# --- Dry run --------------------------------------------------------------
new_case
run report v0.2.183 "$root/body.md" --dry-run
check "dry run: green" status_is 0
check "dry run: prints the title" contains stdout 'would open the issue "Port upstream release v0.2.183" in owner/repo'
check "dry run: prints the body" contains stdout "  + NewExport"
check "dry run: opens none" lacks calls "issue create"

# --- Lookup failure: the run fails and never says up to date ---------------
new_case
touch "$FAKE/api-fails"
run detect
check "lookup failure: fails" status_is 1
check "lookup failure: names the cause" contains stderr "cannot read the latest release of anthropics/claude-agent-sdk-python"
check "lookup failure: not up to date" lacks stdout "up to date"
check "lookup failure: no tag output" lacks output "tag="

new_case
echo "nightly" > "$FAKE/latest"
run detect
check "malformed tag: fails" status_is 1
check "malformed tag: names it" contains stderr "has tag 'nightly', not vX.Y.Z"

new_case
echo "" > "$FAKE/latest"
run detect
check "empty tag: fails" status_is 1

# --- Diff failure ----------------------------------------------------------
new_case
echo v0.2.183 > "$FAKE/latest"
touch "$FAKE/diff-fails"
run detect
check "diff failure: fails" status_is 1
check "diff failure: names the command" contains stderr "cargo xtask upstream-diff v0.2.183 failed"
check "diff failure: no tag output" lacks output "tag=v0.2.183"

# --- Issue search failure: no issue is opened blind ------------------------
new_case
touch "$FAKE/list-fails"
run report v0.2.183 "$root/body.md"
check "search failure: fails" status_is 1
check "search failure: names the cause" contains stderr "cannot search the issues of owner/repo"
check "search failure: opens none" lacks calls "issue create"

# --- Report refuses a tag that is not a release ----------------------------
new_case
run report 'v1; rm -rf /' "$root/body.md"
check "bad report tag: fails" status_is 1
check "bad report tag: no gh call" lacks calls "gh"

# --- TypeScript: newer stable releases are listed, oldest first ------------
new_case
run detect-typescript
check "ts new releases: green" status_is 0
check "ts new releases: reads the registry" contains calls "npm view @anthropic-ai/claude-agent-sdk versions --json"
check "ts new releases: lists 0.3.336 then 0.3.337" \
  test "$(sed -n 's/^the TypeScript SDK released \([^;]*\);.*/\1/p' "$FAKE/stdout" | tr '\n' ' ')" = "0.3.336 0.3.337 "
check "ts new releases: not the pin" lacks stdout "released 0.3.335"
check "ts new releases: not an older version" lacks stdout "released 0.3.334"
check "ts new releases: not a prerelease" lacks stdout "beta"
check "ts new releases: does not say up to date" lacks stdout "up to date"
check "ts new releases: one body per version" test "$(ls "$FAKE/bodies" | tr '\n' ' ')" = "0.3.336.md 0.3.337.md "
check "ts new releases: output lists both in order" \
  test "$(sed -n '/^\[/p' "$FAKE/output" | jq -r '[.[].version] | join(" ")')" = "0.3.336 0.3.337"
check "ts new releases: output carries the bodies" \
  test "$(sed -n '/^\[/p' "$FAKE/output" | jq -r '.[1].body')" = "$(cat "$FAKE/bodies/0.3.337.md")"
check "ts body: names the version" contains bodies/0.3.336.md "The TypeScript SDK published [0.3.336]"
check "ts body: names the pin from package.json" contains bodies/0.3.336.md "the differential harness pins 0.3.335"
check "ts body: names the bundled CLI" contains bodies/0.3.336.md "It bundles CLI 2.1.336."
check "ts body: quotes its changelog section" contains bodies/0.3.336.md "- Updated to parity with Claude Code v2.1.336"
check "ts body: stops at the next section" lacks bodies/0.3.336.md "- Pinned change"
check "ts body: not the newer section" lacks bodies/0.3.336.md "- Changed the default of an option"
check "ts body: gives the move" contains bodies/0.3.336.md 'cargo xtask cli-sync 2.1.336'
check "ts body: reads the changelog through gh api" \
  contains calls "gh api -H Accept: application/vnd.github.raw repos/anthropics/claude-agent-sdk-typescript/contents/CHANGELOG.md"
check "ts body: reads the changelog once" test "$(grep -c 'CHANGELOG.md' "$FAKE/calls")" = 1
cp "$FAKE/bodies/0.3.336.md" "$root/ts-body.md"

# --- TypeScript: a release without a changelog section ----------------------
new_case
printf '# Changelog\n\n## 0.3.335\n\n- Pinned change\n' > "$FAKE/ts-changelog"
printf '["0.3.335","0.3.336"]\n' > "$FAKE/npm-versions"
run detect-typescript
check "ts missing section: green" status_is 0
check "ts missing section: says so" \
  contains bodies/0.3.336.md "CHANGELOG.md of anthropics/claude-agent-sdk-typescript has no section for 0.3.336."
check "ts missing section: quotes nothing else" lacks bodies/0.3.336.md "- Pinned change"

# --- TypeScript: the pin is the newest stable release ---------------------------
new_case
printf '["0.3.334","0.3.335","0.3.336-beta.2"]\n' > "$FAKE/npm-versions"
run detect-typescript
check "ts up to date: green" status_is 0
check "ts up to date: says so" contains stdout "up to date: the newest TypeScript SDK release is the pinned 0.3.335"
check "ts up to date: lists nothing" lacks stdout "released"
check "ts up to date: empty output" contains output "typescript=[]"
check "ts up to date: no changelog read" lacks calls "CHANGELOG.md"
check "ts up to date: no body" test -z "$(ls "$FAKE/bodies")"

new_case
printf '["0.3.338-beta.1"]\n' > "$FAKE/npm-versions"
run detect-typescript
check "ts only prereleases: green" status_is 0
check "ts only prereleases: says up to date" contains stdout "up to date"

# --- TypeScript: an unreachable registry fails closed -------------------------
new_case
touch "$FAKE/npm-fails"
run detect-typescript
check "ts registry failure: fails" status_is 1
check "ts registry failure: names the read" \
  contains stderr "cannot read the versions of @anthropic-ai/claude-agent-sdk from the npm registry"
check "ts registry failure: not up to date" lacks stdout "up to date"
check "ts registry failure: lists nothing" lacks stdout "released"
check "ts registry failure: no output" test ! -s "$FAKE/output"

new_case
printf 'not json\n' > "$FAKE/npm-versions"
run detect-typescript
check "ts unreadable listing: fails" status_is 1
check "ts unreadable listing: names the read" contains stderr "from the npm registry"
check "ts unreadable listing: no output" test ! -s "$FAKE/output"

# --- TypeScript: an unreadable pin or changelog fails closed --------------------
new_case
rm "$FAKE/package.json"
run detect-typescript
check "ts missing package.json: fails" status_is 1
check "ts missing package.json: names it" contains stderr "$FAKE/package.json is missing"
check "ts missing package.json: no registry read" lacks calls "npm"

new_case
printf '{"dependencies":{"zod":"4.6.7"}}\n' > "$FAKE/package.json"
run detect-typescript
check "ts no pinned version: fails" status_is 1
check "ts no pinned version: names it" contains stderr "names no @anthropic-ai/claude-agent-sdk version"
check "ts no pinned version: not up to date" lacks stdout "up to date"

new_case
touch "$FAKE/changelog-fails"
run detect-typescript
check "ts changelog failure: fails" status_is 1
check "ts changelog failure: names it" contains stderr "cannot read CHANGELOG.md of anthropics/claude-agent-sdk-typescript"
check "ts changelog failure: no output" test ! -s "$FAKE/output"
check "ts changelog failure: no body" test -z "$(ls "$FAKE/bodies")"

# --- TypeScript: one issue per version ----------------------------------------
new_case
run report-typescript 0.3.336 "$root/ts-body.md"
check "ts report: green" status_is 0
check "ts report: searches every issue by title" \
  contains calls 'gh issue list --repo owner/repo --state all --limit 100 --search "Port TypeScript release 0.3.336" in:title'
check "ts report: opens one issue titled with the version" \
  contains calls "gh issue create --repo owner/repo --title Port TypeScript release 0.3.336 --body-file $root/ts-body.md"
check "ts report: one creation only" test "$(grep -c 'issue create' "$FAKE/calls")" = 1

new_case
echo 9 > "$FAKE/existing"
run report-typescript 0.3.336 "$root/ts-body.md"
check "ts existing issue: green" status_is 0
check "ts existing issue: names it" contains stdout "issue #9 already tracks 0.3.336"
check "ts existing issue: opens none" lacks calls "issue create"

new_case
run report-typescript 0.3.336 "$root/ts-body.md" --dry-run
check "ts dry run: green" status_is 0
check "ts dry run: prints the title" contains stdout 'would open the issue "Port TypeScript release 0.3.336" in owner/repo'
check "ts dry run: prints the body" contains stdout "- Updated to parity with Claude Code v2.1.336"
check "ts dry run: opens none" lacks calls "issue create"

new_case
run report-typescript '0.3.336; rm -rf /' "$root/ts-body.md"
check "ts bad version: fails" status_is 1
check "ts bad version: no gh call" lacks calls "gh"

echo "upstream-watch.test.sh: $passed passed, $failed failed"
[ "$failed" -eq 0 ]
