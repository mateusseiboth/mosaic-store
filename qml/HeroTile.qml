import QtQuick
import Mosaic.Controls

// O destaque do topo: um bloco largo na cor do app, com o ícone grande, o
// nome, o resumo e "gratuito". Texto branco sobre a cor, nos dois temas.
Tilt {
    id: hero

    property var app: null

    visible: !!app

    Rectangle {
        anchors.fill: parent
        color: hero.app && hero.app.tint ? hero.app.tint : Theme.accent
    }

    AppIcon {
        id: heroIcon
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        size: 112
        icon: hero.app ? hero.app.icon : ""
        glyph: hero.app ? hero.app.glyph : ""
        tint: hero.app ? hero.app.tint : ""
    }

    Column {
        anchors { left: heroIcon.right; leftMargin: 16; right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
        spacing: 4

        Text {
            width: parent.width
            text: hero.app ? hero.app.name : ""
            wrapMode: Text.Wrap
            maximumLineCount: 2
            elide: Text.ElideRight
            color: "#ffffff"
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontLarge
            font.weight: Font.Light
        }
        Text {
            width: parent.width
            text: hero.app ? hero.app.summary : ""
            wrapMode: Text.Wrap
            maximumLineCount: 2
            elide: Text.ElideRight
            color: "#ffffff"
            opacity: 0.85
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
        }
        Text {
            text: hero.app ? hero.app.price : ""
            color: "#ffffff"
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
            font.weight: Font.DemiBold
        }
    }

    // A etiqueta de canto dos blocos ao vivo.
    Text {
        anchors { left: parent.left; bottom: parent.bottom; margins: 8 }
        text: "em destaque"
        color: "#ffffff"
        font.family: Theme.fontFamily
        font.pixelSize: 13
    }
}
