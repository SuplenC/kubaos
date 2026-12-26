//! A list a scan updates while it shows, which never jumps.
//!
//! Its rows, and the labels of the sections they fall in, are kept by their key, so only what
//! changed changes: a row that arrives opens its room over `medium` and fades in over `slow`; one
//! that leaves fades and gives its room back over `medium`, taking no press; one that changes
//! place glides there over `medium`. With reduced motion a row arrives in its room and fades in
//! over `short`, leaves by fading over `short` and then giving its room back, and changes place at
//! once.
//!
//! The row under the pointer stays where it is on screen: an update that would move it plays with
//! the list scrolling as far as the rows above it open or close, and one it can't be held still
//! through waits until the pointer leaves it. The keyboard holds nothing: it stays on its row,
//! wherever an update takes that. Nor does anything hold what the person's own press changed
//! ([`Live::press`]): its × forgot a row, or its network connected and goes to the top.
//!
//! # Owns
//!
//! - [`Live`], the rows kept, and how they come, go and move; [`live_list`] and
//!   [`live_scrolling_list`], which draw it.
//!
//! # Not here
//!
//! - Which row the pointer is on, how far the list is scrolled, and asking for frames while it
//!   moves: the app's.

use std::time::Instant;

use iced::Element;
use iced::widget;

use super::ROW_GAP;
use super::ScrollingList;
use super::WELL_INSET;
use super::Well;
use super::list_label;
use super::room::Room;
use super::room::Standing;
use super::rooms;
use super::scrolling_list;
use crate::layout::Inset;
use crate::look::Look;
use crate::motion::Motion;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// What an item of a live list is, and so how tall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    OneLine,
    TwoLine,
    /// A section's label, reading this.
    Label(String),
}

impl Item {
    /// How tall its room is, its gap included; the `first` of the list stands at its top.
    fn room(&self, first: bool) -> f32 {
        let own = match self {
            Item::OneLine => Size::Row.px(),
            Item::TwoLine => Size::RowTwoLine.px(),
            Item::Label(_) if first => Type::Label.line(),
            Item::Label(_) => Type::Label.line() + Space::S12.px(),
        };
        f32::from(own + ROW_GAP.px())
    }
}

/// How a row stands in the list.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    Settled,
    Arriving(Instant),
    Leaving(Instant),
}

/// A row gliding to its place, from this far down of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Glide {
    from: f32,
    at: Instant,
}

#[derive(Debug, Clone, PartialEq)]
struct Kept<K> {
    key: K,
    item: Item,
    stage: Stage,
    glide: Option<Glide>,
}

/// The row under the pointer, which is held still, and the list it is in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointed<'k, K> {
    pub key: &'k K,
    /// How far down the list is scrolled.
    pub top: f32,
    /// How much of it shows.
    pub shown: f32,
}

/// A live list's items, as they are and as they come and go.
#[derive(Debug, Clone)]
pub struct Live<K> {
    kept: Vec<Kept<K>>,
    waiting: Option<Vec<(K, Item)>>,
    /// The row last pressed, until an update answers it.
    pressed: Option<K>,
}

impl<K: Clone + PartialEq> Live<K> {
    /// `items` settled in the list.
    pub fn new(items: impl IntoIterator<Item = (K, Item)>) -> Live<K> {
        let kept = items
            .into_iter()
            .map(|(key, item)| Kept {
                key,
                item,
                stage: Stage::Settled,
                glide: None,
            })
            .collect();
        Live {
            kept,
            waiting: None,
            pressed: None,
        }
    }

    /// The row `key` was pressed, or forgotten by its × or Delete. The update that takes it away,
    /// or to another place or under another label, is the press's answer, and shows at once
    /// wherever the pointer is.
    pub fn press(&mut self, key: K) {
        self.pressed = Some(key);
    }

