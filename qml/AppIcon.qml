import QtQuick
import Mosaic.Controls

// O ícone de um app num quadrado, como um bloco: a imagem por URL (com cache
// de disco) ou, sem ela, um ícone do Mosaic.Controls sobre a cor do app.
Item {
    id: tile

    property string icon
    property string glyph
    property string tint
    property real size: 64

    width: size
    height: size

    Rectangle {
        anchors.fill: parent
        color: tile.tint.length > 0 ? tile.tint : Theme.accent
    }

    Image {
        id: image
        anchors.fill: parent
        anchors.margins: Math.round(tile.size * 0.1)
        source: tile.icon
        sourceSize: Qt.size(128, 128)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        cache: true
        smooth: true
        visible: status === Image.Ready
    }

    Icon {
        anchors.centerIn: parent
        name: tile.glyph.length > 0 ? tile.glyph : "apps"
        size: Math.round(tile.size * 0.5)
        color: "#ffffff"
        visible: image.status !== Image.Ready
    }
}
