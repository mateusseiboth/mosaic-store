import QtQuick
import Mosaic.Controls

// Um app numa lista, como na loja do telefone: o ícone quadrado e, ao lado,
// nome, desenvolvedor, estrelas (ou downloads) e "gratuito"/"instalado".
Tilt {
    id: row

    property var app: ({})

    height: Math.max(iconBox.height, lines.height) + 14

    AppIcon {
        id: iconBox
        anchors.verticalCenter: parent.verticalCenter
        size: 80
        icon: row.app.icon || ""
        glyph: row.app.glyph || ""
        tint: row.app.tint || ""
    }

    Column {
        id: lines
        anchors { left: iconBox.right; leftMargin: 14; right: parent.right; verticalCenter: parent.verticalCenter }
        spacing: 1

        Text {
            width: parent.width
            text: row.app.name || ""
            elide: Text.ElideRight
            color: Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMediumLarge
        }
        Text {
            width: parent.width
            visible: text.length > 0
            text: row.app.developer || ""
            elide: Text.ElideRight
            color: Theme.subtle
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
        }
        Row {
            spacing: 6
            visible: row.app.rating >= 0 || (row.app.meta || "").length > 0
            StarRating {
                anchors.verticalCenter: parent.verticalCenter
                visible: row.app.rating >= 0
                rating: row.app.rating
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: row.app.meta || ""
                color: Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }
        }
        Text {
            text: row.app.price || ""
            color: row.app.installed ? Theme.accent : Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
        }
    }
}
