#!/bin/bash
# Runs the whole worker for YouTube channels on made-up feeds, in a folder of its own: the checks, the downloads and the
# cleaning. A stand-in plays yt-dlp, nothing goes to the web and nothing of the user's is read.
#   bash scripts/dev/youtube-dry-run.sh
# The exe of the tests: from $TEST_EXE, else cargo builds it. $RUN goes in front of it.
set -e
cd "$(dirname "$0")/../.."
D=$(mktemp -d)/youtube-dry-run
mkdir -p "$D/local/youtube-fake" "$D/OneDrive"
rustc ${TARGET:+--target "$TARGET"} -o "$D/local/youtube-fake/yt-dlp.exe" scripts/dev/fake-yt-dlp.rs
if [ -z "$TEST_EXE" ]; then
  cd src-tauri
  TEST_EXE=$(cargo test --lib --no-run --message-format=json 2>/dev/null | grep -o '"executable":"[^"]*"' | tail -1 | cut -d'"' -f4 | sed 's/\\\\/\//g')
fi
win() { if command -v cygpath > /dev/null; then cygpath -w "$1"; else echo "Z:$1"; fi; }
LIFEOS_DRY_RUN=$(win "$D") $RUN "$TEST_EXE" a_dry_run_of_the_worker --ignored --nocapture --test-threads=1
rm -rf "$(dirname "$D")"
