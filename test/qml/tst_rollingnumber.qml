import QtQuick
import QtTest
import KubaOS.Components as K

// A rolling number's slots are whole device pixels wide and its box as wide as its widest value;
// only the figures that change roll, the way the count went, and its width eases with them.
TestCase {
    id: suite

    name: "RollingNumber"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    // design-allow(size): a test's fixture, not a design value.
    height: 200
    visible: true

    K.RollingNumber {
        id: count

        value: 9
        widest: "000"
    }

    K.RollingNumber {
        id: clock

        value: 3659
        widest: "0:00:00"
        format: seconds => `${Math.floor(seconds / 3600)}:00:${String(seconds % 60).padStart(2, "0")}`
    }

    K.RollingNumber {
        id: kanji

        value: 9
        figures: "一二三四五六七八九十"
        format: value => kanji.figures[value - 1]
    }

    function init() {
        K.Motion.reduced = false;
        count.value = 9;
        wait(K.Tokens.duration.short * 2);
    }

    function cleanup() {
        K.Motion.reduced = false;
    }

    function test_each_slot_is_a_whole_device_pixel_wide() {
        const dpr = count.dpr;

        fuzzyCompare(count.slot * dpr, Math.round(count.slot * dpr), 1e-6);
        compare(count.width, count.slot * 3);
    }

    function test_its_box_holds_still_as_the_count_grows_a_figure() {
        const before = count.width;

        count.value = 10;

        compare(count.width, before);
        compare(count.shown, "10");
    }

    function test_going_down_rolls_the_other_way() {
        count.value = 10;
        count.value = 8;

        compare(count.way, -1);
    }

    function test_a_value_past_its_widest_widens_it() {
        count.value = 1000;

        tryCompare(count, "width", count.slot * 4);
    }

    function test_its_box_eases_its_width_as_it_grows_past_its_widest() {
        count.value = 1000;
        wait(K.Tokens.duration.short / 2);

        verify(count.width > count.slot * 3);
        verify(count.width < count.slot * 4);
        fuzzyCompare(count.width * count.dpr, Math.round(count.width * count.dpr), 1e-6);
    }

    function test_reduced_motion_widens_it_at_once() {
        K.Motion.reduced = true;

        count.value = 1000;

        compare(count.width, count.slot * 4);
    }

    function test_a_clock_s_colons_take_their_own_room() {
        compare(clock.shown, "1:00:59");
        verify(clock.width < clock.slot * 7);

        clock.value = 3600;

        compare(clock.shown, "1:00:00");
    }

    function test_a_kanji_numeral_rolls_as_one_figure() {
        kanji.value = 10;

        compare(kanji.shown, "十");
        compare(kanji.width, kanji.slot);
    }
}
