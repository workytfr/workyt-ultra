//! Polices : celles de Workyt et d'école (intégrées) + celles installées sur le PC.
//!
//! Les polices du PC sont chargées à la demande : seules celles réellement utilisées
//! entrent dans l'atlas d'egui. Les fiches ne contiennent que le nom de la police ;
//! sur un autre PC sans cette police, on retombe sur Montserrat.

use egui::{FontData, FontDefinitions, FontFamily};
use resvg::usvg::fontdb;
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

pub struct Bundled {
    pub name: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub regular: &'static [u8],
    pub bold: Option<&'static [u8]>,
}

pub static BUNDLED: &[Bundled] = &[
    Bundled {
        name: "Montserrat",
        label: "Montserrat",
        hint: "Texte Workyt",
        regular: include_bytes!("../assets/fonts/Montserrat-Regular.ttf"),
        bold: Some(include_bytes!("../assets/fonts/Montserrat-Bold.ttf")),
    },
    Bundled {
        name: "Funnel Display",
        label: "Funnel Display",
        hint: "Titres Workyt",
        regular: include_bytes!("../assets/fonts/FunnelDisplay-Regular.ttf"),
        bold: Some(include_bytes!("../assets/fonts/FunnelDisplay-Bold.ttf")),
    },
    Bundled {
        name: "Andika",
        label: "Andika",
        hint: "Facile à lire, pour apprendre",
        regular: include_bytes!("../assets/fonts/Andika-Regular.ttf"),
        bold: Some(include_bytes!("../assets/fonts/Andika-Bold.ttf")),
    },
    Bundled {
        name: "Playwrite FR Moderne",
        label: "Écriture d'école",
        hint: "Cursive, comme au tableau",
        regular: include_bytes!("../assets/fonts/PlaywriteFRModerne.ttf"),
        bold: None,
    },
];

static MONTSERRAT_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Montserrat-Medium.ttf");
static MONTSERRAT_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Montserrat-SemiBold.ttf");
static FUNNEL_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/FunnelDisplay-SemiBold.ttf");
/// Police des formules (STIX Two Math, licence OFL).
pub static MATH_FONT: &[u8] = include_bytes!("../assets/fonts/STIXTwoMath-Regular.ttf");

/// Familles egui utilisables dès maintenant (`set_fonts` ne prend effet qu'à l'image suivante).
static ACTIVE: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(Default::default);

/// Polices du système, chargées en arrière-plan au démarrage.
pub struct SystemFonts {
    pub families: Vec<String>,
    /// Base complète (intégrées + système) pour l'export.
    pub db: Arc<fontdb::Database>,
}

static SYSTEM: LazyLock<Mutex<Option<Arc<SystemFonts>>>> = LazyLock::new(Default::default);

pub fn system() -> Option<Arc<SystemFonts>> {
    SYSTEM.lock().ok()?.clone()
}

/// Lance l'inventaire des polices du PC (100-300 ms, hors du fil de l'interface).
pub fn scan_system(ctx: egui::Context) {
    std::thread::spawn(move || {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        let mut set = std::collections::BTreeSet::new();
        for f in db.faces() {
            if f.style == fontdb::Style::Normal {
                if let Some((name, _)) = f.families.first() {
                    if !name.starts_with('.') && !name.is_empty() {
                        set.insert(name.clone());
                    }
                }
            }
        }
        for b in BUNDLED {
            db.load_font_data(b.regular.to_vec());
            if let Some(bold) = b.bold {
                db.load_font_data(bold.to_vec());
            }
        }
        db.load_font_data(MATH_FONT.to_vec());
        if let Some(h) = hack_font() {
            db.load_font_data(h);
        }
        let bundled: HashSet<&str> = BUNDLED.iter().map(|b| b.name).collect();
        let families = set
            .into_iter()
            .filter(|n| !bundled.contains(n.as_str()))
            .collect();
        if let Ok(mut s) = SYSTEM.lock() {
            *s = Some(Arc::new(SystemFonts {
                families,
                db: Arc::new(db),
            }));
        }
        ctx.request_repaint();
    });
}

