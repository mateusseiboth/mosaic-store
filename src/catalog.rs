//! De onde vem o catálogo: a API do Flathub pela rede ou o catálogo de
//! demonstração. Roda na thread de trabalho (as chamadas bloqueiam).

use std::time::Duration;

use crate::demo;
use crate::flathub;
use crate::model::{AppDetail, AppSummary, Shelf};

pub trait Catalog: Send {
    fn find_shelf(&self, shelf: Shelf) -> Result<Vec<AppSummary>, String>;
    fn find_search(&self, query: &str) -> Result<Vec<AppSummary>, String>;
    fn find_detail(&self, id: &str) -> Result<AppDetail, String>;
}

/// Fábrica: demonstração (`MOSAIC_STORE_DEMO=1`) ou rede.
pub fn build_catalog(demo: bool) -> Box<dyn Catalog> {
    match demo {
        true => Box::new(DemoCatalog),
        false => Box::new(FlathubCatalog::new()),
    }
}

/// Identificação genérica do projeto, sem dado nenhum do usuário.
const USER_AGENT: &str = concat!("mosaic-store/", env!("CARGO_PKG_VERSION"));

struct FlathubCatalog {
    agent: ureq::Agent,
}

impl FlathubCatalog {
    fn new() -> Self {
        let agent: ureq::Agent =
            ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(25))).build().into();
        Self { agent }
    }

    fn read(&self, url: &str) -> Result<String, String> {
        self.agent
            .get(url)
            .header("User-Agent", USER_AGENT)
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_to_string()
            .map_err(|e| e.to_string())
    }

    fn post(&self, url: &str, body: &str) -> Result<String, String> {
        self.agent
            .post(url)
            .header("User-Agent", USER_AGENT)
            .header("Content-Type", "application/json")
            .send(body)
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_to_string()
            .map_err(|e| e.to_string())
    }

    fn require_id(id: &str) -> Result<(), String> {
        match flathub::is_valid_app_id(id) {
            true => Ok(()),
            false => Err(format!("id inválido: {id}")),
        }
    }
}

impl Catalog for FlathubCatalog {
    fn find_shelf(&self, shelf: Shelf) -> Result<Vec<AppSummary>, String> {
        let json = self.read(&flathub::build_shelf_url(shelf, flathub::SHELF_SIZE))?;
        flathub::parse_hits(&json)
    }

    fn find_search(&self, query: &str) -> Result<Vec<AppSummary>, String> {
        let body = flathub::build_search_body(query, flathub::SEARCH_SIZE);
        let json = self.post(&flathub::build_search_url(), &body)?;
        flathub::parse_hits(&json)
    }

    /// O AppStream e, se der, o tamanho (outra chamada; sem ela a página abre igual).
    fn find_detail(&self, id: &str) -> Result<AppDetail, String> {
        Self::require_id(id)?;
        let mut detail = flathub::parse_appstream(&self.read(&flathub::build_appstream_url(id))?)?;
        let sizes = self.read(&flathub::build_summary_url(id)).map(|json| flathub::parse_sizes(&json));
        (detail.installed_size, detail.download_size) = sizes.unwrap_or((None, None));
        Ok(detail)
    }
}

struct DemoCatalog;

impl Catalog for DemoCatalog {
    fn find_shelf(&self, shelf: Shelf) -> Result<Vec<AppSummary>, String> {
        Ok(demo::find_shelf(shelf))
    }

    fn find_search(&self, query: &str) -> Result<Vec<AppSummary>, String> {
        Ok(demo::find_search(query))
    }

    fn find_detail(&self, id: &str) -> Result<AppDetail, String> {
        demo::find_detail(id).ok_or_else(|| format!("{id} não está no catálogo de demonstração"))
    }
}
