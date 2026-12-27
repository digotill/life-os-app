#!/bin/bash
# Own launcher: fresh copy of tests/sample, test exe with a debug port, wait for the idle preload, run frames.mjs, stop the exe.
# Usage: PORT=9351 scripts/e2e/run-frames.sh <path to life-os.exe>
EXE="$1"; PORT="${PORT:-9344}"; ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
D="${TMP:-/tmp}/life-os-frames-$(date +%H%M%S)"; cp -r "$ROOT/tests/sample" "$D"; mkdir -p "$D/local"
OneDrive="$(cygpath -w "$D")" LOCALAPPDATA="$(cygpath -w "$D/local")" LIFEOS_CALENDAR_MOCK=events WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=$PORT "$EXE" --ui > "$D/app.log" 2>&1 &
sleep 16
node "$ROOT/scripts/e2e/frames.mjs" "$PORT" "$(cygpath -w "$EXE")"
powershell -NoProfile -Command "Get-Process life-os -ErrorAction SilentlyContinue | Where-Object { \$_.Path -eq '$(cygpath -w "$EXE")' } | Stop-Process -Force"
