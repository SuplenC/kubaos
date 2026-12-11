import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Progress panels" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/progress_panels.rs` draws with `kubaos-ui`, box for box.
// The `ProgressPanel` mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string name: "Updating KubaOS"
    readonly property string longName: "Updating KubaOS and every package pinned in your user layer"
    readonly property string fetching: "Fetching packages"
    readonly property string longMessage: "Fetching 214 packages from the cache, 1.2 GB in all"
    readonly property var jobs: {
        const job = (title, message, progress = 0.42, state = "running") => ({
                    title: title,
                    state: state,
                    progress: progress,
                    message: message
                });
        const name = section.name;
        const fetching = section.fetching;
        return [job(name, "Resolving the flake", -1), job(name, fetching), job(name, fetching, 0.12), job(name, "Reboot to use it", 1, "succeeded"), job(name, "The cache didn't answer", -1, "failed"), job(name, ""), job("Updating", fetching), job(section.longName, fetching), job(Samples.translated(section.longName), fetching), job(name, "Fetching"), job(name, section.longMessage), job(name, Samples.translated(section.longMessage)), job("Updating", "Fetching"), job(section.longName, section.longMessage)];
    }

    title: "Progress panels"
    description: "A job followed to its end: with no idea how far, part of the way, done, and failed with what it last said; a job that has said nothing; words long and translated, wrapping centred."

    K.Flow {
        gap: K.Tokens.space.s40

        Repeater {
            model: section.jobs

            Room {
                id: room

                required property var modelData

                across: K.Tokens.size.column

                K.ProgressPanel {
                    job: room.modelData
                    moves: false
                    // Held 0.7 of a turn in, as the mockups' shots hold theirs.
                    seconds: 0.7 * K.Tokens.spinner.turn / 1000
                }
            }
        }

        K.Button {
            text: "Next"
            kind: "Tonal"
            size: "Sm"
            icon: "arrow_forward"
        }
    }
}
