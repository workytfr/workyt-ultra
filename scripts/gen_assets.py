"""Régénère src/assets_gen.rs à partir de assets/ (icônes Workyt, Foxy, stickers)."""
import json, os
os.chdir(os.path.join(os.path.dirname(__file__), '..'))
FIX = {"mathematiques":"Mathématiques","francais":"Français","geographie":"Géographie","geometrie":"Géométrie","geologie":"Géologie","ecologie":"Écologie","economie":"Économie","eleve":"Élève","electricite":"Électricité","evaluation":"Évaluation","education":"Éducation","education musicale":"Éducation musicale","definition":"Définition","probabilites":"Probabilités","propriete":"Propriété","theoreme":"Théorème","theatre":"Théâtre","poesie":"Poésie","litterature":"Littérature","medaille":"Médaille","trophee":"Trophée","regle":"Règle","revelation":"Révélation","sante":"Santé","histoire geo":"Histoire-géo","physique chimie":"Physique-chimie","systemes numeriques":"Systèmes numériques","sante vie etudiante":"Vie étudiante","serie tele cinema":"Séries & cinéma","chronometre":"Chronomètre","donnees":"Données","debat":"Débat","etudiant":"Étudiant","lycee":"Lycée","ecoute":"Écoute","geopolitique":"Géopolitique","video":"Vidéo","valide":"Validé","espace astronomie":"Espace","conseils methodes":"Méthodes","orientation scolaire":"Orientation","applications et extensions":"Applications","philosophie et contexte":"Philosophie (contexte)","high tech":"High-tech","forum attente":"Forum (attente)","forum meilleure":"Forum (meilleure)","forum resolue":"Forum (résolue)","forum validee":"Forum (validée)","le bon plan":"Bon plan","nos interviews":"Interviews","latin grec":"Latin-grec","carte mentale":"Carte mentale","coup de coeur":"Coup de cœur","emc":"EMC","nsi":"NSI","ses":"SES","si":"SI","svt":"SVT","hggsp":"HGGSP","codworkyt":"Codworkyt","actualites":"Actualités","algorithmique":"Algorithmique","arts plastiques":"Arts plastiques"}
FOXY = {"bonjour":"Bonjour !","bravo":"Bravo !","cherche":"Cherche","diplome":"Diplômé","fiche-validee":"Fiche validée","lecture":"Lecture","oups":"Oups","pause":"Pause","points":"Points","reflechit":"Réfléchit","serie":"Série"}
def label(slug):
    s = slug.replace('-', ' ').replace('_', ' ')
    return FIX.get(s, s[:1].upper() + s[1:])
def esc(s): return s.replace('\\', '\\\\').replace('"', '\\"')
icons = sorted(f[:-4] for f in os.listdir('assets/icons') if f.endswith('.svg'))
foxy = sorted(f[:-4] for f in os.listdir('assets/foxy') if f.endswith('.svg'))
stickers = json.load(open('assets/stickers/manifest.json', encoding='utf-8'))
L = ["//! Fichier généré par scripts/gen_assets.py — ne pas modifier à la main.", "",
     "pub struct Asset {", "    pub id: &'static str,", "    pub label: &'static str,", "    pub category: &'static str,", "    pub svg: &'static str,", "}", ""]
def block(name, doc, items):
    L.append(f"/// {doc}")
    L.append(f"pub static {name}: &[Asset] = &[")
    for id_, lab, cat, path in items:
        L.append(f'    Asset {{ id: "{id_}", label: "{esc(lab)}", category: "{esc(cat)}", svg: include_str!("../{path}") }},')
    L.append("];"); L.append("")
block("WORKYT_ICONS", "Icônes Workyt (workyt-icons), monochromes en currentColor.", [(i, label(i), "Workyt", f"assets/icons/{i}.svg") for i in icons])
block("FOXY", "Poses de Foxy, la mascotte Workyt.", [(i, FOXY.get(i, i), "Foxy", f"assets/foxy/{i}.svg") for i in foxy])
block("STICKERS", "Stickers Fluent Emoji (© Microsoft, licence MIT).", [(s["slug"], s["fr"], s["cat"], f"assets/stickers/{s['slug']}.svg") for s in stickers])
open('src/assets_gen.rs', 'w', encoding='utf-8', newline='\n').write("\n".join(L))
print(len(icons), len(foxy), len(stickers))
