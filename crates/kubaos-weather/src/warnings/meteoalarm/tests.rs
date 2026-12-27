use super::*;
use crate::testing;
use crate::testing::at;
use crate::warnings::sources;

#[test]
fn a_feed_lists_each_warning_with_its_areas_times_and_document() {
    let entries = feed(testing::FEED_POLAND).expect("a feed");

    assert_eq!(entries.len(), 3);
    let fog = &entries[0];
    assert_eq!(fog.areas, ["PL3261"]);
    assert_eq!(fog.event, "Yellow Fog warning");
    assert_eq!(fog.sent, at("2026-12-25T11:10:00Z"));
    assert_eq!(fog.onset, at("2026-12-25T23:00:00Z"));
    assert_eq!(fog.expires, at("2026-12-26T11:00:00Z"));
    assert_eq!(
        fog.document,
        "https://feeds.meteoalarm.org/api/v1/warnings/feeds-poland/e0d74568-ed8d-42e9-b48d-ee61b9925fd0"
    );
    assert!(fog.polygons.is_empty());
}

#[test]
fn a_warning_is_in_force_from_its_onset_until_it_expires() {
    let fog = &feed(testing::FEED_POLAND).expect("a feed")[0];

    assert!(!fog.in_force(at("2026-12-25T22:59:59Z")));
    assert!(fog.in_force(at("2026-12-25T23:00:00Z")));
    assert!(!fog.in_force(at("2026-12-26T11:00:00Z")));
}

#[test]
fn the_united_kingdoms_warnings_carry_their_polygons() {
    let entries = feed(testing::FEED_UK).expect("a feed");

    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.areas.is_empty()));
    let flood = &entries[0];
    assert_eq!(flood.polygons.len(), 1);
    assert_eq!(flood.polygons[0][0], (50.7875, -0.94139));
}

#[test]
fn an_area_given_by_its_emma_id_and_by_its_polygon_is_one_area() {
    let entries = feed(testing::FEED_NETHERLANDS).expect("a feed");

    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].areas, ["NL805"]);
    assert!(entries[0].polygons.is_empty());
    assert!(entries[1].areas.is_empty());
    assert_eq!(entries[1].polygons.len(), 1);
    assert_eq!(entries[0].area, entries[1].area);
    assert_eq!(entries[0].document, entries[1].document);
}

#[test]
fn a_warning_given_by_another_code_is_known_by_the_emma_id_of_its_link() {
    let entries = feed(testing::FEED_FRANCE).expect("a feed");

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].areas, ["FR003"]);
    assert!(entries[0].polygons.is_empty());
}

#[test]
fn the_areas_of_one_warning_are_told_apart() {
    let entries = feed(testing::FEED_POLAND).expect("a feed");

    assert_ne!(entries[0].area, entries[1].area);
    assert!(entries[0].area.ends_with("?index_info=1&index_area=0"));
}

#[test]
fn what_is_not_a_feed_is_refused() {
    assert!(feed(b"<html><body>Not here</body></html>").is_err());
    assert!(feed(b"{\"page\": {}}").is_err());
    assert!(feed(b"").is_err());
}

#[test]
fn a_cap_document_holds_its_words_in_each_language_with_its_level() {
    let alert = alert(testing::CAP_POLAND).expect("a CAP document");

    assert_eq!(alert.sender, "https://www.imgw.pl");
    assert_eq!(alert.sent, at("2026-12-25T11:10:00Z"));
    assert_eq!(alert.infos.len(), 2);
    assert_eq!(alert.block(1).expect("the English block").level, Some(2));
    let polish = alert.words(1, "pl").expect("Polish");
    assert_eq!(polish.event, "Żółty alert na gęsta mgła");
    let english = alert.words(1, "de").expect("English, for a language it lacks");
    assert_eq!(english.event, "Yellow Fog warning");
    assert!(english.description.starts_with("It is forecasted dense fog"));
}

/// The Polish document with `from` replaced by `to`.
fn polish_with(changes: &[(&str, &str)]) -> Alert {
    let mut body = String::from_utf8(testing::CAP_POLAND.to_vec()).expect("text");
    for (from, to) in changes {
        assert!(body.contains(from), "{from}");
        body = body.replace(from, to);
    }
    alert(body.as_bytes()).expect("a CAP document")
}

#[test]
fn a_level_falls_back_on_the_severity() {
    let severe = polish_with(&[
        ("<valueName>awareness_level</valueName>", "<valueName>other</valueName>"),
        ("<severity>Moderate</severity>", "<severity>Severe</severity>"),
    ]);

    assert_eq!(severe.block(0).expect("a block").level, Some(3));
}

#[test]
fn a_minor_severity_alone_is_no_level_and_never_green() {
    let minor = polish_with(&[
        ("<valueName>awareness_level</valueName>", "<valueName>other</valueName>"),
        ("<severity>Moderate</severity>", "<severity>Minor</severity>"),
    ]);
    let block = minor.block(0).expect("a block");

    assert_eq!(block.level, None);
    assert!(!block.green());
}

#[test]
fn an_awareness_level_of_one_is_green() {
    let green = polish_with(&[("2; yellow; Moderate", "1; green; Minor")]);

    assert!(green.block(0).expect("a block").green());
}

#[test]
fn a_reader_in_bokmal_or_nynorsk_reads_a_block_in_norwegian() {
    let norwegian = polish_with(&[("<language>pl-PL</language>", "<language>no</language>")]);

    assert_eq!(
        norwegian.words(1, "nb").expect("words").event,
        "Żółty alert na gęsta mgła"
    );
    assert_eq!(
        norwegian.words(1, "nn").expect("words").event,
        "Żółty alert na gęsta mgła"
    );
    assert_eq!(norwegian.words(1, "sv").expect("words").event, "Yellow Fog warning");
}

