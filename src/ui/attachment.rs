//! Lecteur en lecture seule. Aucun fichier temporaire et aucun changement de fiche dans l'atelier.
use super::widgets;
use crate::{art::ArtCache, model::Document, net::Job, render, theme};
use egui::{vec2, Sense, Ui};
use egui_phosphor::regular as ph;
use std::sync::Arc;

pub fn kind(url: &str) -> Option<&'static str> {
    let path = url.split(['?', '#']).next()?.to_ascii_lowercase();
    if path.ends_with(".wkt") {
        Some("WKT")
    } else if path.ends_with(".pdf") {
        Some("PDF")
    } else {
        None
    }
}

enum Loaded {
    Fiche(Document),
    Pdf(Arc<Vec<u8>>, usize, egui::ColorImage),
}

fn decode(bytes: Arc<Vec<u8>>, page: usize) -> Result<Loaded, String> {
    if bytes.starts_with(b"%PDF-") {
        let (n, image) = pdf_page(&bytes, page)?;
        return Ok(Loaded::Pdf(bytes, n, image));
    }
    let text =
        std::str::from_utf8(&bytes).map_err(|_| "Ce document n’est ni un PDF ni une fiche WKT.")?;
    let doc = Document::read_only(text.trim_start_matches('\u{feff}'))?;
    if doc.pages.is_empty()
        || !(10.0..=30000.).contains(&doc.width)
        || !(10.0..=30000.).contains(&doc.height)
        || doc.pages.iter().flat_map(|p| &p.elements).any(|e| {
            [e.x, e.y, e.w, e.h, e.rotation]
                .iter()
                .any(|v| !v.is_finite() || v.abs() > 100000.)
        })
    {
        return Err("La fiche est vide ou ses dimensions sont invalides.".into());
    }
    Ok(Loaded::Fiche(doc))
}

#[cfg(not(windows))]
fn pdf_page(_: &[u8], _: usize) -> Result<(usize, egui::ColorImage), String> {
    Err("Le lecteur PDF intégré nécessite Windows. Ouvre le PDF dans le navigateur.".into())
}

#[cfg(windows)]
fn pdf_page(bytes: &[u8], index: usize) -> Result<(usize, egui::ColorImage), String> {
    use windows::{
        Data::Pdf::{PdfDocument, PdfPageRenderOptions},
        Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream},
        Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
    };
    fn render(bytes: &[u8], index: usize) -> windows::core::Result<(usize, Vec<u8>)> {
        let input = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&input)?;
        writer.WriteBytes(bytes)?;
        writer.StoreAsync()?.join()?;
        writer.DetachStream()?;
        input.Seek(0)?;
        let doc = PdfDocument::LoadFromStreamAsync(&input)?.join()?;
        let page = doc.GetPage(index as u32)?;
        let size = page.Size()?;
        let opts = PdfPageRenderOptions::new()?;
        let k = (1800. / size.Width).min(2600. / size.Height);
        opts.SetDestinationWidth((size.Width * k).clamp(1., 1800.) as u32)?;
        opts.SetDestinationHeight((size.Height * k).clamp(1., 2600.) as u32)?;
        let output = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&output, &opts)?
            .join()?;
        page.Close()?;
        output.Seek(0)?;
        let reader = DataReader::CreateDataReader(&output)?;
        let len = reader
            .LoadAsync(output.Size()?.min(32 << 20) as u32)?
            .join()?;
        let mut data = vec![0; len as usize];
        reader.ReadBytes(&mut data)?;
        Ok((doc.PageCount()? as usize, data))
    }
    // Chaque tâche s'exécute dans son propre thread. Les objets WinRT restent sur ce thread.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|_| "Lecteur PDF indisponible.")?;
    let page = render(bytes, index);
    unsafe { RoUninitialize() };
    let (pages, data) =
        page.map_err(|_| "Page PDF illisible. Le document est peut-être protégé.")?;
    let pixels = image::load_from_memory(&data)
        .map_err(|_| "Image PDF illisible.")?
        .to_rgba8();
    Ok((
        pages,
        egui::ColorImage::from_rgba_unmultiplied(
            [pixels.width() as usize, pixels.height() as usize],
            &pixels,
        ),
    ))
}

#[derive(Default)]
pub struct Viewer {
    url: String,
    job: Option<Job<Loaded>>,
    error: Option<String>,
    doc: Option<Document>,
    art: ArtCache,
    pdf: Option<Arc<Vec<u8>>>,
    texture: Option<egui::TextureHandle>,
    page: usize,
    pages: usize,
    zoom: f32,
}

impl Viewer {
    pub fn open(&mut self, ctx: &egui::Context, url: &str) {
        let link = url.to_string();
        *self = Self {
            url: link.clone(),
            zoom: 1.,
            job: Some(Job::spawn(ctx, move || {
                if !link.starts_with("https://") {
                    return Err("Lien de document non sécurisé.".into());
                }
                decode(Arc::new(crate::net::get_bytes(&link)?), 0)
            })),
            ..Default::default()
        };
    }

