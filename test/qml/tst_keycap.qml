import QtQuick
import QtTest
import KubaOS.Components as K

// `Keycap.qml`: a faded key takes the room in a row that it takes whole.
Item {
    id: page

    width: K.Tokens.size.column
    height: K.Tokens.size.column

    component Keys: K.Row {
        property real fade: 1

        gap: K.Tokens.space.s4

        Repeater {
            model: ["Ctrl", "Enter"]

            K.Keycap {
                required property string modelData

                key: modelData
                opacity: parent.fade
            }
        }
    }

    Keys {
        id: whole
    }

    Keys {
        id: faded

        y: K.Tokens.space.s32
        fade: K.Tokens.opacity.disabled_content
    }

    TestCase {
        name: "Keycap"
        when: windowShown

        function test_faded_keys_take_the_room_of_whole_ones(): void {
            waitForRendering(page);
            verify(whole.implicitWidth > 0);

            compare(faded.implicitWidth, whole.implicitWidth);
        }
    }
}
