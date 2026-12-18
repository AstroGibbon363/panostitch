#!/usr/bin/env python3
"""Build assets/stars/constellations.tsv: the constellations drawn on the sky grid.

Source: KStars' data files (GPL-2.0-or-later):
- clines.dat: the figures, as Henry Draper numbers of their stars; positions
  from namedstars.dat / unnamedstars.dat (J2000, proper motion to 2025.0, as
  the star catalogue);
- cnames.dat: the names and where to write them;
- cbounds.dat: the IAU borders (J2000).

One line per item, tab separated:
- l  RA1 Dec1 RA2 Dec2        a line of a figure (degrees)
- n  ABBR Name RA Dec          a constellation's name and its place
- b  ABBR RA Dec RA Dec …      a border as a closed polyline (degrees)

    python3 tools/make_constellations.py /usr/share/kstars assets/stars/constellations.tsv
"""
import math
import os
import struct
import sys

EPOCH = 2025.0


def read_hd(path):
    """HD number → (ra, dec) in degrees, moved by proper motion to EPOCH."""
    b = open(path, "rb").read()
    o = 124  # text preamble
    nfields = struct.unpack_from("<H", b, o + 3)[0]
    o += 5 + 16 * nfields
    ntrixels = struct.unpack_from("<I", b, o)[0]
    o += 4
    out = {}
    years = EPOCH - 2000.0
    for k in range(ntrixels):
        _, off, cnt = struct.unpack_from("<III", b, o + 12 * k)
        for r in range(cnt):
            ra, de, pmra, pmde, _par, hd, _mag, _bv = struct.unpack_from("<iiiiiihh", b, off + 32 * r)
            if hd <= 0:
                continue
            ra, de = ra / 1e6 * 15.0, de / 1e5
            c = max(math.cos(math.radians(de)), 1e-6)
            out[hd] = ((ra + pmra / 10.0 * years / 3.6e6 / c) % 360.0, de + pmde / 10.0 * years / 3.6e6)
    return out


def western(path):
    """The lines of the "C Western" part of a file that has several sky cultures."""
    on = True  # files without "C" lines are all one culture
    for line in open(path, encoding="utf-8"):
        if line.startswith("C "):
            on = line[2:].strip() == "Western"
            continue
        if on:
            yield line


def main():
    src, dst = sys.argv[1], sys.argv[2]
    hd = {}
    for f in ("unnamedstars.dat", "namedstars.dat"):
        hd.update(read_hd(os.path.join(src, f)))
    rows = []
    # Figures: "M n" starts a stroke at star n, "D n" draws to star n.
    missing = 0
    prev = None
    for line in western(os.path.join(src, "clines.dat")):
        t = line.split()
        if len(t) != 2 or t[0] not in ("M", "D"):
            continue
        p = hd.get(int(t[1]))
        if p is None:
            missing += 1
            prev = None
            continue
        if t[0] == "D" and prev is not None:
            rows.append("l\t%.4f\t%.4f\t%.4f\t%.4f" % (prev[0], prev[1], p[0], p[1]))
        prev = p
    # Names: "HHMMSS±DDMMSSAbb NAME".
    names = {}
    for line in western(os.path.join(src, "cnames.dat")):
        line = line.rstrip("\n")
        if len(line) < 17 or not line[:6].isdigit():
            continue
        ra = (int(line[0:2]) + int(line[2:4]) / 60 + int(line[4:6]) / 3600) * 15.0
        sign = -1.0 if line[6] == "-" else 1.0
        de = sign * (int(line[7:9]) + int(line[9:11]) / 60 + int(line[11:13]) / 3600)
        abbr = line[13:16]
        name = " ".join(w.capitalize() for w in line[17:].split())
        names[name.upper().replace(" ", "")] = abbr
        rows.append("n\t%s\t%s\t%.4f\t%.4f" % (abbr, name, ra, de))
    # Borders: ":Name" then "RA(hours) Dec flag" lines.
    cur, pts = None, []

    def flush():
        if cur and len(pts) > 2:
            abbr = names.get(cur.upper().replace(" ", ""), cur[:3])
            rows.append("b\t%s\t" % abbr + "\t".join("%.3f\t%.3f" % q for q in pts))

    for line in open(os.path.join(src, "cbounds.dat"), encoding="utf-8"):
        line = line.strip()
        if line.startswith(":"):
            flush()
            cur, pts = line[1:].strip(), []
        elif line and cur:
            t = line.split()
            if len(t) >= 2:
                pts.append(((float(t[0]) * 15.0) % 360.0, float(t[1])))
    flush()
    with open(dst, "w", encoding="utf-8") as f:
        f.write("# Constellation figures, names and borders from KStars (GPL-2.0-or-later); see tools/make_constellations.py\n")
        f.write("\n".join(rows) + "\n")
    kinds = [r[0] for r in rows]
    print(f"{kinds.count('l')} lines ({missing} stars not found), {kinds.count('n')} names, {kinds.count('b')} borders → {dst}")


if __name__ == "__main__":
    main()
