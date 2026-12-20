"""Fonds historiques (assets/maps/epoques) à partir de historical-basemaps (A. Ourednik, GPL-3.0).

Usage : python tools/build_history.py <dossier contenant les world_<année>.geojson>
Les fichiers produits sont des versions simplifiées des originaux : ils restent sous GPL-3.0
(texte de la licence : assets/licenses/historical-basemaps-GPL-3.0.txt).
"""
import json, os, sys

SRC = sys.argv[1]
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "maps", "epoques")
sys.path.insert(0, os.path.dirname(__file__))
from build_maps import dp, rings_of  # noqa: E402

YEARS = ["bc3000", "bc1500", "bc500", "bc323", "bc200", "bc1", "100", "200", "400", "500", "700", "800", "1000", "1200", "1279", "1400", "1492", "1530", "1600", "1700", "1783", "1815", "1880", "1914", "1920", "1938", "1945", "1960", "1994"]

FR = {
    "Roman Empire": "Empire romain", "Western Roman Empire": "Empire romain d'Occident", "Eastern Roman Empire": "Empire romain d'Orient",
    "Byzantine Empire": "Empire byzantin", "Ottoman Empire": "Empire ottoman", "Holy Roman Empire": "Saint-Empire romain germanique",
    "Frankish Kingdom": "Royaume franc", "Carolingian Empire": "Empire carolingien", "Franks": "Francs", "Kingdom of the Franks": "Royaume des Francs",
    "Persian Empire": "Empire perse", "Achaemenid Empire": "Empire perse achéménide", "Sasanian Empire": "Empire sassanide", "Sassanid Empire": "Empire sassanide",
    "Parthian Empire": "Empire parthe", "Parthia": "Parthie", "Seleucid Empire": "Empire séleucide", "Seleucid Kingdom": "Royaume séleucide",
    "Ptolemaic Kingdom": "Royaume lagide", "Macedonian Empire": "Empire d'Alexandre", "Macedonia": "Macédoine", "Carthage": "Carthage", "Carthaginian Empire": "Empire carthaginois",
    "Rome": "Rome", "Roman Republic": "République romaine", "Greek city-states": "Cités grecques", "Egypt": "Égypte", "Ancient Egypt": "Égypte ancienne",
    "Assyria": "Assyrie", "Babylonia": "Babylonie", "Hittite Empire": "Empire hittite", "Hittites": "Hittites", "Phoenicia": "Phénicie", "Mycenaean Greece": "Grèce mycénienne",
    "Celts": "Celtes", "Gauls": "Gaulois", "Germans": "Germains", "Germanic tribes": "Peuples germaniques", "Huns": "Huns", "Hunnic Empire": "Empire hunnique",
    "Visigoths": "Wisigoths", "Visigothic Kingdom": "Royaume wisigoth", "Ostrogoths": "Ostrogoths", "Ostrogothic Kingdom": "Royaume ostrogoth", "Vandals": "Vandales", "Vandal Kingdom": "Royaume vandale",
    "Lombards": "Lombards", "Burgundians": "Burgondes", "Saxons": "Saxons", "Anglo-Saxons": "Anglo-Saxons", "Slavs": "Slaves", "Avars": "Avars", "Avar Khaganate": "Khaganat avar",
    "Umayyad Caliphate": "Califat omeyyade", "Abbasid Caliphate": "Califat abbasside", "Fatimid Caliphate": "Califat fatimide", "Caliphate of Córdoba": "Califat de Cordoue", "Emirate of Córdoba": "Émirat de Cordoue",
    "Mongol Empire": "Empire mongol", "Golden Horde": "Horde d'or", "Yuan Empire": "Empire Yuan", "Ilkhanate": "Ilkhanat", "Chagatai Khanate": "Khanat de Djaghataï",
    "Mamluke Sultanate": "Sultanat mamelouk", "Mamluk Sultanate": "Sultanat mamelouk", "Seljuk Empire": "Empire seldjoukide", "Sultanate of Rum": "Sultanat de Roum",
    "Kievan Rus": "Rus de Kiev", "Muscovy": "Moscovie", "Grand Duchy of Moscow": "Grand-duché de Moscou", "Russian Empire": "Empire russe", "Russia": "Russie", "USSR": "URSS",
    "France": "France", "Kingdom of France": "Royaume de France", "French Empire": "Empire français", "England": "Angleterre", "England and Ireland": "Angleterre et Irlande",
    "Scotland": "Écosse", "Ireland": "Irlande", "Wales": "Pays de Galles", "United Kingdom": "Royaume-Uni", "Great Britain": "Grande-Bretagne", "Britany": "Bretagne", "Brittany": "Bretagne",
    "Spain": "Espagne", "Castile": "Castille", "Aragón": "Aragon", "Navarre": "Navarre", "León": "León", "Portugal": "Portugal", "Granada": "Grenade",
    "Italy": "Italie", "Papal States": "États pontificaux", "Venice": "Venise", "Genoa": "Gênes", "Kingdom of Sicily": "Royaume de Sicile", "Sicily": "Sicile", "Naples": "Naples",
    "Kingdom of Naples": "Royaume de Naples", "Sardinia": "Sardaigne", "Corsica": "Corse", "Milan": "Milan", "Florence": "Florence",
    "Germany": "Allemagne", "German Empire": "Empire allemand", "Prussia": "Prusse", "Austria": "Autriche", "Austria-Hungary": "Autriche-Hongrie", "Austrian Empire": "Empire d'Autriche",
    "Habsburg Netherlands": "Pays-Bas des Habsbourg", "Netherlands": "Pays-Bas", "Belgium": "Belgique", "Luxembourg": "Luxembourg", "Switzerland": "Suisse", "Swiss Confederation": "Confédération suisse",
    "Denmark": "Danemark", "Denmark-Norway": "Danemark-Norvège", "Norway": "Norvège", "Sweden": "Suède", "Finland": "Finlande", "Iceland": "Islande",
    "Poland": "Pologne", "Poland-Lithuania": "Pologne-Lituanie", "Lithuania": "Lituanie", "Hungary": "Hongrie", "Bohemia": "Bohême", "Bulgaria": "Bulgarie", "Serbia": "Serbie",
    "Croatia": "Croatie", "Romania": "Roumanie", "Wallachia": "Valachie", "Moldavia": "Moldavie", "Greece": "Grèce", "Albania": "Albanie", "Yugoslavia": "Yougoslavie",
    "Czechoslovakia": "Tchécoslovaquie", "Turkey": "Turquie", "Armenia": "Arménie", "Georgia": "Géorgie", "Cyprus": "Chypre",
    "Persia": "Perse", "Iran": "Iran", "Iraq": "Irak", "Syria": "Syrie", "Lebanon": "Liban", "Palestine": "Palestine", "Israel": "Israël", "Jordan": "Jordanie", "Saudi Arabia": "Arabie saoudite",
    "Yemen": "Yémen", "Oman": "Oman", "Afghanistan": "Afghanistan", "Mughal Empire": "Empire moghol", "India": "Inde", "British Raj": "Raj britannique", "Maurya Empire": "Empire maurya", "Gupta Empire": "Empire gupta",
    "China": "Chine", "Han Empire": "Empire Han", "Han Dynasty": "Dynastie Han", "Tang Empire": "Empire Tang", "Song Empire": "Empire Song", "Ming Empire": "Empire Ming", "Ming Chinese Empire": "Empire Ming",
    "Manchu Empire": "Empire mandchou (Qing)", "Qing Empire": "Empire Qing", "Japan": "Japon", "Korea": "Corée", "Tibet": "Tibet", "Mongolia": "Mongolie",
    "Khmer Empire": "Empire khmer", "Đại Việt": "Đại Việt", "Siam": "Siam", "Burma": "Birmanie", "Dutch East Indies": "Indes orientales néerlandaises", "French Indo-China": "Indochine française",
    "Mali": "Mali", "Mali Empire": "Empire du Mali", "Songhai": "Empire songhaï", "Songhai Empire": "Empire songhaï", "Ghana": "Ghana", "Ghana Empire": "Empire du Ghana", "Kanem-Bornu": "Kanem-Bornou",
    "Ethiopia": "Éthiopie", "Axum": "Royaume d'Aksoum", "Meroe": "Méroé", "Kush": "Koush", "Morocco": "Maroc", "Algeria": "Algérie", "Tunisia": "Tunisie", "Libya": "Libye",
    "Sudan": "Soudan", "Congo": "Congo", "Belgian Congo": "Congo belge", "French West Africa": "Afrique-Occidentale française", "French Equatorial Africa": "Afrique-Équatoriale française",
    "Madagascar": "Madagascar", "South Africa": "Afrique du Sud", "Zulu Kingdom": "Royaume zoulou", "Great Zimbabwe": "Grand Zimbabwe",
    "Aztec Empire": "Empire aztèque", "Aztecs": "Aztèques", "Inca Empire": "Empire inca", "Incas": "Incas", "Mayas": "Mayas", "Maya city-states": "Cités mayas", "Maya chiefdoms and states": "Royaumes mayas",
    "Viceroyalty of New Spain": "Vice-royauté de Nouvelle-Espagne", "Viceroyalty of Peru": "Vice-royauté du Pérou", "New France": "Nouvelle-France", "Thirteen Colonies": "Treize colonies",
    "United States": "États-Unis", "Canada": "Canada", "Mexico": "Mexique", "Brazil": "Brésil", "Argentina": "Argentine", "Chile": "Chili", "Peru": "Pérou", "Colombia": "Colombie",
    "Venezuela": "Venezuela", "Bolivia": "Bolivie", "Ecuador": "Équateur", "Paraguay": "Paraguay", "Uruguay": "Uruguay", "Cuba": "Cuba", "Haiti": "Haïti",
    "Australia": "Australie", "New Zealand": "Nouvelle-Zélande", "Egypt (Ptolemaic)": "Égypte lagide", "Nubia": "Nubie", "Numidia": "Numidie", "Mauretania": "Maurétanie",
    "Etruscans": "Étrusques", "Iberians": "Ibères", "Celtiberians": "Celtibères", "Scythians": "Scythes", "Sarmatians": "Sarmates", "Thracians": "Thraces", "Illyrians": "Illyriens", "Dacians": "Daces",
    "Bactria": "Bactriane", "Kushan Empire": "Empire kouchan", "Xiongnu": "Xiongnu", "Arabs": "Arabes", "Nabataean Kingdom": "Royaume nabatéen", "Himyarite Kingdom": "Royaume himyarite",
    "Teutonic Order": "Ordre Teutonique", "Kingdom of Jerusalem": "Royaume de Jérusalem", "Crusader States": "États latins d'Orient", "Saxony": "Saxe", "Bavaria": "Bavière", "Burgundy": "Bourgogne",
    "Duchy of Burgundy": "Duché de Bourgogne", "Aquitaine": "Aquitaine", "Normandy": "Normandie", "Kingdom of Italy": "Royaume d'Italie", "Spanish Empire": "Empire espagnol", "Portuguese Empire": "Empire portugais",
    "British Empire": "Empire britannique", "Ottoman Turkey": "Empire ottoman", "Soviet Union": "URSS", "East Germany": "Allemagne de l'Est", "West Germany": "Allemagne de l'Ouest",
    "Imperial Japan": "Empire du Japon", "Japanese Empire": "Empire du Japon", "Nazi Germany": "Allemagne nazie", "Germany (Nazi)": "Allemagne nazie", "Vichy France": "France de Vichy",
}


