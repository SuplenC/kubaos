use super::bead::Place;
use super::steps_word;

#[test]
fn the_steps_before_the_current_one_are_done_and_the_rest_to_do() {
    assert_eq!(Place::of(0, 1), Place::Done);
    assert_eq!(Place::of(1, 1), Place::Current);
    assert_eq!(Place::of(2, 1), Place::Todo);
}

#[test]
fn a_stepper_names_how_many_steps_it_has() {
    assert_eq!(steps_word(3), "3-steps");
    assert_eq!(steps_word(5), "5-steps");
}
