#!/bin/bash
# The full app test in three windows at the same time, each with its own data folder, port, name and log.
# Usage: scripts/e2e/all.sh <path to life-os.exe>            every check, a third in each window (parts.mjs)
#        scripts/e2e/all.sh <path to life-os.exe> --again    the pages of the last run's failed checks, in one window
# Ends with 0: all passed. 1: a check failed. 2: the run itself went wrong. 3: what failed beside others passes alone.
EXE="$1"; HERE="$(cd "$(dirname "$0")" && pwd)"; FIRST=9360
[ -f "$EXE" ] || { echo "No test exe at '$EXE'"; exit 2; }
case "$2" in ""|--again) ;; *) echo "Unknown: $2"; exit 2;; esac
win() { cygpath -m "$1"; }
python "$(win "$HERE/../dev/clean.py")" # what older builds and tests left; the run goes on without it
RUN="$(mktemp -d "${TMP:-/tmp}/life-os-all-XXXXXX")"
node "$(win "$HERE/e2e.mjs")" "$(win "$HERE/../../tests/sample")" --list > "$RUN/all.json" || exit 2

declare -A D PID NODE
# Only what this script started, by its number. A window that is gone has no number here any more.
stop() {
  local id p
  for id in "${!PID[@]}"; do p="${PID[$id]}"
    kill -0 "$p" 2> /dev/null || continue
    if [ -r "/proc/$p/winpid" ]; then taskkill //F //PID "$(cat "/proc/$p/winpid")" > /dev/null; else kill "$p"; fi
    for _ in $(seq 40); do kill -0 "$p" 2> /dev/null || break; sleep 0.25; done
    kill -0 "$p" 2> /dev/null && echo "Window $id did not stop (process $p)"
  done
  PID=()
}
trap stop EXIT
trap 'kill "${NODE[@]}" 2> /dev/null; exit 2' INT TERM

IDS="3 2 1"; [ "$2" = --again ] && IDS=1 # the last window to open lies in front and has the real focus: part 1 needs it
for id in $IDS; do
  curl -s -m 2 "http://127.0.0.1:$((FIRST + id))/json/version" > /dev/null && { echo "Port $((FIRST + id)) answers already: an earlier test window $id is still open. Nothing was run."; exit 2; }
done

# start <window 1 to 9> <what e2e.mjs runs in it>
start() {
  local id=$1 port=$((FIRST + $1)); shift
  D[$id]="$(E2E_ID=$id E2E_PORT=$port bash "$HERE/launch.sh" "$EXE")"; PID[$id]="$(cat "${D[$id]}/app.pid")"
  for _ in $(seq 240); do
    curl -s -m 2 "http://127.0.0.1:$port/json" | grep -q '"type": *"page"' && break
    kill -0 "${PID[$id]}" 2> /dev/null || { echo "Window $id closed before its page came. Its log: ${D[$id]}/app.log"; tail -n 5 "${D[$id]}/app.log"; return; }
    sleep 0.25
  done
  E2E_ID=$id E2E_PORT=$port node "$(win "$HERE/e2e.mjs")" "$(win "${D[$id]}")" "$@" --out "$(win "$RUN/part-$id.jsonl")" > "$RUN/part-$id.log" 2>&1 &
  NODE[$id]=$!
}

if [ "$2" = --again ]; then
  node "$(win "$HERE/all.mjs")" pick "$(win "$RUN")" || exit 2
  [ -f "$RUN/pick.json" ] || exit 0
  start 1 --pick "$(win "$RUN/pick.json")"
else
  echo "Logs: $RUN/part-1.log to part-3.log"
  for id in $IDS; do start $id --part $id/3; done
fi
[ ${#NODE[@]} = 0 ] || wait "${NODE[@]}"
stop
node "$(win "$HERE/all.mjs")" "$([ "$2" = --again ] && echo again || echo sum)" "$(win "$RUN")"
