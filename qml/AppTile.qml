import QtQuick
import Mosaic.Controls

// Bloco quadrado dos destaques: o ícone no centro e o nome embaixo, à
// esquerda, como os blocos da tela inicial. Texto branco sobre a cor.
Tilt {
    id: tile

    property var app: ({})

    Rectangle {
        anchors.fill: parent
        color: tile.app.tint || Theme.accent
    }

    AppIcon {
        anchors.horizontalCenter: parent.horizontalCenter
        y: Math.round(tile.height * 0.16)
        size: Math.round(tile.width * 0.5)
        icon: tile.app.icon || ""
        glyph: tile.app.glyph || ""
        tint: tile.app.tint || ""
    }

    Text {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 7 }
        text: tile.app.name || ""
        elide: Text.ElideRight
        color: "#ffffff"
        font.family: Theme.fontFamily
        font.pixelSize: 13
    }
}
