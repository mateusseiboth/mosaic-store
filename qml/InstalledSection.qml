import QtQuick
import Mosaic.Controls

// "instalados": os apps Flatpak do usuário, com "atualizar tudo", e os apps
// Android do Waydroid quando ele existe no aparelho.
PivotItem {
    id: section
    header: "instalados"

    property var store
    signal picked(string id)

    readonly property var installed: store ? JSON.parse(store.installedJson || "[]") : []
    readonly property var android: store ? JSON.parse(store.androidJson || "{}") : ({})
    readonly property int updates: store ? store.updates : 0
    readonly property bool idle: !!store && store.activeId === ""

    Flickable {
        id: flick
        anchors.fill: parent
        contentHeight: column.height + Theme.margin * 2
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: column
            x: Theme.pageMargin
            width: flick.width - Theme.pageMargin * 2
            spacing: Theme.margin

            Label {
                width: parent.width
                text: section.updates === 1 ? "1 atualização disponível."
                    : section.updates > 1 ? section.updates + " atualizações disponíveis."
                    : section.installed.length > 0 ? "Tudo atualizado."
                    : "Nenhum app instalado pela loja."
                textStyle: "subtle"
            }

            Button {
                text: "atualizar tudo"
                visible: section.installed.length > 0
                enabled: section.idle
                onClicked: section.store.updateAll()
            }

            OperationStatus {
                width: parent.width
                store: section.store
                target: "*"
            }

            Label {
                width: parent.width
                visible: text.length > 0 && !!section.store && section.store.activeId === ""
                text: section.store ? section.store.operationNotice : ""
                color: Theme.error
            }

            Repeater {
                model: section.installed
                delegate: Tilt {
                    id: row
                    required property var modelData
                    width: column.width
                    height: 72
                    onClicked: section.picked(modelData.id)

                    AppIcon {
                        id: rowIcon
                        anchors.verticalCenter: parent.verticalCenter
                        size: 60
                        icon: row.modelData.icon
                        glyph: row.modelData.glyph
                        tint: row.modelData.tint
                    }
                    Column {
                        anchors { left: rowIcon.right; leftMargin: 14; right: parent.right; verticalCenter: parent.verticalCenter }
                        Text {
                            width: parent.width
                            text: row.modelData.name
                            elide: Text.ElideRight
                            color: Theme.foreground
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontMediumLarge
                        }
                        Text {
                            width: parent.width
                            visible: text.length > 0
                            text: row.modelData.subtitle
                            elide: Text.ElideRight
                            color: row.modelData.update ? Theme.accent : Theme.subtle
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontSmall
                        }
                    }
                }
            }

            // ---- Android (Waydroid)
            Item { width: 1; height: Theme.margin; visible: !!section.android.available }

            SectionHeader {
                width: parent.width
                visible: !!section.android.available
                text: "android"
            }

            Label {
                width: parent.width
                visible: !!section.android.available && (section.android.apps || []).length === 0
                text: section.android.stopped ? "Ligue o Android e toque em atualizar para ver os apps."
                    : "Nenhum app Android instalado."
                textStyle: "subtle"
            }

            Repeater {
                model: section.android.available ? (section.android.apps || []) : []
                delegate: Tilt {
                    id: androidRow
                    required property var modelData
                    width: column.width
                    height: 72
                    onClicked: section.store.launchAndroid(modelData.package)

                    AppIcon {
                        id: androidIcon
                        anchors.verticalCenter: parent.verticalCenter
                        size: 60
                        glyph: "phone"
                        tint: "#a4c400"
                    }
                    Column {
                        anchors { left: androidIcon.right; leftMargin: 14; right: parent.right; verticalCenter: parent.verticalCenter }
                        Text {
                            width: parent.width
                            text: androidRow.modelData.name
                            elide: Text.ElideRight
                            color: Theme.foreground
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontMediumLarge
                        }
                        Text {
                            width: parent.width
                            text: "app Android"
                            color: Theme.subtle
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontSmall
                        }
                    }
                }
            }
        }
    }
}