/// Police à chasse fixe d'egui (Hack), pour que le code exporté ressemble à l'écran.
fn hack_font() -> Option<Vec<u8>> {
    let defs = FontDefinitions::default();
    defs.font_data
        .get("Hack")
        .map(|f| (*f.font).as_ref().to_vec())
}

/// Base de polices pour l'export : système si prête, sinon les polices intégrées.
pub fn export_db() -> Arc<fontdb::Database> {
    if let Some(s) = system() {
        return s.db.clone();
    }
    static BUNDLED_DB: LazyLock<Arc<fontdb::Database>> = LazyLock::new(|| {
        let mut db = fontdb::Database::new();
        for b in BUNDLED {
            db.load_font_data(b.regular.to_vec());
            if let Some(bold) = b.bold {
                db.load_font_data(bold.to_vec());
            }
        }
        db.load_font_data(MATH_FONT.to_vec());
        if let Some(h) = hack_font() {
            db.load_font_data(h);
        }
        Arc::new(db)
    });
    BUNDLED_DB.clone()
}

pub fn is_active(key: &str) -> bool {
    ACTIVE.read().map(|a| a.contains(key)).unwrap_or(false)
}

/// Famille egui pour une police de document. Ne panique jamais : repli sur Montserrat.
pub fn family(name: &str, bold: bool) -> FontFamily {
    if bold {
        let key = format!("{name} Bold");
        if is_active(&key) {
            return FontFamily::Name(key.into());
        }
    }
    if is_active(name) {
        return FontFamily::Name(name.into());
    }
    FontFamily::Name(
        if bold {
            "Montserrat Bold"
        } else {
            "Montserrat"
        }
        .into(),
    )
}

/// La police a-t-elle une vraie graisse grasse ? (sinon le gras est simulé)
pub fn has_bold(name: &str) -> bool {
    is_active(&format!("{name} Bold"))
}

pub struct FontBook {
    defs: FontDefinitions,
    fallbacks: Vec<String>,
    requested: HashSet<String>,
    pending: Vec<String>,
    symbol_fallback_added: bool,
}

impl FontBook {
    pub fn install(ctx: &egui::Context) -> Self {
        let mut defs = FontDefinitions::default();
        let egui_fallbacks = defs
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        egui_phosphor::add_to_fonts(&mut defs, egui_phosphor::Variant::Regular);
        // Après l'ajout de Phosphor : la liste proportionnelle contient maintenant l'icône.
        let mut fallbacks: Vec<String> = vec!["Andika".into()];
        fallbacks.extend(
            defs.families
                .get(&FontFamily::Proportional)
                .cloned()
                .unwrap_or_default(),
        );
        fallbacks.dedup();
        let _ = egui_fallbacks;

        let add = |defs: &mut FontDefinitions, key: &str, data: &'static [u8]| {
            defs.font_data
                .insert(key.to_string(), Arc::new(FontData::from_static(data)));
        };
        for b in BUNDLED {
            add(&mut defs, b.name, b.regular);
            if let Some(bold) = b.bold {
                add(&mut defs, &format!("{} Bold", b.name), bold);
            }
        }
        add(&mut defs, "Montserrat Medium", MONTSERRAT_MEDIUM);
        add(&mut defs, "Montserrat SemiBold", MONTSERRAT_SEMIBOLD);
        add(&mut defs, "Funnel Display SemiBold", FUNNEL_SEMIBOLD);
        add(&mut defs, "STIX Two Math", MATH_FONT);