    pub fn show(&mut self, ui: &mut Ui) {
        if self.url.is_empty() {
            return;
        }
        if let Some(result) = self.job.as_ref().and_then(Job::take) {
            self.job = None;
            match result {
                Err(e) => self.error = Some(e),
                Ok(Loaded::Fiche(doc)) => {
                    self.pages = doc.pages.len();
                    self.doc = Some(doc);
                }
                Ok(Loaded::Pdf(bytes, pages, image)) => {
                    self.pdf = Some(bytes);
                    self.pages = pages;
                    self.texture = Some(ui.ctx().load_texture(
                        "pdf-page",
                        image,
                        egui::TextureOptions::LINEAR,
                    ));
                }
            }
        }
        ui.add_space(12.);
        let mut page = self.page;
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong(if self.doc.is_some() {
                "Fiche WKT"
            } else if self.pdf.is_some() {
                "PDF"
            } else {
                "Document"
            });
            if self.pages > 0 {
                ui.add_enabled_ui(self.job.is_none() && page > 0, |ui| {
                    if widgets::icon_btn(ui, ph::CARET_LEFT, "Page précédente", false).clicked() {
                        page = page.saturating_sub(1);
                    }
                });
                ui.label(format!("{} / {}", self.page + 1, self.pages));
                ui.add_enabled_ui(self.job.is_none() && page + 1 < self.pages, |ui| {
                    if widgets::icon_btn(ui, ph::CARET_RIGHT, "Page suivante", false).clicked() {
                        page += 1;
                    }
                });
                if widgets::icon_btn(ui, ph::MINUS, "Réduire", false).clicked() {
                    self.zoom = (self.zoom - 0.25).max(0.5);
                }
                if ui
                    .button(format!("{} %", (100. * self.zoom) as i32))
                    .on_hover_text("Ajuster à la largeur")
                    .clicked()
                {
                    self.zoom = 1.;
                }
                if widgets::icon_btn(ui, ph::PLUS, "Agrandir", false).clicked() {
                    self.zoom = (self.zoom + 0.25).min(3.);
                }
            }
            if widgets::icon_btn(
                ui,
                ph::ARROW_SQUARE_OUT,
                "Ouvrir le fichier original",
                false,
            )
            .clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&self.url));
            }
            close = widgets::icon_btn(ui, ph::X, "Fermer le lecteur", false).clicked();
        });
        if close {
            *self = Self::default();
            return;
        }
        if page != self.page {
            self.page = page;
            self.error = None;
            if let Some(bytes) = self.pdf.clone() {
                self.texture = None;
                self.job = Some(Job::spawn(ui.ctx(), move || decode(bytes, page)));
            }
        }
        if self.job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Chargement du document…");
            });
        } else if let Some(e) = &self.error {
            ui.label(e);
            if ui.button("Réessayer").clicked() {
                self.open(ui.ctx(), &self.url.clone());
            }
        } else {
            let width = ui.available_width();
            egui::ScrollArea::both()
                .id_salt((&self.url, page))
                .max_height((ui.ctx().content_rect().height() * 0.63).max(240.))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let w = (width - 16.) * self.zoom;
                    let ratio = if let Some(doc) = &self.doc {
                        doc.height / doc.width
                    } else if let Some(tex) = &self.texture {
                        tex.size_vec2().y / tex.size_vec2().x
                    } else {
                        return;
                    };
                    let (area, _) =
                        ui.allocate_exact_size(vec2(width.max(w), w * ratio), Sense::hover());
                    let r = egui::Rect::from_center_size(area.center(), vec2(w, w * ratio));
                    ui.painter().rect_filled(area, 4., theme::PAPER);
                    if let Some(doc) = &self.doc {
                        let view = render::View {
                            origin: r.min,
                            zoom: w / doc.width,
                        };
                        render::page(
                            ui.painter(),
                            &mut self.art,
                            doc,
                            &doc.pages[page],
                            view,
                            &Default::default(),
                        );
                    } else if let Some(tex) = &self.texture {
                        egui::Image::new(tex).paint_at(ui, r);
                    }
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_types_and_read_only_wkt() {
        assert_eq!(kind("https://workyt.fr/file.PDF?token=xyz"), Some("PDF"));
        assert_eq!(kind("fiche.WkT#p1"), Some("WKT"));
        assert_eq!(kind("page.html?url=x.pdf"), None);
        let doc = crate::composer::lewis();
        let data = doc.to_json().into_bytes();
        let Loaded::Fiche(read) = decode(Arc::new(data), 0).unwrap() else {
            panic!()
        };
        assert_eq!(doc.pages.len(), read.pages.len());
        assert!(decode(Arc::new(b"invalid".to_vec()), 0).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn native_reader_renders_two_distinct_pages() {
        use crate::pdf::{build_pdf, RgbImage};
        let pages = [[255, 0, 0], [0, 0, 255]].map(|c| RgbImage {
            width: 4,
            height: 4,
            rgb: c.repeat(16),
        });
        let buf = build_pdf(&pages, 500., 700., "Workyt");
        for index in 0..2 {
            let (n, image) = pdf_page(&buf, index).unwrap();
            assert_eq!(n, 2);
            let pixel = image.pixels()[image.pixels().len() / 2 + image.size()[0] / 2];
            assert_eq!(pixel.r() > pixel.b(), index == 0);
        }
        assert!(pdf_page(b"%PDF-broken", 0).is_err());
    }
}

#[cfg(test)]
#[test]
fn shared_examples_open_in_viewer_without_modifying_them() {
    for bytes in [
        include_bytes!("../../docs/exemples/reperes-trigo.wkt").as_slice(),
        include_bytes!("../../docs/exemples/organiser-mes-revisions.wkt").as_slice(),
    ] {
        let Loaded::Fiche(doc) = decode(Arc::new(bytes.to_vec()), 0).unwrap() else {
            panic!()
        };
        assert_eq!(doc.pages.len(), 1);
        assert!(doc.pages[0].elements.iter().any(|e| e.group.is_some()));
        assert!(doc.pages[0]
            .elements
            .iter()
            .all(|e| e.bounds().top() >= 0. && e.bounds().bottom() <= doc.height));
    }
}
