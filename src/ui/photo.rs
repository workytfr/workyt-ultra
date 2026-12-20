//! Retouche locale. L'original partagé reste intact pour les copies et l'annulation.
use super::widgets;
use crate::{editor::Editor, model::*, theme};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use egui::{pos2, vec2, Color32, Rect, Sense, Stroke, StrokeKind, Ui};
use egui_phosphor::regular as ph;
use image::{imageops, RgbaImage};
use std::sync::Arc;

#[derive(Default, Clone, Copy, PartialEq)]
struct Settings {
    filter: usize,
    light: i32,
    contrast: i32,
}
fn filtered(src: &RgbaImage, settings: Settings) -> RgbaImage {
    let mut out = src.clone();
    let contrast = 1. + settings.contrast as f32 / 100.;
    for p in out.pixels_mut() {
        let [r, g, b, _] = p.0;
        let lum = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
        for (i, c) in p.0[..3].iter_mut().enumerate() {
            let v = match settings.filter {
                1 => lum,
                2 => lum * [1.17, 1.02, 0.82][i],
                3 => {
                    if lum > 160. {
                        255.
                    } else {
                        0.
                    }
                }
                4 => lum + (*c as f32 - lum) * 1.6,
                _ => *c as f32,
            };
            *c = ((v - 128.) * contrast + 128. + settings.light as f32)
                .round()
                .clamp(0., 255.) as u8;
        }
    }
    out
}

pub struct Photo {
    id: u64,
    source: String,
    original: RgbaImage,
    preview: RgbaImage,
    texture: Option<(Settings, egui::TextureHandle)>,
    settings: Settings,
    crop: Rect,
    drag: Option<(usize, Rect)>,
}
fn full() -> Rect {
    Rect::from_min_max(pos2(0., 0.), pos2(1., 1.))
}
pub fn open(ed: &mut Editor, id: u64) {
    let Some(Element {
        kind: Kind::Image(p),
        locked: false,
        ..
    }) = ed.doc.get(id)
    else {
        return;
    };
    let Some(original) = ed
        .doc
        .images
        .get(&p.image)
        .and_then(|data| crate::art::decode_image(data))
    else {
        ed.toast = Some("Image illisible".into());
        return;
    };
    let scale = (850. / original.width() as f32)
        .min(560. / original.height() as f32)
        .min(1.);
    let preview = imageops::resize(
        &original,
        (original.width() as f32 * scale).round().max(1.) as u32,
        (original.height() as f32 * scale).round().max(1.) as u32,
        imageops::FilterType::Triangle,
    );
    ed.tools.photo = Some(Photo {
        id,
        source: p.image.clone(),
        original,
        preview,
        texture: None,
        settings: Settings::default(),
        crop: full(),
        drag: None,
    });
}

