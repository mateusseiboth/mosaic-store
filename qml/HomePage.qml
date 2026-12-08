import QtQuick
import Mosaic.Controls

// LOJA: o pivô destaques | aplicativos | jogos | instalados, como na loja do
// telefone. Tocar num app abre a página dele.
Page {
    id: page

    property var store
    property alias pivot: pivot
    readonly property var featured: store ? JSON.parse(store.featuredJson || "{}") : ({})
    readonly property var apps: store ? JSON.parse(store.appsJson || "[]") : []
    readonly property var games: store ? JSON.parse(store.gamesJson || "[]") : []

    function openApp(id) { page.stack.push(Qt.resolvedUrl("AppPage.qml"), { store: page.store, appId: id }) }
    function openSearch() { page.stack.push(Qt.resolvedUrl("SearchPage.qml"), { store: page.store }) }
    function openSettings() { page.stack.push(Qt.resolvedUrl("SettingsPage.qml"), { store: page.store }) }

    Rectangle { anchors.fill: parent; color: Theme.background }

    // Carregando: os pontinhos correndo no topo.
    ProgressBar {
        anchors { left: parent.left; right: parent.right; top: parent.top }
        z: 2
        indeterminate: true
        visible: !!page.store && page.store.loading
    }

    Pivot {
        id: pivot
        anchors { fill: parent; bottomMargin: 64.8 }
        title: "Loja"

        FeaturedSection {
            featured: page.featured
            notice: page.store ? page.store.notice : ""
            onPicked: (id) => page.openApp(id)
        }
        AppListSection {
            header: "aplicativos"
            rows: page.apps
            notice: page.store ? page.store.notice : ""
            loading: !!page.store && page.store.loading
            onPicked: (id) => page.openApp(id)
        }
        AppListSection {
            header: "jogos"
            rows: page.games
            notice: page.store ? page.store.notice : ""
            loading: !!page.store && page.store.loading
            onPicked: (id) => page.openApp(id)
        }
        InstalledSection {
            store: page.store
            onPicked: (id) => page.openApp(id)
        }
    }

    AppBar {
        buttons: [
            AppBarButton { icon: "search"; text: "pesquisar"; onClicked: page.openSearch() },
            AppBarButton {
                icon: "arrow_sync"
                text: "atualizar"
                enabled: !(page.store && page.store.loading)
                onClicked: page.store.refresh()
            }
        ]
        menuItems: [
            AppBarMenuItem {
                text: "atualizar tudo"
                enabled: !!page.store && page.store.activeId === ""
                onTriggered: { page.store.updateAll(); pivot.goTo(3) }
            },
            AppBarMenuItem { text: "configurações"; onTriggered: page.openSettings() }
        ]
    }
}