    /// Brings the list to `items`: now, or once the pointer leaves the row it is on
    /// ([`Live::release`]) where that can't stay where it is on screen. The answer to a press
    /// ([`Live::press`]) never waits.
    pub fn update(
        &mut self,
        items: impl IntoIterator<Item = (K, Item)>,
        pointed: Option<Pointed<'_, K>>,
        motion: Motion,
        now: Instant,
    ) {
        let next: Vec<(K, Item)> = items.into_iter().collect();
        let answered = self.pressed.take_if(|key| answers(&settled(&self.kept), &next, key));
        if answered.is_none() && pointed.is_some_and(|pointed| self.would_move(&next, &pointed)) {
            self.waiting = Some(next);
        } else {
            self.waiting = None;
            self.play(next, motion, now);
        }
    }

    /// Plays the update that waited, the pointer having left the row.
    pub fn release(&mut self, motion: Motion, now: Instant) {
        if let Some(next) = self.waiting.take() {
            self.play(next, motion, now);
        }
    }

    /// Whether an update waits for the pointer to leave the row it is on.
    pub fn waits(&self) -> bool {
        self.waiting.is_some()
    }

    /// Lets go of the rows that have left.
    pub fn settle(&mut self, motion: Motion, now: Instant) {
        self.kept
            .retain(|kept| !matches!(kept.stage, Stage::Leaving(at) if past(motion, Duration::Medium, at, now)));
        for kept in &mut self.kept {
            if matches!(kept.stage, Stage::Arriving(at) if past(motion, Duration::Slow, at, now)) {
                kept.stage = Stage::Settled;
            }
            if kept
                .glide
                .is_some_and(|glide| past(motion, Duration::Medium, glide.at, now))
            {
                kept.glide = None;
            }
        }
    }

    /// Whether anything is still on its way, so the app draws another frame.
    pub fn moving(&self) -> bool {
        self.kept
            .iter()
            .any(|kept| kept.stage != Stage::Settled || kept.glide.is_some())
    }

    /// How tall the rooms above `key` are at `now`: while they change, the app scrolls the list by
    /// as much as this does, so the row under the pointer stays where it is.
    pub fn above(&self, key: &K, motion: Motion, now: Instant) -> f32 {
        self.kept
            .iter()
            .enumerate()
            .take_while(|(_, kept)| kept.key != *key || matches!(kept.stage, Stage::Leaving(_)))
            .map(|(index, kept)| kept.item.room(index == 0) * standing(kept, motion, now).grow)
            .sum()
    }

    /// The row the keyboard goes to from `key`, which left or is leaving: the nearest row after it,
    /// else the last one.
    pub fn heir(&self, key: &K) -> Option<&K> {
        let takes = |kept: &&Kept<K>| !matches!(kept.stage, Stage::Leaving(_)) && !matches!(kept.item, Item::Label(_));
        let at = self.kept.iter().position(|kept| kept.key == *key)?;
        let after = self.kept[at..].iter().find(takes);
        after
            .or_else(|| self.kept.iter().rev().find(takes))
            .map(|kept| &kept.key)
    }

    /// Whether bringing the list to `next` would move the row under the pointer on screen.
    fn would_move(&self, next: &[(K, Item)], pointed: &Pointed<'_, K>) -> bool {
        let before = settled(&self.kept);
        let (Some(from), Some(to)) = (place(&before, pointed.key), place(next, pointed.key)) else {
            return place(&before, pointed.key).is_some();
        };
        if reordered(&before, next, pointed.key) {
            return true;
        }
        let shift = height(&next[..to]) - height(&before[..from]);
        let padding = f32::from(super::SCROLL_INSET.px() + ROW_GAP.px());
        let overflow = padding + height(next) - pointed.shown;
        let top = pointed.top + shift;
        shift != 0.0 && (top < 0.0 || top > overflow)
    }

