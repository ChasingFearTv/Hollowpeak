"""Makes the pictures of art/aquatic from the masters of the pack Hollowpeak_Aquatic_V2, which are only read.

    python tools/aquatic.py <folder of the pack>

Colour keeps its 1024 pixels. Slopes are averaged as directions and made one long again, the rest is averaged as it is:
none of these materials is a metal, so no number in the second channel of _s has to be kept apart. The water's own
pictures are drawn large and soft and need 512.
"""
import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image


def halve(a):
    return (a[0::2, 0::2] + a[1::2, 0::2] + a[0::2, 1::2] + a[1::2, 1::2]) / 4


def save(a, to):
    Image.fromarray(np.clip(a + 0.5, 0, 255).astype(np.uint8), "RGBA").save(to, optimize=True)


def one(src, e, out):
    name = e["id"]
    c, n, s = (np.asarray(Image.open(src / e[k]).convert("RGBA")).astype(np.float64) for k in ("albedo", "normal_depth", "specular"))
    if any(x.shape != (1024, 1024, 4) for x in (c, n, s)):
        raise SystemExit(f"{name}: expected 1024 x 1024")
    if ((s[..., 1] >= 230)).any():
        raise SystemExit(f"{name}: has metals, which must not be averaged")
    if e["habitat"] == "water":
        # colour in light and weighted by opacity, or the edge of a clear place turns dark
        w = c[..., 3:] / 255
        k = halve(w)
        rgb = halve((c[..., :3] / 255) ** 2.2 * w) / np.maximum(k, 1e-6)
        c = np.concatenate([rgb ** (1 / 2.2) * 255, k * 255], 2)
    xy = n[..., :2] / 127.5 - 1
    v = halve(np.concatenate([xy, np.sqrt(np.maximum(1 - (xy**2).sum(2, keepdims=True), 0))], 2))
    v /= np.maximum(np.linalg.norm(v, axis=2, keepdims=True), 1e-6)
    save(c, out / f"{name}.png")
    save(np.concatenate([(v[..., :2] + 1) * 127.5, halve(n[..., 2:])], 2), out / f"{name}_n.png")
    save(halve(s), out / f"{name}_s.png")


def main():
    src = Path(sys.argv[1])
    out = Path(__file__).resolve().parent.parent / "art" / "aquatic"
    out.mkdir(parents=True, exist_ok=True)
    todo = json.loads((src / "manifest.json").read_text(encoding="utf-8"))
    with ThreadPoolExecutor(8) as pool:
        list(pool.map(lambda e: one(src, e, out), todo))
    print(len(todo), "materials,", sum(f.stat().st_size for f in out.glob("*.png")) // 1000000, "MB")


main()
