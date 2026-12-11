//! Scrolling a collapsible's header back into the view its own scroll cuts.

use iced::Rectangle;
use iced::Task;
use iced::Vector;
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::operation::Outcome;
use iced::advanced::widget::operation::Scrollable;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;

/// Scrolls the header of the collapsible `id` names back into the scroll it is in, as little as
/// shows it whole: that scroll alone, never one round it. A header in view stays where it is.
pub fn bring_back<M: Send + 'static>(id: Id) -> Task<M> {
    iced::advanced::widget::operate::<()>(Find {
        id,
        seen: 0,
        entering: None,
        around: None,
        found: None,
    })
    .discard()
}

/// A scroll the header is in: which one in the tree's order, its box and how far it is scrolled.
#[derive(Debug, Clone, Copy)]
struct View {
    order: usize,
    bounds: Rectangle,
    content: Rectangle,
    translation: Vector,
}

/// Finds the header, and the scroll nearest round it.
struct Find {
    id: Id,
    seen: usize,
    /// A scroll whose own children are walked next.
    entering: Option<View>,
    around: Option<View>,
    found: Option<(View, f32)>,
}

impl<T: Send + 'static> Operation<T> for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        let outer = self.around;
        if let Some(view) = self.entering.take() {
            self.around = Some(view);
        }
        operate(self);
        self.around = outer;
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entering = Some(View {
            order: self.seen,
            bounds,
            content,
            translation,
        });
        self.seen += 1;
    }

    fn container(&mut self, id: Option<&Id>, header: Rectangle) {
        if id != Some(&self.id) {
            return;
        }
        if let Some(view) = self.around {
            let top = header.y - view.translation.y - view.bounds.y;
            let past = top + header.height - view.bounds.height;
            let by = if top < 0.0 { top } else { past.max(0.0) };
            if by.abs() > f32::EPSILON {
                self.found = Some((view, by));
            }
        }
    }

    fn finish(&self) -> Outcome<T> {
        match self.found {
            Some((view, by)) => Outcome::Chain(Box::new(Scroll { view, by, seen: 0 })),
            None => Outcome::None,
        }
    }
}

/// Scrolls the scroll [`Find`] found.
struct Scroll {
    view: View,
    by: f32,
    seen: usize,
}

impl<T> Operation<T> for Scroll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if self.seen == self.view.order {
            let offset = AbsoluteOffset { x: 0.0, y: self.by };
            state.scroll_by(offset, self.view.bounds, self.view.content);
        }
        self.seen += 1;
    }
}
