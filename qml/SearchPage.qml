import QtQuick
import Mosaic.Controls

// Pesquisar: busca no Flathub enquanto digita, depois de uma pausa.
Page {
    id: page

    property var store
    property bool searched: false
    readonly property var results: store ? JSON.parse(store.resultsJson || "[]") : []

    Component.onCompleted: if (store) store.search("")

    function find() {
        searched = query.text.trim().length > 0
        store.search(query.text)
    }
    function searchFor(text) {
        query.text = text
        find()
    }
    function openApp(id) { page.stack.push(Qt.resolvedUrl("AppPage.qml"), { store: page.store, appId: id }) }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Loja"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "pesquisar"
        textStyle: "huge"
    }

    TextBox {
        id: query
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        placeholder: "nome do app"
        inputMethodHints: Qt.ImhNoPredictiveText
        onAccepted: page.find()
        onTextChanged: typing.restart()
    }

    Timer {
        id: typing
        interval: 600
        onTriggered: if (query.text.trim().length >= 2) page.find()
    }

    ProgressBar {
        id: progress
        anchors { top: query.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right }
        indeterminate: true
        visible: !!page.store && page.store.searching
    }

    Label {
        id: message
        anchors { top: progress.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        textStyle: "subtle"
        visible: text.length > 0
        text: !page.store || page.store.searching ? ""
            : page.store.searchNotice.length > 0 ? page.store.searchNotice
            : page.searched && page.results.length === 0 ? "Nenhum app encontrado."
            : ""
    }

    ListView {
        anchors { top: message.visible ? message.bottom : progress.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: page.results

        delegate: AppRow {
            required property var modelData
            width: ListView.view.width
            app: modelData
            onClicked: page.openApp(modelData.id)
        }
    }
}
