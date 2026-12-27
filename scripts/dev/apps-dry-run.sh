#!/bin/bash
# Runs every command of the app list and the updates on made-up apps. Nothing real is read, started, updated or uninstalled.
# Usage: scripts/dev/apps-dry-run.sh   (CARGO_TARGET_DIR as for the other Rust tests)
export MSYS_NO_PATHCONV=1
K='HKCU\Software\LifeOSTest\dry'; D="$(mktemp -d)"; W="$D/LifeOSDesktop/apps-test/winget"; mkdir -p "$W"
trap 'reg.exe delete "$K" /f > /dev/null; rm -r "$D"' EXIT
app() { k="$1"; shift; while [ $# -gt 0 ]; do reg.exe add "$K\\$k" /v "$1" /d "$2" /f > /dev/null || exit 1; shift 2; done; }
app 'Uninstall\DryNotes' DisplayName "Dry Notes" DisplayVersion 1.0 DisplayIcon 'C:\Dry\notes.exe,0' UninstallString '"C:\Dry\unins000.exe" /LOG'
app 'Machine\Uninstall\DryGame' DisplayName "Dry Game" InstallLocation 'C:\Dry\steamapps\common\Dry Game' UninstallString '"C:\Dry\steam.exe" steam://uninstall/4242'
app 'Machine\Uninstall\DryShell' DisplayName "Dry Shell" DisplayIcon 'C:\Dry\shell.exe' UninstallString 'cmd.exe /c echo hello'
app 'Machine\Uninstall\DryPart' DisplayName "Microsoft Visual C++ 2022 Runtime" UninstallString 'C:\Dry\part.exe'
app 'Machine\Uninstall\DryTool' DisplayName "Dry Tool" DisplayIcon 'C:\Dry\Console\tool.exe' UninstallString 'C:\Dry\unins001.exe'
app 'Machine\Uninstall\DryHub' DisplayName "Dry Hub" InstallLocation 'C:\Dry\Gone\Hub' UninstallString 'C:\Dry\Gone\Hub\unins000.exe'
printf 'Name        Id              Version   Available\r\n-----------------------------------------------\r\nDry Notes   Example.Notes   1.0       1.1\r\n' > "$W/upgrade.txt"
printf 'Name        Id              Version   Pin type\r\n----------------------------------------------\r\nDry Zip     Example.Zip     26.05     Pinning\r\n' > "$W/pin.txt"
printf 'Name        Id              Version\r\n-----------------------------------\r\nDry Notes   Example.Notes   1.0\r\n' > "$W/list.txt"
cd "$(dirname "$0")/../../src-tauri" || exit 1
EXE="$(cargo test --lib --no-run 2>&1 | sed -n 's/.*Executable.*(\(.*\)).*/\1/p')"
[ -n "$EXE" ] || { echo "The tests do not build: run cargo test."; exit 1; }
LIFEOS_APPS_TEST=dry LOCALAPPDATA="$(cygpath -w "$D")" "$EXE" a_dry_run --ignored