def label(year):
    return ("-" + year[2:]) if year.startswith("bc") else year


def main():
    os.makedirs(OUT, exist_ok=True)
    total = 0
    for y in YEARS:
        d = json.load(open(os.path.join(SRC, f"world_{y}.geojson"), encoding="utf-8"))
        items = []
        for i, f in enumerate(d["features"]):
            p = f["properties"]
            name = p.get("NAME") or ""
            if not f.get("geometry"):
                continue
            rings = []
            for r in rings_of(f["geometry"]):
                s = dp([(q[0], q[1]) for q in r], 0.06)
                if len(s) >= 4:
                    flat = []
                    for x, yy in s:
                        flat += [round(x * 100), round(yy * 100)]
                    rings.append(flat)
            if rings:
                items.append({"c": f"h{label(y)}:{i}", "n": FR.get(name, name), "p": rings, "s": FR.get(p.get("SUBJECTO") or "", p.get("SUBJECTO") or "")})
        path = os.path.join(OUT, f"{label(y)}.json")
        with open(path, "w", encoding="utf-8") as fo:
            json.dump({"scale": 100, "items": items}, fo, ensure_ascii=False, separators=(",", ":"))
        total += os.path.getsize(path)
        print(y, len(items), os.path.getsize(path) // 1024, "Ko")
    print("total", total // 1024, "Ko")


main()
