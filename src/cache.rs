//! Cache em `~/.cache/mosaic/store/`: as listas da página inicial e as
//! páginas dos apps, cada uma num arquivo JSON com a hora em que chegou. As
//! imagens ficam em `images/` (cache de disco do Qt, ver `include/app_id.h`).

use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::flathub::is_valid_app_id;
use crate::model::{AppDetail, AppSummary, Shelf};

/// Listas da página inicial valem 3 horas; a página de um app, um dia.
pub const SHELF_TTL: i64 = 3 * 60 * 60;
pub const DETAIL_TTL: i64 = 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry<T> {
    /// Quando chegou, instante Unix.
    pub fetched: i64,
    pub data: T,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Paths {
    pub dir: PathBuf,
}

impl<T> Entry<T> {
    /// Ainda vale; com o relógio para trás, não confia.
    pub fn is_fresh(&self, now: i64, ttl: i64) -> bool {
        (self.fetched..self.fetched + ttl).contains(&now)
    }
}

impl Paths {
    /// `$XDG_CACHE_HOME/mosaic/store`, ou `~/.cache/mosaic/store`.
    pub fn find() -> Self {
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let cache = std::env::var("XDG_CACHE_HOME").ok().filter(|d| !d.is_empty()).map(PathBuf::from);
        Self::from_cache_home(cache.unwrap_or_else(|| home.join(".cache")))
    }

    pub fn from_cache_home(cache_home: PathBuf) -> Self {
        Self { dir: cache_home.join("mosaic").join("store") }
    }

    pub fn shelf(&self, shelf: Shelf) -> PathBuf {
        self.dir.join(format!("{}.json", shelf.key()))
    }

    /// `None` para ids que não podem virar nome de arquivo.
    pub fn detail(&self, id: &str) -> Option<PathBuf> {
        is_valid_app_id(id).then(|| self.apps().join(format!("{id}.json")))
    }

    fn apps(&self) -> PathBuf {
        self.dir.join("apps")
    }

    pub fn images(&self) -> PathBuf {
        self.dir.join("images")
    }
}

/// Arquivo ausente, ilegível ou de outro formato: sem cache.
pub fn read_entry<T: DeserializeOwned>(path: &Path) -> Option<Entry<T>> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_entry<T: Serialize>(path: &Path, entry: &Entry<T>) {
    let Ok(json) = serde_json::to_string(entry) else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    // Escreve e renomeia: um travamento nunca deixa meio arquivo para trás.
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json).is_ok() {
        let _ = fs::rename(&tmp, path);
    }
}

/// Apaga as listas e páginas guardadas (as imagens ficam com o Qt).
pub fn clear(paths: &Paths) {
    for shelf in Shelf::ALL {
        let _ = fs::remove_file(paths.shelf(shelf));
    }
    let _ = fs::remove_dir_all(paths.apps());
}

// ---- Onde o cache mora: no disco ou em lugar nenhum (demonstração)

pub type ShelfEntry = Entry<Vec<AppSummary>>;
pub type DetailEntry = Entry<AppDetail>;

pub trait Store: Send {
    fn read_shelf(&self, shelf: Shelf) -> Option<ShelfEntry>;
    fn write_shelf(&self, shelf: Shelf, entry: &ShelfEntry);
    fn read_detail(&self, id: &str) -> Option<DetailEntry>;
    fn write_detail(&self, id: &str, entry: &DetailEntry);
    fn clear(&self);
}

/// Fábrica: a demonstração não lê nem grava nada.
pub fn build_store(demo: bool) -> Box<dyn Store> {
    match demo {
        true => Box::new(NoStore),
        false => Box::new(DiskStore { paths: Paths::find() }),
    }
}

struct DiskStore {
    paths: Paths,
}

impl Store for DiskStore {
    fn read_shelf(&self, shelf: Shelf) -> Option<ShelfEntry> {
        read_entry(&self.paths.shelf(shelf))
    }

