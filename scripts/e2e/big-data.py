"""A made-up library as big as a real one, for timing the app: tests/sample plus 30,000 photos, clips, lists and covers.
Only the counts and sizes follow a real folder. Every name and picture is made here.
Usage: python big-data.py <new folder>   (about 4 minutes and 700 MB, most files are hard links to a few pictures)"""
import datetime as dt, os, random, re, shutil, subprocess, sys
from pathlib import Path
from PIL import Image, ImageDraw

PHOTOS, MONTHS, REVIEW, CLIPS, SHOTS = 29_000, 170, 690, 657, 187
here = Path(__file__).resolve()
rnd = random.Random(11)
today = dt.date.today()

def picture(w, h):
    """Soft fields, shapes and fine grain: about as big and as slow to decode as a real photo."""
    base = Image.frombytes("RGB", (8, 8), rnd.randbytes(192)).resize((w, h), Image.BICUBIC)
    d = ImageDraw.Draw(base)
    for _ in range(60):
        x, y, r = rnd.randrange(w), rnd.randrange(h), rnd.randrange(w // 40 + 1, w // 6 + 2)
        d.ellipse((x - r, y - r, x + r, y + r), outline=tuple(rnd.randbytes(3)), width=max(1, w // 300))
    return Image.blend(base, Image.effect_noise((w, h), 22).convert("RGB"), 0.16)

def key(path, size, ms):
    """thumb_key in library.rs: the name of a preview."""
    h = 0xcbf29ce484222325
    for b in f"{path}|{size}|{ms}".encode(): h = ((h ^ b) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"

A = "Amber Silent Northern Paper Hollow Golden Winter Broken Distant Crimson Quiet Electric Velvet Salt Iron Glass Lunar Burning Emerald Lost Second Tidal Copper Wild Pale Stone".split()
B = "Harbour Garden Signal Kingdom Orchard Station Machine River Letters Theatre Voyage Summer Compass Lantern Bridge Island Archive Canyon Meadow Circus Atlas Tower Engine Forest Mirror Parade".split()
names = [f"{a} {b}" for a in A for b in B]
rnd.shuffle(names)
title = iter(names).__next__
slug = lambda s: re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")

def main(out):
    if out.exists(): sys.exit(f"{out} is there already")
    shutil.copytree(here.parents[2] / "tests" / "sample", out)
    subprocess.run([sys.executable, here.with_name("shift-dates.py"), out], check=True)
    life, local = out / "01_Personal/Life OS", out / "local/LifeOSDesktop"
    thumbs, base = local / "thumbs", out / "_base"
    for d in (thumbs, base): d.mkdir(parents=True)

    # A hard link shares its file's size and time, and one file takes at most 1023 links.
    def stock(name, n, w, h, ext="jpg", quality=86):
        files = []
        for i in range(n):
            p = base / f"{name}{i:02}.{ext}"
            picture(w, h).save(p, **({} if ext == "png" else {"quality": quality}))
            t = (dt.datetime(2024, 1, 1) + dt.timedelta(days=9 * i)).timestamp()
            os.utime(p, (t, t))
            files.append(p)
        return files
    used = {}
    def link(files, to):
        """Links the next file of the set that has room to `to`, and gives the path as the app writes it, its size and its time."""
        src = files[rnd.randrange(len(files))]
        n = used[src] = used.get(src, 0) + 1
        if n >= 1000:
            twin = src.with_name(f"{src.stem}-{n}{src.suffix}"); shutil.copy2(src, twin); files[files.index(src)] = twin; src = twin; used[src] = 1
        os.link(src, to)
        s = os.stat(to)
        return str(to).replace("\\", "/"), s.st_size, s.st_mtime_ns // 1_000_000
    shapes = [("l", 24, 320, 240, 0.66), ("p", 12, 240, 320, 0.22), ("w", 10, 320, 180, 0.12)]
    small = {n: stock("t" + n, k, w, h, quality=74) for n, k, w, h, _ in shapes}
    big = {"l": stock("photo-l", 12, 4000, 3000, quality=60), "p": stock("photo-p", 8, 3000, 4000, quality=60), "w": stock("photo-w", 6, 4000, 2250, quality=60)}
    png = {"l": stock("png-l", 3, 1200, 900, "png"), "p": stock("png-p", 4, 1080, 1920, "png"), "w": stock("png-w", 3, 1920, 1080, "png")}
    clip = sorted((out / "03_Gaming/Clips").rglob("*.mp4"))[:2]
    def preview(got, shape): link(small[shape], thumbs / f"{key(*got)}.jpg")

    # Photos: a few very full months, many small ones, newest last year fullest.
    weight = [rnd.paretovariate(1.1) for _ in range(MONTHS)]
    left = PHOTOS
    y, m = today.year, today.month
    for i, w in enumerate(weight):
        n = left if i == MONTHS - 1 else min(left, max(1, min(1548, round(PHOTOS * w / sum(weight)))))
        left -= n
        d = out / f"02_Files/Pictures/Photos/{y}/{y}-{m:02}"
        d.mkdir(parents=True, exist_ok=True)
        for j in range(n):
            shape = rnd.choices("lpw", [s[4] for s in shapes])[0]
            day = f"{y}{m:02}{1 + j * 27 // max(n, 1):02}_{j // 3600 % 24:02}{j // 60 % 60:02}{j % 60:02}"
            r = rnd.random()
            if r < 0.035: got = link(clip, d / f"VID_{day}_{j}.mp4")
            elif r < 0.12: got = link(png[shape], d / f"Screenshot_{day}_{j}.png")
            else: got = link(big[shape], d / f"IMG_{day}_{j}.jpg")
            if rnd.random() < 0.998: preview(got, shape)
        y, m = (y, m - 1) if m > 1 else (y - 1, 12)
    review = ["# Review", ""]
    (out / "02_Files/Pictures/Photos/_review/double").mkdir(parents=True, exist_ok=True)
    for j in range(REVIEW):
        name = f"IMG_double_{j:04}.jpg"
        preview(link(big["l"], out / f"02_Files/Pictures/Photos/_review/double/{name}"), "l")
        review.append(f"- double/{name} · {str(out)}\\02_Files\\Pictures\\Photos\\2024\\2024-03\\{name}")
    (out / "02_Files/Pictures/Photos/_review/review.md").write_text("\n".join(review) + "\n", encoding="utf8")

    # Clips and screenshots: one big folder per favourite game, then a long tail.
    games = [title() for _ in range(40)]
    share = [131, 117, 80, 69, 29, 28] + [7] * 34
    for j in range(CLIPS):
        g = rnd.choices(games, share)[0]
        d = out / "03_Gaming/Clips" / g; d.mkdir(parents=True, exist_ok=True)
        at = today - dt.timedelta(days=j)
        preview(link(clip, d / f"{g} {at} {j % 24:02}-{j % 60:02}-00.mp4"), "w")
    shots = stock("shot", 6, 2560, 1440, "png")
    for j in range(SHOTS):
        g = rnd.choice(games[:11])
        d = out / "03_Gaming/Screenshots" / g; d.mkdir(parents=True, exist_ok=True)
        preview(link(shots, d / f"{g} {today - dt.timedelta(days=3 * j)} {j % 24:02}-00-00.png"), "w")

    # Shows: six folders, 44 episodes, as MKV and MP4 with their words.
    video = next((out / "02_Files/Media/Movies").glob("*.mkv"))
    progress = ["# Media progress", ""]
    shows = [title() for _ in range(6)]
    for i, s in enumerate(shows):
        d = out / f"02_Files/Media/Series/{s}/Season 1"; d.mkdir(parents=True)
        for e in range(8 if i else 4):
            shutil.copy2(video, d / f"{s} S01E{e + 1:02}.mkv")
            (d / f"{s} S01E{e + 1:02}.vtt").write_text("WEBVTT\n", encoding="utf8")
            if e < 3: progress.append(f"- Series/{s}/Season 1/{s} S01E{e + 1:02}.mkv · {600 + e}{' · done' if e < 2 else ''}")
    (life / "media/progress.md").write_text("\n".join(progress) + "\n", encoding="utf8")

    # For you: 14 shelves, 138 titles, each with a cover, as the background run leaves them.
    loose, kept = local / "for-you-covers", life / "media/covers"
    for d in (loose, kept): d.mkdir(parents=True)
    fy = ["# For you", "", f"Releases: {today} · tried {today}", f"Claude: {today} · tried {today}"]
    shelves = [("Games", "game", 5), ("Watch", "series", 5), ("Read", "manga", 4)]
    heads = ["New this week", "Coming soon", "Because you like stories", "Short and good", "Worth a try"]
    for page, kind, n in shelves:
        for i in range(n):
            fy += ["", f"## {page} · {heads[i]} · {'claude' if i > 1 else 'new'} · {today}", ""]
            for _ in range(10 if len(fy) < 150 else 9):
                t = title()
                fy.append(f"- {t} · {kind} · {today - dt.timedelta(days=rnd.randrange(30))} · A made-up reason to try it · https://anilist.co/search/x")
                picture(600, 900).save(loose / f"{slug(t)}.jpg", quality=88)
    (life / "media/for-you.md").write_text("\n".join(fy) + "\n", encoding="utf8")
    for s in shows:
        picture(1000, 1500).save(kept / f"{slug(s)}.jpg", quality=90); picture(3840, 2160).save(kept / f"{slug(s)}.wide.jpg", quality=80)
    for t in ("Heat", "Severance", "Andor", "Berserk", "Hades"): picture(1000, 1500).save(kept / f"{slug(t)}.jpg", quality=90)

    # Money, workouts and lessons.
    shops = ["BASKETTO STORES", "CITY TRAINS", "CORNER CAFE", "BOOK SHOP", "PHARMACY"]
    first = today.replace(day=1)
    for i in range(1, 14):
        first = (first - dt.timedelta(days=1)).replace(day=1)
        lines = [f"- {first.replace(day=1 + j * 27 // 75)} · -{rnd.randrange(200, 9000) / 100:.2f} · {rnd.choice(shops)} {j:04} · {rnd.choice(['Groceries', 'Transport', 'Eating out'])}" for j in range(75)]
        (life / f"money/{first:%Y-%m}.md").write_text(f"# {first:%Y-%m} spending\n\n" + "\n".join(lines) + "\n", encoding="utf8")
    for i in range(93):
        day = today - dt.timedelta(days=2 + 3 * i)
        lift = "\n".join(f"- {x}: {60 - i // 4 + k}kg x 8, {60 - i // 4 + k}kg x 7, {60 - i // 4 + k}kg x 6" for k, x in enumerate(["Bench press", "Overhead press", "Incline dumbbell press", "Lateral raise", "Triceps pushdown"]))
        (life / f"gym/{day}.md").write_text(f"# Push, {day}\n\nRoutine: Push\n\n{lift}\n", encoding="utf8")
    import json
    text = "A made-up paragraph about nothing much, long enough to read like a lesson. " * 8
    for folder, courses, n in (("Courses/Study/_build", ["client", "server", "testserver", "cpp", "lua"], 8), ("Uni Learning/_build", ["demo", "maths", "nets", "ethics"], 12)):
        for c in courses:
            for k in range(n):
                p = out / f"04_Learning/{folder}/{c}-9-{k:02}.json"
                p.write_text(json.dumps({"lessons": [{"id": f"9.{k}.{j}", "title": f"{c.title()} lesson {k}.{j}", "en": "", "body": [{"p": text}] * 12, "tasks": [], "problems": []} for j in range(6)]}), encoding="utf8")
    n = sum(len(f) for _, _, f in os.walk(out / "02_Files/Pictures/Photos"))
    print(n, "photos,", len(list(thumbs.iterdir())), "previews in", out)

if __name__ == "__main__":
    assert key("a", 1, 2) == key("a", 1, 2) != key("a", 1, 3) and slug("Heat: Part Two!") == "heat-part-two"
    main(Path(sys.argv[1]).resolve())
