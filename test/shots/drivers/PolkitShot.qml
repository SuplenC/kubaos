import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.modules.polkit

// The polkit dialog over the wallpaper, asking for a password.
//
//   qml PolkitShot.qml -- MODE OUT [STATE]
//
// STATE: "" (asking), code (PAM asks for something else), checking (PAM has the answer), failed (the
// password was wrong); and with a security key's fingerprint reader: touch (it waits for a finger),
// reader (PAM asks for the password, the miss read), unknown (a finger it doesn't know), pin (its
// PIN typed, it waits for a touch), again (the password was wrong, and it waits for a finger again).
QtObject {
    id: driver

    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property ShellScreen screen: ShellScreen {}
    property var agent: null

    property Component polkit: Component {
        Polkit {}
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

    property Capture capture: Capture {
        path: driver.args[1]
    }

    property Timer shown: Timer {
        interval: 200
        onTriggered: {
            const window = driver.windowOf(driver.agent);
            if (!window) {
                console.error("shot: the polkit agent has no window");
                Qt.exit(1);
                return;
            }
            driver.play(driver.agent.flow, driver.args[2] ?? "");
            driver.wallpaper.createObject(window.contentItem);
            driver.capture.window = window;
            driver.capture.start();
        }
    }

    // Brings `flow` to `state` by what PAM says on the way there.
    function play(flow: QtObject, state: string): void {
        const cue = words => {
            flow.isResponseRequired = false;
            flow.inputPrompt = "";
            flow.supplementaryMessage = words;
        };
        const ask = prompt => {
            flow.inputPrompt = prompt;
            flow.isResponseRequired = true;
        };
        switch (state) {
        case "code":
            ask("Verification code: ");
            break;
        case "checking":
            cue("");
            break;
        case "failed":
            flow.failed = true;
            break;
        case "again":
            cue("Touch the fingerprint sensor");
            ask("Password: ");
            driver.agent.respond();
            flow.isResponseRequired = false;
            flow.failed = true;
            flow.authenticationFailed();
            break;
        case "touch":
            cue("Touch the fingerprint sensor");
            break;
        case "reader":
            cue("Touch the fingerprint sensor");
            ask("Password: ");
            driver.agent.respond();
            ask("Password: ");
            break;
        case "unknown":
            cue("Touch the fingerprint sensor");
            ask("Password: ");
            break;
        case "pin":
            cue("Touch the fingerprint sensor");
            ask("Please enter the PIN: ");
            driver.agent.respond();
            cue("Touch the key to confirm the PIN");
            break;
        }
    }

    function windowOf(scope: QtObject): var {
        for (const o of scope.data)
            if (o && o.contentItem !== undefined)
                return o;
        return null;
    }

    Component.onCompleted: {
        K.Tokens.mode = driver.args[0] === "light" ? "light" : "dark";
        Hypr.focusedScreen = driver.screen;
        driver.agent = driver.polkit.createObject(null);
        driver.shown.start();
    }
}
