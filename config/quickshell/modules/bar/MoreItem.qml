import QtQuick
import KubaOS.Components as K

// The ⋯ a narrow bar folds its quiet items into: the tray's apps and `items`, one click away in a
// menu under it (`Tray.openList`).
BarItem {
    id: root

    // The bar's own items folded into it, and the tray, whose apps it lists first.
    property list<QuietItem> items
    required property Tray tray

    opens: true
    lone: true
    // "Tray apps, the update and the preview".
    tooltip: {
        const names = [root.tray.wanted ? "tray apps" : "", ...root.items.map(item => item.called)].filter(Boolean);
        const said = names.length > 1 ? `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}` : names[0] ?? "";
        return said.charAt(0).toUpperCase() + said.slice(1);
    }
    onClicked: root.tray.openList(root, root.items)

    K.Icon {
        name: "more"
        size: K.Tokens.icon.s16
        color: K.Tokens.color.on_surface_variant
    }
}
