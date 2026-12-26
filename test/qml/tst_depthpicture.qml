import QtQuick
import QtTest
import KubaOS.Components as K

// A depth picture: how far its picture and its city are pushed in, and that a picture with no
// cut-out, one with its depth turned off and reduce motion each leave the city on its sky.
TestCase {
    id: suite

    name: "DepthPicture"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 200
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 200

    readonly property url photo: Qt.resolvedUrl("../../branding/png/kubaos-icon-128.png")

    K.DepthPicture {
        id: wallpaper

        anchors.fill: parent
        picture: suite.photo
        cutout: suite.photo
        plate: suite.photo
    }

    function init() {
        K.Motion.reduced = false;
        wallpaper.push = 0;
        wallpaper.cutout = suite.photo;
        wallpaper.depth = true;
        tryCompare(wallpaper, "standing", 1);
    }

    function cleanupTestCase() {
        K.Motion.reduced = false;
    }

    function test_the_city_is_pushed_in_further_than_its_sky() {
        compare(wallpaper.pushed, 1);
        compare(wallpaper.neared, 1);

        wallpaper.push = 1;

        fuzzyCompare(wallpaper.pushed, K.Tokens.scale.push, 1e-6);
        fuzzyCompare(wallpaper.neared, K.Tokens.scale.near, 1e-6);
    }

    function test_turned_off_the_city_settles_onto_its_sky() {
        wallpaper.push = 1;

        wallpaper.depth = false;

        verify(wallpaper.standing > 0, "it moves rather than snaps");
        tryCompare(wallpaper, "standing", 0);
        fuzzyCompare(wallpaper.neared, wallpaper.pushed, 1e-6);
        compare(wallpaper.probe.variant, "off");
    }

    function test_a_picture_with_no_cut_out_is_flat() {
        wallpaper.cutout = "";
        wallpaper.push = 1;

        compare(wallpaper.probe.variant, "flat");
        tryCompare(wallpaper, "standing", 0);
        fuzzyCompare(wallpaper.pushed, K.Tokens.scale.push, 1e-6);
    }

    function test_reduce_motion_holds_it_at_1_to_1_and_swaps_depth_at_once() {
        K.Motion.reduced = true;
        wallpaper.push = 1;

        compare(wallpaper.pushed, 1);
        compare(wallpaper.neared, 1);

        wallpaper.depth = false;
        compare(wallpaper.standing, 0);
    }

    function test_slid_past_the_city_catches_up_with_its_sky() {
        wallpaper.slidePast(1);

        tryVerify(() => wallpaper.cityLead > 0, 1000, "it starts ahead");
        tryCompare(wallpaper, "cityLead", 0);

        K.Motion.reduced = true;
        wallpaper.slidePast(-1);
        compare(wallpaper.cityLead, 0);
    }
}
