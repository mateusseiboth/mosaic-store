//! Elemento QML `Store`: as listas da loja, a página do app, a busca, os
//! instalados e os apps Android como JSON, mais as ações (instalar, remover,
//! atualizar tudo, abrir, instalar APK). Duas threads de trabalho: uma para o
//! catálogo (rede e cache) e uma para os pacotes (o `flatpak` demora, e a loja
//! continua navegável enquanto ele roda). Os resultados voltam para a thread
//! do Qt pela fila.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
        fn install_disk_cache(engine: Pin<&mut QQmlApplicationEngine>, dir: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// `FeaturedView`: destaque, blocos e atualizados recentemente.
        #[qproperty(QString, featured_json)]
        /// Lista de `RowView` dos aplicativos mais baixados.
        #[qproperty(QString, apps_json)]
        /// Lista de `RowView` dos jogos mais baixados.
        #[qproperty(QString, games_json)]
        /// Lista de `InstalledView`.
        #[qproperty(QString, installed_json)]
        /// `{available, stopped, apps}` do Waydroid.
        #[qproperty(QString, android_json)]
        /// Lista de `RowView` da última busca.
        #[qproperty(QString, results_json)]
        /// `DetailView` da página aberta, ou `null`.
        #[qproperty(QString, detail_json)]
        /// Lista de `ApkView` encontrados em Downloads.
        #[qproperty(QString, apks_json)]
        #[qproperty(bool, loading)]
        #[qproperty(bool, searching)]
        #[qproperty(bool, detail_loading)]
        /// Alvo do pedido em andamento (id, "*" para atualizar tudo, caminho do
        /// APK); "" quando não há nenhum.
        #[qproperty(QString, active_id)]
        /// "install", "uninstall", "update" ou "apk".
        #[qproperty(QString, active_kind)]
        /// De 0 a 1; -1 enquanto não se sabe (pontinhos correndo).
        #[qproperty(f64, progress)]
        #[qproperty(QString, notice)]
        #[qproperty(QString, search_notice)]
        #[qproperty(QString, detail_notice)]
        #[qproperty(QString, operation_notice)]
        #[qproperty(bool, has_android)]
        #[qproperty(i32, updates)]
        #[qproperty(bool, demo)]
        type Store = super::StoreRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Store>);
        #[qinvokable]
        fn search(self: Pin<&mut Store>, query: &QString);
        #[qinvokable]
        fn open_detail(self: Pin<&mut Store>, id: &QString);
        #[qinvokable]
        fn install(self: Pin<&mut Store>, id: &QString);
        #[qinvokable]
        fn uninstall(self: Pin<&mut Store>, id: &QString);
        #[qinvokable]
        fn update_all(self: Pin<&mut Store>);
        #[qinvokable]
        fn install_apk(self: Pin<&mut Store>, path: &QString);
        #[qinvokable]
        fn launch(self: Pin<&mut Store>, id: &QString);
        #[qinvokable]
        fn launch_android(self: Pin<&mut Store>, package: &QString);
        #[qinvokable]
        fn find_apks(self: Pin<&mut Store>);
        #[qinvokable]
        fn clear_cache(self: Pin<&mut Store>);
    }

    impl cxx_qt::Threading for Store {}
    impl cxx_qt::Initialize for Store {}
}

use core::pin::Pin;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde::Serialize;

use crate::cache;
use crate::catalog::build_catalog;
use crate::demo;
use crate::icons;
use crate::library::Library;
use crate::model::{AndroidList, AppDetail, AppSummary, InstalledApp, Shelf};
use crate::operation::Operation;
use crate::packages::{Packages, build_packages};
use crate::view::{self, Installed, Look};
use crate::waydroid;

// Texto de tela: curto, diz o que houve e o que fazer.
const LOAD_NOTICE: &str = "Não foi possível carregar a loja. Verifique a conexão.";
const REFRESH_NOTICE: &str = "Não foi possível atualizar. Verifique a conexão.";
const SEARCH_NOTICE: &str = "Não foi possível pesquisar. Verifique a conexão.";
const DETAIL_NOTICE: &str = "Não foi possível abrir este app. Verifique a conexão.";
const LAUNCH_NOTICE: &str = "Não foi possível abrir o app.";

enum CatalogJob {
    Shelves { force: bool },
    Search { serial: u64, query: String },
    Detail { serial: u64, id: String },
    Clear,
}