impl Photo {
    fn paint(&mut self, ui: &mut Ui, height: f32) {
        if self
            .texture
            .as_ref()
            .is_none_or(|(s, _)| *s != self.settings)
        {
            let img = filtered(&self.preview, self.settings);
            let color = egui::ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                &img,
            );
            self.texture = Some((
                self.settings,
                ui.ctx()
                    .load_texture("retouche", color, egui::TextureOptions::LINEAR),
            ));
        }
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let size = vec2(self.original.width() as f32, self.original.height() as f32);
        let rect = Rect::from_center_size(
            area.center(),
            size * ((area.width() - 20.) / size.x).min((height - 20.) / size.y),
        );
        let p = ui.painter_at(area);
        p.rect_filled(area, 12., theme::PAPER2);
        p.image(
            self.texture.as_ref().unwrap().1.id(),
            rect,
            full(),
            Color32::WHITE,
        );
        let screen = |r: Rect| {
            Rect::from_min_max(
                rect.min + r.min.to_vec2() * rect.size(),
                rect.min + r.max.to_vec2() * rect.size(),
            )
        };
        let r = screen(self.crop);
        let response = ui.interact(rect.expand(9.), ui.scope_id().with("crop"), Sense::drag());
        let corners = [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ];
        let hit = |pos: egui::Pos2| {
            corners
                .iter()
                .position(|c| c.distance(pos) < 16.)
                .unwrap_or(4)
        };
        if let Some(pos) = response.hover_pos() {
            ui.ctx().set_cursor_icon(match hit(pos) {
                0 | 2 => egui::CursorIcon::ResizeNwSe,
                1 | 3 => egui::CursorIcon::ResizeNeSw,
                _ => egui::CursorIcon::Grab,
            });
        }
        if response.drag_started() {
            if let Some(start) = ui.input(|i| i.pointer.press_origin()) {
                self.drag = Some((hit(start), self.crop));
            }
        }
        if let Some((handle, initial)) = self.drag {
            if response.dragged() {
                let d = response.total_drag_delta().unwrap_or_default() / rect.size();
                let mut new = initial;
                if handle == 4 {
                    let v = d.clamp(-initial.min.to_vec2(), vec2(1., 1.) - initial.max.to_vec2());
                    new = initial.translate(v);
                } else {
                    if handle == 0 || handle == 3 {
                        new.min.x = (initial.min.x + d.x).clamp(0., initial.max.x - 0.05);
                    } else {
                        new.max.x = (initial.max.x + d.x).clamp(initial.min.x + 0.05, 1.);
                    }
                    if handle < 2 {
                        new.min.y = (initial.min.y + d.y).clamp(0., initial.max.y - 0.05);
                    } else {
                        new.max.y = (initial.max.y + d.y).clamp(initial.min.y + 0.05, 1.);
                    }
                }
                self.crop = new;
            }
        }
        if response.drag_stopped() {
            self.drag = None;
        }
        let r = screen(self.crop);
        for mask in [
            Rect::from_min_max(rect.min, pos2(rect.right(), r.top())),
            Rect::from_min_max(pos2(rect.left(), r.bottom()), rect.max),
            Rect::from_min_max(pos2(rect.left(), r.top()), r.left_bottom()),
            Rect::from_min_max(r.right_top(), pos2(rect.right(), r.bottom())),
        ] {
            p.rect_filled(mask, 0., Color32::from_black_alpha(145));
        }
        p.rect_stroke(r, 0., Stroke::new(1.5, Color32::WHITE), StrokeKind::Inside);
        for t in [1. / 3., 2. / 3.] {
            let s = Stroke::new(1., Color32::from_white_alpha(145));
            p.vline(r.left() + t * r.width(), r.y_range(), s);
            p.hline(r.x_range(), r.top() + t * r.height(), s);
        }
        for corner in [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ] {
            p.circle(corner, 6., theme::ORANGE, Stroke::new(2., Color32::WHITE));
        }
    }
    fn apply(&self, ed: &mut Editor, now: f64) {
        if self.crop == full() && self.settings == Settings::default() {
            return;
        }
        if !matches!(ed.doc.get(self.id),Some(Element{kind:Kind::Image(p),locked:false,..}) if p.image==self.source)
        {
            return;
        }
        let (w, h) = self.original.dimensions();
        let x = ((self.crop.left() * w as f32).round() as u32).min(w - 1);
        let y = ((self.crop.top() * h as f32).round() as u32).min(h - 1);
        let cw = ((self.crop.right() * w as f32).round() as u32).clamp(x + 1, w) - x;
        let ch = ((self.crop.bottom() * h as f32).round() as u32).clamp(y + 1, h) - y;
        let cropped = imageops::crop_imm(&self.original, x, y, cw, ch).to_image();
        let out = filtered(&cropped, self.settings);
        let mut bytes = std::io::Cursor::new(Vec::new());
        if out.write_to(&mut bytes, image::ImageFormat::Png).is_err() {
            ed.toast = Some("La retouche a échoué.".into());
            return;
        }
        ed.checkpoint();
        let key = format!("img{}", new_id());
        ed.doc.images.insert(
            key.clone(),
            Arc::new(ImageData {
                mime: "image/png".into(),
                data: B64.encode(bytes.into_inner()),
            }),
        );
        if let Some(e) = ed.doc.get_mut(self.id) {
            let center = e.center();
            let dx = e.w * (x as f32 / w as f32 + 0.5 * cw as f32 / w as f32 - 0.5);
            let dy = e.h * (y as f32 / h as f32 + 0.5 * ch as f32 / h as f32 - 0.5);
            let at = center + egui::emath::Rot2::from_angle(e.rotation.to_radians()) * vec2(dx, dy);
            e.w *= cw as f32 / w as f32;
            e.h *= ch as f32 / h as f32;
            e.x = at.x - e.w / 2.;
            e.y = at.y - e.h / 2.;
            if let Kind::Image(p) = &mut e.kind {
                p.image = key;
            }
        }
        ed.touched(now);
    }
}

