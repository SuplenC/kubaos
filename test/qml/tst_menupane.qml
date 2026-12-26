import QtQuick
import QtTest
import KubaOS.Components as K
import "../../config/quickshell/modules/menu/words.js" as Words

// The detail pane's mark, as Menu.qml's `paneEntry` fills the library's pane, in its row's order:
// an Item's picture once it has loaded, else its Extension's symbol; a desktop app gets the lg tile
// with its initial instead, its row's tile at the pane's size, while its picture loads too.
TestCase {
    id: suite

    name: "MenuPane"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 600

    // A picture as a desktop entry names one, by its path; the stand-in `iconPath` finds no theme
    // icon, so a theme name is an app with no picture.
    readonly property string picture: Qt.resolvedUrl("../../branding/png/kubaos-icon-256.png").toString().replace("file://", "")

    K.ListDetailContent {
        id: pane

        width: suite.width
        height: suite.height
    }

    // A pane too short for its Actions.
    K.ListDetailContent {
        id: short

        // design-allow(size): a test's fixture, not a design value.
        y: 600
        width: suite.width
        // design-allow(size): a test's fixture, not a design value.
        height: 320
    }

    // The Action lines drawn under `item`.
    function actionLines(item: Item): var {
        let found = [];
        for (const child of item.children) {
            if (child.objectName === "paneAction")
                found.push(child);
            found = found.concat(suite.actionLines(child));
        }
        return found;
    }

    function entry(icon: string, extension: string, title: string): var {
        return {
            key: title,
            title: title,
            subtitle: "",
            unavailable: "",
            kind: Words.kindLabel(extension),
            picture: Words.iconSource(icon, () => ""),
            icon: Words.tileGlyph(extension),
            actions: [],
            hints: ""
        };
    }

    function cleanup() {
        pane.entry = null;
        short.entry = null;
    }

    function test_actions_past_the_room_over_the_keys_are_left_out_whole() {
        const many = suite.entry("", "apps", "Files");
        many.actions = Array.from({
                length: 12
            }, (_, n) => ({
                    title: `Action ${n + 1}`,
                    group: n < 3 ? "" : n < 7 ? "kubaos" : "web",
                    keys: []
                }));
        many.hints = "↵ Open";
        short.entry = many;
        waitForRendering(short);

        const lines = suite.actionLines(short);
        const shown = lines.filter(line => line.visible);
        const keysTop = short.height - K.Tokens.size.keycap;
        verify(shown.length > 0 && shown.length < lines.length, `${shown.length} of ${lines.length} shown`);
        for (const line of shown)
            verify(line.mapToItem(short, 0, line.height).y <= keysTop - K.Tokens.space.s16, `Action ${lines.indexOf(line) + 1} ends over the keys`);
        compare(lines.findIndex(line => !line.visible), shown.length, "only the ones after the last that fits go");
    }

    function test_a_desktop_app_with_no_picture_shows_its_initial_on_the_lg_tile() {
        pane.entry = suite.entry("krita", "apps", "Krita");
        const tile = findChild(pane, "initialTile");

        verify(tile !== null);
        compare(tile.size, "Lg");
        compare(tile.letter, "K");
        compare(tile.width, K.Tokens.size.control_lg);
        verify(!findChild(pane, "symbol").visible, "no bolt, no desktop symbol");
    }

    function test_an_item_with_no_icon_shows_its_extension_s_symbol() {
        pane.entry = suite.entry("", "calculator", "2 + 2");

        compare(findChild(pane, "symbol").name, "calculate");
        compare(findChild(pane, "initialTile"), null);
    }

    function test_the_initial_holds_the_place_until_the_app_s_picture_has_loaded() {
        pane.entry = suite.entry(suite.picture, "apps", "KubaOS");

        verify(findChild(pane, "initialTile") !== null, "the initial while the picture loads");
        tryVerify(() => findChild(pane, "initialTile") === null, 5000, "the picture takes its place once it has loaded");
        verify(!findChild(pane, "symbol").visible);
    }
}
