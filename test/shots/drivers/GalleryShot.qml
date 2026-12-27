import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.modules.wallpaper

// The wallpaper picker, the gallery, on a 1600×1000 screen, opened as Super+Ctrl+Space opens it
// and then taken where a state is, through its own moves: the mockup's floors, KubaOS's five
// pictures, one of a set and your own empty folder, the first applied.
//
//   qml GalleryShot.qml -- MODE OUT VIEW [STATE]
//
// VIEW: picture, desktop or lock. STATE: rest (or none: the third picture, Tokyo Tower, in front),
// lit (a control's tooltip: the next view's tab, or Wake), open (the shortcuts), disabled (the
// fifth, with no cut-out), unschemed (no picture's scheme made yet), stills (the windows' stills
// not landed, as rest: nothing captures them yet), empty (your empty folder), one (the set with one
// picture), video (the fourth, a video), flat (Tokyo Tower's depth off), full (stepped out to the
// full screen), awake (the lock awake on the full screen), signsoff (the signs off), current (the
// applied picture in front, marked Current), longname and fulllongname (in front a picture under
// the picker's longest name, on the wall and on the full screen), notarrived (in front a picture
// still on its way).
QtObject {
    id: driver

    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property bool light: driver.args[0] === "light"
    readonly property string view: driver.args[2] ?? "picture"
    readonly property string state: driver.args[3] ?? "rest"
    readonly property string sets: "@WALLPAPERS@"
    // The screen the gallery opens on, named as the shell's are, so it holds the stills under it.
    readonly property ShellScreen screen: ShellScreen {}
    // What each state does once the gallery has opened, one step at a time.
    readonly property var steps: {
        const made = [];
        if (driver.state === "empty")
            made.push(() => driver.picker.pickFolder(2));
        else if (driver.state === "one")
            made.push(() => driver.picker.pickFolder(1));
        else if (["longname", "fulllongname", "notarrived"].includes(driver.state))
            // Its picture hangs first, before the applied one the gallery opens on.
            made.push(() => driver.picker.move(-1));
        else {
            const at = driver.state === "current" ? 0 : driver.state === "disabled" ? 4 : driver.state === "video" ? 3 : 2;
            for (let i = 0; i < at; i += 1)
                made.push(() => driver.picker.move(1));
        }
        if (driver.state === "flat")
            made.push(() => driver.picker.toggleDepth());
        if (driver.view !== "picture" && driver.state !== "empty")
            made.push(() => driver.picker.setView(driver.view));
        if (driver.state === "full" || driver.state === "awake" || driver.state === "fulllongname")
            made.push(() => driver.picker.step(true));
        if (driver.state === "awake")
            made.push(() => driver.picker.wake(true));
        if (driver.state === "open")
            made.push(() => driver.find(driver.picker, item => item.groups !== undefined && item.take !== undefined).open = true);
        if (driver.state === "lit")
            made.push(() => driver.lightTip());
        return made;
    }
    property int step: 0
    property var window: null
    property var picker: null

    property Component windowComponent: Component {
        PanelWindow {
            anchors {
                top: true
                bottom: true
                left: true
                right: true
            }
            color: K.Tokens.color.surface_container_lowest

            WallpaperPicker {
                anchors.fill: parent
                screen: driver.screen
            }
        }
    }

    property Capture capture: Capture {
        interval: 1500
        path: driver.args[1]
    }

    property Timer next: Timer {
        interval: 1500
        onTriggered: driver.go()
    }

    // The opening's move, over before the first step.
    property Timer opened: Timer {
        interval: 2500
        onTriggered: driver.go()
    }

    // The first item under `item` for which `test` holds, depth first.
    function find(item: Item, test: var): var {
        if (!item)
            return null;
        if (test(item))
            return item;
        for (const child of item.children) {
            const found = driver.find(child, test);
            if (found)
                return found;
        }
        return null;
    }

    // The next view's tab named on its tooltip, or Wake's on the Lock view.
    function lightTip(): void {
        if (driver.view === "lock") {
            driver.find(driver.picker, item => item.text === "Wake" && item.preview !== undefined).preview = "hovered";
            return;
        }
        driver.find(driver.picker, item => item.labels !== undefined && item.tipShown !== undefined).tipShown = driver.view === "picture" ? 1 : 2;
    }

    function go(): void {
        if (driver.step < driver.steps.length) {
            driver.steps[driver.step]();
            driver.step += 1;
            driver.next.start();
            return;
        }
        driver.capture.start();
    }

    Component.onCompleted: {
        K.Tokens.mode = driver.light ? "light" : "dark";
        K.Look.signsOff = driver.state === "signsoff";
        Wallpapers.folders = [
            {
                name: "shinjuku",
                dir: `${driver.sets}/shinjuku`
            },
            {
                name: "cyberpunk",
                dir: `${driver.sets}/cyberpunk`
            },
            {
                name: "yours",
                dir: "~/Pictures/wallpapers"
            }
        ];
        Wallpapers.images = {
            shinjuku: ["@WALLPAPERS@/shinjuku/kabukicho-red-gate.jpg", "@WALLPAPERS@/japanese/shinjuku-purple-hour.jpg", "@WALLPAPERS@/japanese/tokyo-tower-blue-hour.jpg", "@WALLPAPERS@/shinjuku/kubaos-neon-rain-loop.mp4", "@WALLPAPERS@/cyberpunk/shibuya-rainy-corner.jpg"],
            cyberpunk: ["@WALLPAPERS@/cyberpunk/akihabara-after-rain.jpg"],
            yours: []
        };
        Wallpapers.current = "@WALLPAPERS@/shinjuku/kabukicho-red-gate.jpg";
        if (driver.state === "longname" || driver.state === "fulllongname")
            Wallpapers.images.shinjuku.unshift(Wallpapers.named);
        // Built here, so the staging makes no picture for it. Its scheme is the one last made for
        // it, as `dot-theme` keeps it by path whether or not the picture has arrived: the mockup's
        // is Kabukicho's.
        if (driver.state === "notarrived") {
            const path = `${driver.sets}/shinjuku/not-arrived` + ".jpg";
            Wallpapers.images.shinjuku.unshift(path);
            Wallpapers.schemes = Object.assign({}, Wallpapers.schemes, {
                [path]: Wallpapers.schemes[Wallpapers.current]
            });
        }
        if (driver.state === "unschemed")
            Wallpapers.schemes = {};
        driver.window = driver.windowComponent.createObject(null);
        driver.picker = driver.window.contentItem.children.find(item => item.wantSchemes !== undefined);
        driver.picker.shown = true;
        driver.capture.window = driver.window;
        driver.opened.start();
    }
}
