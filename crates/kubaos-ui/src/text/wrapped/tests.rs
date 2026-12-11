use super::pieces;

#[test]
fn a_line_ends_after_a_space_or_a_hyphen_before_a_letter_and_never_in_a_path() {
    assert_eq!(
        pieces("opening /dev/nvme0n1 with-out -x --zap-all"),
        ["opening ", "/dev/nvme0n1 ", "with-", "out ", "-x ", "--zap-", "all"]
    );
}
