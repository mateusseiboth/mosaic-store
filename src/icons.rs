//! Ícone de um app instalado: o que o Flatpak exporta no aparelho (funciona
//! sem rede); senão, o ícone do Flathub por URL.

use std::path::{Path, PathBuf};

use crate::flathub::{build_icon_url, is_valid_app_id};

/// Em ordem de preferência: o tamanho que a lista usa, o vetorial, os demais.
const CANDIDATES: [(&str, &str); 5] =
    [("128x128", "png"), ("scalable", "svg"), ("256x256", "png"), ("64x64", "png"), ("512x512", "png")];

/// Ícone exportado pelo Flatpak do usuário (`<data_home>/flatpak/exports/...`).
pub fn find_exported_icon(id: &str, data_home: &Path) -> Option<PathBuf> {
    if !is_valid_app_id(id) {
        return None;
    }
    let hicolor = data_home.join("flatpak/exports/share/icons/hicolor");
    let build = |(size, ext): &(&str, &str)| hicolor.join(size).join("apps").join(format!("{id}.{ext}"));
    CANDIDATES.iter().map(build).find(|path| path.is_file())
}

/// URL para o `Image` do QML: o arquivo local ou o ícone do Flathub.
pub fn find_icon_url(id: &str, data_home: &Path) -> String {
    match find_exported_icon(id, data_home) {
        Some(path) => format!("file://{}", path.display()),
        None => build_icon_url(id),
    }
}

/// `$XDG_DATA_HOME`, ou `~/.local/share`.
pub fn find_data_home() -> PathBuf {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let named = std::env::var("XDG_DATA_HOME").ok().filter(|d| !d.is_empty()).map(PathBuf::from);
    named.unwrap_or_else(|| home.join(".local/share"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_home(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("mosaic-store-icons-{tag}-{}", std::process::id()))
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "x").unwrap();
    }

    #[test]
    fn prefers_the_128_png_then_scalable_then_others() {
        let home = temp_home("order");
        let icons = home.join("flatpak/exports/share/icons/hicolor");
        touch(&icons.join("64x64/apps/org.a.B.png"));
        assert_eq!(find_exported_icon("org.a.B", &home), Some(icons.join("64x64/apps/org.a.B.png")));
        touch(&icons.join("scalable/apps/org.a.B.svg"));
        assert_eq!(find_exported_icon("org.a.B", &home), Some(icons.join("scalable/apps/org.a.B.svg")));
        touch(&icons.join("128x128/apps/org.a.B.png"));
        assert_eq!(find_exported_icon("org.a.B", &home), Some(icons.join("128x128/apps/org.a.B.png")));
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn falls_back_to_the_flathub_url() {
        let home = temp_home("url");
        assert_eq!(find_exported_icon("org.a.B", &home), None);
        assert_eq!(find_icon_url("org.a.B", &home), "https://dl.flathub.org/media/icons/128x128/org.a.B.png");
        let icon = home.join("flatpak/exports/share/icons/hicolor/128x128/apps/org.a.B.png");
        touch(&icon);
        assert_eq!(find_icon_url("org.a.B", &home), format!("file://{}", icon.display()));
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn bad_ids_never_touch_the_disk() {
        assert_eq!(find_exported_icon("../../x", Path::new("/")), None);
    }
}
