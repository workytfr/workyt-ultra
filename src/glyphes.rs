//! Pictogrammes des cartes, dans le style des icônes Workyt (workyt-icons, licence MIT) :
//! formes pleines séparées par un mince espace, détails évidés, étoile à quatre branches.
//! Grille de 24 unités (contenu entre 1 et 23, centre en 12, 12), sans couleur : le
//! dessin hérite du `fill` du groupe qui l'entoure.
//! Ceux qui existent déjà dans workyt-icons en sont repris tels quels (nom du fichier en
//! commentaire) ; les autres sont dessinés pour les cartes.

use crate::carte::Symbol;

pub fn glyph(sym: Symbol) -> &'static str {
    match sym {
        Symbol::Bataille => {
            r##"<g transform="rotate(45 12 12)"><path d="M10.6 4L12 1.4L13.4 4V15H10.6Z"/><rect x="7.4" y="15.8" width="9.2" height="2.4" rx="1.2"/><rect x="10.9" y="18.2" width="2.2" height="3.8" rx="1.1"/></g><g transform="rotate(-45 12 12)"><path d="M10.6 4L12 1.4L13.4 4V15H10.6Z"/><rect x="7.4" y="15.8" width="9.2" height="2.4" rx="1.2"/><rect x="10.9" y="18.2" width="2.2" height="3.8" rx="1.1"/></g>"##
        }
        Symbol::Port => {
            r##"<path d="M12 1.8a2.6 2.6 0 1 1 0 5.2 2.6 2.6 0 1 1 0-5.2zm0 1.6a1 1 0 1 0 0 2 1 1 0 1 0 0-2z" fill-rule="evenodd"/><rect x="10.9" y="7.6" width="2.2" height="13" rx="1"/><rect x="7" y="9.2" width="10" height="2" rx="1"/><path d="M3.2 13.4a8.8 8.8 0 0 0 17.6 0h-2.3a6.5 6.5 0 0 1-5.6 6.45v1.6h-1.8v-1.6A6.5 6.5 0 0 1 5.5 13.4Z"/><path d="M2 14.6L4.35 10.6L6.7 14.6Z"/><path d="M17.3 14.6L19.65 10.6L22 14.6Z"/>"##
        }
        Symbol::Chateau => {
            r##"<g transform="translate(0 0) scale(1)"><path d="M3 21V8.5h3v2.4h2.2V8.5h2.6v2.4h2.4V8.5h2.6v2.4H18V8.5h3V21ZM9.8 21v-3.6a2.2 2.2 0 0 1 4.4 0V21Z" fill-rule="evenodd"/></g><path d="M19 1q0.57 2.03 2.6 2.6-2.03 0.57-2.6 2.6-0.57-2.03-2.6-2.6 2.03-0.57 2.6-2.6z"/>"##
        }
        Symbol::Siege => {
            r##"<g transform="translate(-1 1) scale(0.92)"><path d="M3 21V8.5h3v2.4h2.2V8.5h2.6v2.4h2.4V8.5h2.6v2.4H18V8.5h3V21ZM9.8 21v-3.6a2.2 2.2 0 0 1 4.4 0V21Z" fill-rule="evenodd"/></g><circle cx="18.6" cy="4.6" r="2.4"/><circle cx="14.4" cy="3" r="1.3"/>"##
        }
        Symbol::Eglise => {
            r##"<rect x="11.1" y="1.4" width="1.8" height="5" rx=".5"/><rect x="9.6" y="2.7" width="4.8" height="1.7" rx=".5"/><path d="M12 7.6L16.6 11.4V21H7.4V11.4ZM10.6 21v-3.3a1.4 1.4 0 0 1 2.8 0V21Z" fill-rule="evenodd"/><path d="M2.6 14.4L6.3 12.4V21H2.6Z"/><path d="M21.4 14.4L17.7 12.4V21H21.4Z"/>"##
        }
        Symbol::Usine => {
            r##"<path d="M2.5 21V10.6l5.2 3v-3l5.2 3v-3l4.4 2.5V4.4a1 1 0 0 1 1-1h1.8a1 1 0 0 1 1 1V21ZM5.5 16.2h2.2v2.2H5.5ZM10.4 16.2h2.2v2.2h-2.2ZM15.3 16.2h2.2v2.2h-2.2Z" fill-rule="evenodd"/><circle cx="16" cy="2.6" r="1.3"/>"##
        }
        Symbol::Mine => {
            r##"<g transform="rotate(-30 12 12)"><path d="M2.6 9.2Q12 1.4 21.4 9.2Q12 5.8 2.6 9.2Z"/><rect x="10.8" y="6.6" width="2.4" height="15.4" rx="1.2"/></g>"##
        }
        Symbol::Armee => {
            r##"<path d="M3.6 15.2a8.4 8.4 0 0 1 16.8 0Z"/><rect x="1.8" y="16.4" width="20.4" height="2.6" rx="1.3"/><path d="M8.5 20h7v1a1.4 1.4 0 0 1-1.4 1.4H9.9A1.4 1.4 0 0 1 8.5 21Z"/><path d="M12 7.8q0.53 1.87 2.4 2.4-1.87 0.53-2.4 2.4-0.53-1.87-2.4-2.4 1.87-0.53 2.4-2.4z" fill="#FFFFFF"/>"##
        }
        Symbol::Flotte => {
            r##"<path d="M2 14.2h20l-3.2 6.6H5.2Z"/><path d="M11.1 1.8V12.8H3.8Z"/><path d="M12.9 4.2L19.6 12.8H12.9Z"/>"##
        }
        Symbol::Avion => {
            r##"<path d="M17.66 4.93a1 1 0 0 1 1.41 1.41l-4.38 4.39 2.47 9.54-1.55 1.56-4.18-7.85-3.11 3.11 .43 3.25-1.13 1.14-1.98-3.12-3.12-1.98 1.14-1.13 3.25 .43 3.11-3.11-7.85-4.18 1.56-1.55 9.54 2.47z"/>"##
        } // workyt-icons/voyage.svg
        Symbol::Bombardement => {
            r##"<circle cx="10.4" cy="14.2" r="7.4"/><rect x="13.6" y="6.6" width="4.2" height="3.4" rx=".9" transform="rotate(45 15.7 8.3)"/><path d="M19.2 1.4q0.70 2.50 3.2 3.2-2.50 0.70-3.2 3.2-0.70-2.50-3.2-3.2 2.50-0.70 3.2-3.2z"/><path d="M6.6 13.6a4 4 0 0 1 3.4-3.4v1.6a2.4 2.4 0 0 0-1.8 1.8Z" fill="#FFFFFF"/>"##
        }
        Symbol::Camp => {
            r##"<path d="M12 3.2L21.8 20.8H2.2ZM12 11.6L15.4 20.8H8.6Z" fill-rule="evenodd"/><rect x="11.2" y="1" width="1.6" height="3.4" rx=".6"/>"##
        }
        Symbol::Fortification => {
            r##"<path d="M2.2 21V9.2h3.2v2.6h2.8V9.2h3.2v2.6h1.2V9.2h3.2v2.6h2.8V9.2h3.2V21ZM2.2 15.3h19.6v1.2H2.2Z" fill-rule="evenodd"/>"##
        }
        Symbol::Front => {
            r##"<rect x="1.8" y="15.6" width="20.4" height="3" rx="1.5"/><path d="M2.6 14.4L5.6 7.6L8.6 14.4Z"/><path d="M9 14.4L12 7.6L15 14.4Z"/><path d="M15.4 14.4L18.4 7.6L21.4 14.4Z"/>"##
        }
        Symbol::Revolte => {
            r##"<path d="M12 1.44c2.88 4.32 7.2 7.2 7.2 12.96a7.2 7.2 0 0 1-14.4 0c0-3.84 2.4-5.76 3.84-8.16 .48 2.4 1.44 3.36 2.4 3.84 0-2.88 0-5.76 .96-8.64zm0 10.56c1.68 1.92 3.12 3.12 3.12 5.28a3.12 3.12 0 0 1-6.24 0c0-2.16 1.44-3.36 3.12-5.28z" fill-rule="evenodd"/>"##
        } // workyt-icons/flamme.svg
        Symbol::Traite => {
            r##"<path d="M7.8 13.8l-2.2 7.8 2.8-1.1 1.8 2.3 2-6.6z"/><path d="M16.2 13.8l2.2 7.8-2.8-1.1-1.8 2.3-2-6.6z"/><path d="M12 2.2a2.5 2.5 0 0 1 4.11 1.34 2.5 2.5 0 0 1 2.55 3.5 2.5 2.5 0 0 1 0 4.32 2.5 2.5 0 0 1-2.55 3.5 2.5 2.5 0 0 1-4.11 1.34 2.5 2.5 0 0 1-4.11-1.34 2.5 2.5 0 0 1-2.55-3.5 2.5 2.5 0 0 1 0-4.32 2.5 2.5 0 0 1 2.55-3.5 2.5 2.5 0 0 1 4.11-1.34zm0 3.4q.79 2.81 3.6 3.6-2.81 .79-3.6 3.6-.79-2.81-3.6-3.6 2.81-.79 3.6-3.6z" fill-rule="evenodd"/>"##
        } // workyt-icons/sceau.svg
        Symbol::Palais => {
            r##"<path d="M4.3 16.8l-1.4-8.2q-.2-1.4 1-.6l3.8 2.8 3.3-5.9q1-1.6 2 0l3.3 5.9 3.8-2.8q1.2-.8 1 .6l-1.4 8.2zm5.7-4.2a2 2 0 1 0 4 0 2 2 0 1 0-4 0z" fill-rule="evenodd"/><path d="M5.9 18.2h12.2a1.7 1.7 0 0 1 1.7 1.7v0a1.7 1.7 0 0 1-1.7 1.7h-12.2a1.7 1.7 0 0 1-1.7-1.7v0a1.7 1.7 0 0 1 1.7-1.7z"/><path d="M20.2 1.2q.48 1.72 2.2 2.2-1.72 .48-2.2 2.2-.48-1.72-2.2-2.2 1.72-.48 2.2-2.2z"/>"##
        } // workyt-icons/couronne.svg
        Symbol::Mosquee => {
            r##"<path d="M3.8 13.2a6.1 6.1 0 0 1 12.2 0Z"/><circle cx="9.9" cy="5.4" r="1.2"/><rect x="3" y="14.4" width="13.8" height="6.6" rx=".8"/><rect x="18.4" y="6" width="3" height="15" rx=".8"/><path d="M18 5.2L19.9 1.6L21.8 5.2Z"/><path d="M8.4 21v-2.6a1.5 1.5 0 0 1 3 0V21Z" fill="#FFFFFF"/>"##
        }
        Symbol::Synagogue => {
            r##"<path d="M12.00 1.80L21.18 17.70L2.82 17.70ZM12.00 5.20L18.24 16.00L5.76 16.00Z" fill-rule="evenodd"/><path d="M12.00 22.20L21.18 6.30L2.82 6.30ZM12.00 18.80L18.24 8.00L5.76 8.00Z" fill-rule="evenodd"/>"##
        }
        Symbol::Universite => {
            r##"<path d="M12 3l10.4 5.4-10.4 5.4-10.4-5.4z"/><path d="M6 14.8h12a6 6 0 0 1-12 0z"/><path d="M21.15 9.6h0a.75 .75 0 0 1 .75 .75v4.1a.75 .75 0 0 1-.75 .75h0a.75 .75 0 0 1-.75-.75v-4.1a.75 .75 0 0 1 .75-.75zm-1.4 7.2a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0z"/>"##
        } // workyt-icons/education.svg
        Symbol::Pyramide => {
            r##"<path d="M11.3 5.4L2 21H10.2Z"/><path d="M12.7 5.4L22 21H13.8Z"/><path d="M5 1.4q0.66 2.34 3 3-2.34 0.66-3 3-0.66-2.34-3-3 2.34-0.66 3-3z"/>"##
        }
        Symbol::Ville => {
            r##"<path d="M2.5 21V9.4a1 1 0 0 1 1-1h5a1 1 0 0 1 1 1V21ZM4.6 11h2.4v2H4.6ZM4.6 15h2.4v2H4.6Z" fill-rule="evenodd"/><path d="M10.8 21V3.6a1 1 0 0 1 1-1h4.6a1 1 0 0 1 1 1V21ZM12.9 6h2.4v2h-2.4ZM12.9 10h2.4v2h-2.4ZM12.9 14h2.4v2h-2.4Z" fill-rule="evenodd"/><path d="M18.7 21V11.6a.8.8 0 0 1 .8-.8h1.4a.8.8 0 0 1 .8.8V21Z"/>"##
        }
        Symbol::Population => {
            r##"<path d="M8.6 6a3.4 3.4 0 1 0 6.8 0 3.4 3.4 0 1 0-6.8 0z"/><path d="M5.6 21.4a6.4 6.4 0 0 1 12.8 0z"/><path d="M2.2 9a2.4 2.4 0 1 0 4.8 0 2.4 2.4 0 1 0-4.8 0z"/><path d="M1.4 19.2a4 4 0 0 1 5.6-4.4 9 9 0 0 0-2 4.4z"/><path d="M17 9a2.4 2.4 0 1 0 4.8 0 2.4 2.4 0 1 0-4.8 0z"/><path d="M22.6 19.2a4 4 0 0 0-5.6-4.4 9 9 0 0 1 2 4.4z"/>"##
        } // workyt-icons/groupe.svg
        Symbol::Agriculture => {
            r##"<rect x="11.2" y="9" width="1.6" height="13" rx=".8"/><ellipse cx="9.6" cy="7.4" rx="1.9" ry="3.1" transform="rotate(38 9.6 7.4)"/><ellipse cx="14.4" cy="7.4" rx="1.9" ry="3.1" transform="rotate(-38 14.4 7.4)"/><ellipse cx="9.6" cy="11.6" rx="1.9" ry="3.1" transform="rotate(38 9.6 11.6)"/><ellipse cx="14.4" cy="11.6" rx="1.9" ry="3.1" transform="rotate(-38 14.4 11.6)"/><ellipse cx="9.6" cy="15.8" rx="1.9" ry="3.1" transform="rotate(38 9.6 15.8)"/><ellipse cx="14.4" cy="15.8" rx="1.9" ry="3.1" transform="rotate(-38 14.4 15.8)"/><ellipse cx="12" cy="3.6" rx="1.7" ry="2.7"/>"##
        }
        Symbol::Peche => {
            r##"<path d="M2.2 12C5.6 5.6 13.4 5.6 17 12C13.4 18.4 5.6 18.4 2.2 12ZM6.4 10.2a1.3 1.3 0 1 0 0 2.6 1.3 1.3 0 1 0 0-2.6Z" fill-rule="evenodd"/><path d="M18.2 12L22 7.4V16.6Z"/>"##
        }
        Symbol::Petrole => {
            r##"<path d="M12 2C14.6 5.6 19 10.4 19 15A7 7 0 0 1 5 15C5 10.4 9.4 5.6 12 2ZM8.2 14.8a3.8 3.8 0 0 0 3.8 3.8v-1.6a2.2 2.2 0 0 1-2.2-2.2Z" fill-rule="evenodd"/>"##
        }
        Symbol::Centrale => {
            r##"<path d="M14.2 1.8l-9.4 11.6h6.2l-1.4 8.8 9.6-12h-6.4z"/><path d="M19.4 2.2q.53 1.87 2.4 2.4-1.87 .53-2.4 2.4-.53-1.87-2.4-2.4 1.87-.53 2.4-2.4z"/>"##
        } // workyt-icons/electricite.svg
        Symbol::Barrage => {
            r##"<path d="M2.2 3H8.6L11.6 21H2.2Z"/><path d="M12.6 8.4q2.3-1.8 4.6 0t4.6 0V21H12.6Z"/><path d="M17.2 1.8q0.48 1.72 2.2 2.2-1.72 0.48-2.2 2.2-0.48-1.72-2.2-2.2 1.72-0.48 2.2-2.2z"/>"##
        }
        Symbol::Commerce => {
            r##"<path d="M4.2 17.6h6.8a1.8 1.8 0 0 1 1.8 1.8v0a1.8 1.8 0 0 1-1.8 1.8h-6.8a1.8 1.8 0 0 1-1.8-1.8v0a1.8 1.8 0 0 1 1.8-1.8z"/><path d="M4.2 13h6.8a1.8 1.8 0 0 1 1.8 1.8v0a1.8 1.8 0 0 1-1.8 1.8h-6.8a1.8 1.8 0 0 1-1.8-1.8v0a1.8 1.8 0 0 1 1.8-1.8z"/><path d="M5.2 8.4h6.8a1.8 1.8 0 0 1 1.8 1.8v0a1.8 1.8 0 0 1-1.8 1.8h-6.8a1.8 1.8 0 0 1-1.8-1.8v0a1.8 1.8 0 0 1 1.8-1.8z"/><path d="M13.6 15.6a4.6 4.6 0 1 0 9.2 0 4.6 4.6 0 1 0-9.2 0zm4.6-2.6q.57 2.03 2.6 2.6-2.03 .57-2.6 2.6-.57-2.03-2.6-2.6 2.03-.57 2.6-2.6z" fill-rule="evenodd"/><path d="M18.2 3q.57 2.03 2.6 2.6-2.03 .57-2.6 2.6-.57-2.03-2.6-2.6 2.03-.57 2.6-2.6z"/>"##
        } // workyt-icons/economie.svg
        Symbol::Tourisme => {
            r##"<path d="M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0zm1.8 0a8.2 8.2 0 1 0 16.4 0 8.2 8.2 0 1 0-16.4 0z" fill-rule="evenodd"/><path d="M16.81 7.19l-2.97 6.65-3.68-3.68z"/><path d="M10.16 10.16l3.68 3.68-6.65 2.97z" opacity="0.4"/>"##
        } // workyt-icons/boussole.svg
        Symbol::Volcan => {
            r##"<path d="M2 21L8.2 9.2L10.2 11.6L12 10.2L13.8 11.6L15.8 9.2L22 21Z"/><circle cx="10" cy="5.2" r="2"/><circle cx="14.2" cy="3.6" r="2.4"/><path d="M19.4 4.2q0.53 1.87 2.4 2.4-1.87 0.53-2.4 2.4-0.53-1.87-2.4-2.4 1.87-0.53 2.4-2.4z"/>"##
        }
        Symbol::Seisme => {
            r##"<rect x="0.90" y="10.90" width="5.60" height="2.2" rx="1.1" transform="rotate(0.0 3.70 12.00)"/><rect x="2.20" y="7.90" width="8.59" height="2.2" rx="1.1" transform="rotate(-69.9 6.50 9.00)"/><rect x="1.62" y="11.10" width="14.96" height="2.2" rx="1.1" transform="rotate(76.4 9.10 12.20)"/><rect x="3.45" y="9.90" width="17.30" height="2.2" rx="1.1" transform="rotate(-78.5 12.10 11.00)"/><rect x="7.54" y="8.70" width="14.91" height="2.2" rx="1.1" transform="rotate(77.3 15.00 9.80)"/><rect x="14.06" y="12.90" width="6.67" height="2.2" rx="1.1" transform="rotate(-63.4 17.40 14.00)"/><rect x="17.30" y="10.90" width="5.80" height="2.2" rx="1.1" transform="rotate(0.0 20.20 12.00)"/>"##
        }
        Symbol::Foret => {
            r##"<path d="M12 1.8L18.2 9.6H15.6L19.8 15.6H4.2L8.4 9.6H5.8Z"/><rect x="10.8" y="16.6" width="2.4" height="4.8" rx=".8"/>"##
        }
        Symbol::Defaite => {
            r##"<path d="M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0zm6.2-2.4l1.4-1.4 2.4 2.4 2.4-2.4 1.4 1.4-2.4 2.4 2.4 2.4-1.4 1.4-2.4-2.4-2.4 2.4-1.4-1.4 2.4-2.4z" fill-rule="evenodd"/>"##
        } // workyt-icons/erreur.svg
        Symbol::Victoire => {
            r##"<path d="M6.8 2.4h10.4v5.8a5.2 5.2 0 0 1-10.4 0zm5.2 2.6q.62 2.18 2.8 2.8-2.18 .62-2.8 2.8-.62-2.18-2.8-2.8 2.18-.62 2.8-2.8z" fill-rule="evenodd"/><path d="M6 3a3.2 3.2 0 0 0 0 6.4v-1.8a1.4 1.4 0 0 1 0-2.8z"/><path d="M18 3a3.2 3.2 0 0 1 0 6.4v-1.8a1.4 1.4 0 0 0 0-2.8z"/><path d="M10.6 14.2h2.8l.7 3.6h-4.2z"/><path d="M8.1 18.6h7.8a1.7 1.7 0 0 1 1.7 1.7v0a1.7 1.7 0 0 1-1.7 1.7h-7.8a1.7 1.7 0 0 1-1.7-1.7v0a1.7 1.7 0 0 1 1.7-1.7z"/>"##
        } // workyt-icons/trophee.svg
        Symbol::Temple => {
            r##"<path d="M12 2l9.6 6h-19.2zm0 1.9q.37 1.33 1.7 1.7-1.33 .37-1.7 1.7-.37-1.33-1.7-1.7 1.33-.37 1.7-1.7z" fill-rule="evenodd"/><path d="M3.95 9.2h16.1a.95 .95 0 0 1 .95 .95v0a.95 .95 0 0 1-.95 .95h-16.1a.95 .95 0 0 1-.95-.95v0a.95 .95 0 0 1 .95-.95z"/><path d="M5.6 12.3h.6a1.2 1.2 0 0 1 1.2 1.2v4a1.2 1.2 0 0 1-1.2 1.2h-.6a1.2 1.2 0 0 1-1.2-1.2v-4a1.2 1.2 0 0 1 1.2-1.2zm6.1 0h.6a1.2 1.2 0 0 1 1.2 1.2v4a1.2 1.2 0 0 1-1.2 1.2h-.6a1.2 1.2 0 0 1-1.2-1.2v-4a1.2 1.2 0 0 1 1.2-1.2zm6.1 0h.6a1.2 1.2 0 0 1 1.2 1.2v4a1.2 1.2 0 0 1-1.2 1.2h-.6a1.2 1.2 0 0 1-1.2-1.2v-4a1.2 1.2 0 0 1 1.2-1.2z"/><path d="M3.6 19.9h16.8a1.2 1.2 0 0 1 1.2 1.2v0a1.2 1.2 0 0 1-1.2 1.2h-16.8a1.2 1.2 0 0 1-1.2-1.2v0a1.2 1.2 0 0 1 1.2-1.2z"/>"##
        } // workyt-icons/hggsp.svg
        Symbol::Etoile => {
            r##"<path d="M12 2.2l2.59 6.84 7.3 .35-5.71 4.57 1.93 7.05-6.11-4.01-6.11 4.01 1.93-7.05-5.71-4.57 7.3-.35z"/>"##
        } // workyt-icons/favori.svg
        Symbol::Montagne => {
            r##"<path d="M11 4l3.32 6-1.72-1-1.6 1.6-1.6-1.6-1.72 1z"/><path d="M6.91 11.4l2.49-1 1.6 1.6 1.6-1.6 2.49 1 5.86 10.6h-19.9z"/><path d="M19 2q.66 2.34 3 3-2.34 .66-3 3-.66-2.34-3-3 2.34-.66 3-3z"/>"##
        } // workyt-icons/geologie.svg
        Symbol::Drapeau => {
            r##"<path d="M4.5 2h0a1.1 1.1 0 0 1 1.1 1.1v17.8a1.1 1.1 0 0 1-1.1 1.1h0a1.1 1.1 0 0 1-1.1-1.1v-17.8a1.1 1.1 0 0 1 1.1-1.1z"/><path d="M7 3.4h13l-2.6 4.6 2.6 4.6h-13zm5.4 2.2q.53 1.87 2.4 2.4-1.87 .53-2.4 2.4-.53-1.87-2.4-2.4 1.87-.53 2.4-2.4z" fill-rule="evenodd"/>"##
        } // workyt-icons/drapeau.svg
        Symbol::Point | Symbol::Capitale => "",
    }
}
