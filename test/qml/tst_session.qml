import QtQuick
import QtTest
import Quickshell
import RealSession as Real

// The shell's own Session service (as the check stages it, beside the stand-in Panels), its
// Process the stand-in, which says it exited before it says it stopped, as Quickshell's does: the
// lock is on before the panel closes, a refused restart or shut down is over before anyone hears
// so and asks for its toast once, one logind took stays under way, and one never started is
// refused.
TestCase {
    id: suite

    name: "Session"

    // What `refused` found under way as it was heard, each time.
    property var heard: []

    Component {
        id: sessionOf

        Real.Session {}
    }

    function make() {
        const session = createTemporaryObject(sessionOf, suite);
        session.refused.connect(action => suite.heard = suite.heard.concat([[action, session.going]]));
        return session;
    }

    function toasts() {
        return Quickshell.detached.filter(each => each[0] === "kubaos-idle");
    }

    function init() {
        suite.heard = [];
        Quickshell.detached = [];
    }

    function test_the_lock_is_on_before_the_panel_closes() {
        const session = make();
        let lockedAtClose = null;
        const closes = Real.Panels.closes;
        const heard = () => lockedAtClose = session.locked;
        Real.Panels.closesChanged.connect(heard);

        session.lock();
        Real.Panels.closesChanged.disconnect(heard);

        compare(Real.Panels.closes, closes + 1);
        compare(lockedAtClose, true, "locked already as the panel closes");
    }

    function test_a_refused_shut_down_is_over_before_anyone_hears_and_says_so_once() {
        const session = make();

        session.poweroff(false);
        compare(session.going, "poweroff");

        tryCompare(suite, "heard", [["poweroff", ""]]);
        compare(toasts(), [["kubaos-idle", "refused", "poweroff"]]);
    }

    function test_a_dot_session_never_started_is_refused() {
        const session = make();

        session.reboot(false);

        tryCompare(suite, "heard", [["reboot", ""]]);
        compare(toasts().length, 1);
    }

    function test_one_logind_took_stays_under_way_and_takes_no_other() {
        const session = make();

        session.reboot(true);
        wait(50);

        compare(session.going, "reboot");
        session.poweroff(false);
        wait(50);
        compare(session.going, "reboot", "no other goes meanwhile");
        compare(suite.heard, []);
        compare(toasts(), []);
    }
}
