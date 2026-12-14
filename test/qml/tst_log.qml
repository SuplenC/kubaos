import QtQuick
import QtTest
import KubaOS.Components as K

// A log never jumps: at its end it follows its newest line, and scrolled up, what is read holds
// still as lines arrive and as lines leave from its top.
TestCase {
    id: suite

    name: "Log"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 300

    function numbered(from: int, count: int): var {
        return Array.from({
            length: count
        }, (_, i) => ({
                    level: "info",
                    text: `line ${from + i}`
                }));
    }

    function scroller(): Flickable {
        return Array.from(log.children).find(item => item instanceof Flickable);
    }

    K.Log {
        id: log

        // design-allow(size): a test's fixture, not a design value.
        width: 300
        // design-allow(size): a test's fixture, not a design value.
        height: 104
    }

    TextEdit {
        id: paste

        visible: false
    }

    function init(): void {
        log.first = 0;
        log.lines = suite.numbered(0, 40);
        log.scrollTo(Infinity);
        tryCompare(log, "reach", 40 * log.style.line + 2 * K.Tokens.space.s12 - log.height);
        log.forceActiveFocus();
    }

    function test_at_its_end_it_follows_the_newest_line(): void {
        log.lines = suite.numbered(0, 60);

        tryCompare(suite.scroller(), "contentY", 60 * log.style.line + 2 * K.Tokens.space.s12 - log.height);
    }

    function test_scrolled_up_it_holds_still_as_lines_arrive(): void {
        keyClick(Qt.Key_Home);
        keyClick(Qt.Key_Down);
        log.lines = suite.numbered(0, 60);
        tryCompare(log, "reach", 60 * log.style.line + 2 * K.Tokens.space.s12 - log.height);

        compare(suite.scroller().contentY, log.style.line);
    }

    function test_scrolled_up_it_holds_still_as_lines_leave(): void {
        log.scrollTo(10 * log.style.line);
        wait(0);
        log.first = 4;
        log.lines = suite.numbered(4, 40);
        wait(50);

        compare(suite.scroller().contentY, 6 * log.style.line);
    }

    function test_end_follows_again(): void {
        keyClick(Qt.Key_Home);
        verify(!log.follows);

        keyClick(Qt.Key_End);

        verify(log.follows);
        compare(suite.scroller().contentY, log.reach);
    }

    function test_a_drag_selects_words_to_copy(): void {
        keyClick(Qt.Key_Home);
        const x = words => K.Tokens.space.s16 + K.Advances.of(log.style, false, words);
        const y = line => K.Tokens.space.s12 + (line + 0.5) * log.style.line;

        mousePress(log, x("li"), y(0));
        mouseMove(log, x("line"), y(1));
        mouseRelease(log, x("line"), y(1));
        keyClick(Qt.Key_C, Qt.ControlModifier);
        paste.clear();
        paste.paste();

        compare(paste.text, "ne 0\nline");
    }

    function test_a_drag_ends_at_the_letter_under_it_past_glyphs_of_another_font(): void {
        const words = "東京 → fetched";
        log.lines = [
            {
                level: "info",
                text: words
            }
        ];
        tryCompare(log, "reach", 0);
        const left = K.Tokens.space.s16;
        const top = K.Tokens.space.s12 + log.style.line / 2;
        const across = K.Advances.of(log.style, true, "東京 → ");

        mouseDrag(log, left, top, across, 0);

        compare(log.selection.map(end => end.at), [0, "東京 → ".length]);
    }
}
