"""Writes src-tauri/src/calendar/zones.txt from the public time zone data (IANA) and, with the path of a folder that holds
`windows_tz.py` of tzlocal, the names Windows uses. Run it again when a country changes its clock:

    PYTHONTZPATH=<zoneinfo of the tzdata package> python scripts/dev/zones.py <folder>

The package also has the old names, such as Asia/Calcutta, which a web view still says."""
import re, struct, sys, zoneinfo
from pathlib import Path

SINCE = 946684800  # 2000: older events keep the offset of then
OUT = Path(__file__).resolve().parents[2] / "src-tauri/src/calendar/zones.txt"


def tzif(name):
    for base in zoneinfo.TZPATH:
        p = Path(base, name)
        if p.is_file():
            data = p.read_bytes()
            break
    else:
        import importlib.resources as r
        data = r.files("tzdata.zoneinfo").joinpath(name).read_bytes()
    def head(at):
        return struct.unpack(">6l", data[at + 20 : at + 44])
    isut, isstd, leap, times, types, chars = head(0)
    at = 44 + times * 5 + types * 6 + chars + leap * 8 + isstd + isut  # the old part, in 32 bits
    isut, isstd, leap, times, types, chars = head(at)
    at += 44
    when = struct.unpack(f">{times}q", data[at : at + times * 8]); at += times * 8
    kind = data[at : at + times]; at += times
    offs = [struct.unpack(">lbB", data[at + i * 6 : at + i * 6 + 6])[0] for i in range(types)]
    steps = [(w, offs[k]) for w, k in zip(when, kind)]
    return steps, data.rstrip(b"\n").rsplit(b"\n", 1)[1].decode()


def secs(t):
    sign = -1 if t.startswith("-") else 1
    h, m, s = (t.lstrip("+-").split(":") + ["0", "0"])[:3]
    return sign * (int(h) * 3600 + int(m) * 60 + int(s))


def rule(foot):
    """The rule that holds from now on: the offset, and with summer time also its offset and both days it changes."""
    name = r"(?:<[^>]+>|[A-Za-z]+)"
    m = re.fullmatch(rf"{name}([-+\d:]+)(?:{name}([-+\d:]+)?,M([\d.]+)(?:/([-\d:]+))?,M([\d.]+)(?:/([-\d:]+))?)?", foot)
    std = -secs(m[1])
    if not m[3]:
        return [std]
    dst = -secs(m[2]) if m[2] else std + 3600
    return [std, dst, *map(int, m[3].split(".")), secs(m[4] or "2"), *map(int, m[5].split(".")), secs(m[6] or "2")]


def line(name):
    steps, foot = tzif(name)
    from datetime import datetime, timezone, timedelta
    tz = zoneinfo.ZoneInfo(name)  # it also knows the rule at the end of the file, which can hold since before 2000
    steps = [(SINCE, int(tz.utcoffset(datetime.fromtimestamp(SINCE, tz)).total_seconds()))] + [(w, o) for w, o in steps if w > SINCE]
    r = rule(foot)
    if len(r) == 1:
        # Only the last change counts; a step to the same offset says nothing.
        kept = [s for i, s in enumerate(steps) if i == 0 or s[1] != steps[i - 1][1]]
        return ",".join(map(str, r)) + "|" + " ".join(f"{w}:{o}" for w, o in kept if len(kept) > 1 or o != r[0])
    def change(y, mo, wk, wd, t, off):
        d = datetime(y, mo, 1)
        d += timedelta(days=(wd - (d.weekday() + 1) % 7) % 7 + (wk - 1) * 7)
        if d.month != mo: d -= timedelta(days=7)
        return int(d.replace(tzinfo=timezone.utc).timestamp()) + t - off
    # The steps that the rule gives anyway go, from the newest back.
    at = set()
    for y in range(1999, 2040):
        at |= {(change(y, *r[2:5], r[5], r[0]), r[1]), (change(y, *r[6:9], r[9], r[1]), r[0])}
    while len(steps) > 1 and steps[-1] in at: steps.pop()
    return ",".join(map(str, r)) + "|" + " ".join(f"{w}:{o}" for w, o in steps)


def main():
    same = {}
    for name in sorted(zoneinfo.available_timezones() | {"Etc/UTC", "UTC"}):
        if name.startswith(("posix/", "right/")) or name in ("Factory", "localtime"): continue
        same.setdefault(line(name), []).append(name)
    out = ["# Public time zone data (IANA), written by scripts/dev/zones.py. offset[,summer,month,week,day,time,month,week,day,time]|changes before that rule|names"]
    out += [f"{k}|{' '.join(v)}" for k, v in sorted(same.items(), key=lambda x: x[1][0])]
    if len(sys.argv) > 1:
        sys.path.insert(0, sys.argv[1])
        from windows_tz import win_tz
        out += ["# Windows"] + [f"{k}={v}" for k, v in sorted(win_tz.items())]
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    print(len(out), "lines,", OUT.stat().st_size, "bytes")


main()
