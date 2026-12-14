use super::Ruler;
use super::broken;
use super::pieces;
use crate::tokens::Type;

/// `words` in lines in a room `figures` of mono's characters wide.
fn lines(words: &str, figures: f32) -> Vec<&str> {
    let ruler = Ruler::new(Type::Mono);
    let room = ruler.width("0") * figures + 0.5;
    let lines = broken(words, &ruler, room);
    lines.into_iter().map(|line| &words[line]).collect()
}

#[test]
fn a_line_ends_after_a_space_or_a_hyphen_before_a_letter_and_never_in_a_path() {
    assert_eq!(
        pieces("opening /dev/nvme0n1 with-out -x --zap-all"),
        ["opening ", "/dev/nvme0n1 ", "with-", "out ", "-x ", "--zap-", "all"]
    );
}

#[test]
fn a_path_that_does_not_fit_after_a_word_takes_the_next_line_whole() {
    assert_eq!(
        lines("copying to /mnt/nix/store now", 16.0),
        ["copying to", "/mnt/nix/store", "now"]
    );
}

#[test]
fn a_path_wider_than_its_room_runs_on_where_the_room_ends() {
    assert_eq!(lines("to /mnt/nix/store now", 10.0), ["to", "/mnt/nix/s", "tore now"]);
}

#[test]
fn line_breaks_in_the_words_are_kept() {
    assert_eq!(lines("one two\n\nthree", 7.0), ["one two", "", "three"]);
}

#[test]
fn counting_a_monospaced_line_measures_it_as_shaping_does() {
    let ruler = Ruler::new(Type::Mono);
    let words = "nix copy --to /mnt --no-check-sigs /run/current-system => ok != fi";

    let shaped = crate::text::advance(words, Type::Mono);

    assert!((ruler.width(words) - shaped).abs() < 1e-2);
}
