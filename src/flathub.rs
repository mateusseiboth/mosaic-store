//! API pública do Flathub (`https://flathub.org/api/v2`): endereços e leitura
//! das respostas (coleções, busca, AppStream do app e tamanho).

use serde_json::Value;

use crate::model::{AppDetail, AppSummary, Screenshot, Shelf};
use crate::text::clean_description;

pub const API: &str = "https://flathub.org/api/v2";
const ICONS: &str = "https://dl.flathub.org/media/icons/128x128";

/// Quantos apps cada lista da página inicial pede.
pub const SHELF_SIZE: u32 = 30;
/// Quantos resultados a busca pede.
pub const SEARCH_SIZE: u32 = 30;

/// Largura mínima de captura que fica boa na tela do telefone.
const SCREENSHOT_WIDTH: u64 = 400;

/// Ids Flatpak (`org.gnome.Calculator`): letras, números, `.`, `_` e `-`, com
/// ao menos um ponto. Barra, espaço e "-" no começo nunca passam: o id vai
/// para URLs, nomes de arquivo e argumentos do `flatpak`.
pub fn is_valid_app_id(id: &str) -> bool {
    let allowed = id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    let first_ok = id.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
    allowed && first_ok && id.contains('.') && !id.contains("..") && id.len() <= 255
}

pub fn build_shelf_url(shelf: Shelf, per_page: u32) -> String {
    let path = match shelf {
        Shelf::Popular => "collection/popular",
        Shelf::Recent => "collection/recently-updated",
        Shelf::Games => "collection/category/game",
    };
    format!("{API}/{path}?page=1&per_page={per_page}")
}

pub fn build_search_url() -> String {
    format!("{API}/search")
}

