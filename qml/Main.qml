import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Store

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Loja"

    Store { id: store }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("HomePage.qml"), { store: store })
    }

    // Desenvolvimento: `--screenshots=<dir>` salva os quatro pivôs, a página
    // de um app (parada, instalando, instalada e rolada), a pesquisa e as
    // configurações.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const home = () => stack.get(0)
            const openApp = id => stack.push(Qt.resolvedUrl("AppPage.qml"), { store: store, appId: id })
            // Na demonstração, apps inventados; com a rede, apps reais do Flathub.
            const pick = (fake, real) => store.demo ? fake : real
            const steps = [
                () => {},
                () => save("featured"),
                () => home().pivot.goTo(1),
                () => save("apps"),
                () => home().pivot.goTo(2),
                () => save("games"),
                () => home().pivot.goTo(3),
                () => save("installed"),
                () => openApp(pick("org.mosaic.demo.Cofre", "org.gnome.Calculator")),
                () => save("app"),
                // Fora da demonstração as capturas nunca instalam nada.
                () => { if (store.demo) stack.currentItem.install() },
                () => save("installing"),
                () => {},
                () => { stack.pop(); openApp(pick("org.mosaic.demo.Mapas", "org.gnome.Calculator")) },
                () => save("app-installed"),
                () => stack.currentItem.scrollToDetails(),
                () => save("app-details"),
                () => { stack.pop(); stack.push(Qt.resolvedUrl("SearchPage.qml"), { store: store }) },
                () => stack.currentItem.searchFor(pick("livre", "calculadora")),
                () => save("search"),
                () => { stack.pop(); stack.push(Qt.resolvedUrl("SettingsPage.qml"), { store: store }) },
                () => save("settings"),
            ]
            if (step >= steps.length) {
                Qt.quit()
                return
            }
            steps[step]()
            step++
        }
    }
}
