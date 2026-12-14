import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.settings
import qs.modules.menu

// The Command menu on a 1920×1080 screen over a plain backdrop, put in a state through its own
// calls (what `kotodama open` and Ctrl+K reach), not key events, which a headless window gets
// only once it has focus.
//
//   qml MenuShot.qml -- MODE OUT STATE
//
// STATE: typed ("fi" typed), actions (then the Action panel open), actions-long (the Action panel
// with more Actions than the panel has room for), pushed (a list View pushed, held where its slide
// starts, at full opacity), form-long (a form View with more fields than the body has room for),
// actions-end (the same, the keys on its last Action), form-scrolled (the long form, the keys on
// its last field), initial ("krita" typed: an app with no icon, shown by its initial on its row's
// tile and the pane's), unavailable ("suspend" typed: a Result that can't run), empty (nothing
// matches), narrow (on a 1280×800 screen, with no pane), jobs (two jobs running under the field),
// intro (in an app, its intro card over its Items), form, detail and progress (those Views),
// confirm (an Action asking first in the footer), failed (why one failed, beside the problems),
// toast (what Forget just did).
QtObject {
    id: driver

    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property string state: driver.args[2] ?? "typed"
    readonly property bool narrow: driver.state === "narrow"
    readonly property ShellScreen screen: ShellScreen {
        // design-allow(size): a Full HD screen's resolution, or a small laptop's.
        width: driver.narrow ? 1280 : 1920
        // design-allow(size): a Full HD screen's resolution, or a small laptop's.
        height: driver.narrow ? 800 : 1080
    }
    readonly property var queries: ({
            initial: "krita",
            unavailable: "suspend",
            empty: "fiq"
        })
    property var menu: null

    property Component menuComponent: Component {
        Menu {}
    }

    property Component backdrop: Component {
        Rectangle {
            z: -1
            anchors.fill: parent
            color: K.Tokens.color.surface_container
        }
    }

    property Capture capture: Capture {
        path: driver.args[1]
    }

    // Twenty Actions: more than the Action panel has room for on any screen.
    readonly property var manyActions: Array.from({
            length: 20
        }, (_, n) => ({
                title: n === 0 ? "Open" : `Action ${n + 1}`,
                group: n < 12 ? "" : "kubaos",
                shortcut: n === 1 ? "ctrl+enter" : ""
            }))

    // Twelve fields: more than the body has room for on a Full HD screen.
    readonly property var manyFields: Array.from({
            length: 12
        }, (_, n) => n % 4 === 3 ? {
                label: `Option ${n + 1}`,
                kind: "checkbox",
                value: n % 8 === 3
            } : {
                label: `Field ${n + 1}`,
                kind: "text",
                placeholder: "Type here",
                value: ""
            })

    // A form's fields as a View sends them: a name, where it goes, a choice and an option.
    readonly property var fields: [
        {
            label: "Name",
            kind: "text",
            placeholder: "Type here",
            value: ""
        },
        {
            label: "Folder",
            kind: "text",
            placeholder: "~/Projects",
            value: "~/Projects/kubaos"
        },
        {
            label: "Kind",
            kind: "select",
            options: ["Rust", "QML", "Nix", "Shell", "Lua"].map(name => ({
                        label: name,
                        value: name
                    })),
            value: "Rust"
        },
        {
            label: "Open it when done",
            kind: "checkbox",
            value: true
        },
        {
            label: "Token",
            kind: "text",
            placeholder: "Pasted from the site",
            secret: true,
            value: "hunter22"
        }
    ]

    // What the Daemon would say in the state, as `KotodamaSearch` holds it.
    function say(search: var): void {
        if (driver.state === "jobs") {
            // A spinner turning would hold the shot open.
            Settings.menuMotion = "fades";
            search.jobs = [
                {
                    title: "Update",
                    state: "running",
                    progress: 0.42,
                    message: "Fetching 12 of 28"
                },
                {
                    title: "Index the disk",
                    state: "running",
                    progress: -1,
                    message: "~/Projects"
                }
            ];
        } else if (driver.state === "intro") {
            driver.menu.show("");
            search.introAbout = "Adds a keyboard layout to the ones you switch between.";
            search.introExamples = [
                {
                    query: "german",
                    result: "German, and its variants"
                },
                {
                    query: "pl",
                    result: "Polish"
                }
            ];
            search.scope = "layout";
        } else if (driver.state === "form") {
            search.push({
                kind: "form",
                title: "New project",
                fields: driver.fields,
                submit: "Create"
            });
        } else if (driver.state === "detail") {
            search.push({
                kind: "detail",
                title: "Firefox",
                markdown: "# Firefox 148.0\n\nA fast, private browser from Mozilla.\n\nInstalled from the Ubuntu archive. Updates come with the system's.",
                metadata: [
                    {
                        label: "Version",
                        value: "148.0"
                    },
                    {
                        label: "Size",
                        value: "312 MB"
                    }
                ]
            });
        } else if (driver.state === "progress") {
            search.push({
                kind: "progress",
                title: "Update",
                job: {
                    title: "Update",
                    state: "running",
                    progress: 0.42,
                    message: "Fetching 12 of 28"
                }
            });
        } else if (driver.state === "confirm") {
            search.confirming = "Power off? ↵ Confirm · Esc Cancel";
        } else if (driver.state === "failed") {
            driver.menu.failure = "Firefox: it exited with code 1";
            search.problems = 2;
        } else if (driver.state === "toast") {
            search.toast = "Forgot Files";
        }
    }

    property Timer typed: Timer {
        interval: 300
        onTriggered: {
            driver.say(driver.menu.engine);
            if (driver.state === "actions-long" || driver.state === "actions-end")
                driver.menu.engine.rowActions = driver.manyActions;
            if (driver.state.startsWith("actions"))
                driver.menu.openActions();
            if (driver.state === "pushed") {
                driver.menu.engine.push({
                    kind: "list",
                    filter: ""
                }, driver.menu.engine.results);
                holdSlide.start();
            }
            if (driver.state === "form-long" || driver.state === "form-scrolled")
                driver.menu.engine.push({
                    kind: "form",
                    fields: driver.manyFields,
                    submit: "Save"
                });
            if (driver.state === "form-scrolled" || driver.state === "actions-end")
                toLast.start();
            driver.capture.start();
        }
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

    // The keys on the last field of the form, as Shift+Tab from the first takes them there, or on
    // the last Action, once the View or the Action panel has laid out. The shot waits from here
    // for the scroll that follows.
    property Timer toLast: Timer {
        interval: K.Tokens.duration.medium * 2
        onTriggered: {
            const content = driver.menu.contentItem;
            if (driver.state === "actions-end") {
                const panel = driver.find(content, it => it.maxHeight !== undefined && typeof it.reveal === "function");
                if (panel)
                    panel.current = driver.manyActions.length - 1;
                else
                    console.warn("shot: no Action panel found");
            } else {
                const form = driver.find(content, it => typeof it.takeFirst === "function" && it.fields !== undefined);
                if (form)
                    form.move(-1);
                else
                    console.warn("shot: no form found");
            }
            driver.capture.start();
        }
    }

    // Once the push's slide is over, the body is put back where it starts: a View's first frame,
    // held for the shot.
    property Timer holdSlide: Timer {
        interval: K.Tokens.duration.medium * 2
        onTriggered: {
            driver.menu.slide = driver.menu.viewTravel;
            driver.menu.settle = 1;
        }
    }

    Component.onCompleted: {
        K.Tokens.mode = driver.args[0] === "light" ? "light" : "dark";
        Hypr.focusedScreen = driver.screen;
        driver.menu = driver.menuComponent.createObject(null);
        driver.backdrop.createObject(driver.menu.contentItem);
        driver.capture.window = driver.menu;
        driver.menu.show(driver.queries[driver.state] ?? "fi");
        driver.typed.start();
    }
}
