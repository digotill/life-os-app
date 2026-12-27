#!/bin/bash
# Start a test exe on a fresh copy of tests/sample, with the WebView2 debug port open. It prints the data folder; app.pid in it is the process number.
# Usage: scripts/e2e/launch.sh <path to life-os.exe>   (build it with its own CARGO_TARGET_DIR)
# E2E_ID=1 to 9 (all.sh) gives the window a name, test keys and a temp folder of its own, so it can run beside others.
EXE="$1"; ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
D="$(mktemp -d "${TMP:-/tmp}/life-os-e2e-XXXXXX")"; cp -r "$ROOT/tests/sample/." "$D"; python "$ROOT/scripts/e2e/shift-dates.py" "$D"; echo "$D"
mkdir -p "$D/local"; MORE=""
if [ -n "$E2E_ID" ]; then
  mkdir -p "$D/tmp"; TMP="$(cygpath -w "$D/tmp")"; TEMP="$TMP"; export TMP TEMP
  # The windows lie over each other. Without these the browser slows down a page that is covered.
  MORE=" --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling"
fi
OneDrive="$(cygpath -w "$D")" LOCALAPPDATA="$(cygpath -w "$D/local")" LIFEOS_E2E_ID="$E2E_ID" LIFEOS_CALENDAR_MOCK=events LIFEOS_CLAUDE_PORT=$((${E2E_PORT:-9344} + 300)) LIFEOS_STARTUP_TEST="e2e$E2E_ID" LIFEOS_APPS_TEST="e2e$E2E_ID" WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=${E2E_PORT:-9344}$MORE" \
  "$EXE" --ui > "$D/app.log" 2>&1 &
echo $! > "$D/app.pid"
