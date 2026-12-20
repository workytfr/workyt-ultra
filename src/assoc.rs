//! Windows : les fiches .wkt s'ouvrent dans Workyt Ultra par un double-clic, avec leur icône.
//!
//! Au lancement, l'application s'inscrit pour l'utilisateur courant (HKCU\Software\Classes,
//! pas besoin des droits d'administrateur). Si l'inscription pointe déjà vers ce .exe, rien
//! n'est écrit ; si le .exe a été déplacé, elle est mise à jour. Les versions de développement
//! (`cargo run`) ne s'inscrivent pas, pour ne pas détourner les .wkt vers `target\debug`.

pub const PROGID: &str = "WorkytUltra.Fiche";

/// Lance l'inscription en arrière-plan (quelques écritures dans le registre).
pub fn register_in_background() {
    #[cfg(all(windows, not(debug_assertions)))]
    std::thread::spawn(|| {
        // Le manifeste MSIX déclare déjà l’association. Une capture ou un
        // test d’export ne doit jamais changer le programme associé aux fiches.
        if std::env::var_os("WORKYT_ULTRA_DEMO").is_some() || win::is_packaged() {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            win::register(&exe.to_string_lossy());
        }
    });
}

/// Valeurs écrites dans HKCU\Software\Classes : (clé, nom de valeur, donnée).
pub fn entries(exe: &str) -> Vec<(String, Option<&'static str>, String)> {
    let exe = exe.trim_start_matches(r"\\?\");
    let base = r"Software\Classes";
    vec![
        (
            format!(r"{base}\.{}", crate::storage::EXT),
            None,
            PROGID.into(),
        ),
        (
            format!(r"{base}\{PROGID}"),
            None,
            "Fiche Workyt Ultra".into(),
        ),
        // Icône n° 2 du .exe (voir build.rs) : la feuille .wkt.
        (
            format!(r"{base}\{PROGID}\DefaultIcon"),
            None,
            format!("\"{exe}\",-2"),
        ),
        (
            format!(r"{base}\{PROGID}\shell\open"),
            Some("FriendlyAppName"),
            "Workyt Ultra".into(),
        ),
        (
            format!(r"{base}\{PROGID}\shell\open\command"),
            None,
            format!("\"{exe}\" \"%1\""),
        ),
    ]
}

#[cfg(windows)]
#[allow(dead_code)]
mod win {
    use std::ffi::c_void;

    type Hkey = isize;
    const HKEY_CURRENT_USER: Hkey = 0x8000_0001u32 as i32 as isize;
    const REG_SZ: u32 = 1;
    const RRF_RT_REG_SZ: u32 = 0x2;
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;

    pub fn is_packaged() -> bool {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentPackageFullName(length: *mut u32, buffer: *mut u16) -> i32;
        }
        const ERROR_INSUFFICIENT_BUFFER: i32 = 122;
        let mut length = 0;
        unsafe {
            GetCurrentPackageFullName(&mut length, std::ptr::null_mut())
                == ERROR_INSUFFICIENT_BUFFER
        }
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn RegSetKeyValueW(
            key: Hkey,
            sub: *const u16,
            name: *const u16,
            kind: u32,
            data: *const c_void,
            len: u32,
        ) -> i32;
        fn RegGetValueW(
            key: Hkey,
            sub: *const u16,
            name: *const u16,
            flags: u32,
            kind: *mut u32,
            data: *mut c_void,
            len: *mut u32,
        ) -> i32;
    }
    #[link(name = "shell32")]
    extern "system" {
        fn SHChangeNotify(event: i32, flags: u32, a: *const c_void, b: *const c_void);
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn name_ptr(name: &Option<Vec<u16>>) -> *const u16 {
        name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr())
    }

    fn get(key: Hkey, sub: &str, name: Option<&str>) -> Option<String> {
        let (sub, name) = (wide(sub), name.map(wide));
        let mut buf = vec![0u16; 2048];
        let mut len = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(
                key,
                sub.as_ptr(),
                name_ptr(&name),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            )
        };
        if rc != 0 {
            return None;
        }
        let n = (len as usize / 2).saturating_sub(1);
        Some(String::from_utf16_lossy(&buf[..n]))
    }

    fn set(sub: &str, name: Option<&str>, value: &str) -> bool {
        let (sub, name, data) = (wide(sub), name.map(wide), wide(value));
        let rc = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                sub.as_ptr(),
                name_ptr(&name),
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            )
        };
        rc == 0
    }

    pub fn register(exe: &str) {
        let mut entries = super::entries(exe);
        // Respecter aussi les associations préexistantes définies pour le PC.
        const HKEY_CLASSES_ROOT: Hkey = 0x8000_0000u32 as i32 as isize;
        let ext = format!(".{}", crate::storage::EXT);
        if get(HKEY_CLASSES_ROOT, &ext, None).is_some_and(|v| !v.is_empty() && v != super::PROGID) {
            entries.remove(0);
        }
        if entries
            .iter()
            .all(|(k, n, v)| get(HKEY_CURRENT_USER, k, *n).as_deref() == Some(v.as_str()))
        {
            return; // déjà à jour
        }
        for (k, n, v) in &entries {
            set(k, *n, v);
        }
        // L'Explorateur redessine les icônes des .wkt.
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, 0, std::ptr::null(), std::ptr::null()) };
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn read_write_roundtrip() {
            let key = r"Software\WorkytUltraTest";
            assert!(super::set(key, Some("v"), "élève ✓"));
            assert_eq!(
                super::get(super::HKEY_CURRENT_USER, key, Some("v")).as_deref(),
                Some("élève ✓")
            );
            unsafe {
                #[link(name = "advapi32")]
                extern "system" {
                    fn RegDeleteTreeW(key: isize, sub: *const u16) -> i32;
                }
                RegDeleteTreeW(super::HKEY_CURRENT_USER, super::wide(key).as_ptr());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn command_quotes_path() {
        let e = super::entries(r"\\?\C:\Program Files\Workyt Ultra\workyt-ultra.exe");
        let cmd = &e.last().unwrap().2;
        assert_eq!(
            cmd,
            r#""C:\Program Files\Workyt Ultra\workyt-ultra.exe" "%1""#
        );
        assert!(e[0].0.ends_with(r"\.wkt"));
    }
}
