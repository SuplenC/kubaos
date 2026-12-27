import QtQuick
import QtTest
import KubaOS.Components as K

// An icon tile with a photo: the symbol shows until the photo has loaded, and the photo's
// rounded mask is there from the start, so the photo draws in the same frame it loads. An app that
// names no symbol shows its initial in the symbol's place.
TestCase {
    id: suite

    name: "IconTile"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 200
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 200

    // A picture for each test: Qt keeps one loaded, and a second load of it is ready at once.
    readonly property url photo: Qt.resolvedUrl("../../branding/png/kubaos-icon-1024.png")
    readonly property url other: Qt.resolvedUrl("../../branding/png/kubaos-horizontal.png")

    K.IconTile {
        id: tile

        size: "Sm"
    }

    K.IconTile {
        id: app

        icon: ""
        name: "Blender"
    }

    // Icons in the mockup's drawings, by what each is: a plate in a wide margin, a disc, a bar.
    function drawn(name: string): url {
        return Qt.resolvedUrl(`../../design/mockups/src/assets/icon-tile/${name}.svg`);
    }

    function cleanup() {
        tile.photo = "";
        app.name = "Blender";
        app.icon = "";
        app.source = "";
        app.dpr = 1;
    }

    // Regression: #252.
    function test_a_photo_s_mask_is_there_before_the_photo_has_loaded() {
        tile.photo = suite.photo;
        const cover = findChild(tile, "cover");

        verify(cover.status !== Image.Ready, "still loading, as it loads asynchronously");
        verify(findChild(tile, "corners").layer.enabled);
        tryCompare(cover, "status", Image.Ready);
    }

    function test_the_symbol_shows_until_the_photo_has_loaded() {
        tile.photo = suite.other;

        verify(!tile.pictured);
        tryVerify(() => tile.pictured, 5000, "the photo takes the tile once it has loaded");
    }

    function test_an_app_with_no_symbol_shows_the_first_letter_of_its_name_upper_cased() {
        app.name = "  k9s";

        compare(app.letter, "K");
        compare(app.probe.variant, "Md initials");
    }

    // The names and initials kubaos-ui's tests check too, a line each: the name, a tab, the
    // initial.
    function initials(): var {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("../../crates/kubaos-ui/src/component/icon_tile/initials.tsv"), false);
        request.send();
        return request.responseText.split("\n").filter(line => line !== "" && !line.startsWith("#")).map(line => line.split("\t"));
    }

    function test_an_initial_is_one_character_in_whatever_script_the_name_is_in() {
        const cases = suite.initials();

        verify(cases.length > 10, "the shared table was read");
        for (const [name, initial] of cases) {
            app.name = name;

            compare(app.letter, initial, JSON.stringify(name));
        }
    }

    function test_an_empty_name_still_shows_initials_with_no_letter() {
        app.name = "  ";

        compare(app.letter, "");
        compare(app.probe.variant, "Md initials");
        tryVerify(() => findChild(app, "initial") === null, 1000, "no letter is made");
    }

    function test_a_symbol_takes_the_initial_s_place() {
        app.icon = "terminal";

        compare(app.letter, "");
        compare(app.probe.variant, "Md");
    }

    function test_the_initial_shows_until_the_app_s_icon_has_loaded() {
        app.source = suite.photo;

        verify(!app.pictured);
        verify(findChild(app, "initial") !== null, "the initial holds the place while it loads");
        tryVerify(() => app.pictured, 5000, "the icon takes the tile once it has loaded");
        tryVerify(() => findChild(app, "initial") === null, 1000, "and the initial is gone");
        compare(app.letter, "B", "to come back when the icon goes");
    }

    function test_a_plate_fills_the_tile_and_a_shape_sits_inside_it_whatever_its_margin() {
        for (const dpr of [1, 1.25, 1.5, 2]) {
            app.dpr = dpr;
            for (const [name, plate] of [["plate", true], ["disc", false], ["star", false], ["wide", false]]) {
                app.source = suite.drawn(name);
                tryVerify(() => app.pictured, 5000, name);
                const {x, y, width, height} = app.drawing;
                const place = findChild(app, "placed").place;
                const side = Math.round(app.side * dpr);
                const room = plate ? side : side - 2 * K.Tokens.space.s4 * dpr;

                compare(app.drawing.plate, plate, name);
                fuzzyCompare(Math.max(width, height) * place.width, room, 1e-3, `${name} at ${dpr}`);
                for (const [start, length, at] of [[x, width, place.x], [y, height, place.y]]) {
                    const before = at + start * place.width;
                    const after = side - before - Math.round(length * place.width);
                    fuzzyCompare(before, Math.round(before), 1e-3, `${name} at ${dpr} on a whole pixel`);
                    verify(before === after || Math.abs(before - after) < 1 + 1e-3, `${name} at ${dpr} centred: ${before} ${after}`);
                }
            }
        }
    }

    function test_an_icon_is_measured_once() {
        app.source = suite.drawn("disc");
        tryVerify(() => app.pictured, 5000);
        const measured = app.measured;

        app.source = suite.drawn("star");
        tryVerify(() => app.pictured, 5000);
        app.source = suite.drawn("disc");
        tryVerify(() => app.pictured, 5000);

        verify(app.measured <= measured + 1, "the disc isn't measured again");
    }

    function test_an_icon_that_can_t_be_read_keeps_the_initial() {
        // A file that is there and is no picture, so it fails.
        ignoreWarning(/Error decoding/);
        app.source = Qt.resolvedUrl("tst_icontile.qml");
        wait(200);

        verify(!app.pictured);
        verify(findChild(app, "initial") !== null);
    }

    function test_an_initial_sits_on_whole_device_pixels_inside_its_tile_at_every_scale() {
        for (const dpr of [1, 1.25, 1.5, 2]) {
            app.dpr = dpr;
            const letter = findChild(app, "initial");

            verify(letter !== null);
            verify(letter.x > 0 && letter.x + letter.width < app.width, `centred across at ${dpr}`);
            compare(letter.height, K.Tokens.type.subheading.line);
            fuzzyCompare(letter.x * dpr, Math.round(letter.x * dpr), 1e-6, `x at ${dpr}`);
            fuzzyCompare(letter.y * dpr, Math.round(letter.y * dpr), 1e-6, `y at ${dpr}`);
            fuzzyCompare(letter.width * dpr, Math.round(letter.width * dpr), 1e-6, `width at ${dpr}`);
        }
    }
}
