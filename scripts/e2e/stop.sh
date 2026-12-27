#!/bin/bash
# Stop only the test exe at the given path; the daily Life OS has the same name.
# Usage: scripts/e2e/stop.sh <path to life-os.exe>
W="$(cygpath -w "$1")"
powershell -NoProfile -Command "Get-Process life-os -ErrorAction SilentlyContinue | Where-Object { \$_.Path -eq '$W' } | Stop-Process -Force"
