import QtQuick
import QtTest
import KubaOS.Components as K

// What keeps `K.Text` cheap enough for the Command menu's keystroke: a text is measured once, in
// the shared metrics, and key hints past their room are left out whole; and where it cuts words
// kept to several lines.
TestCase {
    id: suite

    name: "Text"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 600
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 200

    Component {
        id: text

        K.Text {
            style: K.Tokens.type.body_strong
            maximumLines: 1
        }
    }

    Component {
        id: hints

        K.KeyHints {
            text: "↵ Open · Tab Enter app · ⌃K Actions"
        }
    }

    function init() {
        K.Advances.widths.clear();
    }

    function test_a_text_that_fits_is_measured_once_as_it_is_made() {
        const before = K.Advances.widths.size;

        const made = createTemporaryObject(text, suite, {
            text: `Measured once ${Date.now()}`
        });

        verify(made.implicitWidth > 0);
        compare(K.Advances.widths.size, before + 1);
    }

    function test_the_same_words_again_are_not_measured_again() {
        const words = `Measured before ${Date.now()}`;
        createTemporaryObject(text, suite, {
            text: words
        });
        const before = K.Advances.widths.size;

        const again = createTemporaryObject(text, suite, {
            text: words
        });

        verify(again.implicitWidth > 0);
        compare(K.Advances.widths.size, before);
    }

    function test_a_text_measures_as_its_words_do_rounded_up_to_a_pixel() {
        const made = createTemporaryObject(text, suite, {
            text: "Firefox Web Browser"
        });

        const words = K.Advances.of(K.Tokens.type.body_strong, false, "Firefox Web Browser");
        compare(made.implicitWidth, K.Look.snapUp(words, 1));
    }

    // The rows "H" inks: its feet stand on the baseline.
    function feet(made: Item): int {
        const image = grabImage(made);
        const blank = image.pixel(0, 0);
        for (let y = made.height - 1; y >= 0; y--) {
            for (let x = 0; x < made.width; x++) {
                if (!Qt.colorEqual(image.pixel(x, y), blank))
                    return y + 1;
            }
        }
        return 0;
    }

    function test_a_line_stands_on_the_baseline_iced_gives_it_data(): var {
        return ["caption", "label", "body_strong", "subheading", "heading", "headline", "title", "display", "hero_number"].map(name => ({
                    tag: name,
                    style: K.Tokens.type[name]
                }));
    }

    // The font's height centred in the line, its baseline on the nearest pixel, in whichever font
    // draws it: the checks' sandbox has none of KubaOS's.
    function test_a_line_stands_on_the_baseline_iced_gives_it(data: var): void {
        const made = createTemporaryObject(text, suite, {
            text: "H",
            style: data.style
        });
        const metrics = K.Advances.metricsFor(K.Advances.fontKey(data.style, false, false), data.style, false, false);
        const ascent = metrics.ascent / K.Advances.precision;
        const descent = metrics.descent / K.Advances.precision;

        compare(suite.feet(made), Math.round((data.style.line - ascent - descent) / 2 + ascent));
    }

    function test_markup_is_drawn_where_the_words_keep_to_one_line() {
        const made = createTemporaryObject(text, suite, {
            text: "Firefox",
            markup: "<font color=\"red\">Fi</font>refox"
        });

        verify(made.lit);
        compare(made.implicitWidth, K.Look.snapUp(K.Advances.of(K.Tokens.type.body_strong, false, "Firefox"), 1));
    }

    function test_a_word_wider_than_the_room_is_cut_on_its_one_line() {
        const made = createTemporaryObject(text, suite, {
            text: "/home/someone/Projects/a/very/long/path/without/a/single/space/in/it",
            maximumLines: 3,
            room: 120
        });
        const drawn = made.children[0];

        compare(made.implicitHeight, K.Tokens.type.body_strong.line);
        compare(drawn.lineCount, 1);
        verify(drawn.truncated);
    }

    function test_one_line_is_cut_after_the_last_letter_that_fits_at_every_width() {
        const words = "Every 5 minutes while on AC power, hourly on battery";
        const style = K.Tokens.type.body_strong;
        const wide = kept => K.Advances.of(style, true, `${words.slice(0, kept).replace(/ +$/, "")}…`);
        const made = createTemporaryObject(text, suite, {
            text: words
        });

        for (let room = 60; room <= 300; room += 7) {
            made.room = room;
            const shown = made.children[0].text;

            verify(shown.endsWith("…"));
            const kept = shown.length - 1;
            verify(words.startsWith(shown.slice(0, kept)));
            verify(wide(kept) <= room + 1e-3, `${room}: ${shown}`);
            // A space left at the cut goes with it, so the next letter is past any.
            const next = words.slice(0, kept + 1).endsWith(" ") ? kept + 2 : kept + 1;
            verify(wide(next) > room, `${room}: ${shown}`);
        }
    }

    function test_several_lines_are_cut_after_a_whole_word_at_every_width() {
        const words = "The specimen's shots came out clean: all of them, in both modes, at every scale it draws.";
        const made = createTemporaryObject(text, suite, {
            text: words,
            maximumLines: 2
        });

        for (let room = 120; room <= 600; room += 7) {
            made.room = room;
            const shown = made.lines.map(line => line.text).join(" ");

            verify(made.lines.length <= 2);
            verify(made.lines.every(line => line.width <= room));
            verify(!made.children[0].truncated);
            if (shown === words)
                continue;
            verify(shown.endsWith("…"));
            const kept = shown.slice(0, -1);
            verify(words.startsWith(kept));
            verify(/^[,;:]? /.test(words.slice(kept.length)), `${room}: ${shown}`);
        }
    }

    function test_one_line_cut_past_a_hyphen_gains_no_space() {
        const words = "/dev/disk/by-id/nvme-Samsung_SSD_990_PRO and the rest of it";
        const made = createTemporaryObject(text, suite, {
            text: words,
            room: 200
        });

        compare(made.lines.length, 1);
        compare(made.lines[0].text, words);
    }

    function test_a_path_wider_than_its_room_runs_on_where_the_room_ends() {
        const path = "/run/current-system/sw/bin/a-rather-long-name";
        const made = createTemporaryObject(text, suite, {
            text: `copied to ${path}`,
            maximumLines: 0,
            room: 120
        });

        const shown = made.lines.map(line => line.text);
        compare(shown[0], "copied to");
        compare(shown.slice(1).join(""), path);
        verify(made.lines.every(line => line.width <= 120));
    }

    function test_marked_words_are_cut_at_the_letter_plain_ones_are() {
        const words = "Notes & <drafts> kept for the spring";
        const options = {
            text: words,
            maximumLines: 1,
            room: 130
        };
        const plain = createTemporaryObject(text, suite, options);
        const marked = createTemporaryObject(text, suite, Object.assign({
            markup: "Notes &amp; <font color=\"#ff0000\">&lt;drafts&gt;</font> kept for the spring"
        }, options));

        const shown = marked.cutMarkup(marked.markup, marked.short.length - 1);
        compare(marked.short, plain.short);
        compare(shown.replace(/<[^>]*>/g, "").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">"), plain.short);
        verify(shown.includes("</font>"));
    }

    function test_several_lines_hold_every_word_when_they_fit() {
        const made = createTemporaryObject(text, suite, {
            text: "Two short\nlines",
            maximumLines: 2,
            room: 300
        });

        compare(made.lines.map(line => line.text), ["Two short", "lines"]);
    }

    // The hints' delegates, in order, in the hints' one line; the Repeater is a child there too.
    function hintsOf(hints: Item): var {
        return Array.from(hints.children[0].children).filter(child => child.index !== undefined);
    }

    function test_hints_past_the_room_are_left_out_whole() {
        const all = createTemporaryObject(hints, suite);

        const cut = createTemporaryObject(hints, suite, {
            room: all.implicitWidth - 1
        });

        compare(suite.hintsOf(cut).map(hint => hint.visible), [true, true, false]);
        const second = suite.hintsOf(cut)[1];
        compare(cut.implicitWidth, second.x + second.width);
    }
}
