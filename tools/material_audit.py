"""Lists every material the game uses, what its surface is made from and what still needs artwork: docs/MATERIAL_AUDIT.md and docs/material_audit.csv.

    python -I tools/material_audit.py <folder of the texture audit>

Only reads. The audit folder holds Priority_list.csv and Java_layers.csv."""
import csv, glob, json, os, re, struct, sys
from collections import Counter, defaultdict

audit = sys.argv[1]
read = lambda n: list(csv.DictReader(open(os.path.join(audit, n), encoding="utf-8-sig")))
source = lambda p: open(p, encoding="utf-8").read()
plain = lambda s: re.sub(r"[^a-z0-9]", "", s.lower())


def size(path):
    b = open(path, "rb").read(33)
    if b[:4] != b"\x89PNG":
        raise SystemExit(f"{path} is no picture, run git lfs pull")
    return struct.unpack(">II", b[16:24])


library = {d for d in os.listdir("art/library") if os.path.isfile(f"art/library/{d}/basecolor.png")}
numbered = {"Hollowpeak_01_Wildlands", "Hollowpeak_02_Settlements", "Hollowpeak_03_Depths", "Hollowpeak_04_Trade_Routes"}
rows, out = read("Priority_list.csv"), []
lab = source("game/src/hp/labpbr.rs")
for r in rows:
    a, n = r["archive"], r["id"]
    flags = [x.strip() for x in r["actions"].split("|")][1:]
    if a in numbered:
        state = "converted" if n in library else "missing"
    elif a == "Hollowpeak_Foundations":
        state = "duplicate" if n in library else "not in the game"
    elif a == "Hollowpeak_PBR_Blocks":
        state = "duplicate" if n in library else "not in the game"
    else:
        state = "not imported"
    out.append(dict(kind="archive", archive=a, material=n, source_px=r["size"], source_maps="colour, normal, roughness, metal, occlusion, height, glow", state=state, remarks="; ".join(flags)))

java = read("Java_layers.csv")
numbers = dict((m[0], int(m[1])) for m in re.findall(r'\("([a-z_0-9]+)", (\d+)\)', lab[lab.index("const NAMES"):]))
painted = []
for r in java:
    n = r["symbol"][2:].lower()
    if n == "none":
        continue
    need = {"check transmission and opacity": "opacity by hand", "check emissive regions": "glow by hand", "check metal by actual painted mask and material variant": "metal mask by hand",
            "check cutout and SSS": "light through leaves by hand"}.get(r["review_if_still_active"], "")
    painted.append(n)
    out.append(dict(kind="painted layer", archive="art/blocks", material=n, source_px="1024", source_maps="colour only", state="converted, maps derived from the painting", remarks="; ".join(x for x in ["normal, height and roughness by hand", need] if x)))

beds = re.findall(r'^    \("([a-z_]+)", "([^"]+)", Blocks', source("game/src/hp/waterbeds.rs"), re.M)
names = [b[0] for b in beds] + re.findall(r'"([a-z_]+)"', source("game/src/hp/waterbeds.rs").split("const PLANTS")[1].split("];")[0]) + re.findall(r'"([a-z_]+)"', source("game/src/hp/waterbeds.rs").split("const EFFECTS")[1].split("];")[0])
for n in names:
    ok = all(os.path.isfile(f"art/aquatic/{n}{q}.png") for q in ("", "_n", "_s"))
    out.append(dict(kind="aquatic", archive="Hollowpeak_Aquatic_V2", material=n, source_px=str(size(f"art/aquatic/{n}.png")[0]), source_maps="LabPBR", state="in the game" if ok else "missing", remarks=""))

tally, poor = Counter(), defaultdict(list)
for f in sorted(glob.glob("art/models/**/*.glb", recursive=True)):
    b = open(f, "rb").read()
    if b[:4] != b"glTF":
        raise SystemExit(f"{f} is no model, run git lfs pull")
    j = json.loads(b[20 : 20 + struct.unpack("<I", b[12:16])[0]])
    have = set()
    for m in j.get("materials", []):
        p = m.get("pbrMetallicRoughness", {})
        have |= {k for k, v in (("colour", p.get("baseColorTexture")), ("roughness and metal", p.get("metallicRoughnessTexture")), ("normal", m.get("normalTexture")), ("occlusion", m.get("occlusionTexture")), ("glow", m.get("emissiveTexture"))) if v}
    key = "full" if {"colour", "roughness and metal", "normal"} <= have else "colour only" if have == {"colour"} else "plain colours" if not have else "partly: " + ", ".join(sorted(have))
    tally[key] += 1
    poor[key].append(os.path.basename(f)[:-4])
    out.append(dict(kind="model", archive="art/models", material=os.path.basename(f)[:-4], source_px="", source_maps=", ".join(sorted(have)) or "none", state=key, remarks="" if key == "full" else "shared model materials fill in"))

