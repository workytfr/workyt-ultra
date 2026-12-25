#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod app;
mod arabe;
mod art;
mod assets_gen;
mod assoc;
mod carte;
mod circuit;
mod code;
mod composer;
mod compte;
mod docflow;
mod editor;
mod export;
mod find;
mod flow;
mod fonts;
mod frise;
mod geom;
mod geometry;
mod glyphes;
mod ink;
mod lang;
mod langues;
mod leitner;
mod maj;
mod math;
mod model;
mod motion;
mod net;
mod notes;
mod pdf;
mod plot;
mod render;
mod repere;
mod rich;
mod sciences;
mod sources;
mod storage;
mod templates;
mod text;
mod theme;
mod ui;
mod web;
mod wkt;
mod workyt;

fn main() -> eframe::Result {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/brand/icon-256.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Workyt Ultra")
        .with_app_id("fr.workyt.ultra")
        .with_inner_size([1280.0, 800.0])
        .with_maximized(true)
        .with_min_inner_size([960.0, 600.0])
        .with_drag_and_drop(true);
    // Démo : taille exacte de la fenêtre pour les captures (« taille=1920x1080 »).
    if let Some((w, h)) = std::env::var("WORKYT_ULTRA_DEMO").ok().and_then(|d| {
        let t = d.split(',').find_map(|p| p.strip_prefix("taille="))?.to_string();
        let (w, h) = t.split_once('x')?;
        Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))
    }) {
        viewport = viewport
            .with_maximized(false)
            .with_inner_size([w, h])
            .with_resizable(false);
    }
    if let Some(icon) = icon {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    assoc::register_in_background();
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Workyt Ultra",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
