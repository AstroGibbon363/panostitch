#!/usr/bin/env python3
"""make_logo.py SOURCE.png: the logo files in assets/logo from the drawn logo
(a round badge on black). Outside the ring becomes transparent, and the badge is
brought to an exact circle. Needs Pillow and numpy. To change the logo or make
files of a new one, run it from the repository root and build again.

  logo.png        512 px, shown in the window when no image is open
  icon.png        256 px, the window's icon; also for a Linux desktop entry
  panostitch.ico  Windows (16 to 256 px)
  panostitch.icns macOS (16 to 1024 px)
"""
import io, struct, sys
import numpy as np
from PIL import Image, ImageDraw

src = Image.open(sys.argv[1]).convert("RGB")
a = np.asarray(src).astype(int)
lit = a.min(axis=2) > 150  # the cream ring is the outermost light thing
ys, xs = np.where(lit)
x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
print("badge", x0, y0, x1, y1)
big = src.crop((x0, y0, x1, y1)).resize((2048, 2048), Image.LANCZOS)
mask = Image.new("L", (4096, 4096), 0)
ImageDraw.Draw(mask).ellipse((10, 10, 4085, 4085), fill=255)
big.putalpha(mask.resize((2048, 2048), Image.LANCZOS))

def at(n):
    return big.resize((n, n), Image.LANCZOS)

out = "assets/logo/"
at(512).save(out + "logo.png", optimize=True)
at(256).save(out + "icon.png", optimize=True)
at(256).save(out + "panostitch.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
# icns: a list of PNGs, each with its four-letter type
body = b""
for kind, n in ((b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512)):
    b = io.BytesIO()
    at(n).save(b, "PNG", optimize=True)
    body += kind + struct.pack(">I", len(b.getvalue()) + 8) + b.getvalue()
open(out + "panostitch.icns", "wb").write(b"icns" + struct.pack(">I", len(body) + 8) + body)
