use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        "qml/Main.qml",
        "qml/HomePage.qml",
        "qml/FeaturedSection.qml",
        "qml/AppListSection.qml",
        "qml/InstalledSection.qml",
        "qml/AppPage.qml",
        "qml/SearchPage.qml",
        "qml/SettingsPage.qml",
        "qml/AppIcon.qml",
        "qml/AppRow.qml",
        "qml/AppTile.qml",
        "qml/HeroTile.qml",
        "qml/StarRating.qml",
        "qml/SectionHeader.qml",
        "qml/OperationStatus.qml",
        "qml/ScreenshotStrip.qml",
    ]
    .map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Store").qml_files(files))
        .qt_module("Quick")
        // Cache de disco das imagens (QNetworkDiskCache), ver include/app_id.h.
        .qt_module("Network")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
