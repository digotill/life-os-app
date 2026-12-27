"""feel-launch.py <exe> <port> <data>: starts a test build on made-up data (big-data.py), on a Windows desktop of its own.
Nothing shows on the screen, nothing takes the focus, no sound. Stays until the app ends; `stop` in place of <data> ends it."""
import ctypes as C, json, os, re, subprocess, sys
from ctypes import wintypes as W

exe, port, data = os.path.abspath(sys.argv[1]), sys.argv[2], os.path.abspath(sys.argv[3])
if sys.argv[3] == "stop":
    ps = f"Get-Process life-os -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -eq '{exe}' }} | Stop-Process -Force"
    sys.exit(subprocess.run(["powershell", "-NoProfile", "-Command", ps]).returncode)
# The compiler cuts the name in two halves. Another name shares the one-window lock with the daily app, and this start would bring that forward.
if not re.search(rb"com\.lifeos\.feel|feos\.feel.{0,64}com\.life|com\.life.{0,64}eos\.feel", open(exe, "rb").read(), re.S): sys.exit(f"not a com.lifeos.feel build: {exe}")
if not os.path.isfile(os.path.join(data, "test-data.txt")): sys.exit(f"not made-up data: {data}")
local = os.path.join(data, "local")
settings = os.path.join(local, "LifeOSDesktop", "settings.json")
if not os.path.isfile(settings): open(settings, "w").write(json.dumps({"glass": True, "background": "tint", "anim_speed": "normal"}))
env = {k: v for k, v in os.environ.items() if not k.upper().startswith("ONEDRIVE") and k.upper() != "LOCALAPPDATA"}
env.update(OneDrive=data, LOCALAPPDATA=local, LIFEOS_CALENDAR_MOCK="events", LIFEOS_STARTUP_TEST="e2e", LIFEOS_APPS_TEST="e2e",
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={port} --mute-audio --disable-features=CalculateNativeWinOcclusion,msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-backgrounding-occluded-windows --disable-renderer-backgrounding")

class SI(C.Structure):
    _fields_ = [("cb", W.DWORD), ("r", W.LPWSTR), ("desk", W.LPWSTR), ("title", W.LPWSTR)] + [(n, W.DWORD) for n in "x y xs ys xc yc fill flags".split()] + [("show", W.WORD), ("cb2", W.WORD), ("r2", C.c_void_p), ("i", W.HANDLE), ("o", W.HANDLE), ("e", W.HANDLE)]
class PI(C.Structure): _fields_ = [("p", W.HANDLE), ("t", W.HANDLE), ("pid", W.DWORD), ("tid", W.DWORD)]
u, k = C.WinDLL("user32", use_last_error=True), C.WinDLL("kernel32", use_last_error=True)
u.CreateDesktopW.restype = W.HANDLE
u.CreateDesktopW.argtypes = [W.LPCWSTR, C.c_void_p, C.c_void_p, W.DWORD, W.DWORD, C.c_void_p]
desk = u.CreateDesktopW("LifeOSFeel", None, None, 0, 0x10000000, None)
if not desk: sys.exit(f"no desktop: {C.get_last_error()}")
si, pi = SI(cb=C.sizeof(SI), desk="LifeOSFeel"), PI()
block = C.create_unicode_buffer("\0".join(f"{a}={b}" for a, b in sorted(env.items(), key=lambda x: x[0].upper())) + "\0\0")
if not k.CreateProcessW(exe, C.create_unicode_buffer(f'"{exe}" --ui'), None, None, False, 0x20 | 0x400, block, None, C.byref(si), C.byref(pi)): sys.exit(f"no start: {C.get_last_error()}")
print("started", pi.pid, flush=True)
k.WaitForSingleObject.argtypes = [W.HANDLE, W.DWORD]
k.WaitForSingleObject(pi.p, 0xFFFFFFFF)
print("ended", flush=True)
