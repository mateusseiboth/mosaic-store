mod bridge;
mod cache;
mod catalog;
mod command;
mod demo;
#[cfg(test)]
mod fixtures;
mod flathub;
mod flatpak;
mod icons;
mod library;
mod model;
mod operation;
mod packages;
mod text;
mod view;
mod waydroid;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Deixa o Theme compartilhado reler ~/.config/mosaic/theme.ini (cor de destaque ao vivo).
    // SAFETY: definido antes de qualquer outra thread começar.
    unsafe { std::env::set_var("QML_XHR_ALLOW_FILE_READ", "1") };
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("mosaic-store"));
    }
    bridge::qobject::set_desktop_file_name(&QString::from("org.mosaic.Store"));
    if let Some(mut engine) = engine.as_mut() {
        // A demonstração não grava nada no disco (nem o cache de imagens).
        if !is_demo() {
            let images = cache::Paths::find().images();
            bridge::qobject::install_disk_cache(engine.as_mut(), &QString::from(images.to_string_lossy().as_ref()));
        }
        engine.as_mut().add_import_path(&QString::from(controls_path().as_str()));
        engine.load(&QUrl::from("qrc:/qt/qml/Mosaic/Store/qml/Main.qml"));
    }
    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}

fn is_demo() -> bool {
    std::env::var("MOSAIC_STORE_DEMO").as_deref() == Ok("1")
}

/// Onde está o módulo QML compartilhado `Mosaic.Controls`: $MOSAIC_QML_PATH,
/// um checkout do mosaic-controls ao lado deste (desenvolvimento) ou a cópia
/// instalada.
fn controls_path() -> String {
    if let Ok(p) = std::env::var("MOSAIC_QML_PATH") {
        return p;
    }
    let dev = concat!(env!("CARGO_MANIFEST_DIR"), "/../mosaic-controls/qml");
    if std::path::Path::new(dev).join("Mosaic/Controls/qmldir").exists() {
        return dev.to_string();
    }
    "/usr/share/mosaic/qml".to_string()
}
