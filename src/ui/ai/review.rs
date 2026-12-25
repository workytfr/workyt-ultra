//! La réponse ne conserve aucun accès à l'éditeur. Seul le clic local peut la valider.
use super::*;
use crate::model::Kind as Block;

// Cette empreinte reste locale. Le modèle ne reçoit ni identifiants ni chemins.
pub(super) enum Target {
    Sheet(Box<Document>),
    Text(u64, String),
    Visual(u64, Vec<u8>),
}

impl Target {
    pub(super) fn selected(ed: &Editor) -> Option<Self> {
        let [id] = ed.sel.as_slice() else { return None };
        let e = ed.doc.get(*id)?;
        if e.locked {
            return None;
        }
        match &e.kind {
            Block::Text(t) => Some(Self::Text(*id, t.text.clone())),
            Block::Map(_)
            | Block::Frise(_)
            | Block::Math(_)
            | Block::Geometry(_)
            | Block::Shape(_)
                if e.group.is_none() =>
            {
                Some(Self::Visual(*id, serde_json::to_vec(e).ok()?))
            }
            _ => None,
        }
    }
}

pub(super) fn selection_source(ed: &Editor) -> String {
    let mut parts = vec![ed.selection_text()];
    for e in ed.selected() {
        let data = match &e.kind {
            Block::Map(m) => serde_json::json!({
                "type":"carte","titre":m.title,"annee":m.epoque.as_deref().and_then(|s|s.parse::<i32>().ok()),"fond":m.fond.label(),
                "sans_frontieres":m.epoque.as_deref()==Some(crate::carte::SANS_FRONTIERES),
                "villes":m.pins.iter().take(16).filter(|p|p.symbol!=crate::carte::Symbol::Bataille).map(|p|&p.name).collect::<Vec<_>>(),
                "batailles":m.pins.iter().take(16).filter(|p|p.symbol==crate::carte::Symbol::Bataille).map(|p| {
                    if let Some((site, date)) = p.name.rsplit_once(" · ") {
                        let year = date.parse::<i32>().ok().or_else(||date.strip_suffix(" av. J.-C.")?.parse::<i32>().ok()?.checked_neg());
                        if let Some(year)=year {return serde_json::json!([site,year]);}
                    }
                    serde_json::json!(p.name)
                }).collect::<Vec<_>>(),
                "territoires":m.fills.iter().take(24).map(|a|(crate::carte::area_name(m.fond,&a.code),a.color.to_hex(),&a.label)).collect::<Vec<_>>(),
                "annotations":m.zones.iter().take(10).map(|z|&z.name).collect::<Vec<_>>()
            }),
            Block::Frise(f) => {
                serde_json::json!({"type":"frise","titre":f.titre,"jalons":f.jalons.iter().take(32).map(|j|(j.date,&j.titre,&j.texte)).collect::<Vec<_>>()})
            }
            Block::Math(m) => serde_json::json!({"type":"formule","texte":m.src}),
            Block::Geometry(g) => {
                serde_json::json!({"type":"repere","objets":g.items.iter().map(|it|serde_json::json!({"nom":it.name,"definition":it.def})).collect::<Vec<_>>()})
            }
            Block::Shape(s) => {
                serde_json::json!({"type":"forme","nom":s.shape.label(),"couleur":s.fill.map(|c|c.to_hex())})
            }
            _ => continue,
        };
        parts.push(data.to_string());
    }
    parts.join("\n").trim().into()
}

pub(super) struct Preview {
    design: Option<ai::design::Changes>,
    visual: Option<(u64, Vec<u8>)>,
    doc: Document,
    index: usize,
    replacement: Option<(u64, String, String)>,
    enlarged: bool,
    tokens: Option<ai::usage::Tokens>,
    local: bool,
}

