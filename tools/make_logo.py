#!/usr/bin/env python3
"""make_logo.py: the logo files in assets/logo from assets/logo/source.png, the
drawn logo on white with the name under it. Only the picture is used; the white
around it becomes transparent. Needs Pillow, numpy and scipy. Run it from the
repository root, then build again.

  logo.png        for light backgrounds, 1024 px wide
  logo-dark.png   for dark backgrounds: a thin white outline, as the navy frame
                  is lost on black. Shown in the window when no image is open
  icon.png        256 px square, the window's icon; also for a Linux desktop
                  entry. The icons have the outline, so they show on any taskbar
  panostitch.ico  Windows (16 to 256 px)
  panostitch.icns macOS (16 to 1024 px)
"""
import io, struct
import numpy as np
from PIL import Image
from scipy import ndimage as nd

S = 4  # worked on enlarged, for smooth edges
BOX = (130, 160, 900, 635)  # the picture in source.png, without the name
WHITE, NAVY = np.array([248.0, 250, 249]), np.array([9.0, 58, 99])
OUTLINE = 6 * S

im = Image.open("assets/logo/source.png").convert("RGB").crop(BOX)
big = np.asarray(im.resize((im.width * S, im.height * S), Image.LANCZOS)).astype(float)
light = (big - WHITE) @ (WHITE - NAVY) / ((WHITE - NAVY) @ (WHITE - NAVY)) > -0.5
# The white line between the two pictures is part of the logo, but runs out at
# the bottom: close it there, so that the background stops at it.
light[434 * S : 438 * S, 430 * S : 456 * S] = False
areas, _ = nd.label(light)
shape = nd.binary_opening(areas != areas[0, 0], iterations=S)
alpha = nd.gaussian_filter(shape.astype(float), S * 0.6)
# At the edge, the colour from a little further in: no light fringe
near = nd.distance_transform_edt(~nd.binary_erosion(shape, iterations=2 * S), return_distances=False, return_indices=True)
color = big[near[0], near[1]]

def picture(outline):
    pad = 12 * S
    c = np.pad(color, ((pad, pad), (pad, pad), (0, 0)), mode="edge")
    a = np.pad(alpha, pad)
    if outline:
        ring = nd.distance_transform_edt(~np.pad(shape, pad)) <= OUTLINE
        c = c * a[..., None] + 255 * (1 - a[..., None])
        a = np.maximum(a, nd.gaussian_filter(ring.astype(float), S * 0.6))
    out = Image.fromarray(np.dstack([c, a * 255]).round().clip(0, 255).astype("uint8"), "RGBA")
    return out.crop(out.getchannel("A").point(lambda v: 255 * (v > 8)).getbbox())

def wide(p, w):
    return p.resize((w, round(w * p.height / p.width)), Image.LANCZOS)

plain, dark = picture(False), picture(True)

def icon(n):
    p = wide(dark, n)
    out = Image.new("RGBA", (n, n), (255, 255, 255, 0))
    out.paste(p, (0, (n - p.height) // 2))
    return out

out = "assets/logo/"
wide(plain, 1024).save(out + "logo.png", optimize=True)
wide(dark, 1024).save(out + "logo-dark.png", optimize=True)
icon(256).save(out + "icon.png", optimize=True)
sizes = (256, 128, 64, 48, 32, 24, 16)
icon(256).save(out + "panostitch.ico", sizes=[(n, n) for n in sizes], append_images=[icon(n) for n in sizes[1:]])
# icns: a list of PNGs, each with its four-letter type
body = b""
for kind, n in ((b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512)):
    b = io.BytesIO()
    icon(n).save(b, "PNG", optimize=True)
    body += kind + struct.pack(">I", len(b.getvalue()) + 8) + b.getvalue()
open(out + "panostitch.icns", "wb").write(b"icns" + struct.pack(">I", len(body) + 8) + body)
