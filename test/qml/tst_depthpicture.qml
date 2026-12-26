import QtQuick
import QtTest
import KubaOS.Components as K

// A depth picture: how far its picture and its city are pushed in, that a picture with no cut-out,
// one with its depth turned off and reduce motion each leave the city on its sky, and that a
// picture decoded again at a new size stays in, one already decoded elsewhere too, while a new
// picture is not in until it arrives.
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
    readonly property url other: Qt.resolvedUrl("../../branding/png/kubaos-horizontal.png")

    K.DepthPicture {
        id: wallpaper

        anchors.fill: parent
        picture: suite.photo
        cutout: suite.photo
        plate: suite.photo
    }

    // Sized by hand, so a test can make it decode its pictures again.
    K.DepthPicture {
        id: sized

        // design-allow(size): a test's fixture, not a design value.
        width: 64
        // design-allow(size): a test's fixture, not a design value.
        height: 64
        picture: suite.photo
        cutout: suite.photo
    }

    // A picture of its own beside another, both decoded at the same size, so swapping it to the
    // other's picture finds that one already in.
    Component {
        id: pairMaker

        Item {
            property alias one: one
            property alias twin: twin

            K.DepthPicture {
                id: one

                // design-allow(size): a test's fixture, not a design value.
                width: 64
                // design-allow(size): a test's fixture, not a design value.
                height: 64
                picture: suite.photo
            }

            K.DepthPicture {
                id: twin

                // design-allow(size): a test's fixture, not a design value.
                width: 64
                // design-allow(size): a test's fixture, not a design value.
                height: 64
                picture: suite.other
            }
        }
    }

    SignalSpy {
        id: pairReadiness

        signalName: "readyChanged"
    }

    SignalSpy {
        id: readiness

        target: sized
        signalName: "readyChanged"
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

    function test_decoded_again_at_a_new_size_it_stays_in() {
        tryVerify(() => sized.ready);
        tryVerify(() => sized.front.visible);
        readiness.clear();

        sized.width = 96;

        compare(readiness.count, 0);
        verify(sized.front.visible);
        wait(50);
        verify(sized.ready);
        compare(readiness.count, 0);
    }

    function test_a_new_picture_is_in_once_it_arrives() {
        tryVerify(() => sized.ready);

        sized.picture = Qt.resolvedUrl("../../branding/png/kubaos-icon-256.png");

        verify(!sized.ready);
        tryVerify(() => sized.ready);
        sized.picture = suite.photo;
        tryVerify(() => sized.ready);
    }

    function test_swapped_for_a_picture_already_in_it_stays_in_when_decoded_again() {
        const pair = createTemporaryObject(pairMaker, suite);
        tryVerify(() => pair.one.ready && pair.twin.ready);
        wait(50);

        pair.one.picture = suite.other;
        verify(pair.one.ready);
        wait(50);
        pairReadiness.target = pair.one;
        pairReadiness.clear();
        // design-allow(size): a test's fixture, not a design value.
        pair.one.width = 80;
        wait(200);

        verify(pair.one.ready);
        compare(pairReadiness.count, 0, "it said it was out while decoded again");
    }
}
