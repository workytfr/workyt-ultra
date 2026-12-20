//! Rasterisation des SVG (icônes Workyt, Foxy, stickers) et des images importées en
//! textures egui, mises en cache par taille pour rester nettes quel que soit le zoom.

use crate::assets_gen::{Asset, FOXY, STICKERS, WORKYT_ICONS};
use crate::model::{ArtSource, ImageData, Rgba};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use egui::{ColorImage, TextureHandle, TextureOptions};
use resvg::{tiny_skia, usvg};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

pub fn library(source: ArtSource) -> &'static [Asset] {
    match source {
        ArtSource::Workyt => WORKYT_ICONS,
        ArtSource::Foxy => FOXY,
        ArtSource::Sticker => STICKERS,
    }
}

pub fn find(source: ArtSource, id: &str) -> Option<&'static Asset> {
    library(source).iter().find(|a| a.id == id)
}

/// SVG prêt à rendre : les icônes monochromes prennent la couleur demandée.
pub fn svg_text(source: ArtSource, id: &str, tint: Option<Rgba>) -> Option<String> {
    let a = find(source, id)?;
    Some(match source {
        ArtSource::Workyt => a.svg.replace(
            "currentColor",
            &tint.unwrap_or(Rgba::hex(0x1A1512)).to_hex(),
        ),
        _ => a.svg.to_string(),
    })
}

/// Proportions naturelles (largeur / hauteur) d'un SVG de la bibliothèque.
pub fn aspect(source: ArtSource, id: &str) -> f32 {
    svg_text(source, id, None)
        .and_then(|s| {
            usvg::Tree::from_str(&s, &usvg::Options::default(), &usvg::Resolvers::default()).ok()
        })
        .map(|t| t.size().width() / t.size().height())
        .unwrap_or(1.0)
}