pub fn show(ctx: &egui::Context, ed: &mut Editor, now: f64) {
    let Some(mut state) = ed.tools.photo.take() else {
        return;
    };
    let mut save = false;
    let mut cancel = false;
    let modal = egui::Modal::new(egui::Id::unique("image-studio"))
        .frame(
            egui::Frame::popup(&ctx.global_style())
                .corner_radius(18)
                .inner_margin(18),
        )
        .show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 90.).clamp(280., 680.));
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Recadrage et filtres").font(theme::display(20.)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    cancel = widgets::icon_btn(ui, ph::X, "Fermer", false).clicked();
                    if widgets::ghost(ui, ph::ARROW_COUNTER_CLOCKWISE, "Réinitialiser").clicked() {
                        state.settings = Settings::default();
                        state.crop = full();
                    }
                });
            });
            ui.label("Tire les coins orange pour recadrer. Glisse le cadre pour le déplacer.");
            state.paint(ui, (ctx.content_rect().height() - 300.).clamp(120., 430.));
            ui.horizontal_wrapped(|ui| {
                for (i, name) in ["Original", "Noir et blanc", "Sépia", "Scan", "Vif"]
                    .iter()
                    .enumerate()
                {
                    if widgets::chip(ui, name, state.settings.filter == i).clicked() {
                        state.settings.filter = i;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Slider::new(&mut state.settings.light, -100..=100).text("Luminosité"));
                ui.add(
                    egui::Slider::new(&mut state.settings.contrast, -100..=100).text("Contraste"),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                save = widgets::primary(ui, ph::CHECK, "Appliquer").clicked();
                cancel |= widgets::ghost(ui, "", "Annuler").clicked();
            });
        });
    if save {
        state.apply(ed, now);
    } else if !cancel && !modal.should_close() {
        ed.tools.photo = Some(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_filters_roundtrip_and_undo_preserve_shared_original() {
        let mut doc = Document::new("Photo", 600., 600.);
        let img = RgbaImage::from_pixel(120, 80, image::Rgba([150, 60, 90, 165]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        doc.images.insert(
            "original".into(),
            Arc::new(ImageData {
                mime: "image/png".into(),
                data: B64.encode(bytes.into_inner()),
            }),
        );
        let a = crate::ui::presets::image("original", 120., 80.);
        let id = a.id;
        let b = crate::ui::presets::image("original", 120., 80.);
        let copy = b.id;
        doc.pages[0].elements.extend([a, b]);
        let mut ed = Editor::new(doc, None);
        open(&mut ed, id);
        let mut photo = ed.tools.photo.take().unwrap();
        photo.crop = Rect::from_min_max(pos2(0.25, 0.), pos2(0.75, 1.));
        photo.settings.filter = 1;
        photo.apply(&mut ed, 1.);
        let doc = Document::from_json(&ed.doc.to_json()).unwrap();
        let decode = |d: &Document, id| {
            let Kind::Image(p) = &d.get(id).unwrap().kind else {
                panic!()
            };
            crate::art::decode_image(&d.images[&p.image]).unwrap()
        };
        let result = decode(&doc, id);
        assert_eq!(result.dimensions(), (60, 80));
        let [r, g, b, a] = result.get_pixel(0, 0).0;
        assert_eq!((g, b, a), (r, r, 165));
        assert_eq!(decode(&doc, copy), img);
        assert_eq!(doc.get(id).unwrap().x, 30.);
        ed.undo(2.);
        assert_eq!(decode(&ed.doc, id), img);
    }
}