        let mut book = Self {
            defs,
            fallbacks,
            requested: HashSet::new(),
            pending: Vec::new(),
            symbol_fallback_added: false,
        };
        let mut keys: Vec<String> = Vec::new();
        for b in BUNDLED {
            keys.push(b.name.into());
            if b.bold.is_some() {
                keys.push(format!("{} Bold", b.name));
            }
            book.requested.insert(b.name.into());
        }
        keys.extend(
            [
                "Montserrat Medium",
                "Montserrat SemiBold",
                "Funnel Display SemiBold",
            ]
            .map(String::from),
        );
        for k in &keys {
            book.register_family(k);
        }
        // Formules : STIX d'abord, Montserrat pour ce qui manquerait (accents du texte).
        book.defs.families.insert(
            FontFamily::Name(crate::math::layout::FAMILY.into()),
            vec!["STIX Two Math".into(), "Montserrat".into()],
        );
        // Interface : Montserrat Medium, plus lisible en petit.
        let mut prop = vec!["Montserrat Medium".to_string()];
        prop.extend(book.fallbacks.iter().cloned());
        book.defs.families.insert(FontFamily::Proportional, prop);
        // Passages arabes (voir `crate::arabe`) : la police arabe du PC s'ajoute en tête dès
        // que les polices du système sont lues ; d'ici là, Montserrat.
        for (fam, base) in [
            (crate::arabe::FAMILLE, "Montserrat"),
            (crate::arabe::FAMILLE_GRASSE, "Montserrat Bold"),
        ] {
            let mut list = vec![base.to_string()];
            list.extend(book.fallbacks.iter().cloned());
            book.defs
                .families
                .insert(FontFamily::Name(fam.into()), list);
        }

        ctx.set_fonts(book.defs.clone());
        if let Ok(mut a) = ACTIVE.write() {
            a.extend(keys);
        }
        book
    }

    fn register_family(&mut self, key: &str) {
        let mut list = vec![key.to_string()];
        list.extend(self.fallbacks.iter().filter(|f| f.as_str() != key).cloned());
        self.defs
            .families
            .insert(FontFamily::Name(key.into()), list);
    }

    /// À appeler en début d'image : les polices envoyées à l'image précédente sont prêtes.
    pub fn begin_frame(&mut self, ctx: &egui::Context) {
        if !self.pending.is_empty() {
            if let Ok(mut a) = ACTIVE.write() {
                a.extend(self.pending.drain(..));
            }
            ctx.request_repaint();
        }
        if !self.symbol_fallback_added {
            if let Some(sys) = system() {
                self.symbol_fallback_added = true;
                self.add_symbol_fallback(ctx, &sys);
            }
        }
    }

    /// Ajoute une police du PC riche en symboles (maths, flèches) en dernier recours, et une
    /// police arabe (avec les formes de présentation, voir `crate::arabe`).
    fn add_symbol_fallback(&mut self, ctx: &egui::Context, sys: &SystemFonts) {
        for name in [
            "Segoe UI",
            "Noto Sans Arabic",
            "Noto Naskh Arabic",
            "DejaVu Sans",
            "Arial",
            "Tahoma",
        ] {
            if let Some(data) = load_face(&sys.db, name, false) {
                self.defs.font_data.insert("__arabe".into(), Arc::new(data));
                let gras = match load_face(&sys.db, name, true) {
                    Some(b) => {
                        self.defs
                            .font_data
                            .insert("__arabe_gras".into(), Arc::new(b));
                        "__arabe_gras"
                    }
                    None => "__arabe",
                };
                self.fallbacks.push("__arabe".into());
                let families: Vec<FontFamily> = self.defs.families.keys().cloned().collect();
                for f in families {
                    if let Some(list) = self.defs.families.get_mut(&f) {
                        list.push("__arabe".into());
                    }
                }
                for (fam, tete) in [
                    (crate::arabe::FAMILLE, "__arabe"),
                    (crate::arabe::FAMILLE_GRASSE, gras),
                ] {
                    if let Some(list) = self.defs.families.get_mut(&FontFamily::Name(fam.into())) {
                        list.retain(|k| k != tete);
                        list.insert(0, tete.to_string());
                    }
                }
                break;
            }
        }
        // Les titres, extraits et fiches importées conservent les pictogrammes de l’auteur.
        for name in ["Segoe UI Emoji", "Noto Emoji", "Symbola"] {
            if let Some(data) = load_face(&sys.db, name, false) {
                self.defs.font_data.insert("__emoji".into(), Arc::new(data));
                self.fallbacks.push("__emoji".into());
                for list in self.defs.families.values_mut() {
                    list.push("__emoji".into());
                }
                break;
            }
        }
        for name in [
            "Cambria Math",
            "Segoe UI Symbol",
            "DejaVu Sans",
            "Noto Sans Math",
            "Noto Sans Symbols 2",
            "FreeSerif",
        ] {
            if let Some(data) = load_face(&sys.db, name, false) {
                self.defs
                    .font_data
                    .insert("__symbols".into(), Arc::new(data));
                self.fallbacks.push("__symbols".into());
                let families: Vec<FontFamily> = self.defs.families.keys().cloned().collect();
                for f in families {
                    if let Some(list) = self.defs.families.get_mut(&f) {
                        if f != FontFamily::Monospace {
                            list.push("__symbols".into());
                        }
                    }
                }
                ctx.set_fonts(self.defs.clone());
                return;
            }
        }
        ctx.set_fonts(self.defs.clone());
    }

    /// S'assure qu'une police du PC est chargée (sans effet si déjà là ou introuvable).
    pub fn ensure(&mut self, ctx: &egui::Context, name: &str) {
        if self.requested.contains(name) {
            return;
        }
        let Some(sys) = system() else { return };
        self.requested.insert(name.to_string());
        let Some(regular) = load_face(&sys.db, name, false) else {
            return;
        };
        self.defs
            .font_data
            .insert(name.to_string(), Arc::new(regular));
        self.register_family(name);
        self.pending.push(name.to_string());
        if let Some(bold) = load_face(&sys.db, name, true) {
            let key = format!("{name} Bold");
            self.defs.font_data.insert(key.clone(), Arc::new(bold));
            self.register_family(&key);
            self.pending.push(key);
        }
        ctx.set_fonts(self.defs.clone());
    }
}

