//! What stays, leaves and arrives as a pill's content changes.

use super::Content;
use super::Item;

/// What an item does in the row while the row changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    Stays,
    Leaves,
    Arrives,
}

/// One item's place in the row: what it does, and the rows inside it that change with it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Slot {
    pub item: Item,
    pub way: Way,
    /// The places of the items inside it, for a row of them.
    pub inside: Vec<Slot>,
}

impl Slot {
    fn new(item: &Item, way: Way) -> Slot {
        Slot {
            item: item.clone(),
            way,
            inside: still(item.inside()),
        }
    }
}

/// The places of `items` at rest.
pub(super) fn still(items: &[Item]) -> Vec<Slot> {
    items.iter().map(|item| Slot::new(item, Way::Stays)).collect()
}

/// The places while the row changes from `old` to `next`, in order: what is in both stays, what
/// only `old` has leaves where it was, and what only `next` has arrives where it will be. A row
/// inside both stays too, and changes inside the same way.
pub(super) fn changed(old: &[Item], next: &[Item]) -> Vec<Slot> {
    let mut from = 0;
    let kept: Vec<Option<usize>> = next
        .iter()
        .map(|item| {
            let rest = &old[from..];
            let found = rest
                .iter()
                .position(|other| other == item)
                .or_else(|| rest.iter().position(|other| alike(other, item)))?;
            let at = from + found;
            from = at + 1;
            Some(at)
        })
        .collect();
    let mut slots = Vec::new();
    let mut arriving = next.iter().zip(&kept).peekable();
    for (index, was) in old.iter().enumerate() {
        if !kept.contains(&Some(index)) {
            slots.push(Slot::new(was, Way::Leaves));
            continue;
        }
        for (item, at) in arriving.by_ref() {
            if at.is_some() {
                slots.push(Slot {
                    inside: changed(was.inside(), item.inside()),
                    ..Slot::new(item, Way::Stays)
                });
                break;
            }
            slots.push(Slot::new(item, Way::Arrives));
        }
    }
    slots.extend(arriving.map(|(item, _)| Slot::new(item, Way::Arrives)));
    slots
}

/// Whether one can change inside into the other: two rows of the same look.
fn alike(a: &Item, b: &Item) -> bool {
    match (&a.0, &b.0) {
        (Content::Paired(_), Content::Paired(_)) => true,
        (Content::Capsule(x, _), Content::Capsule(y, _)) => x == y,
        _ => false,
    }
}
