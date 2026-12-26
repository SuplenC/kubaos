//! The live specimen, in a window: the pages at the display's own scale, the motion samples moving.
//!
//! # Owns
//!
//! - The window, the keys (Tab and the arrows for pages, M for the mode, Esc to close), the motion
//!   clock, and the window's snapshot under the Space page's glass.
//!
//! # Not here
//!
//! - What is drawn: [`crate::specimen`].

use std::time::Instant;

use iced::Element;
use iced::Size;
use iced::Subscription;
use iced::Task;
use iced::Theme;
use iced::Vector;
use iced::keyboard;
use iced::keyboard::key::Named;
use iced::widget::operation;
use iced::window;
use kubaos_ui::Mode;
use kubaos_ui::Scale;
use kubaos_ui::elevation;
use kubaos_ui::elevation::Snapshot;

use crate::pages::components::Part;
use crate::shot;
use crate::specimen;
use crate::specimen::Message;
use crate::specimen::Page;
use crate::specimen::Specimen;

/// The window's size when it opens: wide enough for the pages' four columns.
// design-allow(size): the window's opening size; tiling sets the real one.
const WINDOW: Size = Size::new(1280.0, 900.0);

struct App {
    specimen: Specimen,
    started: Instant,
    /// The window as the Space page's glass over it sees it, none until it is taken.
    behind: Option<Snapshot>,
    /// Where the page has scrolled to.
    offset: Vector,
    capture: Capture,
    /// How many snapshots have been asked for.
    asked: u64,
}

/// Where the snapshot under the Space page's glass is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Capture {
    /// Taken, or not wanted on this page.
    Done,
    /// Wanted once the window has drawn a frame of what is under the glass.
    NextFrame,
    /// Asked for, under its number: a later ask replaces an earlier one.
    Asked(u64),
}

impl App {
    fn new() -> (App, Task<Message>) {
        let app = App {
            specimen: Specimen {
                page: Page::Type,
                mode: Mode::Dark,
                scale: Scale::default(),
                seconds: 0.0,
                live: true,
                part: Part::Whole,
            },
            started: Instant::now(),
            behind: None,
            offset: Vector::ZERO,
            capture: Capture::Done,
            asked: 0,
        };
        let scale = window::oldest().and_then(window::scale_factor).map(Message::Scaled);
        (app, scale)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Page(page) => return self.show(page),
            Message::Mode(mode) => {
                self.specimen.mode = mode;
                self.recapture();
            }
            Message::Scaled(factor) => {
                self.specimen.scale = Scale::new(factor);
                self.recapture();
            }
            Message::Resized => self.recapture(),
            Message::Frame(now) => {
                self.specimen.seconds = now.saturating_duration_since(self.started).as_secs_f32();
                if self.capture == Capture::NextFrame {
                    self.asked += 1;
                    let asked = self.asked;
                    self.capture = Capture::Asked(asked);
                    return elevation::snapshot().map(move |snapshot| Message::Behind(asked, snapshot));
                }
            }
            Message::Scrolled(offset) => self.offset = offset,
            Message::Behind(asked, snapshot) => {
                if self.capture == Capture::Asked(asked) {
                    self.behind = Some(snapshot.scrolled(self.offset));
                    self.capture = Capture::Done;
                }
            }
            Message::Key(event) => return self.key(&event),
            Message::Sample => {}
        }
        Task::none()
    }

    /// Shows `page` from its top.
    fn show(&mut self, page: Page) -> Task<Message> {
        self.specimen.page = page;
        self.offset = Vector::ZERO;
        self.recapture();
        let scrolled = crate::pages::components::dialogs::SCROLLED
            .map(|(id, y)| operation::snap_to(id, operation::RelativeOffset { x: 0.0, y }));
        Task::batch(
            [operation::snap_to(specimen::SCROLL, operation::RelativeOffset::START)]
                .into_iter()
                .chain(scrolled),
        )
    }

    /// Drops the snapshot under the Space page's glass, which then waits, and wants a new one once
    /// a frame of what is under it is drawn.
    fn recapture(&mut self) {
        self.behind = None;
        self.capture = if self.specimen.page == Page::Space {
            Capture::NextFrame
        } else {
            Capture::Done
        };
    }

    fn key(&mut self, event: &keyboard::Event) -> Task<Message> {
        let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
            return Task::none();
        };
        match key.as_ref() {
            keyboard::Key::Named(Named::Tab) => self.show(self.specimen.page.step(modifiers.shift())),
            keyboard::Key::Named(Named::ArrowRight) => self.show(self.specimen.page.step(false)),
            keyboard::Key::Named(Named::ArrowLeft) => self.show(self.specimen.page.step(true)),
            keyboard::Key::Named(Named::Escape) => iced::exit(),
            keyboard::Key::Character("m" | "M") => self.update(Message::Mode(match self.specimen.mode {
                Mode::Dark => Mode::Light,
                Mode::Light => Mode::Dark,
            })),
            _ => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        specimen::view(&self.specimen, self.behind.as_ref())
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            keyboard::listen().map(Message::Key),
            window::events().filter_map(|(_, event)| match event {
                window::Event::Rescaled(factor) => Some(Message::Scaled(factor)),
                window::Event::Resized(_) => Some(Message::Resized),
                _ => None,
            }),
        ];
        if self.specimen.page == Page::Motion || self.capture == Capture::NextFrame {
            subscriptions.push(window::frames().map(Message::Frame));
        }
        Subscription::batch(subscriptions)
    }
}

/// Opens the specimen's window and runs it until it closes.
///
/// # Errors
///
/// When the window or its renderer can't start.
pub fn run() -> iced::Result {
    let mut settings = window::Settings {
        size: WINDOW,
        ..window::Settings::default()
    };
    #[cfg(target_os = "linux")]
    {
        settings.platform_specific.application_id = "kubaos-specimen".into();
    }
    let mut app = iced::application(App::new, App::update, App::view)
        .title("KubaOS design specimen")
        .subscription(App::subscription)
        .theme(|_: &App| Theme::Dark)
        .window(settings)
        .default_font(kubaos_ui::text::default_font())
        .antialiasing(true);
    for font in shot::fonts() {
        app = app.font(font);
    }
    app.run()
}
