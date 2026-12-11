import QtQuick
import QtTest
import KubaOS.Components as K

// A notification popup: two lines, their dismiss only under the pointer or the keyboard, opening in
// place into the card at a click or Enter, its chevron unfolding the text, folding at a click on its words or Esc, and dismissed by
// Delete; its time held while it is open.
TestCase {
    id: suite

    name: "NotificationPopup"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 400

    K.NotificationPopup {
        id: popup

        // design-allow(size): a test's fixture, not a design value.
        width: 376
        appName: "Backups"
        when: "21:47"
        summary: "Backup finished"
        body: "Everything was copied."
        mainAction: "Open"
        onOpenRequested: open => popup.open = open
    }

    SignalSpy {
        id: dismisses

        target: popup
        signalName: "dismissRequested"
    }

    SignalSpy {
        id: mains

        target: popup
        signalName: "mainPicked"
    }

    SignalSpy {
        id: ends

        target: popup
        signalName: "timedOut"
    }

    function init() {
        K.Motion.reduced = true;
        mouseMove(suite, suite.width - 1, suite.height - 1);
        popup.open = false;
        popup.counting = false;
        popup.focus = false;
        popup.count = 1;
        popup.body = "Everything was copied.";
        for (const spy of [dismisses, mains, ends])
            spy.clear();
        tryVerify(() => popup.opening === 0 && popup.faded === 1 && !popup.pointed);
    }

    function cleanup() {
        K.Motion.reduced = false;
    }

    function folded() {
        return K.Tokens.space.s8 * 2 + K.Tokens.type.label.line + K.Tokens.type.small.line;
    }

    function clickWords() {
        mouseClick(popup, K.Tokens.space.s12 * 2, K.Tokens.space.s8 * 2 + K.Tokens.size.control_sm + K.Tokens.space.s4);
    }

    function test_it_is_two_lines_tall() {
        compare(popup.implicitHeight, folded());
    }

    function test_a_click_opens_it_into_its_card_and_a_second_on_its_words_folds_it() {
        mouseClick(popup, K.Tokens.space.s12 * 2, popup.height / 2);
        verify(popup.open);
        tryVerify(() => popup.implicitHeight > folded());

        waitForRendering(popup);
        clickWords();

        verify(!popup.open);
        tryVerify(() => popup.implicitHeight === folded());
    }

    function test_open_a_click_on_its_band_leaves_it_open() {
        popup.open = true;
        waitForRendering(popup);

        mouseClick(popup, K.Tokens.space.s12 * 4, K.Tokens.space.s8 + K.Tokens.size.control_sm / 2);

        verify(popup.open);
    }

    function openLong() {
        popup.body = "Everything was copied, and checked against what was there before. ".repeat(6);
        popup.open = true;
        waitForRendering(popup);
        tryVerify(() => popup.faded === 1);
    }

    function test_open_its_chevron_unfolds_its_text_and_folds_it_again() {
        openLong();
        const chevron = findChild(popup, "chevron");
        const cut = popup.implicitHeight;
        verify(chevron.visible);

        mouseClick(chevron);
        verify(popup.open);
        tryVerify(() => popup.implicitHeight > cut);

        mouseClick(chevron);
        verify(popup.open);
        tryCompare(popup, "implicitHeight", cut);
    }

    function test_open_a_click_on_its_unfolded_words_folds_the_popup_and_its_text() {
        openLong();
        mouseClick(findChild(popup, "chevron"));
        verify(popup.unfolded);

        clickWords();

        verify(!popup.open);
        verify(!popup.unfolded);
        tryVerify(() => popup.implicitHeight === folded());
    }

    function test_open_a_click_on_its_cut_off_words_folds_it() {
        openLong();

        clickWords();

        verify(!popup.open);
    }

    function test_open_its_button_runs_the_action_and_keeps_it_open() {
        popup.open = true;
        waitForRendering(popup);

        const main = findChild(popup, "main");
        tryVerify(() => main.width > 0 && popup.faded === 1);
        mouseClick(main);

        compare(mains.count, 1);
        verify(popup.open);
    }

    function test_enter_opens_and_folds_it_esc_folds_it_and_delete_dismisses_it() {
        popup.forceActiveFocus();

        keyClick(Qt.Key_Return);
        verify(popup.open);
        keyClick(Qt.Key_Return);
        verify(!popup.open);
        keyClick(Qt.Key_Return);
        keyClick(Qt.Key_Escape);
        verify(!popup.open);
        keyClick(Qt.Key_Delete);
        compare(dismisses.count, 1);
    }

    function test_its_dismiss_shows_under_the_pointer_and_takes_the_app_and_time_s_place() {
        const dismiss = findChild(popup, "dismiss");
        verify(!dismiss.visible);

        mouseMove(popup, popup.width / 2, popup.height / 2);
        tryCompare(dismiss, "opacity", 1);
        mouseClick(dismiss);

        compare(dismisses.count, 1);
        verify(!popup.open);
    }

    function test_open_its_time_is_held() {
        popup.timeout = 200;
        popup.open = true;
        popup.counting = true;

        wait(400);

        compare(ends.count, 0);
        popup.open = false;
        ends.wait(1000);
    }

    function test_several_show_their_count_in_the_symbol_s_place_up_to_99() {
        popup.count = 140;
        const tile = findChild(popup, "count") ?? null;
        verify(tile !== null && tile.visible);
        compare(tile.text, "99+");
    }
}
