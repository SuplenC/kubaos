//! What a select's list is doing, and the keys that move it.

use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;

/// What happens to a select's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// It opens, its highlight on this option: the pick, or the first.
    Open(usize),
    /// The keyboard's highlight moves to this option.
    Highlight(usize),
    /// The pointer moves the highlight to this option, where it is quiet.
    Point(usize),
    /// This option is picked, and the list closes.
    Pick(usize),
    /// It closes with nothing picked.
    Close,
}

/// A select's list: whether it is open, and which option is highlighted. The app keeps one for
/// each select, gives it each [`Act`] and draws the select with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct List {
    open: bool,
    was_open: bool,
    at: usize,
    pointed: bool,
    taken: Option<usize>,
}

impl List {
    /// Does `act`, and says which option it picked, if any.
    pub fn act(&mut self, act: Act) -> Option<usize> {
        match act {
            Act::Open(at) => {
                *self = List {
                    open: true,
                    was_open: true,
                    at,
                    pointed: false,
                    taken: None,
                };
            }
            _ if !self.open => {}
            Act::Highlight(at) => {
                self.at = at;
                self.pointed = false;
            }
            Act::Point(at) => {
                self.at = at;
                self.pointed = true;
            }
            Act::Pick(at) => {
                self.open = false;
                self.taken = Some(at);
                return Some(at);
            }
            Act::Close => self.open = false,
        }
        None
    }

    /// Whether it is open, rather than shut or folding away.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// What `key` does while the keyboard is on the select, of the options `labels` with `picked`
    /// picked; `repeat` for a key held down, which opens and picks nothing. `None` for a key that
    /// is the app's. Tab closes the list and is the app's too, to move the keyboard on.
    pub fn key<L: AsRef<str>>(
        &self,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
        labels: &[L],
        picked: Option<usize>,
    ) -> Option<Act> {
        let last = labels.len().checked_sub(1)?;
        let presses = match key {
            Key::Named(Named::Enter | Named::Space) => true,
            Key::Character(typed) => typed == " ",
            _ => false,
        };
        if !self.open {
            let opens = presses || matches!(key, Key::Named(Named::ArrowDown | Named::ArrowUp));
            return (opens && !repeat).then(|| Act::Open(picked.unwrap_or(0).min(last)));
        }
        let down = Act::Highlight((self.at + 1).min(last));
        let up = Act::Highlight(self.at.saturating_sub(1));
        match key {
            _ if presses => (!repeat).then_some(Act::Pick(self.at)),
            Key::Named(Named::ArrowDown) => Some(down),
            Key::Named(Named::ArrowUp) => Some(up),
            Key::Named(Named::Home) => Some(Act::Highlight(0)),
            Key::Named(Named::End) => Some(Act::Highlight(last)),
            Key::Named(Named::Escape | Named::Tab) => Some(Act::Close),
            Key::Character(typed) if modifiers.control() => match typed.as_str() {
                "n" | "j" => Some(down),
                "p" | "k" => Some(up),
                _ => None,
            },
            Key::Character(typed) if !modifiers.alt() && !modifiers.logo() => {
                self.starting(typed, labels).map(Act::Highlight)
            }
            _ => None,
        }
    }

    /// The next option after the highlight whose words start with `typed`, round from the end.
    fn starting<L: AsRef<str>>(&self, typed: &str, labels: &[L]) -> Option<usize> {
        let wanted = typed.to_lowercase();
        (1..=labels.len())
            .map(|on| (self.at + on) % labels.len())
            .find(|&index| labels[index].as_ref().to_lowercase().starts_with(&wanted))
    }

    /// Whether it has ever opened: until then its options aren't made.
    pub(super) fn was_open(&self) -> bool {
        self.was_open
    }

    pub(super) fn highlighted(&self) -> usize {
        self.at
    }

    /// Whether the pointer put the highlight where it is.
    pub(super) fn is_pointed(&self) -> bool {
        self.pointed
    }

    /// The option just picked, while the list folds away.
    pub(super) fn taken(&self) -> Option<usize> {
        self.taken
    }
}