enum PackagesJob {
    Refresh,
    Run(Operation),
    Launch(String),
    LaunchAndroid(String),
}

#[derive(Serialize)]
struct AndroidView<'a> {
    available: bool,
    stopped: bool,
    apps: &'a [crate::model::AndroidApp],
}

#[derive(Default)]
pub struct StoreRust {
    featured_json: QString,
    apps_json: QString,
    games_json: QString,
    installed_json: QString,
    android_json: QString,
    results_json: QString,
    detail_json: QString,
    apks_json: QString,
    loading: bool,
    searching: bool,
    detail_loading: bool,
    active_id: QString,
    active_kind: QString,
    progress: f64,
    notice: QString,
    search_notice: QString,
    detail_notice: QString,
    operation_notice: QString,
    has_android: bool,
    updates: i32,
    demo: bool,

    shelves: HashMap<&'static str, Vec<AppSummary>>,
    results: Vec<AppSummary>,
    detail: Option<AppDetail>,
    detail_id: String,
    installed_apps: Vec<InstalledApp>,
    update_ids: Vec<String>,
    android: AndroidList,
    data_home: PathBuf,
    /// Número da última busca e da última página pedida; respostas antigas são descartadas.
    search_serial: u64,
    detail_serial: u64,
    catalog_jobs: Option<Sender<CatalogJob>>,
    packages_jobs: Option<Sender<PackagesJob>>,
}

