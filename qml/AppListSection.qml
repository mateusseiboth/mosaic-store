import QtQuick
import Mosaic.Controls

// "aplicativos" e "jogos": os mais baixados, um por linha.
PivotItem {
    id: section

    property var rows: []
    property string notice
    property bool loading: false
    signal picked(string id)

    Label {
        x: Theme.pageMargin
        y: Theme.margin
        width: parent.width - Theme.pageMargin * 2
        visible: section.rows.length === 0 && !section.loading
        text: section.notice.length > 0 ? section.notice : "Nada para mostrar. Toque em atualizar."
        textStyle: "subtle"
    }

    ListView {
        anchors { fill: parent; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: section.rows

        header: Item {
            width: ListView.view.width
            height: caption.height + Theme.margin
            Label {
                id: caption
                visible: section.rows.length > 0
                text: "mais baixados"
                textStyle: "subtle"
            }
        }

        delegate: AppRow {
            required property var modelData
            width: ListView.view.width
            app: modelData
            onClicked: section.picked(modelData.id)
        }
    }
}
