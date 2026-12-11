import QtQuick
import KubaOS.Components as K

// One month of a `Calendar`'s year: `kubaos-ui`'s `calendar::month_of_year`. A control as tall as
// a regular button at the control radius, rising toward the highest container under the pointer;
// the one `shown` filled with the accent, the state layer over it. The calendar says when the
// keyboard is on it (`focused`) and holds it down (`keyDown`).
K.Pressable {
    id: root

    required property string name
    // The month the calendar shows.
    property bool shown: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    // Whether it takes the room it is given, as a column of the year's.
    property bool fillWidth: true

    function steady(rest: color, pressed: color): var {
        return {
            rest: rest,
            lit: rest,
            litOff: rest,
            pressed: pressed
        };
    }

    implicitHeight: Tokens.size.control_md
    focused: false
    activeFocusOnTab: false

    K.ControlFace {
        control: root
        radius: Tokens.radius.control
        fill: root.shown ? root.steady(Tokens.color.primary, Tokens.color.primary) : root.steady(Tokens.color.surface_container_high, Tokens.color.surface_container_highest)
        layerOver: root.shown ? 1 : 0
    }

    K.CalendarText {
        anchors.fill: parent
        text: root.name
        style: Tokens.type.body_strong
        color: root.shown ? Tokens.color.on_primary : Tokens.color.on_surface
    }

    K.FocusRing {
        shown: root.focused
        controlRadius: Tokens.radius.control
        filled: root.shown
        hot: true
        pressed: root.keyDown
        signs: root.signs
    }
}
