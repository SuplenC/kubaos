import QtQuick
import KubaOS.Components as K
import qs.services

// The keyboard layout in use, as a short code ("US", "IT"), shown only with
// two layouts or more. Click switches to the next, as SUPER+SHIFT+Space does.
K.Pill {
    id: root

    visible: Keyboard.several
    interactive: true
    tooltip: `Typing with ${Keyboard.code}. Click or SUPER+SHIFT+Space for the next layout`
    onClicked: Keyboard.next()

    K.PillWords {
        text: Keyboard.code
    }
}
