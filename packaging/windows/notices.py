# Collecte hors ligne des mentions et des données redistribuées avec la version Windows.
from pathlib import Path
import json
import subprocess
import sys
import zipfile

root = Path(__file__).resolve().parents[2]
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--format-version", "1", "--locked", "--offline",
    "--filter-platform", "x86_64-pc-windows-msvc",
], cwd=root))
with zipfile.ZipFile(sys.argv[1], "w", compression=zipfile.ZIP_DEFLATED, strict_timestamps=False) as z:
    for folder in ("assets/licenses", "assets/maps/epoques", "assets/dict"):
        for path in sorted((root / folder).iterdir()):
            if path.is_file():
                z.write(path, path.relative_to(root))
    for file in ("tools/build_history.py", "tools/build_maps.py"):
        z.write(root / file, file)
    lines = [
        "Workyt Ultra — composants tiers", "",
        "Les licences ci-dessous concernent les composants indiqués.",
        "Les images, la marque et les éléments propres à Workyt restent distincts.",
        "Cartes historiques simplifiées et traduites pour Workyt Ultra à partir de",
        "historical-basemaps (A. Ourednik), GPL-3.0, https://github.com/aourednik/historical-basemaps",
        "Données et outils de préparation inclus dans assets/maps/epoques et tools.",
        "Dictionnaire Grammalecte, Olivier R. et contributeurs, MPL-2.0, https://grammalecte.net/",
        "Fichiers utilisés dans assets/dict. Autres sources et licences dans assets/licenses.",
        "Microsoft Visual C++ Runtime x64 fourni par Microsoft.",
        "Dépendances Rust du projet Windows, y compris des outils de compilation.", "",
    ]
    for pkg in metadata["packages"]:
        if not pkg["source"]:
            continue
        src = Path(pkg["manifest_path"]).parent
        name = f"{pkg['name']}-{pkg['version']}"
        license_id = pkg.get("license") or "voir le paquet"
        lines.append(f"{name} | {license_id} | https://crates.io/crates/{pkg['name']}/{pkg['version']}")
        for f in src.iterdir():
            if f.is_file() and f.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "LICENCE", "COPYRIGHT", "UNLICENSE")):
                z.write(f, f"rust/{name}/{f.name}")
        if "MPL-2.0" in license_id:
            for f in src.rglob("*"):
                if f.is_file() and not f.name.startswith(".cargo"):
                    z.write(f, f"rust/sources/{name}/{f.relative_to(src).as_posix()}")
    z.writestr("LIRE-MOI.txt", "\r\n".join(lines).encode("utf-8-sig"))

# Inclure uniquement les exemples et captures réellement cités dans le guide.
import re

docs = root / "docs"
guide = docs / "composer.md"
with zipfile.ZipFile(sys.argv[2], "w", compression=zipfile.ZIP_DEFLATED) as z:
    z.write(guide, guide.name)
    for name in sorted(set(re.findall(r"\]\(((?:captures|exemples)/[^)]+)\)", guide.read_text("utf8")))):
        file = (docs / name).resolve()
        if not file.is_relative_to(docs):
            raise ValueError(name)
        z.write(file, name)
