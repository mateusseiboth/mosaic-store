import QtQuick
import Mosaic.Controls

// Configurações: instalar APK (Waydroid) a partir de um arquivo e limpar o
// cache da loja.
Page {
    id: page

    property var store
    property string chosenApk
    readonly property var apks: store ? JSON.parse(store.apksJson || "[]") : []
    readonly property bool hasAndroid: !!store && store.hasAndroid
    readonly property bool idle: !!store && store.activeId === ""
    readonly property bool installingApk: !!store && store.activeKind === "apk"

    Component.onCompleted: if (store) store.findApks()

    function askInstall(path) {
        chosenApk = path
        confirm.show()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Loja"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "configurações"
        textStyle: "huge"
    }

    Flickable {
        id: flick
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + Theme.margin * 2
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: column
            x: Theme.pageMargin
            width: flick.width - Theme.pageMargin * 2
            spacing: Theme.margin

            // ---- Android
            SectionHeader { width: parent.width; text: "instalar apk" }

            Label {
                width: parent.width
                visible: !page.hasAndroid
                text: "O Android não está disponível neste aparelho."
                textStyle: "subtle"
            }

            Label {
                width: parent.width
                visible: page.hasAndroid
                text: page.apks.length > 0 ? "Toque num arquivo da pasta Downloads para instalar."
                    : "Nenhum APK na pasta Downloads. Digite o caminho do arquivo."
                textStyle: "subtle"
            }

            Repeater {
                model: page.hasAndroid ? page.apks : []
                delegate: ListItem {
                    required property var modelData
                    width: column.width
                    icon: "document"
                    title: modelData.name
                    subtitle: modelData.path
                    onClicked: if (page.idle) page.askInstall(modelData.path)
                }
            }

            TextBox {
                id: path
                width: parent.width
                visible: page.hasAndroid
                header: "caminho do arquivo"
                placeholder: "/home/.../app.apk"
                inputMethodHints: Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                onAccepted: if (path.text.trim().length > 0) page.askInstall(path.text.trim())
            }

            Button {
                visible: page.hasAndroid
                text: "instalar"
                enabled: page.idle && path.text.trim().toLowerCase().endsWith(".apk")
                onClicked: page.askInstall(path.text.trim())
            }

            OperationStatus {
                width: parent.width
                store: page.store
                target: page.chosenApk
            }

            Label {
                width: parent.width
                visible: text.length > 0 && page.idle
                text: page.store ? page.store.operationNotice : ""
                color: Theme.error
            }

            Item { width: 1; height: Theme.margin }

            // ---- Cache
            SectionHeader { width: parent.width; text: "armazenamento" }
            Label {
                width: parent.width
                text: "As listas da loja ficam guardadas no aparelho por algumas horas."
                textStyle: "subtle"
            }
            Button {
                text: "limpar cache"
                onClicked: page.store.clearCache()
            }

            Item { width: 1; height: Theme.margin }

            // ---- Sobre
            SectionHeader { width: parent.width; text: "sobre" }
            Label {
                width: parent.width
                text: "Apps do Flathub, instalados só para você. Os apps Android vêm do Waydroid."
                textStyle: "subtle"
            }
        }
    }

    MessageBox {
        id: confirm
        title: "Instalar este APK?"
        message: page.chosenApk.split("/").pop()
        buttons: ["instalar", "cancelar"]
        onClosed: (index) => { if (index === 0) page.store.installApk(page.chosenApk) }
    }
}
