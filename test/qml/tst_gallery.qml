import QtQuick
import QtTest
import "../../config/quickshell/modules/wallpaper/gallery.js" as Gallery
import "../../qml/KubaOS/Components/lockmoves.js" as Moves
import "gallery-tones.js" as Tones

TestCase {
    name: "Gallery"

    readonly property var keys: ({
            left: Qt.Key_Left,
            right: Qt.Key_Right,
            up: Qt.Key_Up,
            down: Qt.Key_Down,
            space: Qt.Key_Space,
            enter: Qt.Key_Enter,
            ret: Qt.Key_Return,
            escape: Qt.Key_Escape
        })

    function test_the_arrows_and_hjkl_walk_the_wall_and_the_floors() {
        compare(Gallery.action(Qt.Key_Left, "", true, keys), "before");
        compare(Gallery.action(Qt.Key_L, "l", true, keys), "after");
        compare(Gallery.action(Qt.Key_Up, "", true, keys), "up");
        compare(Gallery.action(Qt.Key_J, "j", true, keys), "down");
    }

    function test_the_number_keys_pick_the_views() {
        compare([Gallery.action(Qt.Key_1, "1", true, keys), Gallery.action(Qt.Key_2, "2", true, keys), Gallery.action(Qt.Key_3, "3", true, keys)], ["picture", "desktop", "lock"]);
    }

    function test_space_and_enter_on_a_control_press_it_rather_than_step_or_apply() {
        compare(Gallery.action(Qt.Key_Space, " ", false, keys), "");
        compare(Gallery.action(Qt.Key_Return, "\r", false, keys), "");
        compare(Gallery.action(Qt.Key_Space, " ", true, keys), "step");
        compare(Gallery.action(Qt.Key_Return, "\r", true, keys), "apply");
    }

    function test_f_d_w_and_esc_do_what_the_shortcuts_say() {
        compare(Gallery.action(Qt.Key_F, "f", false, keys), "step");
        compare(Gallery.action(Qt.Key_D, "D", false, keys), "depth");
        compare(Gallery.action(Qt.Key_W, "w", false, keys), "wake");
        compare(Gallery.action(Qt.Key_Escape, "", false, keys), "cancel");
        compare(Gallery.action(Qt.Key_X, "x", true, keys), "");
    }

    function test_a_step_is_held_to_the_wall_s_ends() {
        compare(Gallery.stepped(2, 1, 5), 3);
        compare(Gallery.stepped(4, 1, 5), -1);
        compare(Gallery.stepped(0, -1, 5), -1);
        compare(Gallery.stepped(0, 1, 0), -1);
    }

    function test_an_empty_floor_is_reached_only_from_the_wall_s_picture_view() {
        const floors = [
            {
                count: 5
            },
            {
                count: 0
            }
        ];

        verify(Gallery.canGoTo(1, floors, "picture", false));
        verify(!Gallery.canGoTo(1, floors, "lock", false));
        verify(!Gallery.canGoTo(1, floors, "picture", true));
        verify(Gallery.canGoTo(0, floors, "lock", true));
        verify(!Gallery.canGoTo(2, floors, "picture", false));
    }

    function test_the_kicker_says_which_of_how_many_or_that_the_folder_is_empty() {
        compare(Gallery.kicker("Shinjuku", 2, 5), "Shinjuku · 03 / 05");
        compare(Gallery.kicker("Mine", 0, 0), "Mine · empty");
    }

    function test_your_own_folder_is_mine_and_a_set_keeps_its_name() {
        compare(Gallery.floorName("yours"), "Mine");
        compare(Gallery.floorName("shinjuku"), "Shinjuku");
        compare(Gallery.floorIcon("yours"), "person");
    }

    function test_a_picture_is_named_by_its_file() {
        compare(Gallery.nameOf("/sets/japanese/tokyo-tower-blue-hour.jpg"), "Tokyo tower blue hour");
    }

    function test_the_chips_say_current_video_and_depth() {
        compare(Gallery.chips(true, true, true, false, false).map(c => c.text), ["Current", "Video", "Depth"]);
        compare(Gallery.chips(false, false, true, true, false), [
            {
                text: "Depth off",
                kind: "Neutral",
                icon: "deployed_code"
            }
        ]);
        compare(Gallery.chips(false, true, false, false, true)[0].text, "Video, still");
        compare(Gallery.chips(false, false, false, false, false), []);
    }

    function test_a_flat_picture_s_switch_says_why() {
        compare(Gallery.depthWords(false, false), "No cut-out: this picture is flat.");
        compare(Gallery.depthWords(true, true), "Off: one layer.");
        compare(Gallery.depthWords(true, false), "The city stands off the sky.");
    }

    function test_only_the_lock_in_front_of_you_wakes() {
        compare(Gallery.phaseOf("lock", true, true), "awake");
        compare(Gallery.phaseOf("lock", false, true), "rest");
        compare(Gallery.phaseOf("picture", true, true), "picture");
    }

    function test_the_one_in_front_plays_the_lock_s_own_moves_and_the_others_a_simpler_one() {
        compare(Gallery.viewMove("desktop", "lock", true, false), "locking");
        compare(Gallery.viewMove("desktop", "lock", false, false), "sideToLock");
        compare(Gallery.viewMove("lock", "desktop", true, true), "fromAwake");
        compare(Gallery.viewMove("lock", "desktop", true, false), "touching");
        compare(Gallery.viewMove("picture", "lock", false, false), "pictureToLockSide");
    }

    function test_every_move_between_the_views_is_one_of_the_lock_s_and_ends_in_its_view() {
        const ends = {
            picture: "picture",
            desktop: "desktop",
            lock: "rest"
        };
        for (const from of ["picture", "desktop", "lock"]) {
            for (const to of ["picture", "desktop", "lock"]) {
                if (from === to)
                    continue;
                for (const main of [true, false]) {
                    const name = Gallery.viewMove(from, to, main, false);

                    compare(Moves.endsIn(name), ends[to], `${from} to ${to}`);
                    verify(Moves.tracksOf(name, false).length > 0);
                    verify(Moves.tracksOf(name, true).length > 0);
                }
            }
        }
    }

    function test_the_strike_flickers_through_its_steps_and_steady_fades_between_them() {
        const steps = [0.6, 0, 1];

        compare(Gallery.strikeAt(steps, true, 0), 0);
        compare(Gallery.strikeAt(steps, true, 0.3), 0.6);
        compare(Gallery.strikeAt(steps, true, 0.55), 0);
        fuzzyCompare(Gallery.strikeAt(steps, false, 0.125), 0.3, 1e-9);
        compare(Gallery.strikeAt(steps, true, 1), 1);
    }

    function test_a_picture_s_scheme_is_read_by_mode_from_matugen_s_json() {
        const text = JSON.stringify({
            colors: {
                primary: {
                    dark: {
                        color: Tones.night
                    },
                    light: {
                        color: Tones.day
                    }
                }
            }
        });

        compare(Gallery.schemesOf(text), {
            dark: {
                primary: Tones.night
            },
            light: {
                primary: Tones.day
            }
        });
        compare(Gallery.schemesOf("not json"), null);
        compare(Gallery.schemesOf("{}"), null);
    }

    function test_the_dark_room_has_every_colour_at_its_neutral_and_no_chroma() {
        const room = Gallery.neutralRoom({
            primary: 0.7,
            surface: 0.2
        });

        fuzzyCompare(Gallery.oklch(room.primary).l, 0.7, 0.01);
        fuzzyCompare(Gallery.oklch(room.surface).c, 0, 1e-3);
    }

    function test_only_the_walk_repeats_while_a_key_is_held() {
        compare(["before", "after", "up", "down"].map(Gallery.repeats), [true, true, true, true]);
        compare(["step", "depth", "wake", "apply", "cancel", "picture", ""].map(Gallery.repeats), [false, false, false, false, false, false, false]);
    }

    function test_a_listing_keeps_each_floor_s_picture_where_it_is_still_listed() {
        const floors = [
            {
                name: "a",
                pictures: ["/new", "/one", "/two"]
            }
        ];

        compare(Gallery.remapped(floors, {
            a: "/two"
        }, {
            a: 1
        }, "/one"), {
            a: "/two"
        });
    }

    function test_a_listing_that_drops_a_floor_s_picture_takes_the_one_where_it_stood() {
        const floors = [
            {
                name: "a",
                pictures: ["/one", "/two"]
            }
        ];

        compare(Gallery.remapped(floors, {
            a: "/gone"
        }, {
            a: 4
        }, "/one").a, "/two");
    }

    function test_a_floor_with_no_picture_yet_opens_on_the_applied_one_or_its_first() {
        const floors = [
            {
                name: "a",
                pictures: ["/one", "/two"]
            },
            {
                name: "b",
                pictures: ["/three"]
            },
            {
                name: "c",
                pictures: []
            }
        ];

        compare(Gallery.remapped(floors, {}, {}, "/two"), {
            a: "/two",
            b: "/three",
            c: ""
        });
    }

    function test_each_scheme_is_asked_for_once_the_front_first() {
        compare(Gallery.wanting(["/c", "/a"], ["/a", "/b", "/a", "/b", ""], {}, ""), ["/a", "/b", "/c"]);
    }

    function test_a_scheme_checked_this_opening_or_being_made_is_not_asked_for_again() {
        compare(Gallery.wanting(["/c"], ["/a", "/b", "/c"], {
            "/a": true
        }, "/b"), ["/c"]);
    }

    function test_a_scheme_made_before_this_opening_is_asked_for_again() {
        compare(Gallery.wanting([], ["/a", "/b"], {}, ""), ["/a", "/b"]);
    }

    function test_a_scheme_checked_again_and_unchanged_keeps_the_schemes_as_they_were() {
        const schemes = {
            "/a": {
                dark: {
                    // design-allow(colour): a test's fixture, not a design value.
                    primary: "#112233"
                },
                light: {}
            },
            "/b": null
        };

        verify(Gallery.withScheme(schemes, "/a", {
            dark: {
                // design-allow(colour): a test's fixture, not a design value.
                primary: "#112233"
            },
            light: {}
        }) === schemes);
        verify(Gallery.withScheme(schemes, "/b", null) === schemes);
    }

    function test_a_scheme_that_changed_or_came_at_last_replaces_the_old() {
        const schemes = {
            "/a": {
                dark: {
                    // design-allow(colour): a test's fixture, not a design value.
                    primary: "#112233"
                },
                light: {}
            },
            "/b": null
        };
        const remade = {
            dark: {
                // design-allow(colour): a test's fixture, not a design value.
                primary: "#445566"
            },
            light: {}
        };

        const changed = Gallery.withScheme(schemes, "/a", remade);
        verify(changed !== schemes);
        compare(changed["/a"], remade);
        compare(Gallery.withScheme(schemes, "/b", remade)["/b"], remade);
        compare(Gallery.withScheme(schemes, "/c", null)["/c"], null);
        verify("/c" in Gallery.withScheme(schemes, "/c", null));
    }

    function test_the_schemes_go_front_then_neighbours_then_the_floor() {
        compare(Gallery.schemeOrder(["/0", "/1", "/2", "/3", "/4", "/5"], 2), ["/2", "/3", "/1", "/4", "/0", "/5"]);
    }

    function test_an_awake_lock_in_front_goes_to_the_picture_by_its_own_move() {
        compare(Gallery.viewMove("lock", "picture", true, true), "awakeToPicture");
        const tracks = Moves.tracksOf("awakeToPicture", false);
        for (const number of ["wake", "dim", "reveal", "lift", "clock"])
            verify(tracks.some(each => each.p === number && each.to === 0), number);
        const lift = tracks.find(each => each.p === "lift");
        compare(lift.cue, ["short"]);
        compare(Moves.endsIn("awakeToPicture"), "picture");
    }

    function test_the_pictures_either_side_ease_back_under_the_desktop_by_one_push() {
        compare(Moves.tracksOf("sideToDesktop", false).filter(each => each.p === "push").length, 1);
    }

    function test_reduced_the_side_moves_fade_the_clock_where_it_stands() {
        const toLock = Moves.tracksOf("sideToLock", true).filter(each => each.p === "clock");
        compare(toLock.map(each => each.cue[0]), ["short"]);
        const toDesktop = Moves.tracksOf("sideToDesktop", true).filter(each => each.p === "dock");
        compare(toDesktop.map(each => each.cue[0]), ["short"]);
    }

    function test_a_frame_s_roles_come_from_its_colours_through_the_tokens_sources() {
        compare(Gallery.rolesOf({
            tertiary: Tones.amber,
            surface: Tones.ink
        }, {
            cold: "tertiary",
            surface: "surface",
            primary: "primary"
        }), {
            cold: Tones.amber,
            surface: Tones.ink
        });
    }

    function test_oklch_goes_there_and_back() {
        for (const hex of [Tones.night, Tones.soot, Tones.white, Tones.black, Tones.ember])
            compare(Gallery.hexOf(Gallery.oklch(hex)), hex);
    }

    function test_the_dark_room_is_the_same_neutral_for_every_picture() {
        const neutral = {
            primary: 0.7
        };
        const warm = Gallery.roomOf({
            primary: Tones.peach
        }, neutral, 0).primary;
        const cold = Gallery.roomOf({
            primary: Tones.sky
        }, neutral, 0).primary;

        compare(warm, cold);
        fuzzyCompare(Gallery.oklch(warm).c, 0, 1e-3);
    }

    function test_the_lit_room_is_the_picture_s_own_colours() {
        compare(Gallery.roomOf({
            primary: Tones.peach
        }, {
            primary: 0.7
        }, 1), {
            primary: Tones.peach
        });
    }

    function test_half_lit_the_room_keeps_the_picture_s_hue() {
        const lit = Gallery.oklch(Tones.ember);
        const half = Gallery.oklch(Gallery.roomOf({
            primary: Tones.ember
        }, {
            primary: 0.5
        }, 0.5).primary);

        fuzzyCompare(half.h, lit.h, 0.05);
        fuzzyCompare(half.c, lit.c / 2, 0.01);
    }

    function test_the_tokens_neutral_is_read_through_the_sources() {
        const neutral = Gallery.neutralOf({
            cold: "tertiary"
        }, {
            cold: Tones.white
        });

        fuzzyCompare(neutral.tertiary, 1, 1e-6);
    }

    function test_an_unlit_tube_is_its_tone_s_deep_glass_and_a_lit_one_its_core() {
        const tone = Tones.slate;
        const off = Gallery.oklch(Gallery.tube(tone, 0, false, false, Tones.black));
        const lit = Gallery.tube(tone, 1, false, false, Tones.black);

        fuzzyCompare(off.l, Gallery.oklch(tone).l * 0.6, 0.01);
        compare(lit, Gallery.halfWhite(tone));
    }

    function test_by_day_a_tube_is_an_outline_and_its_tone_lit() {
        compare(Gallery.tube(Tones.ember, 0, true, false, Tones.sand), Tones.sand);
        compare(Gallery.tube(Tones.ember, 1, true, false, Tones.sand), Tones.ember);
    }

    function test_the_light_goes_from_the_ink_s_grey_to_the_lamp_s_colour() {
        const grey = Gallery.oklch(Gallery.lightOf(Tones.ember, Tones.paper, 0));

        fuzzyCompare(grey.c, 0, 1e-3);
        compare(Gallery.lightOf(Tones.ember, Tones.paper, 1), Tones.ember);
    }

    function test_the_dark_room_keeps_a_faint_grey_over_the_lamp_in_front_alone() {
        fuzzyCompare(Gallery.lightStrength(0, 1, 0.06, 0.28, 1), 0.06, 1e-9);
        compare(Gallery.lightStrength(0, 0, 0.06, 0.28, 1), 0);
        fuzzyCompare(Gallery.lightStrength(1, 1, 0.06, 0.28, 1), 0.28, 1e-9);
        compare(Gallery.lightStrength(1, 1, 0.06, 0.28, 0), 0);
    }
}
