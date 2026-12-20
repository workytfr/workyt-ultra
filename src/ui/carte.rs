//! Panneau « Cartes » : choisir un fond, puis, la carte sélectionnée, y placer des lieux par
//! leur nom, colorier des pays ou des régions et dessiner des zones.

use super::widgets;
use crate::art::ArtCache;
use crate::carte::{self, Fond, MapProps};
use crate::editor::{Editor, MapEdit, MapTool};
use crate::model::*;
use crate::theme;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
};
use egui_phosphor::regular as ph;

/// Nouvelle carte, à la largeur d'une colonne de texte.
pub fn new_element(fond: Fond) -> Element {
    let m = MapProps::new(fond);
    let w = 600.0;
    let h = (w / m.aspect()).clamp(260.0, 640.0);
    Element::new(0.0, 0.0, w, h, Kind::Map(m))
}

#[derive(Default)]
pub struct State {
    pub query: String,
}

fn eyebrow(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(24.0, 10.0), Sense::hover());
        ui.painter().line_segment(
            [r.left_center(), r.right_center()],
            Stroke::new(1.0, theme::INK.gamma_multiply(0.35)),
        );
        ui.label(
            RichText::new(text.to_uppercase())
                .font(theme::mono(10.5))
                .color(theme::INK.gamma_multiply(0.6)),
        );
    });
    ui.add_space(4.0);
}

pub fn panel(ui: &mut Ui, st: &mut State, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    let selected = (ed.sel.len() == 1)
        .then(|| ed.sel[0])
        .filter(|id| matches!(ed.doc.get(*id).map(|e| &e.kind), Some(Kind::Map(_))));
    if ed
        .map_edit
        .as_ref()
        .is_some_and(|me| Some(me.id) != selected)
    {
        ed.map_edit = None;
    }
    match selected {
        Some(id) => edit(ui, st, ed, art, id, now),
        None => gallery(ui, ed, art, now),
    }
}

