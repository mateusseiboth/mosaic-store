//! Amostras recortadas de respostas reais da API do Flathub (dezembro de
//! 2026) e de saídas do `flatpak` e do `waydroid`, para os testes.

/// `GET /api/v2/collection/popular?page=1&per_page=3`, recortada.
pub const COLLECTION_JSON: &str = r#"{
  "hits": [
    {
      "name": "Firefox", "keywords": ["Browser"], "summary": "Fast, Private & Safe Web Browser",
      "description": "When it comes to your life online…", "id": "org_mozilla_firefox",
      "type": "desktop-application", "project_license": "MPL-2.0", "is_free_license": true,
      "app_id": "org.mozilla.firefox", "icon": "https://dl.flathub.org/media/icons/128x128/org.mozilla.firefox.png",
      "main_categories": "network", "sub_categories": ["WebBrowser"], "developer_name": "Mozilla",
      "verification_verified": true, "updated_at": 1796220622, "arches": ["aarch64", "x86_64"],
      "added_at": 1689081703, "trending": -1.27, "installs_last_month": 210004, "favorites_count": 553,
      "isMobileFriendly": false
    },
    {
      "name": "Sober", "summary": "Play, chat & explore",
      "app_id": "org.vinegarhq.Sober", "icon": "https://dl.flathub.org/media/icons/128x128/org.vinegarhq.Sober.png",
      "main_categories": ["game"], "developer_name": null, "installs_last_month": 98000
    },
    {
      "name": "Sem ícone", "summary": null, "app_id": "com.example.NoIcon", "icon": null
    },
    { "name": "Sem id", "summary": "ignorado" }
  ],
  "query": "", "processingTimeMs": 1, "hitsPerPage": 3, "page": 1, "totalPages": 1133, "totalHits": 3399
}"#;

/// `GET /api/v2/appstream/org.gnome.Calculator`, recortada.
pub const APPSTREAM_JSON: &str = r#"{
  "urls": {"bugtracker": "https://gitlab.gnome.org/GNOME/gnome-calculator/-/work_items", "homepage": "https://apps.gnome.org/Calculator"},
  "type": "desktop-application",
  "isMobileFriendly": true,
  "screenshots": [
    {"caption": "Basic Mode", "default": true, "sizes": [
      {"src": "https://dl.flathub.org/media/org/gnome/Calculator/e38/screenshots/image-1_orig.png", "width": "410", "height": "666", "scale": "1x"},
      {"src": "https://dl.flathub.org/media/org/gnome/Calculator/e38/screenshots/image-1_224x363@1.png", "width": "224", "height": "363", "scale": "1x"},
      {"src": "https://dl.flathub.org/media/org/gnome/Calculator/e38/screenshots/image-1_624x1013@1.png", "width": "624", "height": "1013", "scale": "1x"}
    ]},
    {"caption": "Advanced Mode", "sizes": [
      {"src": "https://dl.flathub.org/media/org/gnome/Calculator/e38/screenshots/image-2_112x181@1.png", "width": "112", "height": "181", "scale": "1x"}
    ]},
    {"caption": "Sem tamanhos", "sizes": []}
  ],
  "project_license": "GPL-3.0-or-later",
  "categories": ["Utility", "Calculator"],
  "is_free_license": true,
  "id": "org.gnome.Calculator",
  "summary": "Perform arithmetic, scientific or financial calculations",
  "description": "<p>\n      Calculator is an application that solves mathematical equations.\n    </p>\n      <ul><li>logarithms</li><li>factorials</li></ul>",
  "releases": [
    {"version": "51.1", "description": "<ul><li>Updated translations</li></ul>", "type": "stable", "timestamp": "1791590400"},
    {"version": "51.0", "type": "stable", "timestamp": "1790000000"}
  ],
  "developer_name": "The GNOME Project",
  "icons": [{"url": "https://dl.flathub.org/media/org/gnome/Calculator/e38/icons/128x128/org.gnome.Calculator.png", "width": 128, "height": 128, "scale": null, "type": "remote"}],
  "icon": "https://dl.flathub.org/media/org/gnome/Calculator/e38/icons/128x128/org.gnome.Calculator.png",
  "name": "Calculator"
}"#;

/// Variante mais nova do AppStream: desenvolvedor como objeto, sem `icon`
/// no topo, sem versões e com licença proprietária.
pub const APPSTREAM_MINIMAL_JSON: &str = r#"{
  "id": "com.example.Tool", "name": "Tool", "summary": "Does things",
  "developer": {"name": "Example Ltd"},
  "icons": [{"url": "https://example.org/tool-64.png", "width": 64}, {"url": "https://example.org/tool-128.png", "width": 128}],
  "project_license": "LicenseRef-proprietary=https://example.org/eula",
  "description": "Plain text description."
}"#;

/// `GET /api/v2/summary/org.gnome.Calculator`, recortada.
pub const SUMMARY_JSON: &str = r#"{
  "download_size": 1955737, "installed_size": 5081088,
  "metadata": {"permissions": {"shared": ["ipc", "network"]}},
  "branches": {"stable": {"download_size": 1955737, "installed_size": 5081088}},
  "arches": ["aarch64", "x86_64"], "branch": "stable", "timestamp": 1791804806
}"#;

/// `flatpak list --user --app --columns=application,name,version`.
pub const FLATPAK_LIST: &str = "io.github.mateusseiboth.CapivaRDP\tCapivaRDP\t0.1.0\n\
org.gnome.Calculator\tCalculadora\t51.1\n\
com.example.NoVersion\tSem versão\t\n\
\n";

/// `waydroid app list` com a sessão rodando.
pub const WAYDROID_LIST: &str = "Name: Settings\n\
packageName: com.android.settings\n\
categories:\n\
\tandroid.intent.category.LAUNCHER\n\
Name: F-Droid\n\
packageName: org.fdroid.fdroid\n\
categories:\n\
\tandroid.intent.category.LAUNCHER\n\
Name: Aurora Store\n\
packageName: com.aurora.store\n\
categories:\n";

/// `waydroid app list` com a sessão parada.
pub const WAYDROID_STOPPED: &str = "[19:59:48] WayDroid session is stopped\n";
