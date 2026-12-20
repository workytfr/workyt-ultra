//! Windows : icône du .exe, icône des fiches .wkt (ressource n° 2, utilisée par
//! l'association de fichiers) et informations de version affichées dans l'Explorateur.

fn main() {
    println!("cargo:rerun-if-changed=assets/brand/workyt-ultra.ico");
    println!("cargo:rerun-if-changed=assets/brand/wkt-file/wkt-file.ico");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
            return;
        }
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/brand/workyt-ultra.ico", "1")
            .set_icon_with_id("assets/brand/wkt-file/wkt-file.ico", "2")
            .set("ProductName", "Workyt Ultra")
            .set("FileDescription", "Workyt Ultra — fiches de révision")
            .set("CompanyName", "Workyt")
            .set("LegalCopyright", "Workyt");
        if let Err(e) = res.compile() {
            // Sans le SDK Windows (rc.exe), l'application se construit quand même, sans icône.
            println!("cargo:warning=icône du .exe non intégrée : {e}");
        }
    }
}