    fn write_shelf(&self, shelf: Shelf, entry: &ShelfEntry) {
        write_entry(&self.paths.shelf(shelf), entry);
    }

    fn read_detail(&self, id: &str) -> Option<DetailEntry> {
        read_entry(&self.paths.detail(id)?)
    }

    fn write_detail(&self, id: &str, entry: &DetailEntry) {
        let Some(path) = self.paths.detail(id) else { return };
        write_entry(&path, entry);
    }

    fn clear(&self) {
        clear(&self.paths);
    }
}

struct NoStore;

impl Store for NoStore {
    fn read_shelf(&self, _shelf: Shelf) -> Option<ShelfEntry> {
        None
    }

    fn write_shelf(&self, _shelf: Shelf, _entry: &ShelfEntry) {}

    fn read_detail(&self, _id: &str) -> Option<DetailEntry> {
        None
    }

    fn write_detail(&self, _id: &str, _entry: &DetailEntry) {}

    fn clear(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AppSummary;

    fn sample() -> Entry<Vec<AppSummary>> {
        let app = AppSummary { id: "org.a.B".into(), name: "B".into(), installs: Some(3), ..Default::default() };
        Entry { fetched: 1_796_589_000, data: vec![app] }
    }

    fn temp_paths(tag: &str) -> Paths {
        Paths::from_cache_home(std::env::temp_dir().join(format!("mosaic-store-{tag}-{}", std::process::id())))
    }

    #[test]
    fn freshness() {
        let e = sample();
        assert!(e.is_fresh(1_796_589_000 + 10, SHELF_TTL));
        assert!(e.is_fresh(1_796_589_000 + SHELF_TTL - 1, SHELF_TTL));
        assert!(!e.is_fresh(1_796_589_000 + SHELF_TTL, SHELF_TTL));
        // Relógio voltou para trás: não confia.
        assert!(!e.is_fresh(1_796_589_000 - 60, SHELF_TTL));
    }

    #[test]
    fn file_names() {
        let p = Paths::from_cache_home(PathBuf::from("/k"));
        assert_eq!(p.dir, PathBuf::from("/k/mosaic/store"));
        assert_eq!(p.shelf(Shelf::Popular), PathBuf::from("/k/mosaic/store/popular.json"));
        assert_eq!(p.shelf(Shelf::Games), PathBuf::from("/k/mosaic/store/games.json"));
        assert_eq!(
            p.detail("org.gnome.Calculator"),
            Some(PathBuf::from("/k/mosaic/store/apps/org.gnome.Calculator.json"))
        );
        assert_eq!(p.detail("../../etc/passwd"), None);
        assert_eq!(p.images(), PathBuf::from("/k/mosaic/store/images"));
    }

    #[test]
    fn entry_json() {
        let json = serde_json::to_string(&sample()).unwrap();
        assert!(json.starts_with(r#"{"fetched":1796589000,"data":[{"id":"org.a.B","name":"B","#), "{json}");
        assert_eq!(serde_json::from_str::<Entry<Vec<AppSummary>>>(&json).unwrap(), sample());
    }

    #[test]
    fn written_and_read_back() {
        let paths = temp_paths("cache");
        let path = paths.shelf(Shelf::Recent);
        assert_eq!(read_entry::<Vec<AppSummary>>(&path), None);

        write_entry(&path, &sample());
        assert_eq!(read_entry::<Vec<AppSummary>>(&path), Some(sample()));
        assert!(!path.with_extension("json.tmp").exists());

        fs::write(&path, "{ quebrado").unwrap();
        assert_eq!(read_entry::<Vec<AppSummary>>(&path), None);

        let detail = paths.detail("org.a.B").unwrap();
        write_entry(&detail, &sample());
        clear(&paths);
        assert!(!path.exists() && !detail.exists());
        let _ = fs::remove_dir_all(paths.dir.parent().unwrap().parent().unwrap());
    }
}
