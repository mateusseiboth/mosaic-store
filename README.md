# mosaic-store

The store app ("Loja") of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: a pivot with **destaques**, **aplicativos**, **jogos** and **instalados**, square app tiles, "mais baixados" lists and an app page with screenshots and an "instalar" button. Apps come from [Flathub](https://flathub.org/) and are really installed with Flatpak (per user, no root). When [Waydroid](https://waydro.id/) is present, the Android apps already installed in it are listed too, and an APK file can be installed from the settings page.

| Destaques | Aplicativos | Jogos | Instalados |
|---|---|---|---|
| ![Destaques](docs/screenshots/featured.png) | ![Aplicativos](docs/screenshots/apps.png) | ![Jogos](docs/screenshots/games.png) | ![Instalados](docs/screenshots/installed.png) |

| App | Instalando | Instalado | Descrição e informações |
|---|---|---|---|
| ![App](docs/screenshots/app.png) | ![Instalando](docs/screenshots/installing.png) | ![Instalado](docs/screenshots/app-installed.png) | ![Detalhes](docs/screenshots/app-details.png) |

| Pesquisar | Configurações |
|---|---|
| ![Pesquisar](docs/screenshots/search.png) | ![Configurações](docs/screenshots/settings.png) |

(Screenshots use the made-up demo catalog: `MOSAIC_STORE_DEMO=1 cargo run -- --screenshots=docs/screenshots`. Without the variable, the same flag captures the real store, using `org.gnome.Calculator` as the sample app; it never installs anything.)

## What works

- **destaques**: the most downloaded app in a wide tile, the next six as square tiles in the app's colour, and the list "atualizados recentemente".
- **aplicativos** and **jogos**: "mais baixados" lists. Each row has the square icon, name, developer, stars with the number of reviews (or, for Flathub, which has no ratings, the downloads of the last month: "210 mil downloads") and "gratuito", or "instalado" in the accent colour.
- **instalados**: the user's Flatpak apps (`flatpak list --user --app`), with "atualização disponível" when the remote has a newer version and an "atualizar tudo" button (progress shown in place). Below, the **android** section lists the Waydroid apps (tap to open them); with the Waydroid session stopped it says so.
- **App page**: name in large light type, icon, developer, rating or downloads, "gratuito"; **instalar**, or **abrir** and **desinstalar** (with a confirmation) when installed; while it runs, "instalando 45%" and the progress bar (the running dots until the first percentage arrives). Then the screenshots in a horizontal strip, the description as clean text (AppStream `<p>`, `<ul>`, `<ol>`, `<li>`, `<em>`, `<code>` and entities), and "informações": installed size ("48,9 MB"), download size, version, licence ("proprietária" for `LicenseRef-proprietary`) and developer. Apps installed from elsewhere that Flathub does not know still open, with "abrir" and "desinstalar".
- **pesquisar** (app bar): searches Flathub as you type.
- **configurações** (app bar menu): install an APK into Waydroid, either by tapping a file found in the Downloads folder or by typing its path; clear the store's cache.
- App bar: "pesquisar", "atualizar" and, in the menu, "atualizar tudo" and "configurações".

## How it works

- Rust (`cxx-qt`) exposes a `Store` QML element (`Mosaic.Store`). Everything shown is computed in Rust and handed to QML as JSON with the texts already formatted; QML only lays it out.
- Two worker threads: one for the catalog (network and cache) and one for packages (Flatpak and Waydroid), so the store stays usable while an install runs. One install, removal or update runs at a time.
- Strategy and factory: `Catalog` is Flathub over the network or the demo catalog; `Store` (the cache) is the disk or nothing; `Packages` is the system (`flatpak`, `waydroid`) or the demo, which pretends with a 3 second progress.
- Flathub's public API, with a generic `mosaic-store/<version>` User-Agent and no user data:

| Endpoint | Used for |
|---|---|
| `GET /api/v2/collection/popular?page=1&per_page=30` | destaques, aplicativos (games filtered out) |
| `GET /api/v2/collection/recently-updated?page=1&per_page=30` | "atualizados recentemente" |
| `GET /api/v2/collection/category/game?page=1&per_page=30` | jogos |
| `POST /api/v2/search` with `{"query": …, "hits_per_page": 30, "page": 1}` | pesquisar |
| `GET /api/v2/appstream/<id>` | app page (name, developer, description, screenshots, licence, version) |
| `GET /api/v2/summary/<id>` | installed and download sizes |
| `https://dl.flathub.org/media/icons/128x128/<id>.png` | icon of an installed app with no icon exported locally |

- Commands (no shell; ids and package names are validated before they become arguments, and the output is read with `LC_ALL=C.UTF-8`):

| Action | Command |
|---|---|
| Install | `flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo`, then `flatpak install --user -y --noninteractive flathub <id>` |
| Uninstall | `flatpak uninstall --user -y --noninteractive <id>` |
| Update all | `flatpak update --user -y --noninteractive` |
| Installed | `flatpak list --user --app --columns=application,name,version` |
| Updates | `flatpak remote-ls --user --updates --app --columns=application` |
| Open | `flatpak run <id>` |
| Android apps | `waydroid app list` (only when `waydroid` is in `PATH`) |
| Open Android app | `waydroid app launch <package>` |
| Install APK | `waydroid app install <path>` |

- Progress is read from Flatpak's output as it runs: the step counter ("Installing 1/2…") and the percentage, combined into one overall value. The verb is ignored, so it works in any language.

### Files

| Path | Contents |
|---|---|
| `$XDG_CACHE_HOME/mosaic/store/{popular,recent,games}.json` (default `~/.cache/mosaic/store/`) | The home lists, with the time they arrived; refreshed after 3 hours or with "atualizar" |
| `$XDG_CACHE_HOME/mosaic/store/apps/<id>.json` | App pages, refreshed after a day; without network the old one is shown |
| `$XDG_CACHE_HOME/mosaic/store/images/` | Icons and screenshots (Qt's `QNetworkDiskCache`, up to 100 MB) |

The store opens with what is cached and refreshes in the background. Files are written to a `.tmp` file and renamed. Demo mode reads and writes nothing, has no network and installs nothing.

Part of Mosaic: see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings) and [mosaic-weather](https://github.com/mateusseiboth/mosaic-weather).

## Building

Needs Rust, Qt 6 (Base, Declarative, Network) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository. At run time, `flatpak` (and optionally `waydroid`).

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-store
cd mosaic-store
cargo run                          # real store: Flathub, Flatpak and Waydroid
MOSAIC_STORE_DEMO=1 cargo run      # made-up catalog, no network, installs nothing
cargo test                         # Flathub parsing, flatpak/waydroid output, commands, progress, sizes, descriptions, cache
cargo fmt --check && cargo clippy --all-targets
```

Install `target/release/mosaic-store` in `PATH` and `dist/org.mosaic.Store.desktop` in `/usr/share/applications`. The icon (`shopping_bag`) is in mosaic-controls.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation. Not affiliated with Flathub or Waydroid either; app names, icons and screenshots shown by the real store belong to their authors.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