impl Preview {
    pub(super) fn build(
        ui: &Ui,
        ed: &Editor,
        task: Task,
        answer: Answer,
        target: Option<Target>,
        citation: Option<String>,
    ) -> Result<Self, String> {
        if answer.truncated {
            return Err("Réponse incomplète. Essaie une demande plus courte.".into());
        }
        let mut doc = Document::new("Proposition", ed.doc.width, ed.doc.height);
        let mut replacement = None;
        doc.pages = match tasks::parse(task, &answer.text)? {
            Output::Design(d) => {
                let Some(Target::Sheet(original)) = target else {
                    return Err("Cette demande n’autorise pas la modification de la fiche.".into());
                };
                if !ai::design::unchanged(&original, &ed.doc) {
                    return Err("La fiche a changé pendant la génération. Relance la demande sur la dernière version.".into());
                }
                let (doc, changes) = d.propose(*original, ui.painter())?;
                let index = changes.changed.first().copied().unwrap_or(0);
                return Ok(Self {
                    doc,
                    design: Some(changes),
                    visual: None,
                    index,
                    replacement: None,
                    enlarged: false,
                    tokens: answer.tokens,
                    local: false,
                });
            }
            Output::Atelier(plan) => plan.pages(&doc, ui.painter(), citation)?,
            Output::Text(t) => {
                let Some(Target::Text(id, original)) = &target else {
                    return Err("Pour réécrire un passage, choisis « Ma sélection » et un seul bloc de texte modifiable.".into());
                };
                replacement = Some((*id, original.clone(), t.clone()));
                flow::pages(&doc, ui.painter(), &[Piece::Body(t)])
            }
            Output::Pieces(mut pieces) => {
                if pieces.len() > 160 {
                    return Err("Trop de blocs dans cette réponse.".into());
                }
                if let Some(c) = citation {
                    let at = pieces
                        .iter()
                        .take_while(|p| matches!(p, Piece::Title(_)))
                        .count();
                    pieces.insert(at, Piece::Caption(c));
                }
                flow::pages(&doc, ui.painter(), &pieces)
            }
        };
        if doc.pages.is_empty()
            || doc.pages.len() > 24
            || doc.pages.iter().any(|p| {
                p.elements.is_empty()
                    || p.elements.iter().any(|e| {
                        let b = e.bounds();
                        !b.is_finite()
                            || b.left() < -0.1
                            || b.right() > doc.width + 0.1
                            || b.top() < -0.1
                            || b.bottom() > doc.height + 0.1
                    })
            })
        {
            return Err(
                "La proposition dépasse les limites de la page. Demande des blocs plus courts."
                    .into(),
            );
        }
        let visual = match target {
            Some(Target::Visual(id, snapshot))
                if doc.pages.len() == 1
                    && doc.pages[0].elements.len() == 1
                    && ed.doc.get(id).is_some_and(|e| {
                        std::mem::discriminant(&e.kind)
                            == std::mem::discriminant(&doc.pages[0].elements[0].kind)
                    }) =>
            {
                Some((id, snapshot))
            }
            _ => None,
        };
        Ok(Self {
            design: None,
            visual,
            doc,
            index: 0,
            replacement,
            enlarged: false,
            tokens: answer.tokens,
            local: false,
        })
    }

    pub(super) fn hedjaz(ui: &Ui, ed: &Editor) -> Result<Self, String> {
        let mut preview = Self::build(
            ui,
            ed,
            Task::Assistant,
            Answer {
                text: ai::atelier::HEDJAZ.into(),
                truncated: false,
                tokens: None,
            },
            None,
            None,
        )?;
        preview.local = true;
        Ok(preview)
    }

    pub(super) fn can_replace(&self, ed: &Editor) -> bool {
        if let Some((id, snapshot)) = &self.visual {
            return ed.doc.get(*id).is_some_and(|e| {
                !e.locked && serde_json::to_vec(e).as_ref().ok() == Some(snapshot)
            });
        }
        self.replacement.as_ref().is_some_and(|(id, original, _)| {
            ed.doc
                .get(*id)
                .is_some_and(|e| !e.locked && matches!(&e.kind,Block::Text(t) if t.text==*original))
        })
    }