impl cxx_qt::Initialize for qobject::Store {
    fn initialize(mut self: Pin<&mut Self>) {
        let demo = crate::is_demo();
        {
            let mut r = self.as_mut().rust_mut();
            r.demo = demo;
            r.data_home = icons::find_data_home();
        }
        self.as_mut().set_demo(demo);
        self.as_mut().set_featured_json(QString::from("{}"));
        self.as_mut().set_detail_json(QString::from("null"));
        self.as_mut().set_android_json(QString::from(r#"{"available":false,"stopped":false,"apps":[]}"#));
        self.as_mut().publish_all();
        self.as_mut().set_results_json(QString::from("[]"));
        self.as_mut().set_apks_json(QString::from("[]"));

        let (catalog_tx, catalog_rx) = mpsc::channel::<CatalogJob>();
        let (packages_tx, packages_rx) = mpsc::channel::<PackagesJob>();
        {
            let mut r = self.as_mut().rust_mut();
            r.catalog_jobs = Some(catalog_tx);
            r.packages_jobs = Some(packages_tx);
        }
        let qt = self.qt_thread();
        let qt_packages = qt.clone();
        std::thread::spawn(move || run_catalog(catalog_rx, qt, demo));
        std::thread::spawn(move || run_packages(packages_rx, qt_packages, demo));

        // Abre com o que está no cache; a rede vem em segundo plano.
        self.as_mut().set_loading(true);
        self.as_mut().send_catalog(CatalogJob::Shelves { force: false });
        self.as_mut().send_packages(PackagesJob::Refresh);
    }
}

fn now() -> i64 {
    let elapsed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    elapsed.map(|d| i64::try_from(d.as_secs()).unwrap_or(0)).unwrap_or(0)
}

// ---- Thread do catálogo

fn run_catalog(rx: Receiver<CatalogJob>, qt: CxxQtThread<qobject::Store>, demo: bool) {
    let library = Library::new(build_catalog(demo), cache::build_store(demo));
    for job in rx {
        match job {
            CatalogJob::Shelves { force } => load_shelves(&library, &qt, force),
            CatalogJob::Search { serial, query } => {
                let result = library.find_search(&query);
                let _ = qt.queue(move |o| o.on_found(serial, result));
            }
            CatalogJob::Detail { serial, id } => {
                let result = library.find_detail(&id, now());
                let _ = qt.queue(move |o| o.on_detail(serial, id, result));
            }
            CatalogJob::Clear => library.clear(),
        }
    }
}

/// Primeiro o que está no cache (a tela enche na hora), depois a rede.
fn load_shelves(library: &Library, qt: &CxxQtThread<qobject::Store>, force: bool) {
    let now = now();
    for shelf in Shelf::ALL {
        let Some(apps) = library.read_cached_shelf(shelf) else { continue };
        let _ = qt.queue(move |o| o.on_shelf(shelf, apps));
    }
    let mut failed = false;
    for shelf in Shelf::ALL.into_iter().filter(|s| library.needs_refresh(*s, now, force)) {
        match library.refresh_shelf(shelf, now) {
            Ok(apps) => {
                let _ = qt.queue(move |o| o.on_shelf(shelf, apps));
            }
            Err(error) => {
                eprintln!("mosaic-store: lista {}: {error}", shelf.key());
                failed = true;
            }
        }
    }
    let _ = qt.queue(move |o| o.on_shelves_done(failed));
}

// ---- Thread dos pacotes

fn run_packages(rx: Receiver<PackagesJob>, qt: CxxQtThread<qobject::Store>, demo: bool) {
    let mut packages = build_packages(demo);
    let has_android = packages.has_android();
    let _ = qt.queue(move |o| o.set_has_android(has_android));
    for job in rx {
        match job {
            PackagesJob::Refresh => refresh_packages(packages.as_mut(), &qt),
            PackagesJob::Run(operation) => {
                run_operation(packages.as_mut(), &qt, operation);
                refresh_packages(packages.as_mut(), &qt);
            }
            PackagesJob::Launch(id) => report_launch(packages.launch(&id), &qt),
            PackagesJob::LaunchAndroid(package) => report_launch(packages.launch_android(&package), &qt),
        }
    }
}

/// Instalados primeiro; as atualizações perguntam ao remoto e demoram mais.
fn refresh_packages(packages: &mut dyn Packages, qt: &CxxQtThread<qobject::Store>) {
    let installed = packages.list_installed();
    let _ = qt.queue(move |o| o.on_installed(installed));
    if packages.has_android() {
        let android = packages.list_android();
        let _ = qt.queue(move |o| o.on_android(android));
    }
    let updates = packages.list_updates();
    let _ = qt.queue(move |o| o.on_updates(updates));
}

fn run_operation(packages: &mut dyn Packages, qt: &CxxQtThread<qobject::Store>, operation: Operation) {
    let mut report = |value: f64| {
        let _ = qt.queue(move |o| o.set_progress(value));
    };
    let result = packages.run(&operation, &mut report);
    let _ = qt.queue(move |o| o.on_finished(operation, result));
}

fn report_launch(result: Result<(), String>, qt: &CxxQtThread<qobject::Store>) {
    let Err(error) = result else { return };
    eprintln!("mosaic-store: abrir: {error}");
    let _ = qt.queue(|o| o.set_operation_notice(QString::from(LAUNCH_NOTICE)));
}

fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

fn to_qstring(text: String) -> QString {
    QString::from(&text)
}

impl qobject::Store {
    fn send_catalog(self: Pin<&mut Self>, job: CatalogJob) {
        if let Some(tx) = &self.catalog_jobs {
            let _ = tx.send(job);
        }
    }

    fn send_packages(self: Pin<&mut Self>, job: PackagesJob) {
        if let Some(tx) = &self.packages_jobs {
            let _ = tx.send(job);
        }
    }

    fn installed(&self) -> Installed {
        Installed::new(&self.installed_apps, &self.update_ids)
    }

    fn shelf(&self, shelf: Shelf) -> &[AppSummary] {
        self.shelves.get(shelf.key()).map(Vec::as_slice).unwrap_or_default()
    }

    /// Como desenhar o ícone de um app instalado: o da demonstração, o
    /// exportado pelo Flatpak ou o do Flathub.
    fn find_look(&self, id: &str) -> Look {
        match self.demo {
            true => demo::find_detail(id)
                .map(|d| Look { icon: String::new(), glyph: d.app.glyph, tint: d.app.tint })
                .unwrap_or_default(),
            false => {
                Look { icon: icons::find_icon_url(id, &self.data_home), glyph: "apps".into(), tint: String::new() }
            }
        }
    }

    // ---- Publicação (o "instalado" de cada linha depende da lista de instalados)

    fn publish_all(mut self: Pin<&mut Self>) {
        self.as_mut().publish_shelves();
        self.as_mut().publish_results();
        self.as_mut().publish_detail();
        self.as_mut().publish_installed();
    }

    fn publish_shelves(mut self: Pin<&mut Self>) {
        let installed = self.installed();
        let featured = view::build_featured(self.shelf(Shelf::Popular), self.shelf(Shelf::Recent), &installed);
        let apps = view::build_app_rows(self.shelf(Shelf::Popular), &installed);
        let games = view::build_rows(self.shelf(Shelf::Games), &installed);
        self.as_mut().set_featured_json(to_qstring(to_json(&featured)));
        self.as_mut().set_apps_json(to_qstring(to_json(&apps)));
        self.as_mut().set_games_json(to_qstring(to_json(&games)));
    }

    fn publish_results(mut self: Pin<&mut Self>) {
        let rows = view::build_rows(&self.results, &self.installed());
        self.as_mut().set_results_json(to_qstring(to_json(&rows)));
    }

    fn publish_detail(mut self: Pin<&mut Self>) {
        let json = match &self.detail {
            Some(detail) => to_json(&view::build_detail(detail, &self.installed())),
            None => "null".to_string(),
        };
        self.as_mut().set_detail_json(to_qstring(json));
    }

    fn publish_installed(mut self: Pin<&mut Self>) {
        let rows = view::build_installed(&self.installed_apps, &self.installed(), &|id| self.find_look(id));
        let updates = self.update_ids.iter().filter(|id| self.installed_apps.iter().any(|a| &a.id == *id)).count();
        self.as_mut().set_installed_json(to_qstring(to_json(&rows)));
        self.as_mut().set_updates(i32::try_from(updates).unwrap_or(0));
    }

    fn publish_android(mut self: Pin<&mut Self>) {
        let view = AndroidView { available: self.has_android, stopped: self.android.stopped, apps: &self.android.apps };
        let json = to_json(&view);
        self.as_mut().set_android_json(to_qstring(json));
    }

    // ---- Catálogo

    fn refresh(mut self: Pin<&mut Self>) {
        self.as_mut().set_loading(true);
        self.as_mut().set_notice(QString::from(""));
        self.as_mut().send_catalog(CatalogJob::Shelves { force: true });
        self.as_mut().send_packages(PackagesJob::Refresh);
    }

    fn on_shelf(mut self: Pin<&mut Self>, shelf: Shelf, apps: Vec<AppSummary>) {
        self.as_mut().rust_mut().shelves.insert(shelf.key(), apps);
        self.as_mut().publish_shelves();
    }

    /// Sem nada para mostrar, a loja não carregou; com o cache na tela, só não atualizou.
    fn on_shelves_done(mut self: Pin<&mut Self>, failed: bool) {
        self.as_mut().set_loading(false);
        let empty = self.shelves.is_empty();
        let notice = match (failed, empty) {
            (false, _) => "",
            (true, true) => LOAD_NOTICE,
            (true, false) => REFRESH_NOTICE,
        };
        self.as_mut().set_notice(QString::from(notice));
    }

    fn search(mut self: Pin<&mut Self>, query: &QString) {
        let query = query.to_string().trim().to_string();
        let serial = self.search_serial + 1;
        self.as_mut().rust_mut().search_serial = serial;
        self.as_mut().set_search_notice(QString::from(""));
        if query.is_empty() {
            self.as_mut().set_searching(false);
            self.as_mut().show_results(Vec::new());
            return;
        }
        self.as_mut().set_searching(true);
        self.as_mut().send_catalog(CatalogJob::Search { serial, query });
    }

    fn on_found(mut self: Pin<&mut Self>, serial: u64, result: Result<Vec<AppSummary>, String>) {
        if serial != self.search_serial {
            return;
        }
        self.as_mut().set_searching(false);
        match result {
            Ok(apps) => self.as_mut().show_results(apps),
            Err(error) => {
                eprintln!("mosaic-store: pesquisa: {error}");
                self.as_mut().show_results(Vec::new());
                self.as_mut().set_search_notice(QString::from(SEARCH_NOTICE));
            }
        }
    }

    fn show_results(mut self: Pin<&mut Self>, apps: Vec<AppSummary>) {
        self.as_mut().rust_mut().results = apps;
        self.as_mut().publish_results();
    }

    fn open_detail(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let serial = self.detail_serial + 1;
        {
            let mut r = self.as_mut().rust_mut();
            r.detail_serial = serial;
            r.detail = None;
            r.detail_id = id.clone();
        }
        self.as_mut().publish_detail();
        self.as_mut().set_detail_notice(QString::from(""));
        self.as_mut().set_operation_notice(QString::from(""));
        self.as_mut().set_detail_loading(true);
        self.as_mut().send_catalog(CatalogJob::Detail { serial, id });
    }

    fn on_detail(mut self: Pin<&mut Self>, serial: u64, id: String, result: Result<AppDetail, String>) {
        if serial != self.detail_serial {
            return;
        }
        self.as_mut().set_detail_loading(false);
        let mut detail = result.inspect_err(|e| eprintln!("mosaic-store: página de {id}: {e}")).ok();
        if let Some(detail) = detail.as_mut() {
            let lists =
                [self.shelf(Shelf::Popular), self.shelf(Shelf::Recent), self.shelf(Shelf::Games), &self.results];
            view::fill_from_lists(detail, &lists);
        }
        // Um app instalado que o Flathub não conhece ainda abre (com "abrir" e "desinstalar").
        let local = self.installed_apps.iter().find(|a| a.id == id).map(view::build_fallback_detail);
        let shown = detail.or(local);
        if shown.is_none() {
            self.as_mut().set_detail_notice(QString::from(DETAIL_NOTICE));
        }
        self.as_mut().rust_mut().detail = shown;
        self.as_mut().publish_detail();
    }

    fn clear_cache(mut self: Pin<&mut Self>) {
        self.as_mut().send_catalog(CatalogJob::Clear);
        self.as_mut().refresh();
    }

    // ---- Pacotes

    fn install(self: Pin<&mut Self>, id: &QString) {
        self.start(Operation::Install(id.to_string()));
    }

    fn uninstall(self: Pin<&mut Self>, id: &QString) {
        self.start(Operation::Uninstall(id.to_string()));
    }

    fn update_all(self: Pin<&mut Self>) {
        self.start(Operation::UpdateAll);
    }

    fn install_apk(self: Pin<&mut Self>, path: &QString) {
        self.start(Operation::InstallApk(path.to_string().trim().to_string()));
    }

    /// Um pedido por vez; pedidos com id ou caminho estranho nem saem daqui.
    fn start(mut self: Pin<&mut Self>, operation: Operation) {
        if !self.active_id.is_empty() || !operation.is_valid() {
            return;
        }
        self.as_mut().set_active_id(QString::from(operation.target()));
        self.as_mut().set_active_kind(QString::from(operation.kind()));
        self.as_mut().set_progress(-1.0);
        self.as_mut().set_operation_notice(QString::from(""));
        self.as_mut().send_packages(PackagesJob::Run(operation));
    }

    fn on_finished(mut self: Pin<&mut Self>, operation: Operation, result: Result<(), String>) {
        self.as_mut().set_active_id(QString::from(""));
        self.as_mut().set_active_kind(QString::from(""));
        self.as_mut().set_progress(-1.0);
        let Err(error) = result else { return };
        eprintln!("mosaic-store: {}: {error}", operation.kind());
        self.as_mut().set_operation_notice(QString::from(operation.failure_notice()));
    }

    fn on_installed(mut self: Pin<&mut Self>, result: Result<Vec<InstalledApp>, String>) {
        match result {
            Ok(apps) => self.as_mut().rust_mut().installed_apps = apps,
            Err(error) => eprintln!("mosaic-store: instalados: {error}"),
        }
        self.as_mut().publish_all();
    }

    fn on_updates(mut self: Pin<&mut Self>, result: Result<Vec<String>, String>) {
        match result {
            Ok(ids) => self.as_mut().rust_mut().update_ids = ids,
            Err(error) => eprintln!("mosaic-store: atualizações: {error}"),
        }
        self.as_mut().publish_installed();
        self.as_mut().publish_detail();
    }

    fn on_android(mut self: Pin<&mut Self>, result: Result<AndroidList, String>) {
        match result {
            Ok(list) => self.as_mut().rust_mut().android = list,
            Err(error) => eprintln!("mosaic-store: android: {error}"),
        }
        self.as_mut().publish_android();
    }

    fn launch(mut self: Pin<&mut Self>, id: &QString) {
        self.as_mut().set_operation_notice(QString::from(""));
        self.as_mut().send_packages(PackagesJob::Launch(id.to_string()));
    }

    fn launch_android(mut self: Pin<&mut Self>, package: &QString) {
        self.as_mut().set_operation_notice(QString::from(""));
        self.as_mut().send_packages(PackagesJob::LaunchAndroid(package.to_string()));
    }

    /// Os APKs da pasta de downloads (na demonstração, uma lista inventada).
    fn find_apks(mut self: Pin<&mut Self>) {
        let paths = match self.demo {
            true => demo::list_apks(),
            false => waydroid::find_apks(&waydroid::find_download_dirs()),
        };
        let json = to_json(&view::build_apks(&paths));
        self.as_mut().set_apks_json(to_qstring(json));
    }
}
