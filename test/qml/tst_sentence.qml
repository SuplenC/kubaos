import QtQuick
import QtTest
import KubaOS.Components as K

// `Sentence.qml`: a `[Key]` is a keycap where it stands, unless the words are plain, a feed's that
// name no keys.
Item {
    id: page

    width: K.Tokens.size.column
    height: K.Tokens.size.column

    readonly property string said: "Gusts of 70 km/h [Bft 8] from the west."

    K.Sentence {
        id: keyed

        width: page.width
        text: page.said
    }

    K.Sentence {
        id: plain

        width: page.width
        text: page.said
        plain: true
    }

    TestCase {
        name: "Sentence"
        when: windowShown

        function test_a_bracket_names_a_key(): void {
            compare(keyed.runs.filter(run => run.key !== undefined).map(run => run.key), ["Bft 8"]);
        }

        function test_plain_words_keep_their_brackets_as_words(): void {
            verify(!plain.keyed);
            compare(plain.runs.length, 0);
        }
    }
}
