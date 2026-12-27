# Test pictures of real size for measuring page changes: posters like the saved covers, 4K wide pictures, 640 px previews.
# Usage: python bench-pics.py <new folder> [longer side of a preview, 640 when left out]
import random, sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

out = Path(sys.argv[1])
side = int(sys.argv[2]) if len(sys.argv) > 2 else 640
out.mkdir(parents=True, exist_ok=True)
random.seed(7)

def picture(w, h):
    # soft colour fields, a few shapes and fine grain, so the JPEG is about as big and as slow to decode as a real one
    base = Image.frombytes("RGB", (8, 8), random.randbytes(192)).resize((w, h), Image.BICUBIC)
    d = ImageDraw.Draw(base)
    for _ in range(60):
        x, y, r = random.randrange(w), random.randrange(h), random.randrange(w // 40, w // 6)
        d.ellipse((x - r, y - r, x + r, y + r), outline=tuple(random.randbytes(3)), width=max(1, w // 300))
    grain = Image.effect_noise((w, h), 22).convert("RGB")
    return Image.blend(base, grain, 0.16)

for i in range(24):
    w, h = (1000, 1500) if i % 3 else (1500, 2250)
    picture(w, h).save(out / f"p{i:02}.jpg", quality=92)
    short = side * 9 // 16 if i % 8 == 7 else side * 3 // 4 # photos, some of them upright, and a few of a video
    picture(*((short, side) if i % 3 == 1 else (side, short))).save(out / f"t{i:02}.jpg", quality=72)
for i in range(6):
    picture(3840, 2160).save(out / f"w{i:02}.jpg", quality=90)
sizes = sorted(p.stat().st_size for p in out.glob("*.jpg"))
print(len(sizes), "pictures,", sum(sizes) // 1_000_000, "MB, biggest", sizes[-1] // 1000, "KB")
