import QtQuick
import KubaOS.Components as K

// A panel's body still loading its rows, as skeletons: the "Shell only" page's panels.
K.List {
    id: waiting

    // What a row holds, for the parts its skeleton stands in for.
    required property var standsFor
    property bool tile: false

    Repeater {
        model: 4

        delegate: K.ListRow {
            required property int index
            readonly property var like: waiting.standsFor[index]

            loading: true
            share: 0.5 + 0.1 * index
            title: like.title
            subtitle: like.subtitle ?? ""
            detail: like.detail ?? ""
            icon: like.icon ?? ""
            tile: waiting.tile
        }
    }
}
