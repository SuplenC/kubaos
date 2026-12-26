import QtQuick
import QtTest
import KubaOS.Components as K

// A sheet with reduce motion: nothing moves. It stands where it goes and fades in, glass and
// content together, and fades out before it closes. Faded by its owner (`showing`), its content
// fades as one, and a press where it lies passes through.
TestCase {
    id: suite

    name: "SheetFade"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 600

    K.Desk {
        id: desk

        anchors.fill: parent

        K.Sheet {
            id: sheet

            desk: desk
            contentWidth: K.Tokens.size.panel
            contentHeight: K.Tokens.size.panel
        }
    }

    function init() {
        K.Motion.reduced = true;
        sheet.shown = false;
        tryCompare(sheet, "active", false, K.Tokens.duration.long * 4);
    }

    function cleanup() {
        K.Motion.reduced = false;
        sheet.shown = false;
        tryCompare(sheet, "active", false, K.Tokens.duration.long * 4);
    }

    function test_with_reduce_motion_it_opens_where_it_goes_and_fades_in() {
        sheet.shown = true;

        compare(sheet.progress, 1, "in its place at once");
        compare(sheet.y, desk.barFoot + K.Tokens.size.gap);
        wait(K.Tokens.duration.short / 2);
        verify(sheet.fade > 0 && sheet.fade < 1, `part-way in: ${sheet.fade}`);
        compare(sheet.progress, 1, "it never moves");
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);
    }

    function test_with_reduce_motion_it_fades_out_then_closes() {
        sheet.shown = true;
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);

        sheet.shown = false;
        wait(K.Tokens.duration.short / 2);

        verify(sheet.fade > 0 && sheet.fade < 1, `part-way out: ${sheet.fade}`);
        compare(sheet.progress, 1, "it never moves");
        tryCompare(sheet, "active", false, K.Tokens.duration.short * 4);
        compare(sheet.fade, 1, "ready to open again");
    }

    function test_asked_for_again_while_fading_out_it_fades_back_from_where_it_is() {
        sheet.shown = true;
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);
        sheet.shown = false;
        wait(K.Tokens.duration.short / 2);
        const part = sheet.fade;

        sheet.shown = true;

        verify(sheet.fade >= part, `no blink: ${sheet.fade} after ${part}`);
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);
        verify(sheet.active);
    }

    function test_without_reduce_motion_it_settles_into_place_at_full_fade() {
        K.Motion.reduced = false;

        sheet.shown = true;
        wait(K.Tokens.duration.micro);

        verify(sheet.progress > 0 && sheet.progress < 1, `settling: ${sheet.progress}`);
        compare(sheet.fade, 1);
        verify(sheet.y < desk.barFoot + K.Tokens.size.gap, `above its place: ${sheet.y}`);
    }

    function test_by_the_bottom_edge_it_stands_in_the_screens_middle() {
        sheet.edge = "bottom";
        sheet.shown = true;
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);

        compare(sheet.x, (suite.width - sheet.width) / 2);
        compare(sheet.y + sheet.height, suite.height - K.Tokens.size.gap);

        sheet.edge = "top";
    }

    function test_content_taller_than_the_room_stops_a_gap_above_the_screens_foot() {
        sheet.contentHeight = suite.height;
        sheet.shown = true;
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);

        compare(sheet.y + sheet.height, suite.height - K.Tokens.size.gap);

        sheet.contentHeight = K.Tokens.size.panel;
    }

    function test_faded_by_its_owner_it_fades_as_one_and_lets_presses_through() {
        sheet.shown = true;
        tryCompare(sheet, "fade", 1, K.Tokens.duration.short * 4);
        verify(!sheet.moving, "open and in place, its content draws as it is");

        sheet.showing = 0.5;
        verify(sheet.moving, "faded part-way, its content is drawn as one layer");
        sheet.showing = 0;
        let swallowing = null;
        for (const kid of sheet.children) {
            if (kid instanceof MouseArea)
                swallowing = kid;
        }
        verify(swallowing !== null);
        verify(!swallowing.enabled, "a press where the faded card lies passes through");
        sheet.showing = 1;
        verify(swallowing.enabled);
    }
}
