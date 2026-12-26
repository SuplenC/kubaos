import QtQuick
import KubaOS.Components as K

// A list's row as `sample` says: its properties by name.
K.ListRow {
    id: root

    required property var sample

    title: root.sample.title ?? ""
    matched: root.sample.matched ?? []
    subtitle: root.sample.subtitle ?? ""
    subtitleIcon: root.sample.subtitleIcon ?? ""
    detail: root.sample.detail ?? ""
    chips: root.sample.chips ?? []
    icon: root.sample.icon ?? ""
    tile: root.sample.tile ?? false
    accent: root.sample.accent ?? false
    tall: root.sample.tall ?? false
    tight: root.sample.tight ?? false
    clear: root.sample.clear ?? false
    keys: root.sample.keys ?? []
    toggles: root.sample.toggles ?? false
    on: root.sample.on ?? false
    opens: root.sample.opens ?? false
    checkable: "checked" in root.sample
    checked: root.sample.checked ?? false
    adds: root.sample.adds ?? false
    forgets: root.sample.forgets ?? false
    selected: root.sample.selected ?? false
    danger: root.sample.danger ?? false
    lifted: root.sample.lifted ?? false
    loading: root.sample.loading ?? false
    share: root.sample.share ?? 0.6
    tip: root.sample.tip ?? ""
    tipSymbol: root.sample.tipSymbol ?? true
    pointed: root.sample.pointed ?? false
    preview: root.sample.preview ?? ""
    enabled: !root.loading && !(root.sample.disabled ?? false)
}
