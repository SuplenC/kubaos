import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// A symbol, an app's initial or a picture on a tinted rounded square of one size: `kubaos-ui`'s
// `icon_tile::icon_tile` and `initial_tile`. A list of apps reads as one set whatever each vendor
// drew, and a row with no picture keeps the room a picture takes: the symbol, or the initial of
// an app that names none, shows until the picture has loaded, and stays when there is none or it
// can't be read. An app's icon (`source`) is sized by what it draws (`Drawings`): a plate fills the
// tile, whose corners cut it, and a shape sits `space.s4` inside it. A photo (`photo`, a
// notification's image) covers the tile. A `count` takes the symbol's place: several notifications
// from one app in one popup.
Item {
    id: root

    // The symbol, and the placeholder while a picture loads or when it fails; empty for an app
    // that names none, whose initial takes its place.
    property string icon: "notifications"
    // An app's name, whose first character, upper-cased, stands in for a symbol it doesn't name.
    property string name: ""
    // An app's icon, filling the tile or sitting inside it as what it draws asks.
    property url source: ""
    // A photo, covering the tile.
    property url photo: ""
    // How many the tile stands for, in place of its symbol and its pictures, 99+ past 99; none under
    // two.
    property int count: 0
    // `Sm` (32, beside one line), `Md` (40, beside a title over a subtitle) or `Lg` (48, over a
    // `headline` name: the one thing a view is about).
    property string size: "Md"
    // On the error colour: a critical notification's.
    property bool danger: false
    // Its symbol in the accent: the one of a list that comes first, as the default keyboard
    // layout's star.
    property bool accent: false
    // How far it is lit, 0 to 1: a picked lg choice card's tile, tinted `primary` at `opacity.tint`
    // and its symbol in `primary`, glowing near.
    property real lit: 0
    // How brightly the signs burn, 0 to 1, for a lit tile's glow.
    property real signs: K.Look.signs
    // Whether its symbol's glow stays made while its light is out for a moment: a picked card's,
    // striking on.
    property bool kept: false
    // On a dialog, who asks: the dialog's glass is the highest container at night, so the tile
    // steps down to `surface_container` there; by day the glass is a step from the tile's own fill,
    // too close to read, so the tile is `outline_variant` with its symbol or initial in
    // `on_surface`.
    property bool onDialog: false
    // Greyed with the disabled lg choice card it leads: its symbol `on_surface` at
    // `opacity.disabled_content`, as the card's words and foot are.
    property bool disabled: false
    // How far what holds it has risen a container role at night (0 -> 1), its own fill with it: a
    // notification a group's preview lifts.
    property real lift: 0

    // The window's device pixel ratio; a test sets another to place the tile at that scale.
    property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property int side: root.size === "Sm" ? Tokens.size.control_sm : root.size === "Lg" ? Tokens.size.control_lg : Tokens.size.control_md
    readonly property int glyph: root.size === "Sm" ? Tokens.type.body.icon : root.size === "Lg" ? Tokens.type.headline.icon : Tokens.icon.two_line
    readonly property bool day: Tokens.mode === "light"
    readonly property color ink: root.disabled ? K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content) : root.danger ? Tokens.color.on_error : root.onDialog && root.day ? Tokens.color.on_surface : root.accent ? Tokens.color.primary : K.Look.mix(Tokens.color.on_surface_variant, Tokens.color.primary, root.lit)
    // The letter in the style whose icon is the tile's symbol box, so its line is that box.
    readonly property QtObject letterStyle: root.size === "Sm" ? Tokens.type.body_strong : root.size === "Lg" ? Tokens.type.headline : Tokens.type.subheading
    readonly property bool counts: root.count > 1
    readonly property string letter: root.icon === "" && !root.counts ? root.initial(root.name) : ""
    // The app's icon, while nothing covers it.
    readonly property url drawn: root.photo.toString() === "" && !root.counts ? root.source : ""
    // What the app's icon draws, undefined until it is measured and null when it draws nothing.
    readonly property var drawing: K.Drawings.of(root.drawn, root.measured)
    // How many icons it has had measured, so `drawing` is looked up again after each.
    property int measured: 0
    readonly property bool pictured: app.status === Image.Ready || (photoPath.item?.ready ?? false)
    readonly property var probe: ({
            role: "component",
            name: "IconTile",
            variant: root.counts ? `${root.size} count` : root.icon === "" ? `${root.size} initials` : root.size,
            fixed: {
                width: true,
                height: true
            }
        })

    implicitWidth: root.side
    implicitHeight: root.side

    // The first character of `name`, upper-cased, as a reader sees one: Unicode's extended
    // grapheme, as iced's `unicode-segmentation` takes it. A base with the marks that combine with
    // it (हि, ที่, คำ, ｶﾞ), a conjunct across a virama where the script links one (क्ष, ខ្មែ), a
    // flag's two regional indicators, an emoji with its skin tone or its joined sequence (👨‍👩‍👧).
    // Qt's JavaScript has no segmenter and no `\p{M}`, so the rule is written out for the scripts
    // an app's name is in, and its strings index UTF-16 units, so it walks code points.
    function initial(name: string): string {
        const points = name.trim();
        const cps = [];
        for (let at = 0; at < points.length;) {
            const cp = points.codePointAt(at);
            cps.push(cp);
            at += cp > 0xffff ? 2 : 1;
        }
        if (cps.length === 0)
            return "";
        if (root.regional(cps[0]) && cps.length > 1 && root.regional(cps[1]))
            return String.fromCodePoint(cps[0], cps[1]);
        const pictured = root.pictographic(cps[0]);
        let end = 1;
        // A virama that links its script's next consonant into the cluster has been taken.
        let linked = false;
        while (end < cps.length) {
            const cp = cps[end];
            if (linked && root.consonant(cp)) {
                linked = false;
            } else if (pictured && cps[end - 1] === 0x200d && root.pictographic(cp)) {
                // An emoji joined to the one before it.
            } else if (root.joins(cp)) {
                linked = linked || root.linker(cp);
            } else {
                break;
            }
            end += 1;
        }
        return String.fromCodePoint(...cps.slice(0, end)).toUpperCase();
    }

    // A flag's half.
    function regional(cp: int): bool {
        return cp >= 0x1f1e6 && cp <= 0x1f1ff;
    }

    // An emoji's picture, the parts a zero width joiner joins.
    function pictographic(cp: int): bool {
        return (cp >= 0x1f000 && cp <= 0x1faff) || (cp >= 0x2600 && cp <= 0x27bf) || (cp >= 0x2300 && cp <= 0x23ff) || (cp >= 0x2b00 && cp <= 0x2bff);
    }

    // A virama that joins the consonant after it into one cluster: Devanagari's, Bengali's,
    // Gujarati's, Oriya's, Telugu's and Malayalam's (Unicode's conjunct linkers), Myanmar's and
    // Khmer's coeng.
    function linker(cp: int): bool {
        return [0x094d, 0x09cd, 0x0acd, 0x0b4d, 0x0c4d, 0x0d4d, 0x1039, 0x17d2].includes(cp);
    }

    // A consonant a linker joins: of those six Indic scripts, of Myanmar or of Khmer.
    function consonant(cp: int): bool {
        if ([0x0900, 0x0980, 0x0a80, 0x0b00, 0x0c00, 0x0d00].includes(cp & ~0x7f)) {
            const offset = cp & 0x7f;
            return (offset >= 0x15 && offset <= 0x39) || (offset >= 0x58 && offset <= 0x5f);
        }
        return (cp >= 0x1000 && cp <= 0x1021) || (cp >= 0x1780 && cp <= 0x17a2);
    }

    // A code point that joins the one before it: a combining mark or a spacing one (an Indic vowel
    // sign or virama; Gurmukhi's tippi, addak and yakash; Thai's, Lao's, Myanmar's, Sinhala's and
    // Khmer's signs, but Myanmar's AA, tall AA and later vowels, which Unicode leaves to stand
    // alone), the zero width
    // joiner, a voiced sound mark, a variation selector, a skin tone or an emoji tag.
    function joins(cp: int): bool {
        const ranges = [[0x0300, 0x036f], [0x0483, 0x0489], [0x0591, 0x05c7], [0x0610, 0x061a], [0x064b, 0x065f], [0x0670, 0x0670], [0x06d6, 0x06ed], [0x0a70, 0x0a71], [0x0a75, 0x0a75], [0x0d81, 0x0d83], [0x0dca, 0x0dca], [0x0dcf, 0x0ddf], [0x0df2, 0x0df3], [0x0e31, 0x0e31], [0x0e33, 0x0e3a], [0x0e47, 0x0e4e], [0x0eb1, 0x0eb1], [0x0eb3, 0x0ebc], [0x0ec8, 0x0ece], [0x102d, 0x1037], [0x1039, 0x103e], [0x1056, 0x1059], [0x105e, 0x1060], [0x1071, 0x1074], [0x1082, 0x1082], [0x1084, 0x1086], [0x108d, 0x108d], [0x109d, 0x109d], [0x1160, 0x11ff], [0x17b4, 0x17d3], [0x17dd, 0x17dd], [0x1ab0, 0x1aff], [0x1dc0, 0x1dff], [0x200d, 0x200d], [0x20d0, 0x20ff], [0x302a, 0x302f], [0x3099, 0x309a], [0xfe00, 0xfe0f], [0xfe20, 0xfe2f], [0xff9e, 0xff9f], [0x1f3fb, 0x1f3ff], [0xe0020, 0xe007f], [0xe0100, 0xe01ef]];
        if (ranges.some(([low, high]) => cp >= low && cp <= high))
            return true;
        // Devanagari to Malayalam share one layout: in each block of 128, the signs sit at these
        // offsets, the avagraha (3D) and OM (50) being letters, as are the few code points below
        // that sit at a sign's offset in one script: Bengali's anji and khanda ta, Tamil's aytham,
        // Kannada's siddham, Malayalam's chillu, dot reph and the rest.
        if (cp < 0x0900 || cp > 0x0d7f)
            return false;
        if ([0x0980, 0x09ce, 0x0b83, 0x0c80, 0x0d3a, 0x0d4e, 0x0d4f, 0x0d54, 0x0d55, 0x0d56].includes(cp))
            return false;
        const offset = cp & 0x7f;
        return offset <= 0x03 || (offset >= 0x3a && offset <= 0x4f && offset !== 0x3d) || (offset >= 0x51 && offset <= 0x57) || offset === 0x62 || offset === 0x63;
    }

    // Whether `letter` is a kana or a kanji, which M PLUS 1 draws and Geist doesn't: CJK's
    // ideographs through Extension G (U+3134F), its compatibility ones, and full- and half-width
    // kana.
    function japanese(letter: string): bool {
        const cp = letter.codePointAt(0) ?? 0;
        return (cp >= 0x3040 && cp <= 0x30ff) || (cp >= 0x3400 && cp <= 0x4dbf) || (cp >= 0x4e00 && cp <= 0x9fff) || (cp >= 0xf900 && cp <= 0xfaff) || (cp >= 0xff66 && cp <= 0xff9f) || (cp >= 0x20000 && cp <= 0x3134f);
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.control
        color: root.danger ? Tokens.color.error : root.onDialog ? (root.day ? Tokens.color.outline_variant : Tokens.color.surface_container) : K.Look.mix(K.Look.mix(Tokens.color.surface_container_highest, Tokens.color.surface_bright, root.day ? 0 : root.lift * Tokens.elevation.lighter_at_night), Tokens.color.primary, Tokens.opacity.tint * root.lit)
    }

    K.Icon {
        id: symbol

        x: K.Look.snap((root.side - width) / 2, root.dpr)
        y: K.Look.snap((root.side - height) / 2, root.dpr)
        visible: !root.pictured && !root.counts && root.icon !== ""
        name: root.icon
        size: root.glyph
        color: root.ink

        // Lit with a picked lg choice card, it glows near as far as the card's light.
        K.LitContent {
            follows: true
            light: root.lit
            kept: root.kept
            which: "near"
            signs: root.signs
            copy: K.Icon {
                name: symbol.name
                size: symbol.size
            }
        }
    }

    K.Text {
        objectName: "count"
        x: K.Look.snap((root.side - width) / 2, root.dpr)
        y: K.Look.snap((root.side - height) / 2, root.dpr)
        visible: root.counts && !root.pictured
        text: root.count > 99 ? "99+" : String(root.count)
        style: Tokens.type.body_strong
        color: root.ink
    }

    // The initial, centred across on its advance and down on its ink, on whole device pixels as
    // iced places it: its box is the style's line tall and centred on the tile, and its baseline
    // sits where the middle of its ink lands in the middle of that line. Worked in device pixels,
    // the odd one of an odd count going before the box. Made only while it shows: a Command menu
    // row with an app's icon, made on every keystroke, carries none.
    Loader {
        active: root.letter !== "" && !root.pictured

        sourceComponent: Item {
            objectName: "initial"

            // The letter's style in the family that draws it: for a kana or a kanji, which Geist
            // doesn't draw, the whole M PLUS 1 the system installs, as iced picks it, since an
            // app's name can start with a character the bundled accents don't hold. Qt's own
            // fallback would draw it in any CJK font the machine has.
            readonly property QtObject font: QtObject {
                readonly property string family: root.japanese(root.letter) ? Tokens.font.jpNames : root.letterStyle.family
                readonly property int weight: root.letterStyle.weight
                readonly property int size: root.letterStyle.size
                readonly property int line: root.letterStyle.line
                readonly property bool tabular: false
            }
            readonly property real middle: K.Ink.middle(font, root.letter)
            readonly property real advance: K.Advances.of(font, /[^\x00-\x7f]/.test(root.letter), root.letter)
            readonly property int sideDevice: Math.round(root.side * root.dpr)
            readonly property int lineDevice: Math.round(root.letterStyle.line * root.dpr)
            readonly property int widthDevice: Math.ceil(advance * root.dpr - 1e-3)
            readonly property int leftDevice: Math.floor((sideDevice - widthDevice) / 2 + 0.5)
            readonly property int topDevice: Math.floor((sideDevice - lineDevice) / 2 + 0.5)
            readonly property int baselineDevice: Math.floor(lineDevice / 2 + middle * root.letterStyle.size * root.dpr + 0.5)
            readonly property var probe: ({
                    role: "text",
                    content: root.letter,
                    natural: {
                        width: advance,
                        height: root.letterStyle.line
                    }
                })

            x: leftDevice / root.dpr
            y: topDevice / root.dpr
            width: widthDevice / root.dpr
            height: lineDevice / root.dpr

            Text {
                y: parent.baselineDevice / root.dpr - baselineOffset
                text: root.letter
                color: root.ink
                font.family: parent.font.family
                font.weight: root.letterStyle.weight
                font.pixelSize: root.letterStyle.size
                font.hintingPreference: Font.PreferNoHinting
                renderType: Text.NativeRendering
            }
        }
    }

    // Made only for an icon not met before: a Command menu row, made on every keystroke, carries
    // none.
    Loader {
        active: root.drawing === undefined && root.drawn.toString() !== ""

        sourceComponent: K.DrawingMeasure {
            source: root.drawn
            onMeasured: root.measured += 1
        }
    }

    Image {
        id: app

        // Each device pixel is drawn from four of the picture's, so an edge that falls between two
        // pixels is as sharp as the icon drawn there would be.
        readonly property real oversampled: 2

        visible: false
        source: root.drawing ? root.drawn : ""
        asynchronous: true
        fillMode: Image.PreserveAspectFit
        sourceSize: Qt.size(Math.ceil(placed.place.width * app.oversampled), Math.ceil(placed.place.height * app.oversampled))
    }

    ShaderEffect {
        id: placed

        readonly property real side: Math.round(root.side * root.dpr)
        readonly property real corner: Tokens.radius.control * root.dpr
        readonly property rect place: root.drawing ? K.Drawings.place(root.drawing, placed.side, Tokens.space.s4 * root.dpr) : Qt.rect(0, 0, 1, 1)
        readonly property var source: app

        objectName: "placed"
        anchors.fill: parent
        visible: app.status === Image.Ready
        fragmentShader: "shaders/placed.frag.qsb"
    }

    // The photo's path only exists while there is a photo: a row of the Command menu, made on
    // every keystroke, carries no effect it doesn't use.
    Loader {
        id: photoPath

        anchors.fill: parent
        active: root.photo.toString() !== "" && !root.counts

        sourceComponent: Item {
            readonly property bool ready: cover.status === Image.Ready

            Image {
                id: cover

                objectName: "cover"
                anchors.fill: parent
                visible: false
                source: root.photo
                asynchronous: true
                fillMode: Image.PreserveAspectCrop
                sourceSize: Qt.size(Math.ceil(width * root.dpr), Math.ceil(height * root.dpr))
            }

            // HAZARD: the mask's texture exists from the moment there is a photo, not from the
            // moment it has loaded. Made in the same frame as the effect starts drawing, the
            // effect kept an empty mask, and a card that didn't move again showed a blank tile.
            Rectangle {
                id: corners

                objectName: "corners"
                anchors.fill: parent
                radius: Tokens.radius.control
                visible: false
                layer.enabled: true
            }

            MultiEffect {
                anchors.fill: parent
                visible: cover.status === Image.Ready
                source: cover
                maskEnabled: true
                maskSource: corners
                maskThresholdMin: 0.5
                maskSpreadAtMin: 1
            }
        }
    }
}
