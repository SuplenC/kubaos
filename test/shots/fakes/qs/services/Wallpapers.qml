pragma Singleton
import QtQuick
import "fixtures.js" as Fixtures

// Stand-in for Wallpapers: the pinned wallpaper sets (`@WALLPAPERS@`, filled in when a tree is
// staged), the neon sign current. Each listed picture's scheme is made when the tree is staged, and
// the two pictures the mockups carry depth layers for have them (`fixtures.js`, stage.py).
//
// A test holds what the real one waits on: `holdSets` keeps `dot-theme set` running until
// `finishSet`, `holdDepth` keeps `kubaos depth` running until `finishDepth`; and it reads what was
// asked of it (`sets`, `asked`, `stops`).
QtObject {
    id: root

    property string current: "@WALLPAPERS@/shinjuku/kubaos-neon-sign.jpg"
    property string preview: ""
    readonly property string shown: preview || current
    property string landing: ""
    property string openOn: ""
    // A picture under the picker's longest name, made when the tree is staged, for the shots.
    readonly property string named: Fixtures.named
    // Each picture's colours by path, `{ dark, light }`, read once from matugen's JSON.
    property var schemes: root.read(Fixtures.schemes)
    // The pictures turned flat, by path.
    property var flat: ({})
    // What turning depth on or off asked for, by path, while it is held.
    property var depthAsked: ({})
    property bool holdSets: false
    property bool holdDepth: false
    // Every path `set` was given, in order; the schemes asked for last; how often they were
    // stopped.
    property var sets: []
    property var asked: []
    property int stops: 0
    // The galleries asking for schemes now.
    property var askers: []
    // Every turn of depth asked for, `{ path, on }`, in order, those refused while one runs too.
    property var depthCalls: []
    // Pictures a test says have a cut-out, by path, with no files of it.
    property var cut: []

    signal applied(string path, bool ok)

    function read(texts: var): var {
        const made = {};
        for (const path of Object.keys(texts)) {
            let json = null;
            try {
                json = JSON.parse(texts[path]);
            } catch (e) {
                made[path] = null;
                continue;
            }
            const colours = {
                dark: {},
                light: {}
            };
            for (const name of Object.keys(json?.colors ?? {})) {
                for (const mode of ["dark", "light"]) {
                    const each = json.colors[name][mode];
                    if (each)
                        colours[mode][name] = each.color;
                }
            }
            made[path] = colours;
        }
        return made;
    }
    property bool listed: true
    readonly property list<string> videoExtensions: ["mp4", "webm", "mkv", "mov"]
    readonly property list<string> imageExtensions: ["jpg", "jpeg", "png", "webp"]
    property var folders: [
        {
            name: "shinjuku",
            dir: "@WALLPAPERS@/shinjuku"
        },
        {
            name: "cyberpunk",
            dir: "@WALLPAPERS@/cyberpunk"
        },
        {
            name: "japanese",
            dir: "@WALLPAPERS@/japanese"
        }
    ]
    property var images: ({
            shinjuku: ["@WALLPAPERS@/shinjuku/kabukicho-red-gate.jpg", "@WALLPAPERS@/shinjuku/kubaos-neon-sign.jpg", "@WALLPAPERS@/shinjuku/nishi-shinjuku-violet-rain.jpg", "@WALLPAPERS@/shinjuku/omoide-yokocho-lanterns.jpg", "@WALLPAPERS@/shinjuku/skyline-fuji-dusk.jpg"],
            cyberpunk: ["@WALLPAPERS@/cyberpunk/akihabara-after-rain.jpg", "@WALLPAPERS@/cyberpunk/shibuya-rainy-corner.jpg", "@WALLPAPERS@/cyberpunk/shinjuku-neon-canyon.jpg"],
            japanese: ["@WALLPAPERS@/japanese/shinjuku-purple-hour.jpg", "@WALLPAPERS@/japanese/tokyo-tower-blue-hour.jpg"]
        })
    property var posters: ({})

    function isVideo(path: string): bool {
        return root.videoExtensions.some(e => path.endsWith(`.${e}`));
    }

    function poster(path: string): string {
        return root.isVideo(path) ? path.replace(/\.[^./]+$/, ".poster.jpg") : path;
    }

    function refresh(): void {
    }

    function wantSchemes(who: string, paths: var): void {
        root.asked = paths;
        root.askers = root.askers.filter(each => each !== who).concat([who]);
    }

    function stopSchemes(who: string): void {
        root.stops += 1;
        root.askers = root.askers.filter(each => each !== who);
    }

    function depthOf(path: string): var {
        const name = path.split("/").pop().replace(/\.[^.]+$/, "");
        const folder = `${Fixtures.depth}/${path.split("/").slice(-2, -1)[0]}/${name}.depth`;
        const made = root.cut.includes(path) || Fixtures.depth !== "" && ["shinjuku-purple-hour", "tokyo-tower-blue-hour"].includes(name);
        const asked = root.depthAsked[path];
        return {
            made: made,
            flat: asked !== undefined ? !asked : root.flat[path] === true,
            pending: asked !== undefined,
            cutout: made && !root.cut.includes(path) ? `${folder}/cutout.png` : "",
            plate: made && !root.cut.includes(path) ? `${folder}/plate.png` : "",
            tint: ""
        };
    }

    function setDepth(path: string, on: bool): void {
        root.depthCalls = root.depthCalls.concat([{
                path: path,
                on: on
            }]);
        if (Object.keys(root.depthAsked).length > 0)
            return;
        root.depthAsked = {
            [path]: on
        };
        if (!root.holdDepth)
            root.finishDepth();
    }

    function finishDepth(): void {
        const flat = Object.assign({}, root.flat);
        for (const path of Object.keys(root.depthAsked))
            flat[path] = !root.depthAsked[path];
        root.depthAsked = {};
        root.flat = flat;
    }

    function folderOf(path: string): string {
        const dir = path.slice(0, path.lastIndexOf("/"));
        return root.folders.find(f => f.dir === dir)?.name ?? "";
    }

    function set(path: string): void {
        root.sets = root.sets.concat([path]);
        root.landing = path;
        if (!root.holdSets)
            root.finishSet(true);
    }

    // The last `set` done: applied, or failed and the wallpaper as it was.
    function finishSet(ok: bool): void {
        const path = root.sets[root.sets.length - 1];
        if (ok)
            root.current = path;
        if (path === root.landing)
            root.landing = "";
        root.applied(path, ok);
    }

    function label(path: string): string {
        return path.split("/").pop().replace(/\.[^.]+$/, "").replace(/[-_]+/g, " ");
    }

    function nameArgs(exts: var): var {
        return [];
    }
}
