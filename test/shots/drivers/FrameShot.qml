import QtQuick
import Quickshell
import Quickshell.Hyprland
import KubaOS.Components as K
import qs.services
import qs.settings
import qs.modules.frame

// One screen's desktop over the wallpaper, as Frame.qml draws it (the bar and the cards), with one
// panel open.
//
//   qml FrameShot.qml -- MODE OUT PANEL [STATE]
//
// PANEL is a name Panels opens (controlcenter, clock, sysmon, powermenu, wallpaper,
// timekeeping), or osd, notifications (the popups, the peek or the panel), or bar (nothing open).
// STATE puts the panel in a state, through the services and public properties only, so the driver
// works with any version of the panel:
//   controlcenter: "" and wifi (the Wi-Fi tab),
//                  wifi-form (a secured network's form, a password typed), wifi-error (the
//                  same, the password turned down), wifi-leaving (a network gone out of range
//                  held half-way out), wifi-scan (a scan's update: a network gone, one new and two
//                  swapped, its frame times logged), bluetooth (the Bluetooth tab),
//                  bluetooth-unnamed (scrolled to its end, the line over the closed drawer of
//                  unnamed devices), bluetooth-unnamed-open (the drawer opened, scrolled to its
//                  end), bluetooth-scan (a
//                  scan that finds six more devices, nearer than the ones listed), bluetooth-form
//                  (a nearby device's form), bluetooth-code (its pairing code to type on it),
//                  keyboard, keyboard-tooltip (the Mac accents explained), keyboard-drag (the second layout dragged onto the first),
//                  keyboard-add ("germ" searched for a layout to add), keyboard-hint (on a short
//                  screen, the toolbar's + focused, then the tab scrolled down to a problem
//                  under the well, past the toolbar), each with the history cleared, scanning (a
//                  Wi-Fi scan that has found nothing yet, the history cleared), proxy (the Proxy
//                  tile's detail open, the local network let through), proxy-lan-off (the same,
//                  the local network blocked), proxy-openvpn (the detail of an OpenVPN VPN)
//   clock: "" (the clock view, four cities), weather (home's weather), city (Cairo's weather, a
//          country with no warnings to read), unreachable (Reykjavik's, its warnings out of reach),
//          long-warning (Seattle's, a long warning cut to three lines), day (home's weather on
//          its third day), holiday
//          (1 November picked), long (the cities with the longest names), cities-0, cities-1,
//          cities-2, cities-3, cities-6, cities-8 (that many cities), aged (a reading 2 h old),
//          offline (no connection), nocity (no home city, four cities), empty (no home city, no
//          city), credit-hover, credit-key (home's weather, the forecast's credit under the
//          pointer, with the keyboard on it), warnings-hover, warnings-key (the same for the
//          warnings' credit, its disclaimer showing)
//   sysmon: "" (a disk close to full: Breaking a sweat), fine (every reading fine), critical (the
//           CPU over its limit), loading (opened on a light sample: the readings and
//           processes a detailed one brings are placeholders), cached (opened again on the engine's
//           last detailed sample, Btrfs quotas off), quotas (the same, the snapshots line's
//           tooltip showing), bare (no GPU, battery or fan), scrolled (scrolled down to the processes, as a short screen shows them),
//           process (a process's details, scrolled down to them), kill (its Kill asking first)
//   wallpaper: settings
//   powermenu: "" (opened on Lock, nothing played), tip (the keyboard moved onto Shut down, its
//              tooltip showing), held (Shut down held half way), look-0 to look-4 (the keyboard on
//              that tile, its look played out on the desktop: Lock, Suspend, Log out, Restart mid
//              cycle, Shut down), calm (Restart with no update waiting), unsaved (Log out looked
//              at while Zed and kitty won't quit), blocked (Shut down held to the end while they
//              won't: the blocker), sign-0, sign-2, sign-4 (the room gone dark, the sign lit, then
//              that many groups out), black (the sign gone), each on the Power menu page's three
//              windows
//   osd: volume, brightness
//   audio: "" (the laptop's built-in set, Spotify and Firefox playing), calls (the Bluetooth
//          headset in Calls), music (the headset in Music), music-input (its
//          Input tab: no mic in Music), input (the Input tab, Discord recording), options (the
//          Options tab), usb (the USB headset), muted (the output and the mic muted), nomic (the
//          screen, which brings no mic, the built-in mic staying live), nooutput (nothing that
//          plays), noinput (nothing that records), short (a short screen, the body scrolling);
//          usb-input (Discord recording), nomic-input and noinput-input are those on the Input
//          tab
//   playersmenu: now playing's players menu open under its icon, the window's title short and
//                nothing recording
//   notifications: "" (two popups, folded, one with actions and one without), unfolded (the
//                  one without actions unfolded), held (the stack held as the pointer on it holds
//                  it, a third notification waiting), over (the panel opened over the popups),
//                  fan (a burst from one app, its group's preview showing),
//                  peek (the bell's peek, every one unread, so "+N more"), panel (the
//                  notifications panel, a group of four and a pair at rest), panel-unfolded (the
//                  build, with actions, unfolded), panel-fan (the group of four's preview, "+1
//                  more" under it), panel-expanded (the group
//                  open, its second card selected), panel-keys (the keys button's tooltip),
//                  panel-empty (nothing in it), panel-read (every one read), panel-dnd (Do
//                  not disturb on while the screen is shared, its tooltip showing),
//                  panel-menu-closed (a card's menu open, then the panel closed as a keybind
//                  closes it)
//   counters: "" (four counters, one stopped short of its stop), stop (that one at its stop),
//             menu (its menu open under it), hold (Hold to remove held part-way), auto (Auto reset
//             in its place, "every day at 9" read), auto-unread (a rule it can't read typed),
//             auto-invalid (Enter on that), reach (When it reaches taken: a prompt for N), rename
//             (Coffee's name asked for), rename-invalid (emptied, Enter on it), value (Coffee's
//             value asked for), value-invalid ("3.5", Enter on it), new (New counter's name asked
//             for), history (Coffee's changes), history-highest (Coffee's, highest first),
//             history-day (Coffee's by day), history-week (Push-ups' by week, most added first),
//             history-month (Push-ups' by month), history-empty (a counter never changed), long
//             (Coffee named a long name, cut), translated (that name translated), hint (Coffee's +
//             pressed with the pointer), many (twelve counters, scrolled half way), none (no
//             counter: no pill, nothing opens)
//   timekeeping: "" (a timer running, one paused, the stopwatch stopped with its laps, two alarms
//                and two countdowns), ringing (Pasta ringing 12 s, the sheet opened by itself),
//                empty (nothing kept), menu (Release's menu open under it), invalid ("lunch",
//                Enter on it)
//   bar: traymenu (the network item's menu open), dnd (the bell crossed out), nobell (no
//        notification, so no bell), dnd-empty (no notification, the bell crossed out all the same),
//        preview (the home a live preview of a branch), floating and islands (the other layouts),
//        maximised, maximised-floating and maximised-islands (a window the size Hyprland gives a
//        maximised one, under each layout), fullscreen (a window over the whole screen, the bar
//        away), fullscreen-peek and fullscreen-islands (the bar back over it, as the pointer on the
//        top edge brings it), marks-NAME (the workspaces' marks: numbers, kanji, dots, dashes, and
//        current, the numbers with only the shown one's), urgent (a workspace calling, and a
//        borrowed one), hover-ITEM and press-ITEM (the edge light under an item, or the Command
//        menu's button: command, workspaces, clock, recording, layout, sysmon, bell,
//        status, mute, playing), muted (both sides of the mute pill muted), recording (an app
//        recording: the mic's dot), nooutput (no output device), playing (the window's title short
//        and nothing recording, so now playing has its song; hover-playing and paused have it
//        too), paused (now playing paused),
//        command (the Command menu open), WIDTH, WIDTH-floating and WIDTH-islands (every
//        item there is, on a screen that wide), more (the ⋯'s menu open on one 1024 wide),
//        workspacemenu (workspace 1's menu open), workspacesubmenu (its Move to group open),
//        workspacegroupmenu (Desk's menu open), workspacecarry (workspace 1 carried onto 2),
//        workspacerefused (Desk full, workspace 1 held over it), workspacerename (Desk's name
//        typed over)
//   twins: the control center taking the card over from the system monitor, held part-way: leaving
//          (the old content on its way out), arriving (the new one on its way in)
QtObject {
    id: driver

    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property string panel: driver.args[2]
    readonly property string state: driver.args[3] ?? ""
    readonly property ShellScreen screen: ShellScreen {}
    // A short screen's height, for a panel that scrolls on one.
    readonly property int shortScreen: 680
    property var frame: null
    property var window: null

    property Component frameComponent: Component {
        Frame {
            screen: driver.screen
        }
    }

    property Component wallpaper: Component {
        Image {
            z: -1
            anchors.fill: parent
            source: "file://@WALLPAPERS@/shinjuku/kubaos-neon-sign.jpg"
            fillMode: Image.PreserveAspectCrop
            sourceSize.width: driver.screen.width * 2
        }
    }

    // A window, which the stand-in compositor doesn't have: where Hyprland puts a maximised one, or
    // over the whole screen.
    property Component filler: Component {
        Rectangle {
            readonly property bool whole: Hypr.fullscreen
            readonly property int gap: whole ? 0 : K.Tokens.size.gap
            readonly property int foot: whole ? 0 : Settings.barLayout === "bar" ? K.Tokens.size.bar : K.Tokens.size.gap + K.Tokens.size.bar_strip

            z: -1
            x: gap
            y: foot + gap
            width: driver.screen.width - gap * 2
            height: driver.screen.height - y - gap
            radius: whole ? 0 : K.Tokens.radius.surface
            color: K.Tokens.color.surface
        }
    }

    // The bar whose workspaces are held, once its row has grown in: each entry grows from nothing
    // over `long` as the row is first built, and the `+`s open as long, so a menu opens at the one
    // it is for, as a right click on a settled row does. The capture waits on until it has opened.
    property Item bar: null
    property Timer grown: Timer {
        interval: 2 * K.Tokens.duration.long
        onTriggered: driver.workspaces(driver.bar)
    }

    property Capture capture: Capture {
        path: driver.args[1]
    }

    // The OSD hides itself a moment after a change; shown again and again, as a held volume key
    // does, it stays up for the shot.
    property var osd: null
    property Timer keepOsd: Timer {
        interval: 400
        repeat: true
        triggeredOnStart: true
        onTriggered: driver.osd.show(driver.state === "brightness" ? "brightness" : "volume")
    }

    property Timer open: Timer {
        interval: 100
        onTriggered: driver.openPanel()
    }

    // The first item under `item` for which `test` holds, depth first.
    function find(item: Item, test: var): Item {
        if (!item)
            return null;
        if (test(item))
            return item;
        for (const kid of item.children) {
            const hit = driver.find(kid, test);
            if (hit)
                return hit;
        }
        return null;
    }

    function windowOf(scope: QtObject): var {
        for (const o of scope.data)
            if (o && o.contentItem !== undefined)
                return o;
        return null;
    }

    function openPanel(): void {
        const root = driver.window.contentItem;
        if (driver.panel === "timekeeping")
            driver.keepTime();
        if (driver.panel === "osd") {
            const osd = driver.find(root, it => it.armed !== undefined && typeof it.show === "function");
            if (!osd) {
                console.error("shot: no OSD in the frame");
                Qt.exit(1);
                return;
            }
            osd.armed = true;
            driver.osd = osd;
            driver.keepOsd.start();
        } else if (driver.panel === "notifications" && driver.state.startsWith("panel")) {
            Panels.current = "notifications";
            if (["panel-expanded", "panel-fan", "panel-keys", "panel-dnd", "panel-unfolded", "panel-menu-closed"].includes(driver.state))
                notificationsPose.start();
        } else if (driver.panel === "notifications" && (driver.state === "peek" || driver.state === "fan")) {
            const peek = driver.find(root, it => it.cards !== undefined && it.overhang !== undefined && it.has !== undefined);
            if (!peek) {
                console.warn("shot: no peek found");
            } else {
                peek.shown = true;
                if (driver.state === "fan")
                    fanPose.start();
            }
        } else if (driver.panel === "notifications") {
            if (driver.state === "burst")
                Notifs.showBurst();
            else if (driver.state === "critical")
                Notifs.showCritical();
            else
                Notifs.showPopups();
            if (driver.state !== "")
                popupsPose.start();
        } else if (driver.panel === "twins") {
            Panels.current = "sysmon";
            twinsPose.start();
        } else if (driver.panel === "bar" && ["fullscreen-peek", "fullscreen-islands"].includes(driver.state)) {
            if (typeof driver.window.peek === "function") {
                driver.window.peek();
                keepPeek.start();
            }
        } else if (driver.panel === "powermenu") {
            driver.powerDesktop();
            Panels.current = "powermenu";
        } else if (driver.panel === "playersmenu") {
            // Opened as a press on now playing's icon opens it, hung under that icon.
            const playing = driver.find(root, it => typeof it.openMenu === "function" && it.players !== undefined);
            if (playing)
                playing.openMenu();
            else
                console.warn("shot: no now playing found");
        } else if (driver.panel !== "bar" && !(driver.panel === "counters" && driver.state === "none")) {
            Panels.current = driver.panel;
        }
        if (driver.panel === "controlcenter" && driver.state === "wifi-scan")
            driver.measure("panel opening");
        if (driver.panel === "controlcenter")
            driver.controlCenter(root);
        if (driver.panel === "sysmon" && ["scrolled", "process", "kill", "quotas"].includes(driver.state))
            sysmonPose.start();
        if (driver.panel === "audio")
            driver.audioTab(root);
        if (driver.panel === "powermenu" && driver.state !== "")
            powerPose.start();
        if (driver.panel === "counters" && !["", "stop", "long", "translated", "none"].includes(driver.state)) {
            countersPose.start();
            countersCaret.start();
            // When it reaches is taken a beat after Auto reset opens: the shot waits for it.
            if (driver.state === "reach")
                driver.capture.interval = 2000;
        }
        if (driver.panel === "clock") {
            // Its live skies held a moment in, as the specimen's are, or they never stop drawing.
            const card = driver.find(root, it => it.moment !== undefined && it.clock !== undefined);
            if (card)
                card.moment = 2;
            else
                console.warn("shot: no clock card found");
            if (driver.state === "day" || driver.state === "holiday")
                clockPose.start();
            if (driver.state.startsWith("credit-") || driver.state.startsWith("warnings-"))
                creditPose.start();
        }
        if (driver.panel === "bar" && /^(hover|press)-/.test(driver.state))
            driver.pointAt(root, driver.state.slice(6), driver.state.startsWith("hover") ? "hovered" : "pressed");
        if (driver.panel === "bar" && driver.state === "command")
            MenuRequests.shown = true;
        if (driver.panel === "bar" && driver.state === "more") {
            const more = driver.find(root, it => it.tray !== undefined && it.items !== undefined);
            if (more)
                more.clicked();
            else
                console.warn("shot: no more item found");
        }
        if (driver.panel === "bar" && driver.state.startsWith("workspace")) {
            // The pointer on the workspaces, as it is for a right click: the `+`s and a group's
            // name take their room before a menu is placed at one of them.
            const spaces = driver.find(root, it => it.marks !== undefined && it.blocks !== undefined);
            if (spaces && driver.state.endsWith("menu"))
                spaces.preview = "hovered";
            driver.bar = root;
            driver.grown.start();
        }
        if (driver.panel === "bar" && driver.state === "traymenu") {
            // Now playing opens a menu too: the tray alone has the ⋯'s list.
            const tray = driver.find(root, it => typeof it.openMenu === "function" && typeof it.openList === "function");
            if (tray)
                tray.openMenu(1);
            else
                console.warn("shot: no tray found");
        }
        // A panel shot as it closes starts its wait once it has been told to close.
        if (!driver.state.endsWith("-closed") && driver.panel !== "twins")
            driver.capture.start();
    }

    // What the clock keeps for a time-keeping shot, before its sheet opens.
    function keepTime(): void {
        if (driver.state === "empty")
            Time.things = [];
        if (driver.state === "ringing") {
            Time.things = Time.things.map(thing => thing.key === "timer:1" ? Object.assign({}, thing, {
                        state: "ended",
                        rang: Time.at - 12000,
                        missed: false
                    }) : thing);
            Time.ringing = {
                key: "timer:1",
                since: Time.at - 12000,
                soundUntil: Time.at + 168000
            };
            // It opened by itself: the keyboard stays with the window in use.
            Panels.quiet = true;
        }
        if (driver.state !== "")
            timeKeepingPose.start();
    }

    // The time-keeping sheet posed once it has opened, through what TimeKeepingSheet.qml exposes.
    property Timer timeKeepingPose: Timer {
        interval: 700
        onTriggered: {
            const root = driver.window.contentItem;
            const sheet = driver.find(root, it => typeof it.makeTyped === "function");
            if (!sheet) {
                console.warn("shot: no time-keeping sheet found");
                return;
            }
            if (driver.state === "menu") {
                const body = driver.find(sheet, it => typeof it.rowFor === "function");
                const row = body.rowFor({
                    key: "countdown:Release"
                });
                // As a right click under the row's middle asks for it.
                row.menuAsked(row.mapToItem(null, row.width / 2, row.height));
            }
            if (driver.state === "invalid") {
                const box = driver.find(sheet, it => it.placeholder !== undefined && it.accepted !== undefined);
                box.text = "lunch";
                sheet.makeTyped();
            }
        }
    }

    // The bar's workspaces held in `state`: a menu, a carry or a name typed over.
    function workspaces(root: Item): void {
        // Desk holding ten, a window on its last so it is kept rather than drawn as its `+`: a
        // group with no room for another.
        if (driver.state === "workspacerefused") {
            Hyprland.spaces = [1, 2, 3, ...Array.from({
                    length: 10
                }, (_, i) => 11 + i)].map(n => ({
                        id: n,
                        name: `${n}`,
                        monitor: Hyprland.monitor,
                        active: n === 2,
                        focused: n === 2,
                        urgent: false,
                        hasFullscreen: false
                    }));
            Hyprland.windows[2].workspace = Hyprland.spaces[12];
        }
        const spaces = driver.find(root, it => it.marks !== undefined && it.blocks !== undefined);
        const cell = key => spaces ? driver.find(spaces, it => it.key === key) : null;
        if (!cell("1") || !cell("label1")) {
            console.warn("shot: no workspace found");
            return;
        }
        if (driver.state === "workspacemenu")
            spaces.showMenu(1, 0, cell("1"));
        else if (driver.state === "workspacesubmenu") {
            spaces.showMenu(1, 0, cell("1"));
            spaces.showSub("group");
        } else if (driver.state === "workspacegroupmenu")
            spaces.showMenu(0, 1, cell("label1"));
        else if (driver.state === "workspacecarry")
            spaces.carryStill = {
                id: 1,
                to: {
                    block: 0,
                    index: 1
                }
            };
        else if (driver.state === "workspacerefused")
            // Once Desk's ten are laid out, so the carry finds the group it is held over.
            Qt.callLater(() => spaces.carryStill = {
                    id: 1,
                    over: 1
                });
        else if (driver.state === "workspacerename")
            spaces.renaming = 1;
    }

    // The pointer's `look` on a bar item, through the properties the specimen sets.
    function pointAt(root: Item, item: string, look: string): void {
        const bar = driver.find(root, it => it.bellPeeking !== undefined);
        const called = {
            command: it => it.mark !== undefined && it.open !== undefined,
            workspaces: it => it.marks !== undefined && it.blocks !== undefined,
            clock: it => it.capsuleMiddle !== undefined,
            recording: it => it.tone === "recording" && it.shows !== undefined,
            layout: it => it.symbol === "keyboard",
            sysmon: it => it.offering !== undefined,
            mute: it => it.micOnly !== undefined,
            playing: it => it.compact !== undefined && it.menuOpen !== undefined,
            bell: it => it.rested !== undefined,
            status: it => it.shownAt !== undefined
        }[item];
        const found = bar && called ? driver.find(bar, called) : null;
        // The mute pill and now playing are circles, each pinned as its mockup pins it: the
        // output's circle, now playing's icon.
        const state = look === "hovered" ? "hover" : look;
        if (found && item === "mute")
            found.pinned = { side: "output", state };
        else if (found && item === "playing")
            found.pinned = { part: "icon", state };
        else if (found)
            found.preview = look;
        else
            console.warn(`shot: no bar item ${item} found`);
    }

    function controlCenter(root: Item): void {
        const cc = driver.find(root, it => it.tab !== undefined && it.keyboardTab !== undefined);
        if (!cc) {
            console.warn("shot: no control center found");
            return;
        }
        if (driver.state.startsWith("bluetooth"))
            cc.tab = 1;
        if (driver.state.startsWith("wifi-") || driver.state.startsWith("bluetooth-"))
            radioPose.start();
        if (driver.state === "audio")
            cc.tab = 2;
        if (driver.state.startsWith("keyboard")) {
            cc.tab = cc.keyboardTab;
            keyboardPose.start();
        }
        if (driver.state.startsWith("proxy")) {
            const toggles = driver.find(root, it => it.proxyDetail !== undefined);
            if (toggles)
                toggles.proxyDetail = true;
            else
                console.warn("shot: no Proxy tile found");
        }
    }

    // The system monitor's sample for the state, changed from the stand-in's before the frame
    // exists, so nothing is drawn twice.
    function sysmonSample(): void {
        const s = JSON.parse(JSON.stringify(Sysmon.sample));
        if (driver.state === "fine")
            s.disks[1] = Object.assign(s.disks[1], {
                free: 256055095296,
                percent: 50
            });
        if (driver.state === "critical")
            s.cpu.temp = 94;
        // A light sample, as the pill's pace leaves the panel with when it opens.
        if (driver.state === "loading") {
            s.detail = false;
            s.cpu.cores = [];
            s.cpu.mhz = null;
            s.fans = [];
            s.io = null;
            s.net.address = null;
            s.top = null;
            s.snapshots = null;
        }
        // The engine's last detailed sample, as a panel opened again opens on, on a machine with
        // Btrfs quotas off.
        if (driver.state === "cached" || driver.state === "quotas") {
            s.cached = true;
            s.quotas = false;
            s.snapshots = {
                count: 68,
                bytes: null
            };
        }
        if (driver.state === "bare") {
            s.gpus = [];
            s.battery = null;
            s.fans = [];
            s.fanCount = 0;
        }
        Sysmon.sample = s;
        if (driver.state === "process" || driver.state === "kill")
            Sysmon.pendingPid = 4211;
    }

    // The counters' sheet posed once it has opened, through what CountersSheet.qml, CounterMenu.qml
    // and HistoryPage.qml expose.
    property Timer countersPose: Timer {
        interval: 700
        onTriggered: {
            const root = driver.window.contentItem;
            const sheet = driver.find(root, it => typeof it.askNew === "function" && typeof it.showHistory === "function");
            if (!sheet) {
                console.warn("shot: no counters' sheet found");
                return;
            }
            const state = driver.state;
            const list = sheet.list;
            if (state === "rename" || state === "rename-invalid" || state === "value" || state === "value-invalid") {
                const row = list.itemAtIndex(0);
                const what = state.startsWith("rename") ? "name" : "value";
                sheet.ask(what, row.counter, what === "name" ? row.nameAnchor : row.valueAnchor);
                if (state.endsWith("-invalid"))
                    driver.countersInvalid(state === "rename-invalid" ? "" : "3.5");
                return;
            }
            if (state === "new") {
                sheet.askNew();
                return;
            }
            if (state.startsWith("history")) {
                const at = state === "history-week" || state === "history-month" ? 2 : state === "history-empty" ? 3 : 0;
                sheet.showHistory(Counters.list[at]);
                if (["history-highest", "history-day", "history-week", "history-month"].includes(state))
                    countersWeek.start();
                return;
            }
            if (state === "hint") {
                // As + pressed with the pointer: the row lit, its button pressed. Its hint shows only
                // under a real pointer, which a shot has none of.
                sheet.clicked = true;
                list.currentIndex = 0;
                const plus = driver.find(list.itemAtIndex(0), it => it.label === "+1");
                plus.preview = "pressed";
                return;
            }
            if (state === "many") {
                list.contentY = (list.contentHeight - list.height) / 2 + list.originY;
                return;
            }
            // As the Menu key opens it, on the row it lights.
            list.currentIndex = 1;
            sheet.menuUnder(1);
            const menu = driver.find(root, it => typeof it.showAuto === "function");
            if (state === "hold") {
                // Its first menu, the counter's own, which hasn't begun to fade in yet.
                const items = driver.find(menu, it => it.entries !== undefined);
                items.currentIndex = 5;
                const held = driver.find(menu, it => it.held === true && it.hold !== undefined);
                held.hold = 0.45;
                return;
            }
            if (state.startsWith("auto") || state === "reach") {
                menu.showAuto();
                const rule = driver.find(menu, it => it.inMenu === true && typeof it.take === "function");
                if (state === "auto")
                    rule.text = "every day at 9";
                if (state === "auto-unread" || state === "auto-invalid")
                    rule.text = "whenever I feel like it";
                if (state === "auto-invalid")
                    rule.take();
                if (state === "reach") {
                    rule.text = "";
                    countersReach.start();
                }
            }
        }
    }

    // The caret of the prompt's field held still once it has opened, as `typing` does: at 1.5×
    // llvmpipe draws a frame slowly enough that a blinking caret leaves the window no quiet time.
    property Timer countersCaret: Timer {
        interval: 500
        repeat: true
        onTriggered: {
            const input = driver.find(driver.window.contentItem, it => it.cursorVisible !== undefined && it.activeFocus);
            if (input)
                input.cursorVisible = false;
        }
    }

    // The history's grouping and order, picked once its first rows have been made, as tabs clicked
    // are: highest first, by day, by week with the most added first, by month.
    property Timer countersWeek: Timer {
        interval: 300
        onTriggered: {
            const page = driver.find(driver.window.contentItem, it => typeof it.showFor === "function");
            const picks = {
                "history-highest": [0, 2],
                "history-day": [1, 0],
                "history-week": [2, 2],
                "history-month": [3, 0]
            };
            [page.group, page.sort] = picks[driver.state];
            page.read();
        }
    }

    // When it reaches taken, once Auto reset has been laid out in the menu's place.
    property Timer countersReach: Timer {
        interval: 300
        onTriggered: {
            const menu = driver.find(driver.window.contentItem, it => typeof it.showAuto === "function");
            const choices = driver.find(menu, it => it.entries !== undefined && it.entries.length === 2);
            choices.currentIndex = 1;
            choices.activated(1);
        }
    }

    // A floating prompt's value set to `typed`, then Enter on it.
    function countersInvalid(typed: string): void {
        const prompt = driver.find(driver.window.contentItem, it => it.floating === true && it.open === true && typeof it.take === "function");
        if (!prompt) {
            console.warn("shot: no open prompt found");
            return;
        }
        prompt.text = typed;
        prompt.take();
    }

    // The system monitor scrolled to its end once it has opened, through its `K.Scroll`, and for
    // `kill` the shown process's Kill asking first. It stays at the end as the body lengthens: a
    // process's details arrive from the stand-in engine after the panel opens.
    property Timer sysmonPose: Timer {
        interval: 700
        onTriggered: {
            if (driver.state === "quotas") {
                const tooltip = driver.find(driver.window.contentItem, it => it.title === "Snapshot size unknown" && it.shown !== undefined && it.within !== undefined);
                if (tooltip)
                    tooltip.shown = true;
                else
                    console.warn("shot: no snapshots tooltip found");
                return;
            }
            const panel = driver.find(driver.window.contentItem, it => it.s !== undefined && it.edge !== undefined);
            const processes = panel ? driver.find(panel, it => it.confirming !== undefined) : null;
            if (driver.state === "kill" && processes)
                processes.confirming = "kill";
            const scroll = panel ? driver.find(panel, it => it.travel !== undefined && it.contentY !== undefined) : null;
            if (!scroll) {
                console.warn("shot: no system monitor scroll found");
                return;
            }
            scroll.contentY = scroll.travel;
            scroll.travelChanged.connect(() => scroll.contentY = scroll.travel);
        }
    }

    // The bar goes when no pointer is on it, and a stand-in has none.
    property Timer keepPeek: Timer {
        interval: K.Tokens.duration.micro
        repeat: true
        onTriggered: driver.window.peek()
    }

    // The control center asked for once the system monitor is open, and the swap held where it is
    // some way in: the sheets stopped, then put at that moment.
    property Timer twinsPose: Timer {
        interval: 900
        onTriggered: {
            const root = driver.window.contentItem;
            const old = driver.find(root, it => it.s !== undefined && it.edge !== undefined);
            const next = driver.find(root, it => it.tab !== undefined && it.keyboardTab !== undefined);
            Panels.current = "controlcenter";
            if (typeof next.still === "function") {
                const arriving = driver.state === "arriving";
                next.still();
                old.still();
                next.moved = arriving ? 0.85 : 0.5;
                next.led = arriving ? 0.97 : 0.7;
                next.presence = arriving ? 0.6 : 0;
                next.shift = (arriving ? 0.2 : 1) * next.travel;
                old.presence = arriving ? 0 : 0.4;
                old.shift = (arriving ? -1 : -0.6) * old.travel;
            }
            driver.capture.start();
        }
    }

    // The panel's stack opened once the panel has, the keyboard on its second card, through what
    // NotificationPanel.qml exposes.
    property Timer notificationsPose: Timer {
        interval: 700
        onTriggered: {
            const panel = driver.find(driver.window.contentItem, it => it.expanded !== undefined && typeof it.setExpanded === "function");
            if (!panel) {
                console.warn("shot: no notifications panel found");
                return;
            }
            if (driver.state === "panel-unfolded") {
                panel.unfolded = Notifs.build;
                return;
            }
            if (driver.state === "panel-menu-closed") {
                const menu = driver.find(panel, it => it.entries !== undefined && typeof it.take === "function");
                if (!menu) {
                    console.warn("shot: no notification menu found");
                    return;
                }
                menu.open(Notifs.history[0], Qt.point(driver.screen.width - K.Tokens.size.menu - K.Tokens.size.panel / 2, K.Tokens.size.panel / 2));
                closeLater.start();
                return;
            }
            if (driver.state === "panel-keys" || driver.state === "panel-dnd") {
                const title = driver.state === "panel-keys" ? "Keys" : "Do not disturb is on";
                const tooltip = driver.find(driver.window.contentItem, it => it.title === title && it.shown !== undefined && it.within !== undefined);
                if (tooltip)
                    tooltip.shown = true;
                else
                    console.warn(`shot: no tooltip "${title}" found`);
                return;
            }
            if (driver.state === "panel-fan") {
                driver.fanFirstGroup(panel);
                return;
            }
            driver.settleGroups();
            const stack = panel.rows.find(row => row.stacked);
            panel.setExpanded(stack.key, true);
            panel.land(panel.rows.findIndex(row => row.key === stack.key), 1);
            panel.lit = true;
        }
    }

    // The popups posed once they have come in, through what Toasts.qml exposes, their time held as
    // the pointer holds it (a stand-in has no pointer), so their lines don't keep the window
    // drawing: the battery's opened into its card, one more arriving from its app, the panel
    // opened over them, or the control center open beside them.
    property Timer popupsPose: Timer {
        interval: 700
        onTriggered: {
            const toasts = driver.find(driver.window.contentItem, it => it.opened !== undefined && it.cards !== undefined && it.held !== undefined);
            if (!toasts) {
                console.warn("shot: no popups found");
                return;
            }
            toasts.held = true;
            if (driver.state === "opened")
                toasts.opened = Notifs.battery.appName;
            if (driver.state === "held")
                Notifs.arrive();
            if (driver.state === "over")
                Panels.current = "notifications";
            if (driver.state === "beside")
                Panels.current = "controlcenter";
        }
    }

    // A notification group's motion is over at once in a shot, so the capture can't catch it
    // part-way on a busy machine: the group's end state is the picture.
    function settleGroups(): void {
        K.Motion.reduced = true;
    }

    // The first notification group's preview, as if the pointer had rested on it: the shots have
    // no pointer.
    function fanFirstGroup(within: Item): void {
        driver.settleGroups();
        const group = driver.find(within, it => it.fanCount !== undefined && it.stacked === true);
        if (group)
            group.armed = true;
        else
            console.warn("shot: no notification group found");
    }

    // The peek's first group fanned once the peek has come in.
    property Timer fanPose: Timer {
        interval: 700
        onTriggered: driver.fanFirstGroup(driver.find(driver.window.contentItem, it => it.cards !== undefined && it.overhang !== undefined && it.has !== undefined))
    }

    // The Power menu page's desktop: kitty, Zed and Files side by side, each a third of the row in
    // whole pixels, the last taking what is left; Zed and kitty won't quit in the states about them,
    // and no update waits for the calm one.
    function powerDesktop(): void {
        const gap = K.Tokens.size.gap;
        const row = Stills.screen.width - 2 * gap;
        const share = Math.floor((row - 2 * gap) / 3);
        const shown = [["0x6b1771", 4201, "kitty — ~/kubaos", "cargo build --release"], ["0x2ed001", 4202, "Zed — main.rs", "let menu = PowerMenu::new();"], ["0xf11e5", 4203, "Files — Pictures", "wallpapers, shots, notes.md"]];
        Stills.windows = shown.map(([address, pid, title, line], i) => ({
                    address: address,
                    pid: pid,
                    title: title,
                    line: line,
                    x: gap + i * (share + gap),
                    // design-allow(size): two windows' shares beside the third, a count.
                    width: i < 2 ? share : row - 2 * (share + gap)
                }));
        if (["unsaved", "blocked"].includes(driver.state))
            Inhibitors.blocking = [
                {
                    who: "Zed",
                    why: "Changes to main.rs aren't saved.",
                    pid: 4202
                },
                {
                    who: "kitty",
                    why: "Still running cargo build.",
                    pid: 4201
                }
            ];
        if (driver.state === "calm")
            Updates.restartWaits = false;
    }

    // The power menu posed once it has opened, through what PowerMenu.qml and PowerRoom.qml expose:
    // the keyboard moved onto a tile and its look played out, the tile held half way (pinned pressed
    // and half filled, as no hold runs on to act), the blocker up, or the room gone dark and held at
    // a moment of the sign going out.
    property Timer powerPose: Timer {
        interval: 700
        onTriggered: {
            const menu = driver.find(driver.window.contentItem, it => it.keyHeld !== undefined && it.actions !== undefined);
            const room = driver.find(driver.window.contentItem, it => typeof it.lockLook === "function");
            if (!menu || !room) {
                console.warn("shot: no power menu found");
                return;
            }
            const state = driver.state;
            const looks = {
                "look-0": 0,
                "look-1": 1,
                "look-2": 2,
                "look-3": 3,
                "look-4": 4,
                calm: 3,
                unsaved: 2
            };
            if (state in looks) {
                const index = looks[state];
                menu.keyed = true;
                menu.current = index;
                menu.look(index);
                // As the page draws a look: no tooltip.
                menu.keyed = false;
                room.held = true;
                // Restart's lights held at the bottom of their cycle, where they wait a `long`.
                room.seek(index === 3 ? K.Tokens.duration.medium + K.Tokens.duration.long / 2 : 1e9);
                return;
            }
            if (state === "blocked") {
                menu.keyed = true;
                menu.current = 4;
                menu.look(4);
                menu.commit(4);
                room.held = true;
                room.seek(1e9);
                return;
            }
            if (state.startsWith("sign-") || state === "black") {
                // The sign from the tree's own splash, staged beside the drivers.
                const splash = driver.find(driver.window.contentItem, it => it.signWidth !== undefined && it.folder !== undefined);
                if (splash)
                    splash.folder = Qt.resolvedUrl("../plymouth").toString().replace("file://", "");
                menu.current = 4;
                menu.look(4);
                room.held = true;
                room.seek(1e9);
                menu.chosen = 4;
                menu.proceed(false);
                // The lit sign holds a `slow` after the room's `long`; a group goes out each `short`,
                // over `medium`, and the glass after the last. A count of groups out is caught just
                // past the last one's strike, at none of its light, before the next one starts.
                const out = state === "black" ? 1e9 : Number(state.slice(5));
                room.seek(out === 0 ? K.Tokens.duration.long + K.Tokens.duration.slow / 2 : out > 5 ? out : K.Tokens.duration.long + K.Tokens.duration.slow + K.Tokens.duration.short * out + K.Tokens.duration.medium * 0.55);
                return;
            }
            // The keyboard moved onto Shut down, its look played out; held, the tile half filled
            // and the room half way into the hold's dusk.
            menu.keyed = true;
            menu.current = 4;
            menu.look(4);
            room.held = true;
            room.seek(1e9);
            if (state !== "held")
                return;
            const tile = driver.find(menu, it => it.committed !== undefined && it.name === "Shut down");
            tile.preview = "pressed";
            tile.hold = 0.5;
            menu.holding = 4;
            room.hold(4);
            room.seek(K.Tokens.duration.hold / 2);
        }
    }

    // A day picked once the card has settled on today: the third of home's week, or 1 November in
    // the month. The card's opening puts it back on today, its weather on today too, and a slow
    // frame opens it late, so the pose waits for that rather than for a time.
    property Timer clockPose: Timer {
        property int tries: 0

        interval: 50
        repeat: true
        onTriggered: {
            const popup = driver.find(driver.window.contentItem, it => typeof it.land === "function" && it.weatherDay !== undefined);
            const today = Time.state.today?.date ?? "";
            if (!popup || today === "" || popup.selected !== today) {
                if (++tries === 100) {
                    stop();
                    console.warn(popup ? "shot: the clock card never settled on today" : "shot: no clock popup found");
                }
                return;
            }
            stop();
            if (driver.state === "day")
                popup.weatherDay = 2;
            else
                popup.land("2026-11-01");
            // The wait starts again from the pose, so its move is never caught mid-way.
            driver.capture.start();
        }
    }

    // The weather view's source line under the pointer or with the keyboard on it, once the view
    // has shown it: the forecast's, the control that gives way in the view's foot (`credit-`), or
    // the warnings' beside it, which holds MeteoAlarm's disclaimer (`warnings-`).
    property Timer creditPose: Timer {
        property int tries: 0

        interval: 50
        repeat: true
        onTriggered: {
            const warnings = driver.state.startsWith("warnings-");
            const credit = driver.find(driver.window.contentItem, it => it.activated !== undefined && it.preview !== undefined && Boolean(it.parent?.parent?.yields) && (it.parent.parent.yields === it.parent) !== warnings);
            if (!credit || !credit.visible) {
                if (++tries === 100) {
                    stop();
                    console.warn("shot: no weather source line found");
                }
                return;
            }
            stop();
            if (driver.state.endsWith("-hover"))
                credit.preview = "hovered";
            else
                credit.forceActiveFocus(Qt.TabFocusReason);
            driver.capture.start();
        }
    }

    // The open panel closed, as its keybind closes it, with what it opened still showing. The
    // shot's wait starts here, so it can't catch the panel before it starts to close.
    property Timer closeLater: Timer {
        interval: 400
        onTriggered: {
            Panels.current = "";
            driver.capture.start();
        }
    }

    // A radio tab's form or a row leaving, once the panel has opened, through what WifiList.qml
    // and BluetoothList.qml expose.
    property Timer radioPose: Timer {
        interval: 900
        onTriggered: {
            const content = driver.window.contentItem;
            const wifi = driver.find(content, it => it.trying !== undefined && it.pending !== undefined);
            const bluetooth = driver.find(content, it => it.prompt !== undefined && it.pending !== undefined && it.trying === undefined);
            if (!wifi || !bluetooth) {
                console.warn("shot: no Wi-Fi or Bluetooth tab found");
                return;
            }
            const jbl = Bt.devices.find(device => device.name === "JBL Flip 6");
            if (driver.state === "wifi-form" || driver.state === "wifi-error") {
                wifi.open("Omoide Yokocho", driver.state === "wifi-error" ? "Wrong password" : "");
                typing.start();
            }
            if (driver.state === "wifi-scan") {
                const by = name => Net.networks.find(network => network.name === name);
                by("Kabukicho Free Wi-Fi").signalStrength = 0.9;
                Net.networks = [...Net.networks.filter(network => network.name !== "7SPOT"), Net.network("Tsutaya Wi-Fi", 0.6, false, false, true)];
                driver.measure("scan update");
            }
            if (driver.state === "wifi-leaving") {
                Net.networks = Net.networks.filter(network => network.name !== "7SPOT");
                holdLeave.start();
            }
            if (driver.state === "bluetooth-unnamed")
                bluetooth.list.positionViewAtEnd();
            if (driver.state === "bluetooth-unnamed-open") {
                Bt.setShowUnnamed(true);
                drawerPose.list = bluetooth.list;
                drawerPose.start();
            }
            if (driver.state === "bluetooth-scan") {
                const found = ["Bose QC45", "AirPods Pro", "Galaxy Buds2", "Sonos Roam", "Kindle", "Apple Watch"].map(name => Bt.device(name, "audio-headphones", false, false, -1));
                const rssi = Object.assign({}, Bt.rssi);
                found.forEach((device, n) => rssi[device.dbusPath] = -40 - n);
                Bt.rssi = rssi;
                Bt.devices = [...Bt.devices, ...found];
            }
            if (driver.state === "bluetooth-form")
                bluetooth.open(jbl);
            if (driver.state === "bluetooth-code") {
                Bt.pairing = [jbl.dbusPath];
                Bt.prompt = {
                    id: 1,
                    kind: "display-passkey",
                    device: jbl.dbusPath,
                    name: jbl.name,
                    code: "482913",
                    entered: null
                };
            }
        }
    }

    // The frame times while something animates, logged as `what`: each frame's distance from the
    // last, the first one's included. The scan pose measures the panel opening too, to set the
    // update's against.
    property var frames: []
    property string measuring: ""

    function measure(what: string): void {
        driver.measuring = what;
        driver.frames = [Date.now()];
        frameLog.restart();
    }

    property Connections frameTimes: Connections {
        target: driver.frames.length > 0 && frameLog.running ? driver.window : null

        function onFrameSwapped(): void {
            driver.frames.push(Date.now());
        }
    }
    property Timer frameLog: Timer {
        interval: K.Tokens.duration.slow
        onTriggered: {
            const gaps = driver.frames.slice(1).map((t, i) => t - driver.frames[i]);
            const mean = gaps.reduce((a, b) => a + b, 0) / Math.max(1, gaps.length);
            console.log(`shot: ${driver.measuring}, ${gaps.length} frames, mean ${mean.toFixed(1)} ms, longest ${Math.max(0, ...gaps)} ms`);
        }
    }

    // The leaving row held half-way out, watched for as the view removes it on its next frame,
    // which llvmpipe can take a while to draw.
    property int leaveWatch: 0
    // The open drawer scrolled into view once it has opened, as the person would scroll to it.
    property Timer drawerPose: Timer {
        property var list: null

        interval: 600
        onTriggered: list.positionViewAtEnd()
    }

    property Timer holdLeave: Timer {
        interval: 16
        repeat: true
        onTriggered: {
            const row = driver.find(driver.window.contentItem, it => it.leaving === true);
            if (row) {
                // Held where the leave is half done, whenever the watch first saw it.
                row.leaveAnimation.pause();
                row.grow = 0.5;
                row.opacity = 0.5;
                stop();
            } else if (++driver.leaveWatch > 200) {
                console.warn("shot: no leaving row found");
                stop();
            }
        }
    }

    // The Keyboard tab's scroll at its end once the problem under the well shows, as the person
    // would scroll down to read it.
    property Timer scrollToEnd: Timer {
        property var tab: null

        interval: 300
        onTriggered: {
            const scroll = driver.find(tab, it => it.travel !== undefined && it.contentY !== undefined);
            if (scroll)
                scroll.contentY = scroll.travel;
            else
                console.warn("shot: no keyboard scroll found");
        }
    }

    // The Keyboard tab in its state once it has read its layouts, through what KeyboardList.qml
    // exposes.
    property Timer keyboardPose: Timer {
        interval: 300
        onTriggered: {
            const tab = driver.find(driver.window.contentItem, it => it.dragFrom !== undefined && it.explaining !== undefined);
            if (!tab) {
                console.warn("shot: no keyboard tab found");
                return;
            }
            if (driver.state === "keyboard-tooltip")
                tab.explaining = true;
            if (driver.state === "keyboard-hint") {
                const button = driver.find(tab, it => it.label === "Add a language" && it.icon !== undefined);
                if (button)
                    button.focused = true;
                else
                    console.warn("shot: no Add a language button found");
                tab.problem = "The keyboard layouts weren't changed: Hyprland didn't answer in time, so the old order stays until the next reload of the keymap.";
                scrollToEnd.tab = tab;
                scrollToEnd.start();
            }
            if (driver.state === "keyboard-drag") {
                tab.dragFrom = 1;
                tab.dropAt = 0;
                tab.dragOffset = -K.Tokens.space.s32;
            }
            if (driver.state === "keyboard-add") {
                tab.adding = true;
                typing.start();
            }
        }
    }

    // A query typed into the add view's search once it has entered the layouts app, or a password
    // into the Wi-Fi form, its caret stopped: llvmpipe takes about 400 ms to draw a frame of the
    // add view at 1.5×, so a blinking caret leaves the window no quiet 300 ms to be shot in.
    property Timer typing: Timer {
        interval: 300
        onTriggered: {
            const wifi = driver.state.startsWith("wifi");
            const placeholder = wifi ? "Password" : "Search languages and layouts";
            const field = driver.find(driver.window.contentItem, it => it.placeholder === placeholder && it.cursorPosition !== undefined && it.visible);
            if (!field) {
                console.warn(`shot: no field "${placeholder}" found`);
                return;
            }
            field.text = wifi ? "hunter22" : "germ";
            const input = driver.find(field, it => it.cursorVisible !== undefined);
            if (input)
                input.cursorVisible = false;
        }
    }

    // The default device, the headset's mode, the levels and the apps an audio state shows, set
    // before the frame exists; the bar's mute pill and now playing read the same.
    function audioSample(): void {
        const state = driver.state;
        // A state's Input tab, `STATE-input`, shows the same devices.
        const devices = state.endsWith("-input") ? state.slice(0, -6) : state;
        if (["calls", "music"].includes(devices))
            Audio.pickDefault(Audio.headphones.name);
        if (devices === "music")
            Audio.headsetMode = "music";
        if (devices === "usb")
            Audio.pickDefault(Audio.usbOut.name);
        if (devices === "nomic")
            Audio.pickDefault(Audio.screen.name);
        if (devices === "nooutput")
            Audio.sinks = [];
        if (devices === "noinput")
            Audio.sources = [];
        if (["input", "usb-input", "recording"].includes(state))
            Audio.inputApps = [Audio.discord];
        if (state === "muted") {
            Audio.muted = true;
            Audio.inputMuted = true;
        }
        if (state === "paused")
            Players.spotify.isPlaying = false;
        if (state === "short")
            driver.screen.height = driver.shortScreen;
    }

    // The Audio panel on the tab its state shows, its meter held as the mockup's still one is: a
    // live peak has fallen back to the level by the time the window is quiet enough to shoot.
    function audioTab(root: Item): void {
        const view = driver.find(root, it => it.meterPeak !== undefined && it.metering !== undefined);
        if (view) {
            view.metering = false;
            view.meterPeak = 0.68;
        }
        const tab = driver.state === "input" || driver.state.endsWith("-input") ? 1 : driver.state === "options" ? 2 : 0;
        if (tab === 0)
            return;
        const panel = driver.find(root, it => it.playsTo !== undefined && it.tab !== undefined);
        if (panel)
            panel.tab = tab;
        else
            console.warn("shot: no Audio panel found");
    }

    // The cities, the reading and the view a clock state shows, set before the frame exists.
    function clockSample(): void {
        const state = driver.state;
        const count = state.startsWith("cities-") ? Number(state.slice(7)) : state === "empty" ? 0 : 4;
        Time.clocks = state === "long" ? [5, 4, 0, 1].map(i => Time.zones[i]) : Time.zones.slice(0, count);
        Weather.shown = {
            aged: "aged",
            offline: "no connection",
            nocity: "no city",
            empty: "no city"
        }[state] ?? "reading";
        if (["weather", "day", "city", "unreachable", "long-warning"].includes(state) || state.startsWith("credit-") || state.startsWith("warnings-")) {
            Time.view = "weather";
            Time.whose = ({
                    city: "Africa/Cairo",
                    unreachable: "Atlantic/Reykjavik",
                    "long-warning": "America/Los_Angeles"
                })[state] ?? "home";
        }
    }

    Component.onCompleted: {
        K.Tokens.mode = driver.args[0] === "light" ? "light" : "dark";
        Hypr.focusedScreen = driver.screen;
        Panels.screen = driver.screen;
        // A screen short enough that the Keyboard tab scrolls, its toolbar past the scroll's foot.
        if (driver.panel === "controlcenter" && driver.state === "keyboard-hint")
            driver.screen.height = driver.shortScreen;
        if (driver.panel === "clock")
            driver.clockSample();
        if (driver.panel === "sysmon")
            driver.sysmonSample();
        if (driver.panel === "audio" || driver.panel === "bar")
            driver.audioSample();
        // Glasses of water at its stop, before the frame exists, so no row is drawn twice.
        if (driver.panel === "counters" && driver.state === "stop")
            Counters.list = Counters.list.map(c => c.stop > 0 ? Object.assign({}, c, {
                    value: c.stop
                }) : c);
        // Coffee's long name, or that name translated, as the mockups' stand-in translation writes it.
        if (driver.panel === "counters" && (driver.state === "long" || driver.state === "translated"))
            Counters.list = Counters.list.map(c => c.id === 1 ? Object.assign({}, c, {
                    name: driver.state === "long" ? "Times I reached for the phone before getting out of bed this week" : "Tíméš Í réáçhéd för thé phöñé béföré géttíñg öüt öf béd thíš wéék Tíméš Í réáçhéd för thé phöñé"
                }) : c);
        // Twelve counters, the mockup's eight more after the four.
        if (driver.panel === "counters" && driver.state === "many")
            Counters.list = Counters.list.concat(["Steps upstairs", "Pomodoros", "Books this year", "Bugs fixed", "Walks", "Calls home", "Stretches", "Plants watered"].map((name, index) => ({
                        id: 5 + index,
                        name: name,
                        value: (index * 7) % 23,
                        stop: 0,
                        rule: "",
                        next: 0,
                        detail: ""
                    })));
        if (driver.panel === "counters" && driver.state === "none")
            Counters.list = [];
        if (driver.panel === "wallpaper" && driver.state === "settings")
            Wallpapers.openSettings = true;
        // A scan that has found nothing yet, its skeleton rows with the room to show: emptied
        // before the frame exists, so no row is made and torn down again.
        if (driver.panel === "controlcenter" && driver.state === "scanning")
            Net.networks = [];
        if (driver.panel === "controlcenter" && driver.state === "proxy-lan-off")
            Proxy.allowLocalNetwork = false;
        if (driver.panel === "controlcenter" && driver.state === "proxy-openvpn")
            Proxy.openvpn = true;
        // Every one unread, so the peek has more than its three cards.
        if (driver.panel === "notifications" && driver.state === "peek")
            Notifs.unread = Notifs.history.slice();
        // Emptied before the frame exists, so no card is made and torn down again.
        if ((driver.panel === "notifications" && driver.state === "panel-empty") || (driver.panel === "bar" && (driver.state === "nobell" || driver.state === "dnd-empty")))
            Notifs.clear();
        if (driver.panel === "notifications" && driver.state === "panel-read")
            Notifs.unread = [];
        if ((driver.panel === "notifications" && driver.state === "panel-dnd") || (driver.panel === "bar" && (driver.state === "dnd" || driver.state === "dnd-empty")))
            Notifs.dndReason = "sharing";
        if (driver.panel === "bar" && driver.state === "preview") {
            Preview.branch = "feature/issue-228-live-preview";
            Preview.commit = "1a2b3c4";
            Preview.since = new Date(2026, 9, 27, 20, 15).getTime();
            Preview.active = true;
        }
        if (driver.panel === "bar" && driver.state.startsWith("marks-")) {
            const marks = driver.state.slice(6);
            Settings.workspaceMarks = marks === "current" ? "numbers" : marks;
            Settings.workspaceOnlyCurrent = marks === "current";
        }
        if (driver.panel === "bar" && driver.state === "urgent")
            Hyprland.spaces = Hyprland.spaces.map(space => Object.assign({}, space, {
                    urgent: space.id === 3 || space.id === 11
                }));
        const wide = driver.panel === "bar" ? driver.state === "more" ? 1024 : parseInt(driver.state, 10) : NaN;
        if (wide > 0) {
            driver.screen.width = wide;
            driver.screen.height = driver.state === "more" ? driver.shortScreen : K.Tokens.size.bar * 2;
            Preview.branch = "feature/issue-228-live-preview";
            Preview.active = true;
        }
        const layout = driver.panel === "bar" ? driver.state.split("-").pop() : "";
        if (["floating", "islands"].includes(layout))
            Settings.barLayout = layout;
        Hypr.fullscreen = driver.panel === "bar" && driver.state.startsWith("fullscreen");
        // Now playing with its song, as its mockup draws it, with no recording: a long title, or
        // the recording's pill beside it, leaves the title too little room and folds the words.
        if (driver.panel === "playersmenu" || (driver.panel === "bar" && ["playing", "hover-playing", "paused"].includes(driver.state))) {
            Hyprland.activeToplevel.title = "Notes";
            Recorder.state = "idle";
        }
        driver.frame = driver.frameComponent.createObject(null);
        driver.window = driver.windowOf(driver.frame);
        if (!driver.window) {
            console.error("shot: the frame has no window");
            Qt.exit(1);
            return;
        }
        driver.wallpaper.createObject(driver.window.contentItem);
        if (driver.panel === "bar" && /^(maximised|fullscreen)/.test(driver.state))
            driver.filler.createObject(driver.window.contentItem);
        driver.capture.window = driver.window;
        driver.open.start();
    }
}
