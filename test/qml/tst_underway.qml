import QtQuick
import QtTest

// The restart or shut down under way, as the shell's Session keeps it, in the order Quickshell's
// Process tells it what happened: exited first, then stopped. Refused, it is over before anyone
// hears so; taken by logind, it stays under way until its limit; never started, it is refused.
TestCase {
    id: suite

    name: "UnderWay"

    // What `refused` found under way as it was heard, each time.
    property var heard: []

    // The service's own file, which the frame's module stand-ins don't take the place of.
    function make() {
        const component = Qt.createComponent(Qt.resolvedUrl("../../config/quickshell/services/UnderWay.qml"));
        const made = createTemporaryObject(component, suite);
        made.refused.connect(action => suite.heard = suite.heard.concat([[action, made.action]]));
        return made;
    }

    function init() {
        suite.heard = [];
    }

    function test_refused_it_is_over_before_anyone_hears() {
        const underWay = make();
        verify(underWay.send("poweroff"));

        underWay.ended(75);
        underWay.stopped();

        compare(suite.heard, [["poweroff", ""]], "heard once, with nothing under way");
    }

    function test_taken_by_logind_it_stays_under_way_and_takes_no_other() {
        const underWay = make();
        underWay.send("reboot");

        underWay.ended(0);
        underWay.stopped();

        compare(underWay.action, "reboot");
        verify(!underWay.send("poweroff"), "no other goes meanwhile");
        compare(underWay.action, "reboot");
        compare(suite.heard, []);
    }

    function test_taken_but_never_gone_it_ends_at_its_limit() {
        const underWay = make();
        underWay.limit = 50;
        underWay.send("poweroff");
        underWay.ended(0);

        tryCompare(underWay, "action", "", 1000);
        compare(suite.heard, [], "nothing refused it");
        verify(underWay.send("reboot"), "and another may go");
    }

    function test_never_started_it_is_refused() {
        const underWay = make();
        underWay.send("reboot");

        underWay.stopped();

        compare(suite.heard, [["reboot", ""]]);
    }

    function test_refused_another_may_go() {
        const underWay = make();
        underWay.send("poweroff");
        underWay.ended(1);
        underWay.stopped();

        verify(underWay.send("reboot"));
        compare(underWay.action, "reboot");
    }
}