fn gallery(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    ui.label(RichText::new("Choisis un fond : tu pourras ensuite placer des villes par leur nom (même anciennes : Lutèce, Byzance…), colorier des pays et dessiner des zones.").color(theme::INK2).size(12.5));
    let col = (ui.available_width() - 10.0) / 2.0;
    for (group, fonds) in [
        ("Monde et continents", &Fond::ALL[..7]),
        ("Histoire", &Fond::ALL[7..9]),
        ("France", &Fond::ALL[9..]),
    ] {
        eyebrow(ui, group);
        egui::Grid::new(("fonds", group))
            .spacing(vec2(10.0, 10.0))
            .show(ui, |ui| {
                for (i, f) in fonds.iter().enumerate() {
                    let m = MapProps::new(*f);
                    let h = col / m.aspect().clamp(1.0, 1.9);
                    ui.vertical(|ui| {
                        let (r, resp) = ui.allocate_exact_size(vec2(col, h), Sense::click());
                        let px = col * ui.ctx().pixels_per_point();
                        if let Some(tex) = art.map(ui.ctx(), &m, 600.0, 600.0 * h / col, px) {
                            let p = ui.painter();
                            p.image(
                                tex.id(),
                                r,
                                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                            if resp.hovered() {
                                p.rect_stroke(
                                    r,
                                    12.0,
                                    Stroke::new(2.0, theme::INK.gamma_multiply(0.18)),
                                    StrokeKind::Outside,
                                );
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                        }
                        ui.label(
                            RichText::new(f.label())
                                .font(theme::semibold(12.0))
                                .color(theme::INK),
                        );
                        if resp.clicked() {
                            let mut e = new_element(*f);
                            e.h = e.w * h / col;
                            ed.add(e, now);
                        }
                    });
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
    }
}

fn with_map(ed: &mut Editor, id: u64, now: f64, checkpoint: bool, f: impl FnOnce(&mut MapProps)) {
    if checkpoint {
        ed.checkpoint();
    }
    if let Some(Element {
        kind: Kind::Map(m), ..
    }) = ed.doc.get_mut(id)
    {
        f(m);
    }
    ed.touched(now);
}

fn palette(ui: &mut Ui, current: Rgba) -> Option<Rgba> {
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (hex, name) in carte::PALETTE {
            let c = Rgba::hex(hex);
            if widgets::swatch_dot(ui, c.to_egui(), ("map-pal", hex), c == current)
                .on_hover_text(name)
                .clicked()
            {
                out = Some(c);
            }
        }
        if let Some(c) = super::colors::more(ui, current, "Couleur de la carte") {
            out = Some(c);
        }
    });
    out
}

fn edit(ui: &mut Ui, st: &mut State, ed: &mut Editor, art: &mut ArtCache, id: u64, now: f64) {
    let Some(Element {
        kind: Kind::Map(m), ..
    }) = ed.doc.get(id)
    else {
        return;
    };
    let mut m = m.clone();

    ui.label(
        RichText::new("Carte")
            .font(theme::display(22.0))
            .color(theme::INK),
    );
    // Titre
    let mut title = m.title.clone();
    let resp = ui.add(
        egui::TextEdit::singleline(&mut title)
            .hint_text("Titre (ex. L'Empire romain en 117)")
            .desired_width(ui.available_width() - 8.0),
    );
    if resp.gained_focus() {
        ed.checkpoint();
    }
    if resp.changed() {
        with_map(ed, id, now, false, |x| x.title = title.clone());
    }

    // Outils
    eyebrow(ui, "Sur la carte");
    let tool = ed.map_edit.as_ref().map(|me| me.tool);
    let color = ed
        .map_edit
        .as_ref()
        .map(|me| me.color)
        .unwrap_or(Rgba::hex(0xFF6A1A));
    let items = [
        (ph::CURSOR, "Déplacer", "Sélectionner et déplacer la carte"),
        (
            ph::MAP_PIN,
            "Point",
            "Clique sur la carte : un point nommé d'après le lieu le plus proche",
        ),
        (
            ph::PAINT_BUCKET,
            "Colorier",
            "Clique sur un pays ou une région pour le colorier (re-clique pour l'effacer)",
        ),
        (
            ph::POLYGON,
            "Zone",
            "Clique pour poser les sommets, double-clic ou Entrée pour fermer la zone",
        ),
        (
            ph::ARROW_BEND_UP_RIGHT,
            "Flèche",
            "Choisir une flèche simple, arrondie ou un itinéraire",
        ),
    ];
    let current = match tool {
        None => 0,
        Some(MapTool::Point) => 1,
        Some(MapTool::Colour) => 2,
        Some(MapTool::Zone) => 3,
        Some(MapTool::Arrow) => 4,
    };
    let symbol = ed.map_edit.as_ref().map(|me| me.symbol).unwrap_or_default();
    let pattern = ed
        .map_edit
        .as_ref()
        .map(|me| me.pattern)
        .unwrap_or_default();
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (k, (icon, label, tip)) in items.iter().enumerate() {
            if widgets::ribbon_btn(ui, icon, label, current == k)
                .on_hover_text(*tip)
                .clicked()
            {
                picked = Some(k);
            }
        }
    });
    if let Some(k) = picked.filter(|&k| k != current) {
        let keep = ed.map_edit.clone();
        ed.map_edit = [
            None,
            Some(MapTool::Point),
            Some(MapTool::Colour),
            Some(MapTool::Zone),
            Some(MapTool::Arrow),
        ][k]
            .map(|t| {
                let mut me = MapEdit::new(id, t, color);
                if let Some(old) = keep {
                    me.symbol = old.symbol;
                    me.pattern = old.pattern;
                    me.dashed = old.dashed;
                    me.arrow_style = old.arrow_style;
                    me.arrow_path = old.arrow_path;
                }
                me
            });
    }
    let tool = ed.map_edit.as_ref().map(|me| me.tool);
    if tool.is_some() {
        ui.add_space(6.0);
        if let Some(c) = palette(ui, color) {
            if let Some(me) = ed.map_edit.as_mut() {
                me.color = c;
            }
        }
        if let Some(me) = ed.map_edit.as_mut() {
            match me.tool {
                MapTool::Point => {
                    if let Some(s) = symbol_grid(ui, art, me.symbol, me.color) {
                        me.symbol = s;
                    }
                }
                MapTool::Colour => {
                    if let Some(p) = pattern_grid(ui, art, me.pattern, me.color, false) {
                        me.pattern = p;
                    }
                }
                MapTool::Zone => {
                    if let Some(p) = pattern_grid(ui, art, me.pattern, me.color, false) {
                        me.pattern = p;
                    }
                    widgets::toggle(ui, &mut me.dashed, "Bord en pointillés");
                }
                MapTool::Arrow => {
                    if let Some(st) = arrow_grid(ui, art, me.arrow_style, me.color) {
                        me.arrow_style = st;
                    }
                    widgets::toggle(ui, &mut me.dashed, "Pointillés");
                }
            }
        }
        let selected_arrow = ed
            .map_edit
            .as_ref()
            .and_then(|me| me.selected_arrow)
            .filter(|&i| m.zones.get(i).is_some_and(|z| z.arrow));
        if let Some(i) = selected_arrow {
            ui.horizontal_wrapped(|ui| {
                if widgets::chip(ui, "Terminé", false).clicked() {
                    ed.map_edit.as_mut().unwrap().selected_arrow = None;
                }
                if m.zones[i].pts.len() > 2
                    && widgets::chip(ui, "Redresser", false)
                        .on_hover_text("Retirer les étapes en gardant le départ et l’arrivée")
                        .clicked()
                {
                    ed.straighten_arrow(id, i, now);
                }
            });
        } else if tool == Some(MapTool::Zone) {
            let n = ed.map_edit.as_ref().map_or(0, |me| me.draft.len());
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(n >= 3, |ui| {
                    if widgets::primary(ui, ph::CHECK, "Fermer la zone").clicked() {
                        ed.finish_map_path(now);
                    }
                });
                ui.add_enabled_ui(n > 0, |ui| {
                    if widgets::icon_btn(
                        ui,
                        ph::ARROW_COUNTER_CLOCKWISE,
                        "Retirer le dernier point",
                        false,
                    )
                    .clicked()
                    {
                        if let Some(me) = &mut ed.map_edit {
                            me.draft.pop();
                        }
                    }
                });
                ui.label(format!("{n} pts"));
            });
        }
        let hint = match tool {
            Some(MapTool::Point) => "Clique sur la carte pour poser un point.",
            Some(MapTool::Colour) => "Clique sur un pays ou une région.",
            Some(MapTool::Arrow) if selected_arrow.is_some() => "Tire le point orange pour ajuster la courbe. Tire ailleurs sur le trait pour ajouter un virage.",
            Some(MapTool::Arrow) if ed.map_edit.as_ref().is_some_and(|me| !me.draft.is_empty()) => "Règle le trajet dans le panneau flottant. Entrée valide, Échap annule.",
            Some(MapTool::Arrow) => "Choisis le trajet au-dessus de la carte. Maj permet de partir d’un autre trait.",
            _ => "Clique sur chaque sommet puis sur le premier point pour fermer. Échap pour annuler.",
        };
        ui.label(RichText::new(hint).size(11.5).color(theme::MUTED));
    }

    // Recherche : lieux, pays, régions.
    eyebrow(ui, "Placer ou colorier par le nom");
    let frame = egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.12)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(12, 7));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(ph::MAGNIFYING_GLASS).color(theme::MUTED));
            let w = ui.available_width();
            ui.add(
                egui::TextEdit::singleline(&mut st.query)
                    .hint_text("Paris, Byzance, Italie…")
                    .frame(egui::Frame::NONE)
                    .desired_width(w),
            );
        });
    });
    if !st.query.trim().is_empty() {
        let areas = carte::search_areas(&m, &st.query);
        let places = carte::search_places(&st.query);
        ui.add_space(4.0);
        for (a, _) in areas.iter().take(3) {
            let filled = m.fills.iter().any(|f| f.code == a.code);
            let icon = if filled {
                ph::CHECK_CIRCLE
            } else {
                ph::PAINT_BUCKET
            };
            if result_row(
                ui,
                icon,
                &a.name,
                if filled {
                    "colorié · clic pour retirer"
                } else {
                    "colorier"
                },
                false,
            )
            .clicked()
            {
                let code = a.code.clone();
                with_map(ed, id, now, true, |x| {
                    if let Some(k) = x.fills.iter().position(|f| f.code == code) {
                        x.fills.remove(k);
                    } else {
                        x.fills.push(carte::AreaFill {
                            code,
                            color,
                            label: String::new(),
                            pattern,
                        });
                    }
                });
            }
        }
        for p in places.iter().take(6) {
            if result_row(ui, ph::MAP_PIN, &p.name, &p.detail, p.historic).clicked() {
                let pin = carte::Pin {
                    name: p.name.clone(),
                    lat: p.lat,
                    lon: p.lon,
                    color,
                    symbol,
                };
                with_map(ed, id, now, true, |x| {
                    x.pins.push(pin);
                    // Lieu hors du cadre : on recadre pour le montrer.
                    let v = x.view();
                    if p.lon < v[0] || p.lon > v[2] || p.lat < v[1] || p.lat > v[3] {
                        x.frame_content();
                    }
                });
                st.query.clear();
            }
        }
        if areas.is_empty() && places.is_empty() {
            ui.label(
                RichText::new(
                    "Aucun lieu trouvé. Tu peux aussi le poser à la main avec l'outil Point.",
                )
                .size(11.5)
                .color(theme::MUTED),
            );
        }
    }

    // Fond et cadrage.
    eyebrow(ui, "Fond et cadrage");
    egui::ComboBox::from_id_salt("map-fond")
        .width(ui.available_width() - 12.0)
        .selected_text(m.fond.label())
        .show_ui(ui, |ui| {
            for f in Fond::ALL {
                if ui.selectable_label(m.fond == f, f.label()).clicked() && m.fond != f {
                    with_map(ed, id, now, true, |x| {
                        x.fond = f;
                        x.view = None;
                        x.labels = f.is_france();
                        if f.is_france() {
                            x.epoque = None;
                        }
                        // Les régions coloriées d'un autre fond n'ont plus de sens.
                        x.fills
                            .retain(|fill| carte::find_area(f, &fill.code).is_some());
                    });
                }
            }
        });
    // Les frontières d'une époque (fonds du monde seulement).
    if !m.fond.is_france() {
        ui.add_space(6.0);
        let current = m
            .epoque
            .as_deref()
            .map(carte::epoque_label)
            .unwrap_or("Frontières d'aujourd'hui");
        egui::ComboBox::from_id_salt("map-epoque")
            .width(ui.available_width() - 12.0)
            .height(420.0)
            .selected_text(format!("{}  {}", ph::HOURGLASS_MEDIUM, current))
            .show_ui(ui, |ui| {
                let mut pick: Option<Option<String>> = None;
                if ui
                    .selectable_label(m.epoque.is_none(), "Frontières d'aujourd'hui")
                    .clicked()
                    && m.epoque.is_some()
                {
                    pick = Some(None);
                }
                let neutral = carte::SANS_FRONTIERES;
                if ui
                    .selectable_label(
                        m.epoque.as_deref() == Some(neutral),
                        carte::epoque_label(neutral),
                    )
                    .clicked()
                {
                    pick = Some(Some(neutral.to_owned()));
                }
                for (key, label) in carte::EPOQUES {
                    if ui
                        .selectable_label(m.epoque.as_deref() == Some(key), label)
                        .clicked()
                        && m.epoque.as_deref() != Some(key)
                    {
                        pick = Some(Some(key.to_string()));
                    }
                }
                if let Some(e) = pick {
                    with_map(ed, id, now, true, |x| {
                        let keep = e.as_ref().map(|k| format!("h{k}:"));
                        // Un pays colorié d'une autre époque n'existe pas sur ce fond.
                        x.fills.retain(|fill| {
                            !fill.code.starts_with('h')
                                || keep
                                    .as_ref()
                                    .is_some_and(|k| fill.code.starts_with(k.as_str()))
                        });
                        if e.is_some() {
                            x.labels = true;
                        }
                        x.epoque = e;
                    });
                }
            });
        if m.epoque.as_deref() == Some(carte::SANS_FRONTIERES) {
            ui.label(
                RichText::new(
                    "Place des lieux et des batailles. Choisis une époque pour colorier des États.",
                )
                .size(11.)
                .color(theme::INK2),
            );
        } else if m.epoque.is_some() {
            let mut v = m.tints;
            if widgets::toggle(ui, &mut v, "Teinter chaque État").changed() {
                with_map(ed, id, now, true, |x| x.tints = v);
            }
        }
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let moves: [(&str, &str, Box<dyn Fn(&mut MapProps)>); 8] = [
            (
                ph::MAGNIFYING_GLASS_PLUS,
                "Rapprocher",
                Box::new(|x| x.zoom(0.7)),
            ),
            (
                ph::MAGNIFYING_GLASS_MINUS,
                "Éloigner",
                Box::new(|x| x.zoom(1.4)),
            ),
            (
                ph::ARROW_LEFT,
                "Vers l'ouest",
                Box::new(|x| x.pan(-0.2, 0.0)),
            ),
            (ph::ARROW_RIGHT, "Vers l'est", Box::new(|x| x.pan(0.2, 0.0))),
            (ph::ARROW_UP, "Vers le nord", Box::new(|x| x.pan(0.0, 0.2))),
            (
                ph::ARROW_DOWN,
                "Vers le sud",
                Box::new(|x| x.pan(0.0, -0.2)),
            ),
            (
                ph::CORNERS_IN,
                "Cadrer sur mes lieux et zones",
                Box::new(|x| x.frame_content()),
            ),
            (
                ph::ARROW_COUNTER_CLOCKWISE,
                "Cadrage d'origine",
                Box::new(|x| x.view = None),
            ),
        ];
        for (icon, tip, f) in moves {
            if widgets::icon_btn(ui, icon, tip, false).clicked() {
                with_map(ed, id, now, true, |x| f(x));
            }
        }
    });
    ui.add_space(4.0);
    for (label, get, set) in [
        (
            "Fleuves et lacs",
            m.rivers,
            (|x: &mut MapProps, v| x.rivers = v) as fn(&mut MapProps, bool),
        ),
        ("Noms des pays et régions", m.labels, |x, v| x.labels = v),
        ("Légende", m.legend, |x, v| x.legend = v),
    ] {
        if label == "Noms des pays et régions"
            && m.epoque.as_deref() == Some(carte::SANS_FRONTIERES)
        {
            continue;
        }
        let mut v = get;
        if widgets::toggle(ui, &mut v, label).changed() {
            with_map(ed, id, now, true, |x| set(x, v));
        }
    }

    // Listes.
    if !m.pins.is_empty() {
        eyebrow(ui, &format!("Lieux · {}", m.pins.len()));
        let mut remove = None;
        for (k, p) in m.pins.iter_mut().enumerate() {
            let (changed, dot) = item_row(ui, ("pin", k), p.color, &mut p.name, ed, &mut remove, k);
            if changed {
                let name = p.name.clone();
                with_map(ed, id, now, false, |x| x.pins[k].name = name);
            }
            let mut style = None;
            egui::Popup::menu(&dot)
                .id(egui::Id::new(("pin-style", id, k)))
                .show(|ui| {
                    ui.set_width(250.0);
                    if let Some(c) = palette(ui, p.color) {
                        style = Some((c, p.symbol));
                    }
                    if let Some(s) = symbol_grid(ui, art, p.symbol, p.color) {
                        style = Some((p.color, s));
                    }
                });
            if let Some((c, s)) = style {
                with_map(ed, id, now, true, |x| {
                    x.pins[k].color = c;
                    x.pins[k].symbol = s;
                });
            }
        }
        if let Some(k) = remove {
            with_map(ed, id, now, true, |x| {
                x.pins.remove(k);
            });
        }
    }
    if !m.zones.is_empty() {
        eyebrow(ui, &format!("Zones et flèches · {}", m.zones.len()));
        let mut remove = None;
        for (k, z) in m.zones.iter_mut().enumerate() {
            let (changed, dot) =
                item_row(ui, ("zone", k), z.color, &mut z.name, ed, &mut remove, k);
            if changed {
                let name = z.name.clone();
                with_map(ed, id, now, false, |x| x.zones[k].name = name);
            }
            if z.arrow
                && z.pts.len() >= 2
                && ed.map_edit.as_ref().is_none_or(|me| me.draft.is_empty())
            {
                let active = ed
                    .map_edit
                    .as_ref()
                    .is_some_and(|me| me.selected_arrow == Some(k));
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(26.);
                    if widgets::chip(ui, "Courber", active)
                        .on_hover_text("Ajuster la trajectoire sur la carte")
                        .clicked()
                    {
                        let mut me = MapEdit::new(id, MapTool::Arrow, z.color);
                        me.arrow_style = z.style;
                        me.dashed = z.dashed;
                        me.selected_arrow = Some(k);
                        ed.map_edit = Some(me);
                    }
                    if z.pts.len() > 2
                        && widgets::chip(ui, "Redresser", false)
                            .on_hover_text("Retirer les étapes en gardant le départ et l’arrivée")
                            .clicked()
                    {
                        ed.straighten_arrow(id, k, now);
                    }
                });
            }
            let mut style = None;
            egui::Popup::menu(&dot)
                .id(egui::Id::new(("zone-style", id, k)))
                .show(|ui| {
                    ui.set_width(250.0);
                    let (mut c, mut p, mut d, mut a) = (z.color, z.pattern, z.dashed, z.style);
                    let mut any = false;
                    if let Some(n) = palette(ui, c) {
                        c = n;
                        any = true;
                    }
                    if !z.arrow {
                        if let Some(n) = pattern_grid(ui, art, p, c, false) {
                            p = n;
                            any = true;
                        }
                    } else if let Some(n) = arrow_grid(ui, art, a, c) {
                        a = n;
                        any = true;
                    }
                    any |= widgets::toggle(ui, &mut d, "Pointillés").changed();
                    if any {
                        style = Some((c, p, d, a));
                    }
                });
            if let Some((c, p, d, a)) = style {
                with_map(ed, id, now, true, |x| {
                    x.zones[k].color = c;
                    x.zones[k].pattern = p;
                    x.zones[k].dashed = d;
                    x.zones[k].style = a;
                });
            }
        }
        if let Some(k) = remove {
            with_map(ed, id, now, true, |x| {
                x.zones.remove(k);
            });
            if let Some(me) = ed.map_edit.as_mut() {
                me.selected_arrow =
                    me.selected_arrow
                        .filter(|&i| i != k)
                        .map(|i| if i > k { i - 1 } else { i });
            }
        }
    }
    if !m.fills.is_empty() {
        eyebrow(ui, &format!("Coloriés · {}", m.fills.len()));
        ui.label(
            RichText::new("Écris un nom de légende pour qu'il apparaisse dans la légende.")
                .size(11.0)
                .color(theme::MUTED),
        );
        let mut remove = None;
        for (k, f) in m.fills.iter_mut().enumerate() {
            ui.label(
                RichText::new(carte::area_name(m.fond, &f.code))
                    .font(theme::semibold(12.0))
                    .color(theme::INK2),
            );
            let (changed, dot) =
                item_row(ui, ("fill", k), f.color, &mut f.label, ed, &mut remove, k);
            if changed {
                let label = f.label.clone();
                with_map(ed, id, now, false, |x| x.fills[k].label = label);
            }
            let mut style = None;
            egui::Popup::menu(&dot)
                .id(egui::Id::new(("fill-style", id, k)))
                .show(|ui| {
                    ui.set_width(250.0);
                    if let Some(c) = palette(ui, f.color) {
                        style = Some((c, f.pattern));
                    }
                    if let Some(p) = pattern_grid(ui, art, f.pattern, f.color, false) {
                        style = Some((f.color, p));
                    }
                });
            if let Some((c, p)) = style {
                with_map(ed, id, now, true, |x| {
                    x.fills[k].color = c;
                    x.fills[k].pattern = p;
                });
            }
        }
        if let Some(k) = remove {
            with_map(ed, id, now, true, |x| {
                x.fills.remove(k);
            });
        }
    }
}

