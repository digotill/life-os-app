"""Gaegu, the app's font, has no accented letters, so "ã" and "ô" came from a heavier system font.
This builds them from Gaegu's own letters, with marks drawn at Gaegu's stroke width, into two small files that
app.css adds to the "Gaegu" family. Nothing is downloaded. Run again after a new @fontsource/gaegu:
    python scripts/dev/accents.py
Neither font has figures of one width either, so `tabular-nums` did nothing: a clock moved what stood beside it every second.
The same two files hold Gaegu's figures, with a second set of one width for `tabular-nums`. serif-clock.ttf holds
Instrument Serif's figures in one width, for a big clock that ticks (--serif-clock).
Both fonts are under the SIL Open Font License 1.1 and reserve no font name (src/lib/fonts/LICENSE).
"""
import math
import pathlib
import shutil
import struct
import zlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "node_modules/@fontsource/gaegu"
SERIF = ROOT / "node_modules/@fontsource/instrument-serif"
OUT = ROOT / "src/lib/fonts"


def tables(path):
    b = path.read_bytes()
    out = {}
    for i in range(struct.unpack(">H", b[12:14])[0]):
        tag, off, clen, olen = struct.unpack(">4sIII", b[44 + 20 * i:44 + 20 * i + 16])
        d = b[off:off + clen]
        out[tag.decode()] = zlib.decompress(d) if clen != olen else d
    return out


def char_map(c):
    out = {}
    for i in range(struct.unpack(">H", c[2:4])[0]):
        so = struct.unpack(">I", c[8 + 8 * i:12 + 8 * i])[0]
        if struct.unpack(">H", c[so:so + 2])[0] != 4:
            continue
        sc = struct.unpack(">H", c[so + 6:so + 8])[0] // 2
        ends = struct.unpack(">%dH" % sc, c[so + 14:so + 14 + 2 * sc])
        starts = struct.unpack(">%dH" % sc, c[so + 16 + 2 * sc:so + 16 + 4 * sc])
        deltas = struct.unpack(">%dh" % sc, c[so + 16 + 4 * sc:so + 16 + 6 * sc])
        ro = so + 16 + 6 * sc
        offs = struct.unpack(">%dH" % sc, c[ro:ro + 2 * sc])
        for k, (s, e) in enumerate(zip(starts, ends)):
            for u in range(s, min(e, 0xFFFE) + 1):
                if offs[k]:
                    at = ro + 2 * k + offs[k] + 2 * (u - s)
                    g = struct.unpack(">H", c[at:at + 2])[0]
                    out[u] = (g + deltas[k]) & 0xFFFF if g else 0
                else:
                    out[u] = (u + deltas[k]) & 0xFFFF
    return out


def contours(glyph):
    """A simple glyph as lists of (x, y, on_curve)."""
    if not glyph:
        return []
    n = struct.unpack(">h", glyph[:2])[0]
    assert n >= 0, "a composite glyph: not handled"
    ends = struct.unpack(">%dH" % n, glyph[10:10 + 2 * n])
    p = 10 + 2 * n
    p += 2 + struct.unpack(">H", glyph[p:p + 2])[0]
    total = ends[-1] + 1
    flags = []
    while len(flags) < total:
        f = glyph[p]
        p += 1
        flags.append(f)
        if f & 8:
            flags += [f] * glyph[p]
            p += 1

    def axis(p, short, same):
        v, out = 0, []
        for f in flags:
            if f & short:
                v += glyph[p] if f & same else -glyph[p]
                p += 1
            elif not f & same:
                v += struct.unpack(">h", glyph[p:p + 2])[0]
                p += 2
            out.append(v)
        return p, out

    p, xs = axis(p, 2, 16)
    p, ys = axis(p, 4, 32)
    pts = [(x, y, f & 1) for x, y, f in zip(xs, ys, flags)]
    return [pts[a + 1:b + 1] for a, b in zip((-1,) + ends, ends)]


def box(shape):
    pts = [p for c in shape for p in c]
    return min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)


def moved(shape, dx=0, dy=0, sx=1.0):
    return [[(round(x * sx + dx), round(y + dy), on) for x, y, on in c] for c in shape]


def encode(shape):
    pts = [p for c in shape for p in c]
    ends, n = [], -1
    for c in shape:
        n += len(c)
        ends.append(n)
    out = struct.pack(">hhhhh", len(shape), *box(shape)) + struct.pack(">%dH" % len(ends), *ends) + struct.pack(">H", 0)
    out += bytes(on for _, _, on in pts)
    for i in (0, 1):
        last = 0
        for p in pts:
            out += struct.pack(">h", p[i] - last)
            last = p[i]
    return out + b"\0" * (-len(out) % 4)


