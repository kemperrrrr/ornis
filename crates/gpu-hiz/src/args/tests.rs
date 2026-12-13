use super::{GROUP_LIMIT, LEVEL_WORDS, TEST_WORKGROUP, level_count_word, test_groups};

/// No candidate needs no workgroup; one more than a whole workgroup needs
/// a second.
#[test]
fn the_groups_cover_the_count() {
    assert_eq!(test_groups(0), 0);
    assert_eq!(test_groups(1), 1);
    assert_eq!(test_groups(TEST_WORKGROUP), 1);
    assert_eq!(test_groups(TEST_WORKGROUP + 1), 2);
    assert_eq!(test_groups(4_004), 63);
}

/// A count past what one dispatch covers stops at the limit.
#[test]
fn the_groups_stop_at_the_limit() {
    assert_eq!(test_groups(GROUP_LIMIT * TEST_WORKGROUP), GROUP_LIMIT);
    assert_eq!(test_groups(u32::MAX), GROUP_LIMIT);
}

/// Level records sit a level stride apart; the count word is relative to
/// the level's record.
#[test]
fn the_count_word_steps_by_level() {
    assert_eq!(level_count_word(0, 1), 1);
    assert_eq!(level_count_word(1, 1), LEVEL_WORDS + 1);
    assert_eq!(level_count_word(3, 6), 3 * LEVEL_WORDS + 6);
}
