import QtQuick
import KubaOS.Components as K

// Every key the notifications panel takes, as its keys button's card lists them.
K.Stack {
    gap: K.Tokens.space.s8

    K.KeyHints {
        hints: [["↑ ↓", "Move"], ["↵", "Unfold or open"]]
    }

    K.KeyHints {
        hints: [["⇧↵", "Run its main action"]]
    }

    K.KeyHints {
        hints: [["→ ←", "Open or close a group"]]
    }

    K.KeyHints {
        hints: [["Del", "Dismiss"], ["D", "Do not disturb"]]
    }

    K.KeyHints {
        hints: [["Esc", "Fold, close or leave"]]
    }
}
