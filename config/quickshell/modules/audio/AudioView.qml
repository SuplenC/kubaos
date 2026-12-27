pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The Audio panel's inside, laid out on `PanelPage` with no service behind it: `AudioPanel` feeds
// it PipeWire's state, and the specimen the mockup's samples. From the top: the output's slider,
// which boosts to 150% holding at 100%, and the mic's, each one's icon muting it; the mic's live
// Meter; the Device card, the default device for both sides, a Bluetooth headset's Calls and Music,
// each saying in its tooltip what it means, and its codec; then Output, Input and Options over the
// picked tab's cards, where each side, then each app, may take another device. Each picker is a
// plain `{ options, icons, picks, picked, placeholder, disabled }` (`panel.js`); a pick says the
// index. 1 to 3 pick a tab from anywhere in the panel.
K.PanelPage {
    id: root

    // The output's level, 0 to `boost`, and the mic's, 0 to 1.
    property real level: 0
    readonly property real boost: 1.5
    property bool outputMuted: false
    property string outputIcon: "volume_up"
    // Whether any device plays: with none, the output's controls are off.
    property bool hasOutput: true
    property real inputLevel: 0
    property bool inputMuted: false
    // No mic to hear, or a headset's own in Music mode: the mic's slider and its meter are off.
    property bool micGone: false
    // The meter: live while the panel shows, else still at `meterLevel` with its peak tick.
    property bool metering: false
    property real meterLevel: 0
    property real meterPeak: -1

    // The default device's picker; its tooltip's words (the link, and a headset's codec), shown.
    property var defaultPicker: ({})
    property string link: ""
    property bool linkShown: false
    // A Bluetooth default's mode, "calls" or "music", else ""; the mode whose tooltip is shown.
    property string mode: ""
    property string modeTip: ""
    // The headset's codecs in its mode, best first, each with what it is good for, and the one
    // picked.
    property var codecs: []
    property var codecWords: []
    property int codec: 0
    // A sample's: the default's Select, or the codec's, drawn open.
    property bool defaultOpen: false
    property bool codecOpen: false

    property int tab: 0
    // Input off: the mic is a headset's own in Music mode.
    property bool inputOff: false
    property var outputPicker: ({})
    property var inputPicker: ({})
    // From -1 (left) to 1 (right).
    property real balance: 0
    // Each app `{ name, source, picker, level, muted }`, its `picker` an app's (`panel.js`).
    property var playing: []
    property var recording: []
    property bool noise: false
    property bool echo: false
    property bool takeover: false
    // A sample's: the output's slider lit, as the keyboard lands on it; the first app's picker lit
    // or open ("lit", "open").
    property bool landed: false
    property string appPicker: ""
    // A sample's: every control drawn under the pointer at once, as the states table's lit cell.
    property bool pointed: false
    // A sample's: the picked tab's cards held clear, as they start to fade in from another tab.
    property bool tabArriving: false
    // How far the picked tab's cards have faded in, 0 to 1: a pick fades the new ones in.
    property real cardsShown: 1
    // What its floating cards' glass blurs: the panel under them. They float on the window's
    // content item, outside it, so none blurs itself; with no window they lie in place.
    readonly property Item glassBehind: root.Window.window ? root : null

    signal outputMoved(real level)
    signal outputMuteToggled
    signal inputMoved(real level)
    signal inputMuteToggled
    signal defaultPicked(int index)
    signal modePicked(string mode)
    signal codecPicked(int index)
    signal tabPicked(int index)
    signal sidePicked(bool input, int index)
    signal balanceMoved(real balance)
    signal appPicked(bool input, int app, int index)
    signal appMoved(bool input, int app, real level)
    signal appMuteToggled(bool input, int app)
    signal switchToggled(string name, bool on)

    // Where the keyboard lands as the panel opens: on the output's slider, lit, when a key opened
    // it; on the panel itself when the pointer did, so nothing is lit until the first Tab or arrow
    // takes it to the slider.
    function land(byKey: bool): void {
        if (byKey)
            output.forceActiveFocus();
        else
            root.forceActiveFocus();
    }

    // Whether a tab's body shows: Output, Input, Input in Music mode or Options.
    function shows(body: Item): bool {
        if (body === outputBody)
            return root.tab === 0;
        if (body === inputBody)
            return root.tab === 1 && !root.inputOff;
        if (body === musicBody)
            return root.tab === 1 && root.inputOff;
        return root.tab === 2;
    }

    // A body hidden only goes invisible, and an invisible item keeps the keyboard: an app's slider
    // or the balance left focused would still take a key, unseen, and change a real level. So the
    // keyboard leaves a body as it hides, for `to`.
    function leaveHidden(to: Item): void {
        for (let item = root.Window.activeFocusItem; item && item !== root; item = item.parent) {
            if ([outputBody, inputBody, musicBody, optionsBody].includes(item)) {
                if (!root.shows(item))
                    to.forceActiveFocus();
                return;
            }
        }
    }

    // While the window has no keyboard there is no focused item to move, and the one Qt remembers
    // takes the keyboard again as it comes back: a body that hid meanwhile is left then.
    readonly property Item keyboardOn: root.Window.activeFocusItem

    title: qsTr("Audio")
    onTabChanged: arrival.restart()
    onInputOffChanged: root.leaveHidden(tabsRow)
    onKeyboardOnChanged: Qt.callLater(() => root.leaveHidden(tabsRow))
    Keys.onPressed: event => {
        const steps = [Qt.Key_Tab, Qt.Key_Backtab, Qt.Key_Left, Qt.Key_Right, Qt.Key_Up, Qt.Key_Down];
        if (root.activeFocus && output.enabled && steps.includes(event.key)) {
            output.forceActiveFocus(Qt.TabFocusReason);
            event.accepted = true;
            return;
        }
        const n = event.key - Qt.Key_1;
        if (n >= 0 && n < 3 && !(event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) && !(n === 1 && root.inputOff)) {
            root.tabPicked(n);
            root.leaveHidden(tabsRow);
            event.accepted = true;
        }
    }

    component Label: K.Text {
        style: K.Tokens.type.label
        color: K.Tokens.color.on_surface_variant
        maximumLines: 1
    }

    // A card of its parts, `space.s8` apart under its label: the card's body, its parts
    // `space.s16` apart as every card's are, holding the one block.
    component LabelledCard: K.Card {
        id: labelled

        property string label
        default property alias parts: column.data

        K.Stack {
            fill: true
            gap: K.Tokens.space.s16

            K.Stack {
                id: column

                fill: true
                gap: K.Tokens.space.s8

                Label {
                    text: labelled.label
                }
            }
        }
    }

    // A side's picker, or an app's, as `panel.js` makes it.
    component Picker: K.Select {
        property var from: ({})

        options: from.options ?? []
        icons: from.icons ?? []
        currentIndex: from.picked ?? -1
        placeholder: from.placeholder ?? ""
        enabled: !(from.disabled ?? false)
        behind: root.glassBehind
    }

    // The Apps card: a row per app, `space.s16` apart, or its empty line. A row lives as long as
    // its app does, by the app's `key` (its stream; a sample's apps, which have none, by their
    // place), so a new level or device reaches the row in place: the slider being dragged, an open
    // menu and the keyboard's focus stay, and an app that goes shifts no other row under the
    // pointer.
    component AppsCard: LabelledCard {
        id: apps

        property bool input: false
        property var model: []
        readonly property var keys: apps.model.map((app, i) => ({
                    key: String(app.key ?? i)
                }))
        readonly property ListModel rows: ListModel {}

        // The app a row's `key` names, and its place, which the panel's signals say.
        function at(key: string): int {
            return apps.model.findIndex((app, i) => String(app.key ?? i) === key);
        }

        label: qsTr("Apps")
        onKeysChanged: K.Keyed.apply(apps.rows, apps.keys)
        Component.onCompleted: K.Keyed.apply(apps.rows, apps.keys)

        K.Stack {
            fill: true
            gap: K.Tokens.space.s16

            K.Text {
                visible: apps.model.length === 0
                text: apps.input ? qsTr("No app is recording") : qsTr("Nothing is playing")
                color: K.Tokens.color.on_surface_variant
            }

            Repeater {
                model: apps.rows

                AppRow {
                    id: row

                    required property string key
                    readonly property int place: apps.at(row.key)

                    app: apps.model[row.place] ?? ({})
                    input: apps.input
                    pickerState: row.place === 0 ? root.appPicker : ""
                    pointed: root.pointed
                    behind: root.glassBehind
                    onPicked: pick => root.appPicked(apps.input, row.place, pick)
                    onMoved: v => root.appMoved(apps.input, row.place, v)
                    onMuteToggled: root.appMuteToggled(apps.input, row.place)
                }
            }
        }
    }

    NumberAnimation {
        id: arrival

        target: root
        property: "cardsShown"
        from: 0
        to: 1
        duration: K.Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
    }

    K.Stack {
        width: parent.width
        fill: true
        gap: K.Tokens.space.s16

        K.Stack {
            fill: true
            gap: K.Tokens.space.s8

            K.Slider {
                id: output

                enabled: root.hasOutput
                size: "Compact"
                icon: root.outputIcon
                value: root.level / root.boost
                sticky: 1 / root.boost
                number: `${Math.round(root.level * 100)}%`
                widest: "150%"
                toggled: root.outputMuted
                toggledIcon: "volume_off"
                toggledWords: qsTr("Muted")
                toggleLabel: qsTr("Mute")
                toggledLabel: qsTr("Unmute")
                focused: root.landed || activeFocus
                preview: root.pointed ? "hovered" : ""
                Accessible.name: qsTr("Volume")
                onMoved: v => root.outputMoved(v * root.boost)
                onIconActivated: root.outputMuteToggled()
            }

            K.Slider {
                enabled: !root.micGone
                // Turned off under the keyboard, it hands the keyboard up out of the panel's keys:
                // it waits on the panel instead, where 1 to 3 and the arrows still work.
                onActiveFocusChanged: {
                    if (!activeFocus && !enabled)
                        Qt.callLater(() => root.forceActiveFocus());
                }
                size: "Compact"
                icon: "mic"
                value: root.inputLevel
                toggled: root.inputMuted
                toggledIcon: "mic_off"
                toggledWords: qsTr("Muted")
                toggleLabel: qsTr("Mute the mic")
                toggledLabel: qsTr("Unmute the mic")
                preview: root.pointed ? "hovered" : ""
                Accessible.name: qsTr("Microphone")
                onMoved: v => root.inputMoved(v)
                onIconActivated: root.inputMuteToggled()
            }

            K.Meter {
                enabled: !root.micGone
                live: true
                level: root.meterLevel
                heldPeak: root.metering ? -1 : root.meterPeak
                muted: root.inputMuted
            }
        }

        LabelledCard {
            label: qsTr("Device")

            // The default's Select with its link's tooltip beside it, over it.
            Item {
                readonly property bool fillWidth: true

                implicitWidth: device.implicitWidth
                implicitHeight: device.implicitHeight

                Picker {
                    id: device

                    width: parent.width
                    height: parent.height
                    from: root.defaultPicker
                    trailing: root.defaultPicker.trailing ?? []
                    drawn: root.defaultOpen ? 1 : -1
                    drawnAt: Math.max(0, currentIndex)
                    onPicked: index => root.defaultPicked(index)
                }

                K.Tooltip {
                    title: root.link
                    shown: root.link !== "" && (root.linkShown || root.pointed || ((device.hovered || device.focused) && !device.open))
                    behind: root.glassBehind
                }
            }

            K.Tabs {
                enabled: root.mode !== ""
                labels: [qsTr("Calls"), qsTr("Music")]
                icons: ["call", "music_note"]
                tips: root.mode !== "" ? [qsTr("Your mic works; music sounds flatter."), qsTr("The best sound; the mic is off.")] : []
                currentIndex: root.mode === "music" ? 1 : root.mode === "calls" ? 0 : -1
                tipShown: root.modeTip === "calls" ? 0 : root.modeTip === "music" ? 1 : -1
                tipsShown: root.pointed
                behind: root.glassBehind
                onPicked: index => root.modePicked(index === 0 ? "calls" : "music")
            }

            K.Stack {
                visible: root.mode !== ""
                fill: true
                gap: K.Tokens.space.s8

                Label {
                    text: qsTr("Codec")
                }

                K.Select {
                    options: root.codecs
                    descriptions: root.codecWords
                    currentIndex: root.codec
                    drawn: root.codecOpen ? 1 : -1
                    drawnAt: root.codec
                    behind: root.glassBehind
                    onPicked: index => root.codecPicked(index)
                }
            }
        }

        K.Stack {
            fill: true
            gap: K.Tokens.space.s12

            K.Tabs {
                id: tabsRow

                labels: [qsTr("Output"), qsTr("Input"), qsTr("Options")]
                off: root.inputOff ? [1] : []
                currentIndex: root.tab
                // A pointer's pick leaves nothing lit: the keyboard waits on the panel.
                onPicked: index => {
                    root.tabPicked(index);
                    root.leaveHidden(root);
                }
            }

            // Output: the output's own device and balance, then the apps playing.
            K.Stack {
                id: outputBody

                visible: root.shows(outputBody)
                opacity: root.tabArriving ? 0 : root.cardsShown
                fill: true
                gap: K.Tokens.space.s12

                LabelledCard {
                    label: qsTr("Device")

                    Picker {
                        from: root.outputPicker
                        onPicked: index => root.sidePicked(false, index)
                    }

                    K.Slider {
                        enabled: root.hasOutput
                        size: "Compact"
                        icon: "arrow_range"
                        knob: true
                        value: (root.balance + 1) / 2
                        sticky: 0.5
                        number: {
                            const by = Math.round(Math.abs(root.balance) * 100);
                            return by === 0 ? qsTr("Centre") : root.balance < 0 ? qsTr("Left %1%").arg(by) : qsTr("Right %1%").arg(by);
                        }
                        Accessible.name: qsTr("Balance")
                        onMoved: v => root.balanceMoved(v * 2 - 1)
                    }
                }

                AppsCard {
                    model: root.playing
                }
            }

            // Input: the mic's own device, then the apps recording.
            K.Stack {
                id: inputBody

                visible: root.shows(inputBody)
                opacity: root.tabArriving ? 0 : root.cardsShown
                fill: true
                gap: K.Tokens.space.s12

                LabelledCard {
                    label: qsTr("Device")

                    Picker {
                        from: root.inputPicker
                        onPicked: index => root.sidePicked(true, index)
                    }
                }

                AppsCard {
                    input: true
                    model: root.recording
                }
            }

            // Input in Music mode: why, and the way back to Calls.
            K.Card {
                id: musicBody

                visible: root.shows(musicBody)
                opacity: root.tabArriving ? 0 : root.cardsShown

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s16

                    K.EmptyState {
                        icon: "mic_off"
                        title: qsTr("Music mode is on")
                        body: qsTr("The headset has no microphone in Music mode. Switch to Calls to use it.")
                        action: Component {
                            K.Button {
                                text: qsTr("Switch to Calls")
                                kind: "Text"
                                icon: "call"
                                onActivated: root.modePicked("calls")
                            }
                        }
                    }
                }
            }

            K.List {
                id: optionsBody

                visible: root.shows(optionsBody)
                opacity: root.tabArriving ? 0 : root.cardsShown

                K.ListRow {
                    title: qsTr("Noise suppression")
                    subtitle: qsTr("Your mic, without the background")
                    toggles: true
                    on: root.noise
                    onActivated: root.switchToggled("noise", !root.noise)
                }

                K.ListRow {
                    title: qsTr("Echo cancellation")
                    subtitle: qsTr("For calls on the speakers")
                    toggles: true
                    on: root.echo
                    onActivated: root.switchToggled("echo", !root.echo)
                }

                K.ListRow {
                    title: qsTr("New devices take over")
                    subtitle: qsTr("A new headset becomes the default")
                    toggles: true
                    on: root.takeover
                    onActivated: root.switchToggled("takeover", !root.takeover)
                }
            }
        }
    }
}
