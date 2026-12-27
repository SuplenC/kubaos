import QtQuick
import QtTest
import kubaos.shell.services as Shell

// The shell's own Stills service: the set stays while anyone still holds it, and one taken again
// as the desktop stands is the same set, so nothing drawing it starts over.
TestCase {
    id: suite

    name: "StillsService"

    readonly property QtObject stills: Shell.Stills

    SignalSpy {
        id: changes

        target: suite.stills
        signalName: "takenChanged"
    }

    function test_a_set_taken_again_as_the_desktop_stands_is_kept() {
        suite.stills.take("lock");
        const set = suite.stills.taken;
        changes.clear();
        suite.stills.take("wallpaper-DP-1");
        verify(suite.stills.taken === set, "the same desktop was taken as a new set");
        compare(changes.count, 0);
        suite.stills.forget("wallpaper-DP-1");
        suite.stills.forget("lock");
    }

    function test_the_set_stays_while_another_still_holds_it() {
        suite.stills.take("lock");
        suite.stills.take("wallpaper-DP-1");
        // A set of its own, so its going is seen whatever the stand-ins' screens hold.
        const set = {
            "DP-1": []
        };
        suite.stills.settling = false;
        suite.stills.taken = set;

        suite.stills.forget("wallpaper-DP-1");
        compare(suite.stills.holders, ["lock"]);
        verify(suite.stills.taken === set, "the gallery letting go dropped the lock's set");

        suite.stills.forget("lock");
        compare(suite.stills.holders, []);
        compare(suite.stills.taken, {});
    }
}
