//! Des notes brutes aux blocs éditables du mode Libre. Le même document sert
//! pour l’aperçu et l’insertion, sans deuxième calcul de mise en page.
use crate::{
    composer::{circle, line, PALETTES},
    flow::measure,
    model::*,
};
use egui::Painter;

const INK: Rgba = Rgba::hex(0x202642);
const MUTED: Rgba = Rgba::hex(0x58617a);
const SANS: &str = "Funnel Display";
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Method {
    #[default]
    Cornell,
    Course,
    Dates,
    Cards,
    Errors,
    Formulas,
    Cloze,
}
impl Method {
    pub const ALL: [Self; 7] = [
        Self::Cornell,
        Self::Course,
        Self::Dates,
        Self::Cards,
        Self::Errors,
        Self::Formulas,
        Self::Cloze,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Cornell => "Cornell",
            Self::Course => "Synthèse",
            Self::Dates => "Chronologie",
            Self::Cards => "Cartes mémoire",
            Self::Errors => "Mes erreurs",
            Self::Formulas => "Formulaire",
            Self::Cloze => "Texte à trous",
        }
    }
    pub fn labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Cornell => ("Question", "Notes"),
            Self::Course => ("Notion", "Explication"),
            Self::Dates => ("Date", "Événement"),
            Self::Cards => ("Recto", "Verso"),
            Self::Errors => ("Erreur", "Correction"),
            Self::Formulas => ("Formule", "Application"),
            Self::Cloze => ("Phrase", "Mot à retrouver"),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Draft {
    pub method: Method,
    pub subject: String,
    pub title: String,
    pub notes: String,
    pub recap: String,
    pub palette: crate::composer::Style,
    pub hand: bool,
    pub hide: bool,
    pub reverse: bool,
    pub paper: Paper,
    pub width: f32,
    pub height: f32,
}
impl Default for Draft {
    fn default() -> Self {
        Self {
            method: Method::Cornell,
            subject: String::new(),
            title: String::new(),
            notes: String::new(),
            recap: String::new(),
            palette: PALETTES[0].1,
            hand: false,
            hide: true,
            reverse: false,
            paper: Paper::Blank,
            width: 210. * MM,
            height: 297. * MM,
        }
    }
}
impl Draft {
    pub fn example(&mut self) {
        let (subject, title, notes, recap) = match self.method {
            Method::Cloze => (
                "Français   /   Première",
                "Les figures de style",
                "La ==comparaison== rapproche deux éléments à l’aide d’un mot comme « tel » ou « comme ».
La ==métaphore== rapproche deux éléments sans mot de liaison, par exemple « cette mer de lumière ».
La ==personnification== prête des caractéristiques humaines à un objet ou à une idée.
L’==hyperbole== amplifie une réalité pour la mettre en valeur.
L’==anaphore== répète un mot ou un groupe de mots en début de phrase ou de vers.
L’==oxymore== rapproche deux termes contradictoires, comme dans « un silence assourdissant ».
La ==gradation== ordonne plusieurs termes selon une intensité croissante ou décroissante.",
                "",
            ),
            Method::Cornell => (
                "Physique-chimie   /   Seconde",
                "Le schéma de Lewis",
                "Que montre le schéma ? | Les électrons de ==valence== d’une molécule, regroupés en doublets.
Un doublet liant ? | Deux électrons partagés par deux atomes. On le dessine par **un trait entre les atomes**.
Et un doublet non liant ? | Deux électrons portés par un seul atome. Le trait est placé à côté du symbole.
Duet ou octet ? | L’hydrogène s’entoure de 2 électrons. Le carbone, l’azote et l’oxygène tendent à s’entourer de 8 électrons.
Exemple de l’eau | Dans H₂O, l’oxygène forme deux liaisons O–H et porte deux doublets non liants.
Comment vérifier ? | Je recompte les électrons de valence. Pour H₂O, on en a 6 + 2 × 1 = 8, soit **4 doublets**.",
                "Un trait représente deux électrons. Pour vérifier mon schéma, je compte les doublets puis les électrons autour de chaque atome.",
            ),
            Method::Course => (
                "SVT   /   Seconde",
                "La cellule",
                "Unité du vivant | Tout être vivant est constitué d’une ou de plusieurs ==cellules==.
Membrane plasmique | Elle sépare la cellule de son milieu et contrôle les échanges.
Cytoplasme | Il contient les organites chez les cellules eucaryotes.
Noyau | Chez les eucaryotes, il renferme la majeure partie de l’ADN.
Spécialisation | La forme et les organites d’une cellule sont liés à sa fonction.",
                "Comparer deux cellules en recherchant leurs points communs et leurs différences.",
            ),
            Method::Dates => (
                "Histoire   /   Première",
                "La Révolution française",
                "5 mai 1789 | Ouverture des États généraux à Versailles.
20 juin 1789 | Serment du Jeu de paume.
14 juillet 1789 | Prise de la Bastille à Paris.
4 août 1789 | Abolition des privilèges.
26 août 1789 | Déclaration des droits de l’homme et du citoyen.
21 septembre 1792 | La Convention abolit la royauté.",
                "En trois ans, la France passe de la monarchie absolue à la République.",
            ),
            Method::Cards => (
                "Anglais   /   Vocabulaire",
                "Argumenter à l’oral",
                "however | cependant
moreover | de plus
even though | même si
in my opinion | à mon avis
on the one hand | d’une part
on the other hand | d’autre part
therefore | par conséquent
to sum up | pour résumer",
                "",
            ),
            Method::Errors => (
                "Mathématiques   /   Calcul",
                "Mes pièges en algèbre",
                "(a + b)² = a² + b² | Il manque le double produit. **(a + b)² = a² + 2ab + b²**.
−(x − 3) = −x − 3 | Le signe moins change les deux signes. On obtient **−x + 3**.
x² = 9 donc x = 3 | Il y a deux solutions réelles, **3 et −3**.
2(x + 4) = 2x + 4 | Je distribue le facteur à chaque terme. Le résultat est **2x + 8**.",
                "Avant de valider une égalité, je la teste avec des valeurs simples.",
            ),
            Method::Formulas => (
                "Physique-chimie   /   Électricité",
                "Les circuits électriques",
                "U = R × I | Pour une résistance de 20 Ω traversée par 0,2 A, la tension est de **4 V**.
P = U × I | Sous une tension continue de 12 V, un appareil parcouru par un courant de 2 A reçoit **24 W**.
E = P × Δt | À puissance constante, 24 W pendant 10 s correspondent à **240 J**.",
                "Convertir les grandeurs dans les bonnes unités avant le calcul.",
            ),
        };
        self.subject = subject.into();
        self.title = title.into();
        self.notes = notes.into();
        self.recap = recap.into();
    }

