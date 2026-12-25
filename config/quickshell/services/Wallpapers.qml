pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.settings
import qs.theme
import "../modules/lock/depth.js" as Depth

// Current wallpaper (from ~/.local/state/theme/wallpaper, written by dot-theme)
// and the wallpapers available in each folder: stills, and videos that loop
// over a poster frame (<name>.poster.jpg next to <name>.mp4; dot-theme makes
// one in ~/.local/state/theme/posters/ for a video that has none). The
// folders are `dot-theme folders`: the chosen sets in
// /usr/share/kubaos/wallpapers, then ~/Pictures/wallpapers.
//
// For the picker, each picture's colours and depth: its scheme, made once by `dot-theme scheme`
// and asked for one picture at a time, never all at once; and its cut-out, plate and tint, as the
// lock reads them (docs/CONTRACTS.md, "Wallpaper depth").
Singleton {
    id: root

    readonly property string current: currentFile.text().trim() || (Theme.palette.wallpaper ?? "")
    // Shown on the desktop instead of `current` while the picker browses
    // (colors only change once a wallpaper is applied). "" = no preview.
    property string preview: ""
    readonly property string shown: preview || current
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
    // Each picture's scheme as `dot-theme scheme` keeps it, matugen's JSON, by path: only those
    // asked for (`wantSchemes`) and made so far, "" for one that couldn't be made.
    property var schemes: ({})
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

    function set(path: string): void {
        Quickshell.execDetached(["dot-theme", "set", path]);
    }

    // Asks for the schemes of `paths` not made yet, ahead of those already waiting: the picker
    // names the picture in front of you first.
    function wantSchemes(paths: var): void {
        const fresh = paths.filter(path => path !== "" && root.schemes[path] === undefined);
        root.schemesWanted = fresh.concat(root.schemesWanted.filter(path => !fresh.includes(path)));
        root.nextScheme();
    }

    function nextScheme(): void {
        if (schemeMaker.running || root.schemesWanted.length === 0)
            return;
        schemeMaker.path = root.schemesWanted[0];
        root.schemesWanted = root.schemesWanted.slice(1);
        schemeMaker.running = true;
    }

    function shipped(path: string): bool {
        return path.startsWith(`${Settings.wallpaperSets}/`);
    }

    function depthFolder(path: string): string {
        return Depth.folderOf(path, root.shipped(path), `${root.depthCache}/${Qt.md5(path)}`);
    }

    // A picture's depth: whether it has a cut-out at all (`made`), whether it is turned off for it
    // (`flat`), and the files and tint the lock draws while it is on.
    function depthOf(path: string): var {
        const made = root.sidecars[path] ?? Depth.sidecar("");
        const shipped = root.shipped(path);
        const settings = root.depthSettings;
        const layers = Depth.layers(path, shipped, root.depthFolder(path), Object.assign({}, settings, {
            skip: []
        }), made);
        return {
            made: layers.cutout !== "",
            flat: settings.skip.includes(path),
            cutout: layers.cutout,
            plate: layers.plate,
            tint: made.tint
        };
    }

    // Turns a picture's depth on or off, for the lock as for the picker (`kubaos depth`).
    function setDepth(path: string, on: bool): void {
        Quickshell.execDetached(["kubaos", "depth", on ? "unskip" : "skip", path]);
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

    // Posters must be known before the desktop draws a video's first frame.
    Component.onCompleted: refresh()
    // dot-theme just cut a poster for a video that had none: pick it up.
    onCurrentChanged: if (listed && isVideo(current) && !poster(current))
        refresh()

    FileView {
        id: currentFile

        path: `${Theme.stateDir}/wallpaper`
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
    }

    Process {
        id: folderLister

        command: ["dot-theme", "folders"]
        stdout: StdioCollector {
            onStreamFinished: {
                root.folders = text.split("\n").filter(Boolean).map(l => {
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
                for (const f of root.folders)
                    found[f.name] = [];
                for (const line of text.split("\n").filter(Boolean)) {
                    const tab = line.indexOf("\t");
                    found[line.slice(0, tab)]?.push(line.slice(tab + 1));
                }
                root.images = found;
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

        command: ["sh", "-c", 'for d; do [ -f "$d/depth.toml" ] && printf "\\036%s\\n" "$d" && cat "$d/depth.toml"; done; true', "sh", ...Object.values(root.images).flat().map(path => root.depthFolder(path))]
        stdout: StdioCollector {
            onStreamFinished: {
                const byFolder = {};
                for (const record of text.split("\x1e").filter(Boolean)) {
                    const line = record.indexOf("\n");
                    byFolder[record.slice(0, line)] = record.slice(line + 1);
                }
                const read = {};
                for (const path of Object.values(root.images).flat()) {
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
    }

    // One picture's scheme: made once and kept by `dot-theme`, read here.
    Process {
        id: schemeMaker

        property string path: ""

        command: ["sh", "-c", 'f=$(dot-theme scheme "$1") && cat "$f"', "sh", schemeMaker.path]
        stdout: StdioCollector {
            // One that fails is kept as "", drawn in the tokens' own colours and not asked for again.
            onStreamFinished: root.schemes = Object.assign({}, root.schemes, {
                [schemeMaker.path]: text.trim()
            })
        }
        onExited: Qt.callLater(root.nextScheme)
    }
}
