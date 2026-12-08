//! O Waydroid (apps Android): comandos, leitura de `waydroid app list` e os
//! APKs encontrados nas pastas do usuário.

use std::fs;
use std::path::{Path, PathBuf};

use crate::command::CommandLine;
use crate::model::{AndroidApp, AndroidList};

/// Nome de pacote Android: partes separadas por ponto, cada uma começando
/// por letra, só letras, números e `_`.
pub fn is_valid_package(package: &str) -> bool {
    let parts: Vec<&str> = package.split('.').collect();
    let is_valid_part = |part: &&str| {
        part.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    parts.len() >= 2 && parts.iter().all(is_valid_part)
}

pub fn build_list() -> CommandLine {
    CommandLine::new("waydroid", &["app", "list"])
}

pub fn build_launch(package: &str) -> CommandLine {
    CommandLine::new("waydroid", &["app", "launch"]).with_arg(package)
}

pub fn build_install(apk: &str) -> CommandLine {
    CommandLine::new("waydroid", &["app", "install"]).with_arg(apk)
}

/// Blocos "Name: …" seguidos de "packageName: …"; com a sessão parada o
/// `waydroid` só avisa e a lista vem vazia.
pub fn parse_list(output: &str) -> AndroidList {
    let mut apps = Vec::new();
    let mut name: Option<String> = None;
    for line in output.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("Name:") {
            name = Some(value.trim().to_string());
            continue;
        }
        let Some(package) = line.strip_prefix("packageName:").map(str::trim) else { continue };
        if let Some(name) = name.take().filter(|_| is_valid_package(package)) {
            apps.push(AndroidApp { name, package: package.to_string() });
        }
    }
    apps.sort_by_key(|app| app.name.to_lowercase());
    let stopped = output.to_lowercase().contains("session is stopped");
    AndroidList { apps, stopped }
}

pub fn is_apk(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("apk"))
}

fn list_apks(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_file() && is_apk(p)).collect()
}

/// Os APKs no primeiro nível de cada pasta, em ordem alfabética.
pub fn find_apks(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut apks: Vec<PathBuf> = dirs.iter().flat_map(|dir| list_apks(dir)).collect();
    apks.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default());
    apks.dedup();
    apks
}

/// Onde procurar APKs: a pasta de downloads do usuário (com os nomes comuns).
pub fn find_download_dirs() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let named = std::env::var("XDG_DOWNLOAD_DIR").ok().filter(|d| !d.is_empty()).map(PathBuf::from);
    let common = ["Downloads", "Transferências", "Download"].map(|name| home.join(name));
    named.into_iter().chain(common).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{WAYDROID_LIST, WAYDROID_STOPPED};
    use std::fs;

    #[test]
    fn package_names_are_checked() {
        assert!(is_valid_package("org.fdroid.fdroid"));
        assert!(is_valid_package("com.android.settings"));
        assert!(!is_valid_package("--help"));
        assert!(!is_valid_package("rm -rf"));
        assert!(!is_valid_package("semponto"));
        assert!(!is_valid_package(""));
    }

    #[test]
    fn commands() {
        assert_eq!(build_list().to_line(), "waydroid app list");
        assert_eq!(build_launch("org.fdroid.fdroid").to_line(), "waydroid app launch org.fdroid.fdroid");
        assert_eq!(
            build_install("/home/u/Downloads/F Droid.apk").args,
            vec!["app", "install", "/home/u/Downloads/F Droid.apk"]
        );
    }

    #[test]
    fn app_list_is_sorted_by_name() {
        let list = parse_list(WAYDROID_LIST);
        assert!(!list.stopped);
        assert_eq!(
            list.apps,
            vec![
                AndroidApp { name: "Aurora Store".into(), package: "com.aurora.store".into() },
                AndroidApp { name: "F-Droid".into(), package: "org.fdroid.fdroid".into() },
                AndroidApp { name: "Settings".into(), package: "com.android.settings".into() },
            ]
        );
    }

    #[test]
    fn stopped_session_is_reported() {
        assert_eq!(parse_list(WAYDROID_STOPPED), AndroidList { apps: vec![], stopped: true });
        assert_eq!(parse_list(""), AndroidList::default());
    }

    #[test]
    fn a_name_without_package_is_skipped() {
        let list = parse_list("Name: Órfão\nName: Ok\npackageName: org.ok.app\n");
        assert_eq!(list.apps, vec![AndroidApp { name: "Ok".into(), package: "org.ok.app".into() }]);
    }

    #[test]
    fn apks_are_found_in_the_given_folders() {
        let dir = std::env::temp_dir().join(format!("mosaic-store-apk-{}", std::process::id()));
        let _ = fs::create_dir_all(dir.join("sub"));
        for name in ["b.apk", "A.APK", "notes.txt", "sub/deep.apk"] {
            fs::write(dir.join(name), "x").unwrap();
        }
        let found = find_apks(&[dir.clone(), dir.join("nao-existe")]);
        let names: Vec<String> = found.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["A.APK", "b.apk"], "só o primeiro nível, em ordem alfabética");
        assert!(is_apk(Path::new("/x/y.Apk")));
        assert!(!is_apk(Path::new("/x/apk")));
        let _ = fs::remove_dir_all(&dir);
    }
}
