import QtQuick
import QtTest
import KubaOS.Components as K

// Another program's markup: its tags and entities read, its words broken into lines.
TestCase {
    id: suite

    name: "Markup"

    K.Markup {
        id: markup
    }

    function init() {
        markup.room = Infinity;
    }

    function test_a_bold_run_is_strong_and_the_words_round_it_are_not() {
        markup.words = "Installed <b>14 updates</b>, done";
        compare(markup.runs.map(run => run.text), ["Installed ", "14 updates", ", done"]);
        compare(markup.runs.map(run => run.strong), [false, true, false]);
    }

    function test_a_tag_inside_another_keeps_the_outer_look_and_takes_the_inner_colour() {
        markup.words = '<i><a href="x">see <b>this</b></a></i>';
        compare(markup.runs[0].ink, "link");
        const inner = markup.runs[1];
        verify(inner.strong && inner.slanted && inner.link);
        compare(inner.ink, "strong");
    }

    function test_entities_show_once_and_other_tags_as_written() {
        markup.words = "&lt;b&gt; &amp;lt; <tt>code</tt></b>";
        compare(markup.probe.content, "<b> &lt; <tt>code</tt>");
    }

    function test_words_break_where_they_run_out_of_room_and_at_their_own_breaks() {
        markup.words = "one <b>two</b> three\nfour";
        compare(markup.lines.length, 2);
        markup.room = markup.naturalWidth - 1;
        compare(markup.lines.map(line => line.map(part => part.text).join("")), ["one two", "three", "four"]);
    }

    function test_a_word_of_two_looks_never_breaks_inside() {
        markup.words = "one t<b>w</b>o";
        markup.room = markup.naturalWidth - 1;
        compare(markup.lines.map(line => line.map(part => part.text).join("")), ["one", "two"]);
    }
}