    pub fn build(&self, p: &Painter) -> Result<Document, String> {
        if self.width < 250. || self.height < 250. {
            return Err("Utilise une page d’au moins 67 mm de côté.".into());
        }
        if self.notes.trim().is_empty() {
            return Err("Ajoute tes notes pour voir la fiche.".into());
        }
        if self.notes.len() + self.subject.len() + self.title.len() + self.recap.len() > 120_000
            || self.notes.lines().filter(|s| !s.trim().is_empty()).count() > 500
        {
            return Err(
                "Utilise plusieurs fiches pour plus de 500 lignes ou 120 Ko de notes.".into(),
            );
        }
        let mut doc = Document::new(
            if self.title.trim().is_empty() {
                self.method.name()
            } else {
                self.title.trim()
            },
            self.width,
            self.height,
        );
        let style = self.palette;
        let (accent, wash) = (style.accent, style.wash);
        let k = (self.width / 680.).clamp(0.77, 1.12);
        let margin = 38. * k;
        let w = self.width - 2. * margin;
        let mut header = Vec::new();
        let text = |x: f32,
                    y: f32,
                    width: f32,
                    s: &str,
                    size: f32,
                    color: Rgba,
                    bold: bool,
                    fill: Option<Rgba>,
                    pad: f32| {
            let mut t = TextProps::new(s, SANS, size * k, color);
            t.bold = bold;
            t.fill = fill;
            t.padding = pad * k;
            t.radius = 8. * k;
            t.mark = style.mark;
            t.line_height = 1.4;
            let mut el = Element::new(x, y, width, 1., Kind::Text(t));
            el.h = measure(p, &el).ceil() + 1.;
            el
        };
        let subject = if self.subject.trim().is_empty() {
            self.method.name()
        } else {
            self.subject.trim()
        };
        let tag = text(
            margin,
            margin,
            w - 90. * k,
            &subject.to_uppercase(),
            12.,
            accent,
            true,
            None,
            0.,
        );
        let mut y = margin + tag.h + 6. * k;
        header.push(tag);
        let mut title = text(margin, y, w, &doc.title, 32., INK, true, None, 0.);
        if self.hand {
            if let Kind::Text(t) = &mut title.kind {
                t.font = "Playwrite FR Moderne".into();
                t.bold = false;
                t.size = 25. * k;
                t.line_height = 1.9;
            }
            title.h = measure(p, &title).ceil() + 3.;
        }
        y += title.h + 10. * k;
        header.push(title);
        header.push(line(margin, y, w, 0., style.mark, 3. * k));
        y += 15. * k;
        let split = matches!(
            self.method,
            Method::Cornell | Method::Dates | Method::Errors | Method::Formulas
        );
        let col = w * match self.method {
            Method::Dates => 0.29,
            Method::Errors => 0.39,
            _ => 0.34,
        };
        let gutter = 18. * k;
        if split {
            let (a, b) = self.method.labels();
            header.push(text(
                margin,
                y,
                col,
                &a.to_uppercase(),
                11.5,
                accent,
                true,
                None,
                0.,
            ));
            header.push(text(
                margin + col + gutter,
                y,
                w - col - gutter,
                &b.to_uppercase(),
                11.5,
                accent,
                true,
                None,
                0.,
            ));
            y += 27. * k;
        }
        let start = y;
        let bottom = self.height - margin;
        let mut page = Page::new(Rgba::hex(0xffffff), self.paper);
        let mut rows = Vec::new();
        for (i, raw) in self.notes.lines().enumerate() {
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }
            let (mut a, mut b) = pair(raw);
            if self.reverse && self.method == Method::Cards && !a.is_empty() {
                std::mem::swap(&mut a, &mut b)
            }
            let mut row = Vec::new();
            let number = format!("{:02}", rows.len() + 1);
            let key = if a.is_empty() { number.as_str() } else { a };
            let mut answer = match self.method {
                Method::Cloze => {
                    let mut sentence = text(margin, 0., w, raw, 18., INK, false, Some(wash), 14.);
                    sentence.cloze = sentence.has_highlights();
                    sentence
                }
                Method::Course | Method::Cards => {
                    let card = self.method == Method::Cards;
                    let mut q = text(margin, 0., w, key, 17., accent, true, Some(wash), 9.);
                    if card {
                        if let Kind::Text(t) = &mut q.kind {
                            t.align = Align::Center
                        }
                    }
                    let yy = q.h + 4. * k;
                    row.push(q);
                    let mut ans = text(
                        margin,
                        yy,
                        w,
                        b,
                        16.,
                        INK,
                        false,
                        None,
                        if card { 6. } else { 4. },
                    );
                    if card {
                        if let Kind::Text(t) = &mut ans.kind {
                            t.align = Align::Center
                        }
                    }
                    ans
                }
                method => {
                    let error = method == Method::Errors;
                    let left = if error { PALETTES[2].1 } else { style };
                    let dates = method == Method::Dates;
                    let q = text(
                        margin,
                        0.,
                        col,
                        key,
                        if dates { 14.5 } else { 16. },
                        left.accent,
                        true,
                        (!dates).then_some(left.wash),
                        if dates { 5. } else { 10. },
                    );
                    row.push(q);
                    text(
                        margin + col + gutter,
                        0.,
                        w - col - gutter,
                        b,
                        16.,
                        INK,
                        false,
                        None,
                        if dates { 5. } else { 8. },
                    )
                }
            };
            answer.quiz = self.hide && (self.method != Method::Cloze || answer.cloze);
            row.push(answer);
            let h = row.iter().map(|e| e.y + e.h).fold(0., f32::max);
            if self.method == Method::Dates {
                let cx = margin + col + gutter / 2.;
                row.insert(0, line(cx, 0., 0., h, style.mark, 2. * k));
                row.push(circle(cx, 15. * k, 5. * k, Some(accent), None));
            }
            if split {
                row.push(line(margin, h + 6. * k, w, 0., Rgba::hex(0xe0e5eb), 1.));
            }
            rows.push((format!("Ligne {}", i + 1), row, h + 8. * k, false));
        }
        if self.method == Method::Cloze
            && self.hide
            && !rows.iter().any(|(_, r, _, _)| r.iter().any(|e| e.quiz))
        {
            return Err(
                "Entoure au moins un mot de deux signes égal de chaque côté, comme ==ceci==."
                    .into(),
            );
        }
        if !self.recap.trim().is_empty() {
            let mut recap = text(
                margin,
                0.,
                w,
                self.recap.trim(),
                16.,
                INK,
                false,
                Some(wash),
                14.,
            );
            if let Kind::Text(t) = &mut recap.kind {
                t.label = Some("À retenir".into());
                t.accent = Some(accent);
            }
            recap.h = measure(p, &recap).ceil() + 1.;
            recap.quiz = self.hide;
            let height = recap.h;
            rows.push(("Résumé".into(), vec![recap], height, true));
        }
        doc.pages.clear();
        for (label, mut row, height, last) in rows {
            if start + height > bottom {
                return Err(format!(
                    "{label} hors page. Scinde le texte ou raccourcis l’en-tête."
                ));
            }
            if y + height > bottom {
                doc.pages.push(page);
                page = Page::new(Rgba::hex(0xffffff), self.paper);
                y = start;
            }
            if last && !page.elements.is_empty() {
                y = bottom - height;
            }
            let group = (row.len() > 1).then(new_id);
            for el in &mut row {
                el.y += y;
                el.group = group;
            }
            page.elements.extend(row);
            y += height + 12. * k;
        }
        doc.pages.push(page);
        let count = doc.pages.len();
        for (index, page) in doc.pages.iter_mut().enumerate() {
            let id = new_id();
            let mut top = header.clone();
            let mut num = text(
                margin + w - 86. * k,
                margin,
                86. * k,
                &format!("{:02}   /   {:02}", index + 1, count),
                12.,
                MUTED,
                true,
                None,
                0.,
            );
            if let Kind::Text(t) = &mut num.kind {
                t.align = Align::Right;
            }
            top.push(num);
            for e in &mut top {
                e.id = new_id();
                e.group = Some(id);
            }
            page.elements.splice(0..0, top);
            style.tag(&mut page.elements);
        }
        Ok(doc)
    }
}

fn pair(s: &str) -> (&str, &str) {
    for sep in ["\t", "|", " : ", " → "] {
        if let Some((a, b)) = s.split_once(sep) {
            if !a.trim().is_empty() && !b.trim().is_empty() {
                return (a.trim(), b.trim());
            }
        }
    }
    if let Some((q, a)) = s.split_once("? ") {
        if !a.trim().is_empty() {
            return (&s[..q.len() + 1], a.trim());
        }
    }
    ("", s)
}
