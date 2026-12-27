use super::Ink;
use super::lay_out;
use super::runs;

fn read(words: &str) -> String {
    runs(words).into_iter().map(|run| run.words).collect()
}

#[test]
fn a_bold_run_is_strong_and_the_words_round_it_are_not() {
    let runs = runs("Installed <b>14 updates</b>, done");
    let looks: Vec<(&str, bool)> = runs.iter().map(|run| (run.words.as_str(), run.strong)).collect();
    assert_eq!(looks, [("Installed ", false), ("14 updates", true), (", done", false)]);
}

#[test]
fn a_link_is_lit_and_its_address_is_not_shown() {
    let runs = runs(r#"At <a href="https://kubaos.dev/notes">kubaos.dev</a>"#);
    assert_eq!(runs[1].words, "kubaos.dev");
    assert!(runs[1].link);
    assert_eq!(runs[1].ink, Ink::Link);
}

#[test]
fn a_tag_inside_another_keeps_the_outer_look_and_takes_the_inner_colour() {
    let runs = runs(r#"<i><a href="x">see <b>this</b></a></i>"#);
    assert!(runs[1].strong && runs[1].slanted && runs[1].link);
    assert_eq!(runs[0].ink, Ink::Link);
    assert_eq!(runs[1].ink, Ink::Strong);
}

#[test]
fn entities_show_as_their_characters_once() {
    assert_eq!(
        read("&lt;b&gt; &quot;a&quot; &apos;b&apos; &amp; &amp;lt;"),
        "<b> \"a\" 'b' & &lt;"
    );
}

#[test]
fn any_other_tag_shows_as_written() {
    for words in [
        "<span size=\"large\">big</span>",
        "<tt>code</tt>",
        "1 < 2 > 0",
        "<b class=\"x\">no",
        "<bold>",
        "a <",
        "&nbsp;",
    ] {
        assert_eq!(read(words), words);
    }
}

#[test]
fn a_closing_tag_with_none_open_is_dropped() {
    assert_eq!(read("done</b> now"), "done now");
}

/// `words`' lines as they read in a room `room` characters wide, every character as wide as one.
fn lines(words: &str, room: f32) -> Vec<String> {
    let wide = |words: &str| words.chars().map(|_| 1.0).sum();
    lay_out(&runs(words), room, |_, words| wide(words))
        .into_iter()
        .map(|line| line.into_iter().map(|part| part.words).collect())
        .collect()
}

#[test]
fn words_break_where_they_run_out_of_room_and_at_their_own_breaks() {
    assert_eq!(
        lines("one <b>two</b> three\n\nfour", 12.0),
        ["one two", "three", "", "four"]
    );
    assert_eq!(lines("one <b>two</b> three", 13.0), ["one two three"]);
}

#[test]
fn a_word_of_two_looks_never_breaks_inside() {
    assert_eq!(lines("one t<b>w</b>o", 6.0), ["one", "two"]);
}

#[test]
fn a_word_wider_than_the_room_has_a_line_of_its_own() {
    assert_eq!(lines("a <i>unbreakable</i> b", 5.0), ["a", "unbreakable", "b"]);
}
