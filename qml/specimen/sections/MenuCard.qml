import KubaOS.Components as K

// `entries` on a menu's popover, the keyboard on `current`: a sample.
K.Popover {
    property alias entries: list.entries
    property alias current: list.currentIndex
    property alias maxHeight: list.maxHeight

    menu: true
    fixedWidth: K.Tokens.size.menu

    K.Menu {
        id: list
    }
}
