import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.modules.overview
import "../imports/qs/modules/overview/overview.js" as Model

// The Overview on the mockup's desks, each screen as its frame draws it, held still at a pose.
//
//   qml OverviewShot.qml -- MODE OUT DESK VIEW [STEP...]
//
// DESK: three (the portrait screen, the centre one and the laptop, each with its own group, Studio
// waiting on the centre), laptop (the laptop alone, every other group waiting under its own),
// ultrawide (the ultrawide alone), portrait (the three, the portrait screen focused). VIEW: screen
// (the focused screen, fitted to the shot) or desk (every screen as they stand, fitted).
// The steps, in order:
//   fill=gap|empty|crowded|full  the desk's windows: the centre's 3 empty, one empty workspace,
//                                nine windows on the centre's 1, or ten workspaces in its group
//   name=WORDS                   Studio's name
//   learned=window,space         the drags learned
//   lit=ID                       the keyboard's selection on workspace ID
//   window=ADDRESS               the window lifted from its middle
//   space=ID                     workspace ID lifted from its middle
//   to=space:ID[:WINDOW:SIDE]    the pointer where that target is proposed; also
//                                between:BLOCK:INDEX, plus:BLOCK, refused:BLOCK, bin, edge (just
//                                inside the delete slot's reach, far from it), loose (off every
//                                place)
//   cross=edge                   the pointer on its way from where it was lifted to where it is,
//                                where that line meets the edge of the screen it leaves
//   drop                         let go
//   left=SHARE                   what waits in the slot has that share of its time left
//   pick                         what waits taken back out, carried half way back home
// What the Overview asks the desk answers as Hyprland would: a window closed leaves it, a
// workspace deleted takes its windows and moves the workspaces after it in its group down a place.
QtObject {
    id: driver

    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property bool light: driver.args[0] === "light"
    readonly property string deskName: driver.args[2] ?? "three"
    readonly property string viewName: driver.args[3] ?? "screen"
    readonly property var steps: driver.args.slice(4)
    readonly property var m: Overview.m
    // The shots' screen, as every scenario's.
    readonly property ShellScreen shot: ShellScreen {}
    property point lifted: Qt.point(0, 0)

    // The mockup's desks at the shots' scale: the centre screen is the shot.
    readonly property var screensOf: ({
            // The portrait, the centre and the laptop as Hyprland's layout places them.
            three: [driver.screen("DP-1", 0, 0, 1000, 1600, 1), driver.screen("DP-2", 1000, 300, 1600, 1000, 2), driver.screen("eDP-1", 2600, 400, 1280, 800, 0)],
            // The laptop alone, the shot's size.
            laptop: [driver.screen("eDP-1", 0, 0, 1600, 1000, 0)],
            // An ultrawide alone, holding the portrait's group, as the mockup's does.
            ultrawide: [driver.screen("DP-3", 0, 0, 2400, 1000, 1)]
        })

    // A screen as Hyprland gives it: its name, its place and size in the layout, its desk position.
    function screen(name: string, x: real, y: real, width: real, height: real, own: int): var {
        return {
            name,
            x,
            y,
            width,
            height,
            own
        };
    }

    // A window's box, in its screen's pixels.
    function box(x: real, y: real, w: real, h: real): var {
        return {
            x,
            y,
            w,
            h
        };
    }

    // Telegram floating over the centre's 2, where the mockup has it: shares of the screen.
    function chatBox(screen: var): var {
        return driver.box(Math.round(screen.width * 0.06), Math.round(screen.height * 0.45), Math.round(screen.width * 0.32), Math.round(screen.height * 0.4));
    }

    function area(screen: var): var {
        return {
            x: driver.m.windowGap,
            y: driver.m.windowGap,
            w: screen.width - 2 * driver.m.windowGap,
            h: screen.height - driver.m.bar - 2 * driver.m.windowGap
        };
    }

    function halves(rect: var): var {
        if (rect.w >= rect.h) {
            const first = Math.round((rect.w - driver.m.windowGap) / 2);
            return {
                first: {
                    x: rect.x,
                    y: rect.y,
                    w: first,
                    h: rect.h
                },
                second: {
                    x: rect.x + first + driver.m.windowGap,
                    y: rect.y,
                    w: rect.w - first - driver.m.windowGap,
                    h: rect.h
                }
            };
        }
        const first = Math.round((rect.h - driver.m.windowGap) / 2);
        return {
            first: {
                x: rect.x,
                y: rect.y,
                w: rect.w,
                h: first
            },
            second: {
                x: rect.x,
                y: rect.y + first + driver.m.windowGap,
                w: rect.w,
                h: rect.h - first - driver.m.windowGap
            }
        };
    }

    // The desk's input, as `Overview.input` reads Hyprland's.
    function input(): var {
        const alone = driver.deskName === "laptop" || driver.deskName === "ultrawide";
        const screens = driver.screensOf[alone ? driver.deskName : "three"];
        const named = name => screens.find(s => s.name === name) ?? screens[0];
        // Every group's screen: on a desk of one, the one screen holds them all.
        const portrait = named("DP-1");
        const centre = named(alone && driver.deskName === "laptop" ? "eDP-1" : alone ? "DP-3" : "DP-2");
        const laptop = named("eDP-1");
        const win = (address, space, screen, rect, floating) => ({
                    address,
                    space,
                    x: screen.x + rect.x,
                    y: screen.y + driver.m.bar + rect.y,
                    w: rect.w,
                    h: rect.h,
                    floating: floating === true,
                    title: address,
                    app: address
                });
        const fill = driver.option("fill");
        const tall = driver.halves(driver.area(portrait));
        const wide = driver.halves(driver.area(centre));
        const right = driver.halves(wide.second);
        let windows = [win("mail", 1, laptop, driver.area(laptop)), win("spotify", 2, laptop, driver.halves(driver.area(laptop)).first), win("telegram", 2, laptop, driver.halves(driver.area(laptop)).second), win("docs", 11, portrait, tall.first), win("git", 11, portrait, tall.second), win("discord", 12, portrait, driver.area(portrait)), win("btop", 13, portrait, driver.area(portrait)), win("code", 21, centre, wide.first), win("term", 21, centre, wide.second), win("pr", 22, centre, wide.first), win("settings", 22, centre, wide.second), win("chat", 22, centre, driver.chatBox(centre), true), win("game", 23, centre, driver.area(centre)), win("files", 24, centre, wide.first), win("nvim", 24, centre, right.first), win("video", 24, centre, right.second), win("cut", 31, centre, driver.area(centre)), win("music", 32, centre, wide.first), win("notes", 32, centre, wide.second)];
        let ext2 = [21, 22, 23, 24, 25];
        if (fill === "gap") {
            // 1, 2, an empty 3 shown elsewhere, 4: the game's workspace held empty.
            windows = windows.filter(w => w.address !== "game");
        } else if (fill === "full") {
            ext2 = [21, 22, 23, 24, 25, 26, 27, 28, 29, 30];
            for (let id = 25; id <= 30; id++)
                windows.push(win(`extra${id}`, id, centre, driver.area(centre)));
        } else if (fill === "crowded") {
            windows = windows.filter(w => w.space !== 21);
            // As dwindle opens them one after another: each splits the last, keeping its first half.
            let room = driver.area(centre);
            for (let i = 0; i < 8; i++) {
                const split = driver.halves(room);
                windows.push(win(`tile${i}`, 21, centre, split.first));
                room = split.second;
            }
            windows.push(win("tile8", 21, centre, room));
        }
        let spaces = [[1, laptop], [2, laptop], [3, laptop], [11, portrait], [12, portrait], [13, portrait], [14, portrait], ...ext2.map(id => [id, centre]), [31, centre], [32, centre], [33, centre]];
        let shown = {
            "DP-1": 11,
            "DP-2": 21,
            "eDP-1": 1,
            "DP-3": 21
        };
        if (fill === "empty") {
            // One empty workspace: the laptop's own, nothing anywhere.
            windows = [];
            spaces = [[1, laptop]];
            shown = {
                "eDP-1": 1
            };
        }
        if (alone)
            shown = {
                [screens[0].name]: screens[0].own * 10 + 1
            };
        const focused = driver.deskName === "portrait" ? "DP-1" : alone ? screens[0].name : "DP-2";
        return {
            screens: screens.map(s => Object.assign({}, s, {
                    primary: s.name === focused,
                    dpr: 1
                })),
            workspaces: spaces.map(each => ({
                        id: each[0],
                        screen: each[1].name
                    })),
            windows,
            shown,
            focused,
            names: {
                "3": (driver.option("name") ?? "Studio").replace(/_/g, " ")
            }
        };
    }

    function option(name: string): var {
        const step = driver.steps.find(each => each.startsWith(`${name}=`));
        return step ? step.slice(name.length + 1) : null;
    }

    function keyOf(id: int): string {
        return Model.keyOfId(Overview.desk, id) ?? "";
    }

    function middle(box: var): point {
        return Qt.point(box.x + box.w / 2, box.y + box.h / 2);
    }

    // The target a `to=` step names, for what is carried.
    function targetOf(spec: string): var {
        const parts = spec.split(":");
        if (parts[0] === "space")
            return parts.length > 2 ? {
                kind: "space",
                space: driver.keyOf(Number(parts[1])),
                at: {
                    window: parts[2],
                    side: parts[3]
                }
            } : {
                kind: "space",
                space: driver.keyOf(Number(parts[1]))
            };
        if (parts[0] === "between")
            return {
                kind: "between",
                group: Number(parts[1]),
                index: Number(parts[2])
            };
        if (parts[0] === "plus")
            return {
                kind: "plus",
                group: Number(parts[1])
            };
        if (parts[0] === "refused")
            return {
                kind: "refused",
                group: Number(parts[1])
            };
        return {
            kind: "bin"
        };
    }

    function pointFor(spec: string): point {
        const views = Overview.views;
        const focused = Model.viewOf(views, Overview.desk.focused) ?? views[0];
        if (spec === "loose")
            return Qt.point(focused.at.x + focused.size.w / 2, focused.at.y + focused.size.h - K.Tokens.space.s48 / 2);
        if (spec === "edge") {
            const box = Model.slotBox(focused, null, driver.m);
            const reach = driver.m.dropReach * Math.min(focused.size.w, focused.size.h) * 0.97;
            return Qt.point(box.x + box.w / 2 - reach * Math.SQRT1_2, box.y + box.h / 2 - reach * Math.SQRT1_2);
        }
        const target = driver.targetOf(spec);
        // Refused: held over the middle of the full group, as the mockup holds it.
        if (target.kind === "refused") {
            for (const v of views) {
                const section = v.layout.sections.find(each => each.group === target.group);
                if (section)
                    return Qt.point(v.at.x + section.box.x + section.box.w / 2, v.at.y + section.box.y + section.box.h / 2);
            }
            return Qt.point(0, 0);
        }
        const at = Model.pointOf(Overview.desk, views, Overview.carry, target, driver.m, Overview.desk.focused);
        return at ? Qt.point(at.x, at.y) : Qt.point(0, 0);
    }

    function pose(): void {
        for (const step of driver.steps) {
            const [name, value] = [step.split("=")[0], step.slice(step.indexOf("=") + 1)];
            if (name === "lit") {
                Overview.selected = driver.keyOf(Number(value));
                Overview.keyed = true;
            } else if (name === "window") {
                const window = Overview.desk.windows[value];
                const box = Model.worldBox(Overview.views, {
                    kind: "space",
                    space: window.space
                });
                const rect = Overview.tiles[window.space][value];
                driver.lifted = Qt.point(box.x + (rect.x + rect.w / 2) * box.s, box.y + (rect.y + rect.h / 2) * box.s);
                Overview.liftWindow(value, driver.lifted);
            } else if (name === "space") {
                driver.lifted = driver.middle(Model.worldBox(Overview.views, {
                    kind: "space",
                    space: driver.keyOf(Number(value))
                }));
                Overview.liftSpace(driver.keyOf(Number(value)), driver.lifted);
            } else if (name === "to") {
                Overview.moveTo(driver.pointFor(value));
            } else if (name === "cross") {
                // Still on the screen it leaves, at the edge it shares with the other, as the
                // mockup's crossing stands.
                const to = Overview.pointer;
                const from = driver.lifted;
                const leaving = Model.viewUnder(Overview.views, from);
                if (leaving && to.x !== from.x) {
                    const edge = to.x < from.x ? leaving.at.x : leaving.at.x + leaving.size.w - 1;
                    Overview.moveTo(Qt.point(edge, from.y + (to.y - from.y) * (edge - from.x) / (to.x - from.x)));
                }
            } else if (name === "drop") {
                Overview.drop(false);
            } else if (name === "left") {
                Overview.pending = Object.assign({}, Overview.pending, {
                    left: Number(value)
                });
            } else if (name === "pick") {
                // Taken back out and carried half way back toward the workspace it came from.
                const view = Model.viewOf(Overview.views, Overview.pending.screen);
                const slot = driver.middle(Model.slotBox(view, Overview.pendingShape(), driver.m));
                const from = Overview.pending.kind === "window" ? Overview.pending.taken.space : Overview.pending.id;
                Overview.pickUp(slot);
                const home = driver.middle(Model.worldBox(Overview.views, {
                    kind: "space",
                    space: from
                }));
                Overview.moveTo(Qt.point((slot.x + home.x) / 2, (slot.y + home.y) / 2));
            } else if (name === "learned") {
                Overview.learned = value.split(",");
                Overview.tipGone = false;
            }
        }
        Overview.landing = null;
    }

    // The desk as Hyprland leaves it after `asked`, one of the calls the Hypr stand-in records.
    function answer(asked: string): void {
        const given = Overview.given;
        const closed = /^dot\.workspaces\.close_window\("0x([^"]+)"\)$/.exec(asked);
        const deleted = /^dot\.workspaces\.delete_workspace\((\d+), "([^"]*)"\)$/.exec(asked);
        if (!given || !closed && !deleted)
            return;
        if (closed) {
            Overview.given = Object.assign({}, given, {
                windows: given.windows.filter(each => each.address !== closed[1])
            });
            return;
        }
        const id = Number(deleted[1]);
        const moved = each => each > id && Model.blockOf(each) === Model.blockOf(id) ? each - 1 : each;
        const shown = {};
        for (const name of Object.keys(given.shown))
            shown[name] = given.shown[name] === id ? id - 1 : moved(given.shown[name]);
        Overview.given = Object.assign({}, given, {
            workspaces: given.workspaces.filter(each => each.id !== id).map(each => Object.assign({}, each, {
                    id: moved(each.id)
                })),
            windows: given.windows.filter(each => each.space !== id).map(each => Object.assign({}, each, {
                    space: moved(each.space)
                })),
            shown
        });
    }

    property Connections answering: Connections {
        target: Hypr

        function onAskedChanged(): void {
            driver.answer(Hypr.asked[Hypr.asked.length - 1] ?? "");
        }
    }

    // Every screen of the view, fitted into the shot and centred.
    property Window window: Window {
        width: driver.shot.width
        height: driver.shot.height
        visible: true
        color: K.Tokens.color.surface_container_lowest

        // The window's own colour, which a grab of its content leaves out.
        Rectangle {
            anchors.fill: parent
            color: K.Tokens.color.surface_container_lowest
        }

        Item {
            id: stage

            readonly property var shown: driver.viewName === "desk" ? Overview.views : Overview.views.filter(v => v.screen.name === Overview.desk?.focused)
            readonly property real fromX: Math.min(...stage.shown.map(v => v.at.x))
            readonly property real fromY: Math.min(...stage.shown.map(v => v.at.y))
            readonly property real wide: Math.max(...stage.shown.map(v => v.at.x + v.size.w)) - stage.fromX
            readonly property real tall: Math.max(...stage.shown.map(v => v.at.y + v.size.h)) - stage.fromY
            readonly property real fit: stage.shown.length > 0 ? Math.min(1, driver.window.width / stage.wide, driver.window.height / stage.tall) : 1

            x: (driver.window.width - stage.wide * stage.fit) / 2
            y: (driver.window.height - stage.tall * stage.fit) / 2
            width: stage.wide
            height: stage.tall
            scale: stage.fit
            transformOrigin: Item.TopLeft

            Repeater {
                model: stage.shown

                Item {
                    id: screenItem

                    required property var modelData

                    x: screenItem.modelData.at.x - stage.fromX
                    y: screenItem.modelData.at.y - stage.fromY
                    width: screenItem.modelData.size.w
                    height: screenItem.modelData.size.h
                    clip: true

                    OverviewSurface {
                        id: surface

                        anchors.fill: parent
                        screenName: screenItem.modelData.screen.name
                    }
                }
            }
        }
    }

    property Capture capture: Capture {
        interval: 1500
        path: driver.args[1]
    }

    property Timer posing: Timer {
        interval: 200
        onTriggered: {
            driver.pose();
            driver.capture.window = driver.window;
            driver.capture.start();
        }
    }

    Component.onCompleted: {
        K.Tokens.mode = driver.light ? "light" : "dark";
        Wallpapers.current = "@WALLPAPERS@/shinjuku/kubaos-neon-sign.jpg";
        Overview.still = true;
        Overview.given = driver.input();
        Overview.learned = [];
        Overview.show();
        driver.posing.start();
    }
}