    pub(super) fn apply(self, ed: &mut Editor, now: f64, replace: bool) -> Result<String, String> {
        if ed.doc.width != self.doc.width
            || ed.doc.height != self.doc.height
            || ed.editing.is_some()
        {
            return Err(
                "Le format a changé ou tu écris encore. Termine ta saisie et réessaie.".into(),
            );
        }
        if let Some(change) = self.design {
            if !ai::design::unchanged(&change.original, &ed.doc) {
                return Err("Cette fiche a changé depuis l’aperçu. Relance la demande pour conserver tes dernières modifications.".into());
            }
            ed.checkpoint();
            ed.doc.pages = self.doc.pages;
            ed.doc.margin = self.doc.margin;
            ed.page = self.index.min(ed.doc.pages.len() - 1);
            ed.scroll_to_page(ed.page);
            ed.touched(now);
            return Ok("Mise en page appliquée. Ctrl+Z pour tout annuler.".into());
        }
        if replace {
            if !self.can_replace(ed) {
                return Err("Le bloc a changé. Aucun texte remplacé.".into());
            }
            if let Some((id, _)) = self.visual {
                ed.sel = vec![id];
                ed.map_edit = None;
                ed.edit_selected(now, |e| e.kind = self.doc.pages[0].elements[0].kind.clone());
                return Ok("Visuel remplacé. Ctrl+Z pour annuler.".into());
            }
            let (id, _, new_text) = self.replacement.unwrap();
            ed.sel = vec![id];
            ed.edit_selected(now, |e| {
                if let Block::Text(t) = &mut e.kind {
                    t.text.clone_from(&new_text)
                }
            });
            return Ok("Texte remplacé. Ctrl+Z pour annuler.".into());
        }
        let n = self.doc.pages.len();
        let review = self
            .doc
            .pages
            .iter()
            .any(|p| p.elements.iter().any(|e| e.quiz));
        ed.insert_pages(self.doc.pages, now);
        let mut message = if n == 1 {
            "Une page insérée.".into()
        } else {
            format!("{n} pages insérées.")
        };
        if review {
            message.push_str(" Clique sur « Réviser » pour t’entraîner.");
        }
        message.push_str(" Ctrl+Z pour annuler.");
        Ok(message)
    }

    fn shown(&self) -> &Document {
        self.design
            .as_ref()
            .filter(|d| d.before)
            .map_or(&self.doc, |d| &d.original)
    }
    fn pager(&mut self, ui: &mut Ui) {
        if let Some(change) = &mut self.design {
            if let Some(i) = widgets::segmented(
                ui,
                "design-comparison",
                &[
                    (ph::CLOCK_COUNTER_CLOCKWISE, "Avant", "Fiche d’origine"),
                    (ph::SPARKLE, "Après", "Proposition"),
                ],
                usize::from(!change.before),
            ) {
                change.before = i == 0;
            }
        }
        let n = self.shown().pages.len();
        self.index = self.index.min(n - 1);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.index > 0, egui::Button::new(ph::CARET_LEFT))
                .clicked()
            {
                self.index -= 1;
            }
            ui.label(
                RichText::new(format!("Page {} / {n}", self.index + 1)).font(theme::semibold(12.)),
            );
            if ui
                .add_enabled(self.index + 1 < n, egui::Button::new(ph::CARET_RIGHT))
                .clicked()
            {
                self.index += 1;
            }
        });
    }

    fn paint(&self, ui: &mut Ui, art: &mut ArtCache, height: f32) -> egui::Response {
        let size = vec2(ui.available_width(), height);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        crate::ui::side::paint_page(ui.painter(), art, self.shown(), self.index, rect.shrink(3.));
        response
    }

    pub(super) fn show(&mut self, ui: &mut Ui, art: &mut ArtCache, ed: &mut Editor) -> Choice {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if self.local {
                    "Modèle du Hedjaz"
                } else {
                    "Aperçu de l’IA"
                })
                .font(theme::semibold(15.))
                .color(theme::INK),
            );
            if widgets::icon_btn(ui, ph::CORNERS_OUT, "Agrandir l’aperçu", false).clicked() {
                self.enlarged = true;
            }
        });
        if !self.local {
            consumption::response(ui, self.tokens);
        }
        self.pager(ui);
        if self
            .paint(ui, art, 230.)
            .on_hover_text("Agrandir l’aperçu")
            .clicked()
        {
            self.enlarged = true;
        }
        if self.enlarged {
            let ctx = ui.ctx().clone();
            let r = egui::Modal::new(egui::Id::new("ai-large-preview")).show(&ctx, |ui| {
                let screen = ui.ctx().content_rect();
                ui.set_width((screen.width() - 90.).clamp(200., 990.));
                ui.horizontal(|ui| {
                    self.pager(ui);
                    if widgets::ghost(ui, ph::X, "Fermer").clicked() {
                        self.enlarged = false;
                    }
                });
                self.paint(ui, art, (screen.height() - 125.).max(160.));
            });
            if r.should_close() {
                self.enlarged = false;
            }
        }
        let replace = self.can_replace(ed);
        let msg = if let Some(change) = &self.design {
            let n = change.changed.len();
            let mut status = if n == 1 {
                "1 page modifiée".to_string()
            } else {
                format!("{n} pages modifiées")
            };
            if change.original.pages.len() != self.doc.pages.len() {
                status.push_str(&format!(
                    " · {} → {} pages",
                    change.original.pages.len(),
                    self.doc.pages.len()
                ));
            }
            if change.skipped > 0 {
                status.push_str(&format!(". Faute de place ou en présence de blocs protégés, la disposition d’origine est conservée sur {} {}.",change.skipped, if change.skipped==1{"page"}else{"pages"}));
            }
            status
        } else if replace && self.visual.is_some() {
            "Remplace le visuel d’origine, y compris ses annotations. Sa position et son cadre restent identiques.".into()
        } else if replace {
            "Remplace uniquement le texte du bloc d’origine.".into()
        } else if self.replacement.is_some() || self.visual.is_some() {
            "Le bloc a changé ou est verrouillé. Seul l’ajout sur une nouvelle page est proposé."
                .into()
        } else if ed.doc.pages.len() == 1 && ed.doc.pages[0].elements.is_empty() {
            "Remplit la fiche vierge.".into()
        } else {
            format!(
                "Ajout après la page {}. Tes blocs sont conservés.",
                ed.page + 1
            )
        };
        ui.label(RichText::new(msg).color(theme::INK2).size(12.));
        let mut choice = Choice::Wait;
        ui.horizontal(|ui| {
            if ui
                .add_enabled_ui(!self.design.as_ref().is_some_and(|d| d.before), |ui| {
                    widgets::ultra(
                        ui,
                        ph::CHECK,
                        if self.design.is_some() {
                            "Appliquer"
                        } else if replace {
                            "Remplacer"
                        } else {
                            "Insérer"
                        },
                    )
                    .clicked()
                })
                .inner
            {
                choice = Choice::Apply(replace);
            }
            if widgets::ghost(ui, ph::X, "Refuser").clicked() {
                choice = Choice::Discard;
            }
        });
        if replace && ui.small_button("Ajouter sur une nouvelle page").clicked() {
            choice = Choice::Apply(false);
        }
        if let Some((_, old, new)) = &self.replacement {
            ui.collapsing("Comparer les textes", |ui| {
                ui.strong("Avant");
                ui.label(old.as_str());
                ui.strong("Proposition");
                ui.label(new.as_str());
            });
        }
        ui.label(
            RichText::new("Vérifie le contenu avant de valider. Rien n’a encore été modifié.")
                .size(11.)
                .color(theme::MUTED),
        );
        choice
    }
}

