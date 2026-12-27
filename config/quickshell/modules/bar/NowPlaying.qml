import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services

// Now playing at the end of the bar's left, fed from `Players` (`PlayingView`), there while a
// player is. Its icon opens the players menu `space.s12` under its circle, on a popover over the
// frame's window, a modal panel (`playersmenu`) as the tray's menu is: every player with its icon,
// the active one checked, then "Show <app>", which brings the app's window forward.
PlayingView {
    id: root

    required property QsWindow window
    // The bar's screen: the players menu opens on that screen's bar alone.
    required property ShellScreen screen
    // `Players`' active MprisPlayer, untyped so the screenshots' stand-in players can take its
    // place.
    readonly property var player: Players.active
    readonly property var players: Players.players
    // Where the menu hangs from, in the window's coordinates.
    property real anchorY: 0

    function openMenu(): void {
        if (!root.window)
            return;
        if (root.menuOpen)
            Panels.close();
        else
            Panels.open("playersmenu");
    }

    // Hangs the menu under the icon, however the panel was opened.
    function place(): void {
        if (!root.window)
            return;
        const at = root.icon.mapToItem(root.window.contentItem, 0, (root.icon.height + K.Tokens.size.chip) / 2 + K.Tokens.space.s12);
        popover.x = Math.max(K.Tokens.space.s8, Math.min(at.x, root.window.width - K.Tokens.size.menu - K.Tokens.space.s8));
        root.anchorY = at.y;
        menu.currentIndex = root.players.indexOf(root.player);
        menu.forceActiveFocus();
    }

    wanted: root.player !== null
    app: root.player ? Players.name(root.player) : ""
    picture: {
        const icon = root.player ? Players.icon(root.player) : "";
        return icon === "" ? "" : Quickshell.iconPath(icon, true);
    }
    title: root.player?.trackTitle ?? ""
    artist: root.player?.trackArtist ?? ""
    playing: root.player?.isPlaying ?? false
    menuOpen: Panels.current === "playersmenu" && Panels.screen === root.screen
    onMenuOpenChanged: {
        if (root.menuOpen)
            root.place();
    }
    // The last player gone takes its menu, and the keyboard the menu held, with it.
    onWantedChanged: {
        if (!root.wanted && root.menuOpen)
            Panels.close();
    }
    onIconPressed: root.openMenu()
    onPlayPressed: Players.togglePlaying(root.player)
    onPreviousPressed: Players.previous(root.player)
    onNextPressed: Players.next(root.player)

    K.Popover {
        id: popover

        parent: root.window ? root.window.contentItem : root
        floating: true
        overDesktop: true
        menu: true
        fixedWidth: K.Tokens.size.menu
        y: Math.max(K.Tokens.space.s8, Math.min(root.anchorY, parent.height - height - K.Tokens.space.s8))
        shown: root.menuOpen

        K.Menu {
            id: menu

            // An icon the theme has no picture for takes the initial, as one with no icon does.
            entries: [...root.players.map(player => {
                    const icon = Players.icon(player);
                    const picture = icon === "" ? "" : Quickshell.iconPath(icon, true);
                    return picture === "" ? {
                        text: Players.name(player),
                        initial: true,
                        checkable: true,
                        checked: player === root.player
                    } : {
                        text: Players.name(player),
                        picture: picture,
                        checkable: true,
                        checked: player === root.player
                    };
                }),
                {
                    separator: true
                },
                {
                    text: qsTr("Show %1").arg(root.app),
                    icon: "app_window"
                }
            ]
            maxHeight: (root.window?.height ?? Infinity) - root.anchorY - K.Tokens.space.s8 - K.Tokens.space.s4 * 2
            onActivated: index => {
                if (index < root.players.length)
                    Players.pick(root.players[index]);
                else
                    Players.show(root.player);
                Panels.close();
            }
            onDismissed: Panels.close()
        }
    }
}
