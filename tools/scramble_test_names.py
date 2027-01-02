#!/usr/bin/env python3
"""Make a scrambled copy of a folder of astro frames, to test how PanoStitch
recognises filters and frame types when names (and headers) are wrong.

The source folder is never changed: the copy goes to a new folder. Files are
hard-linked when only their names change (no extra disk space), and copied
when their headers are edited. truth.csv in the copy maps each new name to the
original file.

Usage:
  scramble_test_names.py SOURCE DEST [--mode MODE] [--strip-filter] [--strip-type] [--seed N]

Modes (what happens to the names):
  random   every file becomes frame_0001.fits … in shuffled order: no filter
           or frame type left in the names
  swap     the filter in each name is replaced by a wrong one
           (Ha → OIII, OIII → SII, SII → Ha, L → R, R → G, G → B, B → L)
  garble   the filter is written in odd ways (h-alpha, O_3, s2, LUM, Red_)
           and the frame-type words are dropped or lowercased
  mixed    each file gets one of the above at random (default)

Header options (FITS only; the files are then copied, not linked):
  --strip-filter   remove the FILTER keyword: the name is all that is left
  --strip-type     remove the IMAGETYP keyword: darks / flats must be told
                   apart by name (or not at all)

Examples:
  scramble_test_names.py ~/Stažené/ngc6979 /tmp/ngc_test --mode swap
      names lie, headers tell the truth: PanoStitch should still be right
  scramble_test_names.py ~/Stažené/ngc6979 /tmp/ngc_test --mode random --strip-filter
      nothing says the filter: every light should be flagged "without a filter"
  scramble_test_names.py ~/Stažené/ngc6979 /tmp/ngc_test --mode swap --strip-filter
      only wrong names are left: the filters come out wrong (as they must)
"""
import argparse, csv, os, random, re, shutil, sys

FILTERS = {  # token in names → canonical
    "ha": "Ha", "halpha": "Ha", "oiii": "OIII", "o3": "OIII", "sii": "SII", "s2": "SII",
    "l": "L", "lum": "L", "luminance": "L", "r": "R", "red": "R", "g": "G", "green": "G", "b": "B", "blue": "B",
}
SWAP = {"Ha": "OIII", "OIII": "SII", "SII": "Ha", "L": "R", "R": "G", "G": "B", "B": "L"}
GARBLE = {"Ha": ["h-alpha", "HALPHA", "ha"], "OIII": ["O_3", "o3", "oiii"], "SII": ["s2", "S_2", "sii"],
          "L": ["LUM", "lum"], "R": ["Red_", "RED"], "G": ["Green", "grn"], "B": ["Blue", "BLU"]}
EXTS = (".fits", ".fit", ".fts", ".xisf", ".tif", ".tiff", ".cr2", ".cr3", ".nef", ".arw", ".dng", ".raf", ".orf", ".rw2")


def tokens(stem):
    return re.split(r"([^A-Za-z0-9]+)", stem)  # keeps the separators


def filter_in(stem):
    for t in tokens(stem):
        if len(t) >= 2 and t.lower() in FILTERS:
            return t, FILTERS[t.lower()]
    m = re.search(r"FILTER-([A-Za-z0-9]+)", stem)
    if m and m.group(1).lower() in FILTERS:
        return m.group(1), FILTERS[m.group(1).lower()]
    return None, None


def swap_name(stem, rng):
    tok, f = filter_in(stem)
    if not f:
        return stem
    return stem.replace(tok, SWAP[f], 1)


def garble_name(stem, rng):
    tok, f = filter_in(stem)
    s = stem
    if f:
        s = s.replace(tok, rng.choice(GARBLE[f]), 1)
    # Frame-type words: dropped or lowercased.
    for w in ("masterDark", "masterFlat", "masterBias", "Dark", "Flat", "Bias", "LIGHT", "Light"):
        if w in s:
            s = s.replace(w, rng.choice(["", w.lower(), "img"]), 1)
    return s.strip("_- ") or "frame"


def strip_cards(data, keys):
    """FITS header cards whose keyword is in `keys` become COMMENT cards (same length)."""
    out = bytearray(data)
    pos = 0
    while pos + 80 <= len(out):
        card = bytes(out[pos:pos + 80])
        key = card[:8].decode("ascii", "replace").strip()
        if key == "END":
            break
        if key in keys:
            note = f"COMMENT   {key} removed for testing".ljust(80)
            out[pos:pos + 80] = note.encode("ascii")
        pos += 80
    return bytes(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("source")
    ap.add_argument("dest")
    ap.add_argument("--mode", choices=["random", "swap", "garble", "mixed"], default="mixed")
    ap.add_argument("--strip-filter", action="store_true")
    ap.add_argument("--strip-type", action="store_true")
    ap.add_argument("--seed", type=int, default=1)
    a = ap.parse_args()
    src, dst = os.path.abspath(os.path.expanduser(a.source)), os.path.abspath(os.path.expanduser(a.dest))
    if not os.path.isdir(src):
        sys.exit(f"{src} is not a folder")
    if dst == src or dst.startswith(src + os.sep):
        sys.exit("DEST must not be inside SOURCE (the source is never changed)")
    if os.path.exists(dst) and os.listdir(dst):
        sys.exit(f"{dst} exists and is not empty")
    os.makedirs(dst, exist_ok=True)
    rng = random.Random(a.seed)
    files = []
    for root, _, names in os.walk(src):
        for n in sorted(names):
            if n.lower().endswith(EXTS):
                files.append(os.path.join(root, n))
    order = list(range(len(files)))
    rng.shuffle(order)
    strip = {k for k, on in (("FILTER", a.strip_filter), ("IMAGETYP", a.strip_type)) if on}
    rows, used = [], set()
    for k, i in enumerate(order):
        p = files[i]
        stem, ext = os.path.splitext(os.path.basename(p))
        mode = a.mode if a.mode != "mixed" else rng.choice(["random", "swap", "garble"])
        if mode == "random":
            new = f"frame_{k + 1:04d}"
        elif mode == "swap":
            new = swap_name(stem, rng)
        else:
            new = garble_name(stem, rng)
        name = new + ext
        n = 2
        while name.lower() in used:  # all in one folder: names must stay unique
            name = f"{new}_{n}{ext}"
            n += 1
        used.add(name.lower())
        out = os.path.join(dst, name)
        fits = ext.lower() in (".fits", ".fit", ".fts")
        if strip and fits:
            with open(p, "rb") as f:
                data = f.read()
            with open(out, "wb") as f:
                f.write(strip_cards(data, strip))
            how = "copied, " + "+".join(sorted(strip)) + " removed"
        else:
            try:
                os.link(p, out)
                how = "linked"
            except OSError:
                shutil.copy2(p, out)
                how = "copied"
        rows.append((name, os.path.relpath(p, src), mode, how))
    with open(os.path.join(dst, "truth.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["new name", "original", "name change", "file"])
        w.writerows(sorted(rows))
    print(f"{len(rows)} files → {dst} (all in one folder); truth.csv lists the originals.")


if __name__ == "__main__":
    main()
