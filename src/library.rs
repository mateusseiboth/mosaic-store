//! O catálogo com cache: abre com o que está guardado, busca de novo quando
//! venceu e, sem rede, continua mostrando o que já tinha.

use crate::cache::{DETAIL_TTL, Entry, SHELF_TTL, Store};
use crate::catalog::Catalog;
use crate::model::{AppDetail, AppSummary, Shelf};

pub struct Library {
    catalog: Box<dyn Catalog>,
    store: Box<dyn Store>,
}

impl Library {
    pub fn new(catalog: Box<dyn Catalog>, store: Box<dyn Store>) -> Self {
        Self { catalog, store }
    }

    pub fn read_cached_shelf(&self, shelf: Shelf) -> Option<Vec<AppSummary>> {
        self.store.read_shelf(shelf).map(|entry| entry.data)
    }

    /// Sem cache, cache vencido ou "atualizar" do usuário.
    pub fn needs_refresh(&self, shelf: Shelf, now: i64, force: bool) -> bool {
        let fresh = self.store.read_shelf(shelf).is_some_and(|entry| entry.is_fresh(now, SHELF_TTL));
        force || !fresh
    }

    pub fn refresh_shelf(&self, shelf: Shelf, now: i64) -> Result<Vec<AppSummary>, String> {
        let apps = self.catalog.find_shelf(shelf)?;
        self.store.write_shelf(shelf, &Entry { fetched: now, data: apps.clone() });
        Ok(apps)
    }

    pub fn find_search(&self, query: &str) -> Result<Vec<AppSummary>, String> {
        self.catalog.find_search(query)
    }

    /// Cache novo vale; senão busca, e sem rede volta ao cache velho.
    pub fn find_detail(&self, id: &str, now: i64) -> Result<AppDetail, String> {
        let cached = self.store.read_detail(id);
        if let Some(entry) = cached.as_ref().filter(|entry| entry.is_fresh(now, DETAIL_TTL)) {
            return Ok(entry.data.clone());
        }
        match self.catalog.find_detail(id) {
            Ok(detail) => {
                self.store.write_detail(id, &Entry { fetched: now, data: detail.clone() });
                Ok(detail)
            }
            Err(error) => cached.map(|entry| entry.data).ok_or(error),
        }
    }

