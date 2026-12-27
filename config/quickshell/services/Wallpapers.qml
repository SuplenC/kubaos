pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.settings
import qs.theme
import KubaOS.Components as K
import "../modules/lock/depth.js" as Depth
import "../modules/wallpaper/gallery.js" as Gallery
import "stills.js" as Owners

// Current wallpaper (from ~/.local/state/theme/wallpaper, written by dot-theme)
// and the wallpapers available in each folder: stills, and videos that loop
// over a poster frame (<name>.poster.jpg next to <name>.mp4; dot-theme makes
// one in ~/.local/state/theme/posters/ for a video that has none). The
// folders are `dot-theme folders`: the chosen sets in
// /usr/share/kubaos/wallpapers, then ~/Pictures/wallpapers.
//
// For the picker, each picture's colours and depth: its scheme, made once by `dot-theme scheme`
// and asked for one picture at a time, never all at once, read once as it arrives; and its
// cut-out, plate and tint, as the lock reads them (docs/CONTRACTS.md, "Wallpaper depth").
Singleton {
    id: root

    readonly property string current: currentFile.text().trim() || (Theme.palette.wallpaper ?? "")
    // Shown on the desktop instead of `current` while the picker browses
    // (colors only change once a wallpaper is applied). "" = no preview.
    property string preview: ""
    readonly property string shown: preview || current
    // The picture `set` was last given, until it is `current` or has failed: every screen's
    // gallery reads it, so each calls it Current and holds it as it leaves.
    property string landing: ""
    // The view the picker opens on next time, "" for Picture (`qs ipc call wallpaper view`).
    property string openOn: ""
    // The picker's tabs, in order: [{ name, dir }].
    // dot-theme decides which sets show (scripts/dot-theme, `folders`).
    property var folders: []
    // folder name -> the absolute paths it shows, sorted (`dot-theme wallpapers`)
    property var images: ({})
    // Poster files next to videos and in dot-theme's cache, as a set (path -> true).
    property var posters: ({})
    // The first listing is in: `poster()` knows what exists.
    property bool listed: false
    readonly property list<string> videoExtensions: ["mp4", "webm", "mkv", "mov"]
    readonly property list<string> imageExtensions: ["jpg", "jpeg", "png", "webp"]
    // Each picture's colours, `{ dark, light }` by matugen's names, as `dot-theme scheme` makes
    // them, by path: only those asked for (`wantSchemes`) and made so far, null for one that
    // couldn't be made. One asked for again keeps its old colours on show until the new arrive.
    property var schemes: ({})
    // The pictures whose scheme has been asked for since the gallery opened, by path, marked as
    // their run starts: each opening asks `dot-theme` once a picture, whose stamp makes a picture
    // it already made cheap, so one replaced under the same name, or one that failed, is made
    // again.
    property var schemesChecked: ({})
    // The galleries asking for schemes, one a screen: the queue goes only once none is left.
    property var schemeHolders: []
    // The pictures waiting for their scheme, the next first.
    property var schemesWanted: []
    // What each listed picture's `depth.toml` says, `{ cut, tint }` by path: a shipped picture's
    // beside it, one of your own in its cache folder.
    property var sidecars: ({})
    // The depth settings, as `kubaos depth` keeps them.
    readonly property var depthSettings: Depth.settings(depthSettingsFile.text())
    readonly property string depthCache: `${Quickshell.env("XDG_CACHE_HOME") || `${Quickshell.env("HOME")}/.cache`}/kubaos/wallpapers`

    function isVideo(path: string): bool {
        return videoExtensions.includes(path.split(".").pop().toLowerCase());
    }

    // The still that stands in for a video: the picker thumbnail, what shows
    // before the first frame and whenever motion is off. "" when it has none
    // (or before the first listing). Must match poster_for in scripts/dot-theme.
    function poster(path: string): string {
        if (!isVideo(path))
            return path;
        const sibling = path.replace(/\.[^./]+$/, ".poster.jpg");
        const cached = `${Theme.stateDir}/posters/${Qt.md5(path)}.jpg`;
        return posters[sibling] ? sibling : posters[cached] ? cached : "";
    }

    // Folders first: the file listing needs their directories.
    function refresh(): void {
        folderLister.running = true;
    }

    // The folder a wallpaper file is in, or "".
    function folderOf(path: string): string {
        const dir = path.slice(0, path.lastIndexOf("/"));
        return folders.find(f => f.dir && f.dir === dir)?.name ?? "";
    }

    // Applies `path` (`dot-theme set`); `applied` says when it is done and whether it worked. One
    // asked for while another runs follows it.
    function set(path: string): void {
        landingLimit.stop();
        root.landing = path;
        if (setter.running) {
            setter.next = path;
            return;
        }
        setter.path = path;
        setter.running = true;
    }

    // Asks for the schemes of `paths` not made yet, each once, ahead of those already waiting: the
    // picker names the picture in front of you first.
    function wantSchemes(who: string, paths: var): void {
        root.schemeHolders = Owners.holding(root.schemeHolders, who, true);
        root.schemesWanted = Gallery.wanting(root.schemesWanted, paths, root.schemesChecked, schemeMaker.running ? schemeMaker.path : "");
        root.nextScheme();
    }

    // `who` wants no more schemes; once no gallery does, none are made for now: the one being made
    // is kept, the rest wait to be asked again, and the next opening checks each picture again.
    function stopSchemes(who: string): void {
        root.schemeHolders = Owners.holding(root.schemeHolders, who, false);
        if (root.schemeHolders.length > 0)
            return;
        root.schemesWanted = [];
        root.schemesChecked = {};
    }

    function nextScheme(): void {
        if (schemeMaker.running || root.schemesWanted.length === 0)
            return;
        schemeMaker.path = root.schemesWanted[0];
        root.schemesWanted = root.schemesWanted.slice(1);
        root.schemesChecked = Object.assign({}, root.schemesChecked, {
            [schemeMaker.path]: true
        });
        schemeMaker.running = true;
    }

    function shipped(path: string): bool {
        return path.startsWith(`${Settings.wallpaperSets}/`);
    }

    function depthFolder(path: string): string {
        return Depth.folderOf(path, root.shipped(path), `${root.depthCache}/${Qt.md5(path)}`);
    }

    // A picture's depth: whether it has a cut-out at all (`made`), whether it is turned off for it
    // (`flat`, what was asked for while `kubaos depth` writes it), whether that is being written
    // (`pending`), and the files and tint the lock draws while it is on.
    function depthOf(path: string): var {
        const made = root.sidecars[path] ?? Depth.sidecar("");
        const shipped = root.shipped(path);
        const settings = root.depthSettings;
        const layers = Depth.layers(path, shipped, root.depthFolder(path), Object.assign({}, settings, {
            skip: []
        }), made);
        const asked = root.depthAsked[path];
        return {
            made: layers.cutout !== "",
            flat: asked !== undefined ? !asked : settings.skip.includes(path),
            pending: asked !== undefined,
            cutout: layers.cutout,
            plate: layers.plate,
            tint: made.tint
        };
    }

    // Turns a picture's depth on or off, for the lock as for the picker (`kubaos depth`), one at a
    // time: asked again while one is written, it is not.
    function setDepth(path: string, on: bool): void {
        if (depthSetter.running)
            return;
        root.depthAsked = Object.assign({}, root.depthAsked, {
            [path]: on
        });
        depthSetter.path = path;
        depthSetter.on = on;
        depthSetter.running = true;
    }

    // What turning depth on or off asked for, by path, until the settings say it or its command
    // is over and the settings have been read again.
    property var depthAsked: ({})
    // The path whose command has ended, settled by the settings' next reading.
    property string depthDone: ""

    function settleDepth(): void {
        root.depthAsked = Depth.stillAsked(root.depthAsked, Depth.settings(depthSettingsFile.text()).skip, root.depthDone);
        root.depthDone = "";
    }

    onDepthSettingsChanged: root.depthAsked = Depth.stillAsked(root.depthAsked, root.depthSettings.skip, "")

    // Every listed picture of every folder. Qt's JavaScript has no `Array.prototype.flat`.
    function allImages(): var {
        return [].concat(...Object.values(root.images));
    }

    // Display name: file name without extension, dashes as spaces.
    function label(path: string): string {
        return path.split("/").pop().replace(/\.[^.]+$/, "").replace(/[-_]+/g, " ");
    }

    // find(1) arguments matching any of the extensions: ( -iname *.a -o -iname *.b ).
    function nameArgs(exts: list<string>): list<string> {
        const args = [];
        for (const e of exts)
            args.push("-o", "-iname", `*.${e}`);
        return ["(", ...args.slice(1), ")"];
    }

    // `dot-theme set` finished for `path`: `ok` when it was applied.
    signal applied(string path, bool ok)

    // Posters must be known before the desktop draws a video's first frame.
    Component.onCompleted: refresh()
    // dot-theme just cut a poster for a video that had none: pick it up.
    onCurrentChanged: {
        if (root.current === root.landing) {
            landingLimit.stop();
            root.landing = "";
        }
        if (root.listed && root.isVideo(root.current) && !root.poster(root.current))
            root.refresh();
    }

    FileView {
        id: currentFile

        path: `${Theme.stateDir}/wallpaper`
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
    }

    Process {
        id: folderLister

        // The folders the listing that follows is of, published with it, so nothing reads one
        // folder's pictures under another's name.
        property var found: []

        command: ["dot-theme", "folders"]
        stdout: StdioCollector {
            onStreamFinished: {
                folderLister.found = text.split("\n").filter(Boolean).map(l => {
                    const [name, dir] = l.split("\t");
                    return {
                        name,
                        dir
                    };
                });
                wallpaperLister.running = true;
            }
        }
    }

    // Which wallpapers each folder shows is dot-theme's to say: a set can be
    // picked one wallpaper at a time (the sets file), so a folder's files
    // aren't all offered.
    Process {
        id: wallpaperLister

        command: ["dot-theme", "wallpapers"]
        stdout: StdioCollector {
            onStreamFinished: {
                const found = {};
                for (const f of folderLister.found)
                    found[f.name] = [];
                for (const line of text.split("\n").filter(Boolean)) {
                    const tab = line.indexOf("\t");
                    found[line.slice(0, tab)]?.push(line.slice(tab + 1));
                }
                root.images = found;
                root.folders = folderLister.found;
                posterLister.running = true;
            }
        }
    }

    Process {
        id: posterLister

        // -L: the sets are a link into the Nix store.
        command: ["find", "-L", ...root.folders.map(f => f.dir), `${Theme.stateDir}/posters`, "-maxdepth", "1", "-type", "f", ...root.nameArgs(root.imageExtensions)]
        stdout: StdioCollector {
            onStreamFinished: {
                const posters = {};
                for (const path of text.split("\n").filter(Boolean)) {
                    if (/\.poster\.[^./]+$/i.test(path) || path.startsWith(`${Theme.stateDir}/posters/`))
                        posters[path] = true;
                }
                root.posters = posters;
                root.listed = true;
                sidecarReader.running = true;
            }
        }
    }

    // Every listed picture's `depth.toml` at once, each after a line with its folder.
    Process {
        id: sidecarReader

        command: ["sh", "-c", 'for d; do [ -f "$d/depth.toml" ] && printf "\\036%s\\n" "$d" && cat "$d/depth.toml"; done; true', "sh", ...root.allImages().map(path => root.depthFolder(path))]
        stdout: StdioCollector {
            onStreamFinished: {
                const byFolder = {};
                for (const record of text.split("\x1e").filter(Boolean)) {
                    const line = record.indexOf("\n");
                    byFolder[record.slice(0, line)] = record.slice(line + 1);
                }
                const read = {};
                for (const path of root.allImages()) {
                    const found = byFolder[root.depthFolder(path)];
                    if (found !== undefined)
                        read[path] = Depth.sidecar(found);
                }
                root.sidecars = read;
            }
        }
    }

    FileView {
        id: depthSettingsFile

        path: `${UserLayer.dir("wallpapers")}/depth.toml`
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: root.settleDepth()
        onLoadFailed: root.settleDepth()
    }

    // One picture's scheme: made once and kept by `dot-theme`, read here.
    Process {
        id: schemeMaker

        property string path: ""

        command: ["sh", "-c", 'f=$(dot-theme scheme "$1") && cat "$f"', "sh", schemeMaker.path]
        stdout: StdioCollector {
            // One that fails is kept as null, drawn in the tokens' own colours until it is asked
            // for again at the next opening.
            onStreamFinished: root.schemes = Gallery.withScheme(root.schemes, schemeMaker.path, Gallery.schemesOf(text))
        }
        // Making a video's scheme cuts its poster when it had none: the frame needs it listed.
        onExited: {
            if (root.isVideo(schemeMaker.path) && root.poster(schemeMaker.path) === "")
                posterLister.running = true;
            Qt.callLater(root.nextScheme);
        }
    }

    Timer {
        id: landingLimit

        interval: K.Tokens.duration.slow
        onTriggered: root.landing = ""
    }

    Process {
        id: setter

        property string path: ""
        property string next: ""

        command: ["dot-theme", "set", setter.path]
        onExited: code => {
            const path = setter.path;
            if (code === 0)
                currentFile.reload();
            // Failed, it has landed at once; done, it lands as the state file is read back, or
            // after a little at most.
            if (path === root.landing && (code !== 0 || root.current === path))
                root.landing = "";
            else if (path === root.landing)
                landingLimit.restart();
            root.applied(path, code === 0);
            if (setter.next !== "") {
                setter.path = setter.next;
                setter.next = "";
                setter.running = true;
            }
        }
    }

    // A change of a picture's depth; turned back on, its layers are read again, as the run that
    // made them may have been stopped before it was done.
    Process {
        id: depthSetter

        property string path: ""
        property bool on: true

        command: ["kubaos", "depth", depthSetter.on ? "unskip" : "skip", depthSetter.path]
        onExited: code => {
            root.depthDone = depthSetter.path;
            if (code !== 0)
                root.settleDepth();
            depthSettingsFile.reload();
            if (depthSetter.on)
                sidecarReader.running = true;
        }
    }
}
