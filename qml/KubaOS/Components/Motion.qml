pragma Singleton

import QtQuick

// How the user wants things to move: `kubaos-ui`'s `motion::Motion`. The host sets these from its
// settings, as it sets `Tokens.mode`; a host that sets nothing gets the defaults.
QtObject {
    // The lights flicker through a power change, as a neon sign's do; focus never strikes, it
    // fades. On by default.
    property bool stutter: true
    // TODO(#154): the shell's reduce-motion setting sets this; until it exists nothing does.
    // Moves become short fades, or nothing, and nothing flickers.
    property bool reduced: false
    // Whether the lights flicker through a power change: the stutter is on and motion isn't
    // reduced.
    readonly property bool strikes: stutter && !reduced
}