    pub fn clear(&self) {
        self.store.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::{DetailEntry, ShelfEntry};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    const NOW: i64 = 1_796_589_000;

    fn app(id: &str) -> AppSummary {
        AppSummary { id: id.into(), name: id.into(), ..Default::default() }
    }

    fn detail(id: &str, version: &str) -> AppDetail {
        AppDetail { app: app(id), version: version.into(), ..Default::default() }
    }

    /// Catálogo de mentira: conta as chamadas e pode estar "sem rede".
    #[derive(Clone, Default)]
    struct FakeCatalog {
        calls: Arc<AtomicUsize>,
        offline: bool,
    }

    impl Catalog for FakeCatalog {
        fn find_shelf(&self, shelf: Shelf) -> Result<Vec<AppSummary>, String> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match self.offline {
                true => Err("sem rede".into()),
                false => Ok(vec![app(&format!("org.net.{}", shelf.key()))]),
            }
        }
        fn find_search(&self, query: &str) -> Result<Vec<AppSummary>, String> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(vec![app(&format!("org.q.{query}"))])
        }
        fn find_detail(&self, id: &str) -> Result<AppDetail, String> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match self.offline {
                true => Err("sem rede".into()),
                false => Ok(detail(id, "novo")),
            }
        }
    }

    #[derive(Clone, Default)]
    struct MemoryStore {
        shelves: Arc<Mutex<HashMap<&'static str, ShelfEntry>>>,
        details: Arc<Mutex<HashMap<String, DetailEntry>>>,
    }

    impl Store for MemoryStore {
        fn read_shelf(&self, shelf: Shelf) -> Option<ShelfEntry> {
            self.shelves.lock().unwrap().get(shelf.key()).cloned()
        }
        fn write_shelf(&self, shelf: Shelf, entry: &ShelfEntry) {
            self.shelves.lock().unwrap().insert(shelf.key(), entry.clone());
        }
        fn read_detail(&self, id: &str) -> Option<DetailEntry> {
            self.details.lock().unwrap().get(id).cloned()
        }
        fn write_detail(&self, id: &str, entry: &DetailEntry) {
            self.details.lock().unwrap().insert(id.to_string(), entry.clone());
        }
        fn clear(&self) {
            self.shelves.lock().unwrap().clear();
            self.details.lock().unwrap().clear();
        }
    }

    fn build(catalog: &FakeCatalog, store: &MemoryStore) -> Library {
        Library::new(Box::new(catalog.clone()), Box::new(store.clone()))
    }

    #[test]
    fn shelves_refresh_when_missing_stale_or_forced() {
        let (catalog, store) = (FakeCatalog::default(), MemoryStore::default());
        let library = build(&catalog, &store);
        assert!(library.needs_refresh(Shelf::Popular, NOW, false), "sem cache");
        store.write_shelf(Shelf::Popular, &Entry { fetched: NOW - 60, data: vec![app("org.c.Old")] });
        assert!(!library.needs_refresh(Shelf::Popular, NOW, false), "cache novo");
        assert!(library.needs_refresh(Shelf::Popular, NOW, true), "atualizar à força");
        assert!(library.needs_refresh(Shelf::Popular, NOW + SHELF_TTL, false), "cache vencido");
    }

    #[test]
    fn refreshed_shelves_are_stored() {
        let (catalog, store) = (FakeCatalog::default(), MemoryStore::default());
        let library = build(&catalog, &store);
        assert_eq!(library.read_cached_shelf(Shelf::Games), None);
        let apps = library.refresh_shelf(Shelf::Games, NOW).unwrap();
        assert_eq!(apps, vec![app("org.net.games")]);
        assert_eq!(store.read_shelf(Shelf::Games).unwrap().fetched, NOW);
        assert_eq!(library.read_cached_shelf(Shelf::Games), Some(apps));
    }

    #[test]
    fn a_failed_refresh_keeps_the_old_shelf() {
        let catalog = FakeCatalog { offline: true, ..Default::default() };
        let store = MemoryStore::default();
        store.write_shelf(Shelf::Recent, &Entry { fetched: NOW - SHELF_TTL * 2, data: vec![app("org.c.Old")] });
        let library = build(&catalog, &store);
        assert!(library.refresh_shelf(Shelf::Recent, NOW).is_err());
        assert_eq!(library.read_cached_shelf(Shelf::Recent), Some(vec![app("org.c.Old")]));
    }

    #[test]
    fn a_fresh_detail_comes_from_the_cache() {
        let (catalog, store) = (FakeCatalog::default(), MemoryStore::default());
        store.write_detail("org.a.B", &Entry { fetched: NOW - 60, data: detail("org.a.B", "guardado") });
        let library = build(&catalog, &store);
        assert_eq!(library.find_detail("org.a.B", NOW).unwrap().version, "guardado");
        assert_eq!(catalog.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_stale_detail_is_fetched_and_stored() {
        let (catalog, store) = (FakeCatalog::default(), MemoryStore::default());
        store.write_detail("org.a.B", &Entry { fetched: NOW - DETAIL_TTL, data: detail("org.a.B", "velho") });
        let library = build(&catalog, &store);
        assert_eq!(library.find_detail("org.a.B", NOW).unwrap().version, "novo");
        assert_eq!(store.read_detail("org.a.B").unwrap(), Entry { fetched: NOW, data: detail("org.a.B", "novo") });
    }

    #[test]
    fn offline_details_fall_back_to_the_stale_cache() {
        let catalog = FakeCatalog { offline: true, ..Default::default() };
        let store = MemoryStore::default();
        let library = build(&catalog, &store);
        assert!(library.find_detail("org.a.B", NOW).is_err());
        store.write_detail("org.a.B", &Entry { fetched: NOW - DETAIL_TTL * 3, data: detail("org.a.B", "velho") });
        assert_eq!(library.find_detail("org.a.B", NOW).unwrap().version, "velho");
    }

    #[test]
    fn search_goes_straight_to_the_catalog() {
        let (catalog, store) = (FakeCatalog::default(), MemoryStore::default());
        let library = build(&catalog, &store);
        assert_eq!(library.find_search("x").unwrap(), vec![app("org.q.x")]);
        library.clear();
        assert_eq!(store.read_shelf(Shelf::Popular), None);
    }
}
