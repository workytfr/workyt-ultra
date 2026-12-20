//! Rendu des SVG du projet pour l'installateur Windows, avec le moteur de l'éditeur.
use resvg::{tiny_skia, usvg};
use std::path::PathBuf;

fn main() {
    let dest = PathBuf::from(std::env::args_os().nth(1).expect("dossier de sortie"));
    std::fs::create_dir_all(&dest).unwrap();
    for (name, path, width) in [
        (
            "wordmark",
            "assets/brand/workyt-ultra-wordmark-light.svg",
            720,
        ),
        ("lecture", "assets/foxy/lecture.svg", 600),
        ("bravo", "assets/foxy/bravo.svg", 600),
        ("fiche", "assets/foxy/fiche-validee.svg", 600),
    ] {
        let tree = usvg::Tree::from_str(
            &std::fs::read_to_string(path).unwrap(),
            &usvg::Options::default(),
            &usvg::Resolvers::default(),
        )
        .unwrap();
        let scale = width as f32 / tree.size().width();
        let mut pixmap =
            tiny_skia::Pixmap::new(width, (scale * tree.size().height()).ceil() as u32).unwrap();
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        pixmap.save_png(dest.join(format!("{name}.png"))).unwrap();
    }
}