fn load_face(db: &fontdb::Database, name: &str, bold: bool) -> Option<FontData> {
    let q = fontdb::Query {
        families: &[fontdb::Family::Name(name)],
        weight: if bold {
            fontdb::Weight::BOLD
        } else {
            fontdb::Weight::NORMAL
        },
        stretch: fontdb::Stretch::Normal,
        style: fontdb::Style::Normal,
    };
    let id = db.query(&q)?;
    let face = db.face(id)?;
    // Une requête « gras » peut renvoyer le normal : on ne le duplique pas.
    if bold && face.weight.0 < 600 {
        return None;
    }
    let index = face.index;
    db.with_face_data(id, |data, _| {
        let mut fd = FontData::from_owned(data.to_vec());
        fd.index = index;
        fd
    })
}

/// Liste pour le sélecteur : intégrées d'abord, puis celles du PC.
pub fn all_names() -> (Vec<&'static Bundled>, Vec<String>) {
    let sys = system().map(|s| s.families.clone()).unwrap_or_default();
    (BUNDLED.iter().collect(), sys)
}

/// Libellé affiché pour un nom de police.
pub fn label(name: &str) -> String {
    BUNDLED
        .iter()
        .find(|b| b.name == name)
        .map(|b| b.label.to_string())
        .unwrap_or_else(|| name.to_string())
}

#[allow(dead_code)]
pub fn debug_active() -> BTreeMap<String, bool> {
    ACTIVE
        .read()
        .map(|a| a.iter().map(|k| (k.clone(), true)).collect())
        .unwrap_or_default()
}