pub fn build_search_body(query: &str, per_page: u32) -> String {
    let query = serde_json::to_string(query).unwrap_or_else(|_| "\"\"".to_string());
    format!(r#"{{"query":{query},"hits_per_page":{per_page},"page":1}}"#)
}

pub fn build_appstream_url(id: &str) -> String {
    format!("{API}/appstream/{id}")
}

pub fn build_summary_url(id: &str) -> String {
    format!("{API}/summary/{id}")
}

pub fn build_icon_url(id: &str) -> String {
    format!("{ICONS}/{id}.png")
}

fn parse_value(json: &str) -> Result<Value, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

/// Texto de um campo; `null` ou ausente vira "".
fn read_text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// `main_categories` vem como texto ou como lista.
fn read_category(hit: &Value) -> String {
    let category = hit.get("main_categories");
    let first = category.and_then(Value::as_array).and_then(|list| list.first());
    first.or(category).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn parse_hit(hit: &Value) -> Option<AppSummary> {
    let id = read_text(hit, "app_id");
    if !is_valid_app_id(&id) {
        return None;
    }
    Some(AppSummary {
        name: read_text(hit, "name"),
        developer: read_text(hit, "developer_name"),
        summary: read_text(hit, "summary"),
        icon: read_text(hit, "icon"),
        category: read_category(hit),
        installs: hit.get("installs_last_month").and_then(Value::as_u64),
        id,
        ..Default::default()
    })
}

/// Coleções e busca respondem `{"hits": [...]}`; itens sem id válido somem.
pub fn parse_hits(json: &str) -> Result<Vec<AppSummary>, String> {
    let value = parse_value(json)?;
    let hits = value.get("hits").and_then(Value::as_array).ok_or("resposta sem \"hits\"")?;
    Ok(hits.iter().filter_map(parse_hit).collect())
}

/// `developer_name` (antigo) ou `developer.name` (AppStream 1.0).
fn read_developer(app: &Value) -> String {
    let old = read_text(app, "developer_name");
    match old.is_empty() {
        true => app.get("developer").map(|d| read_text(d, "name")).unwrap_or_default(),
        false => old,
    }
}

/// `icon` no topo; senão o maior de `icons`.
fn read_icon(app: &Value) -> String {
    let top = read_text(app, "icon");
    if !top.is_empty() {
        return top;
    }
    let icons = app.get("icons").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let largest = icons.iter().max_by_key(|icon| read_width(icon));
    largest.map(|icon| read_text(icon, "url")).unwrap_or_default()
}

/// Largura em número ou em texto ("410").
fn read_width(value: &Value) -> u64 {
    let width = value.get("width");
    let as_text = width.and_then(Value::as_str).and_then(|w| w.parse().ok());
    width.and_then(Value::as_u64).or(as_text).unwrap_or(0)
}

/// A menor imagem com pelo menos `SCREENSHOT_WIDTH` de largura; senão a maior.
fn pick_screenshot(screenshot: &Value) -> Option<Screenshot> {
    let sizes = screenshot.get("sizes").and_then(Value::as_array)?;
    let wide_enough = sizes.iter().filter(|s| read_width(s) >= SCREENSHOT_WIDTH).min_by_key(|s| read_width(s));
    let chosen = wide_enough.or_else(|| sizes.iter().max_by_key(|s| read_width(s)))?;
    Some(Screenshot { url: read_text(chosen, "src"), tint: String::new() })
}

fn read_screenshots(app: &Value) -> Vec<Screenshot> {
    let list = app.get("screenshots").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    list.iter().filter_map(pick_screenshot).filter(|s| !s.url.is_empty()).collect()
}

fn read_version(app: &Value) -> String {
    let releases = app.get("releases").and_then(Value::as_array);
    releases.and_then(|r| r.first()).map(|r| read_text(r, "version")).unwrap_or_default()
}

fn read_homepage(app: &Value) -> String {
    app.get("urls").map(|urls| read_text(urls, "homepage")).unwrap_or_default()
}

pub fn parse_appstream(json: &str) -> Result<AppDetail, String> {
    let app = parse_value(json)?;
    let id = read_text(&app, "id");
    if !is_valid_app_id(&id) {
        return Err("AppStream sem id".to_string());
    }
    let summary = AppSummary {
        name: read_text(&app, "name"),
        developer: read_developer(&app),
        summary: read_text(&app, "summary"),
        icon: read_icon(&app),
        category: String::new(),
        id,
        ..Default::default()
    };
    Ok(AppDetail {
        app: summary,
        description: clean_description(&read_text(&app, "description")),
        license: read_text(&app, "project_license"),
        version: read_version(&app),
        homepage: read_homepage(&app),
        screenshots: read_screenshots(&app),
        installed_size: None,
        download_size: None,
    })
}

/// `(instalado, download)` em bytes.
pub fn parse_sizes(json: &str) -> (Option<u64>, Option<u64>) {
    let Ok(value) = parse_value(json) else { return (None, None) };
    let read = |key: &str| value.get(key).and_then(Value::as_u64);
    (read("installed_size"), read("download_size"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{APPSTREAM_JSON, APPSTREAM_MINIMAL_JSON, COLLECTION_JSON, SUMMARY_JSON};

    #[test]
    fn app_ids_are_checked_before_going_into_urls_and_commands() {
        assert!(is_valid_app_id("org.gnome.Calculator"));
        assert!(is_valid_app_id("io.github.some_one.App-Name"));
        assert!(!is_valid_app_id(""));
        assert!(!is_valid_app_id("org.gnome/../x"));
        assert!(!is_valid_app_id("--user"));
        assert!(!is_valid_app_id("a b"));
        assert!(!is_valid_app_id("noDots"));
    }

    #[test]
    fn shelf_urls() {
        assert_eq!(
            build_shelf_url(Shelf::Popular, 30),
            "https://flathub.org/api/v2/collection/popular?page=1&per_page=30"
        );
        assert_eq!(
            build_shelf_url(Shelf::Recent, 20),
            "https://flathub.org/api/v2/collection/recently-updated?page=1&per_page=20"
        );
        assert_eq!(
            build_shelf_url(Shelf::Games, 10),
            "https://flathub.org/api/v2/collection/category/game?page=1&per_page=10"
        );
    }

    #[test]
    fn search_is_a_json_post() {
        assert_eq!(build_search_url(), "https://flathub.org/api/v2/search");
        assert_eq!(build_search_body("editor \"md\"", 30), r#"{"query":"editor \"md\"","hits_per_page":30,"page":1}"#);
    }

    #[test]
    fn app_urls() {
        assert_eq!(
            build_appstream_url("org.gnome.Calculator"),
            "https://flathub.org/api/v2/appstream/org.gnome.Calculator"
        );
        assert_eq!(
            build_summary_url("org.gnome.Calculator"),
            "https://flathub.org/api/v2/summary/org.gnome.Calculator"
        );
        assert_eq!(
            build_icon_url("org.gnome.Calculator"),
            "https://dl.flathub.org/media/icons/128x128/org.gnome.Calculator.png"
        );
    }

    #[test]
    fn hits_become_summaries() {
        let apps = parse_hits(COLLECTION_JSON).unwrap();
        assert_eq!(apps.len(), 3, "o item sem app_id é descartado");
        assert_eq!(
            apps[0],
            AppSummary {
                id: "org.mozilla.firefox".into(),
                name: "Firefox".into(),
                developer: "Mozilla".into(),
                summary: "Fast, Private & Safe Web Browser".into(),
                icon: "https://dl.flathub.org/media/icons/128x128/org.mozilla.firefox.png".into(),
                category: "network".into(),
                installs: Some(210_004),
                ..Default::default()
            }
        );
    }

    #[test]
    fn hits_tolerate_nulls_and_category_lists() {
        let apps = parse_hits(COLLECTION_JSON).unwrap();
        assert_eq!((apps[1].category.as_str(), apps[1].developer.as_str()), ("game", ""));
        assert_eq!((apps[2].icon.as_str(), apps[2].summary.as_str(), apps[2].installs), ("", "", None));
    }

    #[test]
    fn broken_json_is_an_error() {
        assert!(parse_hits("{").is_err());
        assert!(parse_hits(r#"{"hits": 3}"#).is_err());
        assert!(parse_appstream("[]").is_err());
    }

    #[test]
    fn appstream_becomes_the_app_page() {
        let detail = parse_appstream(APPSTREAM_JSON).unwrap();
        assert_eq!(detail.app.id, "org.gnome.Calculator");
        assert_eq!(detail.app.name, "Calculator");
        assert_eq!(detail.app.developer, "The GNOME Project");
        assert_eq!(detail.app.summary, "Perform arithmetic, scientific or financial calculations");
        assert!(detail.app.icon.ends_with("/icons/128x128/org.gnome.Calculator.png"));
        assert_eq!(
            detail.description,
            "Calculator is an application that solves mathematical equations.\n\n• logarithms\n• factorials"
        );
        assert_eq!(detail.license, "GPL-3.0-or-later");
        assert_eq!(detail.version, "51.1");
        assert_eq!(detail.homepage, "https://apps.gnome.org/Calculator");
    }

    #[test]
    fn screenshots_pick_a_phone_sized_image() {
        let detail = parse_appstream(APPSTREAM_JSON).unwrap();
        let urls: Vec<&str> = detail.screenshots.iter().map(|s| s.url.as_str()).collect();
        // A menor com pelo menos 400 de largura; senão a maior que houver.
        assert_eq!(
            urls,
            vec![
                "https://dl.flathub.org/media/org/gnome/Calculator/e38/screenshots/image-1_orig.png",
                "https://dl.flathub.org/media/org/gnome/Calculator/e38/screenshots/image-2_112x181@1.png",
            ]
        );
    }

    #[test]
    fn newer_appstream_shapes_are_read_too() {
        let detail = parse_appstream(APPSTREAM_MINIMAL_JSON).unwrap();
        assert_eq!(detail.app.developer, "Example Ltd");
        assert_eq!(detail.app.icon, "https://example.org/tool-128.png");
        assert_eq!(detail.license, "LicenseRef-proprietary=https://example.org/eula");
        assert_eq!((detail.version.as_str(), detail.homepage.as_str()), ("", ""));
        assert_eq!(detail.description, "Plain text description.");
        assert!(detail.screenshots.is_empty());
    }

    #[test]
    fn sizes_come_from_the_summary() {
        assert_eq!(parse_sizes(SUMMARY_JSON), (Some(5_081_088), Some(1_955_737)));
        assert_eq!(parse_sizes("{}"), (None, None));
        assert_eq!(parse_sizes("nada"), (None, None));
    }
}
