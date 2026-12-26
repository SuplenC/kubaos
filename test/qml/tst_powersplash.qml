import QtQuick
import QtTest
import qs.services
import qs.modules.powermenu

// The power menu's sign: the splash's own pictures where the boot theme is installed, drawn at
// their own size; where it isn't, the dark with no sign, and no picture asked for that isn't there
// (the runner fails on the warning a missing one gives).
TestCase {
    id: suite

    name: "PowerSplash"
    when: windowShown
    width: Stills.screen.width
    height: Stills.screen.height
    visible: true

    // Every number at its end: the black, and the whole sign lit.
    readonly property var lit: ({
            splash: 1,
            black: 1,
            sign: 1,
            glass: 1,
            ku: 1,
            ba: 1,
            dakuten: 1,
            kuba: 1,
            os: 1
        })

    Component {
        id: splashOf

        PowerSplash {
            anchors.fill: parent
            numbers: suite.lit
        }
    }

    function test_with_no_theme_installed_the_dark_has_no_sign() {
        const splash = createTemporaryObject(splashOf, suite, {
            folder: "/nonexistent/plymouth/themes/kubaos"
        });
        wait(100);

        verify(!splash.present);
        compare(splash.signWidth, 0, "no sign drawn");
    }

    function test_with_the_theme_the_sign_is_its_pictures_own_size() {
        const splash = createTemporaryObject(splashOf, suite, {
            folder: Qt.resolvedUrl("../../system/files/plymouth/kubaos").toString().replace("file://", "")
        });

        tryVerify(() => splash.present, 2000, "the theme's sign found");
        // The splash draws its 1x sign 912 device pixels wide.
        tryCompare(splash, "signWidth", 912 / splash.dpr);
    }
}
