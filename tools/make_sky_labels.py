#!/usr/bin/env python3
"""Build assets/stars/labels.tsv, the names shown on the sky grid.

Sources:
- bright stars (to magnitude 3.5) with their names: KStars' namedstars.dat
  and starnames.dat (GPL-2.0-or-later), moved by proper motion to 2025.0;
- the Messier objects, and other nebulae and clusters with a common name
  brighter than magnitude 7: OpenNGC as shipped with KStars (OpenNGC.kscat,
  by Mattia Verga, CC-BY-SA-4.0).

One line per object, tab separated: kind (s = star, d = deep sky), name,
right ascension (degrees), declination (degrees), magnitude, size (arc
minutes, 0 for stars), catalogue name (α Persei, M31, NGC 869).

    python3 tools/make_sky_labels.py /usr/share/kstars assets/stars/labels.tsv
"""
import math
import os
import sqlite3
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(__file__))
from make_star_catalog import read_kstars  # noqa: E402

EPOCH = 2025.0
STAR_MAG = 3.5
DSO_MAG = 7.0


def star_names(path):
    b = open(path, "rb").read()
    o = 124
    nfields = struct.unpack_from("<H", b, o + 3)[0]
    o += 5 + 16 * nfields
    ntrixels = struct.unpack_from("<I", b, o)[0]
    o += 4
    names = []
    for k in range(ntrixels):
        _, off, cnt = struct.unpack_from("<III", b, o + 12 * k)
        for r in range(cnt):
            rec = b[off + 40 * r: off + 40 * r + 40]
            bayer = rec[:8].split(b"\0")[0].decode("latin1").strip()
            long = rec[8:].split(b"\0")[0].decode("latin1").strip()
            names.append((long, bayer))
    return names


GREEK = dict(alp="α", bet="β", gam="γ", del_="δ", eps="ε", zet="ζ", eta="η", the="θ", iot="ι", kap="κ", lam="λ", mu="μ", nu="ν", xi="ξ",
             omi="ο", pi="π", rho="ρ", sig="σ", tau="τ", ups="υ", phi="φ", chi="χ", psi="ψ", ome="ω")
GREEK["del"] = GREEK.pop("del_")
SUPER = str.maketrans("0123456789", "⁰¹²³⁴⁵⁶⁷⁸⁹")
GENITIVE = dict(
    And="Andromedae", Ant="Antliae", Aps="Apodis", Aqr="Aquarii", Aql="Aquilae", Ara="Arae", Ari="Arietis", Aur="Aurigae",
    Boo="Boötis", Cae="Caeli", Cam="Camelopardalis", Cnc="Cancri", CVn="Canum Venaticorum", CMa="Canis Majoris",
    CMi="Canis Minoris", Cap="Capricorni", Car="Carinae", Cas="Cassiopeiae", Cen="Centauri", Cep="Cephei", Cet="Ceti",
    Cha="Chamaeleontis", Cir="Circini", Col="Columbae", Com="Comae Berenices", CrA="Coronae Australis",
    CrB="Coronae Borealis", Crv="Corvi", Crt="Crateris", Cru="Crucis", Cyg="Cygni", Del="Delphini", Dor="Doradus",
    Dra="Draconis", Equ="Equulei", Eri="Eridani", For="Fornacis", Gem="Geminorum", Gru="Gruis", Her="Herculis",
    Hor="Horologii", Hya="Hydrae", Hyi="Hydri", Ind="Indi", Lac="Lacertae", Leo="Leonis", LMi="Leonis Minoris",
    Lep="Leporis", Lib="Librae", Lup="Lupi", Lyn="Lyncis", Lyr="Lyrae", Men="Mensae", Mic="Microscopii",
    Mon="Monocerotis", Mus="Muscae", Nor="Normae", Oct="Octantis", Oph="Ophiuchi", Ori="Orionis", Pav="Pavonis",
    Peg="Pegasi", Per="Persei", Phe="Phoenicis", Pic="Pictoris", Psc="Piscium", PsA="Piscis Austrini", Pup="Puppis",
    Pyx="Pyxidis", Ret="Reticuli", Sge="Sagittae", Sgr="Sagittarii", Sco="Scorpii", Scl="Sculptoris", Sct="Scuti",
    Ser="Serpentis", Sex="Sextantis", Tau="Tauri", Tel="Telescopii", Tri="Trianguli", TrA="Trianguli Australis",
    Tuc="Tucanae", UMa="Ursae Majoris", UMi="Ursae Minoris", Vel="Velorum", Vir="Virginis", Vol="Volantis", Vul="Vulpeculae",
)


def designation(bayer):
    """KStars' "alp Per" / "phi1Cet" / "58 Per" -> "α Persei" / "φ¹ Ceti" / "58 Persei"."""
    m = re.fullmatch(r"([a-z]{2,3}|\d+)\s*(\d?)\s*([A-Z][A-Za-z]{2})", bayer.strip())
    if not m or m.group(3) not in GENITIVE:
        return bayer.strip()
    head = GREEK.get(m.group(1), m.group(1))
    return f"{head}{m.group(2).translate(SUPER)} {GENITIVE[m.group(3)]}"


def common_name(long_name):
    # "Andromeda Galaxy, PGC 2557, UGC 454, NGC 224" -> "Andromeda Galaxy"
    for part in (long_name or "").split(","):
        p = part.strip()
        if p and not any(p.startswith(c + " ") for c in ("PGC", "UGC", "NGC", "IC", "MCG", "ESO", "CGCG", "Cr", "Mel", "LBN", "Sh2-")):
            return p
    return ""


def main():
    src, out = sys.argv[1], sys.argv[2]
    rows = []
    stars = read_kstars(os.path.join(src, "namedstars.dat"))
    names = star_names(os.path.join(src, "starnames.dat"))
    assert len(stars) == len(names)
    years = EPOCH - 2000.0
    for (ra, de, pmra, pmde, mag), (long, bayer) in zip(stars, names):
        cat = designation(bayer) if bayer else ""
        if mag > STAR_MAG or not (long or cat):
            continue
        c = max(math.cos(math.radians(de)), 1e-6)
        rows.append(("s", long or cat, (ra + pmra * years / 3.6e6 / c) % 360.0, de + pmde * years / 3.6e6, mag, 0.0, cat or long))
    db = sqlite3.connect("file:" + os.path.join(src, "OpenNGC.kscat") + "?mode=ro", uri=True)
    seen = set()
    for name, long_name, ra, de, mag, size in db.execute("select name, long_name, ra, dec, magnitude, major_axis from cat where type not in (0, 1, 255)"):  # not stars, not unknown
        common = common_name(long_name)
        messier = name.startswith("M ")
        if not messier and not (common and mag is not None and mag <= DSO_MAG):
            continue
        label = f"{name.replace(' ', '')} {common}".strip() if messier else (common or name)
        key = (round(ra, 2), round(de, 2))
        if key in seen:
            continue
        seen.add(key)
        rows.append(("d", label, ra, de, mag if mag is not None else 99.0, size or 0.0, name.replace("M ", "M", 1) if messier else name))
    rows.sort(key=lambda r: (r[0], r[4]))
    with open(out, "w", encoding="utf-8") as f:
        for kind, name, ra, de, mag, size, cat in rows:
            f.write(f"{kind}\t{name}\t{ra:.4f}\t{de:.4f}\t{mag:.2f}\t{size:.1f}\t{cat}\n")
    print(f"{sum(r[0] == 's' for r in rows)} stars, {sum(r[0] == 'd' for r in rows)} deep-sky objects written to {out}")


if __name__ == "__main__":
    main()
