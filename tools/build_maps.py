"""Prépare les fonds de carte embarqués (assets/maps) à partir des sources libres.

Usage : python tools/build_maps.py <dossier des sources téléchargées>
Sources :
  - Natural Earth 50m / 10m (domaine public) : pays, lacs, fleuves, villes (noms français).
  - france-geojson (IGN Admin Express / INSEE, Licence Ouverte Etalab) : régions, départements,
    régions d'avant 2015.
Chaque contour est simplifié (Douglas-Peucker) et ses coordonnées sont stockées en entiers.
"""
import json, os, sys

SRC = sys.argv[1] if len(sys.argv) > 1 else "."
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "maps")


def load(name):
    with open(os.path.join(SRC, name), encoding="utf-8") as f:
        return json.load(f)


def dp(pts, tol):
    if len(pts) < 3:
        return pts
    keep = [False] * len(pts)
    keep[0] = keep[-1] = True
    stack = [(0, len(pts) - 1)]
    while stack:
        a, b = stack.pop()
        ax, ay = pts[a]
        bx, by = pts[b]
        dx, dy = bx - ax, by - ay
        n2 = dx * dx + dy * dy
        best, bi = -1.0, -1
        for i in range(a + 1, b):
            px, py = pts[i]
            if n2 == 0:
                d = (px - ax) ** 2 + (py - ay) ** 2
            else:
                t = max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / n2))
                d = (px - ax - t * dx) ** 2 + (py - ay - t * dy) ** 2
            if d > best:
                best, bi = d, i
        if best > tol * tol:
            keep[bi] = True
            stack += [(a, bi), (bi, b)]
    return [p for p, k in zip(pts, keep) if k]


def rings_of(geom):
    t = geom["type"]
    if t == "Polygon":
        return geom["coordinates"]
    if t == "MultiPolygon":
        return [r for poly in geom["coordinates"] for r in poly]
    if t == "LineString":
        return [geom["coordinates"]]
    if t == "MultiLineString":
        return geom["coordinates"]
    return []


def encode(rings, tol, scale, closed=True, min_pts=4):
    out = []
    for r in rings:
        s = dp([(p[0], p[1]) for p in r], tol)
        if len(s) < (min_pts if closed else 2):
            continue
        flat = []
        for x, y in s:
            flat += [round(x * scale), round(y * scale)]
        out.append(flat)
    return out


def layer(name, feats, tol, scale, closed=True):
    items = [f for f in feats if f.get("p")]
    data = {"scale": scale, "items": items}
    path = os.path.join(OUT, name)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, separators=(",", ":"))
    print(name, len(items), os.path.getsize(path) // 1024, "Ko")


def main():
    os.makedirs(OUT, exist_ok=True)
    # Pays
    feats = []
    for f in load("ne_50m_admin_0_countries.geojson")["features"]:
        p = f["properties"]
        code = p["ISO_A3"] if p["ISO_A3"] != "-99" else p["ADM0_A3"]
        feats.append({"c": code, "n": p.get("NAME_FR") or p["NAME"], "p": encode(rings_of(f["geometry"]), 0.04, 100)})
    layer("monde.json", feats, 0, 100)
    # Lacs et fleuves
    feats = [{"c": "", "n": f["properties"].get("name_fr") or f["properties"].get("name") or "", "p": encode(rings_of(f["geometry"]), 0.04, 100)} for f in load("ne_50m_lakes.geojson")["features"]]
    layer("lacs.json", feats, 0, 100)
    feats = [{"c": "", "n": f["properties"].get("name_fr") or f["properties"].get("name") or "", "p": encode(rings_of(f["geometry"]), 0.04, 100, closed=False)} for f in load("ne_50m_rivers_lake_centerlines.geojson")["features"]]
    layer("fleuves.json", feats, 0, 100)
    # France
    for src, dst in [("fr_regions.geojson", "france-regions.json"), ("fr_departements.geojson", "france-departements.json"), ("fr_regions_1960.geojson", "france-regions-1960.json")]:
        feats = [{"c": f["properties"]["code"], "n": f["properties"]["nom"], "p": encode(rings_of(f["geometry"]), 0.004, 1000)} for f in load(src)["features"]]
        layer(dst, feats, 0, 1000)
    # Villes : nom français, nom local, pays, rang (plus petit = plus important), lat, lon.
    rows = []
    for f in load("ne_10m_populated_places.geojson")["features"]:
        p = f["properties"]
        fr = (p.get("NAME_FR") or p["NAME"]).replace("\t", " ")
        rows.append("\t".join([fr, p["NAME"], p.get("ADM0_A3") or "", str(p.get("SCALERANK", 10)), f"{p['LATITUDE']:.4f}", f"{p['LONGITUDE']:.4f}"]))
    with open(os.path.join(OUT, "villes.tsv"), "w", encoding="utf-8") as f:
        f.write("\n".join(rows))
    print("villes.tsv", len(rows))


if __name__ == "__main__":
    main()
