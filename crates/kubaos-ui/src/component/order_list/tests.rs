use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;

use super::moved_by_key;

#[test]
fn alt_with_an_arrow_moves_a_place() {
    let up = Key::Named(Named::ArrowUp);
    let down = Key::Named(Named::ArrowDown);
    assert_eq!(moved_by_key(&up, Modifiers::ALT, 1, 3), Some(0));
    assert_eq!(moved_by_key(&down, Modifiers::ALT, 1, 3), Some(2));
}

#[test]
fn the_ends_and_other_keys_move_nothing() {
    let up = Key::Named(Named::ArrowUp);
    let down = Key::Named(Named::ArrowDown);
    assert_eq!(moved_by_key(&up, Modifiers::ALT, 0, 3), None);
    assert_eq!(moved_by_key(&down, Modifiers::ALT, 2, 3), None);
    assert_eq!(moved_by_key(&up, Modifiers::empty(), 1, 3), None);
    assert_eq!(moved_by_key(&Key::Named(Named::Enter), Modifiers::ALT, 1, 3), None);
}
