//! Os dados da loja, como chegam do Flathub (ou do catálogo de demonstração),
//! do `flatpak` e do `waydroid`. Sem formatação: isso fica em `view`.

use serde::{Deserialize, Serialize};

/// Um app numa lista (destaques, mais baixados, busca).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSummary {
    /// Id Flatpak, por exemplo `org.gnome.Calculator`.
    pub id: String,
    pub name: String,
    pub developer: String,
    pub summary: String,
    /// URL do ícone; vazio quando não há.
    pub icon: String,
    /// Categoria principal do Flathub (`game`, `network`, `graphics`…).
    pub category: String,
    /// Instalações no último mês.
    pub installs: Option<u64>,
    /// Nota de 0 a 5 (o Flathub não tem; só o catálogo de demonstração).
    pub rating: Option<f64>,
    /// Quantas avaliações deram a nota.
    pub reviews: Option<u64>,
    /// Desenho do bloco quando não há ícone por URL (demonstração): um ícone
    /// do Mosaic.Controls sobre uma cor.
    pub glyph: String,
    pub tint: String,
}

/// Uma captura de tela: por URL ou, na demonstração, só uma cor.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Screenshot {
    pub url: String,
    pub tint: String,
}

/// A página de um app.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppDetail {
    pub app: AppSummary,
    /// Descrição em texto limpo (parágrafos separados por linha em branco).
    pub description: String,
    pub license: String,
    pub version: String,
    pub homepage: String,
    pub screenshots: Vec<Screenshot>,
    /// Espaço ocupado depois de instalado, em bytes.
    pub installed_size: Option<u64>,
    /// Tamanho do download, em bytes.
    pub download_size: Option<u64>,
}

/// Um app Flatpak instalado (`flatpak list --user --app`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub version: String,
}

/// Um app Android do Waydroid (`waydroid app list`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AndroidApp {
    pub name: String,
    pub package: String,
}

/// Os apps Android e se a sessão do Waydroid está parada (aí a lista vem vazia).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AndroidList {
    pub apps: Vec<AndroidApp>,
    pub stopped: bool,
}

/// As listas que a página inicial mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shelf {
    /// Mais baixados (destaques e "aplicativos").
    Popular,
    /// Atualizados recentemente (destaques).
    Recent,
    /// Jogos mais baixados.
    Games,
}

impl Shelf {
    pub const ALL: [Shelf; 3] = [Shelf::Popular, Shelf::Recent, Shelf::Games];

    /// Nome do arquivo de cache e chave interna.
    pub fn key(self) -> &'static str {
        match self {
            Shelf::Popular => "popular",
            Shelf::Recent => "recent",
            Shelf::Games => "games",
        }
    }
}
