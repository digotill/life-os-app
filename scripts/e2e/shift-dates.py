"""Move every date in a copy of tests/sample forward so the sample's 'today' (2026-12-19) is the real today.
Usage: python shift-dates.py <folder>. Edits text files and renames dated files in place."""
import datetime as dt, os, re, sys

BASE = dt.date(2026, 12, 19)
DATE = re.compile(r"\b(\d{4})-(\d{2})-(\d{2})\b")

def shift(text, days):
    def one(m):
        try: return (dt.date(*map(int, m.groups())) + dt.timedelta(days)).isoformat()
        except ValueError: return m.group(0)
    return DATE.sub(one, text)

def run(root, days):
    if not os.path.isfile(os.path.join(root, "test-data.txt")): sys.exit(f"Not a copy of tests/sample: {root}")
    if not days: return
    for d, dirs, files in os.walk(root, topdown=False):
        for f in sorted(files, reverse=days > 0):  # newest first when moving forward, so names never clash
            p = os.path.join(d, f)
            if f.endswith((".md", ".json", ".txt", ".csv")):
                s = open(p, encoding="utf-8", newline="").read()
                t = shift(s, days)
                if t != s: open(p, "w", encoding="utf-8", newline="").write(t)
            n = shift(f, days)
            if n != f: os.rename(p, os.path.join(d, n))

if __name__ == "__main__":
    assert shift("due 2026-12-19, 2026-12-31", 1) == "due 2026-12-20, 2027-01-01"
    run(sys.argv[1], (dt.date.today() - BASE).days)
