import QtQuick
import QtTest
import KubaOS.Components as K

// A popup's time left: it runs down while nothing holds it, stops while the pointer is on the popup
// (or its menu holds it) or it is out of view, goes on from where it stopped, and costs its card
// nothing as it runs.
TestCase {
    id: suite

    name: "Countdown"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 200

    Item {
        id: view

        K.NotificationCard {
            id: countdown

            // design-allow(size): a test's fixture, not a design value.
            width: 320
            summary: "Backup finished"
            popup: true
            timeout: 300
        }
    }

    // What the card is worked out from, each time one of them changes.
    property int worked: 0

    Connections {
        target: countdown

        function onImplicitHeightChanged() {
            suite.worked += 1;
        }

        function onHeightChanged() {
            suite.worked += 1;
        }

        function onFillChanged() {
            suite.worked += 1;
        }
    }

    SignalSpy {
        id: finished

        target: countdown
        signalName: "timedOut"
    }

    function init() {
        countdown.counting = false;
        countdown.held = false;
        view.visible = true;
        finished.clear();
        countdown.counting = true;
    }

    function test_it_runs_down_to_the_end() {
        finished.wait(1000);

        compare(countdown.remaining, 0);
    }

    function test_hovering_stops_it_where_it_is() {
        wait(100);
        countdown.held = true;
        const left = countdown.remaining;

        wait(400);

        compare(countdown.remaining, left);
        compare(finished.count, 0);
        verify(left > 0 && left < 1);
    }

    function test_it_goes_on_from_where_it_stopped() {
        wait(100);
        countdown.held = true;
        wait(400);

        countdown.held = false;

        verify(countdown.remaining > 0);
        finished.wait(1000);
    }

    function test_held_from_the_start_it_never_runs() {
        countdown.counting = false;
        countdown.held = true;
        countdown.counting = true;

        wait(400);

        compare(countdown.remaining, 1);
        compare(finished.count, 0);
    }

    function test_out_of_view_it_stops_and_goes_on_once_seen() {
        wait(100);
        view.visible = false;
        const left = countdown.remaining;

        wait(400);

        compare(countdown.remaining, left);
        view.visible = true;
        finished.wait(1000);
    }

    // The line is drawn again as it runs down, and it alone: the card is laid out once.
    function test_running_down_moves_the_line_and_nothing_of_the_card() {
        const line = findChild(countdown, "timeLeft");
        K.LayoutPasses.count = 0;
        suite.worked = 0;
        const widths = new Set();

        while (countdown.remaining > 0.2) {
            widths.add(line.width);
            wait(10);
        }

        verify(widths.size > 3, "the line ran down");
        compare(K.LayoutPasses.count, 0, "no layout arranged anything");
        compare(suite.worked, 0, "nothing of the card changed");
    }
}
