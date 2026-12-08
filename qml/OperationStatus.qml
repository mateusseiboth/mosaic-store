import QtQuick
import Mosaic.Controls

// O pedido em andamento para `target`: "instalando 45%" e a barra (pontinhos
// correndo enquanto o progresso não chega).
Column {
    id: status

    property var store
    property string target

    readonly property bool active: !!store && store.activeId.length > 0 && store.activeId === target
    readonly property var verbs: ({ install: "instalando", uninstall: "desinstalando", update: "atualizando", apk: "instalando" })
    readonly property real value: store ? store.progress : -1
    readonly property string percent: value >= 0 ? " " + Math.round(value * 100) + "%" : ""

    visible: active
    spacing: 8

    Label {
        width: parent.width
        text: (status.verbs[status.store ? status.store.activeKind : ""] || "") + status.percent
        textStyle: "subtle"
    }
    ProgressBar {
        width: parent.width
        indeterminate: status.value < 0
        value: Math.max(0, status.value)
    }
}
