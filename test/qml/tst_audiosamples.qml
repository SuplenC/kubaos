import QtQuick
import QtTest
import "../../qml/specimen/shell/audio.js" as Samples
import "../../config/quickshell/modules/audio" as Module

// The specimen's Audio panel samples, which stand for the mockup's: each one's state worked out
// from the mockup's stand-in machine, and each drawn by the shell's own `AudioView`.
TestCase {
    id: suite

    name: "AudioSamples"

    Component {
        id: view

        Module.AudioView {}
    }

    function test_every_sample_says_how_things_stand() {
        const samples = Samples.samples();
        verify(samples.length > 0);
        for (const sample of samples)
            verify(sample.subtitle !== "", JSON.stringify(sample).slice(0, 120));
    }

    function test_no_two_samples_are_the_same() {
        const samples = Samples.samples().map(sample => JSON.stringify(sample));
        compare(new Set(samples).size, samples.length);
    }

    function test_each_sample_makes_a_panel() {
        for (const sample of Samples.samples()) {
            const made = createTemporaryObject(view, suite, {
                subtitle: sample.subtitle,
                level: sample.level,
                outputMuted: sample.outputMuted,
                outputIcon: sample.outputIcon,
                hasOutput: sample.hasOutput,
                inputLevel: sample.inputLevel,
                inputMuted: sample.inputMuted,
                micGone: sample.micGone,
                meterLevel: sample.meterLevel,
                meterPeak: sample.meterPeak,
                defaultPicker: sample.defaultPicker,
                link: sample.link,
                linkShown: sample.linkShown,
                mode: sample.mode,
                modeTip: sample.modeTip,
                codecs: sample.codecs,
                codecWords: sample.codecWords,
                codec: sample.codec,
                defaultOpen: sample.defaultOpen,
                codecOpen: sample.codecOpen,
                tab: sample.tab,
                inputOff: sample.inputOff,
                outputPicker: sample.outputPicker,
                inputPicker: sample.inputPicker,
                balance: sample.balance,
                playing: sample.playing,
                recording: sample.recording,
                noise: sample.noise,
                echo: sample.echo,
                takeover: sample.takeover,
                landed: sample.landed,
                pointed: sample.pointed,
                tabArriving: sample.tabArriving,
                appPicker: sample.appPicker
            });
            verify(made !== null, sample.subtitle);
            verify(made.implicitHeight > 0, sample.subtitle);
        }
    }

    SignalSpy {
        id: picks

        signalName: "appPicked"
    }

    function rows(item, found) {
        for (const kid of item.children) {
            if (kid.pickerState !== undefined)
                found.push(kid);
            rows(kid, found);
        }
        return found;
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

    // A row lives as long as its app's stream: a new level reaches the row in place, so the slider
    // being dragged, an open menu and the keyboard's focus stay, and an app that goes shifts no
    // other row's.
    function test_an_app_row_outlives_a_change_to_its_app() {
        const made = createTemporaryObject(view, suite, {
            playing: [app(11, "Spotify", 0.5), app(12, "Firefox", 0.4)]
        });
        const [spotify, firefox] = rows(made, []);

        made.playing = [app(11, "Spotify", 0.3), app(12, "Firefox", 0.4)];
        const after = rows(made, []);
        verify(after[0] === spotify);
        compare(spotify.app.level, 0.3);

        made.playing = [app(12, "Firefox", 0.4)];
        wait(0);
        const left = rows(made, []);
        compare(left.length, 1);
        verify(left[0] === firefox);
    }

    // The Apps card's rows are the panel's: the first app's picker drawn as the panel says, and a
    // pick on a row reaching the panel with the app it was on.
    function test_an_app_row_answers_to_the_panel() {
        const sample = Samples.samples().find(each => each.appPicker === "open");
        verify(sample !== undefined);
        const made = createTemporaryObject(view, suite, {
            playing: sample.playing,
            appPicker: "open",
            pointed: true
        });
        const found = rows(made, []);
        compare(found.length, sample.playing.length);
        compare(found[0].pickerState, "open");
        compare(found[1].pickerState, "");
        verify(found[0].pointed);
        picks.target = made;
        found[1].picked(0);
        compare(picks.count, 1);
        compare(picks.signalArguments[0][1], 1);
    }
}