    /// Brings the list to `next`, each row that came, went or moved on its way from `now`.
    fn play(&mut self, next: Vec<(K, Item)>, motion: Motion, now: Instant) {
        let tops = self.tops(motion, now);
        let old = std::mem::take(&mut self.kept);
        // What leaves stays after the kept row it followed, whichever place that has now.
        let mut leavers: Vec<(Option<K>, Kept<K>)> = Vec::new();
        let mut follows = None;
        for kept in &old {
            if next.iter().any(|(key, _)| *key == kept.key) {
                follows = Some(kept.key.clone());
                continue;
            }
            let stage = match kept.stage {
                Stage::Leaving(at) => Stage::Leaving(at),
                Stage::Settled | Stage::Arriving(_) => Stage::Leaving(now),
            };
            leavers.push((follows.clone(), Kept { stage, ..kept.clone() }));
        }
        let take = |leavers: &mut Vec<(Option<K>, Kept<K>)>, after: Option<&K>| {
            let (here, rest) = std::mem::take(leavers)
                .into_iter()
                .partition(|(follows, _)| follows.as_ref() == after);
            *leavers = rest;
            let here: Vec<(Option<K>, Kept<K>)> = here;
            here.into_iter().map(|(_, kept)| kept)
        };
        self.kept.extend(take(&mut leavers, None));
        for (key, item) in next {
            let was = old.iter().find(|kept| kept.key == key);
            let stage = match was.map(|kept| kept.stage) {
                None | Some(Stage::Leaving(_)) => Stage::Arriving(now),
                Some(stage) => stage,
            };
            self.kept.push(Kept {
                key: key.clone(),
                item,
                stage,
                glide: was.and_then(|kept| kept.glide),
            });
            self.kept.extend(take(&mut leavers, Some(&key)));
        }
        if motion.is_reduced() {
            return;
        }
        let places = self.tops(motion, now);
        for ((key, place), kept) in places.into_iter().zip(&mut self.kept) {
            let was = tops.iter().find(|(old, _)| *old == key);
            let Some(&(_, was)) = was.filter(|_| kept.stage == Stage::Settled) else {
                continue;
            };
            let gliding = kept.glide.map_or(0.0, |glide| glided(glide, motion, now));
            let from = was + gliding - place;
            if from.abs() > f32::EPSILON {
                kept.glide = Some(Glide { from, at: now });
            }
        }
    }

    /// Where each room's top is at `now`.
    fn tops(&self, motion: Motion, now: Instant) -> Vec<(K, f32)> {
        let mut top = 0.0;
        self.kept
            .iter()
            .enumerate()
            .map(|(index, kept)| {
                let here = top;
                top += kept.item.room(index == 0) * standing(kept, motion, now).grow;
                (kept.key.clone(), here)
            })
            .collect()
    }

    /// Its rooms at `now`, each row as `row` draws it, told whether it still takes a press.
    fn rooms<'a, M: 'a>(
        &self,
        look: &Look,
        now: Instant,
        mut row: impl FnMut(&K, bool) -> Element<'a, M>,
    ) -> Vec<Element<'a, M>> {
        self.kept
            .iter()
            .enumerate()
            .map(|(index, kept)| {
                let standing = standing(kept, look.motion, now);
                let content = match &kept.item {
                    Item::Label(words) => {
                        let above = if index == 0 {
                            Inset::NONE
                        } else {
                            Inset::NONE.top(Space::S12)
                        };
                        widget::container(list_label(look, words.clone(), false))
                            .padding(above.padding())
                            .into()
                    }
                    Item::OneLine | Item::TwoLine => row(&kept.key, standing.live),
                };
                Element::new(Room {
                    row: content,
                    gap: f32::from(ROW_GAP.px()),
                    standing,
                    scale: look.scale,
                })
            })
            .collect()
    }
}

/// The items of `kept` that aren't leaving.
fn settled<K: Clone>(kept: &[Kept<K>]) -> Vec<(K, Item)> {
    kept.iter()
        .filter(|kept| !matches!(kept.stage, Stage::Leaving(_)))
        .map(|kept| (kept.key.clone(), kept.item.clone()))
        .collect()
}

/// Where `key` is in `list`.
fn place<K: PartialEq>(list: &[(K, Item)], key: &K) -> Option<usize> {
    list.iter().position(|(each, _)| each == key)
}

/// Whether `key` changes place among the items `before` and `next` both have.
fn reordered<K: PartialEq>(before: &[(K, Item)], next: &[(K, Item)], key: &K) -> bool {
    let among = |list: &[(K, Item)], other: &[(K, Item)]| {
        list.iter()
            .filter(|(each, _)| place(other, each).is_some())
            .position(|(each, _)| each == key)
    };
    among(before, next) != among(next, before)
}