def stroke(line, w):
    """A polyline as one outline of width `w` with round ends: a pen stroke."""
    r = w / 2
    dirs = []
    for (ax, ay), (bx, by) in zip(line, line[1:]):
        d = math.hypot(bx - ax, by - ay)
        dirs.append(((bx - ax) / d, (by - ay) / d))

    def side(points, ds):
        out = []
        for i, (x, y) in enumerate(points):
            ux = sum(d[0] for d in ds[max(0, i - 1):i + 1])
            uy = sum(d[1] for d in ds[max(0, i - 1):i + 1])
            d = math.hypot(ux, uy) or 1
            out.append((x - uy / d * r, y + ux / d * r))
        return out

    def cap(centre, d):
        a = math.atan2(d[1], d[0])
        return [(centre[0] + r * math.cos(a + t), centre[1] + r * math.sin(a + t)) for t in (math.pi / 4, 0, -math.pi / 4)]

    back = [(-x, -y) for x, y in reversed(dirs)]
    path = side(line, dirs) + cap(line[-1], dirs[-1]) + side(line[::-1], back) + cap(line[0], back[-1])
    return [(round(x), round(y), 1) for x, y in path]


def marks(w, dot):
    """Each mark around x 0 with its foot at y 0 (the cedilla hangs below it)."""
    wave = [(x, w * (0.55 + 0.5 * math.sin(-x / 120 * math.pi))) for x in range(-120, 121, 20)]
    x0, y0, x1, y1 = box(dot)
    half = moved(dot, -(x0 + x1) / 2, -y0)
    return {
        "tilde": [stroke(wave, w)],
        "circumflex": [stroke([(-90, 5), (0, 95), (90, 5)], w)],
        "acute": [stroke([(-35, 5), (45, 110)], w)],
        "grave": [stroke([(35, 5), (-45, 110)], w)],
        "diaeresis": moved(half, -75) + moved(half, 75),
        "cedilla": [stroke([(5, 15), (25, -40), (0, -80), (-50, -85)], w * 0.9)],
    }


LETTERS = {
    "à": "a grave", "á": "a acute", "â": "a circumflex", "ã": "a tilde", "ä": "a diaeresis",
    "è": "e grave", "é": "e acute", "ê": "e circumflex", "ë": "e diaeresis",
    "ì": "i grave", "í": "i acute", "î": "i circumflex", "ï": "i diaeresis",
    "ò": "o grave", "ó": "o acute", "ô": "o circumflex", "õ": "o tilde", "ö": "o diaeresis",
    "ù": "u grave", "ú": "u acute", "û": "u circumflex", "ü": "u diaeresis",
    "ç": "c cedilla", "ñ": "n tilde",
}
LETTERS.update({k.upper(): f"{v.split()[0].upper()} {v.split()[1]}" for k, v in list(LETTERS.items())})


DIGITS = "0123456789"


def even(shape, wide):
    """A figure in the middle of a cell `wide` units wide."""
    x0, _, x1, _ = box(shape)
    return moved(shape, (wide - x0 - x1) / 2)


def one_width(first, step):
    """The GSUB table of one feature, tnum: the ten glyphs from `first` on become the ones `step` further."""
    script = struct.pack(">H4sH", 1, b"DFLT", 8) + struct.pack(">HHHHHH", 4, 0, 0, 0xFFFF, 1, 0)
    feature = struct.pack(">H4sH", 1, b"tnum", 8) + struct.pack(">HHH", 0, 1, 0)
    lookup = struct.pack(">HH", 1, 4) + struct.pack(">HHHH", 1, 0, 1, 8) + struct.pack(">HHH", 1, 6, step) + struct.pack(">HHHHH", 2, 1, first, first + 9, 0)
    return struct.pack(">HHHHH", 1, 0, 10, 10 + len(script), 10 + len(script) + len(feature)) + script + feature + lookup


def build(source, cell, clock=False):
    """The added letters and the figures of `source`. `cell`: the one width of a figure, in parts of the type size."""
    t = tables(source)
    n = struct.unpack(">H", t["maxp"][4:6])[0]
    if struct.unpack(">h", t["head"][50:52])[0]:
        loca = struct.unpack(">%dI" % (n + 1), t["loca"][:4 * n + 4])
    else:
        loca = [2 * v for v in struct.unpack(">%dH" % (n + 1), t["loca"][:2 * n + 2])]
    glyphs = [t["glyf"][loca[i]:loca[i + 1]] for i in range(n)]
    long = struct.unpack(">H", t["hhea"][34:36])[0]
    metrics = [struct.unpack(">Hh", t["hmtx"][4 * i:4 * i + 4]) for i in range(long)]
    metrics += [(metrics[-1][0], struct.unpack(">h", t["hmtx"][4 * long + 2 * i:4 * long + 2 * i + 2])[0]) for i in range(n - long)]
    cmap = char_map(t["cmap"])
    shape = lambda ch: contours(glyphs[cmap[ord(ch)]])
    advance = lambda ch: metrics[cmap[ord(ch)]][0]
    wide = round(cell * struct.unpack(">H", t["head"][18:20])[0])
    if clock:
        return pack(t, [glyphs[0]], metrics[:1], {d: (even(shape(d), wide), wide) for d in DIGITS})

    hyphen, dot = shape("-"), shape(".")
    w = box(hyphen)[3] - box(hyphen)[1]  # the pen: as thick as Gaegu's hyphen
    mark = marks(w, dot)
    added = {}

    for letter, how in LETTERS.items():
        base, name = how.split()
        body = shape(base)
        if base == "i":  # without its dot, the higher of the two shapes
            body = sorted(body, key=lambda c: min(p[1] for p in c))[:1]
        x0, _, x1, top = box(body)
        over = moved(mark[name], (x0 + x1) / 2, 0 if name == "cedilla" else top + w / 2 + (15 if base.isupper() else 32))
        added[letter] = (body + over, advance(base))

    x0, y0, x1, y1 = box(dot)
    step = advance(".") * 0.8
    added["·"] = (moved(dot, dy=190 - y0), advance("."))
    added["…"] = (dot + moved(dot, step) + moved(dot, 2 * step), round(2 * step) + advance("."))
    for ch, by in (("–", 1.2), ("—", 1.8)):
        added[ch] = (moved(hyphen, sx=by), round(advance("-") * by))
    for d in DIGITS:
        added[d] = (shape(d), advance(d))
    return pack(t, [glyphs[0]], metrics[:1], added, [(even(shape(d), wide), wide) for d in DIGITS])


