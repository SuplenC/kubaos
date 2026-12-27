import QtQuick
import QtTest
import KubaOS.Components as K
import "../../config/quickshell/modules/bar/fit.js" as Fit

// How the bar narrows: what `fit` gives up as the room between the clock and the screen's ends
// shrinks, with every item showing, in the one order there is.
TestCase {
    id: suite

    name: "BarFit"

    function bar(width, more) {
        const item = (wide, quiet, recording) => ({
                width: wide,
                lone: wide === 24,
                quiet,
                recording
            });
        return Object.assign({
            left: width / 2 - 8,
            right: width / 2 - 8,
            clear: 40,
            titleLeast: 96,
            gap: K.Tokens.space.s8,
            rule: (after, before) => 25 - (after ? 4 : 0) - (before ? 4 : 0),
            start: 180,
            reach: name => 0,
            startRule: before => before ? 21 : 25,
            doing: [item(24, true, false), item(60, false, true), item(24, true, false), item(18, true, false)],
            apps: [item(24, true, false), item(80, true, false)],
            more: 24,
            monitor: {
                numbers: 163,
                rings: 32
            },
            bell: 24,
            playing: null,
            titleWidth: 0,
            songRoom: 160,
            mute: {
                both: 64,
                mic: 36
            },
            status: shed => item([112, 88, 64, 40, 24][shed], false, false),
            clock: (seal, date, weather, recording) => ({
                    before: 20 + (seal ? 28 : 0) + (date === "full" ? 80 : date === "day" ? 50 : 0) + (recording ? 24 : 0),
                    after: 20 + (weather ? 50 : 0) + (recording ? 8 : 0)
                })
        }, more);
    }

    // What `shown` has given up, by name.
    function changes(shown) {
        return [shown.quiet ? "quiet" : "", shown.name ? "" : "name", shown.title ? "" : "title", shown.rings ? "rings" : "", shown.weather ? "" : "weather", shown.date === "full" ? "" : "day", shown.date === "none" ? "date" : "", shown.merged ? "merged" : "", shown.shed >= 1 ? "shed1" : "", shown.shed >= 2 ? "shed2" : "", shown.shed >= 3 ? "shed3" : "", shown.shed >= 4 ? "shed4" : "", shown.micOnly ? "mic" : "", shown.seal ? "" : "seal"].filter(Boolean);
    }

    function test_a_wide_bar_gives_nothing_up() {
        const shown = Fit.fit(suite.bar(3840));

        compare(suite.changes(shown), []);
        verify(shown.fits);
    }

    // The title is no step: it shows wherever it has its least room, so also where the clock has just
    // given some up.
    function test_narrowing_never_brings_a_part_back() {
        let before = [];
        for (let width = 3840; width >= 500; width -= 4) {
            const now = suite.changes(Fit.fit(suite.bar(width))).filter(part => part !== "title");
            for (const gone of before)
                verify(now.includes(gone), `${gone} is back at ${width}`);
            before = now;
        }
    }

    // A side's part goes only once every part before it that could free that side has gone.
    function test_each_side_gives_its_parts_up_in_order() {
        const left = ["quiet", "name", "weather", "day", "date", "merged"];
        const right = ["quiet", "rings", "weather", "day", "date", "shed1", "shed2", "shed3", "shed4", "mic"];
        for (let width = 3840; width >= 500; width -= 4) {
            const gone = suite.changes(Fit.fit(suite.bar(width)));
            for (const [side, last] of [[left, "merged"], [right, "rings"], [right, "shed1"], [right, "mic"]]) {
                if (gone.includes(last))
                    verify(side.slice(0, side.indexOf(last)).every(part => gone.includes(part)), `at ${width}: ${gone}`);
            }
        }
    }

    function test_both_sides_stay_clear_of_the_clock_until_there_is_nothing_left_to_give() {
        for (let width = 3840; width >= 500; width -= 4) {
            const shown = Fit.fit(suite.bar(width));
            verify(shown.fits || !shown.seal, `at ${width}: ${suite.changes(shown)}`);
        }
    }

    function test_a_side_that_is_short_takes_nothing_from_the_other() {
        const shown = Fit.fit(suite.bar(1400, {
            doing: [],
            apps: [],
            start: 600
        }));

        compare(shown.rings, false);
        compare(shown.shed, 0);
    }

    // The `+`s and a group's name the pointer opens on the workspaces keep the clock's clear space
    // too: where the left fits only at rest, it gives way as if they showed.
    function test_the_workspaces_under_the_pointer_keep_the_clocks_clear_space() {
        const heavy = {
            doing: [],
            apps: [],
            start: 600
        };
        const given = width => suite.changes(Fit.fit(suite.bar(width, heavy))).filter(part => part !== "title");
        let width = 3840;
        while (given(width - 2).length === 0)
            width -= 2;

        compare(given(width), []);
        const reaching = Object.assign({
            reach: name => (name ? K.Tokens.space.s48 : 0) + K.Tokens.size.ws_cell
        }, heavy);
        compare(Fit.fit(suite.bar(width, reaching)).name, false);
        verify(Fit.fit(suite.bar(width + 2 * (K.Tokens.space.s48 + K.Tokens.size.ws_cell), reaching)).name);
    }

    function test_the_title_goes_under_its_least_room_and_not_before() {
        const room = width => {
            const bar = suite.bar(width, {
                doing: [],
                apps: []
            });
            return bar.left - bar.clock(true, "full", true, false).before - bar.clear - bar.start - bar.startRule(false);
        };
        let width = 1600;
        while (room(width) >= 96)
            width -= 2;

        verify(Fit.fit(suite.bar(width + 2, {
            doing: [],
            apps: []
        })).title);
        verify(!Fit.fit(suite.bar(width, {
            doing: [],
            apps: []
        })).title);
    }

    // Now playing, at the end of the left: its words fold before the title is squeezed, and it goes
    // once recording has joined the clock.
    function playingBar(width, title) {
        return suite.bar(width, {
            playing: {
                wide: 300,
                folded: 128
            },
            titleWidth: title
        });
    }

    function test_now_playing_folds_for_the_title_then_goes() {
        let folded = 0;
        let gone = 0;
        for (let width = 3840; width >= 500; width -= 4) {
            const shown = Fit.fit(suite.playingBar(width, 400));
            if (shown.playing === "folded" && folded === 0)
                folded = width;
            if (shown.playing === "none" && gone === 0) {
                gone = width;
                verify(shown.merged, `now playing went before recording joined the clock at ${width}`);
            }
        }
        verify(folded > gone && gone > 0, `folded at ${folded}, gone at ${gone}`);
    }

    // The title's room as the bar lays it out is the one the fit counted, in each layout: the span
    // from where the row starts to the clock, less the islands' ends, taken from the bar's
    // geometry, gives the fit's title room, with the clock's clear space off it or now playing and
    // a gap either side.
    function test_the_titles_room_is_the_fits() {
        const width = 1920;
        const gap = K.Tokens.size.gap;
        const pad = K.Tokens.space.s4;
        const strip = K.Tokens.size.bar_strip;
        const layouts = [{
                name: "bar",
                out: 0,
                pad: gap,
                islands: false
            }, {
                name: "floating",
                out: gap,
                pad: pad,
                islands: false
            }, {
                name: "islands",
                out: gap,
                pad: pad,
                islands: true
            }];
        for (const layout of layouts) {
            const halves = Fit.halves(width, {
                out: layout.out,
                pad: layout.pad,
                gap: gap,
                strip: strip,
                islands: layout.islands
            });
            const plain = suite.bar(width, {
                left: halves.left,
                right: halves.right,
                doing: []
            });
            const playing = suite.bar(width, {
                left: halves.left,
                right: halves.right,
                doing: [],
                playing: {
                    wide: 300,
                    folded: 128
                }
            });
            // Where the row starts: past the glass's edge and end, and in Islands the Command menu
            // button's island and the gap after it; and where it must stop before the clock.
            const rowStart = layout.out + layout.pad + (layout.islands ? strip + gap : 0);
            const ends = layout.islands ? 2 * layout.pad + gap : 0;
            const clock = plain.clock(true, "full", true, false);
            const span = width / 2 - clock.before - ends - rowStart - plain.start - plain.startRule(false);

            compare(Fit.titleRoom(plain, span, 0), Fit.measure(plain, Fit.FULL).title, layout.name);
            compare(Fit.titleRoom(playing, span, 300), Fit.measure(playing, Fit.FULL).title, layout.name);
        }
    }

    function test_now_playing_keeps_its_words_while_the_title_has_its_room() {
        const shown = Fit.fit(suite.playingBar(3840, 400));

        compare(shown.playing, "wide");
        verify(shown.title);
    }

    // With no title to make room for, the words fold only once the left runs short.
    function test_now_playing_without_a_title_folds_only_for_room() {
        let width = 3840;
        while (Fit.fit(suite.playingBar(width - 4, 0)).playing === "wide")
            width -= 4;
        const after = Fit.fit(suite.playingBar(width - 4, 0));

        verify(after.playing !== "wide");
        verify(!after.name, "now playing folded before the group's name went");
    }

    function test_the_mute_pill_keeps_the_mic_after_status_has_shed_all_it_can() {
        for (let width = 3840; width >= 500; width -= 4) {
            const shown = Fit.fit(suite.bar(width));
            if (shown.micOnly)
                compare(shown.shed, 4);
        }
    }
}
