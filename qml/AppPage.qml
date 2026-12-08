import QtQuick
import Mosaic.Controls

// Página do app: nome grande, ícone, desenvolvedor, nota, "gratuito", o botão
// instalar (ou abrir e desinstalar) com o progresso, as capturas roláveis, a
// descrição e as informações (tamanho, versão, licença).
Page {
    id: page

    property var store
    property string appId

    readonly property var detail: store ? JSON.parse(store.detailJson || "null") : null
    readonly property var row: detail ? detail.row : null
    readonly property bool busy: !!store && store.activeId === appId
    readonly property bool idle: !!store && store.activeId === ""
    // Qual grupo de botões aparece: um por estado, sem cadeia de condições no layout.
    readonly property string mode: !row ? "none" : busy ? "busy" : row.installed ? "installed" : "available"

    Component.onCompleted: if (store) store.openDetail(appId)

    function install() { store.install(appId) }
    function scrollToDetails() { flick.contentY = Math.max(0, Math.min(about.y - Theme.margin, flick.contentHeight - flick.height)) }

    Rectangle { anchors.fill: parent; color: Theme.background }

    ProgressBar {
        anchors { left: parent.left; right: parent.right; top: parent.top }
        z: 2
        indeterminate: true
        visible: !!page.store && page.store.detailLoading
    }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Loja"; textStyle: "title" }

    Label {
        anchors { top: title.bottom; topMargin: Theme.margin * 2; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        visible: text.length > 0
        text: page.store ? page.store.detailNotice : ""
        textStyle: "subtle"
    }

    Flickable {
        id: flick
        anchors { top: title.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + Theme.pageMargin * 2
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        visible: !!page.row

        Column {
            id: column
            width: flick.width
            spacing: Theme.margin

            // ---- Cabeçalho
            Text {
                x: Theme.pageMargin - 2
                width: parent.width - Theme.pageMargin * 2
                text: page.row ? page.row.name.toLowerCase() : ""
                wrapMode: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontExtraLarge
                font.weight: Font.Light
            }

            Row {
                x: Theme.pageMargin
                spacing: 14

                AppIcon {
                    size: 112
                    icon: page.row ? page.row.icon : ""
                    glyph: page.row ? page.row.glyph : ""
                    tint: page.row ? page.row.tint : ""
                }
                Column {
                    width: column.width - Theme.pageMargin * 2 - 112 - 14
                    spacing: 2
                    Text {
                        width: parent.width
                        text: page.row ? page.row.developer : ""
                        visible: text.length > 0
                        wrapMode: Text.Wrap
                        color: Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontMedium
                    }
                    Row {
                        spacing: 6
                        visible: !!page.row && (page.row.rating >= 0 || page.row.meta.length > 0)
                        StarRating {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: !!page.row && page.row.rating >= 0
                            rating: page.row ? page.row.rating : 0
                            size: 16
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: page.row ? page.row.meta : ""
                            color: Theme.subtle
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontSmall
                        }
                    }
                    Text {
                        text: page.row ? page.row.price : ""
                        color: page.row && page.row.installed ? Theme.accent : Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontNormal
                    }
                    Text {
                        visible: !!page.detail && page.detail.update
                        text: "atualização disponível"
                        color: Theme.accent
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                }
            }

            // ---- Ações
            Item {
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                height: actions.height + Theme.margin

                Row {
                    id: actions
                    y: Theme.margin
                    spacing: Theme.margin
                    visible: page.mode === "available"
                    Button { text: "instalar"; accent: true; enabled: page.idle; onClicked: page.install() }
                }
                Row {
                    y: Theme.margin
                    spacing: Theme.margin
                    visible: page.mode === "installed"
                    Button { text: "abrir"; accent: true; onClicked: page.store.launch(page.appId) }
                    Button { text: "desinstalar"; enabled: page.idle; onClicked: confirm.show() }
                }
                OperationStatus {
                    y: Theme.margin + 8
                    width: parent.width
                    store: page.store
                    target: page.appId
                }
            }

            Label {
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                visible: text.length > 0 && page.idle
                text: page.store ? page.store.operationNotice : ""
                color: Theme.error
            }

            // ---- Capturas
            SectionHeader {
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                visible: !!page.detail && page.detail.screenshots.length > 0
                text: "capturas de tela"
            }
            ScreenshotStrip {
                width: parent.width
                height: 320
                visible: !!page.detail && page.detail.screenshots.length > 0
                shots: page.detail ? page.detail.screenshots : []
                glyph: page.row ? page.row.glyph : ""
                name: page.row ? page.row.name : ""
            }

            // ---- Descrição
            SectionHeader {
                id: about
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                visible: description.text.length > 0
                text: "descrição"
            }
            Text {
                id: description
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: page.detail ? (page.detail.description || page.row.summary) : ""
                wrapMode: Text.Wrap
                lineHeight: 1.1
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontNormal
            }

            // ---- Informações
            SectionHeader {
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                visible: !!page.detail && page.detail.facts.length > 0
                text: "informações"
            }
            Repeater {
                model: page.detail ? page.detail.facts : []
                delegate: Column {
                    required property var modelData
                    x: Theme.pageMargin
                    width: column.width - Theme.pageMargin * 2
                    Label { text: modelData.label; textStyle: "subtle" }
                    Label { width: parent.width; text: modelData.value; textStyle: "mediumLarge" }
                }
            }
        }
    }

    MessageBox {
        id: confirm
        title: page.row ? "Desinstalar " + page.row.name + "?" : ""
        buttons: ["desinstalar", "cancelar"]
        onClosed: (index) => { if (index === 0) page.store.uninstall(page.appId) }
    }
}