pub(super) enum Choice {
    Wait,
    Discard,
    Apply(bool),
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blank() -> Editor {
        Editor::new(Document::new("Test", 794., 1123.), None)
    }
    fn build(ed: &Editor, raw: &str) -> Result<Preview, String> {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut r = None;
        ctx.run_ui(Default::default(), |ui| {
            r = Some(Preview::build(
                ui,
                ed,
                Task::Assistant,
                Answer {
                    text: raw.to_owned(),
                    truncated: false,
                    tokens: None,
                },
                None,
                None,
            ));
        })
        .textures_delta
        .clear();
        r.unwrap()
    }
    #[test]
    fn carte_hedjaz_et_export() {
        let req=Request{ task:Task::Assistant,level:2,count:10,source:String::new(),title_hint:String::new(),max_source:60000,
            extra:"Je voudrais que tu mettes les ville de koreeich, et les battailes de l'époque 600 ans apres jc, je veux une carte informatif des lieux et bateille".into() };
        let prompt = tasks::prompts(&req).1;
        assert!(prompt.contains(ai::atelier::HEDJAZ));
        let mut ed = blank();
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut result = None;
        ctx.run_ui(Default::default(), |ui| {
            let mut preview = Preview::hedjaz(ui, &ed).unwrap();
            assert!(preview.local && !ed.dirty);
            preview.doc.title = "Les Quraych et les débuts de l’islam".into();
            if let Some(path) = std::env::var_os("WORKYT_TEST_HEDJAZ") {
                let folder = std::path::PathBuf::from(path);
                std::fs::write(folder.join("hedjaz.wkt"), preview.doc.to_json()).unwrap();
                for (i, page) in preview.doc.pages.iter().enumerate() {
                    let svg = crate::export::page_svg(ui.painter(), &preview.doc, page, false);
                    crate::export::rasterize(&svg, 1., &crate::fonts::export_db())
                        .unwrap()
                        .save_png(folder.join(format!("hedjaz-{i}.png")))
                        .unwrap();
                }
            }
            result = Some(preview);
        })
        .textures_delta
        .clear();
        let preview = result.unwrap();
        let restored = Document::from_json(&preview.doc.to_json()).unwrap();
        let map = restored
            .pages
            .iter()
            .flat_map(|p| &p.elements)
            .find_map(|e| {
                if let Block::Map(m) = &e.kind {
                    Some(m)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(map.epoque.as_deref(), Some(crate::carte::SANS_FRONTIERES));
        assert_eq!(map.pins.len(), 6);
        assert_eq!(
            map.pins
                .iter()
                .filter(|p| p.symbol == crate::carte::Symbol::Bataille)
                .count(),
            3
        );
        assert!(crate::carte::area_at(map, [39.6, 24.5]).is_none());
        let svg = crate::carte::svg(map, 690., 590., 1);
        for name in [
            "La Mecque",
            "Médine",
            "Badr · 624",
            "Uhud · 625",
            "Fossé · 627",
        ] {
            assert!(svg.contains(name));
        }
        assert!(!svg.contains("Arabie saoudite"));
        let before = ed.doc.to_json();
        preview.apply(&mut ed, 1., false).unwrap();
        ed.undo(2.);
        assert_eq!(before, ed.doc.to_json());
    }

    #[test]
    fn periode_sans_frontieres_et_noms_alternatifs() {
        let ed = blank();
        let preview=build(&ed,r#"{"actions":[{"type":"carte","fond":"Moyen-Orient","titre":"Hedjaz","annee":600,"villes":["Mecca","Yathrib"],"batailles":[["Ouhoud",625],["Khandaq",627]]}]}"#).unwrap();
        let Block::Map(m) = &preview.doc.pages[0].elements[0].kind else {
            panic!()
        };
        assert_eq!(m.pins[0].name, "La Mecque");
        assert_eq!(m.pins[1].name, "Médine");
        assert!(m.view.is_some());
        for raw in [
            r##"{"actions":[{"type":"carte","titre":"test","fond":"Monde","sans_frontieres":true,"territoires":[["France","#ffffff","a"]]}]}"##,
            r#"{"actions":[{"type":"carte","titre":"test","fond":"Monde","batailles":[["Badr",0]]}]}"#,
            r#"{"actions":[{"type":"carte","titre":"test","fond":"Monde","villes":["Médin"]}]}"#,
        ] {
            assert!(build(&ed, raw).is_err());
        }
        assert!(build(&ed, r#"{"actions":[]}"#)
            .err()
            .unwrap()
            .contains("aucun bloc"));
        let many =
            serde_json::json!({"actions":vec![serde_json::json!({"type":"page"});37]}).to_string();
        assert!(build(&ed, &many).err().unwrap().contains("37 blocs"));
    }

    #[test]
    fn format_ferme_et_refus_atomique() {
        let ed = blank();
        let before = ed.doc.to_json();
        for raw in [
            r#"{"actions":[{"type":"texte","texte":"test"},{"type":"supprimer"}]}"#,
            r#"{"actions":[{"type":"texte","texte":"test","path":"secret"}]}"#,
            r#"{"actions":[{"type":"page","url":"https://example.com"}]}"#,
            r#"{"actions":[{"type":"reecrire","texte":"test"}]}"#,
            r#"{"actions":[{"type":"tableau","lignes":[["a","b"],["x"]]}]}"#,
            r#"{"actions":[{"type":"repere","points":[[0,0]],"segments":[[0,128]]}]}"#,
            r#"{"actions":[{"type":"carte","titre":"Europe","fond":"Europe","annee":1916}]}"#,
            r#"{"actions":[{"type":"texte","texte":"texte\u202e"}]}"#,
            r#"{"actions":[{"type":"code","source":"test"}]}"#,
            r#"{"actions":[{"type":"titre","texte":"test"}]}{"actions":[]}"#,
        ] {
            assert!(build(&ed, raw).is_err(), "{raw}");
        }
        assert_eq!(ed.doc.to_json(), before);
        assert!(!ed.dirty && !ed.can_undo());
    }
    #[test]
    fn carte_atlas_et_frise_modifiables_apres_validation() {
        let mut ed = blank();
        let before = ed.doc.to_json();
        let raw = r##"{"palette":"iris","papier":"points","actions":[
            {"type":"titre","texte":"L’Europe en 1914"},
            {"type":"carte","titre":"Les alliances","fond":"Europe","annee":1914,"territoires":[["France","#3377ee","Entente"],["Empire allemand","#cc3333","Empires centraux"],["Autriche-Hongrie","#cc3333","Empires centraux"]],"villes":["Paris","Berlin"],"fleches":[["Berlin","Paris"]]},
            {"type":"frise","titre":"La guerre","jalons":[[1918,"Armistice"],[1914,"Début"]]},
            {"type":"carte_memoire","question":"Date ?","reponse":"1918"}
        ]}"##;
        let preview = build(&ed, raw).unwrap();
        assert_eq!(ed.doc.to_json(), before);
        assert!(!ed.dirty);
        preview.apply(&mut ed, 1., false).unwrap();
        let d = Document::from_json(&ed.doc.to_json()).unwrap();
        let els = d.pages.iter().flat_map(|p| &p.elements).collect::<Vec<_>>();
        assert!(els.iter().any(|e|matches!(&e.kind,Block::Map(m) if m.fills.len()>=3 && m.pins.len()==2 && m.zones[0].arrow)));
        assert!(els
            .iter()
            .any(|e| matches!(&e.kind,Block::Frise(f) if f.jalons[0].date==1914.)));
        assert_eq!(ed.quiz_total(), 1);
        ed.undo(2.);
        assert_eq!(ed.doc.to_json(), before);
    }
    #[test]
    fn remplacement_uniquement_sur_le_visuel_autorise() {
        let mut ed = blank();
        let el = crate::ui::presets::shape(ShapeKind::Triangle);
        let id = el.id;
        ed.add(el, 0.);
        let before = ed.doc.to_json();
        assert!(selection_source(&ed).contains("Triangle"));
        let ctx = egui::Context::default();
        let mut preview = None;
        ctx.run_ui(Default::default(), |ui| {
            let ans = Answer {
                text: r##"{"actions":[{"type":"forme","nom":"rond","couleur":"#9900ee"}]}"##.into(),
                truncated: false,
                tokens: None,
            };
            preview = Some(
                Preview::build(ui, &ed, Task::Assistant, ans, Target::selected(&ed), None).unwrap(),
            );
        })
        .textures_delta
        .clear();
        let preview = preview.unwrap();
        assert_eq!(before, ed.doc.to_json());
        assert!(preview.can_replace(&ed));
        ed.doc.get_mut(id).unwrap().locked = true;
        assert!(!preview.can_replace(&ed));
        ed.doc.get_mut(id).unwrap().locked = false;
        preview.apply(&mut ed, 1., true).unwrap();
        assert!(
            matches!(&ed.doc.get(id).unwrap().kind,Block::Shape(s) if s.shape==ShapeKind::Ellipse)
        );
        ed.undo(2.);
        assert_eq!(ed.doc.to_json(), before);
    }
    #[test]
    fn circuit_et_qcm() {
        let mut ed = blank();
        let p=build(&ed,r#"{"actions":[{"type":"circuit","nom":"serie"},{"type":"qcm","question":"Unité ?","choix":["V","A"],"indice":1,"explication":"Ampère"}]}"#).unwrap();
        p.apply(&mut ed, 1., false).unwrap();
        assert!(matches!(
            &ed.doc.pages[0].elements[0].kind,
            Block::Circuit(_)
        ));
        assert_eq!(ed.quiz_total(), 1);
    }
    #[test]
    fn atelier_maths_et_compositions() {
        let mut ed = blank();
        let raw = r#"{"actions":[
            {"type":"formule","latex":"f(x)=x^2"},
            {"type":"repere","fonction":"x^2","points":[[0,0],[2,4]],"segments":[[0,1]]},
            {"type":"tableau","lignes":[["x","y"],["2","4"]]},
            {"type":"page"},
            {"type":"carte_mentale","centre":"Fonctions","branches":["Tableau","Courbe","Image","Antécédent"]},
            {"type":"schema","nom":"eau"},
            {"type":"exercice","question":"2 au carré ?","reponse":"4"}
        ]}"#;
        let preview = build(&ed, raw).unwrap();
        preview.apply(&mut ed, 1., false).unwrap();
        assert!(ed.doc.pages.len() >= 2);
        assert!(ed.doc.pages[0]
            .elements
            .iter()
            .any(|e| matches!(e.kind, Block::Geometry(_))));
        assert_eq!(
            ed.doc.pages[0]
                .elements
                .iter()
                .filter(|e| e.table_row.is_some())
                .count(),
            4
        );
        assert_eq!(ed.quiz_total(), 1);
    }
}