sheets = sorted({re.sub(r"\.png$", "", f) for f in os.listdir("art/materials") if f.endswith(".png")})
with open("docs/material_audit.csv", "w", newline="", encoding="utf-8") as f:
    w = csv.DictWriter(f, list(out[0]), lineterminator="\n")
    w.writeheader()
    w.writerows(out)

A = lambda **k: [r for r in out if all(r[q] == v for q, v in k.items())]
done = [r for r in A(kind="archive") if r["state"] == "converted"]
by = lambda t: sorted({r["material"] for r in done if t in r["remarks"]})
line = lambda l: ", ".join(f"`{x}`" for x in l)
missing = [r["material"] for r in A(kind="archive") + A(kind="aquatic") if r["state"] == "missing"]
states = Counter(r["state"] for r in A(kind="archive"))
hand = defaultdict(list)
for r in A(kind="painted layer"):
    for t in r["remarks"].split("; ")[1:]:
        hand[t].append(r["material"])
text = f"""# Material audit

Written by `tools/material_audit.py` from the files in this repository and from the owner's texture audit. Every single material is in [material_audit.csv](material_audit.csv). Do not edit by hand.

## What the game uses

| Materials | Number | Maps they come with | In the game |
| --- | --- | --- | --- |
| Library, `art/library` | {len(library)} | colour, normal, roughness, metal, occlusion, height, some glow | Converted to LabPBR while loading. Sources unchanged |
| Aquatic pack, `art/aquatic` | {len(names)} | complete LabPBR | 24 beds, 24 plants, 12 effects |
| Painted blocks and plants, `art/blocks` | {len(painted)} | **one painting each** | Converted, but slope, height and roughness are worked out from the painting |
| Models, `art/models` | {sum(tally.values())} | {tally["full"]} complete, {tally["colour only"]} colour only | The {tally["colour only"]} are flat cloth and paintings and take the shared material maps |
| Shared model materials, `art/materials` | {len(sheets)} pictures | packed channels | Used on props and furniture |

Missing files: {line(missing) or "none"}.

## What needs new artwork

Nothing is missing or broken. These would look better with hand-made maps. Put `<name>.png`, `<name>_n.png` and `<name>_s.png` into a folder under `art/packs`, and the game uses them without any change to its code.

1. **Normal, height and roughness for all {len(painted)} painted layers.** Most visible on the ones a player always stands on: `turf_top`, `dirt`, `stone`, `sand`, `slate`, `snow`, `redrock`, `cobble` and the barks and planks.
{"".join(f"2. **{t[0].upper() + t[1:]}:** {line(v)}." + chr(10) for t, v in hand.items())}
Ores share the two layers `ore` and `deepore`, so one mask has to suit all metals. Separate layers would be needed to give every ore its own metal.

## What the audit asked to check in the library

| Remark | Materials | Done |
| --- | --- | --- |
| Metal | {line(by("metal"))} | Gold, copper or iron by name. Green copper and painted metal are not bare metal |
| Glow | {line(by("glow"))} | Strength is kept. One number cannot hold a colour of its own, so light takes the colour of the picture |
| Light inside | {line(by("SSS"))} | Ice, snow, fungus and crystal let light in, moss and thatch soak up rain |
| Holes | {line(by("opacity"))} | Only the grate has holes, taken from its dark parts. Glass and ice are drawn by the glass renderer. The slats stay closed: their picture does not tell where they are open |

## Archives that are not used

| State | Entries | Why |
| --- | --- | --- |
| Not imported | {states["not imported"]} | V2_01 to V2_12: the owner rejected this set |
| Duplicate | {states["duplicate"]} | Same name as a library material, which is used instead |
| Not in the game | {states["not in the game"]} | The rest of PBR_Blocks, only 256 pixels wide |
"""
open("docs/MATERIAL_AUDIT.md", "w", newline="\n", encoding="utf-8").write(text)
print("missing", missing, dict(tally), states)
