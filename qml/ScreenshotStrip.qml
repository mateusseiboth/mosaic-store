import QtQuick
import Mosaic.Controls

// Capturas de tela roláveis na horizontal. Por URL vêm do Flathub (com cache
// de disco); na demonstração são telas desenhadas na cor do app.
ListView {
    id: strip

    property var shots: []
    property string glyph
    property string name

    orientation: ListView.Horizontal
    spacing: Theme.margin
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    leftMargin: Theme.pageMargin
    rightMargin: Theme.pageMargin
    model: shots

    delegate: Item {
        id: shot
        required property var modelData
        readonly property bool isDrawn: (modelData.url || "").length === 0

        height: strip.height
        width: isDrawn ? Math.round(height * 0.56)
             : image.status === Image.Ready ? Math.round(height * image.implicitWidth / Math.max(1, image.implicitHeight))
             : Math.round(height * 0.6)

        Rectangle {
            anchors.fill: parent
            color: Theme.chrome
            visible: !shot.isDrawn
        }

        Image {
            id: image
            anchors.fill: parent
            visible: !shot.isDrawn
            source: shot.modelData.url || ""
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            cache: true
            sourceSize.height: strip.height * 2
        }

        ProgressBar {
            anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
            indeterminate: true
            visible: !shot.isDrawn && image.status === Image.Loading
        }

        // Demonstração: uma tela de celular de mentira, com título, linhas e o ícone.
        Rectangle {
            anchors.fill: parent
            visible: shot.isDrawn
            color: Theme.background
            border.color: Theme.chromeLight
            border.width: 1

            Rectangle {
                width: parent.width
                height: parent.height * 0.32
                color: shot.modelData.tint || Theme.accent
                Icon {
                    anchors.centerIn: parent
                    name: strip.glyph || "apps"
                    size: Math.round(parent.height * 0.42)
                    color: "#ffffff"
                }
            }
            Text {
                x: 10
                y: parent.height * 0.32 + 10
                width: parent.width - 20
                text: strip.name.toLowerCase()
                elide: Text.ElideRight
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: 18
                font.weight: Font.Light
            }
            Column {
                x: 10
                y: parent.height * 0.32 + 44
                spacing: 9
                Repeater {
                    model: 7
                    delegate: Rectangle {
                        required property int index
                        width: (shot.width - 20) * (0.9 - (index % 3) * 0.2)
                        height: 7
                        color: index % 3 === 0 ? (shot.modelData.tint || Theme.accent) : Theme.chromeLight
                    }
                }
            }
        }
    }
}
