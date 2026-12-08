//! O que a tela recebe (como JSON): textos prontos ("gratuito", "210 mil
//! downloads", "12,3 MB"), se o app está instalado e as listas de cada pivô.
//! O QML só posiciona.

use std::collections::HashSet;
use std::path::Path;

use serde::Serialize;

use crate::model::{AppDetail, AppSummary, InstalledApp, Screenshot};
use crate::text::{format_count, format_installs, format_size};

pub const FREE: &str = "gratuito";
pub const INSTALLED: &str = "instalado";

/// Quantos blocos e quantos apps "atualizados recentemente" os destaques mostram.
pub const FEATURED_TILES: usize = 6;
pub const FEATURED_RECENT: usize = 10;

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct RowView {
    pub id: String,
    pub name: String,
    pub developer: String,
    pub summary: String,
    pub icon: String,
    pub glyph: String,
    pub tint: String,
    /// Nota de 0 a 5; -1 quando não há (o QML esconde as estrelas).
    pub rating: f64,
    /// Ao lado das estrelas, "(1.234)"; sem nota, "210 mil downloads".
    pub meta: String,
    /// "gratuito" ou "instalado".
    pub price: &'static str,
    pub installed: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct FeaturedView {
    pub hero: Option<RowView>,
    pub tiles: Vec<RowView>,
    pub recent: Vec<RowView>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactView {
    pub label: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct DetailView {
    pub row: RowView,
    pub description: String,
    pub screenshots: Vec<Screenshot>,
    /// "tamanho", "download", "versão", "licença", "desenvolvedor", só os que há.
    pub facts: Vec<FactView>,
    pub homepage: String,
    pub update: bool,
}

/// Como desenhar o ícone: URL, ou um ícone do Mosaic.Controls sobre uma cor.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Look {
    pub icon: String,
    pub glyph: String,
    pub tint: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct InstalledView {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub look: Look,
    /// "versão 51.1", ou "atualização disponível".
    pub subtitle: String,
    pub update: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ApkView {
    pub path: String,
    pub name: String,
}

/// O que a tela precisa saber sobre o que está instalado.
#[derive(Debug, Clone, Default)]
pub struct Installed {
    pub ids: HashSet<String>,
    pub updates: HashSet<String>,
}

impl Installed {
    pub fn new(apps: &[InstalledApp], updates: &[String]) -> Self {
        Self { ids: apps.iter().map(|a| a.id.clone()).collect(), updates: updates.iter().cloned().collect() }
    }

    pub fn has(&self, id: &str) -> bool {
        self.ids.contains(id)
    }

    pub fn has_update(&self, id: &str) -> bool {
        self.updates.contains(id)
    }
}

fn build_price(is_installed: bool) -> &'static str {
    match is_installed {
        true => INSTALLED,
        false => FREE,
    }
}

/// Com nota: o número de avaliações; sem nota: os downloads do mês.
fn build_meta(app: &AppSummary) -> String {
    match (app.rating, app.reviews, app.installs) {
        (Some(_), Some(reviews), _) => format!("({})", format_count(reviews)),
        (Some(_), None, _) => String::new(),
        (None, _, Some(installs)) => format_installs(installs),
        (None, _, None) => String::new(),
    }
}

pub fn build_row(app: &AppSummary, installed: &Installed) -> RowView {
    let is_installed = installed.has(&app.id);
    RowView {
        id: app.id.clone(),
        name: app.name.clone(),
        developer: app.developer.clone(),
        summary: app.summary.clone(),
        icon: app.icon.clone(),
        glyph: app.glyph.clone(),
        tint: app.tint.clone(),
        rating: app.rating.unwrap_or(-1.0),
        meta: build_meta(app),
        price: build_price(is_installed),
        installed: is_installed,
    }
}

pub fn build_rows(apps: &[AppSummary], installed: &Installed) -> Vec<RowView> {
    apps.iter().map(|app| build_row(app, installed)).collect()
}

/// "aplicativos": os mais baixados que não são jogos.
pub fn build_app_rows(popular: &[AppSummary], installed: &Installed) -> Vec<RowView> {
    let apps: Vec<AppSummary> = popular.iter().filter(|a| a.category != "game").cloned().collect();
    build_rows(&apps, installed)
}

/// O primeiro dos mais baixados em destaque, os seguintes em blocos e os
/// atualizados recentemente em lista.
pub fn build_featured(popular: &[AppSummary], recent: &[AppSummary], installed: &Installed) -> FeaturedView {
    let tiles = popular.iter().skip(1).take(FEATURED_TILES);
    FeaturedView {
        hero: popular.first().map(|app| build_row(app, installed)),
        tiles: tiles.map(|app| build_row(app, installed)).collect(),
        recent: build_rows(&recent[..recent.len().min(FEATURED_RECENT)], installed),
    }
}

/// SPDX como está; licença proprietária do Flathub em palavras.
pub fn build_license(spdx: &str) -> String {
    match spdx.starts_with("LicenseRef-proprietary") {
        true => "proprietária".to_string(),
        false => spdx.to_string(),
    }
}

fn build_facts(detail: &AppDetail) -> Vec<FactView> {
    let size = |bytes: Option<u64>| bytes.map(format_size).unwrap_or_default();
    let facts = [
        ("tamanho", size(detail.installed_size)),
        ("download", size(detail.download_size)),
        ("versão", detail.version.clone()),
        ("licença", build_license(&detail.license)),
        ("desenvolvedor", detail.app.developer.clone()),
    ];
    facts.into_iter().filter(|(_, value)| !value.is_empty()).map(|(label, value)| FactView { label, value }).collect()
}

pub fn build_detail(detail: &AppDetail, installed: &Installed) -> DetailView {
    DetailView {
        row: build_row(&detail.app, installed),
        description: detail.description.clone(),
        screenshots: detail.screenshots.clone(),
        facts: build_facts(detail),
        homepage: detail.homepage.clone(),
        update: installed.has_update(&detail.app.id),
    }
}

/// Página mínima de um app instalado que o Flathub não conhece.
pub fn build_fallback_detail(app: &InstalledApp) -> AppDetail {
    let summary = AppSummary { id: app.id.clone(), name: app.name.clone(), glyph: "apps".into(), ..Default::default() };
    AppDetail { app: summary, version: app.version.clone(), ..Default::default() }
}

fn build_subtitle(app: &InstalledApp, has_update: bool) -> String {
    match (has_update, app.version.is_empty()) {
        (true, _) => "atualização disponível".to_string(),
        (false, true) => String::new(),
        (false, false) => format!("versão {}", app.version),
    }
}

/// Em ordem alfabética; `find_look` diz como desenhar o ícone de cada id.
pub fn build_installed(
    apps: &[InstalledApp],
    installed: &Installed,
    find_look: &dyn Fn(&str) -> Look,
) -> Vec<InstalledView> {
    let mut sorted: Vec<&InstalledApp> = apps.iter().collect();
    sorted.sort_by_key(|app| app.name.to_lowercase());
    let build = |app: &&InstalledApp| {
        let update = installed.has_update(&app.id);
        InstalledView {
            id: app.id.clone(),
            name: app.name.clone(),
            look: find_look(&app.id),
            subtitle: build_subtitle(app, update),
            update,
        }
    };
    sorted.iter().map(build).collect()
}

pub fn build_apks(paths: &[std::path::PathBuf]) -> Vec<ApkView> {
    let build =
        |path: &std::path::PathBuf| ApkView { path: path.to_string_lossy().into_owned(), name: build_apk_name(path) };
    paths.iter().map(build).collect()
}

/// Nome curto de um APK para a lista: o arquivo sem a pasta.
pub fn build_apk_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// O AppStream não traz downloads nem categoria; vêm da lista de onde o app foi aberto.
pub fn fill_from_lists(detail: &mut AppDetail, lists: &[&[AppSummary]]) {
    let id = detail.app.id.as_str();
    let Some(known) = lists.iter().flat_map(|list| list.iter()).find(|app| app.id == id) else { return };
    detail.app.installs = detail.app.installs.or(known.installs);
    if detail.app.category.is_empty() {
        detail.app.category = known.category.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str, category: &str) -> AppSummary {
        AppSummary {
            id: id.into(),
            name: name.into(),
            developer: "Dev".into(),
            category: category.into(),
            icon: format!("https://x/{id}.png"),
            installs: Some(210_004),
            ..Default::default()
        }
    }

    fn installed_app(id: &str, name: &str, version: &str) -> InstalledApp {
        InstalledApp { id: id.into(), name: name.into(), version: version.into() }
    }

    fn nothing() -> Installed {
        Installed::default()
    }

    #[test]
    fn rows_from_flathub_show_downloads_instead_of_stars() {
        let row = build_row(&app("org.a.One", "One", "network"), &nothing());
        assert_eq!(row.rating, -1.0);
        assert_eq!(row.meta, "210 mil downloads");
        assert_eq!(row.price, "gratuito");
        assert!(!row.installed);
    }

    #[test]
    fn rows_with_a_rating_show_stars_and_the_count() {
        let mut rated = app("org.a.One", "One", "network");
        rated.rating = Some(4.5);
        rated.reviews = Some(1_234);
        let row = build_row(&rated, &nothing());
        assert_eq!((row.rating, row.meta.as_str()), (4.5, "(1.234)"));
        rated.reviews = None;
        assert_eq!(build_row(&rated, &nothing()).meta, "");
        let mut unknown = app("org.a.One", "One", "network");
        unknown.installs = None;
        assert_eq!(build_row(&unknown, &nothing()).meta, "");
    }

    #[test]
    fn installed_apps_say_so() {
        let installed = Installed::new(&[installed_app("org.a.One", "One", "1")], &[]);
        let row = build_row(&app("org.a.One", "One", "network"), &installed);
        assert!(row.installed);
        assert_eq!(row.price, "instalado");
    }

    #[test]
    fn apps_pivot_leaves_games_out() {
        let popular =
            [app("org.a.One", "One", "network"), app("org.g.Game", "Game", "game"), app("org.a.Two", "Two", "")];
        let ids: Vec<String> = build_app_rows(&popular, &nothing()).into_iter().map(|r| r.id).collect();
        assert_eq!(ids, vec!["org.a.One", "org.a.Two"]);
    }

    #[test]
    fn featured_has_a_hero_tiles_and_recent() {
        let popular: Vec<AppSummary> = (0..10).map(|i| app(&format!("org.p.A{i}"), &format!("A{i}"), "x")).collect();
        let recent: Vec<AppSummary> = (0..15).map(|i| app(&format!("org.r.B{i}"), &format!("B{i}"), "x")).collect();
        let f = build_featured(&popular, &recent, &nothing());
        assert_eq!(f.hero.unwrap().id, "org.p.A0");
        let tiles: Vec<String> = f.tiles.into_iter().map(|r| r.id).collect();
        assert_eq!(tiles, vec!["org.p.A1", "org.p.A2", "org.p.A3", "org.p.A4", "org.p.A5", "org.p.A6"]);
        assert_eq!(f.recent.len(), FEATURED_RECENT);
        assert_eq!(build_featured(&[], &[], &nothing()), FeaturedView::default());
    }

    #[test]
    fn licenses_for_people() {
        assert_eq!(build_license("GPL-3.0-or-later"), "GPL-3.0-or-later");
        assert_eq!(build_license("LicenseRef-proprietary=https://x/eula"), "proprietária");
        assert_eq!(build_license("LicenseRef-proprietary"), "proprietária");
        assert_eq!(build_license(""), "");
    }

    #[test]
    fn detail_facts_skip_what_is_missing() {
        let detail = AppDetail {
            app: app("org.a.One", "One", "network"),
            description: "Texto.".into(),
            license: "MIT".into(),
            version: "2.1".into(),
            installed_size: Some(12_345_678),
            download_size: None,
            ..Default::default()
        };
        let view = build_detail(&detail, &nothing());
        let facts: Vec<(&str, &str)> = view.facts.iter().map(|f| (f.label, f.value.as_str())).collect();
        assert_eq!(
            facts,
            vec![("tamanho", "12,3 MB"), ("versão", "2.1"), ("licença", "MIT"), ("desenvolvedor", "Dev")]
        );
        assert_eq!(view.row.id, "org.a.One");
        assert!(!view.update);
    }

    #[test]
    fn detail_knows_about_updates() {
        let installed = Installed::new(&[installed_app("org.a.One", "One", "1")], &["org.a.One".to_string()]);
        let detail =
            AppDetail { app: app("org.a.One", "One", "x"), download_size: Some(2_000_000), ..Default::default() };
        let view = build_detail(&detail, &installed);
        assert!(view.row.installed && view.update);
        assert_eq!(view.facts[0].label, "download");
    }

    #[test]
    fn fallback_detail_for_apps_flathub_does_not_know() {
        let local = installed_app("org.local.Thing", "Coisa", "0.3");
        let detail = build_fallback_detail(&local);
        assert_eq!(
            (detail.app.id.as_str(), detail.app.name.as_str(), detail.version.as_str()),
            ("org.local.Thing", "Coisa", "0.3")
        );
        assert_eq!(detail.app.glyph, "apps");
    }

    #[test]
    fn installed_list_is_alphabetical_with_updates_marked() {
        let apps = [
            installed_app("org.z.Zeta", "zeta", "1.0"),
            installed_app("org.a.Alfa", "Alfa", ""),
            installed_app("org.b.Beta", "Beta", "2"),
        ];
        let installed = Installed::new(&apps, &["org.b.Beta".to_string()]);
        let views = build_installed(&apps, &installed, &|id| Look { icon: format!("icon:{id}"), ..Default::default() });
        let names: Vec<&str> = views.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names, vec!["Alfa", "Beta", "zeta"]);
        assert_eq!(views[0].subtitle, "");
        assert_eq!((views[1].subtitle.as_str(), views[1].update), ("atualização disponível", true));
        assert_eq!(views[2].subtitle, "versão 1.0");
        assert_eq!(views[2].look.icon, "icon:org.z.Zeta");
        let json = serde_json::to_string(&views[2]).unwrap();
        assert!(json.contains(r#""icon":"icon:org.z.Zeta","glyph":"","tint":"""#), "{json}");
    }

    #[test]
    fn detail_borrows_downloads_from_the_lists() {
        let mut detail =
            AppDetail { app: AppSummary { id: "org.a.One".into(), ..Default::default() }, ..Default::default() };
        let popular = [app("org.a.Zero", "Zero", "x"), app("org.a.One", "One", "game")];
        fill_from_lists(&mut detail, &[&[], &popular]);
        assert_eq!((detail.app.installs, detail.app.category.as_str()), (Some(210_004), "game"));

        let mut known = detail.clone();
        known.app.installs = Some(5);
        fill_from_lists(&mut known, &[&popular]);
        assert_eq!(known.app.installs, Some(5), "o que a página já tem fica");
    }

    #[test]
    fn apk_rows() {
        let apks = build_apks(&[std::path::PathBuf::from("/home/u/Downloads/F-Droid.apk")]);
        assert_eq!(apks, vec![ApkView { path: "/home/u/Downloads/F-Droid.apk".into(), name: "F-Droid.apk".into() }]);
    }
}
