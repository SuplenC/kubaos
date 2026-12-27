import QtQuick
import QtTest
import "../../config/quickshell/modules/audio" as Module

// A tab picked while the keyboard is on one of the tab's own controls: the keyboard leaves the
// body as it hides, so no key reaches an unseen app's slider or the balance, and 1 to 3 still pick.
TestCase {
    id: suite

    name: "AudioTabs"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 500
    // design-allow(size): a test's fixture, not a design value.
    height: 1000
    visible: true

    Component {
        id: viewOf

        Module.AudioView {
            id: view

            // design-allow(size): a test's fixture, not a design value.
            tallest: 1000
            hasOutput: true
            level: 0.62
            subtitle: "Spotify has the floor"
            // The tab picked, kept as the panel keeps it.
            onTabPicked: index => view.tab = index
        }
    }

    SignalSpy {
        id: appMoves

        signalName: "appMoved"
    }

    SignalSpy {
        id: appMutes

        signalName: "appMuteToggled"
    }

    SignalSpy {
        id: balanceMoves

        signalName: "balanceMoved"
    }

    function app(key, name, level) {
        return {
            key: key,
            name: name,
            source: "",
            picker: {
                options: ["Default"],
                icons: [""],
                picks: [""],
                picked: 0
            },
            level: level,
            muted: false,
            device: ""
        };
    }

    function find(item, test) {
        for (let i = 0; i < item.children.length; i++) {
            const kid = item.children[i];
            if (test(kid))
                return kid;
            const found = suite.find(kid, test);
            if (found)
                return found;
        }
        return null;
    }

    function made() {
        const view = createTemporaryObject(viewOf, suite, {
            width: suite.width,
            playing: [suite.app(11, "Spotify", 0.5)]
        });
        for (const spy of [appMoves, appMutes, balanceMoves]) {
            spy.clear();
            spy.target = view;
        }
        return view;
    }

    function appSlider(view) {
        const row = suite.find(view, it => it.pickerState !== undefined);
        return suite.find(row, it => it.labelShown !== undefined && it.iconPresses !== undefined);
    }

    function balance(view) {
        return suite.find(view, it => it.labelShown !== undefined && it.knob === true);
    }

    function micSlider(view) {
        return suite.find(view, it => it.labelShown !== undefined && it.toggleLabel === "Mute the mic");
    }

    function pressedOnAfter() {
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Home);
        keyClick(Qt.Key_Space);
        compare(appMoves.count, 0);
        compare(appMutes.count, 0);
        compare(balanceMoves.count, 0);
    }

    function test_a_tab_picked_by_key_takes_the_keyboard_off_an_apps_slider() {
        const view = suite.made();
        const slider = suite.appSlider(view);
        slider.forceActiveFocus();
        keyClick(Qt.Key_3);
        compare(view.tab, 2);
        verify(!slider.activeFocus);
        suite.pressedOnAfter();
        keyClick(Qt.Key_2);
        compare(view.tab, 1);
    }

    function test_a_tab_picked_by_key_takes_the_keyboard_off_the_balance() {
        const view = suite.made();
        const knob = suite.balance(view);
        knob.forceActiveFocus();
        keyClick(Qt.Key_3);
        verify(!knob.activeFocus);
        suite.pressedOnAfter();
        keyClick(Qt.Key_2);
        compare(view.tab, 1);
    }

    function test_a_tab_pressed_takes_the_keyboard_off_an_apps_slider() {
        const view = suite.made();
        const slider = suite.appSlider(view);
        slider.forceActiveFocus();
        const tabs = suite.find(view, it => it.labels !== undefined && it.off !== undefined && it.labels.includes("Options"));
        // What a press on the Options tab sends.
        tabs.picked(2);
        compare(view.tab, 2);
        verify(!slider.activeFocus);
        suite.pressedOnAfter();
        keyClick(Qt.Key_1);
        compare(view.tab, 0);
    }

    // Music mode turns the mic's slider off under the keyboard: the keyboard waits on the panel,
    // where 1 to 3 still pick.
    function test_the_mic_turned_off_under_the_keyboard_leaves_it_on_the_panel() {
        const view = suite.made();
        const mic = suite.micSlider(view);
        mic.forceActiveFocus();
        verify(mic.activeFocus);
        view.inputOff = true;
        view.micGone = true;
        tryVerify(() => view.activeFocus);
        keyClick(Qt.Key_3);
        compare(view.tab, 2);
    }

    // The Input tab hides while the keyboard is away from the panel, as when its window has none:
    // the keyboard comes back to the item its scope remembers, and that is not the hidden app's
    // slider, so Right moves no level.
    function test_a_tab_hidden_while_the_keyboard_is_away_keeps_no_slider_focused() {
        const host = createTemporaryObject(awayOf, suite);
        const view = viewOf.createObject(host.scope, {
            width: suite.width,
            tab: 1,
            recording: [suite.app(12, "Discord", 0.5)]
        });
        for (const spy of [appMoves, appMutes, balanceMoves]) {
            spy.clear();
            spy.target = view;
        }
        const slider = suite.appSlider(view);
        slider.forceActiveFocus();
        verify(slider.activeFocus);
        host.elsewhere.forceActiveFocus();
        verify(!slider.activeFocus);
        view.inputOff = true;
        host.scope.forceActiveFocus();
        wait(0);
        verify(!slider.activeFocus);
        keyClick(Qt.Key_Right);
        compare(appMoves.count, 0);
        // The view goes before its host, as a panel goes before its window.
        view.destroy();
        wait(0);
    }

    // A scope for the panel, which remembers its focused item, and somewhere else for the keyboard.
    Component {
        id: awayOf

        Item {
            readonly property alias scope: scope
            readonly property alias elsewhere: elsewhere

            anchors.fill: parent

            FocusScope {
                id: scope

                anchors.fill: parent
            }

            Item {
                id: elsewhere
            }
        }
    }
}
