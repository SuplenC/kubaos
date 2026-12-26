import QtQuick
import QtTest
import KubaOS.Components as K

// `Toast.qml`: what its words and its undo hint take of a room too short for both.
Item {
    id: page

    width: K.Tokens.size.column
    height: K.Tokens.size.column

    TestCase {
        id: suite

        readonly property string words: "Forgot Home 5G and every other network saved here."

        name: "Toast"
        when: windowShown

        Component {
            id: toast

            K.Toast {
                text: suite.words
                shown: true
            }
        }

        function test_with_no_room_for_its_words_they_wrap_and_the_hint_stays_whole(): void {
            const alone = createTemporaryObject(toast, page);
            const made = createTemporaryObject(toast, page, {
                undo: ["Ctrl+Z", "Undo"]
            });
            tryVerify(() => made.implicitWidth > alone.implicitWidth && alone.implicitHeight > 24);
            waitForRendering(made);
            const line = alone.implicitHeight;
            const hint = made.implicitWidth - alone.implicitWidth;

            made.room = alone.implicitWidth;
            alone.room = made.room - hint;

            tryVerify(() => made.implicitHeight > line);
            tryVerify(() => Math.abs(made.implicitWidth - alone.implicitWidth - hint) < 1);
        }
    }
}
