pragma ComponentBehavior: Bound

import QtQuick
import QtTest
import KubaOS.Components as K

// A select's keys and pointer: what opens its list, moves the highlight, picks and closes, with
// the keyboard on the select throughout; and where its list goes.
TestCase {
    id: suite

    name: "Select"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    // design-allow(size): a test's fixture, not a design value.
    height: 500
    visible: true

    readonly property list<string> many: ["None", "Austria", "Belgium", "Czechia", "Denmark", "Finland", "France", "Germany", "Greece", "Italy", "Netherlands", "Poland", "Portugal", "Spain"]

    K.Select {
        id: select

        width: K.Tokens.size.menu
        options: ["None", "Germany", "Italy", "Poland"]
        currentIndex: 3
    }

    K.Select {
        id: words

        // design-allow(size): a test's fixture, not a design value.
        y: 400
        inline: true
        options: ["Default", "Headphones"]
        icons: ["bluetooth", "headphones"]
        currentIndex: 0
    }

    K.Button {
        id: next

        // design-allow(size): a test's fixture, not a design value.
        x: 300
        // design-allow(size): a test's fixture, not a design value.
        y: 440
        text: "Next"
    }

    SignalSpy {
        id: picks

        target: select
        signalName: "picked"
    }

    SignalSpy {
        id: inlinePicks

        target: words
        signalName: "picked"
    }

    function init() {
        K.Motion.reduced = true;
        select.dismiss();
        words.dismiss();
        select.y = 0;
        select.options = ["None", "Germany", "Italy", "Poland"];
        select.descriptions = [];
        select.currentIndex = 3;
        select.enabled = true;
        select.forceActiveFocus();
        picks.clear();
        inlinePicks.clear();
    }

    function cleanup() {
        K.Motion.reduced = false;
    }

    function test_enter_space_and_the_arrows_open_it_on_its_pick_data() {
        return [Qt.Key_Return, Qt.Key_Space, Qt.Key_Down, Qt.Key_Up].map(key => ({
                    tag: String(key),
                    key: key
                }));
    }

    function test_enter_space_and_the_arrows_open_it_on_its_pick(row) {
        keyClick(row.key);

        verify(select.open);
        compare(select.menu.currentIndex, 3);
        verify(select.activeFocus, "the keyboard stays on the select");
    }

    function test_the_highlight_stops_at_either_end() {
        select.show();

        keyClick(Qt.Key_Down);
        compare(select.menu.currentIndex, 3);
        keyClick(Qt.Key_Home);
        keyClick(Qt.Key_Up);
        compare(select.menu.currentIndex, 0);
        keyClick(Qt.Key_End);
        compare(select.menu.currentIndex, 3);
    }

    function test_a_letter_goes_to_the_next_option_starting_with_it() {
        select.show();

        keyClick(Qt.Key_G);
        compare(select.menu.currentIndex, 1);
        keyClick(Qt.Key_X);
        compare(select.menu.currentIndex, 1);
    }

    function test_enter_picks_the_highlighted_option_and_closes() {
        select.show();
        keyClick(Qt.Key_Home);

        keyClick(Qt.Key_Return);

        compare(picks.count, 1);
        compare(picks.signalArguments[0][0], 0);
        verify(!select.open);
        verify(select.activeFocus, "the keyboard stays on the select");
    }

    function test_escape_closes_with_nothing_picked() {
        select.show();

        keyClick(Qt.Key_Escape);

        verify(!select.open);
        compare(picks.count, 0);
    }

    function test_tab_closes_it_and_moves_on() {
        select.show();

        keyClick(Qt.Key_Tab);

        verify(!select.open);
        verify(!select.activeFocus);
        compare(picks.count, 0);
    }

    function test_a_click_opens_it_and_one_on_the_value_shuts_it() {
        mouseClick(select, select.width / 2, select.height / 2);
        verify(select.open);
        tryCompare(select, "way", 1);

        mouseClick(select, select.width / 2, select.height / 2);
        verify(!select.open);
    }

    function test_a_click_on_an_option_picks_it() {
        select.show();
        tryCompare(select, "way", 1);
        const row = select.menu.entryItem(1);

        mouseClick(row, row.width / 2, row.height / 2);

        compare(picks.count, 1);
        compare(picks.signalArguments[0][0], 1);
        verify(!select.open);
    }

    function test_a_press_elsewhere_closes_it() {
        select.show();

        mouseClick(suite, 380, 300);

        verify(!select.open);
        compare(picks.count, 0);
    }

    function test_a_long_list_opens_scrolled_with_three_rows_over_its_pick() {
        select.options = suite.many;
        select.currentIndex = 6;

        select.show();

        const row = select.menu.entryItem(6);
        const row3 = select.menu.entryItem(3);
        const at = row3.mapToItem(select.menu, 0, 0).y;
        compare(at, K.Tokens.space.s4);
        compare(select.menu.implicitHeight, 8 * row.height + 2 * K.Tokens.space.s4);
    }

    function test_it_grows_up_where_there_is_no_room_under_it() {
        select.y = 440;

        select.show();

        verify(select.up);
        tryCompare(select, "way", 1);
        const row = select.menu.entryItem(3);
        verify(row.mapToItem(suite, 0, row.height).y <= select.y, "its list is over it");
    }

    function test_a_disabled_one_does_nothing() {
        select.enabled = false;

        mouseClick(select, select.width / 2, select.height / 2);

        verify(!select.open);
    }

    function test_dismissed_it_is_shut_at_once() {
        K.Motion.reduced = false;
        select.show();
        tryCompare(select, "way", 1);

        select.dismiss();

        compare(select.way, 0);
        verify(!select.floats);
    }

    function test_an_inline_one_s_options_line_up_with_its_words() {
        words.show();
        tryCompare(words, "way", 1);
        const row = words.menu.entryItem(1);

        // 8 inside the row, past its symbol and 8 more.
        const start = () => row.mapToItem(suite, K.Tokens.space.s8 * 2 + K.Tokens.icon.s16, 0).x;

        tryVerify(() => start() === words.x);
        mouseClick(row, row.width / 2, row.height / 2);
        compare(inlinePicks.count, 1);
    }

    function test_a_row_whose_description_wraps_is_a_three_line_row_tall() {
        select.options = ["LDAC", "AAC"];
        select.descriptions = ["The best sound; drops out sooner far from the PC", "Very good sound, steady"];
        select.show();
        tryCompare(select, "way", 1);

        tryCompare(select.menu.entryItem(0), "height", K.Tokens.size.row_three_line);
        tryCompare(select.menu.entryItem(1), "height", K.Tokens.size.row_two_line);
    }
}
