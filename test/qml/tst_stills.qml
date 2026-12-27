import QtQuick
import QtTest
import "../../config/quickshell/services/stills.js" as Stills

// Which windows a screen's still holds: those on the workspace it shows, its pinned ones and the
// special workspace open over it, each where Hyprland lays it out on that screen, from the back.
TestCase {
    id: suite

    name: "Stills"

    // A screen at 1920 across the layout, showing workspace 2.
    readonly property var screen: ({
            id: 1,
            // design-allow(size): a test's fixture, not a design value.
            x: 1920,
            y: 0,
            workspace: 2,
            special: 0
        })

    function client(workspace, extra) {
        return Object.assign({
            workspace: {
                id: workspace
            },
            monitor: 1,
            at: [1940, 60],
            // design-allow(size): a test's fixture, not a design value.
            size: [800, 600],
            floating: false,
            pinned: false,
            fullscreen: 0,
            hidden: false,
            mapped: true,
            focusHistoryID: 0
        }, extra ?? {});
    }

    function test_a_window_is_placed_within_its_screen() {
        const shown = Stills.placed([client(2)], suite.screen);

        compare(shown.length, 1);
        compare(shown[0].index, 0);
        compare(shown[0].x, 20);
        compare(shown[0].y, 60);
        compare(shown[0].width, 800);
        compare(shown[0].height, 600);
    }

    function test_only_the_workspace_the_screen_shows_is_held() {
        const shown = Stills.placed([client(1), client(2), client(3)], suite.screen);

        compare(shown.map(each => each.index), [1]);
    }

    function test_a_pinned_window_on_the_screen_is_held_whatever_its_workspace() {
        const shown = Stills.placed([client(5, {
                pinned: true
            }), client(5, {
                pinned: true,
                monitor: 2
            })], suite.screen);

        compare(shown.map(each => each.index), [0]);
    }

    function test_a_hidden_unmapped_or_unplaced_window_is_left_out() {
        const shown = Stills.placed([client(2, {
                hidden: true
            }), client(2, {
                mapped: false
            }), client(2, {
                at: undefined
            }), client(2, {
                size: [0, 0]
            }), client(2)], suite.screen);

        compare(shown.map(each => each.index), [4]);
    }

    function test_floating_windows_lie_over_tiled_ones_the_one_used_last_in_front() {
        const shown = Stills.placed([client(2, {
                floating: true,
                focusHistoryID: 0
            }), client(2, {
                focusHistoryID: 1
            }), client(2, {
                floating: true,
                focusHistoryID: 3
            }), client(2, {
                focusHistoryID: 2
            })], suite.screen);

        compare(shown.map(each => each.index), [3, 1, 2, 0]);
    }

    function test_a_fullscreen_window_lies_on_top_of_its_workspace() {
        const shown = Stills.placed([client(2, {
                fullscreen: 2,
                focusHistoryID: 1
            }), client(2, {
                floating: true,
                focusHistoryID: 0
            })], suite.screen);

        compare(shown.map(each => each.index), [1, 0]);
    }

    function test_the_special_workspace_open_over_the_screen_lies_over_its_own() {
        const over = Object.assign({}, suite.screen, {
            special: -98
        });

        const shown = Stills.placed([client(-98), client(2, {
                floating: true
            })], over);

        compare(shown.map(each => each.index), [1, 0]);
    }

    function test_a_screen_hyprland_doesnt_list_holds_nothing() {
        compare(Stills.placed([client(2)], null), []);
    }

    function test_a_set_read_again_unchanged_is_the_same() {
        const one = {
            "DP-1": [{
                    address: "0x1",
                    // design-allow(size): a test's fixture, not a design value.
                    x: 20,
                    // design-allow(size): a test's fixture, not a design value.
                    y: 60,
                    // design-allow(size): a test's fixture, not a design value.
                    width: 800,
                    // design-allow(size): a test's fixture, not a design value.
                    height: 600
                }]
        };
        const moved = {
            "DP-1": [Object.assign({}, one["DP-1"][0], {
                    // design-allow(size): a test's fixture, not a design value.
                    x: 40
                })]
        };

        verify(Stills.same(one, JSON.parse(JSON.stringify(one))));
        verify(!Stills.same(one, moved), "a window moved is a new set");
        verify(!Stills.same(one, {}), "a screen gone is a new set");
        verify(!Stills.same(one, {
            "DP-1": []
        }), "a window gone is a new set");
    }

    function test_the_whole_desk_holds_every_regular_workspace_s_windows_the_one_used_last_first() {
        const all = Stills.everywhere([client(2, {
                focusHistoryID: 2
            }), client(5, {
                focusHistoryID: 0,
                floating: true
            }), client(-98), client(3, {
                pinned: true
            }), client(4, {
                hidden: true
            }), client(4, {
                mapped: false
            }), client(4, {
                size: [0, 0]
            }), client(7, {
                focusHistoryID: 1
            })]);

        compare(all.map(each => each.index), [1, 7, 0]);
        compare(all[0], {
            index: 1,
            workspace: 5,
            // design-allow(size): a test's fixture, not a design value.
            x: 1940,
            // design-allow(size): a test's fixture, not a design value.
            y: 60,
            // design-allow(size): a test's fixture, not a design value.
            width: 800,
            // design-allow(size): a test's fixture, not a design value.
            height: 600,
            floating: true,
            used: 0
        });
    }

    function test_a_whole_desk_read_again_unchanged_is_the_same() {
        const one = [{
                address: "a",
                workspace: 2,
                x: 0,
                y: 0,
                // design-allow(size): a test's fixture, not a design value.
                width: 10,
                // design-allow(size): a test's fixture, not a design value.
                height: 10,
                floating: false
            }];
        const moved = [Object.assign({}, one[0], {
                workspace: 3
            })];

        verify(Stills.sameEverywhere(one, JSON.parse(JSON.stringify(one))));
        verify(!Stills.sameEverywhere(one, moved), "a window moved to another workspace is a new set");
        verify(!Stills.sameEverywhere(one, []), "a window gone is a new set");
    }

    function test_the_set_is_held_until_its_last_owner_lets_it_go() {
        const both = Stills.holding(Stills.holding([], "power", true), "lock", true);

        compare(both, ["power", "lock"]);
        compare(Stills.holding(both, "power", false), ["lock"]);
        compare(Stills.holding(Stills.holding(both, "power", false), "lock", false), []);
    }

    function test_an_owner_taking_again_holds_it_once() {
        compare(Stills.holding(["lock"], "lock", true), ["lock"]);
        compare(Stills.holding(["lock"], "power", false), ["lock"]);
    }
}
