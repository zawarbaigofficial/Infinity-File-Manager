#!/usr/bin/env python3
"""Copy the devicon logos Infinity File Manager uses into rs/icon_section/icons/ and write src/icon_data.rs.

    git clone --depth 1 --filter=blob:none --sparse https://github.com/devicons/devicon.git /tmp/devicon
    git -C /tmp/devicon sparse-checkout set icons
    python3 -I tools/devicon-sync.py /tmp/devicon

Which logos: every name src/iconic.rs maps a file or folder to. To add one, add it to a match
in iconic.rs and run this again; `cargo test` fails while a mapped name isn't bundled.

For each logo it takes devicon's full-colour SVG (original, else plain, else line). If that
logo is mostly too dark to read on Infinity File Manager's glass (#1e1e2e), it also takes the
single-colour variant, which it draws lit in the brand colour at list sizes.
"""
import json
import os
import re
import subprocess
import sys

import cairo
import gi

gi.require_version("Rsvg", "2.0")
from gi.repository import Rsvg

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(RS, "icon_section", "icons")
GLASS = (0x1E / 255, 0x1E / 255, 0x2E / 255)
KEEP_COLOUR = {"cmake", "composer", "delphi", "erlang", "gimp", "jenkins", "keras", "maven", "pnpm", "racket",
               "redhat", "redis", "ruby", "starship"}

def lum(r, g, b):
    f = lambda c: c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)

def contrast(a, b):
    hi, lo = max(a, b), min(a, b)
    return (hi + 0.05) / (lo + 0.05)

def render(path, px=64):
    h = Rsvg.Handle.new_from_file(path)
    s = cairo.ImageSurface(cairo.FORMAT_ARGB32, px, px)
    cr = cairo.Context(s)
    vp = Rsvg.Rectangle()
    vp.x, vp.y, vp.width, vp.height = 0, 0, px, px
    h.render_document(cr, vp)
    s.flush()
    return s

def dim_share(path):
    """the share of the logo's ink that reads poorly on the glass (contrast < 3)"""
    s = render(path)
    buf, stride = bytes(s.get_data()), s.get_stride()
    glass = lum(*GLASS)
    ink = dim = 0.0
    for y in range(s.get_height()):
        for x in range(s.get_width()):
            b, g, r, a = buf[y * stride + 4 * x : y * stride + 4 * x + 4]
            if a < 8:
                continue
            al = a / 255
            c = (r / 255 / al, g / 255 / al, b / 255 / al)
            ink += al
            if contrast(lum(*c), glass) < 3.0:
                dim += al
    return dim / ink if ink else 1.0

BAD = re.compile(rb"<script|<image|<foreignObject|(?:xlink:)?href=[\"'](?!#)|@import|url\((?!#)", re.I)

def clean(path):
    data = open(path, "rb").read()
    if BAD.search(data):
        raise ValueError(f"{path}: has scripts, images or outside references")
    data = re.sub(rb"<!--.*?-->", b"", data, flags=re.S)
    data = re.sub(rb"<\?xml[^>]*\?>", b"", data)
    data = re.sub(rb"<!DOCTYPE[^>]*>", b"", data)
    data = re.sub(rb">\s+<", b"><", data.strip())
    return data

def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    repo = sys.argv[1]
    meta = {d["name"]: d for d in json.load(open(os.path.join(repo, "devicon.json")))}
    src = open(os.path.join(RS, "src", "iconic.rs")).read()
    names = sorted(set(re.findall(r'(?:=>|,)\s*"([a-z0-9-]+)"\s*[,)]', src)))
    try:
        commit = subprocess.run(["git", "-C", repo, "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
    except OSError:
        commit = ""

    os.makedirs(OUT, exist_ok=True)
    for f in os.listdir(OUT):
        if f.endswith(".svg"):
            os.remove(os.path.join(OUT, f))
    rows, skipped = [], []
    for n in names:
        d = meta.get(n)
        if not d:
            skipped.append(f"{n} (not in devicon)")
            continue
        vers = d["versions"]["svg"]
        full = next((v for v in ("original", "plain", "line") if v in vers), None)
        fp = os.path.join(repo, "icons", n, f"{n}-{full}.svg") if full else None
        if not fp or not os.path.exists(fp):
            skipped.append(f"{n} (no svg)")
            continue
        try:
            svg = clean(fp)
        except ValueError as e:
            skipped.append(str(e))
            continue
        open(os.path.join(OUT, f"{n}.svg"), "wb").write(svg)
        mono = None
        share = dim_share(fp)
        if share > 0.40 and n not in KEEP_COLOUR:
            for v in ("plain", full):
                mp = os.path.join(repo, "icons", n, f"{n}-{v}.svg")
                if v in vers and os.path.exists(mp):
                    open(os.path.join(OUT, f"{n}-mono.svg"), "wb").write(clean(mp))
                    mono = v
                    break
        brand = int(d.get("color", "#9399b2").lstrip("#")[:6], 16)
        rows.append((n, mono is not None, brand))
        print(f"{n:22} {full:8} dim {share:4.0%}  {'mono ← ' + mono if mono else ''}")

    lic = os.path.join(repo, "LICENSE")
    if os.path.exists(lic):
        open(os.path.join(OUT, "LICENSE"), "w").write(open(lic).read())

    with open(os.path.join(RS, "src", "icon_data.rs"), "w") as f:
        f.write(f"// Written by tools/devicon-sync.py from devicon {commit}: run that, don't edit this.\n")
        f.write("// The logos are devicon's (MIT, see icon_section/icons/LICENSE).\n\n")
        f.write("use super::Logo;\nuse crate::theme::Col;\n\n")
        f.write("pub static LOGOS: &[Logo] = &[\n")
        for n, mono, brand in rows:
            m = f'Some(include_bytes!("../icon_section/icons/{n}-mono.svg"))' if mono else "None"
            f.write(f'    Logo {{ name: "{n}", svg: include_bytes!("../icon_section/icons/{n}.svg"), mono: {m}, brand: Col(0x{brand:06x}) }},\n')
        f.write("];\n")
    total = sum(os.path.getsize(os.path.join(OUT, x)) for x in os.listdir(OUT) if x.endswith(".svg"))
    print(f"\n{len(rows)} logos, {total // 1024} KB of SVG → {OUT}")
    for s in skipped:
        print("skipped:", s)

if __name__ == "__main__":
    main()
