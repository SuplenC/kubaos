use std::time::Duration;
use std::time::Instant;

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Size;
use iced::advanced::clipboard;
use iced::advanced::mouse;
use iced::advanced::renderer::Headless;
use iced::widget;
use iced::window;
use iced_runtime::UserInterface;
use iced_runtime::user_interface::Cache;

use super::*;
use crate::Look;
use crate::Mode;
use crate::Scale;
use crate::scroll::scroll;

const VIEW: f32 = 300.0;
const HEADER: f32 = 44.0;
/// How far down the header's foot is on the view's, which reaches a glow's room past its box.
const THERE: f32 = 600.0 + HEADER - VIEW - crate::tokens::FOCUS_FAR as f32;

/// How far down the scroll is.
#[derive(Default)]
struct Down(f32);

impl Operation for Down {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.0 = translation.y;
    }
}

/// A page whose header is under its view's foot, and how far down it is at each of `after` from
/// the first frame after [`bring_back`].
fn brought_back(motion: Motion, after: &[Duration]) -> Vec<f32> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let id = Id::unique();
    let blank = |height: f32| {
        widget::container(widget::Space::new())
            .width(Length::Fill)
            .height(height)
    };
    let page: Element<'_, ()> = scroll(
        &look,
        widget::column![blank(600.0), blank(HEADER).id(id.clone()), blank(600.0)],
    )
    .into();
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        iced::Pixels(14.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer");
    let mut ui = UserInterface::build(page, Size::new(400.0, VIEW), Cache::default(), &mut renderer);
    let mut step: Option<Box<dyn Operation>> = Some(Box::new(Find::new(id, motion)));
    while let Some(mut operation) = step.take() {
        ui.operate(&renderer, operation.as_mut());
        if let Outcome::Chain(next) = operation.finish() {
            step = Some(next);
        }
    }
    let first = Instant::now();
    let mut down = Vec::new();
    for gone in std::iter::once(&Duration::ZERO).chain(after) {
        let frame = Event::Window(window::Event::RedrawRequested(first + *gone));
        let _ = ui.update(
            &[frame],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        let mut read = Down::default();
        ui.operate(&renderer, &mut read);
        down.push(read.0);
    }
    down
}

#[test]
fn a_header_out_of_view_scrolls_in_over_medium() {
    let medium = Motion::default().duration(crate::tokens::Duration::Medium);

    let down = brought_back(Motion::default(), &[medium / 2, medium, medium * 2]);

    assert!(down[0].abs() < 0.5, "{down:?}");
    assert!(down[1] > 1.0 && down[1] < THERE - 1.0, "{down:?}");
    assert!(
        (down[2] - THERE).abs() < 0.5 && (down[3] - THERE).abs() < 0.5,
        "{down:?}"
    );
}

#[test]
fn reduced_motion_puts_it_there_on_the_first_frame() {
    let down = brought_back(Motion::default().reduced(), &[]);

    assert!((down[0] - THERE).abs() < 0.5, "{down:?}");
}
