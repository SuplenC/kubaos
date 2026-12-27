import QtQuick
import QtTest
import KubaOS.Components as K

// `FocusRing.qml`: its line as the control under it fills.
TestCase {
    name: "FocusRing"
    when: windowShown

    K.FocusRing {
        id: ring

        shown: true
        line: [K.Tokens.color.primary_fill_line, K.Tokens.color.primary_fill_glass]
        signs: 1
    }

    function test_a_lit_line_fades_to_the_cores_colour_as_its_control_fills(): void {
        compare(ring.shownLine, K.Tokens.color.primary);

        ring.filled = true;

        compare(ring.shownLine, K.Tokens.color.primary);
        tryCompare(ring, "shownLine", K.Tokens.color.primary_fill_line);
    }
}
