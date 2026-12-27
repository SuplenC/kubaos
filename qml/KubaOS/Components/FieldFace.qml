import QtQuick
import KubaOS.Components as K

// A field's box, under its content: its fill, and its hairline inside its edge laid over it. A
// shut select takes the same: `kubaos-ui`'s `field::face`.
Rectangle {
    id: root

    // `Normal`, `Locked` or `Disabled`.
    property string status: "Normal"
    // How far its fill has gone to its lit one, and its tone to the error's, 0 to 1.
    property real up: 0
    property real invalid: 0
    // The roles it draws in: the tokens', or a scheme's (`Look.schemed`).
    property var roles: Tokens.color

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property color line: {
        const c = root.roles;
        if (root.status === "Disabled")
            return K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container);
        return K.Look.mix(K.Look.sunkenIn(root.status === "Locked" ? "locked" : "input", c), c.error, root.invalid);
    }

    radius: Tokens.radius.control
    border.width: K.Look.hairline(root.dpr)
    border.color: K.Look.over(root.line, root.color)
    color: {
        const c = root.roles;
        if (root.status === "Disabled")
            return K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container);
        const rest = c.surface_container_high;
        // One that is wrong keeps its own fill: the error's line is what shows.
        const lifted = K.Look.mix(c.surface_container_highest, rest, root.invalid);
        return K.Look.alpha(K.Look.mix(rest, lifted, root.up), root.status === "Locked" ? Tokens.opacity.locked : 1);
    }
}