pub fn rasterize(svg: &str, max_px: u32) -> Option<ColorImage> {
    let tree =
        usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let size = tree.size();
    let scale = max_px as f32 / size.width().max(size.height());
    let w = (size.width() * scale).ceil().max(1.0) as u32;
    let h = (size.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Some(ColorImage::from_rgba_premultiplied(
        [w as usize, h as usize],
        pixmap.data(),
    ))
}

/// Rend un SVG qui contient du texte (polices Workyt, du PC et Hack pour le code), `max_px` pour
/// le plus grand côté. Fond transparent.
pub fn rasterize_with_fonts(svg: &str, max_px: u32) -> Option<ColorImage> {
    let db = crate::fonts::export_db();
    let resolver = usvg::FontdbResolver::new(move || db.clone());
    let resolvers = usvg::Resolvers {
        font: &resolver,
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers).ok()?;
    let size = tree.size();
    let scale = max_px as f32 / size.width().max(size.height());
    let w = (size.width() * scale).ceil().max(1.0) as u32;
    let h = (size.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Some(ColorImage::from_rgba_premultiplied(
        [w as usize, h as usize],
        pixmap.data(),
    ))
}

pub fn decode_image(data: &ImageData) -> Option<image::RgbaImage> {
    let bytes = B64.decode(data.data.as_bytes()).ok()?;
    image::load_from_memory(&bytes).ok().map(|i| i.to_rgba8())
}

fn bucket(px: f32) -> u32 {
    let px = px.clamp(48.0, 2048.0);
    px.log2().ceil().exp2() as u32
}

#[derive(Default)]
pub struct ArtCache {
    svgs: HashMap<(ArtSource, String, Option<Rgba>, u32), TextureHandle>,
    images: HashMap<String, TextureHandle>,
    misc: HashMap<String, TextureHandle>,
    maps: HashMap<(u64, u32, u32, u32), TextureHandle>,
    /// Éléments dessinés en SVG (circuits, code, frises) : empreinte, taille et palier.
    blocks: HashMap<(u64, u32, u32, u32), TextureHandle>,
}

/// Palier de rendu des blocs : par demi-octaves, pour rester net sans tout refaire à chaque cran de zoom.
fn block_bucket(px: f32) -> u32 {
    let px = px.clamp(64.0, 4096.0);
    ((px.log2() * 2.0).ceil() / 2.0).exp2().ceil() as u32
}

impl ArtCache {
    /// Texture d'un SVG de bibliothèque pour un affichage d'environ `px` pixels physiques.
    pub fn art(
        &mut self,
        ctx: &egui::Context,
        source: ArtSource,
        id: &str,
        tint: Option<Rgba>,
        px: f32,
    ) -> Option<TextureHandle> {
        let b = bucket(px);
        let tint = if source == ArtSource::Workyt {
            Some(tint.unwrap_or(Rgba::hex(0x1A1512)))
        } else {
            None
        };
        let key = (source, id.to_string(), tint, b);
        if let Some(t) = self.svgs.get(&key) {
            return Some(t.clone());
        }
        let svg = svg_text(source, id, tint)?;
        let img = rasterize(&svg, b)?;
        let tex = ctx.load_texture(
            format!("art-{source:?}-{id}-{b}"),
            img,
            TextureOptions::LINEAR,
        );
        self.svgs.insert(key, tex.clone());
        Some(tex)
    }

    pub fn image(
        &mut self,
        ctx: &egui::Context,
        images: &BTreeMap<String, Arc<ImageData>>,
        id: &str,
    ) -> Option<TextureHandle> {
        if let Some(t) = self.images.get(id) {
            return Some(t.clone());
        }
        let data = images.get(id)?;
        let rgba = decode_image(data)?;
        let (w, h) = rgba.dimensions();
        let img = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
        let tex = ctx.load_texture(format!("img-{id}"), img, TextureOptions::LINEAR);
        self.images.insert(id.to_string(), tex.clone());
        Some(tex)
    }

    /// Texture d'une carte, rendue à la taille d'affichage (par paliers) et gardée tant qu'elle ne change pas.
    pub fn map(
        &mut self,
        ctx: &egui::Context,
        m: &crate::carte::MapProps,
        w: f32,
        h: f32,
        px: f32,
    ) -> Option<TextureHandle> {
        let b = bucket(px);
        let key = (m.key(), w.round() as u32, h.round() as u32, b);
        if let Some(t) = self.maps.get(&key) {
            return Some(t.clone());
        }
        if self.maps.len() > 24 {
            self.maps.clear();
        }
        let img = crate::carte::rasterize(m, w, h, b)?;
        let tex = ctx.load_texture(format!("map-{:x}", key.0), img, TextureOptions::LINEAR);
        self.maps.insert(key, tex.clone());
        Some(tex)
    }

    /// Texture d'un élément dessiné en SVG (`make` n'est appelé que si elle manque) :
    /// `key` résume tout ce qui change le dessin, `w` × `h` est la taille en px de page.
    pub fn block(
        &mut self,
        ctx: &egui::Context,
        key: u64,
        w: f32,
        h: f32,
        px: f32,
        make: impl FnOnce() -> String,
    ) -> Option<TextureHandle> {
        let b = block_bucket(px);
        let k = (key, w.round() as u32, h.round() as u32, b);
        if let Some(t) = self.blocks.get(&k) {
            return Some(t.clone());
        }
        if self.blocks.len() > 48 {
            self.blocks.clear();
        }
        let img = rasterize_with_fonts(&make(), b)?;
        let tex = ctx.load_texture(format!("block-{key:x}-{b}"), img, TextureOptions::LINEAR);
        self.blocks.insert(k, tex.clone());
        Some(tex)
    }

    /// Petites images de l'interface (logo…), rendues une fois.
    pub fn misc(
        &mut self,
        ctx: &egui::Context,
        key: &str,
        svg: &str,
        px: u32,
    ) -> Option<TextureHandle> {
        let k = format!("{key}-{px}");
        if let Some(t) = self.misc.get(&k) {
            return Some(t.clone());
        }
        let img = rasterize(svg, px)?;
        let tex = ctx.load_texture(k.clone(), img, TextureOptions::LINEAR);
        self.misc.insert(k, tex.clone());
        Some(tex)
    }
}
