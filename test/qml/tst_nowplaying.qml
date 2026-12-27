import QtQuick
import QtTest
import Quickshell
import KubaOS.Components as K
import qs.services
import "../../config/quickshell/modules/bar" as Bar

// Now playing on the bar, over the stand-in players and panels: its song's words hold still while
// paused, folded away or out of sight; the players menu opens on its own screen's bar alone and
// shuts as the last player goes; a player whose icon the theme can't draw takes its initial there.
TestCase {
    id: suite

    name: "NowPlaying"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 600
    // design-allow(size): a test's fixture, not a design value.
    height: 200
    visible: true

    readonly property ShellScreen first: ShellScreen {
        name: "DP-1"
    }
    readonly property ShellScreen second: ShellScreen {
        name: "DP-2"
    }

    Component {
        id: viewOf

        Bar.PlayingView {
            title: "Into the Light, the long version with every verse"
            artist: "BerryDeep"
            playing: true
        }
    }

    Component {
        id: windowOf

        QsWindow {
            // design-allow(size): a test's fixture, not a design value.
            implicitWidth: 600
            // design-allow(size): a test's fixture, not a design value.
            implicitHeight: 400
        }
    }

    Component {
        id: nowPlayingOf

        Bar.NowPlaying {}
    }

    Component {
        id: playerOf

        QtObject {
            property string identity
            property string desktopEntry
            property string entryName
            property string icon
            property string dbusName
            property bool isPlaying
            property string trackTitle: "Into the Light"
            property string trackArtist: "BerryDeep"
        }
    }

    property var kept: null

    function init() {
        suite.kept = {
            players: Players.players,
            active: Players.active
        };
        Panels.current = "";
        Panels.screen = null;
    }

    function cleanup() {
        Players.players = suite.kept.players;
        Players.active = suite.kept.active;
        Panels.current = "";
        Panels.screen = null;
    }

    // The first item under `item` that has `name`.
    function find(item, name) {
        for (let i = 0; i < item.children.length; i++) {
            const kid = item.children[i];
            if (kid[name] !== undefined)
                return kid;
            const deeper = suite.find(kid, name);
            if (deeper)
                return deeper;
        }
        return null;
    }

    function nowPlaying() {
        const window = createTemporaryObject(windowOf, suite);
        return createTemporaryObject(nowPlayingOf, window.contentItem, {
            window: window,
            screen: suite.first
        });
    }

    function test_the_words_hold_still_while_paused_folded_or_unseen() {
        const view = createTemporaryObject(viewOf, suite);
        const words = suite.find(view, "parts");
        verify(words !== null);
        verify(!words.held);

        view.playing = false;
        verify(words.held);
        view.playing = true;
        view.folded = true;
        verify(words.held);
        view.folded = false;
        view.unseen = true;
        verify(words.held);
        view.unseen = false;
        verify(!words.held);
    }

    // Words too long for their room scroll; folded in a narrow bar, their room goes and so does the
    // scroll, rather than running on unseen.
    function test_the_words_stop_scrolling_as_they_fold() {
        const view = createTemporaryObject(viewOf, suite);
        const words = suite.find(view, "parts");
        verify(words.runs);
        tryVerify(() => words.along > 0, 5000);

        view.compact = true;
        tryVerify(() => !words.visible, 2000);
        // Past the hold a pass begins with, so a pass begun again would have moved them.
        const at = words.along;
        wait(K.Tokens.duration.marquee_hold + 1000);
        compare(words.along, at);
    }

    function test_the_players_menu_opens_on_its_own_screen_alone() {
        const bar = suite.nowPlaying();
        Panels.current = "playersmenu";

        Panels.screen = suite.second;
        verify(!bar.menuOpen);
        Panels.screen = suite.first;
        verify(bar.menuOpen);
    }

    function test_the_last_player_going_shuts_its_menu() {
        const bar = suite.nowPlaying();
        Panels.current = "playersmenu";
        Panels.screen = suite.first;
        verify(bar.menuOpen);
        const closes = Panels.closes;

        Players.players = [];
        Players.active = null;

        compare(Panels.closes, closes + 1);
    }

    function test_a_player_whose_icon_the_theme_cant_draw_takes_its_initial() {
        const picture = Qt.resolvedUrl("../../design/mockups/src/assets/apps/spotify.svg").toString();
        const drawn = createTemporaryObject(playerOf, suite, {
            identity: "Spotify",
            entryName: "Spotify",
            icon: picture.replace("file://", "")
        });
        const missing = createTemporaryObject(playerOf, suite, {
            identity: "Strawberry",
            entryName: "Strawberry",
            icon: "strawberry"
        });
        Players.players = [drawn, missing];
        Players.active = drawn;
        const bar = suite.nowPlaying();
        const menu = suite.find(bar.window.contentItem, "entries");
        verify(menu !== null);

        compare(menu.entries[0].picture, picture);
        verify(!menu.entries[0].initial);
        compare(menu.entries[1].text, "Strawberry");
        verify(menu.entries[1].initial);
        verify(menu.entries[1].picture === undefined);
    }
}
