pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "audio.js" as Audio
import "../../../config/quickshell/modules/audio" as Module

// The "Shell only" page's Audio panel: the samples of its mockup page
// (`design/mockups/src/pages/shell/audio-panel.ts`), with its words and its stand-in data, each the
// shell's own `AudioView` on a corner of a desktop under the bar: every tab, card and state, each
// case of the subtitle, the words short and long, and a short screen where the body scrolls.
K.Section {
    id: root

    title: "Audio panel"
    description: "The Audio panel on a desktop's corner: the laptop's built-in set, a Bluetooth headset in Calls and Music with their tooltips and codecs, a USB headset, a default with no mic, no output and no mic at all, an app's device lit and open, each subtitle's case, the words short and long, many apps and a short screen."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: Audio.samples()

            Corner {
                id: corner

                required property var modelData

                itemEnd: K.Tokens.space.s64 * 2 + K.Tokens.space.s8
                implicitHeight: corner.modelData.short ? K.Tokens.size.app_min_height + K.Tokens.space.s64 : K.Tokens.size.app_min_height * 2 + K.Tokens.space.s40
                contentWidth: view.implicitWidth
                contentHeight: view.implicitHeight

                panel: [
                    Module.AudioView {
                        id: view

                        readonly property var v: corner.modelData

                        anchors.fill: parent
                        tallest: corner.tallest
                        subtitle: v.subtitle
                        level: v.level
                        outputMuted: v.outputMuted
                        outputIcon: v.outputIcon
                        hasOutput: v.hasOutput
                        inputLevel: v.inputLevel
                        inputMuted: v.inputMuted
                        micGone: v.micGone
                        meterLevel: v.meterLevel
                        meterPeak: v.meterPeak
                        defaultPicker: v.defaultPicker
                        link: v.link
                        linkShown: v.linkShown
                        mode: v.mode
                        modeTip: v.modeTip
                        codecs: v.codecs
                        codecWords: v.codecWords
                        codec: v.codec
                        defaultOpen: v.defaultOpen
                        codecOpen: v.codecOpen
                        tab: v.tab
                        inputOff: v.inputOff
                        outputPicker: v.outputPicker
                        inputPicker: v.inputPicker
                        balance: v.balance
                        playing: v.playing.map(app => Object.assign({}, app, {
                                source: app.picture === "" ? "" : Qt.resolvedUrl(`../../../design/mockups/src/assets/apps/${app.picture}.svg`)
                            }))
                        recording: v.recording.map(app => Object.assign({}, app, {
                                source: app.picture === "" ? "" : Qt.resolvedUrl(`../../../design/mockups/src/assets/apps/${app.picture}.svg`)
                            }))
                        noise: v.noise
                        echo: v.echo
                        takeover: v.takeover
                        landed: v.landed
                        pointed: v.pointed
                        tabArriving: v.tabArriving
                        appPicker: v.appPicker
                    }
                ]
            }
        }
    }
}
