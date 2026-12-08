import QtQuick
import Mosaic.Controls

// "destaques": o app em destaque num bloco largo, os mais baixados em blocos
// e a lista dos atualizados recentemente.
PivotItem {
    id: section
    header: "destaques"

    property var featured: ({})
    property string notice
    signal picked(string id)

    readonly property real tileGap: Theme.margin
    readonly property real tileSize: Math.floor((column.width - tileGap * 2) / 3)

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
                visible: text.length > 0
                text: section.notice
                textStyle: "subtle"
            }

            HeroTile {
                width: parent.width
                height: 189
                app: section.featured.hero || null
                onClicked: section.picked(app.id)
            }

            Grid {
                columns: 3
                spacing: section.tileGap
                Repeater {
                    model: section.featured.tiles || []
                    delegate: AppTile {
                        required property var modelData
                        width: section.tileSize
                        height: section.tileSize
                        app: modelData
                        onClicked: section.picked(modelData.id)
                    }
                }
            }

            Item { width: 1; height: 4 }

            SectionHeader {
                width: parent.width
                visible: (section.featured.recent || []).length > 0
                text: "atualizados recentemente"
            }

            Repeater {
                model: section.featured.recent || []
                delegate: AppRow {
                    required property var modelData
                    width: column.width
                    app: modelData
                    onClicked: section.picked(modelData.id)
                }
            }
        }
    }
}
