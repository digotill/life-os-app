#!/bin/bash
# Start the hidden browser that page.mjs and contrast.mjs look through. Does nothing when it already runs. Edge signs in with the account of Windows and syncs: both are off.
curl -s -m 2 http://127.0.0.1:9500/json/version > /dev/null && { echo "already running"; exit 0; }
"/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" --headless=new --remote-debugging-port=9500 --user-data-dir="$(cygpath -w "$HOME/life-os-test/edge-hidden")" --no-first-run --disable-sync --disable-features=msImplicitSignin --mute-audio about:blank > /dev/null 2>&1 &
sleep 3; curl -s -m 3 http://127.0.0.1:9500/json/version > /dev/null && echo started || { echo "did not start"; exit 1; }
