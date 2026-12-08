import QtQuick
import Mosaic.Controls

// Cinco estrelas: o contorno apagado e, por cima, as cheias cortadas na nota
// (4,5 mostra quatro e meia).
Row {
    id: stars

    property real rating: 0
    property real size: 14
    property color color: Theme.foreground

    spacing: 1

    Repeater {
        model: 5
        delegate: Item {
            required property int index
            width: stars.size
            height: stars.size

            Icon { name: "star"; size: stars.size; opacity: 0.4 }
            Item {
                width: stars.size * Math.max(0, Math.min(1, stars.rating - parent.index))
                height: stars.size
                clip: true
                Icon { name: "star_filled"; size: stars.size; color: stars.color }
            }
        }
    }
}