#[test]
fn the_words_come_from_a_block_that_says_the_same_as_the_one_named() {
    let later = polish_with(&[(
        "<expires>2026-12-26T12:00:00+01:00</expires>\n    <senderName>IMGW-PIB Centralne",
        "<expires>2026-12-27T12:00:00+01:00</expires>\n    <senderName>IMGW-PIB Centralne",
    )]);

    assert_eq!(
        later.words(1, "pl").expect("words").event,
        "Yellow Fog warning",
        "the Polish block ends a day later: it says something else"
    );
}

#[test]
fn a_block_at_another_level_is_another_warning() {
    // The Polish block comes first.
    let body = String::from_utf8(testing::CAP_POLAND.to_vec()).expect("text").replacen(
        "<value>2; yellow; Moderate</value>",
        "<value>3; orange; Severe</value>",
        1,
    );
    let orange = alert(body.as_bytes()).expect("a CAP document");

    assert_eq!(orange.block(0).expect("the Polish block").level, Some(3));
    assert_eq!(orange.words(1, "pl").expect("words").event, "Yellow Fog warning");
}

#[test]
fn an_entry_names_the_info_block_it_stands_for() {
    let entries = feed(testing::FEED_POLAND).expect("a feed");

    assert!(entries.iter().all(|entry| entry.info == 1));
    assert_eq!(feed(testing::FEED_NETHERLANDS).expect("a feed")[0].info, 0);
}

#[test]
fn an_entry_whose_document_is_not_meteoalarms_is_left_out() {
    let body = String::from_utf8(testing::FEED_POLAND.to_vec())
        .expect("text")
        .replacen(
            "https://feeds.meteoalarm.org/api/v1/warnings/feeds-poland/e0d74568",
            "https://elsewhere.example/{a,b}/e0d74568",
            1,
        );

    let entries = feed(body.as_bytes()).expect("a feed");

    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|entry| entry.document.starts_with(sources::DOCUMENTS))
    );
}

#[test]
fn a_body_nested_too_deep_is_refused_before_it_is_parsed() {
    let deep = format!("<feed>{}{}</feed>", "<a>".repeat(10_000), "</a>".repeat(10_000));
    let shallow_enough = format!("<feed>{}{}</feed>", "<a>".repeat(40), "</a>".repeat(40));

    assert!(matches!(feed(deep.as_bytes()), Err(ReadError::Deep)));
    assert!(matches!(alert(deep.as_bytes()), Err(ReadError::Deep)));
    assert!(matches!(feed(shallow_enough.as_bytes()), Err(ReadError::Shape(_))));
}

#[test]
fn a_tag_closed_inside_quotes_an_instruction_or_a_comment_does_not_hide_its_depth() {
    let quoted = format!("<feed>{}</feed>", r#"<a b="/>">"#.repeat(10_000));
    let instruction = format!("<feed>{}</feed>", "<a><?p ></a>?>".repeat(10_000));
    let siblings = format!("<feed>{}</feed>", r#"<x t="a>b"/>"#.repeat(100));
    // The reader takes `<!-->` for a comment's opening, whose text runs to the next `-->`.
    let comment = format!("<feed><!--><![CDATA[-->{}", "<a>".repeat(100_000));

    assert!(matches!(feed(quoted.as_bytes()), Err(ReadError::Deep)));
    assert!(matches!(alert(quoted.as_bytes()), Err(ReadError::Deep)));
    assert!(matches!(feed(instruction.as_bytes()), Err(ReadError::Deep)));
    assert!(matches!(feed(comment.as_bytes()), Err(ReadError::Deep)));
    assert!(matches!(alert(comment.as_bytes()), Err(ReadError::Deep)));
    assert!(
        matches!(feed(siblings.as_bytes()), Err(ReadError::Shape(_))),
        "a `>` in a value closes nothing"
    );
}

#[test]
fn the_named_block_gives_its_own_words_when_it_is_in_the_readers_language() {
    // The Polish block comes first; it is in English too now, with its Polish words.
    let both_english = polish_with(&[("<language>pl-PL</language>", "<language>en-GB</language>")]);

    assert_eq!(both_english.words(1, "en").expect("words").event, "Yellow Fog warning");
    assert_eq!(
        both_english.words(0, "en").expect("words").event,
        "Żółty alert na gęsta mgła"
    );
}

#[test]
fn a_block_warning_of_another_hazard_is_another_warning() {
    // The Polish block comes first.
    let body = String::from_utf8(testing::CAP_POLAND.to_vec()).expect("text").replacen(
        "<value>4; Fog</value>",
        "<value>1; Wind</value>",
        1,
    );
    let wind = alert(body.as_bytes()).expect("a CAP document");

    assert_eq!(wind.words(1, "pl").expect("words").event, "Yellow Fog warning");
}

#[test]
fn a_reader_in_nynorsk_reads_the_nynorsk_block_before_the_bokmal_one() {
    // The Polish block comes first.
    let body = String::from_utf8(testing::CAP_POLAND.to_vec())
        .expect("text")
        .replace("<language>pl-PL</language>", "<language>nb-NO</language>")
        .replace("<language>en-GB</language>", "<language>nn-NO</language>");
    let norwegian = alert(body.as_bytes()).expect("a CAP document");

    assert_eq!(norwegian.words(0, "nn").expect("words").language, "nn-NO");
    assert_eq!(norwegian.words(1, "nb").expect("words").language, "nb-NO");
    assert_eq!(norwegian.words(0, "no").expect("words").language, "nb-NO");
}
