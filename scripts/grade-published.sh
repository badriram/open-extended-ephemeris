#!/usr/bin/env bash
# Grade every published prediction whose week has passed, and push the result to accuracy-data.
#
# What was published comes from GitHub's own log of pushes to ephemeris-data. Each publication's
# files come from the artifact publish.yml saved (named after the published commit) or, failing
# that, from the commit itself, which GitHub serves for a while after it has been replaced.
#
# Needs gh (GH_TOKEN), jq, git, curl, unzip and a built extended-ephemeris. Run by grade.yml.
#   REPO=owner/name WORK=empty-dir scripts/grade-published.sh [--dry-run]
set -euo pipefail
: "${REPO:?}" "${WORK:?}"
BIN=${BIN:-./target/release/extended-ephemeris}
REMOTE=${REMOTE:-https://github.com/$REPO.git}
BRANCH=accuracy-data
history=$WORK/history kept=$WORK/kept
mkdir -p "$kept"

# The history so far. Only a remote that answers "no such branch" (status 2) may start a new one;
# any other failure stops here, before anything can be overwritten.
status=0
git ls-remote --exit-code --heads "$REMOTE" "refs/heads/$BRANCH" > /dev/null || status=$?
new=()
case $status in
  0) git clone -q --depth 1 --branch "$BRANCH" "$REMOTE" "$history" ;;
  2) git init -q -b "$BRANCH" "$history"; git -C "$history" remote add origin "$REMOTE"; new=(--new) ;;
  *) echo "cannot reach $BRANCH; stopping" >&2; exit 1 ;;
esac

# Every push to ephemeris-data since the record begins.
since=${SINCE:-2026-12-01T00:00:00Z}
gh api --paginate "repos/$REPO/activity?ref=refs/heads/ephemeris-data&per_page=100" \
  --jq '.[] | select(.activity_type != "branch_deletion") | [.after, .timestamp] | @tsv' > "$WORK/pushes.tsv"
sort -k2,2 "$WORK/pushes.tsv" | awk -F'\t' -v since="$since" '$2 >= since' > "$WORK/pushes"
[ -s "$WORK/pushes" ] || { echo "GitHub lists no publications; stopping" >&2; exit 1; }
gh api --paginate "repos/$REPO/actions/artifacts?per_page=100" \
  --jq '.artifacts[] | select(.expired | not) | [.name, .id] | @tsv' > "$WORK/artifacts"

ripe=$(jq -nr 'now - 7 * 86400 | todate')
: > "$WORK/published.tsv"
while IFS=$'\t' read -r sha time; do
  if [ -f "$history/predictions.csv" ] && grep -q "^$sha," "$history/predictions.csv"; then continue; fi
  if [[ $time > $ripe ]]; then continue; fi       # its week is not over
  state=retry
  artifact=$(awk -F'\t' -v n="prediction-$sha" '$1 == n { print $2; exit }' "$WORK/artifacts")
  if [ -n "$artifact" ]; then
    if gh api "repos/$REPO/actions/artifacts/$artifact/zip" > "$WORK/a.zip" \
      && unzip -p "$WORK/a.zip" gps-7d.rnx > "$kept/$sha.rnx" && unzip -p "$WORK/a.zip" gps-7d.json > "$kept/$sha.json"
    then state=kept; fi
  else
    codes=
    for f in rnx json; do
      codes+=$(curl -sL --retry 3 --max-time 120 -o "$kept/$sha.$f" -w '%{http_code} ' "https://raw.githubusercontent.com/$REPO/$sha/gps-7d.$f" || true)
    done
    case $codes in "200 200 ") state=kept ;; *404*) state=gone ;; esac
  fi
  [ $state = kept ] || rm -f "$kept/$sha".*
  printf '%s\t%s\t%s\n' "$sha" "$time" "$state" >> "$WORK/published.tsv"
done < "$WORK/pushes"

"$BIN" record --published "$WORK/published.tsv" --kept "$kept" --history "$history" ${new[@]+"${new[@]}"}

cd "$history"
git add predictions.csv grades.csv methods.csv README.md
if git diff --cached --quiet; then echo "nothing new"; exit 0; fi
# The histories only ever grow: a line removed or changed means something is wrong.
if git diff --cached --numstat -- predictions.csv grades.csv methods.csv | awk '$2 != 0 { bad = 1 } END { exit !bad }'; then
  echo "history lines would be lost; stopping" >&2; exit 1
fi
git -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q -m "Accuracy of the published predictions, $(date -u +%F)"
if [ "${1:-}" = --dry-run ]; then git show --stat --format=%s; exit 0; fi
# Never forced: if another run got there first this fails, and tomorrow's run picks it up.
git push -q "${PUSH_REMOTE:-$REMOTE}" "HEAD:refs/heads/$BRANCH"
