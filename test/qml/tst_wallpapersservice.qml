import QtQuick
import QtTest
import Quickshell.Io
import KubaOS.Components as K
import kubaos.shell.services as Shell

// The shell's own Wallpapers service, its commands held by the test (`Held`) and ended as it
// says, so nothing runs: the schemes' queue, a scheme that failed, two galleries asking at once,
// depth turned off and on again, and the picture landing as `dot-theme set` runs.
TestCase {
    id: suite

    name: "WallpapersService"

    readonly property QtObject service: Shell.Wallpapers

    // A scheme as matugen writes it, its primary `primary` in both modes.
    function scheme(primary: string): string {
        return JSON.stringify({
            colors: {
                primary: {
                    dark: {
                        color: primary
                    },
                    light: {
                        color: primary
                    }
                }
            }
        });
    }

    // The pictures whose scheme is being made now.
    function making(): var {
        return Held.commands().filter(command => command.includes("dot-theme scheme")).map(command => command.split(" ").pop());
    }

    function indexOf(words: string): int {
        return Held.commands().findIndex(command => command.includes(words));
    }

    function init() {
        Held.holding = false;
        while (Held.waiting.length > 0)
            Held.finish(0, "", 0);
        wait(0);
        suite.service.schemeHolders = [];
        suite.service.schemesWanted = [];
        suite.service.schemesChecked = {};
        suite.service.schemes = {};
        suite.service.depthAsked = {};
        suite.service.landing = "";
        Held.holding = true;
    }

    function cleanup() {
        Held.holding = false;
        while (Held.waiting.length > 0)
            Held.finish(0, "", 0);
        wait(0);
    }

    function test_the_picture_in_front_is_made_first_and_one_at_a_time() {
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg", "/p/b.jpg", "/p/c.jpg"]);
        compare(suite.making(), ["/p/a.jpg"]);
        compare(suite.service.schemesWanted, ["/p/b.jpg", "/p/c.jpg"]);

        // A step to the last picture names it first.
        suite.service.wantSchemes("wallpaper-A", ["/p/c.jpg", "/p/b.jpg"]);
        compare(suite.service.schemesWanted, ["/p/c.jpg", "/p/b.jpg"]);

        // design-allow(colour): a test's fixture, not a design value.
        Held.finish(suite.indexOf("/p/a.jpg"), suite.scheme("#112233"), 0);
        // design-allow(colour): a test's fixture, not a design value.
        compare(suite.service.schemes["/p/a.jpg"].dark.primary, "#112233");
        tryVerify(() => suite.making().length === 1);
        compare(suite.making(), ["/p/c.jpg"]);
    }

    function test_a_scheme_that_failed_is_asked_for_again_at_the_next_opening() {
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg"]);
        Held.finish(suite.indexOf("/p/a.jpg"), "", 1);
        compare(suite.service.schemes["/p/a.jpg"], null);
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg"]);
        wait(0);
        compare(suite.making(), [], "asked twice in one opening");

        suite.service.stopSchemes("wallpaper-A");
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg"]);
        compare(suite.making(), ["/p/a.jpg"]);
    }

    function test_a_run_ending_after_the_gallery_shut_is_asked_for_again() {
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg"]);
        suite.service.stopSchemes("wallpaper-A");
        // design-allow(colour): a test's fixture, not a design value.
        Held.finish(suite.indexOf("/p/a.jpg"), suite.scheme("#112233"), 0);
        wait(0);
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg"]);
        compare(suite.making(), ["/p/a.jpg"]);
    }

    function test_a_gallery_shutting_leaves_the_other_screen_s_queue() {
        suite.service.wantSchemes("wallpaper-A", ["/p/a.jpg", "/p/b.jpg"]);
        suite.service.wantSchemes("wallpaper-B", ["/p/c.jpg"]);
        suite.service.stopSchemes("wallpaper-A");
        compare(suite.service.schemesWanted, ["/p/c.jpg", "/p/b.jpg"]);
        suite.service.stopSchemes("wallpaper-B");
        compare(suite.service.schemesWanted, []);
    }

    function test_depth_turned_off_waits_for_its_command_then_on_again_reads_the_layers() {
        const path = "/p/a.jpg";
        suite.service.setDepth(path, false);
        compare(Held.commands(), [`kubaos depth skip ${path}`]);
        verify(suite.service.depthOf(path).pending);
        verify(suite.service.depthOf(path).flat);
        suite.service.setDepth(path, true);
        compare(Held.commands().length, 1, "a second turn while one runs");

        Held.finish(0, "", 0);
        tryVerify(() => !suite.service.depthOf(path).pending);

        suite.service.setDepth(path, true);
        compare(Held.commands(), [`kubaos depth unskip ${path}`]);
        Held.finish(0, "", 0);
        verify(suite.indexOf("depth.toml") >= 0, "the layers are not read again");
        tryVerify(() => !suite.service.depthOf(path).pending);
        verify(!suite.service.depthOf(path).flat);
    }

    function test_depth_that_failed_to_turn_off_is_on_again() {
        const path = "/p/a.jpg";
        suite.service.setDepth(path, false);
        Held.finish(0, "", 1);
        tryVerify(() => !suite.service.depthOf(path).pending);
        verify(!suite.service.depthOf(path).flat);
    }

    function test_the_last_picture_sent_is_landing_until_its_set_has_failed() {
        suite.service.set("/p/a.jpg");
        compare(suite.service.landing, "/p/a.jpg");
        suite.service.set("/p/b.jpg");
        compare(suite.service.landing, "/p/b.jpg", "a set queued behind another");
        Held.finish(suite.indexOf("dot-theme set /p/a.jpg"), "", 0);
        compare(suite.service.landing, "/p/b.jpg", "the one before it ending");
    }

    function test_a_set_that_failed_has_landed_at_once() {
        suite.service.set("/p/a.jpg");
        Held.finish(suite.indexOf("dot-theme set /p/a.jpg"), "", 1);
        compare(suite.service.landing, "");
    }

    function test_a_picture_set_but_not_read_back_has_landed_a_little_after() {
        suite.service.set("/p/a.jpg");
        Held.finish(suite.indexOf("dot-theme set /p/a.jpg"), "", 0);
        wait(0);
        compare(suite.service.landing, "/p/a.jpg");
        tryCompare(suite.service, "landing", "", K.Tokens.duration.slow * 4);
    }
}
