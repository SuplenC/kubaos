use super::Item;
use super::change::Way;
use super::change::changed;
use crate::icon::Icon;

fn ways(old: &[&Item], next: &[&Item]) -> Vec<(Item, Way)> {
    let owned = |items: &[&Item]| items.iter().copied().cloned().collect::<Vec<_>>();
    changed(&owned(old), &owned(next))
        .into_iter()
        .map(|slot| (slot.item, slot.way))
        .collect()
}

fn battery(share: &str) -> Item {
    Item::paired(Item::symbol(Icon::BatteryFull), Item::words(share))
}

#[test]
fn new_words_arrive_after_the_old_ones_that_leave() {
    let (old, new) = (Item::words("PL"), Item::words("EN"));

    let found = ways(&[&old], &[&new]);

    assert_eq!(found, [(old, Way::Leaves), (new, Way::Arrives)]);
}

#[test]
fn what_is_in_both_stays_where_it_was() {
    let (wifi, sound) = (Item::symbol(Icon::Wifi), Item::symbol(Icon::VolumeUp));

    let found = ways(&[&sound], &[&wifi, &sound]);

    assert_eq!(found, [(wifi, Way::Arrives), (sound, Way::Stays)]);
}

#[test]
fn only_the_value_of_a_pair_changes() {
    let found = changed(&[battery("87%")], &[battery("86%")]);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].way, Way::Stays);
    let inside: Vec<Way> = found[0].inside.iter().map(|slot| slot.way).collect();
    assert_eq!(inside, [Way::Stays, Way::Leaves, Way::Arrives]);
}

#[test]
fn a_pair_never_changes_inside_into_a_capsule() {
    let ringing = Item::ringing(Item::symbol(Icon::Timer), Item::words("+0:12"));

    let found = ways(&[&battery("87%")], &[&ringing]);

    assert_eq!(found, [(battery("87%"), Way::Leaves), (ringing, Way::Arrives)]);
}