fn result_row(ui: &mut Ui, icon: &str, name: &str, detail: &str, historic: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, 10.0, theme::HOVER);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    p.text(
        r.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        icon,
        egui::FontId::proportional(15.0),
        theme::ORANGE,
    );
    let g = p.layout_no_wrap(name.to_string(), theme::semibold(12.5), theme::INK);
    let nw = g.size().x;
    p.galley(pos2(r.left() + 32.0, r.top() + 4.0), g, theme::INK);
    p.text(
        pos2(r.left() + 32.0, r.bottom() - 4.0),
        Align2::LEFT_BOTTOM,
        detail,
        theme::body(10.5),
        theme::MUTED,
    );
    if historic {
        let chip = Rect::from_min_size(pos2(r.left() + 40.0 + nw, r.top() + 5.0), vec2(48.0, 16.0));
        p.rect_filled(chip, 8.0, theme::PAPER2);
        p.text(
            chip.center(),
            Align2::CENTER_CENTER,
            "ancien",
            theme::semibold(9.5),
            theme::INK2,
        );
    }
    resp
}

/// Une ligne : pastille de couleur (clic : style), nom modifiable, bouton supprimer.
/// Rend (nom changé, réponse de la pastille).
fn item_row(
    ui: &mut Ui,
    salt: (&str, usize),
    color: Rgba,
    text: &mut String,
    ed: &mut Editor,
    remove: &mut Option<usize>,
    k: usize,
) -> (bool, egui::Response) {
    let mut changed = false;
    let inner = ui.horizontal(|ui| {
        let (r, dot) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
        if dot.hovered() {
            ui.painter()
                .circle_stroke(r.center(), 9.5, Stroke::new(1.5, theme::BORDER_STRONG));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().circle_filled(r.center(), 7.0, color.to_egui());
        let dot = dot.on_hover_text("Couleur et style");
        let w = ui.available_width() - 34.0;
        let resp = ui.add(
            egui::TextEdit::singleline(text)
                .id_salt(salt)
                .desired_width(w),
        );
        if resp.gained_focus() {
            ed.checkpoint();
        }
        changed = resp.changed();
        if widgets::icon_btn(ui, ph::TRASH, "Supprimer", false).clicked() {
            *remove = Some(k);
        }
        dot
    });
    (changed, inner.inner)
}

/// Allures de flèche (offensive, retraite, migration…).
fn arrow_grid(
    ui: &mut Ui,
    art: &mut ArtCache,
    current: carte::ArrowStyle,
    color: Rgba,
) -> Option<carte::ArrowStyle> {
    let mut out = None;
    ui.add_space(4.0);
    egui::Grid::new(("arrows", color.0))
        .spacing(vec2(4.0, 4.0))
        .show(ui, |ui| {
            for (i, st) in carte::ArrowStyle::ALL.iter().enumerate() {
                let px = (40.0 * ui.ctx().pixels_per_point()) as u32;
                let tex = art
                    .misc(
                        ui.ctx(),
                        &format!("arrow-{st:?}-{}", color.to_hex()),
                        &carte::arrow_icon_svg(*st, color),
                        px,
                    )
                    .map(|t| (t.id(), vec2(40.0, 24.0)));
                if widgets::pick_tile(ui, vec2(62.0, 34.0), ("arrow", *st), *st == current, tex)
                    .on_hover_text(st.label())
                    .clicked()
                {
                    out = Some(*st);
                }
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
    out
}

/// Grille des symboles, rangés par thème (repères, guerre, religions, économie, milieux).
fn symbol_grid(
    ui: &mut Ui,
    art: &mut ArtCache,
    current: carte::Symbol,
    color: Rgba,
) -> Option<carte::Symbol> {
    let mut out = None;
    for (title, syms) in carte::Symbol::GROUPS {
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .font(theme::semibold(11.5))
                .color(theme::INK2),
        );
        if let Some(s) = symbol_row(ui, art, title, syms, current, color) {
            out = Some(s);
        }
    }
    out
}

fn symbol_row(
    ui: &mut Ui,
    art: &mut ArtCache,
    title: &str,
    syms: &[carte::Symbol],
    current: carte::Symbol,
    color: Rgba,
) -> Option<carte::Symbol> {
    let mut out = None;
    egui::Grid::new(("symbols", title, color.0))
        .spacing(vec2(4.0, 4.0))
        .show(ui, |ui| {
            for (i, s) in syms.iter().enumerate() {
                let px = (26.0 * ui.ctx().pixels_per_point()) as u32;
                let tex = art
                    .misc(
                        ui.ctx(),
                        &format!("sym-{s:?}-{}", color.to_hex()),
                        &carte::symbol_icon_svg(*s, color),
                        px,
                    )
                    .map(|t| (t.id(), vec2(26.0, 26.0)));
                if widgets::pick_tile(ui, vec2(36.0, 36.0), ("sym", *s), *s == current, tex)
                    .on_hover_text(s.label())
                    .clicked()
                {
                    out = Some(*s);
                }
                if i % 6 == 5 {
                    ui.end_row();
                }
            }
        });
    out
}

/// Grille des motifs (plein, hachures, points, contour).
fn pattern_grid(
    ui: &mut Ui,
    art: &mut ArtCache,
    current: carte::Pattern,
    color: Rgba,
    _zone: bool,
) -> Option<carte::Pattern> {
    let mut out = None;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for pat in carte::Pattern::ALL {
            let px = (28.0 * ui.ctx().pixels_per_point()) as u32;
            let tex = art
                .misc(
                    ui.ctx(),
                    &format!("pat-{pat:?}-{}", color.to_hex()),
                    &carte::pattern_icon_svg(pat, color),
                    px,
                )
                .map(|t| (t.id(), vec2(28.0, 20.0)));
            if widgets::pick_tile(ui, vec2(38.0, 30.0), ("pat", pat), pat == current, tex)
                .on_hover_text(pat.label())
                .clicked()
            {
                out = Some(pat);
            }
        }
    });
    out
}

/// Cartes d'exemple (démo et captures).
pub fn demo(which: &str) -> Element {
    let pin = |name: &str, lat: f32, lon: f32, c: u32| carte::Pin {
        name: name.into(),
        lat,
        lon,
        color: Rgba::hex(c),
        symbol: Default::default(),
    };
    if which.starts_with("france") {
        let mut e = new_element(Fond::FranceRegions);
        if let Kind::Map(m) = &mut e.kind {
            m.title = "Les régions françaises".into();
            for (code, c, label) in [
                ("fr-reg:53", 0xFFB547, "Façade atlantique"),
                ("fr-reg:52", 0xFFB547, "Façade atlantique"),
                ("fr-reg:75", 0xFFB547, "Façade atlantique"),
                ("fr-reg:11", 0xFF6A1A, "Région capitale"),
                ("fr-reg:93", 0x6EC1E4, "Façade méditerranéenne"),
                ("fr-reg:76", 0x6EC1E4, "Façade méditerranéenne"),
            ] {
                m.fills.push(carte::AreaFill {
                    code: code.into(),
                    color: Rgba::hex(c),
                    label: label.into(),
                    pattern: Default::default(),
                });
            }
            for (n, la, lo) in [
                ("Paris", 48.8566, 2.3522),
                ("Lyon", 45.764, 4.8357),
                ("Marseille", 43.2965, 5.3698),
                ("Bordeaux", 44.8378, -0.5792),
                ("Lille", 50.6292, 3.0573),
                ("Strasbourg", 48.5734, 7.7521),
            ] {
                m.pins.push(pin(n, la, lo, 0x1A1512));
            }
        }
        return e;
    }
    if which.starts_with("guerre") {
        let mut e = new_element(Fond::Europe);
        if let Kind::Map(m) = &mut e.kind {
            m.title = "1914 : de l'invasion à la Marne".into();
            m.epoque = Some("1914".into());
            m.labels = true;
            m.view = Some([-4.6, 46.9, 8.6, 52.3]);
            let z =
                |name: &str, c: u32, style: carte::ArrowStyle, dashed: bool, pts: Vec<[f32; 2]>| {
                    carte::Zone {
                        name: name.into(),
                        pts,
                        color: Rgba::hex(c),
                        pattern: carte::Pattern::Plein,
                        dashed,
                        arrow: true,
                        route: false,
                        style,
                    }
                };
            m.zones.push(z(
                "Offensive allemande",
                0x1A1512,
                carte::ArrowStyle::Offensive,
                false,
                vec![[3.85, 50.35], [3.35, 49.75], [3.1, 49.2]],
            ));
            m.zones.push(z(
                "Invasion de la Belgique",
                0x7A716B,
                carte::ArrowStyle::Invasion,
                false,
                vec![[7.1, 50.8], [5.9, 50.68], [4.9, 50.72], [4.05, 50.5]],
            ));
            m.zones.push(z(
                "Contre-offensive française",
                0x2F7FD8,
                carte::ArrowStyle::Offensive,
                false,
                vec![[2.55, 48.62], [3.4, 48.72], [4.25, 48.98]],
            ));
            m.zones.push(z(
                "Repli allemand",
                0x1A1512,
                carte::ArrowStyle::Retraite,
                false,
                vec![[3.75, 49.05], [3.65, 49.3], [3.5, 49.5]],
            ));
            m.zones.push(z(
                "Course à la mer",
                0xE5484D,
                carte::ArrowStyle::Migration,
                false,
                vec![[2.85, 49.6], [2.6, 50.15], [2.55, 50.65]],
            ));
            for (n, la, lo, c, sym) in [
                ("Paris", 48.86, 2.35, 0x1A1512, carte::Symbol::Capitale),
                ("La Marne", 48.96, 3.2, 0x2F7FD8, carte::Symbol::Victoire),
                ("Liège", 50.63, 5.57, 0xE5484D, carte::Symbol::Siege),
                ("Reims", 49.26, 4.03, 0xE5484D, carte::Symbol::Bombardement),
                (
                    "Verdun",
                    49.16,
                    5.38,
                    0x8B5CF6,
                    carte::Symbol::Fortification,
                ),
                ("Ypres", 50.85, 2.88, 0xE5484D, carte::Symbol::Bataille),
            ] {
                m.pins.push(carte::Pin {
                    name: n.into(),
                    lat: la,
                    lon: lo,
                    color: Rgba::hex(c),
                    symbol: sym,
                });
            }
            e.h = e.w / m.aspect();
        }
        return e;
    }
    let mut e = new_element(Fond::Mediterranee);
    if let Kind::Map(m) = &mut e.kind {
        m.title = "L'Empire romain vers 117".into();
        // Les frontières de l'époque ; la zone dessinée à la main reste pour la démo de l'outil.
        if !which.ends_with("zone") {
            m.epoque = Some("100".into());
            m.labels = true;
            m.rivers = false;
            if let Some(a) = carte::epoque_layer("100").and_then(|l| {
                l.areas
                    .iter()
                    .find(|a| carte::fold(&a.name) == "empire romain")
            }) {
                m.fills.push(carte::AreaFill {
                    code: a.code.clone(),
                    color: Rgba::hex(0xE5484D),
                    label: "Empire romain".into(),
                    pattern: carte::Pattern::Hachures,
                });
            }
            for (n, la, lo) in [
                ("Rome", 41.89, 12.49),
                ("Constantinople", 41.01, 28.98),
                ("Carthage", 36.85, 10.32),
                ("Alexandrie", 31.2, 29.92),
                ("Lutèce", 48.85, 2.35),
                ("Athènes", 37.97, 23.73),
                ("Jérusalem", 31.78, 35.23),
            ] {
                m.pins.push(carte::Pin {
                    name: n.into(),
                    lat: la,
                    lon: lo,
                    color: Rgba::hex(0x1A1512),
                    symbol: if n == "Rome" {
                        carte::Symbol::Capitale
                    } else {
                        carte::Symbol::Point
                    },
                });
            }
            m.view = Some([-12.0, 24.0, 50.0, 57.0]);
            e.h = e.w / m.aspect();
            return e;
        }
        m.zones.push(carte::Zone {
            name: "Empire romain".into(),
            route: false,
            color: Rgba::hex(0xE5484D),
            pattern: carte::Pattern::Hachures,
            dashed: false,
            arrow: false,
            style: carte::ArrowStyle::Simple,
            pts: vec![
                [-9.0, 43.5],
                [-1.5, 47.5],
                [-4.5, 48.5],
                [-5.5, 50.0],
                [-3.0, 55.0],
                [1.5, 52.5],
                [4.5, 51.5],
                [6.5, 50.5],
                [8.0, 49.0],
                [9.5, 48.0],
                [13.0, 48.5],
                [17.0, 48.0],
                [19.0, 46.5],
                [22.0, 48.0],
                [26.0, 47.5],
                [28.5, 45.5],
                [30.0, 45.0],
                [34.0, 44.5],
                [37.5, 45.0],
                [41.0, 41.5],
                [44.0, 40.5],
                [44.5, 37.5],
                [48.0, 31.0],
                [45.0, 30.0],
                [39.5, 30.5],
                [36.0, 29.0],
                [33.0, 28.0],
                [32.5, 24.0],
                [31.0, 24.0],
                [30.0, 29.0],
                [25.0, 29.5],
                [20.0, 30.5],
                [15.0, 31.5],
                [11.0, 32.0],
                [9.0, 31.0],
                [5.0, 33.5],
                [0.0, 34.0],
                [-5.0, 33.5],
                [-9.0, 33.0],
                [-9.5, 35.5],
                [-7.0, 37.0],
                [-9.5, 39.0],
            ],
        });
        for (n, la, lo, c) in [
            ("Rome", 41.89, 12.49, 0x1A1512),
            ("Constantinople", 41.01, 28.98, 0xFF6A1A),
            ("Carthage", 36.85, 10.32, 0xFF6A1A),
            ("Alexandrie", 31.2, 29.92, 0xFF6A1A),
            ("Lutèce", 48.85, 2.35, 0xFF6A1A),
            ("Athènes", 37.97, 23.73, 0xFF6A1A),
            ("Jérusalem", 31.78, 35.23, 0xFF6A1A),
        ] {
            m.pins.push(pin(n, la, lo, c));
        }
        m.view = Some([-12.0, 26.0, 46.0, 56.0]);
    }
    if let Kind::Map(m) = &e.kind {
        e.h = e.w / m.aspect();
    }
    e
}

#[cfg(test)]
mod tests {
    /// Écrit les cartes d'exemple en PNG : `WORKYT_MAP_SHOTS=<dossier> cargo test -- --ignored carte_shots`.
    #[test]
    #[ignore]
    fn carte_shots() {
        let dir = std::env::var("WORKYT_MAP_SHOTS").unwrap();
        for which in ["rome", "france", "guerre"] {
            let e0 = super::demo(which);
            if let crate::model::Kind::Map(m) = &e0.kind {
                let svg = crate::carte::svg(m, e0.w, e0.h, 1);
                std::fs::write(format!("{dir}/carte-{which}.svg"), &svg).unwrap();
                let opt = resvg::usvg::Options::default();
                if let Err(err) =
                    resvg::usvg::Tree::from_str(&svg, &opt, &resvg::usvg::Resolvers::default())
                {
                    panic!("{which}: {err}");
                }
            }
            let e = super::demo(which);
            let crate::model::Kind::Map(m) = &e.kind else {
                panic!()
            };
            let svg = crate::carte::svg(m, e.w, e.h, 1);
            let pix = crate::export::rasterize(&svg, 2.0, &crate::fonts::export_db()).unwrap();
            pix.save_png(format!("{dir}/carte-{which}.png")).unwrap();
        }
    }
}

/// Clic droit sur un nom de lieu dans un texte : l'aperçu de sa carte et « Insérer la carte ».
/// Comme pour une formule et son graphique ; la carte se personnalise ensuite dans le panneau.
pub fn context_section(ui: &mut Ui, ed: &mut Editor, name: &str, now: f64) -> bool {
    let Some(m) = carte::map_for(name) else {
        return false;
    };
    const W: f32 = 300.0;
    let h = (W / m.aspect()).clamp(150.0, 300.0);
    let key = egui::Id::new(("carte-apercu", name));
    let tex: Option<egui::TextureHandle> = ui.data(|d| d.get_temp(key)).or_else(|| {
        let img = carte::rasterize(&m, W, h, (W * 2.0) as u32)?;
        let t = ui.ctx().load_texture(
            format!("carte-apercu-{name}"),
            img,
            egui::TextureOptions::LINEAR,
        );
        ui.data_mut(|d| d.insert_temp(key, t.clone()));
        Some(t)
    });
    ui.set_min_width(W + 16.0);
    ui.set_max_width(W + 16.0);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(ph::MAP_TRIFOLD)
                .color(theme::ORANGE)
                .size(15.0),
        );
        ui.label(
            RichText::new(&m.title)
                .font(theme::display(17.0))
                .color(theme::INK),
        );
    });
    if let Some(key) = &m.epoque {
        ui.label(
            RichText::new(format!("Fond · {}", carte::epoque_label(key)))
                .font(theme::body(12.5))
                .color(theme::INK2),
        );
    }
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(vec2(W, h), Sense::hover());
    match &tex {
        Some(t) => {
            ui.painter().image(
                t.id(),
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            ui.painter()
                .rect(r, 14, theme::DIVIDER, Stroke::NONE, StrokeKind::Inside);
        }
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new("Personnalisable ensuite : points, couleurs, hachures, zones.")
            .font(theme::body(12.0))
            .color(theme::MUTED),
    );
    ui.add_space(6.0);
    let btn = egui::Button::new(
        RichText::new(format!("{}  Insérer la carte", ph::MAP_PIN))
            .color(Color32::WHITE)
            .font(theme::semibold(13.0)),
    )
    .fill(theme::ORANGE)
    .corner_radius(10)
    .min_size(vec2(W, 34.0));
    if ui.add(btn).clicked() {
        let w = 600.0;
        let eh = (w / m.aspect()).clamp(260.0, 640.0);
        ed.add(Element::new(0.0, 0.0, w, eh, Kind::Map(m)), now);
        ui.close();
    }
    true
}