def pack(t, glyphs, metrics, added, tabular=()):
    """A font of the first glyph and the `added` ones. `tabular`: the figures again, reached by tnum."""
    new = {}
    for ch, (s, adv) in sorted(added.items()):
        new[ord(ch)] = len(glyphs)
        glyphs.append(encode(s))
        metrics.append((adv, box(s)[0]))

    step = len(glyphs) - new[ord("0")]
    for s, adv in tabular:
        glyphs.append(encode(s))
        metrics.append((adv, box(s)[0]))

    glyf, offsets = b"", [0]
    for g in glyphs:
        glyf += g + b"\0" * (-len(g) % 4)
        offsets.append(len(glyf))
    total = len(glyphs)

    # One segment a character, and the closing one the format asks for.
    codes = sorted(new) + [0xFFFF]
    deltas = [(new[c] - c) & 0xFFFF for c in codes[:-1]] + [1]
    sc = len(codes)
    power = 2 ** int(math.log2(sc))
    sub = struct.pack(">HHHHHHH", 4, 16 + 8 * sc, 0, 2 * sc, 2 * power, int(math.log2(power)), 2 * (sc - power))
    sub += struct.pack(">%dH" % sc, *codes) + b"\0\0" + struct.pack(">%dH" % sc, *codes)
    sub += struct.pack(">%dH" % sc, *deltas) + b"\0\0" * sc
    head = bytearray(t["head"])
    head[8:12] = b"\0\0\0\0"
    head[50:52] = struct.pack(">h", 1)
    maxp = bytearray(t["maxp"])
    maxp[4:6] = struct.pack(">H", total)
    maxp[6:10] = struct.pack(">HH", 400, 12)  # most points and shapes in a glyph
    hhea = bytearray(t["hhea"])
    hhea[34:36] = struct.pack(">H", total)

    t = {k: t[k] for k in ("OS/2", "gasp", "head", "hhea", "maxp", "name", "post")}  # the other tables speak of glyphs that are not here
    if tabular:
        t["GSUB"] = one_width(new[ord("0")], step)
    t.update({
        "glyf": glyf,
        "loca": struct.pack(">%dI" % (total + 1), *offsets),
        "hmtx": b"".join(struct.pack(">Hh", *m) for m in metrics),
        "cmap": struct.pack(">HHHHI", 0, 1, 3, 1, 12) + sub,
        "head": bytes(head),
        "maxp": bytes(maxp),
        "hhea": bytes(hhea),
        "post": struct.pack(">I", 0x00030000) + t["post"][4:32],
    })
    return ttf(t)


def ttf(t):
    def total(d):
        d += b"\0" * (-len(d) % 4)
        return sum(struct.unpack(">%dI" % (len(d) // 4), d)) & 0xFFFFFFFF

    tags = sorted(t)
    n = len(tags)
    power = 2 ** int(math.log2(n))
    out = struct.pack(">IHHHH", 0x00010000, n, 16 * power, int(math.log2(power)), 16 * (n - power))
    off, body, head_at = 12 + 16 * n, b"", 0
    for tag in tags:
        d = t[tag]
        out += struct.pack(">4sIII", tag.encode(), total(d), off, len(d))
        if tag == "head":
            head_at = off
        pad = d + b"\0" * (-len(d) % 4)
        body += pad
        off += len(pad)
    font = bytearray(out + body)
    font[head_at + 8:head_at + 12] = struct.pack(">I", (0xB1B0AFBA - total(bytes(font))) & 0xFFFFFFFF)
    return bytes(font)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    made = {f"gaegu-accents-{w}.ttf": build(SOURCE / f"files/gaegu-latin-{w}-normal.woff", 0.51) for w in (400, 700)}
    made["serif-clock.ttf"] = build(SERIF / "files/instrument-serif-latin-400-normal.woff", 0.43, clock=True)
    for name, font in made.items():
        (OUT / name).write_bytes(font)
        print(f"{name}  {len(font)} bytes")
    shutil.copyfile(SOURCE / "LICENSE", OUT / "LICENSE")
    shutil.copyfile(SERIF / "LICENSE", OUT / "LICENSE-serif")