/// Whether bringing `before` to `next` is what a press on `key` did: the row leaves, or goes to
/// another place or under another label.
fn answers<K: PartialEq>(before: &[(K, Item)], next: &[(K, Item)], key: &K) -> bool {
    let (Some(from), Some(to)) = (place(before, key), place(next, key)) else {
        return place(before, key).is_some();
    };
    let label = |above: &[(K, Item)]| above.iter().rposition(|(_, item)| matches!(item, Item::Label(_)));
    let section = label(&before[..from]).map(|at| &before[at].0);
    reordered(before, next, key) || section != label(&next[..to]).map(|at| &next[at].0)
}

/// How tall `items`' rooms are, settled.
fn height<K>(items: &[(K, Item)]) -> f32 {
    items
        .iter()
        .enumerate()
        .map(|(index, (_, item))| item.room(index == 0))
        .sum()
}

/// Whether `duration` from `at` is over at `now`.
fn past(motion: Motion, duration: Duration, at: Instant, now: Instant) -> bool {
    now.saturating_duration_since(at) >= motion.duration(duration)
}

/// How far from its place a row gliding there still is at `now`.
fn glided(glide: Glide, motion: Motion, now: Instant) -> f32 {
    let elapsed = now.saturating_duration_since(glide.at);
    glide.from * (1.0 - motion.progress(Duration::Medium, Easing::StandardDecel, elapsed))
}

/// How `kept` stands in its room at `now`.
fn standing<K>(kept: &Kept<K>, motion: Motion, now: Instant) -> Standing {
    let gone = |at: Instant, duration, easing| motion.progress(duration, easing, now.saturating_duration_since(at));
    let glide = kept.glide.map_or(0.0, |glide| glided(glide, motion, now));
    match kept.stage {
        Stage::Settled => Standing {
            glide,
            ..Standing::SETTLED
        },
        Stage::Arriving(at) if motion.is_reduced() => Standing {
            opacity: gone(at, Duration::Short, Easing::Standard),
            ..Standing::SETTLED
        },
        Stage::Arriving(at) => Standing {
            grow: gone(at, Duration::Medium, Easing::StandardDecel),
            opacity: gone(at, Duration::Slow, Easing::StandardDecel),
            glide,
            live: true,
        },
        // With reduced motion its room is given back at once, as `settle` lets it go.
        Stage::Leaving(at) if motion.is_reduced() => Standing {
            opacity: 1.0 - gone(at, Duration::Short, Easing::Standard),
            live: false,
            ..Standing::SETTLED
        },
        Stage::Leaving(at) => {
            let left = 1.0 - gone(at, Duration::Medium, Easing::StandardAccel);
            Standing {
                grow: left,
                opacity: left,
                glide,
                live: false,
            }
        }
    }
}

/// `live` at `now` in a well as tall as its rows, each as `row` draws it, told whether it still
/// takes a press.
pub fn live_list<'a, K: Clone + PartialEq, M: 'a>(
    look: &Look,
    live: &Live<K>,
    now: Instant,
    focused: bool,
    row: impl FnMut(&K, bool) -> Element<'a, M>,
) -> Element<'a, M> {
    let well = Well {
        // The last room's gap is the well's padding's own.
        inset: Inset::all(WELL_INSET).bottom(Space::S4),
        ..Well::new("List", focused)
    };
    well.view(look, rooms(live.rooms(look, now, row), Inset::NONE))
}

/// [`live_list`] whose rows scroll in a well of its own height ([`ScrollingList::height`]).
pub fn live_scrolling_list<'a, K: Clone + PartialEq, M: 'a>(
    look: &Look,
    live: &Live<K>,
    now: Instant,
    focused: bool,
    row: impl FnMut(&K, bool) -> Element<'a, M>,
) -> ScrollingList<'a, M> {
    ScrollingList {
        live: true,
        ..scrolling_list(live.rooms(look, now, row), focused)
    }
}

#[cfg(test)]
mod tests;
